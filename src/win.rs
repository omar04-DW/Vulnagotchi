//! The questions asked to Windows. They only read. The one thing ever written is the wish of the
//! person to see the panda come with Windows.

use std::{ffi::c_void, io, mem::{size_of, transmute}, os::windows::ffi::OsStrExt, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::OnceLock};

pub type Raw = *mut c_void;
type Guid = [u8; 16];

#[repr(C)]
struct Program { size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32, parent: u32, priority: i32, flags: u32, name: [u16; 260] }

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Raw;
    fn Process32FirstW(snapshot: Raw, program: *mut Program) -> i32;
    fn Process32NextW(snapshot: Raw, program: *mut Program) -> i32;
    fn CloseHandle(handle: Raw) -> i32;
    fn GetLocalTime(time: *mut [u16; 8]);
    fn GetSystemTimeAsFileTime(time: *mut i64);
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Raw;
    fn QueryFullProcessImageNameW(process: Raw, flags: u32, path: *mut u16, size: *mut u32) -> i32;
    fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> Raw;
    fn SetEvent(event: Raw) -> i32;
    fn WaitForMultipleObjects(count: u32, handles: *const Raw, all: i32, wait: u32) -> u32;
    fn WaitForSingleObject(handle: Raw, wait: u32) -> u32;
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn LoadLibraryExW(name: *const u16, reserved: Raw, flags: u32) -> Raw;
    fn GetProcAddress(module: Raw, name: *const i8) -> *const c_void;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(root: isize, key: *const u16, value: *const u16, flags: u32, kind: *mut u32, output: *mut c_void, size: *mut u32) -> i32;
    fn RegSetKeyValueW(root: isize, key: *const u16, value: *const u16, kind: u32, input: *const c_void, size: u32) -> i32;
    fn RegDeleteKeyValueW(root: isize, key: *const u16, value: *const u16) -> i32;
    fn RegOpenKeyExW(root: isize, key: *const u16, options: u32, access: u32, out: *mut Raw) -> i32;
    fn RegCloseKey(key: Raw) -> i32;
    fn RegEnumKeyExW(key: Raw, index: u32, name: *mut u16, size: *mut u32, reserved: Raw, class: *mut u16, class_size: *mut u32, written: *mut i64) -> i32;
    fn RegEnumValueW(key: Raw, index: u32, name: *mut u16, size: *mut u32, reserved: Raw, kind: *mut u32, data: *mut u8, data_size: *mut u32) -> i32;
    fn RegNotifyChangeKeyValue(key: Raw, tree: i32, filter: u32, event: Raw, later: i32) -> i32;
}
#[link(name = "iphlpapi")]
extern "system" { fn GetExtendedTcpTable(table: *mut u8, size: *mut u32, sorted: i32, family: u32, class: u32, reserved: u32) -> u32; }
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: Raw, kind: u32) -> i32;
    fn CoCreateInstance(class: *const Guid, outer: Raw, context: u32, interface: *const Guid, out: *mut Raw) -> i32;
}
#[link(name = "oleaut32")]
extern "system" { fn SysFreeString(text: *mut u16); }
#[link(name = "shell32")]
extern "system" {
    fn SHCreateItemFromParsingName(path: *const u16, context: Raw, interface: *const Guid, out: *mut Raw) -> i32;
    fn ShellExecuteW(window: Raw, verb: *const u16, file: *const u16, arguments: *const u16, folder: *const u16, show: i32) -> isize;
}
#[link(name = "propsys")]
extern "system" { fn PSGetPropertyKeyFromName(name: *const u16, key: *mut [u32; 5]) -> i32; }

pub fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> { text.as_ref().encode_wide().chain([0]).collect() }
pub fn narrow(text: &[u16]) -> String {
    let end = text.iter().position(|&unit| unit == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// A Windows handle that closes itself.
pub struct Handle(Raw);
impl Handle {
    pub fn new(raw: Raw) -> io::Result<Self> { if raw.is_null() || raw as isize == -1 { Err(io::Error::last_os_error()) } else { Ok(Self(raw)) } }
    pub fn raw(&self) -> Raw { self.0 }
}
impl Drop for Handle {
    // SAFETY: this value owns the handle.
    fn drop(&mut self) { unsafe { CloseHandle(self.0) }; }
}

// ---------------------------------------------------------------- time

/// Minutes since 1970 on the clock of the wall.
pub fn clock() -> i64 {
    let mut time = [0u16; 8];
    // SAFETY: writes eight numbers: year, month, day of the week, day, hour, minute, second, thousandths.
    unsafe { GetLocalTime(&mut time) };
    let [year, month, _, day, hour, minute, ..] = time.map(i64::from);
    crate::brain::days(year, month, day) * 1440 + hour * 60 + minute
}

/// Hundreds of nanoseconds since 1601, the time of files and of the antivirus.
pub fn file_time() -> i64 {
    let mut time = 0;
    // SAFETY: writes one number.
    unsafe { GetSystemTimeAsFileTime(&mut time) };
    time
}

// ---------------------------------------------------------------- registry

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Root { Machine, User }
impl Root { fn raw(self) -> isize { (match self { Self::Machine => 0x8000_0002u32, Self::User => 0x8000_0001 }) as i32 as isize } }

/// Not being allowed to look is not the same as finding nothing.
#[derive(Clone, PartialEq, Debug)]
pub enum Found<T> { Yes(T), No, Hidden }
impl<T> Found<T> {
    pub fn or(self, other: T) -> T { if let Self::Yes(value) = self { value } else { other } }
    fn status(status: i32, value: impl FnOnce() -> T) -> Self { match status { 0 => Self::Yes(value()), 5 => Self::Hidden, _ => Self::No } }
}

pub fn number(root: Root, key: &str, value: &str) -> Found<u32> {
    let (mut out, mut size) = (0u32, 4);
    // SAFETY: 0x10 accepts only numbers of four bytes.
    let status = unsafe { RegGetValueW(root.raw(), wide(key).as_ptr(), wide(value).as_ptr(), 0x10, null_mut(), &mut out as *mut _ as _, &mut size) };
    Found::status(status, || out)
}

pub fn text(root: Root, key: &str, value: &str) -> Found<String> {
    let mut buffer = [0u16; 2048];
    let mut size = 4096;
    // SAFETY: the size is given in bytes. Flag 2 accepts only text, and Windows replaces the %variables% in it.
    let status = unsafe { RegGetValueW(root.raw(), wide(key).as_ptr(), wide(value).as_ptr(), 2, null_mut(), buffer.as_mut_ptr() as _, &mut size) };
    Found::status(status, || narrow(&buffer))
}

pub fn bytes(root: Root, key: &str, value: &str) -> Found<Vec<u8>> {
    let mut buffer = [0u8; 512];
    let mut size = 512;
    // SAFETY: the size is the one of the array. 8 accepts only raw bytes.
    let status = unsafe { RegGetValueW(root.raw(), wide(key).as_ptr(), wide(value).as_ptr(), 8, null_mut(), buffer.as_mut_ptr() as _, &mut size) };
    Found::status(status, || buffer[..size as usize].to_vec())
}

struct Key(Raw);
impl Key {
    fn open(root: Root, key: &str, access: u32) -> Found<Self> {
        let mut out = null_mut();
        // SAFETY: the name ends with a zero.
        let status = unsafe { RegOpenKeyExW(root.raw(), wide(key).as_ptr(), 0, access, &mut out) };
        Found::status(status, || Self(out))
    }
}
impl Drop for Key {
    // SAFETY: this value owns the key.
    fn drop(&mut self) { unsafe { RegCloseKey(self.0) }; }
}

/// The names inside a key: its values, or the keys below.
pub fn names(root: Root, key: &str, below: bool) -> Found<Vec<String>> {
    let key = match Key::open(root, key, 0x20019) { Found::Yes(key) => key, Found::No => return Found::No, Found::Hidden => return Found::Hidden };
    let mut out = vec![];
    for index in 0..5000 {
        let mut name = vec![0u16; 16_384];
        let mut size = name.len() as u32;
        // SAFETY: the size is the one of the buffer, and what is not wanted stays null.
        let status = unsafe {
            if below { RegEnumKeyExW(key.0, index, name.as_mut_ptr(), &mut size, null_mut(), null_mut(), null_mut(), null_mut()) }
            else { RegEnumValueW(key.0, index, name.as_mut_ptr(), &mut size, null_mut(), null_mut(), null_mut(), null_mut()) }
        };
        if status != 0 { break; }
        out.push(narrow(&name[..size as usize]));
    }
    Found::Yes(out)
}

// ---------------------------------------------------------------- objects of Windows

/// An object made by Windows. Its functions are reached by their place in a table.
pub struct Object(Raw);
impl Object {
    pub fn new(class: &Guid, interface: &Guid) -> Option<Self> {
        let mut out = null_mut();
        // SAFETY: both identifiers have sixteen bytes. 5: inside this program, or in another one of this computer.
        if unsafe { CoCreateInstance(class, null_mut(), 5, interface, &mut out) } < 0 { return None; }
        Self::given(out)
    }
    /// Takes an object that Windows has just given. Nothing is built around a null one: giving it back would crash.
    pub fn given(raw: Raw) -> Option<Self> { if raw.is_null() { None } else { Some(Self(raw)) } }
    pub fn raw(&self) -> Raw { self.0 }
    /// The same object, seen another way.
    pub fn like(&self, interface: &Guid) -> Option<Self> {
        let mut out = null_mut();
        // SAFETY: the first function of every object.
        unsafe { let ask: extern "system" fn(Raw, *const Guid, *mut Raw) -> i32 = transmute(self.function(0)); ask(self.0, interface, &mut out) };
        Self::given(out)
    }
    /// SAFETY: `place` must exist in the table of this object.
    pub unsafe fn function(&self, place: usize) -> *const c_void { *(*(self.0 as *const *const *const c_void)).add(place) }
    /// Calls a function that only writes one value.
    /// SAFETY: the function at this place must take one pointer to a `T`.
    pub unsafe fn read<T>(&self, place: usize, mut start: T) -> Option<T> {
        let call: extern "system" fn(Raw, *mut T) -> i32 = transmute(self.function(place));
        (call(self.0, &mut start) >= 0).then_some(start)
    }
}
impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: the third function of every object gives it back.
        unsafe { let release: extern "system" fn(Raw) -> u32 = transmute(self.function(2)); release(self.0) };
    }
}

pub const fn guid(text: &str) -> Guid {
    let bytes = text.as_bytes();
    let (mut raw, mut at, mut index) = ([0u8; 16], 0, 0);
    while index < 16 {
        if bytes[at] == b'-' { at += 1; }
        let mut half = 0;
        while half < 2 {
            let letter = bytes[at + half];
            raw[index] = raw[index] * 16 + if letter <= b'9' { letter - b'0' } else { letter - b'A' + 10 };
            half += 1;
        }
        at += 2;
        index += 1;
    }
    [raw[3], raw[2], raw[1], raw[0], raw[5], raw[4], raw[7], raw[6], raw[8], raw[9], raw[10], raw[11], raw[12], raw[13], raw[14], raw[15]]
}

/// To call once on each thread that asks these questions.
pub fn prepare_objects() {
    // SAFETY: no pointer. Asking twice is harmless.
    unsafe { CoInitializeEx(null_mut(), 0) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guard { pub name: String, pub on: bool, pub fresh: bool }

/// The antivirus programs that Windows knows.
pub fn antivirus() -> Option<Vec<Guard>> {
    let list = Object::new(&guid("17072F7B-9ABE-4A74-A261-1EB76B55107A"), &guid("722A338C-6E8E-4E72-AC27-1417FB0C81C2"))?;
    // SAFETY: the places are those of iwscapi.h, after the seven functions common to such objects.
    unsafe {
        let start: extern "system" fn(Raw, u32) -> i32 = transmute(list.function(7));
        if start(list.0, 4) < 0 { return None; }
        let item: extern "system" fn(Raw, u32, *mut Raw) -> i32 = transmute(list.function(9));
        Some((0..list.read(8, 0i32)?.clamp(0, 20) as u32).filter_map(|index| {
            let mut out = null_mut();
            if item(list.0, index, &mut out) < 0 || out.is_null() { return None; }
            let product = Object(out);
            let name = product.read(7, null_mut::<u16>())?;
            let length = (0..200).take_while(|&at| !name.is_null() && *name.add(at) != 0).count();
            let title = if name.is_null() { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(name, length)) };
            SysFreeString(name);
            Some(Guard { name: title, on: product.read(8, 9i32)? == 0, fresh: product.read(9, 0i32)? == 1 })
        }).collect())
    }
}

/// What Explorer knows about the encryption of a disk: 1 encrypted, 2 not, 3 in progress, 5 suspended.
pub fn encryption(drive: char) -> Option<i32> {
    let interface = guid("7E9FB0D3-919F-4307-AB2E-9B1860310C93");
    let (mut key, mut out) = ([0u32; 5], null_mut());
    // SAFETY: the place is the one of IShellItem2::GetInt32 in shobjidl_core.h.
    unsafe {
        if PSGetPropertyKeyFromName(wide("System.Volume.BitLockerProtection").as_ptr(), &mut key) < 0 || SHCreateItemFromParsingName(wide(format!("{drive}:\\")).as_ptr(), null_mut(), &interface, &mut out) < 0 { return None; }
        let item = Object(out);
        let read: extern "system" fn(Raw, *const [u32; 5], *mut i32) -> i32 = transmute(item.function(16));
        let mut value = 0;
        (read(item.0, &key, &mut value) >= 0).then_some(value)
    }
}

/// The disks that stay in the computer.
pub fn disks() -> Vec<char> {
    // SAFETY: plain questions. 3 is a disk that cannot be unplugged like a USB key.
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|bit| mask >> bit & 1 == 1).map(|bit| (b'A' + bit) as char).filter(|drive| unsafe { GetDriveTypeW(wide(format!("{drive}:\\")).as_ptr()) } == 3).collect()
}

type AskHealth = extern "system" fn(u32, *mut u32) -> i32;
type AskNews = extern "system" fn(Raw, *mut Raw, extern "system" fn(Raw) -> u32, Raw) -> i32;

/// The security centre. Some editions, like Windows Server, come without it: the panda then lives
/// without its opinion instead of refusing to start.
fn centre() -> Option<(AskHealth, AskNews)> {
    static CENTRE: OnceLock<Option<(AskHealth, AskNews)>> = OnceLock::new();
    // SAFETY: 0x800 looks only in the folder of Windows. The two functions have these types, and the library stays loaded.
    *CENTRE.get_or_init(|| unsafe {
        let library = LoadLibraryExW(wide("wscapi.dll").as_ptr(), null_mut(), 0x800);
        if library.is_null() { return None; }
        let (health, news) = (GetProcAddress(library, c"WscGetSecurityProviderHealth".as_ptr()), GetProcAddress(library, c"WscRegisterForChanges".as_ptr()));
        (!health.is_null() && !news.is_null()).then(|| (transmute::<*const c_void, AskHealth>(health), transmute::<*const c_void, AskNews>(news)))
    })
}

/// What the security centre of Windows says: 1 firewall, 2 updates, 4 antivirus, 64 the service itself.
pub fn healthy(provider: u32) -> Option<bool> {
    // 0 good, 1 not watched, 2 poor, 3 snoozed.
    let mut health = 9;
    (centre()?.0(provider, &mut health) == 0).then_some(health == 0)
}

// ---------------------------------------------------------------- programs and network

pub fn image(pid: u32) -> Option<PathBuf> {
    // SAFETY: 0x1000 gives only the right to ask for the name.
    unsafe {
        let process = Handle::new(OpenProcess(0x1000, 0, pid)).ok()?;
        let (mut path, mut size) = ([0u16; 1024], 1024);
        (QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut size) != 0).then(|| PathBuf::from(narrow(&path[..size as usize])))
    }
}

/// The number and the name of every program that runs.
pub fn programs() -> std::collections::HashMap<u32, String> {
    let mut out = std::collections::HashMap::new();
    // SAFETY: the structure announces its size. 2: the programs.
    unsafe {
        let Ok(snapshot) = Handle::new(CreateToolhelp32Snapshot(2, 0)) else { return out };
        let mut program: Program = std::mem::zeroed();
        program.size = size_of::<Program>() as u32;
        let mut more = Process32FirstW(snapshot.0, &mut program);
        while more != 0 {
            out.insert(program.pid, narrow(&program.name));
            more = Process32NextW(snapshot.0, &mut program);
        }
    }
    out
}

/// The doors open to the network, and who holds them. Those open only to this computer are left out.
pub fn doors() -> Vec<(u16, u32)> {
    let mut out = vec![];
    // Family, size of a line, then the places of the address, the port and the program.
    for (family, line, address, port, pid) in [(2, 24, 4..8, 8, 20), (23, 56, 0..16, 20, 52)] {
        let mut size = 0;
        let mut table = vec![];
        for _ in 0..4 {
            // SAFETY: the size is the one of the buffer. 3: only what waits for a call.
            if unsafe { GetExtendedTcpTable(table.as_mut_ptr(), &mut size, 0, family, 3, 0) } == 0 { break; }
            table = vec![0u8; size as usize + 1024];
            size = table.len() as u32;
        }
        let Some(count) = table.first_chunk::<4>().map(|count| u32::from_le_bytes(*count) as usize) else { continue };
        for row in table[4..].chunks_exact(line).take(count) {
            if row[address.clone()].iter().all(|byte| *byte == 0) { out.push((u16::from_be_bytes([row[port], row[port + 1]]), u32::from_le_bytes(row[pid..pid + 4].try_into().expect("four bytes")))); }
        }
    }
    out.sort();
    out.dedup();
    out
}

pub fn folder(variable: &str) -> PathBuf { std::env::var_os(variable).map(PathBuf::from).unwrap_or_default() }
pub fn of_windows(path: &Path) -> bool { path.starts_with(folder("SystemRoot")) }

const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
pub fn comes_with_windows() -> bool { matches!(text(Root::User, RUN, "Vulnagotchi"), Found::Yes(_)) }

/// The panda can only remind something if it is there. This is the usual list, shown in the settings.
pub fn come_with_windows(wanted: bool) -> io::Result<()> {
    let (key, value) = (wide(RUN), wide("Vulnagotchi"));
    // SAFETY: the size of the text is given in bytes, with its final zero.
    let status = unsafe {
        if wanted {
            let command = wide(format!("\"{}\"", std::env::current_exe()?.display()));
            RegSetKeyValueW(Root::User.raw(), key.as_ptr(), value.as_ptr(), 1, command.as_ptr() as _, (command.len() * 2) as u32)
        } else { RegDeleteKeyValueW(Root::User.raw(), key.as_ptr(), value.as_ptr()) }
    };
    if status == 0 || (!wanted && status == 2) { Ok(()) } else { Err(io::Error::from_raw_os_error(status)) }
}

#[link(name = "bcrypt")]
extern "system" { fn BCryptGenRandom(kind: *mut c_void, out: *mut u8, size: u32, flags: u32) -> i32; }

/// Numbers that nobody can guess.
pub fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0u8; N];
    // SAFETY: the size is the one of the array. Flag 2 uses the generator of Windows.
    if unsafe { BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), N as u32, 2) } == 0 { Ok(bytes) } else { Err(io::Error::last_os_error()) }
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
    fn IsIconic(window: *mut c_void) -> i32;
    fn ShowWindow(window: *mut c_void, how: i32) -> i32;
    fn SetForegroundWindow(window: *mut c_void) -> i32;
    fn AllowSetForegroundWindow(program: u32) -> i32;
    fn MessageBoxW(window: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// Says that something is broken, when there is no panda to say it.
pub fn complain(text: &str) {
    eprintln!("{text}");
    // SAFETY: both texts end with a zero.
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("Vulnagotchi").as_ptr(), 0x30) };
}

/// A bell that has the same name for all the programs sharing this memory. The first one listens to it.
pub struct Bell(Handle);
impl Bell {
    /// None when a panda is already here: the bell has just been rung.
    pub fn new(memory: &Path) -> io::Result<Option<Self>> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        memory.to_string_lossy().to_lowercase().hash(&mut hasher);
        let name = wide(format!("Local\\Vulnagotchi-{:016x}", hasher.finish()));
        // SAFETY: the name outlives the call. Windows says 183 when the bell already existed.
        let (raw, error) = unsafe { (CreateEventW(null(), 0, 0, name.as_ptr()), io::Error::last_os_error()) };
        let bell = Handle::new(raw)?;
        if error.raw_os_error() != Some(183) { return Ok(Some(Self(bell))); }
        // SAFETY: the other panda may bring its window in front, since the person has just asked for it.
        unsafe { AllowSetForegroundWindow(u32::MAX); SetEvent(bell.raw()) };
        Ok(None)
    }

    /// True once each time someone rings.
    // SAFETY: the bell is ours, and nobody waits.
    pub fn rang(&self) -> bool { unsafe { WaitForSingleObject(self.0.raw(), 0) == 0 } }
}

/// Shows our page as a window of its own, or brings back the one that is already open.
pub fn show(address: &str) {
    // SAFETY: both names end with a zero, and a window that is gone is refused without harm.
    unsafe {
        let window = FindWindowW(wide("Chrome_WidgetWin_1").as_ptr(), wide("Vulnagotchi").as_ptr());
        if !window.is_null() {
            if IsIconic(window) != 0 { ShowWindow(window, 9); }
            SetForegroundWindow(window);
            return;
        }
    }
    let edge = [Root::User, Root::Machine].into_iter().find_map(|root| if let Found::Yes(path) = text(root, r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\msedge.exe", "") { Some(PathBuf::from(path)) } else { None }).filter(|path| path.is_file());
    let opened = edge.is_some_and(|edge| std::process::Command::new(edge).args([&format!("--app={address}"), "--window-size=1360,880"]).spawn().is_ok());
    if !opened { open(address); }
}

/// Opens a page of the settings, or an address, like a click on it would.
pub fn open(target: &str) {
    // SAFETY: the texts outlive the call.
    unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(target).as_ptr(), null(), null(), 1) };
}

// ---------------------------------------------------------------- being told at once

/// Waits until one of these keys changes, or the security centre says something, or the time is over.
pub struct Watcher { keys: Vec<Key>, events: Vec<Handle> }

extern "system" fn told(event: Raw) -> u32 {
    // SAFETY: the event lives as long as the program.
    unsafe { SetEvent(event) };
    0
}

impl Watcher {
    pub fn new(keys: &[(Root, &str)]) -> io::Result<Self> {
        // SAFETY: an event without a name, which closes itself behind who passes.
        let event = || Handle::new(unsafe { CreateEventW(null(), 0, 0, null()) });
        let mut out = Self { keys: vec![], events: vec![event()?] };
        let mut registration = null_mut();
        // The watcher is never dropped while the program runs, nor is its first event.
        if let Some((_, news)) = centre() { news(null_mut(), &mut registration, told, out.events[0].0); }
        for (root, key) in keys.iter().take(60) {
            if let Found::Yes(key) = Key::open(*root, key, 0x10) {
                out.keys.push(key);
                out.events.push(event()?);
                out.arm(out.keys.len() - 1);
            }
        }
        Ok(out)
    }

    fn arm(&self, index: usize) {
        // SAFETY: both live as long as this value. 5: a key or a value changed, here or below.
        unsafe { RegNotifyChangeKeyValue(self.keys[index].0, 1, 5, self.events[index + 1].0, 1) };
    }

    /// True if something changed.
    pub fn wait(&self, milliseconds: u32) -> bool {
        let handles: Vec<Raw> = self.events.iter().map(|event| event.0).collect();
        debug_assert!(size_of::<Handle>() == size_of::<Raw>());
        // SAFETY: the list has at most 61 handles, under the limit of 64.
        let woken = unsafe { WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), 0, milliseconds) } as usize;
        if woken > 0 && woken <= self.keys.len() { self.arm(woken - 1); }
        woken < handles.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_that_windows_does_not_have_is_only_missing() {
        prepare_objects();
        assert!(Object::given(null_mut()).is_none());
        // Nobody registers this class.
        assert!(Object::new(&guid("00000000-0000-0000-0000-0000000000AB"), &guid("00000000-0000-0000-C000-000000000046")).is_none());
    }

    #[test]
    fn a_second_panda_only_rings_the_bell() {
        let here = std::env::temp_dir().join(format!("vulnagotchi-cloche-{}", std::process::id()));
        let first = Bell::new(&here).unwrap().expect("nobody is here");
        assert!(!first.rang());
        assert!(Bell::new(&here).unwrap().is_none());
        assert!(first.rang() && !first.rang());
        // Another memory is another panda.
        assert!(Bell::new(&here.join("autre")).unwrap().is_some());
        drop(first);
        assert!(Bell::new(&here).unwrap().is_some());
    }
}
