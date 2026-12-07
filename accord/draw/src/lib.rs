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

/// Hum's own colour, bone-white.
/// How near the eye, in metres along its gaze, a line's middle starts to be drawn softer, and where
/// it is gone.
const NEAR_SOFT: [f32; 2] = [0.6, 2.2];
pub const HUM: [f32; 4] = [0.93, 0.90, 0.82, 1.0];

/// Drip's teal.
pub const DRIP: [f32; 4] = [0.35, 0.88, 0.82, 1.0];

const LINE_VS: &str = r"#version 300 es
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 a_ab;
layout(location = 2) in float a_w;
layout(location = 3) in vec4 a_col;
layout(location = 4) in vec2 a_depth;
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
    float f = clamp(along / max(len, 0.0001), 0.0, 1.0);
    float z = mix(a_depth.x, a_depth.y, f) * 2.0 - 1.0;
    gl_Position = vec4(p.x / u_size.x * 2.0 - 1.0, 1.0 - p.y / u_size.y * 2.0, z, 1.0);
}
";

const SOLID_VS: &str = r"#version 300 es
layout(location = 0) in vec3 a_pos;
uniform mat4 u_vp;
void main() {
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
";

const SOLID_FS: &str = r"#version 300 es
precision mediump float;
out vec4 o;
void main() {
    o = vec4(0.0, 0.0, 0.0, 1.0);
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

    /// The camera the 3D calls of this frame see through; `None` for none.
    pub fn set_camera(&mut self, camera: Option<Camera>) {
        self.camera = camera;
        self.vp = match camera {
            Some(c) => c.view_projection(self.size.0 as f32 / self.size.1.max(1) as f32),
            None => IDENTITY,
        };
    }

    /// A line of light between two points in the world, `width` metres wide, hidden where a solid
    /// is in front of it.
    pub fn line3(&mut self, a: [f32; 3], b: [f32; 3], width: f32, colour: [f32; 4]) {
        let Some(camera) = self.camera else { return };
        let mut ca = mul(&self.vp, a);
        let mut cb = mul(&self.vp, b);
        let near = 1e-3;
        if ca[3] < near && cb[3] < near {
            return;
        }
        if ca[3] < near {
            let t = (near - ca[3]) / (cb[3] - ca[3]);
            ca = lerp4(ca, cb, t);
        } else if cb[3] < near {
            let t = (near - cb[3]) / (ca[3] - cb[3]);
            cb = lerp4(cb, ca, t);
        }
        // a line whose middle passes close to the eye is drawn softer, and not at all within a hand's
        // breadth, so that nothing the eye brushes past fills the screen with its light
        let middle = 0.5 * (ca[3] + cb[3]);
        let k = ((middle - NEAR_SOFT[0]) / (NEAR_SOFT[1] - NEAR_SOFT[0])).clamp(0.0, 1.0);
        let soft = k * k * (3.0 - 2.0 * k);
        if soft <= 0.0 {
            return;
        }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let screen = |c: [f32; 4]| {
            [
                (c[0] / c[3] + 1.0) * 0.5 * w,
                (1.0 - c[1] / c[3]) * 0.5 * h,
                (c[2] / c[3] + 1.0) * 0.5,
            ]
        };
        let (pa, pb) = (screen(ca), screen(cb));
        let focal = h * 0.5 / (camera.fov_y * 0.5).tan();
        let px = (width * focal * 2.0 / (ca[3] + cb[3])).max(0.8);
        // a hair toward the eye, so that a solid's own outline is not hidden by the solid
        let bias = 5e-5;
        self.data.extend_from_slice(&[
            pa[0],
            pa[1],
            pb[0],
            pb[1],
            px,
            colour[0],
            colour[1],
            colour[2],
            colour[3] * soft * self.dim,
            pa[2] - bias,
            pb[2] - bias,
        ]);
    }

    /// Where a point of the world falls on the screen, in pixels from the top left, through this
    /// frame's camera; `None` with no camera or behind the eye.
    #[must_use]
    pub fn project(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        self.camera?;
        let c = mul(&self.vp, p);
        if c[3] < 1e-3 {
            return None;
        }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        Some([(c[0] / c[3] + 1.0) * 0.5 * w, (1.0 - c[1] / c[3]) * 0.5 * h])
    }

    /// A ring of light lying flat at `centre`, in the world.
    pub fn ground_ring(&mut self, centre: [f32; 3], radius: f32, width: f32, colour: [f32; 4]) {
        let n = 40;
        let point = |k: usize| {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            [
                centre[0] + radius * t.sin(),
                centre[1],
                centre[2] - radius * t.cos(),
            ]
        };
        for k in 0..n {
            self.line3(point(k), point(k + 1), width, colour);
        }
    }

    /// A black solid triangle in the world: it hides the light behind it.
    pub fn tri3(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
        self.tris
            .extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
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

/// Where the eye is and where it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    /// Which way is up on the screen.
    pub up: [f32; 3],
    /// The height of the view, in radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    /// The view and projection together, column by column, for a screen `aspect` wide to 1 high.
    #[must_use]
    pub fn view_projection(&self, aspect: f32) -> [f32; 16] {
        let f = norm(sub(self.look, self.eye));
        let s = norm(cross(f, self.up));
        let u = cross(s, f);
        let view = [
            s[0],
            u[0],
            -f[0],
            0.0,
            s[1],
            u[1],
            -f[1],
            0.0,
            s[2],
            u[2],
            -f[2],
            0.0,
            -dot(s, self.eye),
            -dot(u, self.eye),
            dot(f, self.eye),
            1.0,
        ];
        let t = 1.0 / (self.fov_y * 0.5).tan();
        let (n, fa) = (self.near, self.far);
        let proj = [
            t / aspect,
            0.0,
            0.0,
            0.0,
            0.0,
            t,
            0.0,
            0.0,
            0.0,
            0.0,
            (fa + n) / (n - fa),
            -1.0,
            0.0,
            0.0,
            2.0 * fa * n / (n - fa),
            0.0,
        ];
        mat_mul(&proj, &view)
    }
}

const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}
fn mul(m: &[f32; 16], p: [f32; 3]) -> [f32; 4] {
    let mut o = [0.0; 4];
    for (r, v) in o.iter_mut().enumerate() {
        *v = m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r];
    }
    o
}
fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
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

/// Solid shapes made of black triangles, for things that hide what is behind them. Every point
/// passes through `map`, so that a shape can lie flat on the page and stand up with it.
pub mod solid {
    use crate::Draw;

    /// A point's place as the frame sees it.
    pub type Map<'a> = &'a dyn Fn([f32; 3]) -> [f32; 3];

    /// An upright round stalk from `a` to `b`, `r` metres from its middle, as a prism of `sides`.
    pub fn stalk(d: &mut Draw, a: [f32; 3], b: [f32; 3], r: f32, sides: usize, map: Map<'_>) {
        let ring = |c: [f32; 3], k: usize| {
            let t = k as f32 / sides as f32 * std::f32::consts::TAU;
            map([c[0] + r * t.cos(), c[1], c[2] + r * t.sin()])
        };
        let top = map(b);
        for k in 0..sides {
            let (p0, p1, q0, q1) = (ring(a, k), ring(a, k + 1), ring(b, k), ring(b, k + 1));
            d.tri3(p0, p1, q1);
            d.tri3(p0, q1, q0);
            d.tri3(top, q0, q1);
        }
    }

    /// A level stalk from `a` to `b`, `r` metres thick, as a box (a spout).
    pub fn beam(d: &mut Draw, a: [f32; 3], b: [f32; 3], r: f32, map: Map<'_>) {
        let dx = b[0] - a[0];
        let dz = b[2] - a[2];
        let l = (dx * dx + dz * dz).sqrt().max(1e-6);
        let (sx, sz) = (-dz / l * r, dx / l * r);
        let c = |p: [f32; 3], u: f32, v: f32| map([p[0] + sx * u, p[1] + r * v, p[2] + sz * u]);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for k in 0..4 {
            let (u0, v0) = corners[k];
            let (u1, v1) = corners[(k + 1) % 4];
            d.tri3(c(a, u0, v0), c(a, u1, v1), c(b, u1, v1));
            d.tri3(c(a, u0, v0), c(b, u1, v1), c(b, u0, v0));
        }
    }

    /// A round flat disc at `c`, `r` metres across from its middle.
    pub fn disc(d: &mut Draw, c: [f32; 3], r: f32, sides: usize, map: Map<'_>) {
        let m = map(c);
        for k in 0..sides {
            let t0 = k as f32 / sides as f32 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / sides as f32 * std::f32::consts::TAU;
            d.tri3(
                m,
                map([c[0] + r * t0.cos(), c[1], c[2] + r * t0.sin()]),
                map([c[0] + r * t1.cos(), c[1], c[2] + r * t1.sin()]),
            );
        }
    }
}
