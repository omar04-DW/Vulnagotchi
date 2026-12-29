//! A task that is being written: a sentence, and a clock to choose the exact time. The clock follows
//! the sentence until the person touches it.

use crate::brain::{self, Moment, Repeat, Understood};

const DAY: i64 = 1440;
const REPEATS: [(Repeat, &str); 5] = [(Repeat::Never, "Une fois"), (Repeat::Daily, "Chaque jour"), (Repeat::Workdays, "En semaine"), (Repeat::Weekly, "Chaque semaine"), (Repeat::Monthly, "Chaque mois")];

/// Everything that can be touched, apart from the buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { Text, DayBefore, DayAfter, HourUp, HourDown, MinuteUp, MinuteDown, Hour, Minute, Repeat }

#[derive(Clone, PartialEq, Debug)]
pub struct Draft {
    pub typed: String,
    pub problem: String,
    /// Day, hour, minute.
    pub when: Option<[i64; 3]>,
    pub repeat: Repeat,
    touched: bool,
    /// Nobody chose the day: it is the next time the clock shows this hour.
    any_day: bool,
    /// Where the letters go: the sentence, the hour or the minutes.
    pub focus: Part,
    digits: usize,
}

impl Default for Draft {
    fn default() -> Self { Self { typed: String::new(), problem: String::new(), when: None, repeat: Repeat::Never, touched: false, any_day: false, focus: Part::Text, digits: 0 } }
}

impl Draft {
    /// Reads the sentence again.
    pub fn follow(&mut self, now: Moment) {
        if self.touched { return; }
        let found = brain::understand(&self.typed, now);
        (self.when, self.repeat) = (found.due.map(|due| [due.div_euclid(DAY), due.rem_euclid(DAY) / 60, due.rem_euclid(60)]), found.repeat);
    }

    pub fn due(&self) -> Option<Moment> { self.when.map(|[day, hour, minute]| day * DAY + hour * 60 + minute) }
    pub fn repeat_name(&self) -> &'static str { REPEATS.iter().find(|(repeat, _)| *repeat == self.repeat).expect("all are listed").1 }

    /// The sentence without its date, and the time shown by the clock.
    pub fn result(&self, now: Moment) -> Understood {
        Understood { text: brain::understand(&brain::clean(&self.typed), now).text, due: self.due(), repeat: if self.when.is_some() { self.repeat } else { Repeat::Never } }
    }

    pub fn touch(&mut self, part: Part, now: Moment) {
        self.problem.clear();
        if matches!(part, Part::Text | Part::Hour | Part::Minute) { (self.focus, self.digits) = (part, 0); }
        if part == Part::Text { return; }
        let fresh = self.when.is_none();
        self.touched = true;
        // The first touch lights the clock, a few minutes from now, on a round number.
        let [mut day, mut hour, mut minute] = self.when.unwrap_or_else(|| { let soon = (now + 6).div_euclid(5) * 5; [soon.div_euclid(DAY), soon.rem_euclid(DAY) / 60, soon.rem_euclid(60)] });
        if !fresh || matches!(part, Part::DayBefore | Part::DayAfter) {
            match part {
                Part::DayBefore => day = (day - 1).max(now.div_euclid(DAY)),
                Part::DayAfter => day += 1,
                Part::HourUp => hour = (hour + 1) % 24,
                Part::HourDown => hour = (hour + 23) % 24,
                Part::MinuteUp => minute = (minute + 1) % 60,
                Part::MinuteDown => minute = (minute + 59) % 60,
                _ => {}
            }
        }
        if fresh { self.any_day = true; }
        if matches!(part, Part::DayBefore | Part::DayAfter) { self.any_day = false; }
        self.when = Some([day, hour, minute]);
        self.next_time(now);
        if part == Part::Repeat { let at = REPEATS.iter().position(|(repeat, _)| *repeat == self.repeat).unwrap_or(0); self.repeat = REPEATS[(at + 1) % REPEATS.len()].0; }
    }

    fn next_time(&mut self, now: Moment) {
        let Some([day, hour, minute]) = &mut self.when else { return };
        if self.any_day { *day = now.div_euclid(DAY) + (*hour * 60 + *minute <= now.rem_euclid(DAY)) as i64; }
    }

    /// Tab goes from the sentence to the hour, then to the minutes.
    pub fn next(&mut self, back: bool, now: Moment) {
        let order = [Part::Text, Part::Hour, Part::Minute];
        let at = order.iter().position(|part| *part == self.focus).unwrap_or(0);
        self.touch(order[(at + if back { 2 } else { 1 }) % 3], now);
    }

    pub fn letter(&mut self, letter: char, now: Moment) {
        self.problem.clear();
        if self.focus == Part::Text {
            match letter {
                '\u{8}' => { self.typed.pop(); }
                // Ctrl and backspace: the last word.
                '\u{7f}' => { let cut = self.typed.trim_end().rfind(' ').map_or(0, |at| at + 1); self.typed.truncate(cut); }
                letter if !letter.is_control() && self.typed.chars().count() < 200 => self.typed.push(letter),
                _ => {}
            }
            self.follow(now);
            return;
        }
        let Some([_, hour, minute]) = &mut self.when else { return };
        let (value, limit) = if self.focus == Part::Hour { (hour, 24) } else { (minute, 60) };
        let Some(digit) = letter.to_digit(10).map(i64::from) else {
            // "14h30" and "14:30" also go to the minutes.
            if self.focus == Part::Hour && matches!(letter, 'h' | 'H' | ':' | ' ') { (self.focus, self.digits) = (Part::Minute, 0); }
            return;
        };
        let joined = *value * 10 + digit;
        *value = if self.digits > 0 && joined < limit { joined } else { digit };
        self.digits += 1;
        if self.focus == Part::Hour && (self.digits == 2 || digit > 2) { (self.focus, self.digits) = (Part::Minute, 0); } else if self.digits == 2 { self.digits = 0; }
        self.next_time(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tuesday 29 December 2026, 10:21.
    fn now() -> Moment { brain::days(2026, 12, 29) * DAY + 621 }
    fn write(draft: &mut Draft, text: &str) { for letter in text.chars() { draft.letter(letter, now()); } }
    fn clock(draft: &Draft) -> Option<(i64, i64, i64)> { draft.when.map(|[day, hour, minute]| (day - now().div_euclid(DAY), hour, minute)) }

    #[test]
    fn the_clock_follows_the_sentence_until_it_is_touched() {
        let mut draft = Draft::default();
        write(&mut draft, "appeler l’école demain à 14h");
        assert_eq!(clock(&draft), Some((1, 14, 0)));
        draft.touch(Part::MinuteUp, now());
        write(&mut draft, "30");
        assert_eq!(clock(&draft), Some((1, 14, 1)));
        assert_eq!(draft.result(now()).text, "Appeler l’école");
        assert_eq!(draft.result(now()).due, Some((now().div_euclid(DAY) + 1) * DAY + 14 * 60 + 1));
    }

    #[test]
    fn the_exact_time_can_be_typed_or_turned() {
        let mut draft = Draft::default();
        write(&mut draft, "sortir le chien");
        assert_eq!(clock(&draft), None);
        draft.next(false, now());
        assert_eq!((draft.focus, clock(&draft)), (Part::Hour, Some((0, 10, 25))));
        write(&mut draft, "1847");
        assert_eq!(clock(&draft), Some((0, 18, 47)));
        draft.touch(Part::Hour, now());
        write(&mut draft, "9h05");
        // It is 10:21, so 9:05 is tomorrow, unless the person says otherwise.
        assert_eq!(clock(&draft), Some((1, 9, 5)));
        draft.touch(Part::DayBefore, now());
        assert_eq!(clock(&draft), Some((0, 9, 5)));
        draft.touch(Part::Hour, now());
        write(&mut draft, "29");
        assert_eq!(clock(&draft).unwrap().1, 9);
        for (part, wanted) in [(Part::HourDown, (0, 8)), (Part::DayAfter, (1, 8)), (Part::DayBefore, (0, 8)), (Part::DayBefore, (0, 8))] { draft.touch(part, now()); let (day, hour, _) = clock(&draft).unwrap(); assert_eq!((day, hour), wanted); }
        draft.touch(Part::Repeat, now());
        assert_eq!((draft.repeat, draft.repeat_name()), (Repeat::Daily, "Chaque jour"));
    }

    #[test]
    fn erasing_works_word_by_word() {
        let mut draft = Draft::default();
        write(&mut draft, "acheter du pain\u{7f}\u{8}");
        assert_eq!(draft.typed, "acheter du");
        write(&mut draft, "\u{8}\u{7f}\u{7f}\u{8}\u{8}");
        assert_eq!(draft.typed, "");
    }
}
