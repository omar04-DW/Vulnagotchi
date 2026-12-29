//! Vulnagotchi: a baby red panda that feels how well the computer is protected.

// No black window behind the panda.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod advice;
mod attacks;
mod brain;
mod checks;
mod health;
mod json;
mod pet;
mod server;
mod signature;
mod sound;
mod store;
mod win;

use std::{path::PathBuf, sync::{Arc, Mutex}, time::Duration};

/// A short life written in advance, for the tests.
fn trial(photos: PathBuf) -> pet::Trial {
    use pet::{Act::*, Mood::*, Part, Zone};
    pet::Trial {
        awake: true, limit: Some(Duration::from_millis(28_600)), photos: Some(photos),
        play: vec![(0.6, Climb), (10.6, Be(Eating)), (12.2, Be(Stretching)), (13.4, Be(Joy)), (14.4, Down), (20., Menu), (21., Touch(Zone::Button(0))), (21.6, Type("sortir le chien".into())), (22.6, Touch(Zone::Part(Part::HourUp))), (22.7, Touch(Zone::Part(Part::Hour))), (22.8, Type("1847".into())), (24.1, Touch(Zone::Button(0))), (25.5, Menu), (25.6, Touch(Zone::Button(1))), (26.4, Menu), (26.5, Touch(Zone::Button(3))), (27.2, Menu), (27.3, Touch(Zone::Button(5)))],
    }
}

fn main() {
    // Only the window, for those who do not want an animal on their desktop, and for the tests.
    let alone = std::env::args().any(|argument| argument == "--sans-panda");
    // A second panda would write in the same memory: it only calls the first one.
    let bell = if alone { None } else {
        match win::Bell::new(&store::home()) { Ok(Some(bell)) => Some(bell), Ok(None) => return, Err(_) => None }
    };
    let brain = Arc::new(Mutex::new(brain::Brain::open(store::home().join("cerveau.json"))));
    let health = health::Health::open(store::home().join("vie.json"), win::clock());
    health.watch();
    let mut options = pet::Options { trial: std::env::var_os("VULNAGOTCHI_TRIAL").map(|folder| trial(folder.into())).unwrap_or_default(), ..Default::default() };
    options.bell = bell;
    match server::Server::start(brain.clone(), health.clone()) {
        Ok(server) if alone => {
            println!("{}", server.address(""));
            loop { std::thread::park(); }
        }
        Ok(server) => options.window = Some(Box::new(move |page| server.show(page))),
        Err(error) => win::complain(&format!("La grande fenêtre ne peut pas s’ouvrir : {error}")),
    }
    options.trial.awake |= std::env::var_os("VULNAGOTCHI_AWAKE").is_some();
    if let Err(error) = pet::run(options, brain, health) {
        win::complain(&format!("Le panda ne peut pas venir sur le bureau : {error}"));
        std::process::exit(1);
    }
}
