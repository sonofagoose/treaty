//! The opening, from the dark to the page standing: the drops before Drip hangs on, the frame
//! closing on him, and the scene's beats.

use accord_world::pulse::Clock;

use crate::{Drop, Phase, Play, RATE, Sound, ease, samples};

/// The opening's scene, as it is now.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub drops: Vec<Drop>,
    pub(crate) next_drop: u64,
    /// The page standing: 0 lying flat, 1 standing.
    pub stand: f32,
    /// Calls on the beat in a row, and the beat of the last.
    pub count: u32,
    pub(crate) last_beat: Option<u64>,
    /// "Oh, you're in." has been said.
    pub(crate) said_inside: bool,
    /// Where Hum stood as the frame began to close on Drip.
    pub(crate) close_from: [f32; 2],
    /// The caption showing, and since when.
    pub caption: Option<(String, u64)>,
}

impl Play {
    /// The drops: one to a beat, from the mouth, landing on the beat, until Drip hangs at the lip.
    pub(crate) fn drops(&mut self, now: u64, out: &mut Vec<Sound>) {
        if matches!(self.phase, Phase::Walk) {
            while self.clock.at(self.scene.next_drop) <= now + self.clock.beat() {
                let lands = self.clock.at(self.scene.next_drop);
                let one = self.scene.next_drop.is_multiple_of(4);
                self.scene.drops.push(Drop {
                    born: lands - self.clock.beat(),
                    lands,
                    one,
                });
                out.push(Sound::Drop { at: lands, one });
                self.scene.next_drop += 1;
            }
        }
        self.scene.drops.retain(|d| now < d.lands + RATE as u64 / 2);
    }

    /// As the frame closes on Drip, Hum walks the last steps to stand before him, facing him.
    pub(crate) fn close_in(&mut self, t: f32) {
        let tm = self.n.time;
        if self.phase == Phase::Close {
            let k = ease(t / tm.close.max(0.1));
            let m = self.mouth();
            let mark = [m[0], m[2] + self.n.page.before_drip];
            self.hum.body.x = self.scene.close_from[0] + (mark[0] - self.scene.close_from[0]) * k;
            self.hum.body.z = self.scene.close_from[1] + (mark[1] - self.scene.close_from[1]) * k;
            let (dx, dz) = (m[0] - self.hum.body.x, m[2] - self.hum.body.z);
            if dx * dx + dz * dz > 1e-4 {
                self.hum.body.face = libm::atan2f(dx, -dz);
            }
        }
    }

    /// The opening's beats, from the dark to the page standing.
    pub(crate) fn opening_beats(&mut self, t: f32, now: u64, out: &mut Vec<Sound>) {
        let tm = self.n.time;
        match self.phase {
            Phase::Dark if t >= tm.dark => self.go(Phase::Wake, now),
            Phase::Wake if t >= tm.wake => {
                self.clock = Clock::new(self.clock.bpm(), now + samples(tm.first_drop));
                self.scene.next_drop = 0;
                self.go(Phase::Walk, now);
            }
            Phase::Walk => {
                let m = self.mouth();
                let (dx, dz) = (self.hum.body.x - m[0], self.hum.body.z - m[2]);
                if (dx * dx + dz * dz).sqrt() < self.n.page.stop_within
                    && self.hum.body.speed < 0.5
                    && now > self.clock.at(0)
                {
                    self.done.walked = true;
                    self.go(Phase::Hang, now);
                }
            }
            Phase::Hang if t >= tm.hang => self.go(Phase::Close, now),
            Phase::Close if t >= tm.close => self.go(Phase::Hello, now),
            Phase::Hello if self.scene.caption.is_none() || t >= self.n.captions.seconds => {
                self.go(Phase::Who, now)
            }
            Phase::Who if self.scene.caption.is_none() || t >= self.n.captions.seconds => {
                self.go(Phase::AskCall, now)
            }
            Phase::Called if t >= tm.called => self.go(Phase::What, now),
            Phase::What if self.scene.caption.is_none() || t >= self.n.captions.seconds => {
                self.scene.count = 0;
                self.scene.last_beat = None;
                self.go(Phase::Bar, now);
            }
            Phase::Bar if self.scene.count >= tm.bar => self.go(Phase::AskHum, now),
            // a bar hummed together lands on its own, on the beat after it: the home chord blooms
            // held through a bar off his beat, Drip comes to him on the beat after it
            Phase::Humming
                if self
                    .voice
                    .bar_from
                    .is_some_and(|k0| now >= self.clock.at(k0 + u64::from(tm.hum_bar.max(1)))) =>
            {
                let k = self.voice.bar_from.unwrap_or(0) + u64::from(tm.hum_bar.max(1));
                let on = self.clock.at(k);
                self.join(k, on, now, out);
            }
            // the harmony first, a breath of it; then "Oh, you're in."; then the page stands
            Phase::Inside
                if t >= tm.together
                    && self.scene.caption.is_none()
                    && t < tm.together + tm.inside
                    && !self.scene.said_inside =>
            {
                self.scene.said_inside = true;
                if !self.n.captions.inside.is_empty() {
                    self.scene.caption = Some((self.n.captions.inside.clone(), now));
                }
            }
            Phase::Inside if t >= tm.together + tm.inside => {
                out.push(Sound::Room { which: 1 });
                self.drip.fall = Some(now + samples(tm.stand * 0.5));
                self.go(Phase::Rise, now);
            }
            Phase::Rise => {
                self.scene.stand = ease(t / tm.stand.max(0.1));
                if t >= tm.stand {
                    self.scene.stand = 1.0;
                    if self.drip.singing {
                        self.drip_lets_go(now, out);
                    }
                    self.go(Phase::Garden, now);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hands;
    use crate::testing::*;

    #[test]
    fn the_scene_follows_his_beats_from_waking_to_the_page_standing() {
        let mut o = play();
        let mut out = Vec::new();
        let mut now = 0u64;
        let step = |o: &mut Play, h: Hands, out: &mut Vec<Sound>, now: &mut u64| {
            o.step(&h, *now, out);
            *now += 800;
        };
        while o.phase != Phase::Walk {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        // walk up the page to the spigot and stop
        for _ in 0..600 {
            let m = o.mouth();
            let dz = m[2] - o.hum.body.z;
            let stick = if dz.abs() > 2.0 {
                [0.0, dz.signum() * 0.6]
            } else {
                [0.0, 0.0]
            };
            step(
                &mut o,
                Hands {
                    stick,
                    ..Hands::default()
                },
                &mut out,
                &mut now,
            );
            if o.phase != Phase::Walk {
                break;
            }
        }
        assert_eq!(
            o.phase,
            Phase::Hang,
            "the drops stop when Hum stops by the pipe"
        );
        assert!(
            out.iter().any(|s| matches!(s, Sound::Drop { .. })),
            "drops fell"
        );
        while o.phase != Phase::AskCall {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                call: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::Called);
        while o.phase != Phase::Bar {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        // four calls on four beats in a row
        for _ in 0..4 {
            let (k, _) = o.clock.nearest(now);
            let mut target = o.clock.at(k + 1);
            while target <= now {
                target += o.clock.beat();
            }
            while now + 800 <= target {
                step(&mut o, Hands::default(), &mut out, &mut now);
            }
            step(
                &mut o,
                Hands {
                    call: true,
                    ..Hands::default()
                },
                &mut out,
                &mut now,
            );
        }
        assert_eq!(o.phase, Phase::AskHum, "a bar of calls earns the hum");
        // half a beat off his beat: Hum hums alone, and letting go, Drip asks again
        let (k, _) = o.clock.nearest(now);
        let off = o.clock.at(k + 1) + o.clock.beat() / 2;
        while now + 800 <= off {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                hum_down: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::Humming, "off the beat, Hum hums alone");
        assert!(!o.drip.singing);
        step(
            &mut o,
            Hands {
                hum_up: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::AskHum);
        // in on his beat
        let (k, _) = o.clock.nearest(now);
        let mut on = o.clock.at(k + 1);
        while on <= now {
            on += o.clock.beat();
        }
        while now + 800 <= on {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                hum_down: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        // it came in on his beat: Drip sings with him at once, and they are in
        assert_eq!(o.phase, Phase::Inside, "in on Drip's beat, they are in");
        assert!(o.drip.singing);
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Chord { chord: Some(_), .. }))
        );
        // letting go after, Drip holds the fifth and sings them in, and lets go as the page stands
        step(
            &mut o,
            Hands {
                hum_up: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert!(o.drip.singing, "Drip sings them in");
        while o.phase != Phase::Garden {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        assert!(
            !o.drip.singing
                && matches!(
                    out.iter().rev().find(|s| matches!(s, Sound::Drip { .. })),
                    Some(Sound::Drip { on: false, .. })
                )
        );
        assert_eq!(o.scene.stand, 1.0);
        assert!(out.iter().any(|s| matches!(s, Sound::Room { .. })));
    }
}
