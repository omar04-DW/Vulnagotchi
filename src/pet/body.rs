//! The bones of the panda, and what its body does for each mood. Angles are in radians.

pub type Matrix = [f32; 16];
pub const RINGS: usize = 10;
const TAIL: usize = 16;
pub const BONES: usize = TAIL + 10;

const IDENTITY: Matrix = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|index| (0..4).map(|step| a[index % 4 + step * 4] * b[index / 4 * 4 + step]).sum())
}

fn travel(x: f32, y: f32, z: f32) -> Matrix {
    let mut out = IDENTITY;
    out[12..15].copy_from_slice(&[x, y, z]);
    out
}

/// Turns around one axis: 0 for x, 1 for y, 2 for z.
pub fn turn(axis: usize, angle: f32) -> Matrix {
    let (s, c) = angle.sin_cos();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut out = IDENTITY;
    out[a * 4 + a] = c;
    out[a * 4 + b] = s;
    out[b * 4 + a] = -s;
    out[b * 4 + b] = c;
    out
}

fn sized(size: f32) -> Matrix {
    let mut out = IDENTITY;
    for axis in 0..3 { out[axis * 5] = size; }
    out
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Three angles (x, y, z), then a move.
type Joint = [f32; 6];

/// Everything that can move, as plain numbers: two poses can be blended without knowing what they mean.
#[derive(Clone, Copy)]
pub struct Pose {
    pub joints: [Joint; TAIL],
    pub tail: [[f32; 3]; 10],
    pub breath: f32,
    pub brow: f32,
    pub lids: [f32; 2],
    /// 0 sitting, 1 on four legs.
    pub stance: f32,
    pub droop: f32,
    /// How wide its steps are.
    pub pace: f32,
}

pub const HIPS: usize = 0;
const CHEST: usize = 1;
const HEAD: usize = 2;
const EARS: [usize; 2] = [3, 4];
const ARMS: [usize; 2] = [5, 7];
const HANDS: [usize; 2] = [6, 8];
const LEGS: [usize; 2] = [9, 10];
const JAW: usize = 15;
/// The bone each one hangs from, in the order of the file.
const PARENT: [usize; TAIL] = [0, 0, 1, 2, 2, 1, 5, 1, 7, 0, 0, 2, 2, 2, 2, 2];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Happy, Calm, Sick, Scared, Asleep, Walking, Petted, Held, Eating, Calling, Climbing, Leaping, Crouching, Surprised, Tickled, Dizzy, Joy, Yawning, Grooming, Stretching, Reaching }

impl Pose {
    pub fn of(mood: Mood) -> Self {
        let mut pose = Self { joints: [[0.; 6]; TAIL], tail: [[0.; 3]; 10], breath: 0., brow: 0., lids: [0.03; 2], stance: 0., droop: 0., pace: 0. };
        let mut set = |bone: usize, values: &[f32]| pose.joints[bone][..values.len()].copy_from_slice(values);
        // The left side, and its mirror.
        fn both(set: &mut dyn FnMut(usize, &[f32]), bones: [usize; 2], [x, y, z]: [f32; 3]) {
            set(bones[0], &[x, y, z]);
            set(bones[1], &[x, -y, -z]);
        }
        match mood {
            Mood::Happy => { set(HEAD, &[-0.04, 0., 0.1]); set(JAW, &[0.12]); pose.brow = 0.05; }
            Mood::Calm => { set(HEAD, &[0.02, 0., 0.05]); pose.lids = [0.14; 2]; pose.droop = 0.12; }
            Mood::Sick => { set(CHEST, &[0.16, 0., 0.03]); set(HEAD, &[0.3, 0.05, 0.2]); both(&mut set, EARS, [0., 0., -0.45]); pose.brow = -0.3; pose.lids = [0.5; 2]; pose.droop = 0.84; }
            Mood::Scared => { set(HIPS, &[0., 0., 0., 0., 0.1]); set(CHEST, &[-0.12]); set(JAW, &[0.34]); both(&mut set, ARMS, [-2.2, 0.15, 0.95]); both(&mut set, HANDS, [-0.35, 0., 0.15]); both(&mut set, EARS, [0.1, 0., -0.2]); pose.brow = -0.12; pose.lids = [-0.12; 2]; pose.droop = 0.05; }
            // One arm up, to be noticed.
            Mood::Calling => { set(HEAD, &[-0.06, 0., -0.12]); set(JAW, &[0.26]); set(ARMS[1], &[-2.1, -0.15, -1.15]); set(HANDS[1], &[-0.35, 0., -0.15]); pose.brow = 0.1; }
            Mood::Asleep => { set(CHEST, &[0.2, 0., 0.05]); set(HEAD, &[0.42, 0.2, 0.28]); both(&mut set, EARS, [0., 0., -0.2]); pose.lids = [1.; 2]; pose.droop = 0.85; }
            Mood::Walking => { set(HEAD, &[0.05]); (pose.stance, pose.pace) = (1., 1.); }
            Mood::Climbing => { set(HEAD, &[-0.04]); both(&mut set, ARMS, [-0.35, 0., 0.1]); both(&mut set, LEGS, [0.2, 0., 0.1]); (pose.stance, pose.pace) = (1., 1.45); }
            Mood::Leaping => { set(HEAD, &[-0.24]); set(CHEST, &[-0.14]); both(&mut set, ARMS, [-1.05, 0., 0.1]); both(&mut set, LEGS, [0.95, 0., 0.05]); both(&mut set, EARS, [0.2, 0., -0.3]); pose.lids = [-0.05; 2]; pose.stance = 1.; }
            Mood::Crouching => { set(CHEST, &[0.1]); set(HEAD, &[-0.42]); both(&mut set, ARMS, [-0.12, 0., 0.]); pose.lids = [-0.08; 2]; pose.stance = 1.; }
            Mood::Stretching => { set(HIPS, &[0.12, 0., 0., 0., 0.08]); set(CHEST, &[0.2]); set(HEAD, &[-0.55]); set(JAW, &[0.3]); both(&mut set, ARMS, [-0.95, 0., 0.08]); pose.lids = [0.95; 2]; pose.stance = 1.; }
            Mood::Surprised => { set(HIPS, &[-0.06, 0., 0., 0., 0.03]); set(HEAD, &[-0.12]); set(JAW, &[0.4]); both(&mut set, ARMS, [-0.7, 0.1, 0.5]); both(&mut set, EARS, [0.15, 0., 0.22]); pose.brow = 0.22; pose.lids = [-0.15; 2]; }
            Mood::Tickled => { set(HIPS, &[-0.12]); set(HEAD, &[-0.2, 0., 0.12]); set(JAW, &[0.42]); both(&mut set, ARMS, [-0.75, 0.35, -0.2]); both(&mut set, LEGS, [-0.3, 0., 0.12]); both(&mut set, EARS, [0., 0., -0.3]); pose.brow = 0.25; pose.lids = [0.9; 2]; }
            Mood::Dizzy => { set(CHEST, &[0.05]); set(HEAD, &[0.12]); set(JAW, &[0.22]); both(&mut set, EARS, [0., 0., -0.55]); both(&mut set, ARMS, [-0.15, 0., 0.45]); pose.brow = 0.3; pose.lids = [0.45, 0.6]; pose.droop = 0.4; }
            Mood::Joy => { set(HEAD, &[-0.18]); set(JAW, &[0.42]); both(&mut set, ARMS, [-2.2, 0.15, 1.05]); both(&mut set, HANDS, [-0.35, 0., 0.15]); both(&mut set, LEGS, [-0.12, 0., 0.15]); pose.brow = 0.25; pose.lids = [0.82; 2]; }
            Mood::Yawning => { set(CHEST, &[-0.12]); set(HEAD, &[-0.42, 0., 0.08]); set(JAW, &[0.75]); set(ARMS[1], &[-1.25, -0.1, 0.12]); set(HANDS[1], &[-0.6]); both(&mut set, EARS, [0., 0., -0.35]); pose.brow = 0.2; pose.lids = [1.; 2]; }
            Mood::Grooming => { set(HEAD, &[0.24, -0.2, -0.16]); set(JAW, &[0.18]); set(ARMS[1], &[-1.2, -0.3, 0.2]); set(HANDS[1], &[-0.75]); pose.lids = [0.8; 2]; }
            // One paw toward the pointer.
            Mood::Reaching => { set(CHEST, &[0.1]); set(HEAD, &[-0.1]); set(JAW, &[0.15]); set(ARMS[1], &[-1.7, -0.1, -0.3]); set(HANDS[1], &[-0.2]); pose.lids = [-0.06; 2]; }
            Mood::Petted => { set(HEAD, &[0.1, 0., 0.24]); set(JAW, &[0.16]); both(&mut set, EARS, [0., 0., -0.4]); pose.brow = 0.2; pose.lids = [0.93; 2]; }
            Mood::Held => { set(HIPS, &[-0.18]); set(HEAD, &[-0.1]); both(&mut set, ARMS, [-0.95, 0., 0.5]); both(&mut set, LEGS, [0.35, 0., 0.1]); both(&mut set, EARS, [0.1, 0., -0.15]); pose.lids = [-0.1; 2]; pose.droop = 0.3; }
            Mood::Eating => { set(HEAD, &[0.16, 0., 0.04]); both(&mut set, ARMS, [-0.78, 0.25, -0.12]); both(&mut set, HANDS, [-0.62, 0., 0.]); pose.lids = [0.3; 2]; }
        }
        pose
    }

    fn numbers(&mut self) -> impl Iterator<Item = &mut f32> {
        self.joints.iter_mut().flatten().chain(self.tail.iter_mut().flatten()).chain(self.lids.iter_mut()).chain([&mut self.breath, &mut self.brow, &mut self.stance, &mut self.droop, &mut self.pace])
    }

    /// Slides toward another pose.
    pub fn approach(&mut self, mut other: Pose, share: f32) {
        for (value, target) in self.numbers().zip(other.numbers()) { *value = mix(*value, *target, share); }
    }

    /// Adds the small movements that make it alive: breathing, blinking, looking, steps, the tail.
    pub fn alive(mut self, mood: Mood, time: f32, stride: f32, look: [f32; 2], sway: f32) -> Self {
        let wave = |speed: f32, shift: f32| (time * speed + shift).sin();
        let (asleep, scared) = (mood == Mood::Asleep, mood == Mood::Scared);
        let breath = wave(if asleep { 1.1 } else if scared { 5. } else { 1.9 }, 0.);
        self.stance = smooth(0., 1., self.stance);
        let stance = self.stance;
        let pace = self.pace * stance;
        self.breath = 0.012 + 0.012 * breath;
        let look = if asleep { [0.; 2] } else { look };

        // It blinks now and then, sometimes twice.
        let at = time % 4.3;
        let twice = if time % 12.9 > 8. { 1. - (at - 0.42).abs() / 0.1 } else { 0. };
        let blink = if asleep { 0. } else { (1. - (at - 0.12).abs() / 0.1).max(twice).max(0.) };
        for lid in &mut self.lids { *lid = lid.max(blink).clamp(-0.15, 1.); }

        let shake = if scared { 0.012 } else { 0. };
        let mut add = |bone: usize, values: &[f32]| for (value, more) in self.joints[bone].iter_mut().zip(values) { *value += more };
        add(HIPS, &[0., 0.05 * stride.sin() * pace, 0.012 * wave(0.9, 0.) + sway, shake * wave(47., 0.), 0.02 * (stride * 2.).sin() * pace]);
        add(CHEST, &[0.01 * breath, 0.03 * look[0], 0.015 * wave(0.9, 0.) + sway * 0.6]);
        add(HEAD, &[-0.13 * look[1] - 0.012 * breath, 0.42 * look[0], 0.04 * wave(0.6, 0.) + sway * 0.5]);
        add(EARS[0], &[0., 0., (wave(0.7, 2.) - 0.96).max(0.) * 0.8 * wave(34., 0.)]);
        add(EARS[1], &[0., 0., -(wave(0.53, 0.) - 0.97).max(0.) * 6. * wave(30., 0.)]);
        // One front paw goes with the opposite back paw.
        let step = |shift: f32| { let (s, c) = (stride + shift).sin_cos(); [0.42 * s * pace, 0., 0., 0., 0.09 * c.max(0.) * pace] };
        let half = std::f32::consts::PI;
        for (bone, shift) in [(ARMS[0], 0.), (ARMS[1], half), (LEGS[0], half + 0.35), (LEGS[1], 0.35)] { add(bone, &step(shift)); }
        for (bone, speed) in ARMS.into_iter().zip([40., 43.]) { add(bone, &[0.02 * breath, 0., shake * 4. * wave(speed, 0.)]); }
        if mood == Mood::Held { for (bone, shift) in LEGS.into_iter().zip([0., 2.]) { add(bone, &[0.12 * wave(5., shift)]); } }
        match mood {
            Mood::Tickled => { add(CHEST, &[0.05 * wave(23., 0.), 0., 0.07 * wave(17., 0.)]); add(HEAD, &[0.04 * wave(23., 1.), 0., 0.08 * wave(17., 1.)]); for (bone, shift) in LEGS.into_iter().zip([0., 3.]) { add(bone, &[0.22 * wave(15., shift)]); } }
            Mood::Dizzy => { add(HEAD, &[0.12 * wave(5.5, 1.6), 0., 0.2 * wave(5.5, 0.)]); add(CHEST, &[0., 0., 0.07 * wave(5.5, -0.5)]); }
            Mood::Joy => { for (bone, side) in ARMS.into_iter().zip([1., -1.]) { add(bone, &[0., 0., side * 0.25 * wave(12., 0.)]); } }
            Mood::Grooming => { add(HEAD, &[0.09 * wave(6.5, 0.)]); add(ARMS[1], &[0.12 * wave(6.5, 1.2)]); }
            Mood::Reaching => { add(ARMS[1], &[0.45 * wave(9., 0.)]); }
            Mood::Petted => { add(HEAD, &[0., 0., 0.07 * wave(2.4, 0.)]); add(CHEST, &[0.006 * wave(80., 0.)]); }
            Mood::Leaping => { for (bone, shift) in LEGS.into_iter().zip([0., 1.]) { add(bone, &[0.08 * wave(14., shift)]); } }
            _ => {}
        }
        if mood == Mood::Calling { add(ARMS[1], &[0., 0., 0.3 * wave(9., 0.)]); add(HANDS[1], &[0., 0., 0.35 * wave(9., -0.7)]); add(HIPS, &[0., 0., 0., 0., 0.05 * wave(9., 0.).abs()]); }
        if mood == Mood::Eating { add(JAW, &[0.16 + 0.16 * wave(11., 0.)]); add(HEAD, &[0.02 * wave(11., 0.)]); }

        const FALL: [f32; 10] = [0., 0., -0.5, -0.62, -0.42, -0.1, 0., 0., 0., 0.];
        const CURL: [f32; 10] = [0., 0., 0., 0.12, 0.34, 0.42, 0.42, 0.4, 0.34, 0.2];
        let lively = (1. - self.droop * 0.8) * if matches!(mood, Mood::Happy | Mood::Petted | Mood::Calling | Mood::Joy | Mood::Tickled | Mood::Reaching) || stance > 0.5 { 1. } else { 0.6 };
        for (index, joint) in self.tail.iter_mut().enumerate() {
            let swing = wave(1.5, -(index as f32) * 0.42) * 0.055 * lively - sway * 0.4;
            let rest = self.droop * (1. - stance);
            joint[0] += swing * 0.5 + CURL[index] * rest;
            joint[1] += swing * mix(0.4, 1.3, stance);
            joint[2] += swing * (1. - stance) + FALL[index] * rest;
        }
        self
    }

    /// The matrices of all the bones. `pivots` holds the place of each joint, for both bodies.
    /// `growth` goes from 0, a baby with a big head and a short tail, to 1, an adult.
    pub fn skeleton(&self, pivots: &[[[f32; 3]; BONES]; 2], growth: f32) -> [f32; BONES * 16] {
        let pivot = |bone: usize| -> [f32; 3] { std::array::from_fn(|axis| mix(pivots[0][bone][axis], pivots[1][bone][axis], self.stance)) };
        let around = |parent: &Matrix, p: [f32; 3], shift: &[f32], turns: &[Matrix]| {
            let mut out = multiply(parent, &travel(p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]));
            for matrix in turns { out = multiply(&out, matrix); }
            multiply(&out, &travel(-p[0], -p[1], -p[2]))
        };
        let mut bones = [IDENTITY; BONES];
        for bone in 0..TAIL {
            let parent = if bone == HIPS { IDENTITY } else { bones[PARENT[bone]] };
            let [x, y, z, ref shift @ ..] = self.joints[bone];
            bones[bone] = match bone {
                // An eyelid slides in the socket: it turns the way the eye looks out, not the way the head does.
                13 | 14 => {
                    let side = if bone == 13 { 1. } else { -1. };
                    around(&parent, pivot(bone), &[0.; 3], &[turn(1, side * 0.12), turn(2, side * self.brow), turn(0, mix(-0.35, 1.5, self.lids[bone - 13])), turn(1, -side * 0.12)])
                }
                CHEST => around(&parent, pivot(bone), shift, &[turn(1, y), turn(0, x), turn(2, z), sized(1. + self.breath)]),
                HEAD => around(&parent, pivot(bone), shift, &[turn(1, y), turn(0, x), turn(2, z), sized(mix(1.03, 0.84, growth))]),
                _ => around(&parent, pivot(bone), shift, &[turn(1, y), turn(0, x), turn(2, z)]),
            };
        }
        let mut parent = bones[HIPS];
        for (index, [x, y, z]) in self.tail.iter().enumerate() {
            // The first bone carries the others: its size is the one of the whole tail.
            parent = around(&parent, pivot(TAIL + index), &[0.; 3], &[turn(1, *y), turn(0, *x), turn(2, *z), sized(if index == 0 { mix(0.92, 1.1, growth) } else { 1. })]);
            bones[TAIL + index] = parent;
        }
        let mut out = [0.; BONES * 16];
        for (place, value) in out.iter_mut().zip(bones.iter().flatten()) { *place = *value; }
        out
    }
}
