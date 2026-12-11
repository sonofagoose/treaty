//! The bot: a scripted player that plays both evenings through, for headless runs, for the tests,
//! and for measuring on the handheld with no one at the buttons.

use accord_world::body::world_to_stick;
use accord_world::combat::State;
use accord_world::{RATE, STEP};

use crate::{Act, Hands, Here, Opening, Play};

/// Where the page stands Hum, by the spigot.
const BY_THE_SPIGOT: [f32; 2] = [0.0, -4.0];

/// Plays the opening through, as the world's test does: walks up to the pipe, answers Drip, calls
/// a bar on the beat, hums a bar with Drip, then walks the Garden. For headless runs and
/// measurements on the handheld with no one at the buttons.
pub fn hands(o: &Play, now: u64, step: u64) -> Hands {
    let mut h = Hands::default();
    // on the beat: the step whose span holds it (a beat need not fall on a step's first sample)
    let beat_near = |o: &Play| {
        let (k, _) = o.clock.nearest(now);
        let at = o.clock.at(k);
        at >= now && at < now + u64::from(accord_world::STEP)
    };
    match o.act {
        Act::Opening(Opening::Walk) => {
            let m = o.mouth();
            let dz = m[2] - o.hum.body.z;
            if dz.abs() > 3.0 {
                h.stick = [0.0, dz.signum() * 0.55];
            }
        }
        Act::Opening(Opening::AskCall) if (now - o.since) > RATE as u64 => h.call = true,
        Act::Opening(Opening::Bar) => h.call = beat_near(o) && (now - o.since) > RATE as u64 / 2,
        Act::Opening(Opening::AskHum) if (now - o.since) > RATE as u64 / 2 => {
            h.hum_down = beat_near(o)
        }
        Act::Opening(Opening::Inside)
            if (now - o.since) as f32 / RATE as f32 > 1.0 && o.voice.humming =>
        {
            h.hum_up = true
        }
        Act::Free(Here::Above) if o.under.second => {
            // the second evening: walk into the well and go under; once back up, walk out of the pool
            let p = o.pool();
            let (dx, dz) = (p[0] - o.hum.body.x, p[1] - o.hum.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            let since = now.saturating_sub(o.since) as f32 / RATE as f32;
            if o.under.since == 0 {
                if since < 2.5 {
                } else if l > o.water.well.radius * 0.5 {
                    h.stick = steer(o, p, 0.45);
                } else {
                    h.under = true;
                }
            } else if l < o.water.pool.radius + 4.0 && since > 1.5 {
                h.stick = steer(o, p, -0.5);
            }
        }
        Act::Free(Here::Above) if !o.spigot.flowing && landmark_one(o, now).is_some() => {
            h = landmark_one(o, now).unwrap_or_default();
        }
        Act::Free(Here::Above) => {
            // by the spigot again once the landmark is won: it lights when the water is in, and
            // there the third is found; then follow the water
            let s = &o.spigot;
            if s.flowing {
                // let the hum go once the water comes; turn the view round to the water with the
                // right stick, then walk to the pool
                h.hum_up = o.voice.humming;
                let since = now.saturating_sub(s.flowing_since) as f32 / RATE as f32;
                if (1.0..2.25).contains(&since) {
                    h.look = [1.0, 0.0];
                } else if (2.3..3.4).contains(&since) {
                    // hold R1 for the whole wheel, point at G, and let go
                    h.wheel = true;
                    h.look = [0.5, -0.85];
                } else if (3.4..3.42).contains(&since) {
                    h.wheel_up = true;
                } else if since >= 3.42 {
                    h.stick = steer(o, o.pool(), 0.6);
                    h.call = step.is_multiple_of(180);
                }
            }
        }
        Act::Free(Here::Below) => {
            // walk to the first pool and watch yesterday in it, hum the third, call, then walk
            // back to where the water falls and go up
            let since = now.saturating_sub(o.under.since) as f32 / RATE as f32;
            let p = o.cave.pools.first().copied().unwrap_or([0.0, -8.0]);
            let (dx, dz) = (p[0] - o.hum.body.x, p[1] - o.hum.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            if since > 17.0 {
                if o.at_the_way_up() {
                    h.over = true;
                } else {
                    h.stick = steer(o, o.cave.falls, 0.5);
                }
            } else if since > 1.5 && l > o.cave.pool_radius + 1.0 {
                h.stick = steer(o, p, 0.4);
            } else if !o.voice.humming && (6.0..11.0).contains(&since) {
                h.hum_down = true;
            } else if o.voice.humming && since >= 11.0 {
                h.hum_up = true;
            } else if (12.0..12.02).contains(&since) {
                h.call = true;
            }
        }
        _ => {}
    }
    h
}

/// The stick that walks Hum toward `to` (x, z), `push` of the way, as the view turns it.
fn steer(o: &Play, to: [f32; 2], push: f32) -> [f32; 2] {
    let (dx, dz) = (to[0] - o.hum.body.x, to[1] - o.hum.body.z);
    let l = (dx * dx + dz * dz).sqrt().max(0.001);
    let s = world_to_stick([dx / l, dz / l], o.hum.steer.yaw());
    [s[0] * push, s[1] * push]
}

/// Landmark 1 first, as a player might: lift on F and climb the discs to the terrace; there, meet
/// the nipper's count with a dodge on its landing tick and strike it calm in the pocket, in its own
/// chord; tether it with the hum and step home; then go back to the spigot. None once that is done
/// and Hum stands by the spigot again.
fn landmark_one(o: &Play, now: u64) -> Option<Hands> {
    let mut h = Hands::default();
    let won = o
        .garden
        .terrain
        .channels
        .iter()
        .any(|c| c.group == 0 && c.flowing_since.is_some());
    let (f, home) = (o.harmony.home.written([-1, 0]), o.harmony.home.cell());
    if won {
        // the tether let go, and back to where the page stood him; there, the spigot's turn
        let (dx, dz) = (
            BY_THE_SPIGOT[0] - o.hum.body.x,
            BY_THE_SPIGOT[1] - o.hum.body.z,
        );
        if dx * dx + dz * dz <= 1.5 * 1.5 {
            return None;
        }
        h.hum_up = o.voice.humming;
        h.stick = steer(o, BY_THE_SPIGOT, 0.9);
        return Some(h);
    }
    // let the eye settle after the page stands
    if now.saturating_sub(o.since) < u64::from(RATE) * 3 / 2 {
        return Some(h);
    }
    let id = o.garden.pack.creatures.iter().position(|c| c.group == 0)?;
    let creature = o.garden.pack.creatures[id];
    if let State::Listening { .. } | State::Lassoed { .. } = creature.state {
        // calm: the hum tethers it, and once it is locked, home
        h.hum_held = true;
        h.hum_down = !o.voice.humming;
        h.sharp = creature.state == (State::Lassoed { locked: true }) && o.harmony.cell == f;
        return Some(h);
    }
    // the lift: F, a fifth flatward
    if o.harmony.cell != f {
        h.flat = o.harmony.cell == home;
        return Some(h);
    }
    // the landmark's top, as the terrain has it
    let top = o
        .garden
        .terrain
        .platforms
        .iter()
        .filter(|p| p.group == Some(0))
        .map(|p| p.top)
        .fold(0.0, f32::max);
    if o.hum.body.y < top - 0.5 {
        // the next platform up of the landmark's, and a jump when near enough, B held for its
        // whole height
        let next = o
            .garden
            .terrain
            .platforms
            .iter()
            .filter(|p| p.group == Some(0) && p.top > o.hum.body.y + 0.3)
            .min_by(|a, b| a.top.total_cmp(&b.top))?;
        let m = next.shape.middle();
        h.stick = steer(o, m, 0.9);
        let (dx, dz) = (m[0] - o.hum.body.x, m[1] - o.hum.body.z);
        let reach = match next.shape {
            accord_world::terrain::Shape::Disc { r, .. } => r,
            accord_world::terrain::Shape::Box { hx, hz, .. } => hx.min(hz),
        };
        h.jump = o.hum.body.grounded && (dx * dx + dz * dz).sqrt() < reach + 2.0;
        h.jump_held = true;
        return Some(h);
    }
    // on the terrace: stand off the nipper, dodge its landing, and strike in the pocket
    let c = [creature.at[0], creature.at[2]];
    let (dx, dz) = (o.hum.body.x - c[0], o.hum.body.z - c[1]);
    let d = (dx * dx + dz * dz).sqrt().max(0.001);
    if let Some(t) = o.combat.threat(&o.garden.pack, &o.clock)
        && t.land_at >= now
        && t.land_at < now + u64::from(STEP)
    {
        // sideways to it, toward the terrace's middle
        let side = [-dz / d, dx / d];
        let middle = creature.home;
        let toward = (middle[0] - o.hum.body.x) * side[0] + (middle[2] - o.hum.body.z) * side[1];
        let s = if toward >= 0.0 { 1.0 } else { -1.0 };
        h.stick = steer(
            o,
            [o.hum.body.x + side[0] * s, o.hum.body.z + side[1] * s],
            1.0,
        );
        h.dodge = true;
        return Some(h);
    }
    if o.combat.in_pocket(now) {
        h.strike = true;
        if d > 3.5 {
            h.stick = steer(o, c, 0.6);
        }
    } else if d > 4.0 {
        h.stick = steer(o, c, 0.6);
    }
    Some(h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ending;
    use crate::testing::play;

    #[test]
    fn the_bot_plays_both_evenings_through_at_96() {
        let mut o = play();
        assert_eq!(o.clock.bpm(), 96);
        let mut seen = Vec::new();
        let mut out = Vec::new();
        let mut pending = Hands::default();
        for step in 0..15_000u64 {
            let now = step * 800;
            let h = pending.then(hands(&o, now, step));
            o.step(&h, now, &mut out);
            pending = h.held();
            if seen.last() != Some(&o.act) {
                seen.push(o.act);
            }
            if o.under.second && o.under.since > 0 && o.act == Act::Free(Here::Above) {
                break;
            }
        }
        for p in [
            Act::Opening(Opening::Inside),
            Act::Free(Here::Above),
            Act::Ending(Ending::Lie),
            Act::Ending(Ending::Song),
            Act::Free(Here::Below),
            Act::Up,
        ] {
            assert!(seen.contains(&p), "never reached {p:?}: {seen:?}");
        }
        assert!(o.spigot.flowing, "the third was found");
        assert_eq!(
            o.act,
            Act::Free(Here::Above),
            "and back up from the cave: {seen:?}"
        );
    }
}
