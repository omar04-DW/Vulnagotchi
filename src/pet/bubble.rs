//! What the panda says, above its head: a sentence, a line to write on, and buttons.

use super::{gl::Raw, surface::{CreateDIBSection, Event, Picture, Surface}};
use std::{io, ptr::null_mut};

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Raw;
    fn CreateCompatibleDC(dc: Raw) -> Raw;
    fn DeleteDC(dc: Raw) -> i32;
    fn SelectObject(dc: Raw, object: Raw) -> Raw;
    fn DeleteObject(object: Raw) -> i32;
    fn SetTextColor(dc: Raw, color: u32) -> u32;
    fn SetBkMode(dc: Raw, mode: i32) -> i32;
    fn GdiFlush() -> i32;
}
#[link(name = "user32")]
extern "system" { fn DrawTextW(dc: Raw, text: *const u16, length: i32, area: *mut [i32; 4], format: u32) -> i32; }

type Color = [f32; 3];
const PAPER: Color = [22., 27., 19.];
const INK: Color = [243., 239., 226.];
const SOFT: Color = [168., 170., 150.];
const AMBER: Color = [240., 160., 66.];

/// What to show. Two equal contents give the same picture.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Words {
    pub title: String,
    pub detail: String,
    pub typed: Option<String>,
    pub buttons: Vec<&'static str>,
}

struct Label { text: String, area: [i32; 4], size: f32, bold: bool, color: Color }

pub struct Bubble {
    pub surface: Surface,
    unit: f32,
    drawn: Option<(Words, Option<usize>, i32, bool)>,
    zones: Vec<[i32; 4]>,
    over: Option<usize>,
    pressed: Option<usize>,
    pub opacity: f32,
}

/// Room around the bubble for its shadow, and the height of its point.
const EDGE: f32 = 18.;
const POINT: f32 = 9.;

/// The letters are drawn this many times bigger, then reduced: their shapes stay true at every size.
const FINE: i32 = 4;

/// Draws or measures a text. Drawing gives how much each point is covered.
struct Pen { dc: Raw }
impl Pen {
    fn new() -> Self {
        // SAFETY: a memory of its own.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            SetTextColor(dc, 0xFF_FFFF);
            SetBkMode(dc, 1);
            Self { dc }
        }
    }
    fn write(&self, text: &str, size: f32, bold: bool, area: &mut [i32; 4], format: u32) {
        let face: Vec<u16> = "Segoe UI".encode_utf16().chain([0]).collect();
        let letters: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: the font leaves the memory before it is deleted. 4 asks for soft grey edges.
        unsafe {
            let font = CreateFontW(-(size * FINE as f32).round() as i32, 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr());
            let old = SelectObject(self.dc, font);
            let mut large = area.map(|side| side.saturating_mul(FINE));
            DrawTextW(self.dc, letters.as_ptr(), letters.len() as i32, &mut large, format | 0x800);
            // Rounded up, so that a text always fits in the box measured for it.
            *area = large.map(|side| (side + FINE - 1).div_euclid(FINE));
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }
    /// Width and height once cut into lines.
    fn measure(&self, text: &str, size: f32, bold: bool, width: i32) -> [i32; 2] {
        let mut area = [0, 0, width, 0];
        self.write(text, size, bold, &mut area, 0x400 | 0x10);
        [area[2], area[3]]
    }
}
impl Drop for Pen {
    // SAFETY: nothing uses it after this.
    fn drop(&mut self) { unsafe { DeleteDC(self.dc) }; }
}

/// Distance to a box with round corners: negative inside.
fn round_box(x: f32, y: f32, [left, top, right, bottom]: [f32; 4], radius: f32) -> f32 {
    let [w, h] = [(right - left) / 2., (bottom - top) / 2.];
    let (dx, dy) = ((x - left - w).abs() - w + radius, (y - top - h).abs() - h + radius);
    dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - radius
}

impl Bubble {
    pub fn new(unit: f32) -> io::Result<Self> {
        Ok(Self { surface: Surface::new()?, unit, drawn: None, zones: vec![], over: None, pressed: None, opacity: 0. })
    }

    /// Follows the mouse, and gives the button that was chosen and the letters that were typed.
    pub fn listen(&mut self) -> (Option<usize>, Vec<Event>) {
        let (mut chosen, mut rest) = (None, vec![]);
        let find = |zones: &[[i32; 4]], [x, y]: [i32; 2]| zones.iter().position(|[left, top, right, bottom]| (*left..*right).contains(&x) && (*top..*bottom).contains(&y));
        for event in self.surface.events() {
            match event {
                Event::Move(place) => self.over = find(&self.zones, place),
                Event::Press(place) => { self.over = find(&self.zones, place); self.pressed = self.over; }
                Event::Release => { if self.pressed.is_some() && self.pressed == self.over { chosen = self.pressed; } self.pressed = None; }
                other => rest.push(other),
            }
        }
        (chosen, rest)
    }

    /// Puts the point of the bubble at this place of the screen.
    pub fn show(&mut self, words: &Words, [x, y]: [f32; 2], free: [f32; 4], caret: bool) -> io::Result<()> {
        let u = self.unit;
        let inner = 292. * u;
        let half = inner / 2. + EDGE * u;
        // Near an edge, the bubble stays on the screen and its point slides toward the panda.
        let middle = x.clamp(free[0] + half - 10. * u, free[2] - half + 10. * u);
        let slide = (x - middle).clamp(-inner / 2. + 26. * u, inner / 2. - 26. * u).round() as i32;
        let state = (words.clone(), self.over, slide, caret);
        if self.drawn.as_ref() != Some(&state) {
            self.draw(words, slide, caret)?;
            self.drawn = Some(state);
        }
        let top = (y - self.surface.size[1] as f32 + EDGE * u).max(free[1]);
        self.surface.show([(middle - half).round() as i32, top.round() as i32], self.opacity);
        Ok(())
    }

    pub fn hide(&mut self) {
        self.surface.hide();
        (self.drawn, self.over, self.pressed, self.opacity) = (None, None, None, 0.);
        self.zones.clear();
    }

    fn draw(&mut self, words: &Words, slide: i32, caret: bool) -> io::Result<()> {
        let u = self.unit;
        let [edge, pad, inner] = [EDGE, 16., 292.].map(|size| (size * u).round() as i32);
        let step = |size: f32| (size * u).round() as i32;
        let (left, width) = (edge + pad, inner - pad * 2);
        let pen = Pen::new();
        let mut labels: Vec<Label> = vec![];
        let mut y = edge + pad - step(2.);
        for (text, size, bold, color) in [(&words.title, 15., true, INK), (&words.detail, 13., false, SOFT)] {
            // The line to write on stands between the two.
            if color == SOFT {
                if let Some(typed) = &words.typed {
                    y += step(10.);
                    let high = step(36.);
                    let (text, color) = if typed.is_empty() { ("appeler l’école demain à 14h".to_string(), SOFT) } else { (typed.clone(), INK) };
                    let [wide, _] = pen.measure(&text, 14. * u, false, 100_000);
                    // A long sentence shows its end, where the person writes.
                    let from = left + step(12.) - (wide - (width - step(26.))).max(0);
                    labels.push(Label { text, area: [from, y + step(8.), from + wide + 4, y + high], size: 14., bold: false, color });
                    labels.push(Label { text: String::new(), area: [left, y, left + width, y + high], size: if caret { (if typed.is_empty() { left + step(12.) } else { from + wide + 1 }) as f32 } else { -1. }, bold: true, color: AMBER });
                    y += high + step(2.);
                }
            }
            if text.is_empty() { continue; }
            y += if color == SOFT { step(4.) } else { 0 };
            let [_, high] = pen.measure(text, size * u, bold, width);
            labels.push(Label { text: text.clone(), area: [left, y, left + width, y + high], size, bold, color });
            y += high;
        }
        self.zones.clear();
        if !words.buttons.is_empty() {
            y += step(14.);
            let (mut x, high) = (left, step(32.));
            for text in &words.buttons {
                let wide = pen.measure(text, 13. * u, true, 100_000)[0] + step(24.);
                if x > left && x + wide > left + width { x = left; y += high + step(8.); }
                self.zones.push([x, y, x + wide, y + high]);
                x += wide + step(8.);
            }
            y += high;
        }
        let bottom = y + pad;
        let size = [inner + edge * 2, bottom + step(POINT) + edge];
        self.surface.resize(size)?;
        let [w, h] = size;

        // The letters first, white on black: their grey says how much each point is covered.
        let mut bits = null_mut();
        // SAFETY: the picture has the size read below, and lives until the end of the function.
        let (canvas, old) = unsafe {
            let canvas = CreateDIBSection(null_mut(), &Picture::new([w * FINE, h * FINE]), 0, &mut bits, null_mut(), 0);
            if canvas.is_null() { return Err(io::Error::last_os_error()); }
            (canvas, SelectObject(pen.dc, canvas))
        };
        let mut layers: Vec<([i32; 4], Color)> = vec![];
        for label in labels.iter().filter(|label| !label.text.is_empty()) {
            pen.write(&label.text, label.size * u, label.bold, &mut { label.area }, 0x10);
            layers.push((label.area, label.color));
        }
        let field = labels.iter().find(|label| label.text.is_empty());
        for (index, (text, zone)) in words.buttons.iter().zip(&self.zones).enumerate() {
            pen.write(text, 13. * u, true, &mut { *zone }, 0x1 | 0x4 | 0x20);
            layers.push((*zone, if index == 0 { PAPER } else { INK }));
        }
        // SAFETY: the drawing is finished before the points are read.
        let cover = unsafe { GdiFlush(); std::slice::from_raw_parts(bits, (w * h * 4 * FINE * FINE) as usize) };
        let ink_at = |x: i32, y: i32| {
            let sum: u32 = (0..FINE * FINE).map(|index| cover[(((y * FINE + index / FINE) * w * FINE + x * FINE + index % FINE) * 4 + 1) as usize] as u32).sum();
            sum as f32 / (255 * FINE * FINE) as f32
        };

        let card = [edge, edge, edge + inner, bottom].map(|side| side as f32);
        let point = (w / 2 + slide) as f32;
        let (over, zones) = (self.over, self.zones.clone());
        let target = self.surface.pixels();
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                // The card, and its point aimed at the panda.
                let tip = ((px - point).abs() * 0.75 + (py - card[3] - POINT * u) * 0.66).max(card[3] - 4. * u - py);
                let shape = round_box(px, py, card, 14. * u).min(tip);
                let solid = (0.5 - shape).clamp(0., 1.);
                let shade = round_box(px, py - 5. * u, card, 14. * u).max(0.) / (EDGE * 0.72 * u);
                let shade = 0.34 * (1. - shade.min(1.)).powi(2);
                let mut color = PAPER;
                let mut paint = |new: Color, share: f32| for (value, new) in color.iter_mut().zip(new) { *value += (new - *value) * share; };
                paint(INK, 0.16 * (1. - (shape + 1.).abs()).clamp(0., 1.));
                if let Some(field) = field {
                    let inside = round_box(px, py, field.area.map(|side| side as f32), 9. * u);
                    paint([0.; 3], 0.38 * (0.5 - inside).clamp(0., 1.));
                    paint(AMBER, 0.75 * (1. - (inside + 1.).abs()).clamp(0., 1.));
                    if field.size > 0. && (px - field.size).abs() < 0.7 * u && py > field.area[1] as f32 + 9. * u && py < field.area[3] as f32 - 9. * u { paint(AMBER, 1.); }
                }
                for (index, zone) in zones.iter().enumerate() {
                    let inside = (0.5 - round_box(px, py, zone.map(|side| side as f32), 9. * u)).clamp(0., 1.);
                    if inside > 0. { if index == 0 { paint(if over == Some(0) { [255., 184., 98.] } else { AMBER }, inside) } else { paint(INK, inside * if over == Some(index) { 0.2 } else { 0.1 }) } }
                }
                let at = ((y * w + x) * 4) as usize;
                let ink = ink_at(x, y);
                if ink > 0. {
                    let clipped = field.is_some_and(|field| y >= field.area[1] && y < field.area[3] && (x < field.area[0] + step(10.) || x > field.area[2] - step(10.)));
                    if let Some((_, color)) = layers.iter().find(|([left, top, right, bottom], _)| (*left..=*right).contains(&x) && (*top..=*bottom).contains(&y)).filter(|_| !clipped) { paint(*color, ink); }
                }
                let alpha = solid * 0.965 + shade * (1. - solid);
                for (channel, value) in [2, 1, 0].into_iter().zip(color) { target[at + channel] = (value * solid * 0.965) as u8; }
                target[at + 3] = (alpha * 255.) as u8;
            }
        }
        // SAFETY: the canvas leaves the memory before it is deleted.
        unsafe { SelectObject(pen.dc, old); DeleteObject(canvas); }
        Ok(())
    }
}
