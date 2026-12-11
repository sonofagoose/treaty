//! The bot: a scripted player that plays both evenings through, for headless runs, for the tests,
//! and for measuring on the handheld with no one at the buttons. In the Garden it wins each
//! landmark as a player might (`landmark`), meeting each creature as its kind asks (`fight`), then
//! goes to the spigot and follows the water.

mod fight;
mod landmark;
mod way;

use accord_world::RATE;

use crate::{Act, Hands, Here, Opening, Play};
use way::steer;

/// Where the page stands Hum, by the spigot.
const BY_THE_SPIGOT: [f32; 2] = [0.0, -4.0];

/// Plays the opening through, as the world's test does: walks up to the pipe, answers Drip, calls
/// a bar on the beat, hums a bar with Drip, then walks the Garden. For headless runs and
/// measurements on the handheld with no one at the buttons.
pub fn hands(o: &Play, now: u64, step: u64) -> Hands {
    let mut h = Hands::default();
    let beat_near = |o: &Play| way::on_beat(o, now);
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
        Act::Free(Here::Above) if !o.spigot.flowing => h = landmark::garden(o, now),
        Act::Free(Here::Above) => {
            // the water comes: let the hum go; turn the view round to the water with the right
            // stick, then walk to the pool
            h.hum_up = o.voice.humming;
            let since = now.saturating_sub(o.spigot.flowing_since) as f32 / RATE as f32;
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
        for step in 0..60_000u64 {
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
