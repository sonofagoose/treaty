//! The Garden's landmarks as a player might win them, in the order of their groups: up to one by
//! its lifts, on their chord; out to one over a gap by its way in, walked on the chord it holds on
//! and, where its far side holds on another, leapt from its end with a step to that chord in the
//! air; its creatures met (`fight`) and rounded in, each chord they ask passed with the hum held
//! and then home, any step the ground under him would not hold taken in the air; then back the way
//! it came. With every landmark won, to the spigot.

use accord_world::RATE;
use accord_world::combat::State;
use sonido_theory::Cell;

use super::BY_THE_SPIGOT;
use super::fight::fight;
use super::way::{
    WayIn, after_beat, along, in_room, off, on_beat, on_line, press, room, standing_on, steer,
    toward_chord, way_in,
};
use crate::{Hands, Play};

/// Each step free in the Garden before the water comes.
pub(super) fn garden(o: &Play, now: u64) -> Hands {
    // watch the reveal pass each landmark, as a first player would, and let the eye settle; then
    // count Drip in
    if o.revealing() || now.saturating_sub(o.since) < u64::from(RATE) * 3 / 2 {
        return Hands::default();
    }
    if let Some(h) = super::way::count_in(o, now) {
        return h;
    }
    let t = &o.garden.terrain;
    let mut groups: Vec<u8> = t.landmarks.iter().map(|l| l.group).collect();
    groups.sort_unstable();
    // out over a won landmark's gap: back the way it came
    if let Some(h) = groups
        .iter()
        .find_map(|&g| t.won(g).then(|| back(o, g)).flatten())
    {
        return h;
    }
    match groups.into_iter().find(|&g| !t.won(g)) {
        Some(g) => win(o, now, g),
        None => {
            // all of them won: by the spigot again, where the third is found
            let mut h = released(o);
            if off(o, BY_THE_SPIGOT) > 1.5 {
                h.stick = steer(o, BY_THE_SPIGOT, 0.9);
            }
            h
        }
    }
}

/// Hands with the hum let go.
fn released(o: &Play) -> Hands {
    Hands {
        hum_up: o.voice.humming,
        ..Hands::default()
    }
}

/// `h` with the chord buttons of `p` pressed too.
fn with_press(mut h: Hands, p: Hands) -> Hands {
    h.flat |= p.flat;
    h.sharp |= p.sharp;
    h.over |= p.over;
    h.under |= p.under;
    h
}

/// A step toward winning landmark `g`.
fn win(o: &Play, now: u64, g: u8) -> Hands {
    let mine: Vec<_> = o
        .garden
        .pack
        .creatures
        .iter()
        .filter(|c| c.group == g && !c.healed())
        .collect();
    if !mine.is_empty()
        && mine
            .iter()
            .all(|c| matches!(c.state, State::Lassoed { .. }))
    {
        return round_up(o, now, g);
    }
    if in_room(o, g)
        && let Some(h) = fight(o, now, g)
    {
        return h;
    }
    let lift = o
        .garden
        .terrain
        .platforms
        .iter()
        .filter(|p| p.group == Some(g))
        .find_map(|p| p.lift.map(|l| l.0));
    match (lift, way_in(o, g)) {
        (Some(lift), _) => climb(o, g, lift),
        (None, Some(w)) => cross(o, &w),
        (None, None) => {
            let mut h = released(o);
            if let Some((_, spring, _)) = room(o, g) {
                h.stick = steer(o, spring, 0.9);
            }
            h
        }
    }
}

/// Up to landmark `g` by its lifts: on their chord, each next platform up in turn, a jump when
/// near, B held for its whole height.
fn climb(o: &Play, g: u8, lift: Cell) -> Hands {
    let h = released(o);
    if let Some((b, _)) = toward_chord(o, lift) {
        return with_press(h, press(b));
    }
    let y = o.hum.body.y;
    let next = o
        .garden
        .terrain
        .platforms
        .iter()
        .filter(|p| p.group == Some(g) && p.top > y + 0.3)
        .min_by(|a, b| a.top.total_cmp(&b.top));
    let Some(next) = next else {
        return h;
    };
    let m = next.shape.middle();
    let reach = match next.shape {
        accord_world::terrain::Shape::Disc { r, .. } => r,
        accord_world::terrain::Shape::Box { hx, hz, .. } => hx.min(hz),
    };
    Hands {
        stick: steer(o, m, 0.9),
        jump: o.hum.body.grounded && off(o, m) < reach + 2.0,
        jump_held: true,
        ..h
    }
}

/// Out to a landmark over its gap by its way in `w`: from the rim, on the chord the way holds on,
/// along it; where the far side holds on another chord, a run, a jump from its end, and a step to
/// that chord in the air.
fn cross(o: &Play, w: &WayIn) -> Hands {
    let h = released(o);
    let b = &o.hum.body;
    let (s, aside) = on_line(o, w.start, w.spring);
    let end = (w.end[0] - w.start[0]).hypot(w.end[1] - w.start[1]);
    // not on it: to where it starts
    if (aside > 2.0 || s < -0.5) && off(o, w.start) > 1.0 {
        return Hands {
            stick: steer(o, w.start, 0.9),
            ..h
        };
    }
    // at its start: onto the chord it holds on
    if s < 1.0
        && b.grounded
        && let Some((btn, _)) = toward_chord(o, w.walk)
    {
        return with_press(h, press(btn));
    }
    let leap = w.walk != w.land;
    let mut h = Hands {
        stick: along(o, w.start, w.spring, if leap { 1.0 } else { 0.6 }),
        ..h
    };
    if leap {
        h.jump = b.grounded && s >= end - 0.8;
        h.jump_held = h.jump || !b.grounded;
        if !b.grounded
            && s > end - 0.5
            && let Some((btn, _)) = toward_chord(o, w.land)
        {
            h = with_press(h, press(btn));
        }
    }
    h
}

/// Once landmark `g` is won and Hum is out over its gap: back along its way in to the rim.
fn back(o: &Play, g: u8) -> Option<Hands> {
    let w = way_in(o, g)?;
    let (x, z) = (o.hum.body.x, o.hum.body.z);
    o.garden
        .terrain
        .voids
        .iter()
        .find(|v| v.holds(w.spring[0], w.spring[1]))
        .filter(|v| v.holds(x, z))?;
    Some(Hands {
        stick: along(o, w.spring, w.start, 0.6),
        ..released(o)
    })
}

/// The round-up of landmark `g`'s creatures, every one tethered: each chord they ask passed,
/// the sharpest first, then home, a chord a beat on Drip's tick. A chord the ground under him
/// would not hold is taken in the air: jumped from the room's middle, standing, just after a
/// beat, that chord at once once aloft, and the next on the tick, before he comes down.
fn round_up(o: &Play, now: u64, g: u8) -> Hands {
    let mut h = Hands {
        hum_held: true,
        hum_down: !o.voice.humming,
        ..Hands::default()
    };
    let home = o.harmony.home.cell();
    let fifths = |c: Cell| {
        let d = (i32::from(c.at) - i32::from(home.at)).rem_euclid(12);
        if d > 6 { d - 12 } else { d }
    };
    let mut ask: Vec<Cell> = o
        .garden
        .pack
        .creatures
        .iter()
        .filter(|c| c.group == g && c.state == (State::Lassoed { locked: false }))
        .map(|c| c.cell)
        .collect();
    ask.sort_by_key(|&c| -fifths(c));
    ask.dedup();
    let to = ask.first().copied().unwrap_or(home);
    let Some((btn, next)) = toward_chord(o, to) else {
        return h;
    };
    let b = &o.hum.body;
    let t = &o.garden.terrain;
    let r = room(o, g);
    let middle = r.map(|(_, m, _)| m);
    let holds = standing_on(o).is_none_or(|p| t.holds_on(p, next));
    if b.grounded && !holds {
        // from the room's middle, standing, so that neither the jump's carry nor a close's
        // throw takes him off it
        match middle {
            Some(m) if off(o, m) > 1.5 => h.stick = steer(o, m, 0.4),
            Some(_) if b.speed > 1.0 => {}
            _ if after_beat(o, now) => {
                h.jump = true;
                h.jump_held = true;
            }
            _ => {}
        }
        return h;
    }
    // aloft over a room that holds on the chord now: this is the step it would not hold, at once
    let at_once = !b.grounded && r.is_some_and(|(p, _, _)| t.holds_on(p, o.harmony.cell));
    if !b.grounded
        && let Some(m) = middle
        && off(o, m) > 0.5
    {
        h.stick = steer(o, m, 0.4);
    }
    h.jump_held = !b.grounded;
    // a chord a beat, on Drip's tick, as a player steps them home in time
    if at_once || on_beat(o, now) {
        with_press(h, press(btn))
    } else {
        h
    }
}
