//! Drawing in the world's space: the camera, lines of light and black triangles in 3D, rings on the
//! ground, and where a point falls on the screen.

use crate::{Draw, NEAR_SOFT};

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

pub(crate) const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

pub(crate) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

pub(crate) fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}

pub(crate) fn mul(m: &[f32; 16], p: [f32; 3]) -> [f32; 4] {
    let mut o = [0.0; 4];
    for (r, v) in o.iter_mut().enumerate() {
        *v = m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r];
    }
    o
}

pub(crate) fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

/// A round of light in the world, whole or part: about `centre`, `radius` metres, in the plane of
/// the directions `u` (where it starts, angle 0) and `v` (a quarter of the way round), from angle
/// `from` to angle `to`. One shape for every ring and arc of light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub centre: [f32; 3],
    pub radius: f32,
    pub u: [f32; 3],
    pub v: [f32; 3],
    pub from: f32,
    pub to: f32,
}

impl Round {
    /// Whole, lying level: x, then z.
    #[must_use]
    pub fn level(centre: [f32; 3], radius: f32) -> Round {
        Round {
            centre,
            radius,
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
            from: 0.0,
            to: std::f32::consts::TAU,
        }
    }

    /// Whole, standing upright across the view along z: x, then up.
    #[must_use]
    pub fn upright(centre: [f32; 3], radius: f32) -> Round {
        Round {
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            ..Round::level(centre, radius)
        }
    }

    /// Whole, standing upright across the view along x: z, then up.
    #[must_use]
    pub fn upright_across(centre: [f32; 3], radius: f32) -> Round {
        Round {
            u: [0.0, 0.0, 1.0],
            v: [0.0, 1.0, 0.0],
            ..Round::level(centre, radius)
        }
    }

    /// The same round, from angle `from` to angle `to`.
    #[must_use]
    pub fn arc(self, from: f32, to: f32) -> Round {
        Round { from, to, ..self }
    }

    /// Its point at angle `a`.
    #[must_use]
    pub fn at(&self, a: f32) -> [f32; 3] {
        let (c, s) = (a.cos(), a.sin());
        let (u, v, r) = (self.u, self.v, self.radius);
        [
            self.centre[0] + r * (c * u[0] + s * v[0]),
            self.centre[1] + r * (c * u[1] + s * v[1]),
            self.centre[2] + r * (c * u[2] + s * v[2]),
        ]
    }
}

impl Draw {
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
        let flat = Round {
            u: [0.0, 0.0, -1.0],
            v: [1.0, 0.0, 0.0],
            ..Round::level(centre, radius)
        };
        self.round(&flat, 40, width, colour, &|p| p);
    }

    /// A round of light in `strokes` lines `width` wide, each point passing through `map` (so that
    /// it can lie flat on the page and stand up with it).
    pub fn round(
        &mut self,
        r: &Round,
        strokes: usize,
        width: f32,
        colour: [f32; 4],
        map: &dyn Fn([f32; 3]) -> [f32; 3],
    ) {
        let n = strokes.max(1);
        let at = |k: usize| map(r.at(r.from + (r.to - r.from) * (k as f32 / n as f32)));
        for k in 0..n {
            self.line3(at(k), at(k + 1), width, colour);
        }
    }

    /// A black solid triangle in the world: it hides the light behind it.
    pub fn tri3(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
        self.tris
            .extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
    }
}
