//! What the panda can climb: the windows that are open and the folders of the desktop. Only their
//! places are asked, never their names nor what they show.

use super::{gl::Raw, motion::{Ledge, Spot}};
use crate::win::{self, guid, Object, Root};
use std::{mem::transmute, ptr::null_mut, sync::{Arc, Mutex}, time::Duration};

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(each: extern "system" fn(Raw, isize) -> i32, data: isize) -> i32;
    fn IsWindowVisible(window: Raw) -> i32;
    fn IsIconic(window: Raw) -> i32;
    fn GetClassNameW(window: Raw, name: *mut u16, size: i32) -> i32;
    fn GetWindowLongW(window: Raw, which: i32) -> i32;
    fn GetWindowThreadProcessId(window: Raw, pid: *mut u32) -> u32;
}
#[link(name = "dwmapi")]
extern "system" { fn DwmGetWindowAttribute(window: Raw, which: u32, out: *mut i32, size: u32) -> i32; }
#[link(name = "ole32")]
extern "system" { fn CoTaskMemFree(memory: Raw); }

extern "system" fn note(window: Raw, list: isize) -> i32 {
    // SAFETY: the list belongs to `windows`, which waits for the end of the enumeration.
    let list = unsafe { &mut *(list as *mut Vec<(usize, [f32; 4])>) };
    // SAFETY: plain questions about a window, with buffers of the announced size.
    unsafe {
        if IsWindowVisible(window) == 0 || IsIconic(window) != 0 { return 1; }
        let (mut hidden, mut pid) = (0, 0);
        DwmGetWindowAttribute(window, 14, &mut hidden, 4);
        GetWindowThreadProcessId(window, &mut pid);
        // Seen through by the mouse, or absent from the taskbar: a decoration, not a window. 0x20, 0x80.
        if hidden != 0 || pid == std::process::id() || GetWindowLongW(window, -20) & 0xA0 != 0 { return 1; }
        let mut name = [0u16; 64];
        GetClassNameW(window, name.as_mut_ptr(), 64);
        if ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&win::narrow(&name).as_str()) { return 1; }
        let mut area = [0i32; 4];
        if DwmGetWindowAttribute(window, 9, area.as_mut_ptr(), 16) == 0 && area[2] - area[0] > 8 && area[3] - area[1] > 8 { list.push((window as usize, area.map(|side| side as f32))); }
    }
    1
}

/// The windows that can be seen, from the front to the back.
pub fn windows() -> Vec<(usize, [f32; 4])> {
    let mut list = vec![];
    // SAFETY: the list outlives the call.
    unsafe { EnumWindows(note, &mut list as *mut Vec<_> as isize) };
    list
}

/// What is left of a line once these parts are hidden.
fn cut(mut parts: Vec<[f32; 2]>, hidden: impl Iterator<Item = [f32; 2]>) -> Vec<[f32; 2]> {
    for [from, to] in hidden {
        parts = parts.into_iter().flat_map(|[left, right]| [[left, right.min(from)], [left.max(to), right]]).filter(|[left, right]| right > left).collect();
        // The two halves are the same when nothing was hidden.
        parts.dedup();
    }
    parts
}

/// Where the panda can stand, among windows given from the front to the back.
pub fn ledges(windows: &[(usize, [f32; 4])], icons: &[[f32; 4]], free: [f32; 4], unit: f32) -> Vec<Ledge> {
    let mut out = vec![];
    let room = |top: f32| top > free[1] + unit * 2.5 && top < free[3] - unit * 1.2;
    let inside = |[left, right]: [f32; 2]| [left.max(free[0]), right.min(free[2])];
    for (index, (id, area)) in windows.iter().enumerate() {
        let front = &windows[..index];
        let [left, top, right, bottom] = *area;
        if !room(top) || right - left < unit * 3. || bottom - top < unit * 1.2 { continue; }
        let over = front.iter().filter(|(_, other)| other[1] < top && other[3] > top - unit * 0.5 || (other[1] - top).abs() < 1.).map(|(_, other)| [other[0], other[2]]);
        let tops: Vec<[f32; 2]> = cut(vec![inside([left, right])], over).into_iter().filter(|[from, to]| to - from > unit * 1.7).collect();
        if tops.is_empty() { continue; }
        let low = bottom.min(free[3]);
        let side = |x: f32, way: f32| {
            let hidden: f32 = front.iter().filter(|(_, other)| other[0] < x + 2. && other[2] > x - 2.).map(|(_, other)| (other[3].min(low) - other[1].max(top)).max(0.)).sum();
            // Room for its body outside, and its hands on something that is really there.
            hidden < (low - top) * 0.02 && x + way * unit * 1.7 > free[0] && x + way * unit * 1.7 < free[2] && x > free[0] + 4. && x < free[2] - 4.
        };
        out.push(Ledge { spot: Spot::Window(*id), area: *area, sides: [side(left, -1.), side(right, 1.)], tops });
    }
    for (index, area) in icons.iter().enumerate() {
        let [left, top, right, bottom] = *area;
        // A folder under a window cannot be seen, so nobody can stand on it.
        if room(top) && !windows.iter().any(|(_, other)| other[0] < right && other[2] > left && other[1] < bottom && other[3] > top) { out.push(Ledge { spot: Spot::Icon(index), area: *area, tops: vec![[left, right]], sides: [false; 2] }); }
    }
    out
}

/// The places of the folders and files of the desktop.
fn icons(zoom: f32) -> Option<Vec<[f32; 4]>> {
    if win::number(Root::User, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "HideIcons") == win::Found::Yes(1) { return Some(vec![]); }
    let shell = Object::new(&guid("9BA05972-F6A8-11CF-A442-00A0C90A8F39"), &guid("85CB6900-4D95-11CF-960C-0080C7F4EE85"))?;
    // SAFETY: the places in the tables are those of exdisp.h, servprov.h and shobjidl_core.h.
    unsafe {
        let empty = [0u64; 3];
        let (mut window, mut out) = (0i32, null_mut());
        let find: extern "system" fn(Raw, *const [u64; 3], *const [u64; 3], i32, *mut i32, i32, *mut Raw) -> i32 = transmute(shell.function(15));
        // 8: the desktop. 1: give the object.
        if find(shell.raw(), &empty, &empty, 8, &mut window, 1, &mut out) != 0 { return None; }
        let services = Object::given(out)?.like(&guid("6D5140C1-7436-11CE-8034-00AA006009FA"))?;
        let ask: extern "system" fn(Raw, *const [u8; 16], *const [u8; 16], *mut Raw) -> i32 = transmute(services.function(3));
        let mut out = null_mut();
        if ask(services.raw(), &guid("4C96BE40-915C-11CF-99D3-00AA004AE837"), &guid("000214E2-0000-0000-C000-000000000046"), &mut out) < 0 { return None; }
        let view = Object::given(Object::given(out)?.read(15, null_mut::<std::ffi::c_void>())?)?.like(&guid("CDE725B0-CCC9-4519-917E-325D72FAB4CE"))?;
        let count: extern "system" fn(Raw, u32, *mut i32) -> i32 = transmute(view.function(7));
        let item: extern "system" fn(Raw, i32, *mut Raw) -> i32 = transmute(view.function(6));
        let place: extern "system" fn(Raw, Raw, *mut [i32; 2]) -> i32 = transmute(view.function(11));
        let mut total = 0;
        if count(view.raw(), 2, &mut total) < 0 { return None; }
        let [wide, _] = view.read(12, [0i32; 2]).unwrap_or([75, 75]);
        let mut found = vec![];
        for index in 0..total.min(200) {
            let (mut id, mut point) = (null_mut(), [0i32; 2]);
            if item(view.raw(), index, &mut id) < 0 { continue; }
            if place(view.raw(), id, &mut point) >= 0 {
                let [x, y] = point.map(|value| value as f32);
                // The picture is 48 points wide, in the middle of its cell.
                let half = (wide as f32 * 0.5).min(38. * zoom);
                found.push([x + 24. * zoom - half, y, x + 24. * zoom + half, y + 72. * zoom]);
            }
            CoTaskMemFree(id);
        }
        Some(found)
    }
}

/// Looks at the folders from time to time, on its own thread: Explorer can be slow to answer.
pub fn watch_icons(zoom: f32) -> Arc<Mutex<Vec<[f32; 4]>>> {
    let shared = Arc::new(Mutex::new(vec![]));
    let out = shared.clone();
    std::thread::spawn(move || {
        win::prepare_objects();
        loop {
            if let Some(found) = icons(zoom) { *shared.lock().unwrap() = found; }
            std::thread::sleep(Duration::from_secs(6));
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_parts_are_not_climbed() {
        let free = [0., 0., 1920., 1032.];
        let back = (1, [200., 400., 1200., 900.]);
        let seen = |windows: &[(usize, [f32; 4])]| ledges(windows, &[[20., 600., 90., 680.]], free, 58.);
        let alone = seen(&[back]);
        assert_eq!((alone.len(), alone[0].sides, alone[0].tops.clone()), (2, [true, true], vec![[200., 1200.]]));
        // One in front hides the middle of the top, another the whole left side, a last one everything.
        assert_eq!(seen(&[(2, [500., 300., 700., 500.]), back]).iter().find(|ledge| ledge.spot == Spot::Window(1)).unwrap().tops, [[200., 500.], [700., 1200.]]);
        assert_eq!(seen(&[(2, [100., 500., 400., 1000.]), back]).iter().find(|ledge| ledge.spot == Spot::Window(1)).unwrap().sides, [false, true]);
        assert_eq!(seen(&[(2, [0., 0., 1920., 1032.]), back]), []);
        // Too high for its head, too low, or too narrow.
        assert_eq!(ledges(&[(1, [200., 60., 1200., 900.]), (2, [200., 1000., 1200., 1032.]), (3, [1500., 500., 1600., 900.])], &[], free, 58.), []);
    }

    #[test]
    fn this_desktop_can_be_seen() {
        win::prepare_objects();
        println!("{} fenêtres, dossiers {:?}", windows().len(), icons(1.).map(|list| (list.len(), list.first().copied())));
    }
}
