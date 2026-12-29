//! The life of the panda on the desktop: what it wants, what it feels, and what it says.

use super::{body::{mix, smooth, Mood, Pose, RINGS}, bubble::{Bubble, Form, Words, Zone}, draft::{Draft, Part}, gl::Raw, motion::{self, Mover, Place, Spot, Step}, paint::{Painter, View, SPAN}, sparks::{Sign, Sparks}, surface::{self, Event, Surface}, tray::{Face, Tray}, world};
use crate::{brain::{self, Brain, Change, Moment, Task}, advice, checks::{self, Check, State}, health::{Health, News}, sound, win};
use std::{cell::Cell, f32::consts::FRAC_PI_2, io, path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};

#[link(name = "user32")]
extern "system" {
    fn GetDpiForSystem() -> u32;
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    fn GetLastInputInfo(info: *mut [u32; 2]) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetTickCount() -> u32; }
#[link(name = "shell32")]
extern "system" { fn SHQueryUserNotificationState(state: *mut i32) -> i32; }

/// What the tests can ask. `limit`: ends after this time. `photos`: a folder where the panda puts pictures of itself.
#[derive(Default)]
pub struct Trial {
    pub limit: Option<Duration>,
    pub photos: Option<PathBuf>,
    pub play: Vec<(f32, Act)>,
    /// Acts as if someone was always there.
    pub awake: bool,
}

/// One step of a test.
#[derive(Clone)]
pub enum Act { Be(Mood), Climb, Down, Type(String), Touch(Zone), Menu }

/// Opens the big window at one of its pages.
pub type OpenPage = Box<dyn Fn(&str)>;

#[derive(Default)]
pub struct Options {
    /// Rung when the program is started a second time.
    pub bell: Option<win::Bell>,
    pub trial: Trial,
    pub window: Option<OpenPage>,
}

/// The heights that can be chosen, in points of a normal screen. A baby is a little under, an adult a little over.
const SIZES: [f32; 6] = [76., 98., 122., 146., 172., 200.];
const USUAL: usize = 2;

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
enum Talk { Say(String, String, f32), Remind(Task), Warn(News), /** Something to repair, until this time. */ Worry(Check, f32), Ask(Draft), Menu, Settings, Tasks }

/// 2 and 3: a film or a game fills the screen. 4: a presentation.
fn screen_state() -> i32 {
    let mut state = 0;
    // SAFETY: writes one number.
    if unsafe { SHQueryUserNotificationState(&mut state) } == 0 { state } else { 0 }
}

/// Seconds since the person last touched the mouse or the keyboard.
fn alone() -> f32 {
    let mut info = [8u32, 0];
    // SAFETY: the structure is two numbers, and announces its size.
    unsafe { GetLastInputInfo(&mut info); GetTickCount().wrapping_sub(info[1]) as f32 / 1000. }
}

/// A reaction that lasts a moment, over what the panda was doing.
#[derive(Clone, Copy)]
struct Reaction { mood: Mood, until: f32 }

pub fn run(options: Options, brain: Arc<Mutex<Brain>>, health: Health) -> io::Result<()> {
    // SAFETY: no pointer. -4: real points of each screen, so that nothing is blurred.
    unsafe { SetProcessDpiAwarenessContext(-4) };
    let hidden = Surface::new()?;
    let mut body = Surface::new()?;
    let mut painter = hidden.with_dc(Painter::new)?;
    // SAFETY: no argument.
    let zoom = unsafe { GetDpiForSystem() } as f32 / 96.;
    let mut bubble = Bubble::new(zoom)?;
    // The place of its height in the list, then the length of one unit of its body on the screen.
    let mut size = SIZES.iter().position(|size| *size >= health.size()).filter(|_| health.size() > 0.).unwrap_or(USUAL);
    let length = |size: usize, growth: f32| SIZES[size] * zoom / 2.35 * mix(0.84, 1.08, growth);
    let mut growth = health.growth();
    let mut unit = length(size, growth);
    let mut side = 0;
    let (mut tray, mut told) = (Tray::new(body.window), u64::MAX);
    // The person sent it away: only the icon stays.
    let mut hiding = false;
    let icons = world::watch_icons(zoom);

    let trial = options.trial;
    let start = Instant::now();
    let mut dice = Dice((win::clock() as u32).wrapping_mul(std::process::id()) | 1);
    let ground = surface::free(surface::cursor());
    let mut mover = Mover::new(mix(ground[0], ground[2], 0.72), ground[3], unit);
    let mut ledges = vec![];
    let mut looked = f32::MIN;
    let mut mood = Mood::Happy;
    let reaction: Cell<Option<Reaction>> = Cell::new(None);
    let (mut pose, mut turned, mut roll, mut look, mut stride, mut sway) = (Pose::of(Mood::Happy), 0.12f32, 0f32, [0f32; 2], 0f32, 0f32);
    let (mut next, mut petted, mut held, mut pressed, mut grip, mut carried) = (3f32, 0f32, false, false, [0f32; 2], [0f32; 2]);
    let (mut squash, mut spring, mut hop, mut hop_speed) = (0f32, 0f32, 0f32, 0f32);
    let (mut pokes, mut poked, mut press_place) = (0, f32::MIN, [0; 2]);
    let (mut last, mut mouse, mut played, mut photo) = (Instant::now(), surface::cursor(), 0, 0);
    let mut sparks = Sparks::default();
    let mut talk: Option<Talk> = None;
    let mut before: Raw = std::ptr::null_mut();
    let (mut asked, mut writing_for) = (false, 0f32);
    let mut checked = i64::MIN;
    let mut waiting: Vec<Task> = vec![];
    let mut rung = f32::MIN;
    let (mut known, mut lights, mut worst) = (u64::MAX, [1f32; RINGS], State::Good);
    let mut rings = [1f32; RINGS];
    let mut dull = 0f32;
    let mut away = false;
    // It waits a little before it speaks of its worries: the person has just arrived.
    let (mut speak, mut named): (f32, Vec<&'static str>) = (40., vec![]);

    loop {
        surface::listen();
        let begin = Instant::now();
        if trial.limit.is_some_and(|limit| start.elapsed() > limit) { break; }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = begin;
        let time = start.elapsed().as_secs_f32();
        let now = win::clock();
        // The clock is read at every picture: a reminder comes in the first instant of its minute.
        if now != checked {
            checked = now;
            waiting.extend(brain.lock().unwrap().ring(now));
            growth = health.growth();
            told = u64::MAX;
        }
        if told != health.version() {
            told = health.version();
            let (face, tip) = match health.troubles() {
                [0, 0] => (Face::Well, "je me sens bien".into()),
                [0, weak] => (Face::Worried, format!("{weak} chose{} à réparer", if weak > 1 { "s" } else { "" })),
                [bad, _] => (Face::Afraid, format!("{bad} danger{}", if bad > 1 { "s" } else { "" })),
            };
            tray.show(face, &format!("Vulnagotchi : {tip}"));
        }
        let wanted = length(size, growth);
        if side == 0 || (wanted - unit).abs() > 0.2 {
            // A hop hides the change of size.
            if side > 0 { hop_speed = 4.; }
            (unit, mover.unit) = (wanted, wanted);
            side = (unit * SPAN) as i32 & !1;
            body.resize([side, side])?;
        }
        let mut called = false;
        let mut forest = options.bell.as_ref().is_some_and(win::Bell::rang);
        for event in body.calls() { match event { Event::Icon(true) => called = true, Event::Icon(false) => forest = true, _ => { tray.again(); told = u64::MAX; } } }
        if forest { if let Some(window) = &options.window { window(""); } }
        hiding &= !(called || forest);
        let state = if trial.play.is_empty() { screen_state() } else { 0 };
        let reminding = matches!(talk, Some(Talk::Remind(_))) || !waiting.is_empty();
        // Sent away, it still comes to say that something is dangerous, and goes back afterwards.
        let gone = hiding && !reminding && !matches!(talk, Some(Talk::Warn(_))) && !health.alarm();
        // During a film or a game it leaves, and only comes back for a reminder. Never in a presentation.
        if state == 4 || (matches!(state, 2 | 3) && !reminding) || gone {
            body.hide();
            bubble.hide();
            std::thread::sleep(Duration::from_millis(200));
            continue;
        }

        let point = surface::cursor();
        let moved = (point[0] - mouse[0]).abs() + (point[1] - mouse[1]).abs();
        mouse = point;
        let (mut touched, mut double, mut menu, mut poke) = (false, false, called, false);
        for event in body.events() {
            match event {
                Event::Press(_) => { pressed = true; press_place = point; }
                Event::Release => { poke |= pressed && (point[0] - press_place[0]).abs() + (point[1] - press_place[1]).abs() < 6; pressed = false; }
                Event::Double(_) => double = true,
                Event::Right => menu = true,
                Event::Move(_) => touched = true,
                _ => {}
            }
        }
        let ground = surface::free([mover.x as i32, (mover.y - unit) as i32]);
        if time - looked > 0.12 {
            looked = time;
            ledges = world::ledges(&world::windows(), &icons.lock().unwrap(), ground, unit);
        }
        let react = |mood: Mood, seconds: f32| reaction.set(Some(Reaction { mood, until: time + seconds }));

        // ---- in the hand of the person
        pressed &= surface::button_down();
        let dragged = pressed && (held || (point[0] - press_place[0]).abs() + (point[1] - press_place[1]).abs() > 6);
        if dragged {
            if !held { grip = [mover.x - point[0] as f32, mover.y - point[1] as f32]; mover.fall([0.; 2]); }
            let aim = [point[0] as f32 + grip[0], point[1] as f32 + grip[1]];
            let speed = [(aim[0] - mover.x) / dt.max(0.01), (aim[1] - mover.y) / dt.max(0.01)];
            for (value, new) in carried.iter_mut().zip(speed) { *value = mix(*value, new, 0.5); }
            (mover.x, mover.y) = (aim[0], aim[1]);
        } else if held {
            mover.release(carried.map(|value| value.clamp(-2200., 2200.)), &ledges);
            carried = [0.; 2];
        }
        held = dragged;

        // ---- its body answers
        if !held {
            let ready = smooth(0.7, 0.98, pose.stance) > 0.5 && (turned - 1.22 * mover.way).abs() < 0.35;
            match mover.update(dt, ready, &ledges, ground) {
                // The window has gone: nothing under its feet.
                Some(motion::Event::Lost) => react(Mood::Surprised, 0.5),
                Some(motion::Event::Landed(speed)) => {
                    spring += (speed / unit * 0.12).min(5.);
                    if speed > unit * 38. {
                        react(Mood::Dizzy, 3.2);
                        for _ in 0..5 { sparks.add(Sign::Star, [0., 1.9], || dice.roll()); }
                    }
                }
                _ => {}
            }
        }
        // ---- strokes: the mouse moves over it without pressing
        petted = if touched && !pressed && moved > 2 { (petted + dt * 2.2).min(1.6) } else { (petted - dt * 0.7).max(0.) };
        if poke {
            pokes = if time - poked < 1.4 { pokes + 1 } else { 1 };
            poked = time;
            if pokes >= 3 { react(Mood::Tickled, 1.6); } else { react(Mood::Surprised, 0.9); }
            if hop <= 0. && !mover.flying() { hop_speed = if pokes >= 3 { 2.2 } else { 4.2 }; }
        }

        // ---- the test plays its part
        let (mut letters, mut touches): (Vec<u16>, Vec<Zone>) = (vec![], vec![]);
        while let Some((_, act)) = trial.play.get(played).filter(|(when, _)| time > *when) {
            played += 1;
            next = f32::MAX;
            match act.clone() {
                Act::Be(chosen) => { mood = chosen; mover.steps.clear(); }
                Act::Climb => mover.steps = ledges.iter().filter(|ledge| matches!(ledge.spot, Spot::Window(_))).find_map(|ledge| [-1f32, 1.].into_iter().enumerate().find(|(index, _)| ledge.sides[*index]).map(|(_, side)| Step::Climb(ledge.spot, side))).into_iter().collect(),
                Act::Down => mover.steps = vec![Step::Down(1.)],
                Act::Type(text) => letters.extend(text.encode_utf16()),
                Act::Touch(zone) => touches.push(zone),
                Act::Menu => menu = true,
            }
        }

        // ---- how it feels
        if known != health.version() {
            known = health.version();
            let checks = health.checks();
            let old = worst;
            (lights, worst) = (checks::rings(&checks), checks.iter().map(|check| check.state).max().unwrap_or(State::Good));
            if worst == State::Bad && old != State::Bad { react(Mood::Scared, 7.); hop_speed = 4.; }
        }

        // ---- the conversation
        let (zones, events) = bubble.listen();
        touches.extend(zones);
        if menu { talk = Some(Talk::Menu); }
        if double { talk = Some(Talk::Ask(Draft::default())); }
        let writing = matches!(talk, Some(Talk::Ask(_)));
        // It never cuts someone who is writing.
        if !waiting.is_empty() && !writing && !matches!(talk, Some(Talk::Remind(_))) {
            talk = Some(Talk::Remind(waiting.remove(0)));
            (rung, hop_speed) = (f32::MIN, 5.);
        }
        if talk.is_none() {
            if let Some(news) = health.news() {
                if news.serious { react(Mood::Scared, 7.); hop_speed = 4.; }
                if news.better { react(Mood::Eating, 6.); talk = Some(Talk::Say("Merci".into(), format!("{} : {}", news.title, news.seen), time + 5.)); } else { talk = Some(Talk::Warn(news)); }
            }
        }
        if talk.is_none() {
            if let Some(age) = health.grew(now) {
                react(Mood::Joy, 3.);
                hop_speed = 5.;
                for _ in 0..8 { sparks.add(Sign::Star, [0., 2.], || dice.roll()); }
                talk = Some(Talk::Say("J’ai grandi".into(), format!("Je suis {age}, grâce à toi"), time + 8.));
            }
        }
        // It reminds of what is left to repair: a few times a day, one thing at a time, never to an empty chair.
        if talk.is_none() && mood != Mood::Asleep && time > speak && trial.play.is_empty() {
            speak = time + 60.;
            if !health.resting(now) && !health.pretending() && alone() < 60. {
                if let Some(check) = health.worry(&named) {
                    if named.contains(&check.id) { named.clear(); }
                    named.push(check.id);
                    health.rest(now + 180);
                    react(Mood::Calling, 2.4);
                    hop_speed = 4.;
                    talk = Some(Talk::Worry(check, time + 45.));
                }
            }
        }
        // The notes sound again after one minute, then every five, until someone answers.
        if matches!(talk, Some(Talk::Remind(_))) && time > rung {
            sound::ring();
            rung = time + if rung == f32::MIN { 60. } else { 300. };
            hop_speed = 5.;
        }
        let button = touches.iter().find_map(|zone| if let Zone::Button(index) = zone { Some(*index) } else { None });
        let mut following: Option<Option<Talk>> = None;
        let say = |title: &str, detail: &str| Some(Some(Talk::Say(title.into(), detail.into(), time + 4.)));
        match &mut talk {
            Some(Talk::Say(_, _, until)) => if time > *until || button.is_some() { following = Some(None); },
            Some(Talk::Remind(task)) => if let Some(index) = button {
                let change = match index { 0 => Change::Done, 1 => Change::Later(10), _ => Change::Later((9 * 60 - now.rem_euclid(1440)) + 1440) };
                brain.lock().unwrap().change(task.id, change, now)?;
                following = if change != Change::Done { say("D’accord", &format!("Je reviens {}", brain::say(now + if index == 1 { 10 } else { (9 * 60 - now.rem_euclid(1440)) + 1440 }, now))) } else {
                    react(Mood::Joy, 1.7);
                    hop_speed = 5.5;
                    for _ in 0..6 { sparks.add(Sign::Star, [0., 2.], || dice.roll()); }
                    say("Bravo", if task.repeat == brain::Repeat::Never { "Je l’efface de ma tête" } else { "Je m’en souviens pour la prochaine fois" })
                };
            },
            Some(Talk::Warn(news)) => if let Some(index) = button {
                if index == 0 { win::open(news.page); }
                following = Some(None);
            },
            Some(Talk::Worry(check, until)) => match button {
                Some(0) => { if let Some(window) = &options.window { window(&format!("anneau/{}", check.ring + 1)); } following = Some(None); }
                Some(1) => { win::open(check.page); following = Some(None); }
                Some(2) => { health.rest(now - now.rem_euclid(1440) + 1440 + 9 * 60); following = say("D’accord", "Je t’en reparle demain"); }
                Some(_) => following = Some(None),
                None => if time > *until { following = Some(None); },
            },
            Some(Talk::Tasks) => if let Some(index) = button {
                if let (1, Some(window)) = (index, &options.window) { window("cerveau"); }
                following = Some((index == 0).then(|| Talk::Ask(Draft::default())));
            },
            Some(Talk::Menu) => match button {
                Some(0) => following = Some(Some(Talk::Ask(Draft::default()))),
                Some(1) => following = Some(Some(Talk::Tasks)),
                Some(2) => { if let Some(window) = &options.window { window(""); } following = Some(None); }
                Some(3) => following = match health.worry(&named) {
                    Some(check) => {
                        if named.contains(&check.id) { named.clear(); }
                        named.push(check.id);
                        Some(Some(Talk::Worry(check, f32::MAX)))
                    }
                    None => { react(Mood::Joy, 1.5); say("Je me sens bien", "Rien à réparer chez toi") }
                },
                Some(4) => { react(Mood::Yawning, 1.8); mood = Mood::Asleep; mover.steps.clear(); next = time + 600.; following = Some(None); }
                Some(5) => following = Some(Some(Talk::Settings)),
                Some(6) => break,
                Some(_) => following = Some(None),
                None => {}
            },
            Some(Talk::Settings) => match button {
                Some(index @ (0 | 1)) => {
                    size = if index == 0 { size.saturating_sub(1) } else { (size + 1).min(SIZES.len() - 1) };
                    health.resize(SIZES[size]);
                }
                Some(2) => {
                    let wanted = !win::comes_with_windows();
                    following = match win::come_with_windows(wanted) { Ok(()) if wanted => say("D’accord", "Je viendrai chaque fois que tu allumes le PC"), Ok(()) => say("D’accord", "Je ne viendrai que si tu m’appelles"), Err(_) => say("Windows a refusé", "Rien n’a changé") };
                }
                Some(3) => { hiding = true; following = Some(None); }
                Some(_) => following = Some(Some(Talk::Menu)),
                None => {}
            },
            Some(Talk::Ask(draft)) => {
                for event in events {
                    match event {
                        Event::Letter(letter) => letters.push(letter),
                        Event::Key(key) => { let up = key == 0x26; match draft.focus { Part::Hour => draft.touch(if up { Part::HourUp } else { Part::HourDown }, now), Part::Minute => draft.touch(if up { Part::MinuteUp } else { Part::MinuteDown }, now), _ => {} } }
                        _ => {}
                    }
                }
                for zone in &touches { if let Zone::Part(part) = zone { draft.touch(*part, now); } }
                let mut save = button == Some(0);
                for letter in char::decode_utf16(letters.iter().copied()).flatten() {
                    match letter {
                        '\u{1b}' => following = Some(None),
                        '\r' => save = true,
                        '\t' => draft.next(surface::shift_down(), now),
                        // Ctrl and V
                        '\u{16}' => for letter in surface::pasted().chars() { draft.letter(letter, now); },
                        letter => draft.letter(letter, now),
                    }
                }
                if button == Some(1) { following = Some(None); }
                if save {
                    let made = brain.lock().unwrap().add_at(draft.result(now), now);
                    match made {
                        Ok(task) => { react(Mood::Joy, 1.2); hop_speed = 4.; following = say(&format!("Retenu : {}", task.text), &task.due.map_or("Sans heure : je ne te dérangerai pas".into(), |due| format!("Je te le rappelle {}", brain::say(due, now)))); }
                        Err(message) => draft.problem = message,
                    }
                }
            }
            None => {}
        }
        if let Some(new) = following { talk = new; }
        let asking = matches!(talk, Some(Talk::Ask(_)));
        if asking && !asked { (before, writing_for) = (surface::front(), 0.); }
        if !asking && asked { bubble.surface.give_keyboard(before); }
        asked = asking;

        // ---- whims
        let talking = talk.is_some();
        let climbing = matches!(mover.place, Place::Wall(..) | Place::Leap { .. });
        if talking && !climbing { mover.steps.clear(); next = next.max(time + 2.); }
        let idle = if trial.play.is_empty() && !trial.awake { alone() } else { 0. };
        if idle > 300. && !away && mover.still() { away = true; react(Mood::Yawning, 1.8); mood = Mood::Asleep; next = f32::MAX; }
        if away && idle < 5. { away = false; react(Mood::Stretching, 1.6); mood = Mood::Happy; next = time + 4.; }
        if time > next && mover.still() && !held && petted < 0.2 && reaction.get().is_none() {
            let choice = dice.roll();
            mood = Mood::Happy;
            // The pointer rests near it, at its height: a toy.
            let toy = (point[0] as f32 - mover.x).abs() < unit * 9. && (mover.y - point[1] as f32).abs() < unit * 3. && moved == 0;
            if toy && choice < 0.4 {
                let to = point[0] as f32 - unit * 0.9 * (point[0] as f32 - mover.x).signum();
                (mover.steps, mover.hurry, next) = (vec![Step::Go(to)], true, time + 6.);
                mood = Mood::Reaching;
            } else if choice < 0.66 {
                mover.steps = motion::plan(&mover, &ledges, ground, &mut || dice.roll());
                mover.hurry = dice.roll() < 0.3;
                next = time + 2.5 + 5. * dice.roll();
            } else if choice < 0.73 { react(Mood::Grooming, 4.); next = time + 5.; }
            else if choice < 0.78 { react(Mood::Stretching, 1.7); next = time + 3.; }
            else if choice < 0.86 { react(Mood::Eating, 6.); next = time + 8.; }
            else if choice < 0.95 { mood = Mood::Calm; next = time + 5. + 6. * dice.roll(); }
            else { react(Mood::Yawning, 1.8); mood = Mood::Asleep; next = time + 25.; }
        }
        if reaction.get().is_some_and(|now| time > now.until) { reaction.set(None); }

        let walking = mover.way != 0. && matches!(mover.place, Place::On(_));
        let shown = if held { Mood::Held } else {
            match (&mover.place, reaction.get()) {
                (Place::Air, _) => Mood::Held,
                (Place::Leap { .. }, _) => Mood::Leaping,
                (Place::Wall(..), _) => Mood::Climbing,
                _ if mover.crouch > 0. => Mood::Crouching,
                (_, Some(reaction)) if !walking => reaction.mood,
                _ if petted > 0.4 => Mood::Petted,
                _ if walking => Mood::Walking,
                _ => match (&talk, mood) {
                    (Some(Talk::Remind(_)), _) => Mood::Calling,
                    (Some(_), Mood::Asleep) => Mood::Calm,
                    (_, Mood::Happy) if worst == State::Bad => Mood::Sick,
                    (_, Mood::Happy) if worst == State::Weak => Mood::Calm,
                    _ => mood,
                },
            }
        };

        // ---- the body follows
        let ease = |rate: f32| 1. - (-rate * dt).exp();
        let quick = matches!(shown, Mood::Held | Mood::Surprised | Mood::Leaping | Mood::Crouching | Mood::Joy | Mood::Climbing);
        pose.approach(Pose::of(shown), ease(if quick { 13. } else { 5. }));
        let (wanted, wanted_roll) = match mover.place {
            Place::Wall(_, side) => (-1.22 * side * mover.up, -side * FRAC_PI_2),
            // During a jump to a wall it already turns to land on its paws.
            Place::Leap { ref end, time, length, .. } => match **end { Place::Wall(_, side) => (-1.22 * side, -side * FRAC_PI_2 * smooth(0.3, 1., time / length)), _ => (1.22 * mover.way, 0.) },
            _ => (if mover.way != 0. { 1.22 * mover.way } else if shown == Mood::Stretching { 0.95 } else { 0.12 }, 0.),
        };
        turned = mix(turned, wanted, ease(8.));
        roll = mix(roll, wanted_roll, ease(if climbing { 16. } else { 9. }));
        stride += dt * match shown { Mood::Walking => if mover.runs { 15. } else { 9. }, Mood::Climbing => 11., _ => 0. };
        let busy = mover.way != 0. || climbing;
        let toward = if busy { [0.; 2] } else { [(point[0] as f32 - mover.x) / (unit * 5.), (mover.y - unit * 1.6 - point[1] as f32) / (unit * 5.)].map(|value: f32| value.clamp(-1., 1.)) };
        for (value, aim) in look.iter_mut().zip(toward) { *value = mix(*value, aim, ease(6.)); }
        sway = mix(sway, if held { (-carried[0] / 2600.).clamp(-0.55, 0.55) } else if mover.place == Place::Air { (mover.speed[0] / 2600.).clamp(-0.5, 0.5) } else if petted > 0.4 { 0.12 * look[0].signum() } else { 0. }, ease(9.));
        // Its body is a spring: it flattens when it lands, and hops when it is surprised.
        spring += (-squash * 260. - spring * 17.) * dt;
        squash = (squash + spring * dt).clamp(-0.2, 0.34);
        if hop > 0. || hop_speed > 0. {
            hop_speed -= 26. * dt;
            hop += hop_speed * dt;
            if hop <= 0. { spring += 2.4; (hop, hop_speed) = (0., 0.); }
        }
        match shown {
            Mood::Petted => sparks.often(Sign::Heart, 0.45, dt, [0., 2.05], || dice.roll()),
            Mood::Asleep => sparks.often(Sign::Sleep, 1.5, dt, [0.75, 1.6], || dice.roll()),
            Mood::Dizzy => sparks.often(Sign::Star, 0.35, dt, [0., 2.1], || dice.roll()),
            Mood::Scared => sparks.often(Sign::Drop, 0.3, dt, [0., 2.], || dice.roll()),
            Mood::Eating => sparks.often(Sign::Crumb, 0.22, dt, [0., 1.1], || dice.roll()),
            _ => {}
        }
        sparks.update(dt);
        let alive = pose.alive(shown, time, stride, look, sway);
        for (ring, light) in rings.iter_mut().zip(lights) { *ring = mix(*ring, light, ease(3.)); }
        dull = mix(dull, if worst == State::Bad { 0.5 } else { 0. }, ease(1.5));
        // On four legs its tail is long: the body slides to stay in the middle.
        let shift = if climbing { 0.5 } else { 0.95 } * turned.sin() * alive.stance;
        let on_ground = matches!(mover.place, Place::On(_)) && !held;
        painter.draw([side, side], &View { pose: &alive, mood: shown, time, turned, look, rings, shift, roll, squash: squash + (mover.crouch * 0.6).min(0.2), shade: if on_ground { 1. - (hop * 1.5).min(0.8) } else { 0. }, bamboo: shown == Mood::Eating, dull, glow: if worst == State::Bad { [1.2, 0.12, 0.06] } else { [1., 0.55, 0.16] }, layers: 14, growth }, body.pixels())?;
        sparks.draw(body.pixels(), [side, side], unit);
        // The slide of the body is taken back here, so that its feet stay where they are.
        let (s, c) = roll.sin_cos();
        let place = [mover.x - shift * c * unit - side as f32 / 2., mover.y + shift * s * unit - hop * unit - side as f32 / 2.];
        body.show(place.map(|value| value.round() as i32), 1.);

        // ---- the bubble follows the head
        let words = talk.as_ref().map(|talk| match talk {
            Talk::Say(title, detail, _) => Words { title: title.clone(), detail: detail.clone(), ..Default::default() },
            Talk::Remind(task) => Words { title: task.text.clone(), detail: task.due.map(|due| if now - due < 2 { "C’est l’heure".into() } else { format!("Prévu {}", brain::say(due, now)) }).unwrap_or_default(), buttons: vec!["C’est fait", "Dans 10 min", "Demain"], ..Default::default() },
            Talk::Warn(news) => Words { title: news.title.into(), detail: news.seen.clone(), buttons: vec!["Réparer", "Plus tard"], ..Default::default() },
            Talk::Worry(check, _) => {
                let advice = advice::about(check.id);
                let time = format!("{} min{}", advice.minutes, if advice.restart { ", avec un redémarrage" } else { "" });
                Words { title: advice.say.into(), detail: format!("{} : {}\nPour réparer : {time}", check.title, check.seen), buttons: vec!["Explique-moi", "Réparer", "Demain", "Fermer"], ..Default::default() }
            }
            Talk::Menu => Words { title: "Que veux-tu faire ?".into(), buttons: vec!["Retenir une tâche", "Mes tâches", "Ma forêt", "Comment tu vas ?", "Dormir", "Réglages", "Partir", "Rien"], ..Default::default() },
            Talk::Settings => Words { title: "Comment tu me veux ?".into(), detail: format!("Ma taille : {} sur {}\nCaché, je reste près de l’horloge et je reviens pour tes rappels", size + 1, SIZES.len()), buttons: vec!["Plus petit", "Plus grand", if win::comes_with_windows() { "Ne plus venir avec Windows" } else { "Venir avec Windows" }, "Te cacher", "Retour"], ..Default::default() },
            Talk::Tasks => Words { title: "Dans ma tête".into(), detail: list(&brain.lock().unwrap(), now), buttons: vec!["Retenir une tâche", "Voir mon cerveau", "Fermer"], ..Default::default() },
            Talk::Ask(draft) => {
                let detail = if !draft.problem.is_empty() { draft.problem.clone() } else { match draft.due() { None => "Choisis une heure pour que je te le rappelle".into(), Some(due) if due <= now => "Cette heure est déjà passée".into(), Some(due) => format!("Rappel {}", brain::say(due, now)) } };
                let [day, ..] = draft.when.unwrap_or([0; 3]);
                Words { title: "Qu’est-ce que je dois retenir ?".into(), detail, form: Some(Form { typed: draft.typed.clone(), day: if draft.when.is_some() { brain::short_day(day, now.div_euclid(1440)) } else { "Quel jour ?".into() }, clock: draft.when.map(|[_, hour, minute]| [hour, minute]), repeat: draft.repeat_name(), focus: draft.focus }), buttons: vec!["Retiens-le", "Annuler"] }
            }
        });
        if let Some(words) = &words {
            bubble.opacity = mix(bubble.opacity, 1., ease(12.));
            let caret = time % 1. < 0.55 && (bubble.surface.has_keyboard() || !trial.play.is_empty());
            bubble.show(words, [mover.x, mover.y - unit * mix(2.46, 2.26, growth) + 6. * zoom * (1. - bubble.opacity)], mover.y + 4. * zoom, ground, caret)?;
            // Once it is on the screen, it takes the keyboard. Windows can refuse at first, so it insists for a second.
            if asking && trial.play.is_empty() && writing_for < 1. { writing_for += dt; bubble.surface.take_keyboard(); if bubble.surface.has_keyboard() { writing_for = 1.; } }
        } else if bubble.surface.shown() { bubble.hide(); }

        if let Some(folder) = trial.photos.as_ref().filter(|_| (time * 2.) as i32 > photo) {
            photo = (time * 2.) as i32;
            for (name, surface) in [("panda", &mut body), ("bulle", &mut bubble.surface)] {
                if !surface.shown() { continue; }
                let [w, h] = surface.size;
                std::fs::write(folder.join(format!("{photo:03}-{name}-{w}x{h}.raw")), surface.pixels())?;
            }
            println!("{photo:03} {shown:?} x={:.0} y={:.0} place={:?} travail={:.1}ms", mover.x, mover.y, mover.spot(), begin.elapsed().as_secs_f32() * 1000.);
        }
        // Thirty pictures a second when it moves, twenty when it sits, ten when it sleeps.
        let lively = held || mover.flying() || busy || petted > 0. || asking || hop > 0. || reaction.get().is_some() || matches!(shown, Mood::Calling) || (turned - wanted).abs() > 0.05;
        let pause = if lively { 33 } else if shown == Mood::Asleep && !talking { 100 } else { 50 };
        std::thread::sleep(Duration::from_millis(pause).saturating_sub(begin.elapsed()));
    }
    Ok(())
}

/// The next tasks, one per line.
fn list(brain: &Brain, now: Moment) -> String {
    let mut tasks: Vec<&Task> = brain.tasks.iter().filter(|task| task.done.is_none()).collect();
    tasks.sort_by_key(|task| task.due.unwrap_or(i64::MAX));
    if tasks.is_empty() { return "Rien à retenir pour l’instant".into(); }
    let more = tasks.len().saturating_sub(6);
    let mut lines: Vec<String> = tasks.iter().take(6).map(|task| task.due.map_or(task.text.clone(), |due| format!("{}, {}", task.text, brain::say(due, now)))).collect();
    if more > 0 { lines.push(format!("et {more} de plus")); }
    lines.join("\n")
}
