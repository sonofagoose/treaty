//! The bot's ways about a place: the stick toward a point, the stick that keeps to a line, a press
//! toward a chord, and a landmark's way in over its gap.

use accord_world::body::world_to_stick;
use accord_world::terrain::Shape;
use sonido_theory::Cell;

use crate::asks::{Button, toward};
use crate::{Hands, Play};

/// The stick that walks Hum toward `to` (x, z), `push` of the way, as the view turns it.
pub(super) fn steer(o: &Play, to: [f32; 2], push: f32) -> [f32; 2] {
    let (dx, dz) = (to[0] - o.hum.body.x, to[1] - o.hum.body.z);
    let l = (dx * dx + dz * dz).sqrt().max(0.001);
    let s = world_to_stick([dx / l, dz / l], o.hum.steer.yaw());
    [s[0] * push, s[1] * push]
}

/// Whether a beat falls in the step that starts at `now`: the step whose span holds it (a beat
/// need not fall on a step's first sample).
pub(super) fn on_beat(o: &Play, now: u64) -> bool {
    let (k, _) = o.clock.nearest(now);
    let at = o.clock.at(k);
    at >= now && at < now + u64::from(accord_world::STEP)
}

/// Whether a beat has just passed: in the last two steps.
pub(super) fn after_beat(o: &Play, now: u64) -> bool {
    let (k, _) = o.clock.nearest(now);
    let at = o.clock.at(k);
    at <= now && now < at + 2 * u64::from(accord_world::STEP)
}

/// How far Hum is from `p` along the level.
pub(super) fn off(o: &Play, p: [f32; 2]) -> f32 {
    (p[0] - o.hum.body.x).hypot(p[1] - o.hum.body.z)
}

/// How far along the line from `a` to `b` Hum is, and how far off it.
pub(super) fn on_line(o: &Play, a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dz).max(0.001);
    let (ux, uz) = (dx / len, dz / len);
    let (mx, mz) = (o.hum.body.x - a[0], o.hum.body.z - a[1]);
    (mx * ux + mz * uz, (mx * uz - mz * ux).abs())
}

/// The stick that takes Hum along the line from `a` to `b`, drawing him back onto it: toward a
/// point on it a little ahead of him.
pub(super) fn along(o: &Play, a: [f32; 2], b: [f32; 2], push: f32) -> [f32; 2] {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.001);
    let (s, _) = on_line(o, a, b);
    let ahead = (s.max(0.0) + 3.0).min(len) / len;
    let p = [a[0] + (b[0] - a[0]) * ahead, a[1] + (b[1] - a[1]) * ahead];
    steer(o, p, push)
}

/// The chord one press of `b` steps `c` to.
pub(super) fn after(c: Cell, b: Button) -> Cell {
    match b {
        Button::L1 => Cell {
            at: (c.at + 11) % 12,
            ..c
        },
        Button::L2 => Cell {
            at: (c.at + 1) % 12,
            ..c
        },
        Button::Up => Cell::major(c.at),
        Button::Down => Cell::minor(c.at),
        _ => c,
    }
}

/// The hands that press `b`.
pub(super) fn press(b: Button) -> Hands {
    Hands {
        flat: b == Button::L1,
        sharp: b == Button::L2,
        over: b == Button::Up,
        under: b == Button::Down,
        ..Hands::default()
    }
}

/// The next press from the chord under Hum toward `to`, and the chord it steps to; none if he is
/// on it.
pub(super) fn toward_chord(o: &Play, to: Cell) -> Option<(Button, Cell)> {
    let b = toward(o.harmony.cell, to)?;
    Some((b, after(o.harmony.cell, b)))
}

/// The platform Hum stands on, if any: under his feet and at their height.
pub(super) fn standing_on(o: &Play) -> Option<usize> {
    let b = &o.hum.body;
    let t = &o.garden.terrain;
    (0..t.platforms.len()).find(|&p| {
        let q = &t.platforms[p];
        q.holds_now() && q.shape.holds(b.x, b.z, 0.0) && (q.top - b.y).abs() < 0.3
    })
}

/// The platform of landmark `group` its spring stands on, and how far its ground reaches from the
/// spring: where its creatures are met.
pub(super) fn room(o: &Play, group: u8) -> Option<(usize, [f32; 2], f32)> {
    let t = &o.garden.terrain;
    let l = t.landmarks.iter().find(|l| l.group == group)?;
    let s = [l.spring[0], l.spring[2]];
    let p = (0..t.platforms.len())
        .filter(|&p| t.platforms[p].group == Some(group))
        .filter(|&p| t.platforms[p].shape.holds(s[0], s[1], 0.0))
        .max_by(|&a, &b| t.platforms[a].base_top.total_cmp(&t.platforms[b].base_top))?;
    let r = match t.platforms[p].shape {
        Shape::Disc { r, .. } => r,
        Shape::Box { hx, hz, .. } => hx.min(hz),
    };
    Some((p, s, r))
}

/// Whether Hum is on landmark `group`'s room, or over it.
pub(super) fn in_room(o: &Play, group: u8) -> bool {
    room(o, group).is_some_and(|(p, _, _)| {
        let q = &o.garden.terrain.platforms[p];
        let b = &o.hum.body;
        q.shape.holds(b.x, b.z, 0.0) && b.y >= q.top - 0.5
    })
}

/// A landmark's way in over its gap: a long platform with one end on the rim. From where on the
/// rim to start, its end out over the gap, and the chords its way and its room hold on.
#[derive(Clone, Copy, Debug)]
pub(super) struct WayIn {
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub spring: [f32; 2],
    pub walk: Cell,
    pub land: Cell,
}

/// Landmark `group`'s way in, if it stands over a gap.
pub(super) fn way_in(o: &Play, group: u8) -> Option<WayIn> {
    let t = &o.garden.terrain;
    let l = t.landmarks.iter().find(|l| l.group == group)?;
    let in_gap = |p: [f32; 2]| t.voids.iter().any(|v| v.holds(p[0], p[1]));
    let (way, rim, end) = (0..t.platforms.len())
        .filter(|&p| t.platforms[p].group == Some(group))
        .find_map(|p| {
            let (a, b) = ends(t.platforms[p].shape)?;
            match (in_gap(a), in_gap(b)) {
                (false, true) => Some((p, a, b)),
                (true, false) => Some((p, b, a)),
                _ => None,
            }
        })?;
    // two and a half metres back from its end on the rim, along it
    let (dx, dz) = (rim[0] - end[0], rim[1] - end[1]);
    let len = dx.hypot(dz).max(0.001);
    let start = [rim[0] + dx / len * 2.5, rim[1] + dz / len * 2.5];
    // a chord a platform holds on: its own, under the landmark's chord (or its relative minor)
    let holds_on = |p: usize, or: Cell| {
        let q = &t.platforms[p];
        match q.solid_on {
            Some(c) => c,
            None if q.under => Cell::minor(l.cell.at),
            None => or,
        }
    };
    let walk = holds_on(way, l.cell);
    let land = room(o, group).map_or(walk, |(p, _, _)| holds_on(p, walk));
    Some(WayIn {
        start,
        end,
        spring: [l.spring[0], l.spring[2]],
        walk,
        land,
    })
}

/// A box's two ends along its longer side; none for a disc.
fn ends(s: Shape) -> Option<([f32; 2], [f32; 2])> {
    match s {
        Shape::Box { x, z, hx, hz, yaw } => {
            let (c, n) = (libm::cosf(yaw), libm::sinf(yaw));
            let (ax, half) = if hx >= hz {
                ([c, n], hx)
            } else {
                ([-n, c], hz)
            };
            Some((
                [x - ax[0] * half, z - ax[1] * half],
                [x + ax[0] * half, z + ax[1] * half],
            ))
        }
        Shape::Disc { .. } => None,
    }
}

/// The count-in, once, as the Garden is first free and the reveal has had its look: four taps of
/// R2 at 108 a minute, standing, each held 0.08 s, so that Drip comes in at that tempo and the rest
/// of the run plays at it.
pub(super) fn count_in(o: &Play, now: u64) -> Option<Hands> {
    if o.done.counts > 0 || o.under.second {
        return None;
    }
    let rate = u64::from(crate::RATE);
    let step = u64::from(accord_world::STEP);
    let gap = rate * 60 / 108;
    let held = rate * 8 / 100;
    let first = o.since + rate * 66 / 10;
    if now + step < first {
        // standing, until the first tap
        return Some(Hands::default());
    }
    if now > first + 3 * gap + held + step {
        return None;
    }
    let mut h = Hands::default();
    for k in 0..4 {
        let press = first + k * gap;
        let release = press + held;
        if (now..now + step).contains(&press) {
            h.hum_down = true;
            h.hum_held = true;
            h.hum_at = Some(press);
        } else if now > press && now < release {
            h.hum_held = true;
        }
        if (now..now + step).contains(&release) {
            h.hum_up = true;
            h.hum_up_at = Some(release);
            h.hum_held = false;
        }
    }
    Some(h)
}
