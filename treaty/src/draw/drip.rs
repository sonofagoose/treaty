//! Drip, drawn: a drop of light facing the eye, at the spout's lip and then on Hum's head. His body
//! shows the beat (Gameguy's, carried): each tick squashes him, most on the one; asleep he slumps
//! and breathes; counted to, he lifts his head and listens; woken he pops up; he leans against the
//! way Hum runs; and a tick rings out from him. Facing a danger he takes its colour and points at
//! it; with none, he points the way on. Each tap of R2 rings at Hum's feet.

use std::f32::consts::TAU;

use accord_draw::{Draw, Round, TEAL};
use accord_sound::Levels;
use accord_world::RATE;
use accord_world::eye::Eye;
use treaty_play::{Play, Source};

use super::{chord_colour, with};

pub(super) fn draw(o: &Play, d: &mut Draw, now: u64, levels: &Levels, e: &Eye) {
    let lay = |p: [f32; 3]| o.lay(p);
    let b = o.drip.n.body;
    let secs = |from: u64| now.saturating_sub(from) as f32 / RATE as f32;
    let (bx, by, bz) = (o.hum.body.x, o.hum.body.y, o.hum.body.z);
    let mut p = o.drip_at(now);
    // the beat after a blow he wobbles on Hum's head
    if o.fight.hit_at > 0 && now >= o.fight.hit_at && now < o.fight.hit_at + o.clock.beat() {
        let t = secs(o.fight.hit_at);
        p[0] += 0.12 * (t * 40.0).sin() * (1.0 - t / o.clock.beat_s());
    }
    // while he asks, he is the one to look at: larger, pulsing with his theme; and every beat
    // ripples out of him the way the drops rippled when they landed, wider on the one
    let asking = o.drip_asks();
    let pulse = if o.drip_keeps_the_ask() {
        1.0 + 0.45 * (-o.clock.part(now) * 7.0).exp()
    } else {
        1.0
    };
    let r = if asking { 0.45 } else { 0.3 } * pulse * (0.6 + 0.4 * o.drip_swollen(now));
    if asking && o.clock.started(now) {
        let bp = o.clock.part(now);
        let one = o.clock.is_one(o.clock.index(now));
        let at = lay(p);
        // the longer the bar has been asked for, the plainer his beat: wider and brighter
        let help = o.bar_help(now);
        let grow = (if one { 3.2 } else { 2.2 }) * (1.0 + 0.6 * help);
        d.ground_ring(
            [at[0], 0.01, at[2]],
            0.5 + grow * bp,
            (if one { 0.09 } else { 0.06 }) * (1.0 + help),
            with(
                TEAL,
                ((if one { 0.9 } else { 0.6 }) + 0.3 * help).min(1.0) * (1.0 - bp),
            ),
        );
    }
    // facing a danger, Drip takes its colour and points at it, and on its last beat an arc opens at
    // Hum's feet toward it; with none, he points the way on: in his own colour the lit spigot, the
    // pool, the well, the way up; in a landmark's, the next thing on the way to it (`way.rs`)
    let threat = o
        .free()
        .then(|| o.combat.threat(&o.here().pack, &o.clock))
        .flatten();
    let points = o.points();
    let colour = points.and_then(|b| b.cell).map_or(TEAL, chord_colour);
    if let Some(to) = points.map(|b| b.at) {
        let (dx, dz) = (to[0] - p[0], to[2] - p[2]);
        let l = (dx * dx + dz * dz).sqrt().max(1e-3);
        let (ux, uz) = (dx / l, dz / l);
        let k = b.point / 0.75;
        let tip = [p[0] + ux * b.point, p[1], p[2] + uz * b.point];
        for side in [-1.0f32, 1.0] {
            let wing = [
                p[0] + ux * 0.4 * k - uz * 0.25 * k * side,
                p[1],
                p[2] + uz * 0.4 * k + ux * 0.25 * k * side,
            ];
            d.line3(lay(wing), lay(tip), 0.06, with(colour, 0.95));
        }
    }
    if let Some(t) = threat {
        let (dx, dz) = (t.at[0] - p[0], t.at[2] - p[2]);
        let l = (dx * dx + dz * dz).sqrt().max(1e-3);
        let (ux, uz) = (dx / l, dz / l);
        if o.clock.index(now) + 1 >= t.land {
            let face = ux.atan2(uz);
            let feet = Round {
                u: [0.0, 0.0, 1.0],
                v: [1.0, 0.0, 0.0],
                ..Round::level([bx, by + 0.03, bz], 1.2)
            };
            d.round(
                &feet.arc(face - 0.7, face + 0.7),
                8,
                0.09,
                with(colour, 0.9),
                &|p| p,
            );
        }
    }
    // how tall he stands: slumped and breathing asleep; squashed by each tick, most on the one,
    // springing back; popping up as he wakes
    let free = o.free();
    let asleep = free && !o.drip.awake;
    let ticking = free && o.drip.awake && now >= o.drip.ticked;
    // a tap of R2 rings at Hum's feet, in his colour
    for &tap in o.count.rung() {
        let t = secs(tap) / 0.6;
        if tap > 0 && now >= tap && t < 1.0 {
            d.ground_ring(
                lay([bx, by + 0.03, bz]),
                0.35 + 1.1 * t,
                0.07,
                with(TEAL, 0.8 * (1.0 - t)),
            );
        }
    }
    let listening = asleep && o.counting(now) >= 2;
    let mut tall = if listening {
        // counted to, he lifts his head and listens
        0.5 * (b.asleep + 1.0)
    } else if asleep {
        b.asleep + b.breath * (TAU * b.breath_hz * secs(0)).sin()
    } else if ticking {
        let squash = match o.drip.ticked_beat {
            1 => b.one_squash,
            3 => b.three_squash,
            _ => b.squash,
        };
        1.0 - (1.0 - squash) * (-b.spring * secs(o.drip.ticked)).exp()
    } else {
        1.0
    };
    if free && o.drip.awake && secs(o.drip.woke_at) < b.pop_s {
        tall = tall.max(1.0 + (b.pop - 1.0) * (1.0 - secs(o.drip.woke_at) / b.pop_s));
    }
    let wide = 1.0 / tall.max(0.1).sqrt();
    let glow = if listening {
        0.55
    } else if asleep {
        0.35
    } else {
        (0.6 + 6.0 * levels.get(Source::Drip.id()) + 4.0 * levels.get(Source::Theme.id())).min(1.0)
    };
    // the drop faces the eye: across the view, and up
    let (fx, fz) = (e.look[0] - e.eye[0], e.look[2] - e.eye[2]);
    let l = (fx * fx + fz * fz).sqrt();
    let across = if l > 1e-3 {
        [-fz / l, fx / l]
    } else {
        [1.0, 0.0]
    };
    // he leans against the way Hum runs, as far as Hum runs
    let run = (o.hum.body.speed / o.hum.moves.run.run_speed.max(1.0)).min(1.0);
    let going = [o.hum.body.face.sin(), -o.hum.body.face.cos()];
    let lean = -(going[0] * across[0] + going[1] * across[1]) * b.tilt * run;
    let point = |a: f32| {
        let (s, c) = (a.sin(), a.cos());
        let narrow = if s > 0.0 { 1.0 - b.narrow * s * s } else { 1.0 };
        let up = r * s * if s > 0.0 { b.tall } else { 1.0 } * tall;
        let x = r * narrow * wide * c + lean * up;
        lay([p[0] + across[0] * x, p[1] + up, p[2] + across[1] * x])
    };
    const SEGMENTS: usize = 16;
    for i in 0..SEGMENTS {
        let a0 = i as f32 / SEGMENTS as f32 * TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * TAU;
        d.line3(point(a0), point(a1), 0.06, with(colour, glow));
    }
    // a tick rings out from him, half again as far on the one
    if ticking && secs(o.drip.ticked) < 0.45 {
        let k = secs(o.drip.ticked) / 0.45;
        let one = o.drip.ticked_beat == 1;
        let reach = r * (1.0 + b.halo * k * if one { 1.5 } else { 1.0 });
        d.round(
            &Round::level(p, reach),
            16,
            0.04,
            with(colour, (1.0 - k) * if one { 0.8 } else { 0.45 } * glow),
            &lay,
        );
    }
}
