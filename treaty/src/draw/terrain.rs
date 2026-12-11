//! The Garden's height in light: platforms as black solids with their rims in their chord's colour,
//! brighter when their chord is under Hum; lifts glowing as they rise; bridges ghosts until under;
//! gaps with a dark rim and faint ribs falling away; channels dim while dry and running once their
//! landmark is won; the basin's rings, one lit as each landmark's water comes into it.

use accord_draw::{BONE, Draw, Round, TEAL, colour_of, solid};
use accord_world::RATE;
use accord_world::terrain::Shape;
use treaty_play::Play;

use super::with;

pub fn draw(o: &Play, d: &mut Draw, now: u64) {
    if o.scene.stand <= 0.0 {
        return;
    }
    let lay = |p: [f32; 3]| o.lay(p);
    let dusk = 1.0 - o.night(now);
    let up = o.scene.stand * dusk;
    let t = &o.garden.terrain;
    let secs = now as f32 / RATE as f32;
    for p in &t.platforms {
        let (colour, lit) = match (p.lift, p.under) {
            (Some((cell, h)), _) => {
                let risen = ((p.top - p.base_top) / h.max(0.1)).clamp(0.0, 1.0);
                let under = if cell == o.harmony.cell { 0.35 } else { 0.0 };
                (super::chord_colour(cell), 0.35 + under + 0.4 * risen)
            }
            (None, true) => (colour_of(3), 0.25 + 0.6 * p.solid),
            (None, false) => (BONE, 0.22),
        };
        let c = with(colour, lit * up);
        let ghost = p.under && !p.holds_now();
        let y0 = p.top - p.thickness;
        match p.shape {
            Shape::Disc { x, z, r } => {
                if !ghost {
                    solid::stalk(d, [x, y0, z], [x, p.top, z], r, 24, &lay);
                }
                let rim = Round::level([x, p.top, z], r);
                let step = std::f32::consts::TAU / 32.0;
                if ghost {
                    // a ghost: every other stroke of its rim
                    for k in (0..32).step_by(2) {
                        let a = k as f32 * step;
                        d.round(&rim.arc(a, a + step), 1, 0.08, c, &lay);
                    }
                } else {
                    d.round(&rim, 32, 0.08, c, &lay);
                    // and its sides, a rib at every fourth stroke
                    for k in (0..32).step_by(4) {
                        let top = rim.at(k as f32 * step);
                        d.line3(lay(top), lay([top[0], y0, top[2]]), 0.04, with(c, 0.5));
                    }
                }
            }
            Shape::Box { x, z, hx, hz, yaw } => {
                if !ghost {
                    solid::slab(d, [x, z], [hx, hz], yaw, y0, p.top, &lay);
                }
                let (s, cy) = (yaw.sin(), yaw.cos());
                let corner = |u: f32, v: f32, y: f32| {
                    let (lx, lz) = (u * hx, v * hz);
                    lay([x + cy * lx - s * lz, y, z + s * lx + cy * lz])
                };
                let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                for k in 0..4 {
                    let (u0, v0) = ring[k];
                    let (u1, v1) = ring[(k + 1) % 4];
                    if ghost {
                        // a ghost: its edges dotted
                        for j in 0..8 {
                            if j % 2 == 0 {
                                let f0 = j as f32 / 8.0;
                                let f1 = (j + 1) as f32 / 8.0;
                                let a = [u0 + (u1 - u0) * f0, v0 + (v1 - v0) * f0];
                                let b = [u0 + (u1 - u0) * f1, v0 + (v1 - v0) * f1];
                                d.line3(
                                    corner(a[0], a[1], p.top),
                                    corner(b[0], b[1], p.top),
                                    0.06,
                                    c,
                                );
                            }
                        }
                    } else {
                        d.line3(corner(u0, v0, p.top), corner(u1, v1, p.top), 0.08, c);
                        d.line3(
                            corner(u0, v0, p.top),
                            corner(u0, v0, y0),
                            0.04,
                            with(c, 0.5),
                        );
                    }
                }
            }
        }
    }
    for v in &t.voids {
        let c = with(BONE, 0.18 * up);
        let (x0, x1, z0, z1) = (
            v.at[0] - v.half[0],
            v.at[0] + v.half[0],
            v.at[1] - v.half[1],
            v.at[1] + v.half[1],
        );
        for (a, b) in [
            ((x0, z0), (x1, z0)),
            ((x1, z0), (x1, z1)),
            ((x1, z1), (x0, z1)),
            ((x0, z1), (x0, z0)),
        ] {
            d.line3(lay([a.0, 0.02, a.1]), lay([b.0, 0.02, b.1]), 0.1, c);
        }
        // faint ribs falling away into it
        for k in 0..6 {
            let f = (k as f32 + 0.5) / 6.0;
            let x = x0 + (x1 - x0) * f;
            d.line3(lay([x, 0.0, z0]), lay([x, v.floor, z0]), 0.04, with(c, 0.5));
            d.line3(lay([x, 0.0, z1]), lay([x, v.floor, z1]), 0.04, with(c, 0.5));
        }
    }
    // a ring of the basin lights as each landmark's water comes into it
    let filled = t.in_basin(now);
    let fill_s = t.basin.map_or(1.0, |b| b.fill_s).max(0.01);
    for ch in &t.channels {
        let (a, b) = (ch.from, ch.to);
        match ch.flowing_since {
            None => d.line3(
                lay([a[0], 0.03, a[1]]),
                lay([b[0], 0.03, b[1]]),
                0.12,
                with(BONE, 0.14 * up),
            ),
            Some(since) => {
                // the water running down to the basin, in dashes
                let rise = ((now.saturating_sub(since)) as f32 / RATE as f32 / fill_s).min(1.0);
                let n = 16;
                for k in 0..n {
                    let f0 = ((k as f32 + secs * 1.5) % n as f32) / n as f32;
                    let f1 = (f0 + 0.03).min(rise);
                    if f0 >= rise {
                        continue;
                    }
                    let p =
                        |f: f32| lay([a[0] + (b[0] - a[0]) * f, 0.05, a[1] + (b[1] - a[1]) * f]);
                    d.line3(p(f0), p(f1), 0.22, with(TEAL, 0.85 * up));
                }
                d.line3(
                    lay([a[0], 0.03, a[1]]),
                    lay([b[0], 0.03, b[1]]),
                    0.14,
                    with(TEAL, 0.3 * up),
                );
            }
        }
    }
    if let Some(b) = t.basin {
        let groups = t
            .channels
            .iter()
            .map(|c| c.group)
            .max()
            .map_or(0, |g| g as usize + 1);
        for k in 0..groups.max(1) {
            let r = b.radius + 0.6 * k as f32;
            let lit = k < filled;
            d.ground_ring(
                [b.at[0], 0.02, b.at[1]],
                r,
                if lit { 0.12 } else { 0.06 },
                with(
                    if lit { TEAL } else { BONE },
                    if lit { 0.8 * up } else { 0.12 * up },
                ),
            );
        }
    }
}
