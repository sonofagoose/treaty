//! The creatures in light: wild chords as lines in their root's colour, jagged the farther the chord
//! under Hum is from theirs and the less calm they are, bright enough to be seen across the place and
//! flaring as they cry back to a call; drawn in and bright as they wind up; a clean ring when they
//! listen; a tether to Hum when held, doubled once locked; a small light about him once home. What
//! they come down with is drawn too: a charger's line on the ground, brightening through its
//! wind-up and blazing as it charges, and a heavy's ring running out along the ground as a low wall
//! of light, in its chord's colour, to be jumped.

use accord_draw::{BONE, Draw, Round};
use accord_sound::Levels;
use accord_world::RATE;
use accord_world::combat::State;
use sonido_theory::Cell;
use treaty_play::place::Heard;
use treaty_play::{BAND, Play, Source};

use super::{chord_colour, with};

/// How far apart two chords are round the wheel, 0 to 6: a relative minor half a step from its
/// major.
fn apart(a: Cell, b: Cell) -> f32 {
    let d = f32::from(sonido_theory::wheel::apart(a.at, b.at));
    if a.ring == b.ring {
        d
    } else {
        (d + 0.5).min(6.0)
    }
}

pub fn draw(o: &Play, d: &mut Draw, now: u64, levels: &Levels) {
    if o.scene.stand < 0.99 || !o.in_garden() {
        return;
    }
    let secs = now as f32 / RATE as f32;
    // where a creature lands flashes on the ground, in its chord's colour
    for &(at, mark, cell) in &o.fight.landings {
        if now < at || now - at > RATE as u64 * 2 / 5 {
            continue;
        }
        let t = (now - at) as f32 / (RATE as f32 * 0.4);
        d.ground_ring(
            [mark[0], mark[1] + 0.03, mark[2]],
            0.5 + 1.5 * t,
            0.12,
            with(chord_colour(cell), 0.9 * (1.0 - t)),
        );
    }
    // a ring running out along the ground from where a heavy came down: a low wall of light
    for r in &o.combat.rings {
        let fade = 1.0 - 0.5 * (r.radius / r.reach.max(0.1));
        let c = chord_colour(r.cell);
        let at = |up: f32| [r.from[0], r.from[1] + up, r.from[2]];
        d.ground_ring(at(0.05), r.radius, 0.16, with(c, 0.95 * fade));
        d.ground_ring(at(0.45), r.radius, 0.06, with(c, 0.5 * fade));
    }
    // a charger's line, through Hum as it winds up and down which it charges
    for c in &o.here().pack.creatures {
        let Some((a, b)) = o.combat.line(c) else {
            continue;
        };
        let (width, bright) = match c.state {
            State::WindUp { from, land, .. } => {
                let k = (o.clock.position(now) - from as f64) / (land - from).max(1) as f64;
                let k = k.clamp(0.0, 1.0) as f32;
                (0.07 + 0.08 * k, 0.35 + 0.55 * k)
            }
            _ => (0.2, 1.0),
        };
        let y = c.home[1] + 0.04;
        d.line3(
            [a[0], y, a[2]],
            [b[0], y, b[2]],
            width,
            with(chord_colour(c.cell), bright),
        );
    }
    let hum = [
        o.hum.body.x,
        o.hum.body.y + o.hum.figure.middle,
        o.hum.body.z,
    ];
    // the place's creatures, and those brought home, which travel with Hum
    for (id, c) in o
        .here()
        .pack
        .creatures
        .iter()
        .chain(&o.combat.band)
        .enumerate()
    {
        let kind = &o.combat.n.kinds[c.kind];
        let colour = chord_colour(c.cell);
        let p = [c.at[0], c.at[1] + 0.9, c.at[2]];
        let calm = (c.calm / kind.calm_max.max(0.1)).clamp(0.0, 1.0);
        let jag = (1.0 - calm) * (0.25 + 0.75 * apart(c.cell, o.harmony.cell) / 6.0);
        let cried = if id < o.here().pack.creatures.len() {
            o.here().lit(Heard::Creature(id), now)
        } else {
            0.0
        };
        let bright = if c.wild() { 0.95 } else { 0.75 } + 0.6 * c.flash + 0.8 * cried;
        match c.state {
            State::Healed { .. } => {
                // home, a light about Hum's head, pulsing as the band sounds
                let band = levels
                    .get(Source::Band.id())
                    .max(levels.get(BAND + c.kind as u32));
                ring(
                    d,
                    p,
                    0.18 * (1.0 + 2.0 * band),
                    8,
                    with(colour, (0.6 + 6.0 * band).min(1.0)),
                );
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
        let size = kind.size * tight;
        let points = kind.points.max(2) as usize;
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
            with(BONE, 0.3 * glow),
        );
    }
}

/// A ring about `p`, as two crossed upright rounds, so that it reads from any side and is never
/// edge-on.
fn ring(d: &mut Draw, p: [f32; 3], r: f32, n: usize, c: [f32; 4]) {
    d.round(&Round::upright(p, r), n, 0.05, c, &|q| q);
    d.round(&Round::upright_across(p, r), n, 0.05, c, &|q| q);
}
