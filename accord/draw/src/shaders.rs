//! The shaders: lines, solids, and the quad the frame is drawn to the screen with.

pub(crate) const LINE_VS: &str = r"#version 300 es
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

pub(crate) const SOLID_VS: &str = r"#version 300 es
layout(location = 0) in vec3 a_pos;
uniform mat4 u_vp;
void main() {
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
";

pub(crate) const SOLID_FS: &str = r"#version 300 es
precision mediump float;
out vec4 o;
void main() {
    o = vec4(0.0, 0.0, 0.0, 1.0);
}
";

pub(crate) const LINE_FS: &str = r"#version 300 es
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

pub(crate) const QUAD_VS: &str = r"#version 300 es
out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
";

pub(crate) const QUAD_FS: &str = r"#version 300 es
precision mediump float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform float u_keep;
out vec4 o;
void main() {
    o = vec4(texture(u_tex, v_uv).rgb * u_keep, 1.0);
}
";
