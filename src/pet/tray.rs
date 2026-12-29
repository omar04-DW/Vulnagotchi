//! The small icon near the clock: a click opens the forest, the other button calls the panda.

use super::{gl::Raw, surface};
use std::{mem::{size_of, zeroed}, ptr::null};

#[repr(C)]
struct Icon { size: u32, window: Raw, id: u32, flags: u32, message: u32, icon: Raw, tip: [u16; 128], state: u32, mask: u32, info: [u16; 256], version: u32, title: [u16; 64], kind: u32, guid: [u32; 4], balloon: Raw }

#[link(name = "shell32")]
extern "system" { fn Shell_NotifyIconW(what: u32, icon: *const Icon) -> i32; }
#[link(name = "user32")]
extern "system" {
    fn LoadImageW(instance: Raw, name: usize, kind: u32, w: i32, h: i32, flags: u32) -> Raw;
    fn GetSystemMetrics(index: i32) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(name: *const u16) -> Raw; }

/// The pictures inside the program, by their number in build.rs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face { Well = 1, Worried = 2, Afraid = 3 }

pub struct Tray { window: Raw, now: Option<(Face, String)> }

impl Tray {
    pub fn new(window: Raw) -> Self { Self { window, now: None } }

    fn send(&self, what: u32) -> bool {
        // SAFETY: the structure announces its size, and Windows copies it before the call returns.
        unsafe {
            let mut icon: Icon = zeroed();
            (icon.size, icon.window, icon.id) = (size_of::<Icon>() as u32, self.window, 1);
            if let Some((face, tip)) = &self.now {
                // 1: messages, 2: a picture, 4: the words under the mouse. 0x8000: Windows keeps the picture for all.
                (icon.flags, icon.message) = (7, surface::TRAY);
                let side = GetSystemMetrics(49);
                icon.icon = LoadImageW(GetModuleHandleW(null()), *face as usize, 1, side, side, 0x8000);
                for (place, letter) in icon.tip[..127].iter_mut().zip(tip.encode_utf16()) { *place = letter; }
            }
            Shell_NotifyIconW(what, &icon) != 0
        }
    }

    /// Changes the picture and the words, only when they are different.
    pub fn show(&mut self, face: Face, tip: &str) {
        if self.now.as_ref().is_some_and(|(old, words)| *old == face && words == tip) { return; }
        self.now = Some((face, tip.into()));
        // The taskbar may not be ready yet: the next look tries again.
        if !self.send(1) && !self.send(0) { self.now = None; }
    }

    /// The taskbar has started again, and has forgotten everything.
    pub fn again(&mut self) { self.now = None; }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.now = None;
        self.send(2);
    }
}
