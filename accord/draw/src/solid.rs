//! Solid shapes made of black triangles, for things that hide what is behind them. Every point
//! passes through `map`, so that a shape can lie flat on the page and stand up with it.

use crate::Draw;

/// A point's place as the frame sees it.
pub type Map<'a> = &'a dyn Fn([f32; 3]) -> [f32; 3];

/// An upright round stalk from `a` to `b`, `r` metres from its middle, as a prism of `sides`.
pub fn stalk(d: &mut Draw, a: [f32; 3], b: [f32; 3], r: f32, sides: usize, map: Map<'_>) {
    taper(d, a, b, [r, r], sides, map);
}

/// A round stalk from `a` to `b` growing thinner, `r[0]` metres from its middle at `a` and `r[1]`
/// at `b`, its ends level, as a prism of `sides`.
pub fn taper(d: &mut Draw, a: [f32; 3], b: [f32; 3], r: [f32; 2], sides: usize, map: Map<'_>) {
    let ring = |c: [f32; 3], r: f32, k: usize| {
        let t = k as f32 / sides as f32 * std::f32::consts::TAU;
        map([c[0] + r * t.cos(), c[1], c[2] + r * t.sin()])
    };
    let top = map(b);
    for k in 0..sides {
        let (p0, p1) = (ring(a, r[0], k), ring(a, r[0], k + 1));
        let (q0, q1) = (ring(b, r[1], k), ring(b, r[1], k + 1));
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

/// A box from `y0` up to `y1`, `hx` by `hz` metres either side of `x`, `z`, turned `yaw` radians:
/// its four sides and its top.
pub fn slab(d: &mut Draw, at: [f32; 2], half: [f32; 2], yaw: f32, y0: f32, y1: f32, map: Map<'_>) {
    let (s, c) = (yaw.sin(), yaw.cos());
    let corner = |u: f32, v: f32, y: f32| {
        let (lx, lz) = (u * half[0], v * half[1]);
        map([at[0] + c * lx - s * lz, y, at[1] + s * lx + c * lz])
    };
    let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for k in 0..4 {
        let (u0, v0) = ring[k];
        let (u1, v1) = ring[(k + 1) % 4];
        d.tri3(corner(u0, v0, y0), corner(u1, v1, y0), corner(u1, v1, y1));
        d.tri3(corner(u0, v0, y0), corner(u1, v1, y1), corner(u0, v0, y1));
    }
    d.tri3(
        corner(-1.0, -1.0, y1),
        corner(1.0, -1.0, y1),
        corner(1.0, 1.0, y1),
    );
    d.tri3(
        corner(-1.0, -1.0, y1),
        corner(1.0, 1.0, y1),
        corner(-1.0, 1.0, y1),
    );
}
