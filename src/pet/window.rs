//! The life of the panda on the desktop: where it is, what it does, and what it says.

use super::{body::{mix, smooth, Mood, Pose, RINGS}, bubble::{Bubble, Words}, paint::{Painter, View, FLOOR, TALL}, surface::{self, Event, Surface}};
use crate::{brain::{self, Brain, Change, Task}, checks::{self, State}, health::{Health, News}, win};
use std::{io, path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};

#[link(name = "user32")]
extern "system" {
    fn GetDpiForSystem() -> u32;
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
}
#[link(name = "shell32")]
extern "system" { fn SHQueryUserNotificationState(state: *mut i32) -> i32; }

/// What the tests can ask. `limit`: ends after this time. `photos`: a folder where the panda puts pictures of itself.
#[derive(Default)]
pub struct Trial {
    pub limit: Option<Duration>,
    pub photos: Option<PathBuf>,
    pub play: Vec<(f32, Act)>,
}

/// One step of a test.
#[derive(Clone)]
pub enum Act { Be(Mood), Walk(f32), Type(String), Press(usize), Menu, Pretend(Vec<String>) }

pub struct Options {
    /// Height of the panda, in points of a normal screen.
    pub size: f32,
    pub trial: Trial,
}

impl Default for Options {
    fn default() -> Self { Self { size: 210., trial: Trial::default() } }
}

/// A small random generator: the panda needs whims, not secrets.
struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
}

/// What the panda is talking about.
enum Talk { Say(String, String, f32), Remind(Task), Warn(News), Ask(String, String), Menu }

/// A film, a game or a presentation fills the screen.
fn busy() -> bool {
    let mut state = 0;
    // SAFETY: writes one number.
    unsafe { SHQueryUserNotificationState(&mut state) == 0 && matches!(state, 2..=4) }
}

pub fn run(options: Options, brain: Arc<Mutex<Brain>>, health: Health) -> io::Result<()> {
    // SAFETY: no pointer. -4: real points of each screen, so that nothing is blurred.
    unsafe { SetProcessDpiAwarenessContext(-4) };
    let hidden = Surface::new()?;
    let mut body = Surface::new()?;
    let mut painter = hidden.with_dc(Painter::new)?;
    // SAFETY: no argument.
    let zoom = unsafe { GetDpiForSystem() } as f32 / 96.;
    let mut bubble = Bubble::new(zoom)?;
    // A baby is smaller. It takes its new size when it wakes up.
    let unit = options.size * zoom / 2.35 * mix(0.8, 1.1, health.growth());
    let size = [(unit * 5.8) as i32 & !1, (unit * TALL) as i32 & !1];
    body.resize(size)?;

    let trial = options.trial;
    let start = Instant::now();
    let mut dice = Dice((win::clock() as u32).wrapping_mul(std::process::id()) | 1);
    let ground = surface::free(surface::cursor());
    // Where the feet are, on the screen.
    let (mut x, mut y) = (mix(ground[0], ground[2], 0.72), ground[3]);
    let (mut speed, mut target, mut mood) = ([0f32; 2], None::<f32>, Mood::Happy);
    let (mut pose, mut turned, mut look, mut stride, mut sway) = (Pose::of(Mood::Happy), 0.12f32, [0f32; 2], 0f32, 0f32);
    let (mut next, mut petted, mut held, mut pressed, mut grip) = (3f32, 0f32, false, false, [0f32; 2]);
    let (mut last, mut mouse, mut played, mut photo) = (Instant::now(), surface::cursor(), 0, 0);
    let mut talk: Option<Talk> = None;
    let mut checked = i64::MIN;
    let mut waiting: Vec<Task> = vec![];
    let (mut known, mut lights, mut worst) = (u64::MAX, [1f32; RINGS], State::Good);
    let mut rings = [1f32; RINGS];
    let (mut fright, mut dull) = (0f32, 0f32);

    loop {
        surface::listen();
        let begin = Instant::now();
        if trial.limit.is_some_and(|limit| start.elapsed() > limit) { break; }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = begin;
        let time = start.elapsed().as_secs_f32();
        if trial.play.is_empty() && busy() {
            // It leaves, and keeps the reminders for later.
            body.hide();
            bubble.hide();
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }

        let point = surface::cursor();
        let moved = (point[0] - mouse[0]).abs() + (point[1] - mouse[1]).abs();
        mouse = point;
        let (mut touched, mut double, mut menu) = (false, false, false);
        for event in body.events() {
            match event {
                Event::Press(_) => pressed = true,
                Event::Release => pressed = false,
                Event::Double => double = true,
                Event::Right => menu = true,
                Event::Move(_) => touched = true,
                _ => {}
            }
        }
        pressed &= surface::button_down();
        let ground = surface::free([x as i32, (y - unit) as i32]);

        // ---- in the hand of the person
        if pressed {
            if !held { grip = [x - point[0] as f32, y - point[1] as f32]; }
            let aim = [point[0] as f32 + grip[0], point[1] as f32 + grip[1]];
            speed = [(aim[0] - x) / dt.max(0.01), (aim[1] - y) / dt.max(0.01)];
            (x, y, target) = (aim[0], aim[1], None);
        } else if held { speed = speed.map(|value| value.clamp(-1800., 1800.)); }
        held = pressed;
        let flying = y < ground[3] - 3. || (held && moved > 0);
        if !held && y < ground[3] - 0.5 {
            speed[1] += 3200. * dt;
            x += speed[0] * dt;
            y += speed[1] * dt;
            if y >= ground[3] {
                y = ground[3];
                // A small bounce if it fell from high.
                speed = if speed[1] > 700. { y -= 1.; [speed[0] * 0.4, -speed[1] * 0.22] } else { [0.; 2] };
            }
        } else if !held { y = ground[3]; }
        x = x.clamp(ground[0] + unit * 0.8, ground[2] - unit * 0.8);

        // ---- strokes: the mouse moves over it without pressing
        petted = if touched && !pressed && moved > 2 { (petted + dt * 2.2).min(1.6) } else { (petted - dt * 0.7).max(0.) };

        // ---- the test plays its part
        let (mut letters, mut choice): (Vec<u16>, Option<usize>) = (vec![], None);
        while let Some((_, act)) = trial.play.get(played).filter(|(when, _)| time > *when) {
            played += 1;
            next = f32::MAX;
            match act.clone() {
                Act::Be(chosen) => (mood, target) = (chosen, None),
                Act::Walk(share) => (mood, target) = (Mood::Walking, Some(mix(ground[0] + unit, ground[2] - unit, share))),
                Act::Type(text) => letters.extend(text.encode_utf16()),
                Act::Press(index) => choice = Some(index),
                Act::Menu => menu = true,
                Act::Pretend(ids) => { next = time + 1e9; health.pretend(ids); }
            }
        }

        // ---- how it feels
        if known != health.version() {
            known = health.version();
            let checks = health.checks();
            let before = worst;
            (lights, worst) = (checks::rings(&checks), checks.iter().map(|check| check.state).max().unwrap_or(State::Good));
            if worst == State::Bad && before != State::Bad { fright = time + 7.; }
        }

        // ---- the conversation
        let (clicked, events) = bubble.listen();
        choice = clicked.or(choice);
        letters.extend(events.iter().filter_map(|event| if let Event::Letter(letter) = event { Some(*letter) } else { None }));
        let now = win::clock();
        if now != checked {
            checked = now;
            waiting.extend(brain.lock().unwrap().ring(now));
        }
        if menu { talk = Some(Talk::Menu); }
        if double { talk = Some(Talk::Ask(String::new(), String::new())); }
        let writing = matches!(talk, Some(Talk::Ask(..)));
        // It never cuts someone who is writing.
        if !waiting.is_empty() && !writing && !matches!(talk, Some(Talk::Remind(_))) {
            talk = Some(Talk::Remind(waiting.remove(0)));
            target = None;
        }
        if talk.is_none() && waiting.is_empty() {
            if let Some(news) = health.news() {
                if news.serious { fright = time + 7.; }
                if news.better { (mood, next, talk) = (Mood::Eating, time + 5., Some(Talk::Say("Merci".into(), format!("{} : {}", news.title, news.seen), time + 5.))); } else { talk = Some(Talk::Warn(news)); }
            }
        }
        let mut answer = None;
        let mut close = false;
        match &mut talk {
            Some(Talk::Say(_, _, until)) => close = time > *until,
            Some(Talk::Remind(task)) => if let Some(index) = choice {
                let change = match index { 0 => Change::Done, 1 => Change::Later(10), _ => Change::Later((9 * 60 - now.rem_euclid(1440)) + 1440) };
                brain.lock().unwrap().change(task.id, change, now)?;
                if change == Change::Done { mood = Mood::Happy; answer = Some(("Bravo".to_string(), "Je l’efface de ma tête".to_string())); } else { answer = Some(("D’accord".into(), "Je reviens te le dire".into())); }
                if change == Change::Done && task.repeat != brain::Repeat::Never { answer = Some(("Bravo".into(), "Je m’en souviens pour la prochaine fois".into())); }
            },
            Some(Talk::Warn(news)) => match choice {
                Some(0) => { win::open(news.page); close = true; }
                Some(_) => close = true,
                None => {}
            },
            Some(Talk::Menu) => match choice {
                Some(0) => answer = None,
                Some(1) => { mood = Mood::Asleep; target = None; next = time + 600.; close = true; }
                Some(2) => break,
                Some(_) => close = true,
                None => {}
            },
            Some(Talk::Ask(typed, problem)) => {
                for letter in char::decode_utf16(letters.iter().copied()).flatten() {
                    match letter {
                        '\u{8}' => { typed.pop(); problem.clear(); }
                        // Ctrl and backspace: the last word.
                        '\u{7f}' => { let cut = typed.trim_end().rfind(' ').map_or(0, |at| at + 1); typed.truncate(cut); }
                        '\u{1b}' => close = true,
                        '\r' => choice = Some(0),
                        letter if !letter.is_control() && typed.chars().count() < 200 => { typed.push(letter); problem.clear(); }
                        _ => {}
                    }
                }
                match choice {
                    Some(0) if !typed.trim().is_empty() => match brain.lock().unwrap().add(typed, now) {
                        Ok(task) => answer = Some((format!("Retenu : {}", task.text), task.due.map_or("Sans date : je ne te dérangerai pas".into(), |due| format!("Je te le rappelle {}", brain::say(due, now))))),
                        Err(message) => *problem = message,
                    },
                    Some(1) => close = true,
                    _ => {}
                }
            }
            None => {}
        }
        if matches!(talk, Some(Talk::Menu)) && choice == Some(0) { talk = Some(Talk::Ask(String::new(), String::new())); }
        if let Some((title, detail)) = answer { talk = Some(Talk::Say(title, detail, time + 4.)); }
        if close { talk = None; }
        if matches!(talk, Some(Talk::Ask(..))) && !writing && trial.play.is_empty() { bubble.surface.take_keyboard(); }

        // ---- whims
        let talking = talk.is_some();
        if talking { target = None; next = next.max(time + 2.); }
        if time > next && !flying && petted < 0.2 {
            let roll = dice.roll();
            if roll < 0.5 {
                target = Some(mix(ground[0] + unit, ground[2] - unit, dice.roll()));
                (mood, next) = (Mood::Walking, f32::MAX);
            } else {
                (mood, next) = if roll < 0.75 { (Mood::Happy, time + 5. + 8. * dice.roll()) } else if roll < 0.9 { (Mood::Calm, time + 6. + 8. * dice.roll()) } else { (Mood::Asleep, time + 20.) };
            }
        }
        if target.is_none() && mood == Mood::Walking { (mood, next) = (Mood::Happy, time + 3.); }
        let mut wanted = 0.12;
        if let Some(to) = target.filter(|_| !flying && petted < 0.4) {
            let way = to - x;
            wanted = 1.22 * way.signum();
            // It stands up and turns before it leaves.
            let ready = smooth(0.7, 0.98, pose.stance);
            x += way.signum() * (unit * 1.15 * ready * dt).min(way.abs());
            stride += 6.6 * ready * dt;
            if way.abs() < 2. { (target, mood, next) = (None, Mood::Happy, time + 3. + 6. * dice.roll()); }
        }
        let shown = if flying { Mood::Held } else if petted > 0.4 { Mood::Petted } else if matches!(talk, Some(Talk::Remind(_))) { Mood::Calling } else if time < fright { Mood::Scared } else if talking && mood == Mood::Asleep { Mood::Calm } else if mood == Mood::Happy && worst >= State::Weak { if worst == State::Bad { Mood::Sick } else { Mood::Calm } } else { mood };

        // ---- the body follows
        let ease = |rate: f32| 1. - (-rate * dt).exp();
        pose.approach(Pose::of(shown), ease(if flying { 12. } else { 4.2 }));
        turned = mix(turned, wanted, ease(5.));
        let toward = if target.is_some() { [0.; 2] } else { [(point[0] as f32 - x) / (unit * 5.), (y - unit * 1.6 - point[1] as f32) / (unit * 5.)].map(|value: f32| value.clamp(-1., 1.)) };
        for (value, aim) in look.iter_mut().zip(toward) { *value = mix(*value, aim, ease(6.)); }
        sway = mix(sway, if held { (-speed[0] / 2600.).clamp(-0.55, 0.55) } else { 0. }, ease(9.));
        let alive = pose.alive(shown, time, stride, look, sway);
        for (ring, light) in rings.iter_mut().zip(lights) { *ring = mix(*ring, light, ease(3.)); }
        dull = mix(dull, if worst == State::Bad { 0.5 } else { 0. }, ease(1.5));
        // On four legs its tail is long: the picture slides to keep the whole body inside.
        let shift = 0.95 * turned.sin() * alive.stance;
        painter.draw(size, &View { pose: &alive, mood: shown, time, turned, look, rings, shift, dull, glow: if worst == State::Bad { [1.2, 0.12, 0.06] } else { [1., 0.55, 0.16] }, layers: 14 }, body.pixels())?;
        body.show([(x - shift * unit - size[0] as f32 / 2.).round() as i32, (y - size[1] as f32 * (1. - FLOOR) + unit * 0.03).round() as i32], 1.);

        // ---- the bubble follows the head
        let words = talk.as_ref().map(|talk| match talk {
            Talk::Say(title, detail, _) => Words { title: title.clone(), detail: detail.clone(), ..Default::default() },
            Talk::Remind(task) => Words { title: task.text.clone(), detail: task.due.map(|due| if now - due < 2 { "C’est maintenant".into() } else { format!("Prévu {}", brain::say(due, now)) }).unwrap_or_default(), buttons: vec!["C’est fait", "Dans 10 min", "Demain"], ..Default::default() },
            Talk::Warn(news) => Words { title: news.title.into(), detail: news.seen.clone(), buttons: vec!["Réparer", "Plus tard"], ..Default::default() },
            Talk::Menu => Words { title: "Que veux-tu faire ?".into(), buttons: vec!["Retenir une tâche", "Dormir", "Partir", "Rien"], ..Default::default() },
            Talk::Ask(typed, problem) => {
                let found = brain::understand(typed, now);
                let detail = if !problem.is_empty() { problem.clone() } else if typed.trim().is_empty() { "Écris-le comme tu le dirais".into() } else { found.due.map_or("Ajoute un jour ou une heure si tu veux un rappel".into(), |due| format!("Rappel {}{}", brain::say(due, now), match found.repeat { brain::Repeat::Never => "", brain::Repeat::Daily => ", puis tous les jours", brain::Repeat::Workdays => ", puis en semaine", brain::Repeat::Weekly => ", puis chaque semaine", brain::Repeat::Monthly => ", puis chaque mois" })) };
                Words { title: "Qu’est-ce que je dois retenir ?".into(), detail, typed: Some(typed.clone()), buttons: vec!["Retiens-le", "Annuler"] }
            }
        });
        if let Some(words) = &words {
            bubble.opacity = mix(bubble.opacity, 1., ease(12.));
            bubble.show(words, [x, y - unit * 2.42 + 6. * zoom * (1. - bubble.opacity)], ground, time % 1. < 0.55)?;
        } else if bubble.surface.shown() { bubble.hide(); }

        if let Some(folder) = trial.photos.as_ref().filter(|_| time as i32 > photo) {
            photo = time as i32;
            for (name, surface) in [("panda", &mut body), ("bulle", &mut bubble.surface)] {
                if !surface.shown() { continue; }
                let [w, h] = surface.size;
                std::fs::write(folder.join(format!("{photo:03}-{name}-{w}x{h}.raw")), surface.pixels())?;
            }
            println!("{photo}s {shown:?} travail={:.1}ms", begin.elapsed().as_secs_f32() * 1000.);
        }
        // Thirty pictures a second when it moves, twenty when it sits, ten when it sleeps.
        let quick = target.is_some() || flying || petted > 0. || writing || matches!(shown, Mood::Calling | Mood::Scared) || (turned - wanted).abs() > 0.05;
        let pause = if quick { 33 } else if shown == Mood::Asleep && !talking { 100 } else { 50 };
        std::thread::sleep(Duration::from_millis(pause).saturating_sub(begin.elapsed()));
    }
    Ok(())
}
