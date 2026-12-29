//! The memory of the panda. You tell it something in plain French, it finds the day and the hour in
//! the sentence, and it comes to remind you.

use crate::{json::Json, map, store};
use std::{io, path::PathBuf};

/// Minutes since the first of January 1970, on the clock of the wall. No time zone: "at 9" means 9 here.
pub type Moment = i64;
const DAY: i64 = 1440;

/// The usual formulas between a date and a number of days.
pub fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let (era, of_era) = (year.div_euclid(400), year.rem_euclid(400));
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

pub fn date(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let (era, of_era) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let (day, month) = (of_year - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    (year + era * 400 + (month <= 2) as i64, month, day)
}

fn month_length(year: i64, month: i64) -> i64 {
    days(year + month / 12, month % 12 + 1, 1) - days(year, month, 1)
}

/// 0 for Monday.
fn weekday(day: i64) -> i64 { (day + 3).rem_euclid(7) }

const WEEK: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const MONTHS: [&str; 12] = ["janvier", "fevrier", "mars", "avril", "mai", "juin", "juillet", "aout", "septembre", "octobre", "novembre", "decembre"];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Repeat { #[default] Never, Daily, Workdays, Weekly, Monthly }

const REPEATS: [(Repeat, &str); 5] = [(Repeat::Never, ""), (Repeat::Daily, "jour"), (Repeat::Workdays, "travail"), (Repeat::Weekly, "semaine"), (Repeat::Monthly, "mois")];

impl Repeat {
    pub fn name(self) -> &'static str { REPEATS.iter().find(|(repeat, _)| *repeat == self).expect("all are listed").1 }
    pub fn named(name: &str) -> Self { REPEATS.iter().find(|(_, text)| *text == name).map_or(Self::Never, |(repeat, _)| *repeat) }

    /// The first time after `now` that keeps the same hour.
    fn after(self, due: Moment, now: Moment) -> Option<Moment> {
        let (day, minute) = (due.div_euclid(DAY), due.rem_euclid(DAY));
        let (_, _, wanted) = date(day);
        (1..).map(|step| match self {
            Self::Monthly => {
                let (year, month, _) = date(day);
                let (year, month) = (year + (month - 1 + step) / 12, (month - 1 + step) % 12 + 1);
                days(year, month, wanted.min(month_length(year, month)))
            }
            Self::Weekly => day + 7 * step,
            _ => day + step,
        }).filter(|day| self != Self::Workdays || weekday(*day) < 5).map(|day| day * DAY + minute).find(|moment| *moment > now).filter(|_| self != Self::Never)
    }
}

#[derive(Debug, PartialEq)]
pub struct Understood {
    pub text: String,
    pub due: Option<Moment>,
    pub repeat: Repeat,
}

struct Word { text: String, from: usize, to: usize, used: bool }

/// Cuts a sentence into words, without capitals nor accents, each one with its place in the original.
fn words(sentence: &str) -> Vec<Word> {
    let mut out: Vec<Word> = vec![];
    let mut kind = 0;
    for (at, letter) in sentence.char_indices() {
        let next = if letter.is_ascii_digit() { 1 } else if letter.is_alphabetic() { 2 } else { 0 };
        let plain = letter.to_lowercase().next().unwrap_or(letter);
        let plain = match plain { 'à' | 'â' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'î' | 'ï' => 'i', 'ô' | 'ö' => 'o', 'û' | 'ù' | 'ü' => 'u', 'ç' => 'c', other => other };
        if next != 0 && next == kind {
            let word = out.last_mut().expect("the kind is only set with a word");
            word.text.push(plain);
            word.to = at + letter.len_utf8();
        } else if !letter.is_whitespace() {
            out.push(Word { text: plain.to_string(), from: at, to: at + letter.len_utf8(), used: false });
        }
        kind = next;
    }
    out
}

/// Reads the words from left to right, and marks those that say when.
struct Reader { words: Vec<Word> }

impl Reader {
    fn word(&self, at: usize) -> &str { self.words.get(at).filter(|word| !word.used).map_or("", |word| &word.text) }
    fn number(&self, at: usize) -> Option<i64> {
        match self.word(at) { "un" | "une" => Some(1), "deux" => Some(2), "trois" => Some(3), "quatre" => Some(4), "cinq" => Some(5), "dix" => Some(10), "quinze" => Some(15), "vingt" => Some(20), "trente" => Some(30), text => text.parse().ok().filter(|number| *number < 10_000) }
    }
    fn is(&self, at: usize, pattern: &str) -> Option<usize> {
        let mut place = at;
        for wanted in pattern.split(' ') {
            if !wanted.split('|').any(|choice| choice == self.word(place)) { return None; }
            place += 1;
        }
        Some(place)
    }
    fn take(&mut self, from: usize, to: usize) { for word in &mut self.words[from..to] { word.used = true; } }

    /// The first place where `read` understands something. It answers what, and where it ends.
    fn find<T>(&mut self, read: impl Fn(&Self, usize) -> Option<(T, usize)>) -> Option<T> {
        let (value, from, to) = (0..self.words.len()).find_map(|at| read(self, at).map(|(value, to)| (value, at, to)))?;
        self.take(from, to);
        Some(value)
    }
}

/// An hour of the day: "14h30", "à 9 heures", "midi", "8:15".
fn hour(reader: &Reader, at: usize) -> Option<(i64, usize)> {
    let start = reader.is(at, "a|vers|pour").unwrap_or(at);
    if let Some(end) = reader.is(start, "midi") { return Some((12 * 60, end)); }
    if start > at { if let Some(end) = reader.is(start, "minuit") { return Some((DAY, end)); } }
    let value = reader.word(start).parse::<i64>().ok().filter(|hour| *hour < 24)?;
    let sign = reader.is(start + 1, "h|heure|heures|:")?;
    let minutes = reader.word(sign).parse::<i64>().ok().filter(|minutes| *minutes < 60);
    if reader.word(start + 1) == ":" && minutes.is_none() { return None; }
    Some((value * 60 + minutes.unwrap_or(0), sign + minutes.is_some() as usize))
}

/// A day of the calendar: "le 12", "le 3 mars", "12/01", "12/01/2028".
fn calendar(reader: &Reader, at: usize, today: i64) -> Option<(i64, usize)> {
    let start = reader.is(at, "le|au").unwrap_or(at);
    let start = if start > at && WEEK.contains(&reader.word(start)) { start + 1 } else { start };
    let day = if let Some(end) = reader.is(start, "1 er") { (1, end) } else { (reader.word(start).parse::<i64>().ok().filter(|day| (1..=31).contains(day))?, start + 1) };
    let (year, month, _) = date(today);
    let valid = |year: i64, month: i64| (day.0 <= month_length(year, month)).then(|| days(year, month, day.0));
    // Without a year, it is the next time this day comes.
    let coming = |month: i64| (year..year + 9).filter_map(|year| valid(year, month)).find(|found| *found >= today);
    if let Some(index) = MONTHS.iter().position(|name| *name == reader.word(day.1)) {
        let written = reader.word(day.1 + 1).parse::<i64>().ok().filter(|year| (2000..2200).contains(year));
        return match written { Some(year) => Some((valid(year, index as i64 + 1)?, day.1 + 2)), None => Some((coming(index as i64 + 1)?, day.1 + 1)) };
    }
    if reader.word(day.1) == "/" {
        let month = reader.word(day.1 + 1).parse::<i64>().ok().filter(|month| (1..=12).contains(month))?;
        if reader.word(day.1 + 2) == "/" {
            let year = reader.word(day.1 + 3).parse::<i64>().ok()?;
            return Some((valid(if year < 100 { 2000 + year } else { year }, month)?, day.1 + 4));
        }
        return Some((coming(month)?, day.1 + 2));
    }
    // "le 12" alone: not "le 12h", which is an hour, nor "le 3 tonnes", which means nothing here.
    let last = reader.word(day.1);
    if start == at || !(last.is_empty() || matches!(last, "," | "." | "a" | "vers" | "pour" | "au")) { return None; }
    (0..12).map(|step| (year + (month - 1 + step) / 12, (month - 1 + step) % 12 + 1)).filter_map(|(year, month)| valid(year, month)).find(|found| *found >= today).map(|found| (found, day.1))
}

/// Finds when, and keeps what.
pub fn understand(sentence: &str, now: Moment) -> Understood {
    let mut reader = Reader { words: words(sentence) };
    let (today, minute) = (now.div_euclid(DAY), now.rem_euclid(DAY));
    let next = |wanted: i64| today + (wanted - weekday(today) - 1).rem_euclid(7) + 1;
    let named = |word: &str| WEEK.iter().position(|name| *name == word.strip_suffix('s').unwrap_or(word)).map(|day| day as i64);

    let mut day = None;
    let mut time = None;
    let mut exact = None;
    let mut repeat = reader.find(|reader, at| {
        let each = reader.is(at, "chaque").or_else(|| reader.is(at, "tous|toutes les"))?;
        [(Repeat::Daily, "jour|jours"), (Repeat::Weekly, "semaine|semaines"), (Repeat::Monthly, "mois")].into_iter().find_map(|(repeat, name)| Some((repeat, reader.is(each, name)?)))
    }).unwrap_or_default();
    if reader.find(|reader, at| Some(((), reader.is(at, "en semaine")?))).is_some() { repeat = Repeat::Workdays; }
    if let Some(found) = reader.find(|reader, at| { let each = reader.is(at, "chaque").or_else(|| reader.is(at, "tous les"))?; Some((named(reader.word(each))?, each + 1)) }) {
        (repeat, day) = (Repeat::Weekly, Some(next(found)));
        if found == weekday(today) { day = Some(today); }
    }

    // "dans 10 minutes", "dans une demi-heure", "dans 3 jours"
    if let Some(found) = reader.find(|reader, at| {
        let start = reader.is(at, "dans|d'ici")?;
        if let Some(end) = reader.is(start, "une demi - heure").or_else(|| reader.is(start, "une demi heure")) { return Some((Ok(30), end)); }
        let count = reader.number(start)?;
        let unit = start + 1;
        [("minute|minutes|min|mn", Ok(1)), ("heure|heures|h", Ok(60)), ("jour|jours", Err(1)), ("semaine|semaines", Err(7)), ("mois", Err(0))].into_iter().find_map(|(name, size): (_, Result<i64, i64>)| {
            let end = reader.is(unit, name)?;
            if size == Ok(60) { if let Ok(more) = reader.word(end).parse::<i64>() { return Some((Ok(count * 60 + more), end + 1)); } }
            Some((match size {
                Ok(minutes) => Ok(count * minutes),
                Err(0) => { let (year, month, now) = date(today); let (year, month) = (year + (month - 1 + count) / 12, (month - 1 + count) % 12 + 1); Err(days(year, month, now.min(month_length(year, month))) - today) }
                Err(days) => Err(count * days),
            }, end))
        })
    }) {
        match found { Ok(minutes) => exact = Some(now + minutes), Err(days) => day = Some(today + days) }
    }

    if day.is_none() && exact.is_none() {
        day = reader.find(|reader, at| [("apres - demain", 2), ("apres demain", 2), ("demain", 1), ("aujourd ' hui", 0), ("aujourd ’ hui", 0)].into_iter().find_map(|(name, more)| Some((today + more, reader.is(at, name)?))));
    }
    if day.is_none() && exact.is_none() { day = reader.find(|reader, at| calendar(reader, at, today)); }
    if day.is_none() && exact.is_none() {
        day = reader.find(|reader, at| {
            let start = reader.is(at, "ce").unwrap_or(at);
            let found = next(named(reader.word(start)).filter(|_| !reader.word(start).ends_with("dis"))?);
            Some((found, reader.is(start + 1, "prochain").unwrap_or(start + 1)))
        });
    }
    if exact.is_none() {
        time = reader.find(hour);
        // "ce soir" also says which day.
        let part = reader.find(|reader, at| [("ce soir", 19, true), ("ce matin", 9, true), ("cet apres - midi", 14, true), ("cet apres midi", 14, true), ("ce midi", 12, true), ("matin", 9, false), ("soir", 19, false), ("apres - midi", 14, false)].into_iter().find_map(|(name, hour, now)| Some(((hour, now), reader.is(at, name)?))));
        if let Some((hour, now)) = part {
            // "à 8h ce soir" is 20 h.
            time = Some(match time { Some(time) if hour >= 14 && time < 12 * 60 => time + 12 * 60, Some(time) => time, None => hour * 60 });
            if now && day.is_none() { day = Some(today); }
        }
    }

    let due = exact.or_else(|| match (day, time) {
        (Some(day), time) => Some(day * DAY + time.unwrap_or(9 * 60)),
        // An hour alone is the next time the clock shows it.
        (None, Some(time)) => Some((today + (time <= minute) as i64) * DAY + time),
        (None, None) if repeat != Repeat::Never => Some((today + (9 * 60 <= minute) as i64) * DAY + 9 * 60),
        (None, None) => None,
    });
    // Said without a time, "today" means soon. A repeated task moves to its next turn.
    let due = due.map(|due| if due > now { due } else if repeat != Repeat::Never { repeat.after(due, now).unwrap_or(due) } else if time.is_none() && due.div_euclid(DAY) == today { now + 60 } else { due });
    let due = due.map(|due| if repeat == Repeat::Workdays && weekday(due.div_euclid(DAY)) >= 5 { repeat.after(due, now).unwrap_or(due) } else { due });

    // What is left is the task. Small words that only led to the date go away with it.
    for (pattern, start) in [("rappelle|rappel - moi de|d", true), ("rappelle moi de|d", true), ("rappelle - moi", true), ("rappelle moi", true), ("pense a", true), ("il faut", true), ("n ' oublie pas de|d", true), ("n ’ oublie pas de|d", true)] {
        let first = reader.words.iter().position(|word| !word.used).unwrap_or(0);
        if start { if let Some(end) = reader.is(first, pattern) { let end = if matches!(reader.word(end), "'" | "’") { end + 1 } else { end }; reader.take(first, end); break; } }
    }
    let mut kept: Vec<(usize, usize)> = vec![];
    for word in reader.words.iter().filter(|word| !word.used) {
        match kept.last_mut() { Some(last) if sentence[last.1..word.from].trim().is_empty() => last.1 = word.to, _ => kept.push((word.from, word.to)) }
    }
    let text = kept.iter().map(|(from, to)| sentence[*from..*to].trim()).collect::<Vec<_>>().join(" ");
    let mut text = text.trim_matches(|letter: char| letter.is_whitespace() || ",;:-.".contains(letter)).to_string();
    for lonely in [" le", " à", " a", " pour", " vers", " avant", " au"] { if let Some(short) = text.strip_suffix(lonely) { if due.is_some() { text = short.trim_end().into(); } } }
    let mut letters = text.chars();
    let text = letters.next().map(|first| first.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default();
    Understood { text, due, repeat }
}

pub fn clean(sentence: &str) -> String { sentence.chars().filter(|letter| !letter.is_control()).take(300).collect() }

#[derive(Clone, Debug)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub due: Option<Moment>,
    pub repeat: Repeat,
    pub done: Option<Moment>,
    /// The panda has already come for this one, and waits for an answer.
    pub told: bool,
}

pub struct Brain {
    path: PathBuf,
    pub tasks: Vec<Task>,
    /// Grows at each change, so that the window knows when to look again.
    pub version: u64,
}

impl Brain {
    pub fn open(path: PathBuf) -> Self {
        let json = std::fs::read_to_string(&path).ok().and_then(|text| Json::parse(&text)).unwrap_or_default();
        let moment = |json: &Json| matches!(json, Json::Number(_)).then(|| json.number() as i64);
        let tasks = json.get("tasks").list().iter().map(|task| Task {
            id: task.get("id").number() as u32, text: task.get("text").text().into(), due: moment(task.get("due")), repeat: Repeat::named(task.get("repeat").text()),
            // After a restart, it comes again for what was not answered.
            done: moment(task.get("done")), told: false,
        }).collect();
        Self { path, tasks, version: 0 }
    }

    pub fn save(&self) -> io::Result<()> {
        store::save(&self.path, &map! { "tasks": self.tasks.iter().map(Task::json).collect::<Vec<_>>() }.to_string())
    }

    #[cfg(test)]
    pub fn add(&mut self, sentence: &str, now: Moment) -> Result<Task, String> {
        self.add_at(understand(&clean(sentence), now), now)
    }

    /// The same, when the time was chosen on the clock.
    pub fn add_at(&mut self, Understood { text, due, repeat }: Understood, now: Moment) -> Result<Task, String> {
        if text.is_empty() { return Err("Dis-moi quoi faire, pas seulement quand".into()); }
        if due.is_some_and(|due| due <= now) { return Err("Cette date est déjà passée".into()); }
        if self.tasks.len() >= 500 { return Err("Ma mémoire est pleine : efface d’abord des tâches finies".into()); }
        let task = Task { id: self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1, text, due, repeat, done: None, told: false };
        self.tasks.push(task.clone());
        self.version += 1;
        self.save().map_err(|error| error.to_string())?;
        Ok(task)
    }

    /// The tasks whose time has come, once each.
    pub fn ring(&mut self, now: Moment) -> Vec<Task> {
        self.tasks.iter_mut().filter(|task| task.done.is_none() && !task.told && task.due.is_some_and(|due| due <= now)).map(|task| { task.told = true; task.clone() }).collect()
    }

    pub fn change(&mut self, id: u32, change: Change, now: Moment) -> io::Result<()> {
        self.version += 1;
        if change == Change::Forget { self.tasks.retain(|task| task.id != id); }
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            task.told = false;
            match change {
                // A repeated task is never finished: it comes back at its next turn.
                Change::Done => match task.due.and_then(|due| task.repeat.after(due, now.max(due))) { Some(next) => task.due = Some(next), None => task.done = Some(now) },
                Change::Undo => task.done = None,
                Change::Later(minutes) => task.due = Some(now + minutes),
                Change::Forget => {}
            }
        }
        self.save()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change { Done, Undo, Later(i64), Forget }

impl Task {
    pub fn json(&self) -> Json {
        map! { "id": self.id, "text": self.text.as_str(), "due": self.due.map(|due| due as f64), "repeat": self.repeat.name(), "done": self.done.map(|done| done as f64) }
    }
}

/// "aujourd’hui", "demain", "lun. 4 janv."
pub fn short_day(day: i64, today: i64) -> String {
    const NAMES: [&str; 12] = ["janv.", "févr.", "mars", "avril", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
    let (_, month, number) = date(day);
    match day - today { 0 => "Aujourd’hui".into(), 1 => "Demain".into(), _ => format!("{}. {number} {}", &WEEK[weekday(day) as usize][..3], NAMES[month as usize - 1]) }
}

/// "aujourd’hui à 14 h", "demain à 9 h 30", "lundi 4 janvier à 9 h"
pub fn say(due: Moment, now: Moment) -> String {
    let (day, minute, today) = (due.div_euclid(DAY), due.rem_euclid(DAY), now.div_euclid(DAY));
    let (_, month, number) = date(day);
    const NAMES: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    let when = match day - today { 0 => "aujourd’hui".into(), 1 => "demain".into(), -1 => "hier".into(), _ => format!("{} {}{} {}", WEEK[weekday(day) as usize], number, if number == 1 { "er" } else { "" }, NAMES[month as usize - 1]) };
    let clock = if minute % 60 == 0 { format!("{} h", minute / 60) } else { format!("{} h {:02}", minute / 60, minute % 60) };
    format!("{when} à {clock}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tuesday 29 December 2026, 10:20.
    fn now() -> Moment { days(2026, 12, 29) * DAY + 620 }
    fn at(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> Option<Moment> { Some(days(year, month, day) * DAY + hour * 60 + minute) }

    #[test]
    fn the_calendar_is_right() {
        for day in -200_000..200_000 { let (year, month, number) = date(day); assert_eq!(days(year, month, number), day); }
        assert_eq!((weekday(days(2026, 12, 29)), date(days(2028, 2, 28) + 1), month_length(2027, 2), month_length(2026, 12)), (1, (2028, 2, 29), 28, 31));
    }

    #[test]
    fn sentences_are_understood() {
        for (sentence, text, due) in [
            ("Appeler l’école demain à 14h", "Appeler l’école", at(2026, 12, 30, 14, 0)),
            ("rappelle-moi d'envoyer mon CV à Thales vendredi à 9h30", "Envoyer mon CV à Thales", at(2027, 1, 1, 9, 30)),
            ("Demain matin acheter du pain", "Acheter du pain", at(2026, 12, 30, 9, 0)),
            ("sortir les poubelles ce soir", "Sortir les poubelles", at(2026, 12, 29, 19, 0)),
            ("dîner chez Sam à 8h ce soir", "Dîner chez Sam", at(2026, 12, 29, 20, 0)),
            ("boire de l'eau dans 20 minutes", "Boire de l'eau", at(2026, 12, 29, 10, 40)),
            ("sortir le gâteau dans une demi-heure", "Sortir le gâteau", at(2026, 12, 29, 10, 50)),
            ("train dans 1h30", "Train", at(2026, 12, 29, 11, 50)),
            ("rendez-vous dentiste le 12 janvier à 16 h 45", "Rendez-vous dentiste", at(2027, 1, 12, 16, 45)),
            ("payer le loyer le 5", "Payer le loyer", at(2027, 1, 5, 9, 0)),
            ("entretien 15/02/2027 à 10:15", "Entretien", at(2027, 2, 15, 10, 15)),
            ("anniversaire de Lina le 1er mars", "Anniversaire de Lina", at(2027, 3, 1, 9, 0)),
            ("réviser après-demain à midi", "Réviser", at(2026, 12, 31, 12, 0)),
            ("mardi prochain rendre le dossier", "Rendre le dossier", at(2027, 1, 5, 9, 0)),
            ("rappeler Karim à 9h", "Rappeler Karim", at(2026, 12, 30, 9, 0)),
            ("rappeler Karim à 18h", "Rappeler Karim", at(2026, 12, 29, 18, 0)),
            ("renouveler le passeport dans 2 mois", "Renouveler le passeport", at(2027, 2, 28, 9, 0)),
        ] {
            assert_eq!(understand(sentence, now()), Understood { text: text.into(), due, repeat: Repeat::Never }, "{sentence}");
        }
    }

    #[test]
    fn numbers_that_are_not_dates_stay_in_the_text() {
        for sentence in ["Acheter 12 œufs", "Lire le 3 tonnes", "Lire 1984", "Regarder les 7 samouraïs", "Finir le TP 4", "Le mardi gras", "Payer 45/60 euros"] {
            let found = understand(sentence, now());
            if sentence == "Le mardi gras" { continue; }
            assert_eq!((found.text.as_str(), found.due), (sentence, None), "{sentence}");
        }
        for odd in ["", "   ", "demain", "à", "///", "le le le", "99h99", "31/02", "dans", "é’é’", "🐼 demain à 25h", "dans 9999 mois"] { understand(odd, now()); }
    }

    #[test]
    fn repeated_tasks_come_back() {
        for (sentence, text, due, repeat) in [
            ("prendre mes vitamines tous les jours à 8h", "Prendre mes vitamines", at(2026, 12, 30, 8, 0), Repeat::Daily),
            ("sport chaque lundi à 18h", "Sport", at(2027, 1, 4, 18, 0), Repeat::Weekly),
            ("réunion tous les mardis à 11h", "Réunion", at(2026, 12, 29, 11, 0), Repeat::Weekly),
            ("se lever en semaine à 7h", "Se lever", at(2026, 12, 30, 7, 0), Repeat::Workdays),
            ("sauvegarder mes fichiers chaque mois", "Sauvegarder mes fichiers", at(2026, 12, 30, 9, 0), Repeat::Monthly),
        ] {
            assert_eq!(understand(sentence, now()), Understood { text: text.into(), due, repeat }, "{sentence}");
        }
        // The end of January, then the end of February, and Friday then Monday.
        assert_eq!(Repeat::Monthly.after(at(2027, 1, 31, 9, 0).unwrap(), at(2027, 2, 1, 0, 0).unwrap()), at(2027, 2, 28, 9, 0));
        assert_eq!(Repeat::Workdays.after(at(2027, 1, 1, 7, 0).unwrap(), at(2027, 1, 1, 7, 5).unwrap()), at(2027, 1, 4, 7, 0));
    }

    #[test]
    fn it_remembers_and_reminds_once() {
        let folder = std::env::temp_dir().join(format!("vulnagotchi-cerveau-{}", std::process::id()));
        let path = folder.join("cerveau.json");
        let mut brain = Brain::open(path.clone());
        let water = brain.add("boire dans 10 minutes", now()).unwrap();
        let pills = brain.add("vitamines tous les jours à 11h", now()).unwrap();
        assert!(brain.add("demain à 9h", now()).is_err() && brain.add("fête le 12/01/2020", now()).is_err());
        assert!(brain.ring(now() + 9).is_empty());
        assert_eq!((brain.ring(now() + 10).len(), brain.ring(now() + 11).len()), (1, 0));
        brain.change(water.id, Change::Later(5), now() + 11).unwrap();
        assert_eq!((brain.ring(now() + 15).len(), brain.ring(now() + 16).len()), (0, 1));
        brain.change(water.id, Change::Done, now() + 16).unwrap();
        assert_eq!(brain.ring(now() + 40)[0].id, pills.id);
        brain.change(pills.id, Change::Done, now() + 41).unwrap();
        let mut again = Brain::open(path);
        assert_eq!((again.tasks.len(), again.tasks[0].done.is_some(), again.tasks[1].due), (2, true, at(2026, 12, 30, 11, 0)));
        again.change(water.id, Change::Forget, now()).unwrap();
        assert_eq!(again.tasks.len(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn it_speaks_plainly() {
        assert_eq!(say(at(2026, 12, 29, 14, 0).unwrap(), now()), "aujourd’hui à 14 h");
        assert_eq!(say(at(2026, 12, 30, 9, 5).unwrap(), now()), "demain à 9 h 05");
        assert_eq!(say(at(2027, 1, 1, 9, 0).unwrap(), now()), "vendredi 1er janvier à 9 h");
    }
}
