//! The Garden's height in light: platforms as black solids with their rims in their chord's colour,
//! brighter when their chord is under Hum; lifts glowing as they rise; bridges ghosts until under;
//! gaps with a dark rim and faint ribs falling away; a lift on another chord, with Hum near it below,
//! shows faintly where it would stand on its own. A landmark reads as a goal from anywhere: its
//! rim in its own chord's colour, and on its top its spring, a dark ring with a thin line of that
//! colour standing 20 m over it, trembling while its creatures are wild; won, the line bright and
//! rising, and water falling from the spring down its side into its channel. A channel is a broken
//! dim line while dry, all the way to the basin, and running once its landmark is won; the basin
//! has a dark ring for each landmark, lit as each one's water comes into it.

use accord_draw::{BONE, Draw, Round, TEAL, colour_of, solid};
use accord_world::RATE;
use accord_world::combat::State;
use accord_world::terrain::{Landmark, Shape};
use treaty_play::Play;

use super::{chord_colour, with};

/// How tall a spring's line stands over its top, in metres.
const BEACON: f32 = 20.0;

/// A shape's outline at the height `y`, dotted: every other stroke.
fn dotted(d: &mut Draw, lay: &dyn Fn([f32; 3]) -> [f32; 3], shape: Shape, y: f32, c: [f32; 4]) {
    match shape {
        Shape::Disc { x, z, r } => {
            let rim = Round::level([x, y, z], r);
            let step = std::f32::consts::TAU / 32.0;
            for k in (0..32).step_by(2) {
                let a = k as f32 * step;
                d.round(&rim.arc(a, a + step), 1, 0.06, c, lay);
            }
        }
        Shape::Box { x, z, hx, hz, yaw } => {
            let (s, cy) = (yaw.sin(), yaw.cos());
            let corner = |u: f32, v: f32| {
                let (lx, lz) = (u * hx, v * hz);
                lay([x + cy * lx - s * lz, y, z + s * lx + cy * lz])
            };
            let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            for k in 0..4 {
                let (u0, v0) = ring[k];
                let (u1, v1) = ring[(k + 1) % 4];
                for j in (0..8).step_by(2) {
                    let (f0, f1) = (j as f32 / 8.0, (j + 1) as f32 / 8.0);
                    d.line3(
                        corner(u0 + (u1 - u0) * f0, v0 + (v1 - v0) * f0),
                        corner(u0 + (u1 - u0) * f1, v0 + (v1 - v0) * f1),
                        0.06,
                        c,
                    );
                }
            }
        }
    }
}

/// Dashes moving along the path `pts`, `n` of them over its length, going `speed` lengths a
/// second, only on its first `rise` part (0 to 1).
#[allow(clippy::too_many_arguments)]
fn dashes(
    d: &mut Draw,
    lay: &dyn Fn([f32; 3]) -> [f32; 3],
    pts: &[[f32; 3]],
    n: usize,
    speed: f32,
    secs: f32,
    width: f32,
    colour: [f32; 4],
    rise: f32,
) {
    let lens: Vec<f32> = pts
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
        })
        .collect();
    let total: f32 = lens.iter().sum::<f32>().max(1e-3);
    let at = |f: f32| {
        let mut left = f * total;
        for (k, &l) in lens.iter().enumerate() {
            if left <= l || k + 1 == lens.len() {
                let u = (left / l.max(1e-3)).clamp(0.0, 1.0);
                let (a, b) = (pts[k], pts[k + 1]);
                return [
                    a[0] + (b[0] - a[0]) * u,
                    a[1] + (b[1] - a[1]) * u,
                    a[2] + (b[2] - a[2]) * u,
                ];
            }
            left -= l;
        }
        pts[pts.len() - 1]
    };
    for k in 0..n {
        let f0 = ((k as f32 + secs * speed * n as f32) % n as f32) / n as f32;
        if f0 >= rise {
            continue;
        }
        let f1 = (f0 + 0.45 / n as f32).min(rise);
        // a long dash crossing a corner is drawn in two
        let mid = 0.5 * (f0 + f1);
        d.line3(lay(at(f0)), lay(at(mid)), width, colour);
        d.line3(lay(at(mid)), lay(at(f1)), width, colour);
    }
}

/// A landmark's spring: a dark ring on its top and its line standing over it, trembling while any
/// of its creatures is wild; once won, the line bright with light rising up it, and water falling
/// from the spring over its rim and down its side into its channel.
fn spring(d: &mut Draw, o: &Play, l: &Landmark, up: f32, secs: f32, now: u64) {
    let t = &o.garden.terrain;
    let lay = |p: [f32; 3]| o.lay(p);
    let s = l.spring;
    let colour = chord_colour(l.cell);
    let won = t.won(l.group);
    let answered = o.garden.answered(l.group, now);
    d.ground_ring(
        [s[0], s[1] + 0.03, s[2]],
        0.9,
        0.1,
        with(if won { TEAL } else { BONE }, (0.3 + 0.5 * answered) * up),
    );
    let wild = o
        .garden
        .pack
        .creatures
        .iter()
        .any(|c| c.group == l.group && !matches!(c.state, State::Healed { .. }));
    let segs = 12;
    for k in 0..segs {
        let (f0, f1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
        let shake = |f: f32, j: usize| {
            if wild && !won {
                0.18 * f * (secs * 7.0 + j as f32 * 2.1).sin()
            } else {
                0.0
            }
        };
        let a = [s[0] + shake(f0, k), s[1] + BEACON * f0, s[2]];
        let b = [s[0] + shake(f1, k + 1), s[1] + BEACON * f1, s[2]];
        // dimmer toward its head
        let alpha = if won { 0.75 } else { 0.3 } * (1.0 - 0.5 * f0) + 0.6 * answered;
        d.line3(lay(a), lay(b), 0.1, with(colour, alpha.min(1.0) * up));
    }
    if won {
        dashes(
            d,
            &lay,
            &[s, [s[0], s[1] + BEACON, s[2]]],
            6,
            0.25,
            secs,
            0.1,
            with(colour, 0.9 * up),
            1.0,
        );
        // the water falls from the spring over its rim and down its side into its channel
        if let Some(c) = t.channel_of(l.group)
            && let Some(since) = c.flowing_since
        {
            let fall = [
                s,
                [c.from[0], s[1], c.from[1]],
                [c.from[0], 0.05, c.from[1]],
            ];
            let rise = (now.saturating_sub(since) as f32 / RATE as f32 / 0.6).min(1.0);
            dashes(
                d,
                &lay,
                &fall,
                10,
                0.12,
                secs,
                0.18,
                with(TEAL, 0.85 * up),
                rise,
            );
        }
    }
}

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
            // a ledge in its chord's colour, a ghost off it
            _ if p.solid_on.is_some() => (
                super::chord_colour(p.solid_on.unwrap_or(o.harmony.cell)),
                0.25 + 0.6 * p.solid,
            ),
            // a broken span in its landmark's colour, a ghost until the landmark is won
            _ if p.broken => (
                p.group
                    .and_then(|g| t.landmarks.iter().find(|l| l.group == g))
                    .map_or(BONE, |l| chord_colour(l.cell)),
                0.25 + 0.6 * p.solid,
            ),
            (Some((cell, h)), _) => {
                let risen = ((p.top - p.base_top) / h.max(0.1)).clamp(0.0, 1.0);
                let under = if cell == o.harmony.cell { 0.35 } else { 0.0 };
                (super::chord_colour(cell), 0.35 + under + 0.4 * risen)
            }
            (None, true) => (colour_of(3), 0.25 + 0.6 * p.solid),
            // a landmark's own platforms in its chord's colour, brighter once it is won
            (None, false) => match p
                .group
                .and_then(|g| t.landmarks.iter().find(|l| l.group == g))
            {
                Some(l) => (
                    chord_colour(l.cell),
                    if t.won(l.group) { 0.6 } else { 0.32 },
                ),
                None => (BONE, 0.22),
            },
        };
        let c = with(colour, lit * up);
        // a lift on another chord, Hum near it and below: faintly, where it would stand on its own
        if let Some((cell, h)) = p.lift
            && cell != o.harmony.cell
            && p.top < p.base_top + 0.5 * h
            && o.hum.body.y < p.base_top + h
        {
            let m = p.shape.middle();
            let r = match p.shape {
                Shape::Disc { r, .. } => r,
                Shape::Box { hx, hz, .. } => hx.max(hz),
            };
            let edge = ((o.hum.body.x - m[0]).powi(2) + (o.hum.body.z - m[1]).powi(2)).sqrt() - r;
            let near = (1.0 - (edge - 4.0) / 8.0).clamp(0.0, 1.0);
            if near > 0.0 {
                dotted(
                    d,
                    &lay,
                    p.shape,
                    p.base_top + h,
                    with(chord_colour(cell), 0.35 * near * up),
                );
            }
        }
        let ghost = p.chorded() && !p.holds_now();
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
            None => {
                // dry: a broken dim line, all the way to the basin
                let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                let n = (len / 1.2).max(1.0) as usize;
                for k in (0..n).step_by(2) {
                    let (f0, f1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                    let p =
                        |f: f32| lay([a[0] + (b[0] - a[0]) * f, 0.03, a[1] + (b[1] - a[1]) * f]);
                    d.line3(p(f0), p(f1), 0.12, with(BONE, 0.2 * up));
                }
            }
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
    for l in &t.landmarks {
        spring(d, o, l, up, secs, now);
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
