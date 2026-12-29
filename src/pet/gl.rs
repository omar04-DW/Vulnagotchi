//! The few functions of OpenGL needed to draw the panda, asked by name from the graphics driver.

use std::{collections::HashMap, ffi::{c_void, CString}, io, ptr::null_mut};

pub type Raw = *mut c_void;

#[repr(C)]
struct PixelFormat {
    size: u16,
    version: u16,
    flags: u32,
    kind: u8,
    color_bits: u8,
    rest: [u8; 13],
    depth_bits: u8,
    more: [u8; 4],
    masks: [u32; 3],
}

#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(dc: Raw, format: *const PixelFormat) -> i32;
    fn SetPixelFormat(dc: Raw, index: i32, format: *const PixelFormat) -> i32;
}

#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(dc: Raw) -> Raw;
    fn wglMakeCurrent(dc: Raw, context: Raw) -> i32;
    fn wglDeleteContext(context: Raw) -> i32;
    fn wglGetProcAddress(name: *const i8) -> *const c_void;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(name: *const i8) -> Raw;
    fn GetProcAddress(module: Raw, name: *const i8) -> *const c_void;
}

fn find(name: &str) -> io::Result<*const c_void> {
    let text = CString::new(name).expect("no zero inside");
    // SAFETY: a context is current, and both names end with a zero.
    let found = unsafe {
        let found = wglGetProcAddress(text.as_ptr());
        // Old functions live in the library itself, and some drivers answer 1, 2, 3 or -1 for "unknown".
        if matches!(found as isize, -1..=3) { GetProcAddress(GetModuleHandleA(c"opengl32.dll".as_ptr()), text.as_ptr()) } else { found }
    };
    if found.is_null() { Err(io::Error::other(format!("{name} is missing"))) } else { Ok(found) }
}

macro_rules! functions {
    ($($field:ident $name:literal ($($kind:ty),*) $(-> $out:ty)?;)*) => {
        #[allow(clippy::type_complexity)]
        pub struct Gl { $(pub $field: unsafe extern "system" fn($($kind),*) $(-> $out)?,)* }
        impl Gl {
            fn load() -> io::Result<Self> {
                // SAFETY: each type is copied from the OpenGL registry.
                Ok(unsafe { Self { $($field: std::mem::transmute::<*const c_void, unsafe extern "system" fn($($kind),*) $(-> $out)?>(find($name)?),)* } })
            }
        }
    };
}

functions! {
    enable "glEnable" (u32);
    disable "glDisable" (u32);
    viewport "glViewport" (i32, i32, i32, i32);
    clear_color "glClearColor" (f32, f32, f32, f32);
    clear "glClear" (u32);
    get_integer "glGetIntegerv" (u32, *mut i32);
    get_error "glGetError" () -> u32;
    read_pixels "glReadPixels" (i32, i32, i32, i32, u32, u32, *mut u8);
    create_shader "glCreateShader" (u32) -> u32;
    shader_source "glShaderSource" (u32, i32, *const *const u8, *const i32);
    compile_shader "glCompileShader" (u32);
    shader_log "glGetShaderInfoLog" (u32, i32, *mut i32, *mut u8);
    create_program "glCreateProgram" () -> u32;
    attach_shader "glAttachShader" (u32, u32);
    link_program "glLinkProgram" (u32);
    program_value "glGetProgramiv" (u32, u32, *mut i32);
    use_program "glUseProgram" (u32);
    uniform_place "glGetUniformLocation" (u32, *const i8) -> i32;
    uniform_1f "glUniform1fv" (i32, i32, *const f32);
    uniform_2f "glUniform2fv" (i32, i32, *const f32);
    uniform_3f "glUniform3fv" (i32, i32, *const f32);
    uniform_4f "glUniform4fv" (i32, i32, *const f32);
    uniform_matrix "glUniformMatrix4fv" (i32, i32, u8, *const f32);
    gen_arrays "glGenVertexArrays" (i32, *mut u32);
    bind_array "glBindVertexArray" (u32);
    gen_buffers "glGenBuffers" (i32, *mut u32);
    bind_buffer "glBindBuffer" (u32, u32);
    buffer_data "glBufferData" (u32, isize, *const u8, u32);
    enable_attribute "glEnableVertexAttribArray" (u32);
    attribute "glVertexAttribPointer" (u32, i32, u32, u8, i32, usize);
    draw_layers "glDrawElementsInstanced" (u32, i32, u32, usize, i32);
    draw_arrays "glDrawArrays" (u32, i32, i32);
    gen_frames "glGenFramebuffers" (i32, *mut u32);
    bind_frame "glBindFramebuffer" (u32, u32);
    delete_frames "glDeleteFramebuffers" (i32, *const u32);
    gen_renders "glGenRenderbuffers" (i32, *mut u32);
    bind_render "glBindRenderbuffer" (u32, u32);
    delete_renders "glDeleteRenderbuffers" (i32, *const u32);
    render_storage "glRenderbufferStorageMultisample" (u32, i32, u32, i32, i32);
    frame_render "glFramebufferRenderbuffer" (u32, u32, u32, u32);
    frame_texture "glFramebufferTexture2D" (u32, u32, u32, u32, i32);
    check_frame "glCheckFramebufferStatus" (u32) -> u32;
    blit "glBlitFramebuffer" (i32, i32, i32, i32, i32, i32, i32, i32, u32, u32);
    gen_textures "glGenTextures" (i32, *mut u32);
    bind_texture "glBindTexture" (u32, u32);
    delete_textures "glDeleteTextures" (i32, *const u32);
    texture_value "glTexParameteri" (u32, u32, i32);
    texture_image "glTexImage2D" (u32, i32, i32, i32, i32, i32, u32, u32, *const u8);
}

impl Gl {
    /// Prepares OpenGL 3.3 for this window. An error means that the computer has no real graphics driver.
    pub fn new(dc: Raw) -> io::Result<Self> {
        let format = PixelFormat { size: 40, version: 1, flags: 0x4 | 0x20, kind: 0, color_bits: 32, rest: [0; 13], depth_bits: 24, more: [0; 4], masks: [0; 3] };
        // SAFETY: the usual way: an old context first, which knows how to make a modern one.
        unsafe {
            if SetPixelFormat(dc, ChoosePixelFormat(dc, &format), &format) == 0 { return Err(io::Error::last_os_error()); }
            let old = wglCreateContext(dc);
            if old.is_null() || wglMakeCurrent(dc, old) == 0 { return Err(io::Error::last_os_error()); }
            let make: extern "system" fn(Raw, Raw, *const i32) -> Raw = std::mem::transmute(find("wglCreateContextAttribsARB")?);
            // Version 3.3, core profile.
            let modern = make(dc, null_mut(), [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr());
            if modern.is_null() { return Err(io::Error::other("OpenGL 3.3 is missing")); }
            wglMakeCurrent(dc, modern);
            wglDeleteContext(old);
        }
        Self::load()
    }

    pub fn one(&self, make: unsafe extern "system" fn(i32, *mut u32)) -> u32 {
        let mut name = 0;
        // SAFETY: writes one name.
        unsafe { make(1, &mut name) };
        name
    }
}

/// A program of the graphics card, and where its values go.
pub struct Program {
    name: u32,
    places: HashMap<&'static str, i32>,
}

impl Program {
    pub fn new(gl: &Gl, vertex: &str, fragment: &str) -> io::Result<Self> {
        // SAFETY: the sources outlive the calls, and their lengths are given.
        unsafe {
            let name = (gl.create_program)();
            let mut log = vec![0u8; 2000];
            for (kind, source) in [(0x8B31, vertex), (0x8B30, fragment)] {
                let shader = (gl.create_shader)(kind);
                (gl.shader_source)(shader, 1, &source.as_ptr(), &(source.len() as i32));
                (gl.compile_shader)(shader);
                let mut size = 0;
                (gl.shader_log)(shader, 1000, &mut size, log.as_mut_ptr().add(if kind == 0x8B31 { 0 } else { 1000 }));
                (gl.attach_shader)(name, shader);
            }
            (gl.link_program)(name);
            let mut linked = 0;
            (gl.program_value)(name, 0x8B82, &mut linked);
            if linked == 0 { return Err(io::Error::other(String::from_utf8_lossy(&log).replace('\0', ""))); }
            Ok(Self { name, places: HashMap::new() })
        }
    }

    pub fn start(&self, gl: &Gl) {
        // SAFETY: the program exists.
        unsafe { (gl.use_program)(self.name) };
    }

    /// Gives a value: 1 to 4 numbers, or whole matrices. A name that the program does not use is ignored.
    pub fn set(&mut self, gl: &Gl, name: &'static str, values: &[f32]) {
        let program = self.name;
        let place = *self.places.entry(name).or_insert_with(|| {
            let text = CString::new(name).expect("no zero inside");
            // SAFETY: the name ends with a zero.
            unsafe { (gl.uniform_place)(program, text.as_ptr()) }
        });
        if place < 0 { return; }
        // SAFETY: the count matches the length of the list.
        unsafe {
            match values.len() {
                1 | 5..=15 => (gl.uniform_1f)(place, values.len() as i32, values.as_ptr()),
                2 => (gl.uniform_2f)(place, 1, values.as_ptr()),
                3 => (gl.uniform_3f)(place, 1, values.as_ptr()),
                4 => (gl.uniform_4f)(place, 1, values.as_ptr()),
                size => (gl.uniform_matrix)(place, size as i32 / 16, 0, values.as_ptr()),
            }
        }
    }
}
