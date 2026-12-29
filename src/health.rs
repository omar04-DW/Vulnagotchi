//! How the panda feels: what it saw, what it is asked to imagine, and the diary of its life.

use crate::{attacks, brain::Moment, checks::{self, Check, State}, json::Json, map, store, win};
use std::{path::PathBuf, sync::{Arc, Mutex, MutexGuard}, time::Duration};

/// Something that has just changed.
#[derive(Clone, Debug, PartialEq)]
pub struct News { pub id: &'static str, pub title: &'static str, pub seen: String, pub page: &'static str, pub better: bool, pub serious: bool }

#[derive(Default)]
struct Inside {
    real: Vec<Check>,
    /// "What if": these protections are imagined repaired, or switched off. Nothing changes on the computer.
    pretend: Vec<(String, bool)>,
    news: Vec<News>,
    life: Life,
    version: u64,
}

#[derive(Default)]
struct Life {
    born: Moment,
    days: Vec<i64>,
    diary: Vec<(Moment, String, bool)>,
    /// What the person does not want to hear about any more.
    quiet: Vec<String>,
    /// It does not speak of its worries before this moment.
    rest: Moment,
    /// Its height on the desktop, in points of a normal screen. 0 when nothing was chosen.
    size: f32,
    /// The last age that it was proud of.
    age: usize,
}

#[derive(Clone)]
pub struct Health { inside: Arc<Mutex<Inside>>, path: PathBuf }

/// How long it takes to become an adult, in days without danger.
const GROWN: f32 = 30.;
const AGES: [&str; 3] = ["un bébé", "un jeune panda", "un adulte"];

impl Health {
    pub fn open(path: PathBuf, now: Moment) -> Self {
        let json = std::fs::read_to_string(&path).ok().and_then(|text| Json::parse(&text)).unwrap_or_default();
        let born = json.get("born").number() as i64;
        let life = Life {
            born: if born > 0 { born } else { now },
            days: json.get("days").list().iter().map(|day| day.number() as i64).collect(),
            diary: json.get("diary").list().iter().map(|line| (line.get("at").number() as i64, line.get("text").text().to_string(), line.get("better").truth())).collect(),
            quiet: json.get("quiet").list().iter().map(|id| id.text().to_string()).collect(),
            rest: json.get("rest").number() as i64,
            size: json.get("size").number() as f32,
            age: json.get("age").number() as usize,
        };
        let out = Self { inside: Arc::new(Mutex::new(Inside { life, ..Default::default() })), path };
        if born <= 0 { out.write(now, "Je suis né sur cet ordinateur", true); }
        out
    }

    fn inside(&self) -> MutexGuard<'_, Inside> { self.inside.lock().unwrap_or_else(|broken| broken.into_inner()) }

    pub fn write(&self, now: Moment, text: &str, better: bool) {
        let mut inside = self.inside();
        inside.life.diary.push((now, text.into(), better));
        // A diary of a thousand lines is already several years.
        let extra = inside.life.diary.len().saturating_sub(1000);
        inside.life.diary.drain(..extra);
        self.save(&inside.life);
        inside.version += 1;
    }

    fn save(&self, life: &Life) {
        let diary: Vec<Json> = life.diary.iter().map(|(at, text, better)| map! { "at": *at, "text": text.as_str(), "better": *better }).collect();
        // A full disk must not kill the panda: it will write again at the next change.
        let _ = store::save(&self.path, &map! { "born": life.born, "days": life.days.clone(), "quiet": life.quiet.clone(), "rest": life.rest, "size": life.size as f64, "age": life.age, "diary": diary }.to_string());
    }

    /// Takes a new look into account, and notes what changed since the one before.
    pub fn learn(&self, checks: Vec<Check>, now: Moment) {
        let mut lines = vec![];
        {
            let mut inside = self.inside();
            let first = inside.real.is_empty();
            for check in &checks {
                let Some(before) = inside.real.iter().find(|other| other.id == check.id).map(|other| other.state) else { continue };
                // Advice comes and goes with the programs that are open: it is not an event.
                let (was, is) = (before >= State::Weak, check.state >= State::Weak);
                if was == is && !(is && check.state != before) { continue; }
                let better = check.state < before;
                lines.push((format!("{} : {}", check.title, lower(&check.seen)), better));
                inside.news.push(News { id: check.id, title: check.title, seen: check.seen.clone(), page: check.page, better, serious: check.state == State::Bad });
            }
            let changed = inside.real != checks;
            inside.real = checks;
            if changed { inside.version += 1; }
            let today = now.div_euclid(1440);
            // A day counts when the panda saw no danger in it.
            if !inside.real.iter().any(|check| check.state == State::Bad) && !inside.life.days.contains(&today) {
                inside.life.days.push(today);
                self.save(&inside.life);
            }
            if first { inside.news.clear(); }
        }
        for (line, better) in lines { self.write(now, &line, better); }
    }

    /// Imagines these protections repaired (true) or switched off, or stops imagining with an empty list.
    pub fn pretend(&self, wanted: Vec<(String, bool)>) {
        let mut inside = self.inside();
        if inside.pretend == wanted { return; }
        inside.pretend = wanted;
        inside.version += 1;
    }

    /// Stops speaking of this check, or starts again.
    pub fn hush(&self, id: &str, quiet: bool) {
        let mut inside = self.inside();
        inside.life.quiet.retain(|other| other != id);
        if quiet { inside.life.quiet.push(id.into()); }
        inside.version += 1;
        self.save(&inside.life);
    }

    pub fn rest(&self, until: Moment) {
        let mut inside = self.inside();
        inside.life.rest = until;
        self.save(&inside.life);
    }

    pub fn resting(&self, now: Moment) -> bool { self.inside().life.rest > now }

    /// What to speak of: the repair that helps the most, among those that it has not named yet.
    pub fn worry(&self, named: &[&str]) -> Option<Check> {
        let inside = self.inside();
        let checks: Vec<Check> = inside.real.iter().filter(|check| check.state >= State::Weak).cloned().collect();
        let order: Vec<&str> = attacks::repairs(&inside.real).iter().map(|repair| repair.id).collect();
        let heard = |check: &&Check| !inside.life.quiet.iter().any(|id| id == check.id);
        checks.iter().filter(heard).min_by_key(|check| (named.contains(&check.id), check.state != State::Bad, order.iter().position(|id| *id == check.id))).cloned()
    }

    pub fn pretending(&self) -> bool { !self.inside().pretend.is_empty() }
    pub fn version(&self) -> u64 { self.inside().version }
    pub fn news(&self) -> Option<News> { let mut inside = self.inside(); if inside.news.is_empty() { None } else { Some(inside.news.remove(0)) } }

    /// What it feels: the truth, plus what it is asked to imagine.
    pub fn checks(&self) -> Vec<Check> {
        let inside = self.inside();
        inside.real.iter().map(|check| match inside.pretend.iter().find(|(id, _)| id == check.id) {
            Some((_, true)) => Check { state: State::Good, seen: "Imaginé réparé".into(), ..check.clone() },
            Some(_) => Check { state: State::Bad, seen: "Imaginé éteint".into(), ..check.clone() },
            None => check.clone(),
        }).collect()
    }

    /// From 0, a baby, to 1, an adult.
    pub fn growth(&self) -> f32 { ((self.inside().life.days.len() as f32 - 1.) / GROWN).clamp(0., 1.) }

    /// Its new age, once, on the day when it changes.
    pub fn grew(&self, now: Moment) -> Option<&'static str> {
        let growth = self.growth();
        let age = (growth > 0.45) as usize + (growth >= 1.) as usize;
        {
            let mut inside = self.inside();
            if age <= inside.life.age { return None; }
            inside.life.age = age;
        }
        self.write(now, &format!("J’ai grandi : je suis {}", AGES[age]), true);
        Some(AGES[age])
    }

    pub fn size(&self) -> f32 { self.inside().life.size }

    pub fn resize(&self, size: f32) {
        let mut inside = self.inside();
        inside.life.size = size;
        self.save(&inside.life);
    }

    /// How many dangers there are for real, and how many other things to repair.
    pub fn troubles(&self) -> [usize; 2] {
        let inside = self.inside();
        [State::Bad, State::Weak].map(|state| inside.real.iter().filter(|check| check.state == state).count())
    }

    /// True when a danger waits to be told.
    pub fn alarm(&self) -> bool { self.inside().news.iter().any(|news| news.serious) }

    pub fn json(&self) -> Json {
        let felt = self.checks();
        let (attacks, repairs) = attacks::json(&felt);
        let growth = self.growth() as f64;
        let inside = self.inside();
        map! {
            "checks": felt.iter().map(Check::json).collect::<Vec<_>>(), "attacks": attacks, "repairs": repairs, "quiet": inside.life.quiet.clone(),
            "pretend": inside.pretend.iter().map(|(id, fixed)| map! { "id": id.as_str(), "fixed": *fixed }).collect::<Vec<_>>(),
            // What is true, to compare with what is imagined.
            "real": map! { "arriving": attacks::arriving(&inside.real), "states": inside.real.iter().map(|check| map! { "id": check.id, "state": check.state.name() }).collect::<Vec<_>>() },
             "growth": growth, "born": inside.life.born, "days": inside.life.days.len(),
            "rings": checks::RINGS.iter().map(|(name, about)| map! { "name": *name, "about": *about }).collect::<Vec<_>>(),
            "diary": inside.life.diary.iter().rev().take(200).map(|(at, text, better)| map! { "at": *at, "text": text.as_str(), "better": *better }).collect::<Vec<_>>(),
        }
    }

    /// Looks for ever: at once when Windows says that something changed, and every two minutes.
    pub fn watch(&self) {
        let health = self.clone();
        std::thread::spawn(move || {
            win::prepare_objects();
            let watcher = win::Watcher::new(&checks::WATCHED);
            loop {
                health.learn(checks::look(&checks::Windows), win::clock());
                match &watcher {
                    // Settings often change by several at once: a short pause gathers them.
                    Ok(watcher) => if watcher.wait(120_000) { std::thread::sleep(Duration::from_millis(400)); },
                    Err(_) => std::thread::sleep(Duration::from_secs(20)),
                }
            }
        });
    }
}

fn lower(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_lowercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_notices_what_changes_and_remembers_it() {
        let folder = std::env::temp_dir().join(format!("vulnagotchi-vie-{}", std::process::id()));
        let path = folder.join("vie.json");
        let check = |state, seen: &str| vec![Check { id: "feu-public", ring: 0, title: "Pare-feu", state, seen: seen.into(), why: "", page: "x" }];
        let health = Health::open(path.clone(), 1440 * 100);
        health.learn(check(State::Good, "Allumé"), 1440 * 100);
        assert_eq!((health.news(), health.growth()), (None, 0.));
        health.learn(check(State::Bad, "Éteint"), 1440 * 101);
        let news = health.news().unwrap();
        assert_eq!((news.better, news.serious, news.seen.as_str()), (false, true, "Éteint"));
        health.learn(check(State::Bad, "Éteint"), 1440 * 101 + 5);
        assert_eq!(health.news(), None);
        health.learn(check(State::Good, "Allumé"), 1440 * 131);
        assert!(health.news().unwrap().better);
        // The day of danger does not make it grow.
        assert!((health.growth() - 1. / GROWN).abs() < 0.001);
        health.pretend(vec![("feu-public".into(), false)]);
        assert_eq!((health.checks()[0].state, health.pretending()), (State::Bad, true));
        // Imagined, it is not a worry. Real, it is one until the person says otherwise.
        assert!(health.worry(&[]).is_none());
        health.pretend(vec![]);
        health.learn(check(State::Weak, "Éteint"), 1440 * 131 + 2);
        assert_eq!(health.worry(&["feu-public"]).unwrap().id, "feu-public");
        health.hush("feu-public", true);
        health.rest(1440 * 132);
        assert!(health.worry(&[]).is_none());
        health.learn(check(State::Good, "Allumé"), 1440 * 131 + 3);
        // What is imagined is never written down.
        let again = Health::open(path, 1440 * 140);
        assert!(again.resting(1440 * 131) && !again.resting(1440 * 132) && again.inside().life.quiet == ["feu-public"]);
        let lines: Vec<String> = again.inside().life.diary.iter().map(|(_, text, _)| text.clone()).collect();
        assert_eq!(lines, ["Je suis né sur cet ordinateur", "Pare-feu : éteint", "Pare-feu : allumé", "Pare-feu : éteint", "Pare-feu : allumé"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn it_is_proud_of_each_age_once() {
        let path = std::env::temp_dir().join(format!("vulnagotchi-age-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let health = Health::open(path.clone(), 1000);
        assert_eq!(health.grew(1000), None);
        for (days, age) in [(15, "un jeune panda"), (31, "un adulte")] {
            health.inside().life.days = (0..days).collect();
            assert_eq!((health.grew(2000), health.grew(2000)), (Some(age), None));
        }
        health.resize(98.);
        let again = Health::open(path.clone(), 3000);
        assert_eq!((again.grew(3000), again.size()), (None, 98.));
        std::fs::remove_file(path).unwrap();
    }
}
