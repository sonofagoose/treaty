//! The creatures in light: wild chords as lines in their root's colour, jagged the farther the chord
//! under Hum is from theirs and the less calm they are; drawn in and bright as they wind up; a clean
//! ring when they listen; a tether to Hum when held, doubled once locked; a small light about him
//! once home.

use accord_draw::{Draw, HUM, colour_of};
use accord_world::RATE;
use accord_world::combat::State;
use sonido_theory::{Cell, Key};
use treaty_play::Play;

use super::with;

fn chord_colour(cell: Cell) -> [f32; 4] {
    colour_of(i32::from(Key::C.chord_on(cell).root.cell()))
}

/// How far apart two chords are round the wheel, 0 to 6.
fn apart(a: Cell, b: Cell) -> f32 {
    let d = (i32::from(a.at) - i32::from(b.at)).rem_euclid(12);
    let d = d.min(12 - d) as f32;
    if a.ring == b.ring {
        d
    } else {
        (d + 0.5).min(6.0)
    }
}

pub fn draw(o: &Play, d: &mut Draw, now: u64) {
    if o.stand < 0.99 || o.phase != treaty_play::Phase::Garden {
        return;
    }
    let secs = now as f32 / RATE as f32;
    let hum = [o.body.x, o.body.y + 0.6, o.body.z];
    for (id, c) in o.combat.creatures.iter().enumerate() {
        let kind = &o.combat.n.kinds[c.kind];
        let colour = chord_colour(c.cell);
        let p = [c.at[0], c.at[1] + 0.9, c.at[2]];
        let calm = (c.calm / kind.calm_max.max(0.1)).clamp(0.0, 1.0);
        let jag = (1.0 - calm) * (0.25 + 0.75 * apart(c.cell, o.harmony.cell) / 6.0);
        let bright = 0.75 + 0.6 * c.flash;
        match c.state {
            State::Healed { .. } => {
                ring(d, p, 0.18, 8, with(colour, 0.9));
                continue;
            }
            State::Listening { .. } => {
                ring(d, p, 0.7, 24, with(colour, 0.85 * bright));
                continue;
            }
            State::Lassoed { locked } => {
                ring(d, p, 0.6, 24, with(colour, 0.95));
                d.line3(p, hum, 0.05, with(colour, 0.7));
                if locked {
                    let off = [0.0, 0.15, 0.0];
                    d.line3(
                        [p[0] + off[0], p[1] + off[1], p[2] + off[2]],
                        [hum[0], hum[1] + off[1], hum[2]],
                        0.05,
                        with(colour, 0.7),
                    );
                }
                continue;
            }
            _ => {}
        }
        // winding up, it draws in and brightens toward its landing
        let (tight, glow) = match c.state {
            State::WindUp { from, land, .. } => {
                let k = (o.clock.position(now) - from as f64) / (land - from).max(1) as f64;
                let k = k.clamp(0.0, 1.0) as f32;
                (1.0 - 0.35 * k, 1.0 + 0.6 * k)
            }
            State::Lunge { .. } => (0.7, 1.6),
            _ => (1.0, 1.0),
        };
        let size = match kind.name.as_str() {
            "charger" => 1.4,
            "heavy" => 1.9,
            _ => 1.2,
        } * tight;
        let points: usize = match kind.name.as_str() {
            "charger" => 4,
            "heavy" => 6,
            _ => 3,
        };
        let face = c.face;
        let n = points * 4;
        let corner = |k: usize| {
            let a = face + k as f32 / n as f32 * std::f32::consts::TAU;
            // the shape's points, and between them a jagged edge that smooths as it calms
            let on_point = k.is_multiple_of(4);
            let spike = if on_point {
                1.0
            } else {
                0.55 + jag * 0.5 * (secs * 9.0 + k as f32 * 1.7 + id as f32).sin()
            };
            let r = size * spike;
            [
                p[0] + r * a.sin(),
                p[1] + 0.25 * (k as f32 * 2.3).sin() * jag,
                p[2] - r * a.cos(),
            ]
        };
        let c4 = with(colour, (0.7 * bright * glow).min(1.0));
        for k in 0..n {
            d.line3(corner(k), corner(k + 1), 0.09, c4);
        }
        // the way it faces
        d.line3(
            p,
            [
                p[0] + size * 1.3 * face.sin(),
                p[1],
                p[2] - size * 1.3 * face.cos(),
            ],
            0.04,
            with(HUM, 0.3 * glow),
        );
    }
}

/// A ring about `p`, as two crossed upright rings, so that it reads from any side and is never
/// edge-on.
fn ring(d: &mut Draw, p: [f32; 3], r: f32, n: usize, c: [f32; 4]) {
    for k in 0..n {
        let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
        d.line3(
            [p[0] + r * a0.cos(), p[1] + r * a0.sin(), p[2]],
            [p[0] + r * a1.cos(), p[1] + r * a1.sin(), p[2]],
            0.05,
            c,
        );
        d.line3(
            [p[0], p[1] + r * a0.sin(), p[2] + r * a0.cos()],
            [p[0], p[1] + r * a1.sin(), p[2] + r * a1.cos()],
            0.05,
            c,
        );
    }
}
