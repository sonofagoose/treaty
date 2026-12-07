//! The light: lines of light on black, carried from Gameguy's `game/src/draw/lines.zig`. Each line
//! is one instanced quad shaped into a capsule by its fragment shader, full from its core to 30% of
//! its width and fading to its edge, as Gameguy's are. Lines add, so a figure is brightest where its
//! strokes meet. Each frame keeps part of the last one's light, the afterglow. Three passes a frame,
//! at most: the afterglow, the lines, and the frame to the screen.

pub mod font;
pub mod hud;

use std::sync::Arc;

use glow::HasContext;

/// A note's colour by its place on the wheel of fifths, counted clockwise from home: green at home,
/// sharps warming, flats cooling, purple straight across, each a quarter of the way to white so no
/// colour is harsh (Gameguy's `game/src/draw/colour.zig`).
#[must_use]
pub fn colour_of(fifths: i32) -> [f32; 4] {
    const HUES: [f32; 12] = [120.0, 90.0, 60.0, 30.0, 0.0, 330.0, 285.0, 265.0, 235.0, 205.0, 180.0, 150.0];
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
    [0.25 + 0.75 * rgb[0], 0.25 + 0.75 * rgb[1], 0.25 + 0.75 * rgb[2], 1.0]
}

/// Hum's own colour, bone-white.
pub const HUM: [f32; 4] = [0.93, 0.90, 0.82, 1.0];

const LINE_VS: &str = r"#version 300 es
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 a_ab;
layout(location = 2) in float a_w;
layout(location = 3) in vec4 a_col;
uniform vec2 u_size;
out vec2 v_p;
flat out float v_len;
flat out float v_half;
out vec4 v_col;
void main() {
    vec2 a = a_ab.xy;
    vec2 d = a_ab.zw - a;
    float len = length(d);
    vec2 t = len > 0.0001 ? d / len : vec2(1.0, 0.0);
    vec2 n = vec2(-t.y, t.x);
    float h = a_w * 0.5 + 1.0;
    float along = -h + a_corner.x * (len + 2.0 * h);
    float across = a_corner.y * h;
    vec2 p = a + t * along + n * across;
    v_p = vec2(along, across);
    v_len = len;
    v_half = h;
    v_col = a_col;
    gl_Position = vec4(p.x / u_size.x * 2.0 - 1.0, 1.0 - p.y / u_size.y * 2.0, 0.0, 1.0);
}
";

const LINE_FS: &str = r"#version 300 es
precision mediump float;
in vec2 v_p;
flat in float v_len;
flat in float v_half;
in vec4 v_col;
out vec4 o;
void main() {
    float dx = max(max(-v_p.x, v_p.x - v_len), 0.0);
    float dist = length(vec2(dx, v_p.y));
    float a = 1.0 - smoothstep(0.30 * v_half, v_half, dist);
    o = vec4(v_col.rgb * v_col.a * a, 1.0);
}
";

const QUAD_VS: &str = r"#version 300 es
out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
";

const QUAD_FS: &str = r"#version 300 es
precision mediump float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform float u_keep;
out vec4 o;
void main() {
    o = vec4(texture(u_tex, v_uv).rgb * u_keep, 1.0);
}
";

const FLOATS: usize = 9;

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
    /// How much of the last frame's light each frame keeps, 0 to 1.
    pub keep: f32,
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
                return Err(format!("a shader did not compile: {}", gl.get_shader_info_log(shader)));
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
            return Err(format!("a program did not link: {}", gl.get_program_info_log(program)));
        }
        Ok(program)
    }
}

fn target(gl: &glow::Context, size: (u32, u32)) -> Result<(glow::Framebuffer, glow::Texture), String> {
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
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        let fb = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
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
            gl.bind_vertex_array(None);
            let quad_vao = gl.create_vertex_array()?;
            (vao, quad_vao, instances)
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
            keep: 0.6,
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
    }

    /// A line of light from `a` to `b`, in screen pixels from the top left.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, colour: [f32; 4]) {
        self.data.extend_from_slice(&[a[0], a[1], b[0], b[1], width, colour[0], colour[1], colour[2], colour[3]]);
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
            let k = if c.is_ascii_lowercase() { 0.75 } else { 1.0 };
            for stroke in font::glyph(c) {
                for pair in stroke.windows(2) {
                    let p = |q: (i8, i8)| [x + f32::from(q.0) * unit * k, base - f32::from(q.1) * unit * k];
                    self.line(p(pair[0]), p(pair[1]), width, colour);
                }
            }
            x += font::ADVANCE * unit * k;
        }
    }

    /// How wide `s` is at this size, in pixels.
    #[must_use]
    pub fn text_width(size: f32, s: &str) -> f32 {
        let unit = size / font::CAP;
        s.chars().map(|c| font::ADVANCE * unit * if c.is_ascii_lowercase() { 0.75 } else { 1.0 }).sum()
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
            gl.uniform_1_f32(gl.get_uniform_location(self.quad, "u_keep").as_ref(), self.keep);
            gl.bind_vertex_array(Some(self.quad_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            if count > 0 {
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE);
                gl.use_program(Some(self.lines));
                gl.uniform_2_f32(gl.get_uniform_location(self.lines, "u_size").as_ref(), w as f32, h as f32);
                gl.bind_vertex_array(Some(self.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
                if count > self.capacity {
                    self.capacity = count.next_power_of_two();
                    gl.buffer_data_size(glow::ARRAY_BUFFER, (self.capacity * FLOATS * 4) as i32, glow::STREAM_DRAW);
                }
                gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(&self.data));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, count as i32);
                gl.disable(glow::BLEND);
            }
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
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.targets[last].0));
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
            out[y * w * 4..(y + 1) * w * 4].copy_from_slice(&raw[(h - 1 - y) * w * 4..(h - y) * w * 4]);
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
