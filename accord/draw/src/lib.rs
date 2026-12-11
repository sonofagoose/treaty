//! The light: lines of light on black, carried from Gameguy's `game/src/draw/lines.zig`. Each line
//! is one instanced quad shaped into a capsule by its fragment shader, full from its core to 30% of
//! its width and fading to its edge, as Gameguy's are. Lines add, so a figure is brightest where its
//! strokes meet. Each frame keeps part of the last one's light, the afterglow. Three passes a frame,
//! at most: the afterglow, the lines, and the frame to the screen.

pub mod font;
pub mod hud;
mod shaders;
pub mod solid;
mod space;

pub use space::{Camera, Round};

use std::sync::Arc;

use glow::HasContext;

use shaders::{LINE_FS, LINE_VS, QUAD_FS, QUAD_VS, SOLID_FS, SOLID_VS};
use space::IDENTITY;

/// A note's colour by its place on the wheel of fifths, counted clockwise from home: green at home,
/// sharps warming, flats cooling, purple straight across, each a quarter of the way to white so no
/// colour is harsh (Gameguy's `game/src/draw/colour.zig`).
#[must_use]
pub fn colour_of(fifths: i32) -> [f32; 4] {
    const HUES: [f32; 12] = [
        120.0, 90.0, 60.0, 30.0, 0.0, 330.0, 285.0, 265.0, 235.0, 205.0, 180.0, 150.0,
    ];
    let h = HUES[fifths.rem_euclid(12) as usize] / 60.0;
    let x = 1.0 - ((h % 2.0) - 1.0).abs();
    let rgb = match h as i32 {
        0 => [1.0, x, 0.0],
        1 => [x, 1.0, 0.0],
        2 => [0.0, 1.0, x],
        3 => [0.0, x, 1.0],
        4 => [x, 0.0, 1.0],
        _ => [1.0, 0.0, x],
    };
    [
        0.25 + 0.75 * rgb[0],
        0.25 + 0.75 * rgb[1],
        0.25 + 0.75 * rgb[2],
        1.0,
    ]
}

/// How near the eye, in metres along its gaze, a line's middle starts to be drawn softer, and where
/// it is gone.
const NEAR_SOFT: [f32; 2] = [0.6, 2.2];
/// Bone-white: Treaty's Hum.
pub const BONE: [f32; 4] = [0.93, 0.90, 0.82, 1.0];

/// Teal: Treaty's Drip.
pub const TEAL: [f32; 4] = [0.35, 0.88, 0.82, 1.0];

const FLOATS: usize = 11;

/// The light of a frame, and the frames' afterglow.
pub struct Draw {
    gl: Arc<glow::Context>,
    size: (u32, u32),
    lines: glow::Program,
    quad: glow::Program,
    vao: glow::VertexArray,
    quad_vao: glow::VertexArray,
    instances: glow::Buffer,
    capacity: usize,
    data: Vec<f32>,
    targets: [(glow::Framebuffer, glow::Texture); 2],
    cur: usize,
    solid: glow::Program,
    solid_vao: glow::VertexArray,
    solid_buffer: glow::Buffer,
    solid_capacity: usize,
    tris: Vec<f32>,
    vp: [f32; 16],
    camera: Option<Camera>,
    /// How much of the last frame's light each frame keeps, 0 to 1.
    pub keep: f32,
    /// How much of its light the world keeps, 0 to 1: lowered behind a page laid over it.
    pub dim: f32,
}

fn program(gl: &glow::Context, vs: &str, fs: &str) -> Result<glow::Program, String> {
    // SAFETY: plain GL calls on the current context, with shaders and a program it owns.
    unsafe {
        let program = gl.create_program()?;
        let mut shaders = Vec::new();
        for (kind, source) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(format!(
                    "a shader did not compile: {}",
                    gl.get_shader_info_log(shader)
                ));
            }
            gl.attach_shader(program, shader);
            shaders.push(shader);
        }
        gl.link_program(program);
        for s in shaders {
            gl.detach_shader(program, s);
            gl.delete_shader(s);
        }
        if !gl.get_program_link_status(program) {
            return Err(format!(
                "a program did not link: {}",
                gl.get_program_info_log(program)
            ));
        }
        Ok(program)
    }
}

fn target(
    gl: &glow::Context,
    size: (u32, u32),
) -> Result<(glow::Framebuffer, glow::Texture), String> {
    // SAFETY: makes and binds a texture and a framebuffer it owns, on the current context.
    unsafe {
        let tex = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            size.0 as i32,
            size.1 as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        let fb = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(tex),
            0,
        );
        let depth = gl.create_renderbuffer()?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
        gl.renderbuffer_storage(
            glow::RENDERBUFFER,
            glow::DEPTH_COMPONENT16,
            size.0 as i32,
            size.1 as i32,
        );
        gl.framebuffer_renderbuffer(
            glow::FRAMEBUFFER,
            glow::DEPTH_ATTACHMENT,
            glow::RENDERBUFFER,
            Some(depth),
        );
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return Err("the light's framebuffer is not complete".into());
        }
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        Ok((fb, tex))
    }
}

impl Draw {
    /// Makes the light for a screen of `size` pixels on the current context.
    pub fn new(gl: Arc<glow::Context>, size: (u32, u32)) -> Result<Draw, String> {
        let lines = program(&gl, LINE_VS, LINE_FS)?;
        let solid = program(&gl, SOLID_VS, SOLID_FS)?;
        let quad = program(&gl, QUAD_VS, QUAD_FS)?;
        let targets = [target(&gl, size)?, target(&gl, size)?];
        // SAFETY: makes and fills buffers and vertex arrays it owns, on the current context.
        let (vao, quad_vao, instances) = unsafe {
            let vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(vao));
            let corners = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
            let quad_corners: [f32; 8] = [0.0, -1.0, 1.0, -1.0, 0.0, 1.0, 1.0, 1.0];
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&quad_corners), glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            let instances = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(instances));
            let stride = (FLOATS * 4) as i32;
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, stride, 0);
            gl.vertex_attrib_divisor(1, 1);
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_f32(2, 1, glow::FLOAT, false, stride, 16);
            gl.vertex_attrib_divisor(2, 1);
            gl.enable_vertex_attrib_array(3);
            gl.vertex_attrib_pointer_f32(3, 4, glow::FLOAT, false, stride, 20);
            gl.vertex_attrib_divisor(3, 1);
            gl.enable_vertex_attrib_array(4);
            gl.vertex_attrib_pointer_f32(4, 2, glow::FLOAT, false, stride, 36);
            gl.vertex_attrib_divisor(4, 1);
            gl.bind_vertex_array(None);
            let quad_vao = gl.create_vertex_array()?;
            (vao, quad_vao, instances)
        };
        // SAFETY: as above, for the solids' positions.
        let (solid_vao, solid_buffer) = unsafe {
            let vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(vao));
            let buffer = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 12, 0);
            gl.bind_vertex_array(None);
            (vao, buffer)
        };
        Ok(Draw {
            gl,
            size,
            lines,
            quad,
            vao,
            quad_vao,
            instances,
            capacity: 0,
            data: Vec::with_capacity(4096 * FLOATS),
            targets,
            cur: 0,
            solid,
            solid_vao,
            solid_buffer,
            solid_capacity: 0,
            tris: Vec::with_capacity(4096 * 9),
            vp: IDENTITY,
            camera: None,
            keep: 0.6,
            dim: 1.0,
        })
    }

    /// The screen's size in pixels.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Begins a frame: nothing drawn yet.
    pub fn begin(&mut self) {
        self.data.clear();
        self.tris.clear();
    }

    /// A line of light from `a` to `b`, in screen pixels from the top left.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, colour: [f32; 4]) {
        self.data.extend_from_slice(&[
            a[0], a[1], b[0], b[1], width, colour[0], colour[1], colour[2], colour[3], 0.0, 0.0,
        ]);
    }

    /// A ring of light.
    pub fn ring(&mut self, centre: [f32; 2], radius: f32, width: f32, colour: [f32; 4]) {
        let n = ((radius * 0.8) as usize).clamp(12, 64);
        let point = |k: usize| {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            [centre[0] + radius * t.sin(), centre[1] - radius * t.cos()]
        };
        for k in 0..n {
            self.line(point(k), point(k + 1), width, colour);
        }
    }

    /// Text in the line font, its top left at `at`, capitals `size` pixels high.
    pub fn text(&mut self, at: [f32; 2], size: f32, colour: [f32; 4], s: &str) {
        let unit = size / font::CAP;
        let width = (size / 7.0).max(1.2);
        let mut x = at[0];
        let base = at[1] + size;
        for c in s.chars() {
            for stroke in font::glyph(c) {
                for pair in stroke.windows(2) {
                    let p = |q: (i8, i8)| [x + f32::from(q.0) * unit, base - f32::from(q.1) * unit];
                    self.line(p(pair[0]), p(pair[1]), width, colour);
                }
            }
            x += font::ADVANCE * unit;
        }
    }

    /// How wide `s` is at this size, in pixels.
    #[must_use]
    pub fn text_width(size: f32, s: &str) -> f32 {
        let unit = size / font::CAP;
        s.chars().count() as f32 * font::ADVANCE * unit
    }

    /// Draws the frame: the afterglow, the lines, and the frame to the screen.
    pub fn end(&mut self) {
        let gl = Arc::clone(&self.gl);
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let prev = 1 - self.cur;
        let count = self.data.len() / FLOATS;
        // SAFETY: plain GL calls on the current context, with objects this owns; the instance data
        // is uploaded from a slice of f32 that lives across the call.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.targets[self.cur].0));
            gl.viewport(0, 0, w, h);
            gl.disable(glow::BLEND);
            gl.use_program(Some(self.quad));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.targets[prev].1));
            gl.uniform_1_i32(gl.get_uniform_location(self.quad, "u_tex").as_ref(), 0);
            gl.uniform_1_f32(
                gl.get_uniform_location(self.quad, "u_keep").as_ref(),
                self.keep,
            );
            gl.bind_vertex_array(Some(self.quad_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            let solids = self.tris.len() / 3;
            if solids > 0 {
                gl.enable(glow::DEPTH_TEST);
                gl.depth_func(glow::LEQUAL);
                gl.depth_mask(true);
                gl.use_program(Some(self.solid));
                gl.uniform_matrix_4_f32_slice(
                    gl.get_uniform_location(self.solid, "u_vp").as_ref(),
                    false,
                    &self.vp,
                );
                gl.bind_vertex_array(Some(self.solid_vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.solid_buffer));
                if self.tris.len() > self.solid_capacity {
                    self.solid_capacity = self.tris.len().next_power_of_two();
                    gl.buffer_data_size(
                        glow::ARRAY_BUFFER,
                        (self.solid_capacity * 4) as i32,
                        glow::STREAM_DRAW,
                    );
                }
                gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(&self.tris));
                gl.draw_arrays(glow::TRIANGLES, 0, solids as i32);
            }
            if count > 0 {
                gl.enable(glow::DEPTH_TEST);
                gl.depth_func(glow::LEQUAL);
                gl.depth_mask(false);
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE);
                gl.use_program(Some(self.lines));
                gl.uniform_2_f32(
                    gl.get_uniform_location(self.lines, "u_size").as_ref(),
                    w as f32,
                    h as f32,
                );
                gl.bind_vertex_array(Some(self.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
                if count > self.capacity {
                    self.capacity = count.next_power_of_two();
                    gl.buffer_data_size(
                        glow::ARRAY_BUFFER,
                        (self.capacity * FLOATS * 4) as i32,
                        glow::STREAM_DRAW,
                    );
                }
                gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(&self.data));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, count as i32);
                gl.disable(glow::BLEND);
            }
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, w, h);
            gl.use_program(Some(self.quad));
            gl.bind_texture(glow::TEXTURE_2D, Some(self.targets[self.cur].1));
            gl.uniform_1_f32(gl.get_uniform_location(self.quad, "u_keep").as_ref(), 1.0);
            gl.bind_vertex_array(Some(self.quad_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
        self.cur = prev;
    }

    /// The last frame drawn, RGBA, top row first, for frame dumps.
    #[must_use]
    pub fn read_pixels(&self) -> Vec<u8> {
        let (w, h) = (self.size.0 as usize, self.size.1 as usize);
        let mut raw = vec![0u8; w * h * 4];
        let last = 1 - self.cur;
        // SAFETY: reads w * h RGBA pixels into a buffer that long, from a framebuffer this owns.
        unsafe {
            self.gl
                .bind_framebuffer(glow::FRAMEBUFFER, Some(self.targets[last].0));
            self.gl.read_pixels(
                0,
                0,
                w as i32,
                h as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut raw)),
            );
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            out[y * w * 4..(y + 1) * w * 4]
                .copy_from_slice(&raw[(h - 1 - y) * w * 4..(h - y) * w * 4]);
        }
        out
    }
}

/// The bytes of a slice of f32, for uploading.
fn bytes(data: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and every byte of it may be read; the length is the slice's in
    // bytes, and the lifetime is the slice's.
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), std::mem::size_of_val(data)) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn home_is_green_a_fifth_up_warmer_across_purple() {
        let home = super::colour_of(0);
        assert!(home[1] > home[0] && home[1] > home[2], "{home:?}");
        let across = super::colour_of(6);
        assert!(across[0] > across[1] && across[2] > across[1], "{across:?}");
        assert_eq!(super::colour_of(12), super::colour_of(0));
        assert_eq!(super::colour_of(-1), super::colour_of(11));
    }
}
