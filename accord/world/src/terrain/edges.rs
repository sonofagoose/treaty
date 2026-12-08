//! A platform's edges: the nearest point of its rim to a body and the way out there, for each shape
//! (rule 10: the shape owns its geometry); and from them the ledges a falling body may catch, and the
//! one it holds.

use super::{Shape, Terrain};
use crate::body::Ledge;

impl Shape {
    /// The nearest point of the rim to `x`, `z`, the way out of the shape there, and how far `x`,
    /// `z` is from the rim (more than nought outside, less inside).
    #[must_use]
    pub fn edge(&self, x: f32, z: f32) -> ([f32; 2], [f32; 2], f32) {
        let p = self.local(x, z);
        match *self {
            Shape::Disc { x: cx, z: cz, r } => {
                let d = (p[0] * p[0] + p[1] * p[1]).sqrt();
                let out = if d > 1e-4 {
                    [p[0] / d, p[1] / d]
                } else {
                    [0.0, 1.0]
                };
                ([cx + out[0] * r, cz + out[1] * r], out, d - r)
            }
            Shape::Box {
                x: cx,
                z: cz,
                hx,
                hz,
                yaw,
            } => {
                let near = [p[0].clamp(-hx, hx), p[1].clamp(-hz, hz)];
                let (gap, out, rim) = if near != p {
                    let (dx, dz) = (p[0] - near[0], p[1] - near[1]);
                    let d = (dx * dx + dz * dz).sqrt().max(1e-6);
                    (d, [dx / d, dz / d], near)
                } else if hx - p[0].abs() < hz - p[1].abs() {
                    let side = 1.0f32.copysign(p[0]);
                    (-(hx - p[0].abs()), [side, 0.0], [hx * side, p[1]])
                } else {
                    let side = 1.0f32.copysign(p[1]);
                    (-(hz - p[1].abs()), [0.0, side], [p[0], hz * side])
                };
                let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
                let world = |v: [f32; 2]| [c * v[0] - s * v[1], s * v[0] + c * v[1]];
                let r = world(rim);
                ([cx + r[0], cz + r[1]], world(out), gap)
            }
        }
    }
}

impl Terrain {
    /// The nearest ledge to a body at `x`, `z` with its feet at `feet` and its hands `hands` over
    /// them: a platform holding now whose top is over a step and within the hands, its rim within
    /// `reach` of the body's middle line, inside or out.
    #[must_use]
    pub fn ledge(&self, x: f32, z: f32, feet: f32, hands: f32, reach: f32) -> Option<Ledge> {
        self.platforms
            .iter()
            .enumerate()
            .filter(|(_, p)| p.holds_now() && p.top > feet + self.step_up && p.top <= feet + hands)
            .filter_map(|(i, p)| {
                let (rim, out, gap) = p.shape.edge(x, z);
                (gap.abs() <= reach).then_some((
                    gap.abs(),
                    Ledge {
                        platform: i,
                        top: p.top,
                        rim,
                        out,
                    },
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, l)| l)
    }

    /// The ledge of platform `i` near `x`, `z`, if it still holds.
    #[must_use]
    pub fn ledge_of(&self, i: usize, x: f32, z: f32) -> Option<Ledge> {
        let p = self.platforms.get(i).filter(|p| p.holds_now())?;
        let (rim, out, _) = p.shape.edge(x, z);
        Some(Ledge {
            platform: i,
            top: p.top,
            rim,
            out,
        })
    }
}
