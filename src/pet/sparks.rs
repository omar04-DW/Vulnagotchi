//! Small signs around the panda: hearts, stars, a drop of fear, the letters of sleep.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sign { Heart, Star, Sleep, Drop, Crumb }

struct Spark { sign: Sign, place: [f32; 2], speed: [f32; 2], age: f32, life: f32, size: f32 }

#[derive(Default)]
pub struct Sparks { all: Vec<Spark>, wait: f32 }

impl Sparks {
    /// Adds one from time to time. Places are counted from the feet, in units of the body, upward.
    pub fn often(&mut self, sign: Sign, every: f32, dt: f32, place: [f32; 2], mut roll: impl FnMut() -> f32) {
        self.wait -= dt;
        if self.wait > 0. { return; }
        self.wait = every * (0.7 + 0.6 * roll());
        self.add(sign, place, roll);
    }

    pub fn add(&mut self, sign: Sign, place: [f32; 2], mut roll: impl FnMut() -> f32) {
        if self.all.len() >= 40 { return; }
        let side = roll() * 2. - 1.;
        let (speed, life, size) = match sign {
            Sign::Heart => ([side * 0.25, 0.75], 1.5, 0.15 + 0.07 * roll()),
            Sign::Star => ([side * 1.6, 1.3 + roll()], 0.9, 0.14),
            Sign::Sleep => ([0.28, 0.42], 2.4, 0.15),
            Sign::Drop => ([side * 1.1, 0.7], 0.7, 0.1),
            Sign::Crumb => ([side * 0.6, 0.4], 0.6, 0.045),
        };
        let spread = if sign == Sign::Sleep { 0. } else { side * 0.45 };
        self.all.push(Spark { sign, place: [place[0] + spread, place[1] + roll() * 0.15], speed, age: 0., life, size });
    }

    pub fn update(&mut self, dt: f32) {
        for spark in &mut self.all {
            spark.age += dt;
            if matches!(spark.sign, Sign::Star | Sign::Drop | Sign::Crumb) { spark.speed[1] -= 4.5 * dt; }
            for axis in 0..2 { spark.place[axis] += spark.speed[axis] * dt; }
        }
        self.all.retain(|spark| spark.age < spark.life);
    }

    /// Lays them on a picture of blue, green, red and opacity, whose middle is at the feet.
    pub fn draw(&self, pixels: &mut [u8], [w, h]: [i32; 2], unit: f32) {
        for spark in &self.all {
            let t = spark.age / spark.life;
            let size = spark.size * unit * (t * 6.).min(1.) * if spark.sign == Sign::Sleep { 0.6 + 0.8 * t } else { 1. };
            let sway = if matches!(spark.sign, Sign::Heart | Sign::Sleep) { (spark.age * 4.).sin() * 0.08 } else { 0. };
            let (cx, cy) = (w as f32 / 2. + (spark.place[0] + sway) * unit, h as f32 / 2. - spark.place[1] * unit);
            let color = match spark.sign { Sign::Heart => [255., 92., 104.], Sign::Star => [255., 206., 84.], Sign::Sleep => [214., 226., 255.], Sign::Drop => [142., 205., 255.], Sign::Crumb => [150., 190., 70.] };
            let show = ((1. - t) * 3.).min(1.);
            let reach = (size * 1.5 + 2.) as i32;
            for y in (cy as i32 - reach).max(0)..(cy as i32 + reach).min(h) {
                for x in (cx as i32 - reach).max(0)..(cx as i32 + reach).min(w) {
                    // Distance to the shape, upward, in points of the screen.
                    let (px, py) = (x as f32 + 0.5 - cx, cy - y as f32 - 0.5);
                    let far = distance(spark.sign, px / size, py / size) * size;
                    let at = ((y * w + x) * 4) as usize;
                    // A thin dark line keeps it readable on a white window.
                    for (share, color) in [((1.7 - far).clamp(0., 1.) * 0.34 * show, [20., 14., 12.]), ((0.5 - far).clamp(0., 1.) * show, color)] {
                        for (channel, value) in [2, 1, 0].into_iter().zip(color) { pixels[at + channel] = (pixels[at + channel] as f32 * (1. - share) + value * share) as u8; }
                        pixels[at + 3] = (pixels[at + 3] as f32 * (1. - share) + 255. * share) as u8;
                    }
                }
            }
        }
    }
}

fn line(x: f32, y: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    (x - a[0] - dx * t).hypot(y - a[1] - dy * t)
}

fn distance(sign: Sign, x: f32, y: f32) -> f32 {
    match sign {
        Sign::Heart => {
            let (x, y) = (x.abs() / 1.05, (y + 0.95) / 1.65);
            let far = if x + y > 1. { (x - 0.25).hypot(y - 0.75) - 0.125f32.sqrt() } else { let m = (x + y).max(0.) * 0.5; x.hypot(y - 1.).min((x - m).hypot(y - m)) * (x - y).signum() };
            far * 1.2
        }
        Sign::Star => {
            let turn = std::f32::consts::PI / 5.;
            let angle = (x.atan2(y) + turn).rem_euclid(turn * 2.) - turn;
            let r = x.hypot(y);
            let (px, py) = (r * angle.sin().abs(), r * angle.cos());
            // The edge between an outer point and an inner one.
            let (ix, iy) = (0.45 * turn.sin(), 0.45 * turn.cos());
            let (ex, ey) = (ix, iy - 1.);
            let side = ex * (py - 1.) - ey * px;
            line(px, py, [0., 1.], [ix, iy]) * if side > 0. { 1. } else { -1. }
        }
        Sign::Sleep => line(x, y, [-0.55, 0.65], [0.55, 0.65]).min(line(x, y, [0.55, 0.65], [-0.55, -0.65])).min(line(x, y, [-0.55, -0.65], [0.55, -0.65])) - 0.17,
        Sign::Drop => { let low = (y + 0.25).max(-1.); x.hypot(low * if low > 0. { 0.55 } else { 1. }) - 0.6 * (1. - (low * 0.55).max(0.)) }
        Sign::Crumb => x.hypot(y) - 0.8,
    }
}
