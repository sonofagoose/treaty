//! Above ground.

use accord_draw::{DRIP, Draw, HUM, colour_of, solid};
use accord_sound::Levels;
use accord_world::RATE;
use treaty_play::Play;

use super::{m_ground, with};
use crate::shell::CALL;
use crate::voice::{KNOCK_SOURCE, PIPE_SOURCE};

/// Above ground: the asters, the spigot and its handle, the groove and the water, the pool and its
/// well, the lake and the island, the stars, and the drops.
pub fn draw(o: &Play, d: &mut Draw, now: u64, levels: &Levels) {
    let lay = |p: [f32; 3]| o.lay(p);
    let awake = o.awake(now);
    let night = o.night(now);
    let dusk = 1.0 - night;
    let call_level = levels.get(CALL);
    let (bx, bz) = (o.body.x, o.body.z);
    // the asters: dark on the page, as tall as cathedrals once it stands, awake when their note
    // is in the chord, flashing when a call reaches them
    let g = &o.harmony;
    let t = &g.things;
    for i in 0..t.len() {
        let kind = g.kinds[t.kind[i]].1;
        let flash = if now >= t.rang[i] && t.rang[i] > 0 {
            (-((now - t.rang[i]) as f32 / RATE as f32) * 2.5).exp()
        } else {
            0.0
        };
        let light = (t.light[i] + 1.2 * flash).min(1.6) * (0.06 + 0.94 * o.stand) * dusk;
        let c = with(colour_of(i32::from(t.cell[i])), light);
        let top_y = t.tall[i] + t.rise[i];
        let foot = [t.x[i], 0.0, t.z[i]];
        let top = [t.x[i], top_y, t.z[i]];
        d.line3(lay(foot), lay(top), 0.35, c);
        let petals = kind.petals.max(3);
        let head = t.head[i] * (1.0 + 0.15 * flash);
        for k in 0..petals {
            let a = k as f32 / petals as f32 * std::f32::consts::TAU;
            let tip = [
                t.x[i] + head * a.cos(),
                top_y + head * 0.25,
                t.z[i] + head * a.sin(),
            ];
            d.line3(lay(top), lay(tip), 0.25, c);
        }
    }
    // the spigot: a solid, outlined where Hum's light, his call or the drops reach it
    let page = o.n.page;
    let f = o.foot();
    let tall = page.tall;
    let near = {
        let m = o.mouth();
        let (dx, dz) = (bx - m[0], bz - m[2]);
        (1.0 - (dx * dx + dz * dz).sqrt() / 14.0).clamp(0.0, 1.0)
    };
    let pipe_level = levels.get(PIPE_SOURCE);
    // its knock, a stroke's or Hum's coming against it, lights it as it sounds
    let knock_level = levels.get(KNOCK_SOURCE);
    let lit = (0.08
        + 0.55 * near * awake
        + 1.5 * call_level
        + 0.9 * o.stand
        + 10.0 * pipe_level
        + 12.0 * knock_level)
        .min(1.0);
    let brass = with(colour_of(0), lit * dusk.max(0.3));
    let at = |h: f32| [f[0], tall * h, f[2]];
    let spout_end = [f[0], tall * 0.78, f[2] + page.spout_out];
    let spout_low = [f[0], tall * 0.45, f[2] + page.spout_out];
    if o.stand > 0.02 {
        solid::stalk(d, at(0.0), at(0.7), 0.9, 12, &lay);
        solid::stalk(d, at(0.7), at(0.86), 1.7, 14, &lay);
        solid::stalk(d, at(0.86), at(1.0), 0.18, 8, &lay);
        solid::disc(d, at(1.0), 1.6, 16, &lay);
        solid::beam(d, at(0.78), spout_end, 0.35, &lay);
        solid::stalk(d, spout_low, spout_end, 0.35, 8, &lay);
    }
    let ring = |d: &mut Draw, c: [f32; 3], r: f32, colour: [f32; 4]| {
        let n = 24;
        for k in 0..n {
            let t0 = k as f32 / n as f32 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
            d.line3(
                lay([c[0] + r * t0.cos(), c[1], c[2] + r * t0.sin()]),
                lay([c[0] + r * t1.cos(), c[1], c[2] + r * t1.sin()]),
                0.08,
                colour,
            );
        }
    };
    for (h, r) in [
        (0.0, 0.9),
        (0.7, 0.9),
        (0.7, 1.7),
        (0.86, 1.7),
        (0.86, 0.18),
    ] {
        ring(d, at(h), r, brass);
    }
    // the handle: a wheel on its stem, raised by the lift and brought down by home
    let lift = 1.5 * o.spigot.handle;
    let wheel = [f[0], tall + lift, f[2]];
    ring(d, wheel, 1.6, brass);
    d.line3(lay(at(0.86)), lay(wheel), 0.1, brass);
    // the groove the strokes cut, and the water once it runs
    let landing = [m_ground(o)[0], 0.02, m_ground(o)[1]];
    let groove = o.spigot.groove;
    if groove > 0.0 {
        let end = [landing[0], 0.02, landing[2] + 26.0];
        d.line3(
            lay(landing),
            lay(end),
            0.5 + 0.8 * groove,
            with(DRIP, 0.12 + 0.35 * groove),
        );
    }
    // the pool where the groove ends, the dry channel down to the lake, the lake and its island
    let ev = o.evening;
    let pool = o.pool();
    let island = o.island_at();
    let flowing = o.spigot.flowing;
    if o.second {
        // the water now runs down the well in the pool: rings drawing in and falling down the
        // shaft, and the shaft's stone going down into the dark
        let tt = now as f32 / RATE as f32;
        let depth = o.cave.well_depth;
        for k in 0..12 {
            let f = (tt * 0.35 + k as f32 / 12.0) % 1.0;
            d.ground_ring(
                [pool[0], -0.2 - depth * f, pool[1]],
                o.cave.well_radius * (1.0 - 0.45 * f.sqrt()),
                0.08,
                with(DRIP, 0.8 * (1.0 - f) * dusk.max(0.3)),
            );
        }
        for k in 0..10 {
            let a = k as f32 / 10.0 * std::f32::consts::TAU;
            let (x, z) = (
                pool[0] + 1.08 * o.cave.well_radius * a.cos(),
                pool[1] + 1.08 * o.cave.well_radius * a.sin(),
            );
            d.line3([x, 0.0, z], [x, -depth - 2.0, z], 0.05, with(HUM, 0.1));
        }
    }
    if o.stand > 0.5 {
        d.ground_ring(
            [pool[0], 0.02, pool[1]],
            ev.pool_radius,
            0.15,
            with(DRIP, if flowing { 0.7 } else { 0.1 }),
        );
        d.line3(
            lay([pool[0], 0.02, pool[1] + ev.pool_radius]),
            lay([pool[0], 0.02, landing[2] + ev.lake]),
            0.4,
            with(DRIP, if flowing { 0.25 } else { 0.06 }),
        );
        d.ground_ring(
            [island[0], 0.02, island[1]],
            ev.island - ev.lake,
            0.3,
            with(DRIP, 0.22),
        );
        d.ground_ring(
            [island[0], 0.03, island[1]],
            ev.island_radius,
            0.15,
            with(HUM, 0.3),
        );
        let post_lit = match o.song_bar(now) {
            Some(b) if b + 1 >= u64::from(ev.bars) => 1.0,
            Some(_) => 0.4,
            None => 0.15,
        };
        d.line3(
            [island[0], 0.0, island[1]],
            [island[0], 6.0, island[1]],
            0.2,
            with(colour_of(0), post_lit),
        );
    }
    if night > 0.0 {
        let mut seed = 0x2545_f491_u32;
        for _ in 0..90 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let x = (seed % 600) as f32 - 300.0;
            let z = ((seed >> 10) % 600) as f32 - 300.0 + island[1];
            let y = 90.0 + ((seed >> 20) % 60) as f32;
            d.line3([x, y, z], [x, y + 0.6, z], 0.5, with(HUM, 0.6 * night));
        }
    }
    if flowing {
        let t = now.saturating_sub(o.spigot.flowing_since) as f32 / RATE as f32;
        let reach = (t * 4.0).min(ev.lake);
        let mut z = (t * 3.0) % 1.5;
        while z < reach {
            d.line3(
                lay([landing[0] - 0.2, 0.03, landing[2] + z]),
                lay([landing[0] + 0.2, 0.03, landing[2] + z + 0.7]),
                0.3,
                with(DRIP, 0.9),
            );
            z += 1.5;
        }
        d.line3(
            lay([landing[0], m_ground(o)[2], landing[2]]),
            lay(landing),
            0.25,
            with(DRIP, 0.9),
        );
    }
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2;
        let (cx, cz) = (t.cos(), t.sin());
        d.line3(
            lay([f[0] + 0.9 * cx, 0.0, f[2] + 0.9 * cz]),
            lay([f[0] + 0.9 * cx, tall * 0.7, f[2] + 0.9 * cz]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + 1.7 * cx, tall * 0.7, f[2] + 1.7 * cz]),
            lay([f[0] + 1.7 * cx, tall * 0.86, f[2] + 1.7 * cz]),
            0.08,
            brass,
        );
    }
    for dx in [-0.35, 0.35] {
        d.line3(
            lay([f[0] + dx, tall * 0.78 + 0.35, f[2]]),
            lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 - 0.35, f[2]]),
            lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]),
            lay([f[0] + dx, tall * 0.45, spout_end[2] + 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]),
            lay([f[0] + dx, tall * 0.45, spout_end[2] - 0.35]),
            0.08,
            brass,
        );
    }
    ring(d, spout_low, 0.35, brass);
    // the drops: a spark falling from the mouth, landing on the beat with a ring
    let m = o.mouth();
    for drop in &o.drops {
        if now < drop.born {
            continue;
        }
        if now < drop.lands {
            let t = (now - drop.born) as f32 / (drop.lands - drop.born).max(1) as f32;
            let y = m[1] * (1.0 - t * t);
            d.line3(
                lay([m[0], y, m[2]]),
                lay([m[0], (y + 0.5).min(m[1]), m[2]]),
                0.18,
                DRIP,
            );
        } else {
            let s = (now - drop.lands) as f32 / (RATE as f32 * 0.5);
            let r = 0.2 + if drop.one { 2.2 } else { 1.5 } * s;
            d.ground_ring([m[0], 0.01, m[2]], r, 0.08, with(DRIP, 1.0 - s));
        }
    }
}
