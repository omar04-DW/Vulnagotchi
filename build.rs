//! Puts the interface inside the program, so that there is a single file to copy.

use std::{env, fs, path::{Path, PathBuf}};

fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder).expect("ui folder").map(|entry| entry.expect("entry").path()).collect();
    entries.sort();
    for path in entries { if path.is_dir() { walk(&path, found) } else { found.push(path) } }
}

fn kind(path: &Path) -> &'static str {
    match path.extension().and_then(|kind| kind.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        other => panic!("unknown kind of file: {other:?}"),
    }
}

fn main() {
    let ui = fs::canonicalize("ui").expect("ui folder");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=build.rs");
    let mut files = vec![];
    walk(&ui, &mut files);
    let rows: String = files.iter().map(|path| {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.strip_prefix(&ui).unwrap().to_string_lossy().replace('\\', "/");
        format!("    ({name:?}, {:?}, include_bytes!({:?})),\n", kind(path), path.display().to_string())
    }).collect();
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("ui.rs"), format!("static FILES: &[(&str, &str, &[u8])] = &[\n{rows}];\n")).unwrap();
}
