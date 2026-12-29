//! A window without edges, whose every point has its own transparency. Windows lets the clicks go
//! through the points that are fully transparent.

use super::gl::Raw;
use std::{cell::{Cell, RefCell}, io, mem::{size_of, zeroed}, ptr::{null, null_mut}};

#[repr(C)]
struct Class { style: u32, procedure: extern "system" fn(Raw, u32, usize, isize) -> isize, extra: [i32; 2], instance: Raw, icon: Raw, cursor: Raw, background: Raw, menu: *const u16, name: *const u16 }
#[repr(C)]
struct Message { window: Raw, message: u32, wparam: usize, lparam: isize, time: u32, point: [i32; 2] }
#[repr(C)]
pub struct Picture { size: u32, width: i32, height: i32, planes: u16, bits: u16, rest: [u32; 6] }
impl Picture {
    /// Lines go from the top to the bottom.
    pub fn new([width, height]: [i32; 2]) -> Self { Self { size: 40, width, height: -height, planes: 1, bits: 32, rest: [0; 6] } }
}
#[repr(C)]
struct Point { x: i32, y: i32 }
#[repr(C)]
struct Screen { size: u32, whole: [i32; 4], free: [i32; 4], flags: u32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(extra: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Raw, menu: Raw, instance: Raw, data: Raw) -> Raw;
    fn DestroyWindow(window: Raw) -> i32;
    fn DefWindowProcW(window: Raw, message: u32, wparam: usize, lparam: isize) -> isize;
    fn PeekMessageW(message: *mut Message, window: Raw, first: u32, last: u32, remove: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn UpdateLayeredWindow(window: Raw, screen: Raw, place: *const [i32; 2], size: *const [i32; 2], source: Raw, from: *const [i32; 2], key: u32, blend: *const [u8; 4], flags: u32) -> i32;
    fn ShowWindow(window: Raw, how: i32) -> i32;
    fn SetForegroundWindow(window: Raw) -> i32;
    fn GetDC(window: Raw) -> Raw;
    fn ReleaseDC(window: Raw, dc: Raw) -> i32;
    fn GetCursorPos(point: *mut [i32; 2]) -> i32;
    fn MonitorFromPoint(point: Point, fallback: u32) -> Raw;
    fn GetMonitorInfoW(monitor: Raw, screen: *mut Screen) -> i32;
    fn SetCapture(window: Raw) -> Raw;
    fn ReleaseCapture() -> i32;
    fn LoadCursorW(instance: Raw, name: usize) -> Raw;
    fn GetKeyState(key: i32) -> i16;
    fn GetForegroundWindow() -> Raw;
    fn SetFocus(window: Raw) -> Raw;
    fn BringWindowToTop(window: Raw) -> i32;
    fn IsHungAppWindow(window: Raw) -> i32;
    fn GetWindowThreadProcessId(window: Raw, pid: *mut u32) -> u32;
    fn AttachThreadInput(mine: u32, other: u32, attach: i32) -> i32;
    fn OpenClipboard(window: Raw) -> i32;
    fn GetClipboardData(format: u32) -> Raw;
    fn CloseClipboard() -> i32;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: Raw) -> Raw;
    fn DeleteDC(dc: Raw) -> i32;
    pub fn CreateDIBSection(dc: Raw, picture: *const Picture, usage: u32, bits: *mut *mut u8, section: Raw, offset: u32) -> Raw;
    fn SelectObject(dc: Raw, object: Raw) -> Raw;
    fn DeleteObject(object: Raw) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Raw;
    fn GetCurrentThreadId() -> u32;
    fn GlobalLock(memory: Raw) -> Raw;
    fn GlobalUnlock(memory: Raw) -> i32;
    fn GlobalSize(memory: Raw) -> usize;
}

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain([0]).collect() }

/// What the person does with one of the windows. Places are counted from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { /** The icon near the clock: true for the right button. */ Icon(bool), /** The taskbar has just started again. */ Taskbar, Press([i32; 2]), Release, Double([i32; 2]), Right, Move([i32; 2]), Letter(u16), Key(u32), Wheel(i32) }

thread_local! {
    static EVENTS: RefCell<Vec<(usize, Event)>> = const { RefCell::new(vec![]) };
    /// The window where the person is writing.
    static WRITING: Cell<usize> = const { Cell::new(0) };
    // SAFETY: the name ends with a zero.
    static TASKBAR: u32 = unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) };
}

/// The message that Windows sends for the icon near the clock.
pub const TRAY: u32 = 0x8001;

extern "system" fn receive(window: Raw, message: u32, wparam: usize, lparam: isize) -> isize {
    let place = [lparam as i16 as i32, (lparam >> 16) as i16 as i32];
    let event = match message {
        TRAY => match lparam as u32 & 0xFFFF { 0x202 => Event::Icon(false), 0x205 => Event::Icon(true), _ => return 0 },
        _ if message >= 0xC000 && message == TASKBAR.with(|name| *name) => Event::Taskbar,
        // SAFETY: the window is ours, and this is its thread.
        0x201 => { unsafe { SetCapture(window) }; Event::Press(place) }
        0x202 => { unsafe { ReleaseCapture() }; Event::Release }
        0x203 => Event::Double(place),
        0x205 => Event::Right,
        0x200 => Event::Move(place),
        0x102 => Event::Letter(wparam as u16),
        // Up, down, and delete.
        0x100 if matches!(wparam, 0x26 | 0x28) => Event::Key(wparam as u32),
        0x20A => Event::Wheel((wparam >> 16) as i16 as i32 / 120),
        // A click on the panda must not take the keyboard from the program in use, unless it asks for words.
        0x21 => return if WRITING.get() == window as usize { 1 } else { 3 },
        // SAFETY: messages that are not for us go to Windows.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    };
    EVENTS.with_borrow_mut(|events| events.push((window as usize, event)));
    0
}

/// Lets Windows talk to the windows of this thread.
pub fn listen() {
    // SAFETY: the message is filled before it is read.
    unsafe {
        let mut message: Message = zeroed();
        while PeekMessageW(&mut message, null_mut(), 0, 0, 1) != 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

pub fn cursor() -> [i32; 2] {
    let mut point = [0; 2];
    // SAFETY: writes two numbers.
    unsafe { GetCursorPos(&mut point) };
    point
}

/// The button can be released while another program has the mouse, and that message is lost.
pub fn button_down() -> bool {
    // SAFETY: no pointer.
    unsafe { GetKeyState(1) < 0 }
}
pub fn shift_down() -> bool {
    // SAFETY: no pointer.
    unsafe { GetKeyState(0x10) < 0 }
}

/// The text that was copied, when the person pastes it.
pub fn pasted() -> String {
    let mut out = String::new();
    // SAFETY: the memory is locked while it is read, and its size is asked to Windows.
    unsafe {
        if OpenClipboard(null_mut()) == 0 { return out; }
        let memory = GetClipboardData(13);
        let text = if memory.is_null() { null_mut() } else { GlobalLock(memory) };
        if !text.is_null() {
            let letters = std::slice::from_raw_parts(text as *const u16, (GlobalSize(memory) / 2).min(400));
            out = String::from_utf16_lossy(letters.split(|letter| *letter == 0).next().unwrap_or(&[]));
            GlobalUnlock(memory);
        }
        CloseClipboard();
    }
    out
}

/// The window that has the keyboard.
// SAFETY: no pointer.
pub fn front() -> Raw { unsafe { GetForegroundWindow() } }

/// The part of the screen that the taskbar leaves free: left, top, right, bottom.
pub fn free(point: [i32; 2]) -> [f32; 4] {
    // SAFETY: the structure announces its size.
    unsafe {
        let mut info: Screen = zeroed();
        info.size = size_of::<Screen>() as u32;
        GetMonitorInfoW(MonitorFromPoint(Point { x: point[0], y: point[1] }, 2), &mut info);
        info.free.map(|side| side as f32)
    }
}

pub struct Surface {
    pub window: Raw,
    memory: Raw,
    canvas: Raw,
    first: Raw,
    bits: *mut u8,
    pub size: [i32; 2],
    shown: bool,
}

impl Surface {
    pub fn new() -> io::Result<Self> {
        // SAFETY: the names outlive the calls. Registering the same class twice only fails.
        unsafe {
            let (name, instance) = (wide("Vulnagotchi"), GetModuleHandleW(null()));
            RegisterClassW(&Class { style: 0x8, procedure: receive, extra: [0; 2], instance, icon: null_mut(), cursor: LoadCursorW(null_mut(), 32649), background: null_mut(), menu: null(), name: name.as_ptr() });
            // On top, layered, and absent from the taskbar.
            let window = CreateWindowExW(0x8 | 0x80 | 0x80000, name.as_ptr(), name.as_ptr(), 0x8000_0000, 0, 0, 8, 8, null_mut(), null_mut(), instance, null_mut());
            if window.is_null() { return Err(io::Error::last_os_error()); }
            Ok(Self { window, memory: CreateCompatibleDC(null_mut()), canvas: null_mut(), first: null_mut(), bits: null_mut(), size: [0; 2], shown: false })
        }
    }

    pub fn resize(&mut self, size: [i32; 2]) -> io::Result<()> {
        if self.size == size { return Ok(()); }
        self.forget();
        // SAFETY: `bits` stays valid as long as the canvas.
        unsafe {
            self.canvas = CreateDIBSection(null_mut(), &Picture::new(size), 0, &mut self.bits, null_mut(), 0);
            if self.canvas.is_null() { return Err(io::Error::last_os_error()); }
            self.first = SelectObject(self.memory, self.canvas);
        }
        self.size = size;
        Ok(())
    }

    fn forget(&mut self) {
        if self.canvas.is_null() { return; }
        // SAFETY: the canvas leaves the memory before it is deleted.
        unsafe {
            SelectObject(self.memory, self.first);
            DeleteObject(self.canvas);
        }
        (self.canvas, self.size) = (null_mut(), [0; 2]);
    }

    /// Blue, green, red, opacity.
    pub fn pixels(&mut self) -> &mut [u8] {
        if self.canvas.is_null() { return &mut []; }
        // SAFETY: the canvas has exactly this many bytes, and nobody else holds them.
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.size[0] * self.size[1] * 4) as usize) }
    }

    pub fn show(&mut self, place: [i32; 2], opacity: f32) {
        // SAFETY: the canvas has the announced size.
        unsafe {
            UpdateLayeredWindow(self.window, null_mut(), &place, &self.size, self.memory, &[0; 2], 0, &[0, 0, (opacity.clamp(0., 1.) * 255.) as u8, 1], 2);
            // 8 shows it without making it active.
            if !self.shown { ShowWindow(self.window, 8); }
        }
        self.shown = true;
    }

    pub fn hide(&mut self) {
        // SAFETY: the window is ours.
        if self.shown { unsafe { ShowWindow(self.window, 0) }; }
        self.shown = false;
    }

    pub fn shown(&self) -> bool { self.shown }

    pub fn has_keyboard(&self) -> bool { front() == self.window }

    /// Takes the keyboard, just after the person asked to write. The window must already be on the
    /// screen: Windows gives nothing to a hidden one.
    pub fn take_keyboard(&self) {
        WRITING.set(self.window as usize);
        if self.has_keyboard() { return; }
        // SAFETY: the window is ours. When Windows hesitates, sharing the state of the keyboard with the
        // program in front convinces it; the sharing ends at once.
        unsafe {
            SetForegroundWindow(self.window);
            let other = front();
            if other == self.window || other.is_null() || IsHungAppWindow(other) != 0 { return; }
            let (mine, thread) = (GetCurrentThreadId(), GetWindowThreadProcessId(other, null_mut()));
            if thread == mine || AttachThreadInput(mine, thread, 1) == 0 { return; }
            BringWindowToTop(self.window);
            SetForegroundWindow(self.window);
            SetFocus(self.window);
            AttachThreadInput(mine, thread, 0);
        }
    }

    /// Gives the keyboard back to the program that had it.
    pub fn give_keyboard(&self, before: Raw) {
        WRITING.set(0);
        // SAFETY: a window that no longer exists is refused without harm.
        if self.has_keyboard() && !before.is_null() { unsafe { SetForegroundWindow(before) }; }
    }

    pub fn events(&self) -> Vec<Event> { self.take(|event| !matches!(event, Event::Icon(_) | Event::Taskbar)) }

    /// What happens near the clock is also heard when the panda is hidden.
    pub fn calls(&self) -> Vec<Event> { self.take(|event| matches!(event, Event::Icon(_) | Event::Taskbar)) }

    fn take(&self, wanted: impl Fn(&Event) -> bool) -> Vec<Event> {
        let mine = self.window as usize;
        EVENTS.with_borrow_mut(|events| {
            let (own, others): (Vec<_>, Vec<_>) = events.drain(..).partition(|(window, event)| *window == mine && wanted(event));
            *events = others;
            own.into_iter().map(|(_, event)| event).collect()
        })
    }

    /// The place where a graphics card or a font can draw.
    pub fn with_dc<T>(&self, act: impl FnOnce(Raw) -> T) -> T {
        // SAFETY: the window is ours, and what was borrowed is given back.
        unsafe {
            let dc = GetDC(self.window);
            let out = act(dc);
            ReleaseDC(self.window, dc);
            out
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.forget();
        // SAFETY: nothing uses them after this.
        unsafe {
            DeleteDC(self.memory);
            DestroyWindow(self.window);
        }
    }
}
