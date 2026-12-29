//! Vulnagotchi: a baby red panda that feels how well the computer is protected.

mod brain;
mod checks;
mod health;
mod json;
mod pet;
mod signature;
mod store;
mod win;

use std::{path::PathBuf, sync::{Arc, Mutex}, time::Duration};

/// A short life written in advance, for the tests.
fn trial(photos: PathBuf) -> pet::Trial {
    use pet::{Act::*, Mood::*};
    pet::Trial { limit: Some(Duration::from_secs(14)), photos: Some(photos), play: vec![(1.1, Pretend(vec!["feu-public".into(), "av-actif".into(), "disque".into()])), (10.5, Pretend(vec![])), (11., Be(Happy))] }
}

fn main() {
    let brain = Arc::new(Mutex::new(brain::Brain::open(store::home().join("cerveau.json"))));
    let health = health::Health::open(store::home().join("vie.json"), win::clock());
    health.watch();
    let options = pet::Options { trial: std::env::var_os("VULNAGOTCHI_TRIAL").map(|folder| trial(folder.into())).unwrap_or_default(), ..Default::default() };
    if let Err(error) = pet::run(options, brain, health) {
        eprintln!("Le panda ne peut pas venir sur le bureau : {error}");
        std::process::exit(1);
    }
}
