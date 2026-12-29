//! Puts the interface and the icons inside the program, so that there is a single file to copy.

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

/// One entry of a .res file, the format that the linker of Windows understands.
fn resource(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for id in [kind, name] { out.extend([0xFF, 0xFF]); out.extend(id.to_le_bytes()); }
    out.extend([0; 4]);
    out.extend(0x1030u16.to_le_bytes());
    out.extend(1036u16.to_le_bytes());
    out.extend([0; 8]);
    out.extend(data);
    while out.len() % 4 != 0 { out.push(0); }
    out
}

/// An .ico file is a list of pictures: each becomes a resource, and the list another one.
fn icon(path: &Path, name: u16, first: u16) -> Vec<u8> {
    let data = fs::read(path).expect("icon");
    let count = u16::from_le_bytes([data[4], data[5]]);
    let (mut out, mut group) = (vec![], data[..6].to_vec());
    for index in 0..count {
        let entry = &data[6 + index as usize * 16..][..16];
        let (size, offset) = (u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize, u32::from_le_bytes(entry[12..].try_into().unwrap()) as usize);
        out.extend(resource(3, first + index, &data[offset..offset + size]));
        group.extend(&entry[..12]);
        group.extend((first + index).to_le_bytes());
    }
    out.extend(resource(14, name, &group));
    out
}

/// The name, version and author shown in the properties of the file.
fn version() -> Vec<u8> {
    fn block(key: &str, value: &[u8], length: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
        let mut out = vec![0; 2];
        out.extend(length.to_le_bytes());
        out.extend((text as u16).to_le_bytes());
        out.extend(key.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        let pad = |out: &mut Vec<u8>| while out.len() % 4 != 0 { out.push(0) };
        pad(&mut out);
        out.extend(value);
        for child in children { pad(&mut out); out.extend(child); }
        let size = (out.len() as u16).to_le_bytes();
        out[..2].copy_from_slice(&size);
        out
    }
    let number = env::var("CARGO_PKG_VERSION").unwrap();
    let parts: Vec<u32> = number.split('.').map(|part| part.parse().unwrap()).collect();
    let (high, low) = (parts[0] << 16 | parts[1], parts[2] << 16);
    let fixed: Vec<u8> = [0xFEEF_04BD, 0x10000, high, low, high, low, 0x3F, 0, 0x40004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let strings: Vec<Vec<u8>> = [("FileDescription", "Vulnagotchi"), ("ProductName", "Vulnagotchi"), ("FileVersion", &number), ("ProductVersion", &number), ("OriginalFilename", "vulnagotchi.exe"), ("LegalCopyright", "MIT, omar04-DW")].iter().map(|(key, value)| {
        let text: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        block(key, &text, (text.len() / 2) as u16, true, &[])
    }).collect();
    let language: Vec<u8> = [0x040C_u16, 1200].into_iter().flat_map(u16::to_le_bytes).collect();
    block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[block("StringFileInfo", &[], 0, true, &[block("040C04B0", &[], 0, true, &strings)]), block("VarFileInfo", &[], 0, true, &[block("Translation", &language, 4, false, &[])])])
}

/// Asks for no special right, says that Windows 10 and 11 are supported, and accepts long paths.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility><application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness><longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware></windowsSettings></application></assembly>"#;

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ui = fs::canonicalize("ui").expect("ui folder");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=build.rs");
    let mut files = vec![];
    walk(&ui, &mut files);
    let rows: String = files.iter().map(|path| {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.strip_prefix(&ui).unwrap().to_string_lossy().replace('\\', "/");
        format!("    ({name:?}, {:?}, include_bytes!({:?})),\n", kind(path), path.display().to_string())
    }).collect();
    fs::write(out.join("ui.rs"), format!("static FILES: &[(&str, &str, &[u8])] = &[\n{rows}];\n")).unwrap();

    let mut data = resource(0, 0, &[]);
    data[24..].fill(0);
    for (index, face) in ["bien", "inquiet", "peur"].iter().enumerate() { data.extend(icon(Path::new(&format!("icons/{face}.ico")), 1 + index as u16, 1 + 20 * index as u16)); }
    data.extend(resource(16, 1, &version()));
    data.extend(resource(24, 1, MANIFEST.as_bytes()));
    let path = out.join("vulnagotchi.res");
    fs::write(&path, data).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
}
