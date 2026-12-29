//! Draws the panda in memory, with a transparent background, ready to be laid on the desktop.

use super::{body::{multiply, turn, Matrix, Mood, Pose, BONES, RINGS}, gl::{Gl, Program, Raw}};
use std::io;

static BODY: &[u8] = include_bytes!("body/panda.bin");

struct Mesh {
    body: u32,
    count: i32,
}

pub struct Painter {
    gl: Gl,
    fur: Program,
    solid: Program,
    film: Program,
    meshes: [Mesh; 3],
    pub pivots: Box<[[[f32; 3]; BONES]; 2]>,
    empty: u32,
    depth: u32,
    size: [i32; 2],
    frames: [u32; 3],
    renders: [u32; 3],
    textures: [u32; 1],
}

/// What changes from one picture to the next.
pub struct View<'a> {
    pub pose: &'a Pose,
    pub mood: Mood,
    pub time: f32,
    pub turned: f32,
    pub look: [f32; 2],
    pub rings: [f32; RINGS],
    /// How ill it looks: a dull coat, 0 to 1.
    pub dull: f32,
    pub glow: [f32; 3],
    /// 0 for a baby, 1 for an adult.
    pub growth: f32,
    /// How far the body stands from its feet along its own length, in its own units.
    pub shift: f32,
    /// Turned like the hand of a clock: a quarter of a turn on a wall.
    pub roll: f32,
    /// Wider and lower when it lands: 0 for its usual shape.
    pub squash: f32,
    /// How dark its shadow is. There is none in the air nor on a wall.
    pub shade: f32,
    pub bamboo: bool,
    pub layers: i32,
}

/// How many units of the body fit in the picture, which is square. The feet are in the middle: the
/// body can turn around them.
pub const SPAN: f32 = 6.2;

impl Painter {
    pub fn new(dc: Raw) -> io::Result<Self> {
        let gl = Gl::new(dc)?;
        let fur = Program::new(&gl, include_str!("body/fur.vert"), include_str!("body/fur.frag"))?;
        let solid = Program::new(&gl, include_str!("body/solid.vert"), include_str!("body/solid.frag"))?;
        let film = Program::new(&gl, include_str!("body/film.vert"), include_str!("body/film.frag"))?;

        let number = |at: usize| u32::from_le_bytes(BODY[at..at + 4].try_into().expect("four bytes"));
        let mut pivots = Box::new([[[0.; 3]; BONES]; 2]);
        for (index, value) in pivots.iter_mut().flatten().flatten().enumerate() { *value = f32::from_bits(number(24 + index * 4)); }
        let mut at = 24 + 2 * BONES * 12;
        let meshes = [0, 8, 16].map(|place| {
            let (points, count) = (number(place) as usize * 64, number(place + 4) as usize);
            let (data, index) = (&BODY[at..at + points], &BODY[at + points..at + points + count * 2]);
            at += points + (count * 2).next_multiple_of(4);
            // SAFETY: the sizes come from the slices, and the layout from tools/bake.py.
            unsafe {
                let body = gl.one(gl.gen_arrays);
                (gl.bind_array)(body);
                (gl.bind_buffer)(0x8892, gl.one(gl.gen_buffers));
                (gl.buffer_data)(0x8892, data.len() as isize, data.as_ptr(), 0x88E4);
                // Place in the shader, how many numbers, offset, and whether they are small bytes.
                for (place, size, offset, bytes) in [(0, 3, 0, false), (2, 3, 8, false), (3, 4, 16, false), (4, 3, 24, false), (5, 4, 32, false), (6, 3, 40, false), (8, 4, 48, false), (1, 3, 56, true), (7, 3, 60, true)] {
                    (gl.enable_attribute)(place);
                    (gl.attribute)(place, size, if bytes { 0x1400 } else { 0x140B }, bytes as u8, 64, offset);
                }
                (gl.bind_buffer)(0x8893, gl.one(gl.gen_buffers));
                (gl.buffer_data)(0x8893, index.len() as isize, index.as_ptr(), 0x88E4);
                Mesh { body, count: count as i32 }
            }
        });
        let empty = gl.one(gl.gen_arrays);
        // The desktop has no trees: a single far point stands for the map of shadows.
        let depth = gl.one(gl.gen_textures);
        // SAFETY: a picture of one point.
        unsafe {
            (gl.bind_texture)(0x0DE1, depth);
            (gl.texture_image)(0x0DE1, 0, 0x81A6, 1, 1, 0, 0x1902, 0x1406, 1f32.to_le_bytes().as_ptr());
            for (name, value) in [(0x2801, 0x2600), (0x2800, 0x2600), (0x884C, 0x884E)] { (gl.texture_value)(0x0DE1, name, value); }
        }
        Ok(Self { gl, fur, solid, film, meshes, pivots, empty, depth, size: [0; 2], frames: [0; 3], renders: [0; 3], textures: [0] })
    }

    fn resize(&mut self, size: [i32; 2]) -> io::Result<()> {
        if self.size == size { return Ok(()); }
        let (gl, [w, h]) = (&self.gl, size);
        // SAFETY: names that are zero are ignored by the functions that delete.
        unsafe {
            (gl.delete_frames)(3, self.frames.as_ptr());
            (gl.delete_renders)(3, self.renders.as_ptr());
            (gl.delete_textures)(1, self.textures.as_ptr());
            self.frames = std::array::from_fn(|_| gl.one(gl.gen_frames));
            self.renders = std::array::from_fn(|_| gl.one(gl.gen_renders));
            self.textures = [gl.one(gl.gen_textures)];
            let mut samples = 0;
            (gl.get_integer)(0x8D57, &mut samples);
            // Eight samples for each point: the hairs are thinner than a point of the screen.
            for (index, frame, samples, format, place) in [(0, 0, samples.min(8), 0x881A, 0x8CE0), (1, 0, samples.min(8), 0x81A6, 0x8D00), (2, 2, 0, 0x8058, 0x8CE0)] {
                (gl.bind_frame)(0x8D40, self.frames[frame]);
                (gl.bind_render)(0x8D41, self.renders[index]);
                (gl.render_storage)(0x8D41, samples, format, w, h);
                (gl.frame_render)(0x8D40, place, 0x8D41, self.renders[index]);
            }
            (gl.bind_frame)(0x8D40, self.frames[1]);
            (gl.bind_texture)(0x0DE1, self.textures[0]);
            (gl.texture_image)(0x0DE1, 0, 0x881A, w, h, 0, 0x1908, 0x1406, std::ptr::null());
            for (name, value) in [(0x2801, 0x2600), (0x2800, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] { (gl.texture_value)(0x0DE1, name, value); }
            (gl.frame_texture)(0x8D40, 0x8CE0, 0x0DE1, self.textures[0], 0);
            for frame in self.frames {
                (gl.bind_frame)(0x8D40, frame);
                if (gl.check_frame)(0x8D40) != 0x8CD5 { return Err(io::Error::other("the graphics driver refuses the picture")); }
            }
        }
        self.size = size;
        Ok(())
    }

    /// Fills `pixels`: blue, green, red, opacity.
    pub fn draw(&mut self, size: [i32; 2], view: &View, pixels: &mut [u8]) -> io::Result<()> {
        assert_eq!(pixels.len(), (size[0] * size[1] * 4) as usize);
        self.resize(size)?;
        let [w, h] = size.map(|side| side as f32);
        let gl = &self.gl;
        // A camera far away with a long lens, like in a portrait. The ground stays at the same height.
        let far = 15.;
        let f = 2. * far / SPAN;
        let (near, end) = (far - 5., far + 5.);
        let lens: Matrix = [f * h / w, 0., 0., 0., 0., f, 0., 0., 0., 0., (end + near) / (near - end), -1., 0., 0., 2. * end * near / (near - end), 0.];
        let tilt = 0.09f32;
        let mut away = turn(0, tilt);
        away[12..15].copy_from_slice(&[0., 0., -far]);
        let camera = multiply(&lens, &away);
        let eye = [0., far * tilt.sin(), far * tilt.cos()];
        let mut place = turn(0, 0.);
        (place[0], place[5], place[10], place[12]) = (1. + view.squash * 0.5, 1. - view.squash, 1. + view.squash * 0.5, view.shift);
        let model = multiply(&turn(2, view.roll), &multiply(&place, &turn(1, view.turned)));
        let bones = view.pose.skeleton(&self.pivots, view.growth);
        let beat = (view.time * if view.mood == Mood::Scared { 9. } else { 4.2 }).sin().max(0.).powi(6);

        // SAFETY: every name was made above, and `pixels` has the size of the picture.
        unsafe {
            (gl.bind_frame)(0x8D40, self.frames[0]);
            (gl.viewport)(0, 0, size[0], size[1]);
            (gl.enable)(0x0B71);
            (gl.enable)(0x809D);
            (gl.clear_color)(0., 0., 0., 0.);
            (gl.clear)(0x4100);
            (gl.bind_texture)(0x0DE1, self.depth);
            for (which, layers) in [(1, 1), (2, 1), (0, view.layers)] {
                if which == 2 && !view.bamboo { continue; }
                let mesh = &self.meshes[which];
                let program = if which == 0 { &mut self.fur } else { &mut self.solid };
                program.start(gl);
                let mut off = turn(0, 0.);
                off[12] = 9.;
                for (name, values) in [
                    ("uView", &camera[..]), ("uModel", &model), ("uBones", &bones), ("uShade", &off), ("uStance", &[view.pose.stance]), ("uTime", &[view.time]),
                    ("uLayers", &[view.layers as f32]), ("uWind", &[0.03 * (view.time * 0.4).sin() + 0.02]), ("uEye", &eye), ("uSun", &[7., 11., -5.]), ("uSunColor", &[1.75, 1.3, 0.92]),
                    ("uSky", &[0.5, 0.53, 0.56]), ("uGround", &[0.17, 0.15, 0.13]), ("uFog", &[0.; 3]), ("uMist", &[0.]), ("uRings", &view.rings), ("uWet", &[0.]), ("uDull", &[view.dull]),
                    // Finer hair than the picture can show would only make noise.
                    ("uFine", &[(h / SPAN * 0.42).clamp(38., 88.)]), ("uGlow", &view.glow), ("uBeat", &[beat]), ("uGaze", &view.look),
                ] { program.set(gl, name, values); }
                (gl.bind_array)(mesh.body);
                if layers > 1 {
                    // A hair covers a few samples of a point, and those samples are fully solid.
                    (gl.enable)(0x809E);
                    (gl.enable)(0x809F);
                }
                (gl.draw_layers)(4, mesh.count, 0x1403, 0, layers);
            }
            (gl.disable)(0x809E);
            (gl.disable)(0x809F);
            (gl.disable)(0x0B71);
            (gl.bind_frame)(0x8CA8, self.frames[0]);
            (gl.bind_frame)(0x8CA9, self.frames[1]);
            (gl.blit)(0, 0, size[0], size[1], 0, 0, size[0], size[1], 0x4000, 0x2600);
            (gl.bind_frame)(0x8D40, self.frames[2]);
            (gl.bind_texture)(0x0DE1, self.textures[0]);
            (gl.bind_array)(self.empty);
            self.film.start(gl);
            let wide = (0.62 + 0.55 * view.pose.stance * view.turned.sin().abs()) * h / w / SPAN;
            self.film.set(gl, "uFloor", &[0.5 + view.shift * h / w / SPAN, wide * 1.15, 0.502, 0.5 * view.shade]);
            (gl.draw_arrays)(4, 0, 3);
            (gl.read_pixels)(0, 0, size[0], size[1], 0x80E1, 0x1401, pixels.as_mut_ptr());
            match (gl.get_error)() { 0 => Ok(()), code => Err(io::Error::other(format!("OpenGL error {code:#x}"))) }
        }
    }
}
