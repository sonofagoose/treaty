//! Under the Garden.

use accord_draw::{BONE, Draw, TEAL, colour_of, solid};
use accord_sound::Levels;
use accord_world::RATE;
use accord_world::terrain::Shape;
use treaty_play::Play;

use super::with;
use treaty_play::Source;

/// Under the Garden: the water falling from the well, pillars of stone, the ground's A and E round
/// Hum's feet with his own note between them, and the still pools, each showing the first evening
/// as it was played. It comes up out of the dark.
pub fn draw(o: &Play, d: &mut Draw, now: u64, levels: &Levels) {
    let c = &o.cave;
    let since = now.saturating_sub(o.under.since) as f32 / RATE as f32;
    let fade = (since / 1.5).min(1.0);
    let fade = fade * fade * (3.0 - 2.0 * fade);
    let tt = now as f32 / RATE as f32;
    // the water, falling out of the dark where the well comes down, and ringing where it lands
    // as high as the tallest of the place's ground, and a little more
    let tallest = o
        .below
        .terrain
        .platforms
        .iter()
        .map(|p| p.top)
        .fold(0.0, f32::max);
    let top = tallest + 6.0;
    for k in 0..14 {
        let f = (tt * 0.9 + k as f32 / 14.0) % 1.0;
        let y = top * (1.0 - f * f);
        let a = k as f32 * 2.4;
        let (x, z) = (c.falls[0] + 0.25 * a.cos(), c.falls[1] + 0.25 * a.sin());
        d.line3(
            [x, y, z],
            [x, (y + 1.4).min(top), z],
            0.1,
            with(TEAL, 0.75 * fade),
        );
    }
    for k in 0..3 {
        let f = (tt * 0.8 + k as f32 / 3.0) % 1.0;
        d.ground_ring(
            [c.falls[0], 0.02, c.falls[1]],
            0.4 + 1.8 * f,
            0.06,
            with(TEAL, 0.6 * (1.0 - f) * fade),
        );
    }
    // the pillars: black stone, edged in the cave's A and E, which wake on them as the room rings
    // with what Hum sings and calls into it
    let ground = levels.get(Source::Ground.id());
    let hum = levels.get(Source::Hum.id());
    let call = levels.get(Source::Call.id());
    let (bx, bz) = (o.hum.body.x, o.hum.body.z);
    let ring_of = |n: Option<sonido_theory::Note>| n.map_or(0, |n| i32::from(n.cell()));
    let (a_colour, e_colour) = (
        colour_of(ring_of(o.cave_note(0))),
        colour_of(ring_of(o.cave_note(1))),
    );
    let knock = levels.get(Source::Knock.id());
    let knocked = o.hum.knocked.map(|(_, at, _)| at);
    for p in &o.below.terrain.platforms {
        let Shape::Disc { x, z, r } = p.shape else {
            continue;
        };
        // a knock lights only the stone he knocked
        let hit = knocked.is_some_and(|k| (k[0] - x).hypot(k[2] - z) < r + 1.0);
        let stone_light =
            (0.1 + 4.0 * hum + 3.0 * call + if hit { 12.0 * knock } else { 0.0 }).min(0.8) * fade;
        let (bottom, top) = (p.top - p.thickness, p.top);
        solid::stalk(d, [x, bottom, z], [x, top, z], r, 10, &|p| p);
        for k in 0..4 {
            let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.3;
            let edge = if k % 2 == 0 { a_colour } else { e_colour };
            d.line3(
                [x + r * a.cos(), bottom, z + r * a.sin()],
                [x + r * a.cos(), top, z + r * a.sin()],
                0.06,
                with(edge, stone_light),
            );
        }
    }
    // the ground sings A and E round Hum's feet, each ring in its note's colour and as far out as
    // it is low; his own note, when he hums it, lights the ring between them
    d.ground_ring(
        [bx, 0.02, bz],
        3.3,
        0.07,
        with(
            colour_of(ring_of(o.cave_note(0))),
            (0.2 + 5.0 * ground).min(0.9) * fade,
        ),
    );
    d.ground_ring(
        [bx, 0.02, bz],
        2.5,
        0.07,
        with(
            colour_of(ring_of(o.cave_note(1))),
            (0.2 + 5.0 * ground).min(0.9) * fade,
        ),
    );
    if o.voice.humming || hum > 0.002 {
        d.ground_ring(
            [bx, 0.02, bz],
            2.9,
            0.09,
            with(
                colour_of(ring_of(Some(o.chords.day))),
                (8.0 * hum).min(1.0) * fade,
            ),
        );
    }
    // the pools: still water keeping yesterday, played as it was, each from a third of the way
    // further on; the last few seconds of Hum's path behind him bright, the rest faint
    let y = &o.under.yesterday;
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for (_, p, _) in &y.path {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1.0);
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
    let root_of = |cell: sonido_theory::Cell| i32::from(cell.root());
    let rate = u64::from(RATE);
    for (i, pool) in c.pools.iter().enumerate() {
        d.ground_ring(
            [pool[0], 0.02, pool[1]],
            c.pool_radius,
            0.12,
            with(TEAL, 0.6 * fade),
        );
        if y.path.len() < 2 {
            continue;
        }
        let r = c.pool_radius * 0.85;
        let at = |p: [f32; 2]| {
            [
                pool[0] + (p[0] - mid[0]) / extent * 2.0 * r,
                0.04,
                pool[1] + (p[1] - mid[1]) / extent * 2.0 * r,
            ]
        };
        let (first, last) = (y.path[0].0, y.path[y.path.len() - 1].0);
        let span = (last - first).max(1);
        let ghost = first
            + (now.saturating_sub(o.under.since) + i as u64 * span / c.pools.len().max(1) as u64)
                % span;
        let stride = (y.path.len() / 150).max(1);
        let mut j = 0;
        while j + 1 < y.path.len() {
            let k = (j + stride).min(y.path.len() - 1);
            let (a_at, a, cell) = y.path[j];
            let fresh = a_at <= ghost && ghost - a_at < 4 * rate;
            let light = if fresh { 0.95 } else { 0.35 };
            d.line3(
                at(a),
                at(y.path[k].1),
                if fresh { 0.09 } else { 0.06 },
                with(colour_of(root_of(cell)), light * fade),
            );
            j = k;
        }
        let g = y.path.partition_point(|p| p.0 <= ghost).saturating_sub(1);
        d.ground_ring(at(y.path[g].1), 0.3, 0.1, with(BONE, 0.95 * fade));
        for &(call, p) in &y.calls {
            if call <= ghost && ghost - call < 2 * rate {
                let s = (ghost - call) as f32 / (2 * rate) as f32;
                d.ground_ring(
                    at(p),
                    0.2 + 1.4 * s,
                    0.05,
                    with(colour_of(root_of(y.path[g].2)), 0.8 * (1.0 - s) * fade),
                );
            }
        }
    }
}
