//! Where the panda keeps what it knows. Everything stays on this computer.

use std::{fs, io, path::{Path, PathBuf}};

/// `VULNAGOTCHI_HOME` lets the tests live somewhere else.
pub fn home() -> PathBuf {
    std::env::var_os("VULNAGOTCHI_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Vulnagotchi"))
}

/// Written next to the old file, then swapped: a power cut leaves one of the two, never half of one.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() { fs::create_dir_all(folder)?; }
    let draft = path.with_extension("nouveau");
    fs::write(&draft, text)?;
    fs::rename(&draft, path)
}
