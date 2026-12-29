//! What the panda says, above its head: a sentence, a line to write on, and buttons.

use super::{draft::Part, gl::Raw, surface::{CreateDIBSection, Event, Picture, Surface}};
use std::{io, ptr::null_mut, time::Instant};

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
    pub form: Option<Form>,
    pub buttons: Vec<&'static str>,
}

/// A line to write on, and a clock.
#[derive(Clone, PartialEq, Debug)]
pub struct Form { pub typed: String, pub day: String, pub clock: Option<[i64; 2]>, pub repeat: &'static str, pub focus: Part }

/// Something that can be clicked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone { Button(usize), Part(Part) }

struct Label { text: String, area: [i32; 4], size: f32, bold: bool, color: Color, middle: bool }

pub struct Bubble {
    pub surface: Surface,
    unit: f32,
    drawn: Option<(Words, Option<Zone>, i32, bool, bool)>,
    zones: Vec<(Zone, [i32; 4])>,
    over: Option<Zone>,
    pressed: Option<(Zone, Instant, u32)>,
    pub opacity: f32,
}

/// Room around the bubble for its shadow, and the height of its point.
const EDGE: f32 = 18.;
const POINT: f32 = 9.;

/// The letters are drawn this many times bigger, then reduced: their shapes stay true at every size.
const FINE: i32 = 4;

/// Draws or measures a text. Drawing gives how much each point is covered.
struct Pen { dc: Raw, unit: f32 }
impl Pen {
    fn new(unit: f32) -> Self {
        // SAFETY: a memory of its own.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            SetTextColor(dc, 0xFF_FFFF);
            SetBkMode(dc, 1);
            Self { dc, unit }
        }
    }
    fn write(&self, text: &str, size: f32, bold: bool, area: &mut [i32; 4], format: u32) {
        // The figures of Candara go up and down like letters: pretty in a sentence, not on a clock.
        let (face, size) = if size > 24. * self.unit { ("Trebuchet MS", size) } else { ("Candara", size * 1.12) };
        let face: Vec<u16> = face.encode_utf16().chain([0]).collect();
        let letters: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: the font leaves the memory before it is deleted. 4 asks for soft grey edges.
        unsafe {
            let font = CreateFontW(-(size * FINE as f32).round() as i32, 0, 0, 0, if bold { 700 } else { 400 }, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr());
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

    /// Follows the mouse, and gives what was touched and what was typed.
    pub fn listen(&mut self) -> (Vec<Zone>, Vec<Event>) {
        let (mut touched, mut rest) = (vec![], vec![]);
        let find = |zones: &[(Zone, [i32; 4])], [x, y]: [i32; 2]| zones.iter().find(|(_, [left, top, right, bottom])| (*left..*right).contains(&x) && (*top..*bottom).contains(&y)).map(|(zone, _)| *zone);
        for event in self.surface.events() {
            match event {
                Event::Move(place) => self.over = find(&self.zones, place),
                Event::Press(place) | Event::Double(place) => {
                    self.over = find(&self.zones, place);
                    self.pressed = self.over.map(|zone| (zone, Instant::now(), 0));
                    // The clock answers at once, the buttons when they are released.
                    if let Some(zone @ Zone::Part(_)) = self.over { touched.push(zone); }
                }
                Event::Release => if let Some((zone @ Zone::Button(_), ..)) = self.pressed.take() { if self.over == Some(zone) { touched.push(zone); } },
                Event::Wheel(turns) => if let Some(Zone::Part(part)) = self.over {
                    let (up, down) = match part { Part::Hour | Part::HourUp | Part::HourDown => (Part::HourUp, Part::HourDown), Part::Minute | Part::MinuteUp | Part::MinuteDown => (Part::MinuteUp, Part::MinuteDown), Part::DayBefore | Part::DayAfter => (Part::DayAfter, Part::DayBefore), _ => continue };
                    for _ in 0..turns.unsigned_abs().min(12) { touched.push(Zone::Part(if turns > 0 { up } else { down })); }
                },
                other => rest.push(other),
            }
        }
        // An arrow that is held turns faster and faster.
        if let Some((zone @ Zone::Part(Part::HourUp | Part::HourDown | Part::MinuteUp | Part::MinuteDown | Part::DayBefore | Part::DayAfter), since, count)) = &mut self.pressed {
            let held = since.elapsed().as_secs_f32() - 0.35;
            let wanted = if held < 0. { 0 } else { (held * 9. + (held - 0.8).max(0.) * 16.) as u32 };
            for _ in *count..wanted.min(*count + 5) { touched.push(*zone); }
            *count = wanted;
        }
        (touched, rest)
    }

    /// Puts the point of the bubble at this place of the screen. `low` is the place under the feet,
    /// for when there is no room above the head.
    pub fn show(&mut self, words: &Words, [x, y]: [f32; 2], low: f32, free: [f32; 4], caret: bool) -> io::Result<()> {
        let u = self.unit;
        let inner = 292. * u;
        let half = inner / 2. + EDGE * u;
        // Near an edge, the bubble stays on the screen and its point slides toward the panda.
        let middle = x.clamp(free[0] + half - 10. * u, free[2] - half + 10. * u);
        let slide = (x - middle).clamp(-inner / 2. + 26. * u, inner / 2. - 26. * u).round() as i32;
        let mut under = false;
        for _ in 0..2 {
            let state = (words.clone(), self.over, slide, caret, under);
            if self.drawn.as_ref() != Some(&state) {
                self.draw(words, slide, caret, under)?;
                self.drawn = Some(state);
            }
            let fits = y - self.surface.size[1] as f32 + EDGE * 2. * u >= free[1];
            if fits != under || low + self.surface.size[1] as f32 > free[3] { break; }
            under = true;
        }
        let top = if under { low - EDGE * u } else { (y - self.surface.size[1] as f32 + EDGE * u).max(free[1] - EDGE * u) };
        self.surface.show([(middle - half).round() as i32, top.round() as i32], self.opacity);
        Ok(())
    }

    pub fn hide(&mut self) {
        self.surface.hide();
        (self.drawn, self.over, self.pressed, self.opacity) = (None, None, None, 0.);
        self.zones.clear();
    }

    fn draw(&mut self, words: &Words, slide: i32, caret: bool, under: bool) -> io::Result<()> {
        let u = self.unit;
        let [edge, pad, inner] = [EDGE, 16., 292.].map(|size| (size * u).round() as i32);
        let step = |size: f32| (size * u).round() as i32;
        let (left, width) = (edge + pad, inner - pad * 2);
        let top = edge + if under { step(POINT) } else { 0 };
        let pen = Pen::new(u);
        let mut labels: Vec<Label> = vec![];
        self.zones.clear();
        let mut y = top + pad - step(2.);
        let mut paragraph = |y: &mut i32, text: &str, size: f32, bold: bool, color: Color| {
            let [_, high] = pen.measure(text, size * u, bold, width);
            labels.push(Label { text: text.into(), area: [left, *y, left + width, *y + high], size, bold, color, middle: false });
            *y += high;
        };
        paragraph(&mut y, &words.title, 15., true, INK);
        // The dark hollows: the line to write on, the hour, the minutes. True when the letters go there.
        let mut hollows: Vec<([i32; 4], bool)> = vec![];
        let (mut field, mut beam) = (None, None);
        if let Some(form) = &words.form {
            y += step(10.);
            let area = [left, y, left + width, y + step(36.)];
            let (text, color) = if form.typed.is_empty() { ("appeler l’école demain à 14h", SOFT) } else { (form.typed.as_str(), INK) };
            let [wide, _] = pen.measure(text, 14. * u, false, 100_000);
            // A long sentence shows its end, where the person writes.
            let from = left + step(12.) - (wide - (width - step(26.))).max(0);
            labels.push(Label { text: text.into(), area: [from, y + step(8.), from + wide + 4, area[3]], size: 14., bold: false, color, middle: false });
            hollows.push((area, form.focus == Part::Text));
            self.zones.push((Zone::Part(Part::Text), area));
            if caret && form.focus == Part::Text { beam = Some(if form.typed.is_empty() { left + step(12.) } else { from + wide + 1 }); }
            field = Some(area);
            y = area[3] + step(12.);

            // The clock: arrows above and below big numbers.
            let (box_w, arrow, high) = (step(58.), step(18.), step(40.));
            let minutes = left + width - box_w;
            let hours = minutes - step(14.) - box_w;
            for (x, value, up, down, part) in [(hours, form.clock.map(|clock| clock[0]), Part::HourUp, Part::HourDown, Part::Hour), (minutes, form.clock.map(|clock| clock[1]), Part::MinuteUp, Part::MinuteDown, Part::Minute)] {
                let middle = [x, y + arrow, x + box_w, y + arrow + high];
                hollows.push((middle, form.focus == part));
                labels.push(Label { text: value.map_or("--".into(), |value| format!("{value:02}")), area: middle, size: 27., bold: true, color: if value.is_some() { INK } else { SOFT }, middle: true });
                for (text, part, area) in [("▲", up, [x, y, x + box_w, y + arrow]), ("▼", down, [x, middle[3], x + box_w, middle[3] + arrow])] {
                    labels.push(Label { text: text.into(), area, size: 10., bold: false, color: if self.over == Some(Zone::Part(part)) { AMBER } else { SOFT }, middle: true });
                    self.zones.push((Zone::Part(part), area));
                }
                self.zones.push((Zone::Part(part), middle));
            }
            labels.push(Label { text: ":".into(), area: [hours + box_w, y + arrow - step(3.), minutes, y + arrow + high - step(3.)], size: 24., bold: true, color: SOFT, middle: true });
            // The day and how often, on the left.
            let (right, line) = (hours - step(12.), step(30.));
            let day = [left, y + step(5.), right, y + step(5.) + line];
            for (text, part, area) in [("‹", Part::DayBefore, [left, day[1], left + step(22.), day[3]]), ("›", Part::DayAfter, [right - step(22.), day[1], right, day[3]])] {
                labels.push(Label { text: text.into(), area, size: 18., bold: false, color: if self.over == Some(Zone::Part(part)) { AMBER } else { SOFT }, middle: true });
                self.zones.push((Zone::Part(part), area));
            }
            labels.push(Label { text: form.day.clone(), area: [left + step(20.), day[1], right - step(20.), day[3]], size: 12., bold: true, color: if form.clock.is_some() { INK } else { SOFT }, middle: true });
            let often = [left, day[3] + step(8.), right, day[3] + step(8.) + line];
            labels.push(Label { text: form.repeat.into(), area: often, size: 12., bold: false, color: if self.over == Some(Zone::Part(Part::Repeat)) { AMBER } else { INK }, middle: true });
            self.zones.push((Zone::Part(Part::Repeat), often));
            hollows.push((day, false));
            hollows.push((often, false));
            y += arrow * 2 + high + step(4.);
        }
        if !words.detail.is_empty() {
            y += step(4.);
            let [_, high] = pen.measure(&words.detail, 13. * u, false, width);
            labels.push(Label { text: words.detail.clone(), area: [left, y, left + width, y + high], size: 13., bold: false, color: SOFT, middle: false });
            y += high;
        }
        if !words.buttons.is_empty() {
            y += step(14.);
            let (mut x, high) = (left, step(32.));
            for (index, text) in words.buttons.iter().enumerate() {
                let wide = pen.measure(text, 13. * u, true, 100_000)[0] + step(24.);
                if x > left && x + wide > left + width { x = left; y += high + step(8.); }
                let area = [x, y, x + wide, y + high];
                self.zones.push((Zone::Button(index), area));
                labels.push(Label { text: (*text).into(), area, size: 13., bold: true, color: if index == 0 { PAPER } else { INK }, middle: true });
                x += wide + step(8.);
            }
            y += high;
        }
        let bottom = y + pad;
        let size = [inner + edge * 2, bottom + if under { 0 } else { step(POINT) } + edge];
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
        for label in &labels { pen.write(&label.text, label.size * u, label.bold, &mut { label.area }, if label.middle { 0x1 | 0x4 | 0x20 } else { 0x10 }); }
        // SAFETY: the drawing is finished before the points are read.
        let cover = unsafe { GdiFlush(); std::slice::from_raw_parts(bits, (w * h * 4 * FINE * FINE) as usize) };
        let ink_at = |x: i32, y: i32| {
            let sum: u32 = (0..FINE * FINE).map(|index| cover[(((y * FINE + index / FINE) * w * FINE + x * FINE + index % FINE) * 4 + 1) as usize] as u32).sum();
            sum as f32 / (255 * FINE * FINE) as f32
        };

        let card = [edge, top, edge + inner, bottom].map(|side| side as f32);
        let point = (w / 2 + slide) as f32;
        let over = self.over;
        let buttons: Vec<(usize, [f32; 4])> = self.zones.iter().filter_map(|(zone, area)| if let Zone::Button(index) = zone { Some((*index, area.map(|side| side as f32))) } else { None }).collect();
        let target = self.surface.pixels();
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                // The card, and its point aimed at the panda.
                let (out, back) = if under { (card[1] - POINT * u - py, py - card[1] - 4. * u) } else { (py - card[3] - POINT * u, card[3] - 4. * u - py) };
                let tip = ((px - point).abs() * 0.75 + out * 0.66).max(back);
                let shape = round_box(px, py, card, 14. * u).min(tip);
                let solid = (0.5 - shape).clamp(0., 1.);
                let shade = round_box(px, py - 5. * u, card, 14. * u).max(0.) / (EDGE * 0.72 * u);
                let shade = 0.34 * (1. - shade.min(1.)).powi(2);
                let mut color = PAPER;
                let mut paint = |new: Color, share: f32| for (value, new) in color.iter_mut().zip(new) { *value += (new - *value) * share; };
                paint(INK, 0.16 * (1. - (shape + 1.).abs()).clamp(0., 1.));
                for (area, active) in &hollows {
                    let inside = round_box(px, py, area.map(|side| side as f32), 9. * u);
                    if inside > 1. { continue; }
                    paint([0.; 3], 0.38 * (0.5 - inside).clamp(0., 1.));
                    if *active { paint(AMBER, 0.85 * (1. - (inside + 1.).abs()).clamp(0., 1.)); }
                }
                if let (Some(area), Some(at)) = (field, beam) { if (px - at as f32).abs() < 0.7 * u && py > area[1] as f32 + 9. * u && py < area[3] as f32 - 9. * u { paint(AMBER, 1.); } }
                for (index, area) in &buttons {
                    let inside = (0.5 - round_box(px, py, *area, 9. * u)).clamp(0., 1.);
                    let hot = over == Some(Zone::Button(*index));
                    if inside > 0. { if *index == 0 { paint(if hot { [255., 184., 98.] } else { AMBER }, inside) } else { paint(INK, inside * if hot { 0.2 } else { 0.1 }) } }
                }
                let ink = ink_at(x, y);
                if ink > 0. {
                    let clipped = field.is_some_and(|field| y >= field[1] && y < field[3] && (x < field[0] + step(10.) || x > field[2] - step(10.)));
                    if let Some(label) = labels.iter().find(|label| (label.area[0]..=label.area[2]).contains(&x) && (label.area[1]..=label.area[3]).contains(&y)).filter(|_| !clipped) { paint(label.color, ink); }
                }
                let alpha = solid * 0.965 + shade * (1. - solid);
                let at = ((y * w + x) * 4) as usize;
                for (channel, value) in [2, 1, 0].into_iter().zip(color) { target[at + channel] = (value * solid * 0.965) as u8; }
                target[at + 3] = (alpha * 255.) as u8;
            }
        }
        // SAFETY: the canvas leaves the memory before it is deleted.
        unsafe { SelectObject(pen.dc, old); DeleteObject(canvas); }
        Ok(())
    }
}
