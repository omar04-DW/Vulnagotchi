//! Who signed a program. Nothing is asked to the network.

use crate::win::{narrow, wide, Handle, Raw};
use std::{ffi::c_void, mem::size_of, path::Path, ptr::{null, null_mut}};

type Guid = [u8; 16];

#[repr(C)]
struct FileTrust {
    size: u32,
    path: *const u16,
    file: Raw,
    subject: *const Guid,
}

#[repr(C)]
struct CatalogTrust {
    size: u32,
    version: u32,
    catalog: *const u16,
    tag: *const u16,
    member: *const u16,
    file: Raw,
    hash: *const u8,
    hash_size: u32,
    context: Raw,
    admin: Raw,
}

#[repr(C)]
struct Trust {
    size: u32,
    policy: Raw,
    sip: Raw,
    ui: u32,
    revocation: u32,
    choice: u32,
    subject: *const c_void,
    action: u32,
    state: Raw,
    url: *const u16,
    flags: u32,
    context: u32,
    settings: Raw,
}

#[repr(C)]
struct CatalogInfo {
    size: u32,
    path: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" { fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, creation: u32, flags: u32, template: Raw) -> Raw; }

#[link(name = "wintrust")]
extern "system" {
    fn WinVerifyTrust(window: Raw, action: *const Guid, data: *mut Trust) -> i32;
    fn WTHelperProvDataFromStateData(state: Raw) -> Raw;
    fn WTHelperGetProvSignerFromChain(data: Raw, signer: u32, counter: i32, index: u32) -> *const u8;
    fn CryptCATAdminAcquireContext2(admin: *mut Raw, subsystem: *const Guid, algorithm: *const u16, policy: *const c_void, flags: u32) -> i32;
    fn CryptCATAdminReleaseContext(admin: Raw, flags: u32) -> i32;
    fn CryptCATAdminCalcHashFromFileHandle2(admin: Raw, file: Raw, size: *mut u32, hash: *mut u8, flags: u32) -> i32;
    fn CryptCATAdminEnumCatalogFromHash(admin: Raw, hash: *const u8, size: u32, flags: u32, previous: *mut Raw) -> Raw;
    fn CryptCATCatalogInfoFromContext(catalog: Raw, info: *mut CatalogInfo, flags: u32) -> i32;
    fn CryptCATAdminReleaseCatalogContext(admin: Raw, catalog: Raw, flags: u32) -> i32;
}

#[link(name = "crypt32")]
extern "system" {
    fn CertGetNameStringW(certificate: Raw, kind: u32, flags: u32, parameter: *const c_void, name: *mut u16, size: u32) -> u32;
}

#[derive(Clone, PartialEq, Debug)]
pub enum Signature {
    Valid(String),
    Broken,
    Missing,
}

const VERIFY: Guid = [0x6B, 0xC5, 0xAA, 0x00, 0x44, 0xCD, 0xD0, 0x11, 0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE];

/// Who signed this program. Never uses the network. Windows signs its own programs in separate
/// catalogs, so those are searched too.
pub fn signature(path: &Path) -> Signature {
    let name = wide(path);
    let file = FileTrust { size: size_of::<FileTrust>() as u32, path: name.as_ptr(), file: null_mut(), subject: null() };
    match verify(1, &file as *const _ as _) {
        (0, signer) => Signature::Valid(signer),
        // No signature inside the file.
        (0x800B_0100, _) => catalog_signature(&name).map_or(Signature::Missing, Signature::Valid),
        _ => Signature::Broken,
    }
}

fn verify(choice: u32, subject: *const c_void) -> (u32, String) {
    // Flag 0x1000: only what is already on this computer.
    let mut trust = Trust { size: size_of::<Trust>() as u32, policy: null_mut(), sip: null_mut(), ui: 2, revocation: 0, choice, subject, action: 1, state: null_mut(), url: null(), flags: 0x1000, context: 0, settings: null_mut() };
    // SAFETY: the structures have the layout of wintrust.h, and the state is always closed.
    unsafe {
        let status = WinVerifyTrust(-1isize as Raw, &VERIFY, &mut trust) as u32;
        let mut signer = String::new();
        let data = WTHelperProvDataFromStateData(trust.state);
        if status == 0 && !data.is_null() {
            let chain = WTHelperGetProvSignerFromChain(data, 0, 0, 0);
            if !chain.is_null() && (chain.add(12) as *const u32).read() > 0 {
                let first = (chain.add(16) as *const *const u8).read();
                let certificate = (first.add(8) as *const Raw).read();
                let mut text = [0u16; 256];
                CertGetNameStringW(certificate, 4, 0, null(), text.as_mut_ptr(), 256);
                signer = narrow(&text);
            }
        }
        trust.action = 2;
        WinVerifyTrust(-1isize as Raw, &VERIFY, &mut trust);
        (status, signer)
    }
}

fn catalog_signature(name: &[u16]) -> Option<String> {
    let mut found = None;
    // SAFETY: everything that is acquired is released, on every path.
    unsafe {
        let file = Handle::new(CreateFileW(name.as_ptr(), 0x8000_0000, 7, null(), 3, 0, null_mut())).ok()?;
        for algorithm in ["SHA256", "SHA1"] {
            let mut admin = null_mut();
            if CryptCATAdminAcquireContext2(&mut admin, null(), wide(algorithm).as_ptr(), null(), 0) == 0 {
                continue;
            }
            let (mut hash, mut size) = ([0u8; 64], 64);
            if CryptCATAdminCalcHashFromFileHandle2(admin, file.raw(), &mut size, hash.as_mut_ptr(), 0) != 0 {
                let catalog = CryptCATAdminEnumCatalogFromHash(admin, hash.as_ptr(), size, 0, null_mut());
                if !catalog.is_null() {
                    let mut info = CatalogInfo { size: size_of::<CatalogInfo>() as u32, path: [0; 260] };
                    if CryptCATCatalogInfoFromContext(catalog, &mut info, 0) != 0 {
                        let tag = wide(hash[..size as usize].iter().map(|byte| format!("{byte:02X}")).collect::<String>());
                        let subject = CatalogTrust { size: size_of::<CatalogTrust>() as u32, version: 0, catalog: info.path.as_ptr(), tag: tag.as_ptr(), member: name.as_ptr(), file: file.raw(), hash: hash.as_ptr(), hash_size: size, context: null_mut(), admin };
                        if let (0, signer) = verify(2, &subject as *const _ as _) {
                            found = Some(signer);
                        }
                    }
                    CryptCATAdminReleaseCatalogContext(admin, catalog, 0);
                }
            }
            CryptCATAdminReleaseContext(admin, 0);
            if found.is_some() {
                break;
            }
        }
    }
    found
}

