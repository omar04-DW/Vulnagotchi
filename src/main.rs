//! Vulnagotchi: a baby red panda that feels how well the computer is protected.

mod brain;
mod checks;
mod health;
mod json;
mod pet;
mod signature;
mod sound;
mod store;
mod win;

use std::{path::PathBuf, sync::{Arc, Mutex}, time::Duration};

/// A short life written in advance, for the tests.
fn trial(photos: PathBuf) -> pet::Trial {
    use pet::{Act::*, Mood::*, Part, Zone};
    pet::Trial {
        awake: true, limit: Some(Duration::from_secs(27)), photos: Some(photos),
        play: vec![(0.6, Climb), (10.6, Be(Eating)), (12.2, Be(Stretching)), (13.4, Be(Joy)), (14.4, Down), (20., Menu), (21., Touch(Zone::Button(0))), (21.6, Type("sortir le chien".into())), (22.6, Touch(Zone::Part(Part::HourUp))), (22.7, Touch(Zone::Part(Part::Hour))), (22.8, Type("1847".into())), (24.1, Touch(Zone::Button(0))), (25.5, Menu), (25.6, Touch(Zone::Button(1)))],
    }
}

fn main() {
    let brain = Arc::new(Mutex::new(brain::Brain::open(store::home().join("cerveau.json"))));
    let health = health::Health::open(store::home().join("vie.json"), win::clock());
    health.watch();
    let mut options = pet::Options { trial: std::env::var_os("VULNAGOTCHI_TRIAL").map(|folder| trial(folder.into())).unwrap_or_default(), ..Default::default() };
    options.trial.awake |= std::env::var_os("VULNAGOTCHI_AWAKE").is_some();
    if let Err(error) = pet::run(options, brain, health) {
        eprintln!("Le panda ne peut pas venir sur le bureau : {error}");
        std::process::exit(1);
    }
}
