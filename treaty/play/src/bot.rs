//! The bot: a scripted player that plays both evenings through, for headless runs, for the tests,
//! and for measuring on the handheld with no one at the buttons.

use accord_world::RATE;

use crate::{Hands, Phase, Play};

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
    match o.phase {
        Phase::Walk => {
            let m = o.mouth();
            let dz = m[2] - o.body.z;
            if dz.abs() > 3.0 {
                h.stick = [0.0, dz.signum() * 0.55];
            }
        }
        Phase::AskCall if (now - o.since) > RATE as u64 => h.call = true,
        Phase::Bar => h.call = beat_near(o) && (now - o.since) > RATE as u64 / 2,
        Phase::AskHum if (now - o.since) > RATE as u64 / 2 => h.hum_down = beat_near(o),
        Phase::Inside if (now - o.since) as f32 / RATE as f32 > 1.0 && o.humming => h.hum_up = true,
        Phase::Garden if o.second => {
            // the second evening: walk into the well and go under; once back up, walk out of the pool
            let p = o.pool();
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            let (c, sn) = (o.follow.look[0].cos(), o.follow.look[0].sin());
            let toward = [(c * dx + sn * dz) / l, (-sn * dx + c * dz) / l];
            let since = now.saturating_sub(o.since) as f32 / RATE as f32;
            if o.cave_since == 0 {
                if since < 2.5 {
                } else if l > o.cave.well_radius * 0.5 {
                    h.stick = [toward[0] * 0.45, toward[1] * 0.45];
                } else {
                    h.under = true;
                }
            } else if l < o.evening.pool_radius + 4.0 && since > 1.5 {
                h.stick = [-toward[0] * 0.5, -toward[1] * 0.5];
            }
        }
        Phase::Garden => {
            // work the pipe on the beat: amens (lift, then home on a beat) up its ladder, then the
            // last stroke: lean, hum, step home, let go on the one; then follow the water
            let (k, _) = o.clock.nearest(now);
            let on = beat_near(o);
            let s = &o.spigot;
            let cell = o.harmony.cell;
            let c = sonido_theory::Cell::major(0);
            let fsub = sonido_theory::Cell::major(11);
            let g = sonido_theory::Cell::major(1);
            if s.flowing {
                // let the hum go once the water comes; turn the view round to the water with the
                // right stick, then walk to the pool
                h.hum_up = o.humming;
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
                    let p = o.pool();
                    let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
                    let l = (dx * dx + dz * dz).sqrt().max(0.001);
                    let (c, sn) = (o.follow.look[0].cos(), o.follow.look[0].sin());
                    h.stick = [(c * dx + sn * dz) / l * 0.6, (-sn * dx + c * dz) / l * 0.6];
                    h.call = step.is_multiple_of(180);
                }
            } else if s.rung + 1 < s.n.ladder.len() {
                if on && cell == c && k % 2 == 0 {
                    h.flat = true;
                } else if on && cell == fsub && k % 2 == 1 {
                    h.sharp = true;
                }
            } else if !o.humming {
                if on && cell == c && k % 4 == 1 {
                    h.sharp = true;
                } else if cell == g && on {
                    // come in on a drop, and Drip sings with him
                    h.hum_down = true;
                } else if cell == fsub && on {
                    h.sharp = true;
                }
            } else if cell == g {
                if on && k % 4 == 3 {
                    h.flat = true;
                }
            } else if cell == c && on && k % 4 == 0 {
                h.hum_up = true;
            }
        }
        Phase::Cave => {
            // walk to the first pool and watch yesterday in it, hum the third, call, then go back up
            let since = now.saturating_sub(o.cave_since) as f32 / RATE as f32;
            let p = o.cave.pools.first().copied().unwrap_or([0.0, -8.0]);
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            let (c, sn) = (o.follow.look[0].cos(), o.follow.look[0].sin());
            if since > 17.0 {
                h.over = true;
            } else if since > 1.5 && l > o.cave.pool_radius + 1.0 {
                h.stick = [(c * dx + sn * dz) / l * 0.4, (-sn * dx + c * dz) / l * 0.4];
            } else if !o.humming && (6.0..11.0).contains(&since) {
                h.hum_down = true;
            } else if o.humming && since >= 11.0 {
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
            if seen.last() != Some(&o.phase) {
                seen.push(o.phase);
            }
            if o.second && o.cave_since > 0 && o.phase == Phase::Garden {
                break;
            }
        }
        for p in [
            Phase::Inside,
            Phase::Garden,
            Phase::Lie,
            Phase::Song,
            Phase::Cave,
            Phase::Ascend,
        ] {
            assert!(seen.contains(&p), "never reached {p:?}: {seen:?}");
        }
        assert!(o.spigot.flowing, "the third was found");
        assert_eq!(
            o.phase,
            Phase::Garden,
            "and back up from the cave: {seen:?}"
        );
    }
}
