//! The panda that lives on the desktop.

mod body;
mod bubble;
mod gl;
mod paint;
mod surface;
mod window;

pub use body::Mood;
pub use window::{run, Act, Options, Trial};
