//! Hum's call and hum: a call rings whenever he is awake; a hum is judged where it comes in, as a
//! singer's entrance is; a bar of calls on Drip's beat earns the hum.

use sonido_theory::{Degree, Key};

use crate::{ANSWERS, Hands, Phase, Play, RATE, Sound, samples};

impl Play {
    /// This step's presses: the call, then the hum's let-go and press in the order they came.
    pub(crate) fn take_hands(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        // the hands: a call rings whenever Hum is awake; a hum is his own
        if self.phase != Phase::Dark && hands.call {
            self.done.calls += 1;
            if !hands.sounded {
                out.push(Sound::Call {
                    at: now,
                    root: self.call_root(),
                });
            }
            self.rings
                .push((now, [self.body.x, self.body.y, self.body.z]));
            if self.phase == Phase::Garden {
                if !self.second {
                    self.yesterday.calls.push((now, [self.body.x, self.body.z]));
                }
                let mut answers = Vec::new();
                self.harmony
                    .answer(now, self.body.x, self.body.z, RATE, ANSWERS, &mut answers);
                out.extend(answers.into_iter().map(Sound::Strike));
            }
            match self.phase {
                Phase::AskCall => self.go(Phase::Called, now),
                Phase::Bar => self.count_call(hands.call_at.unwrap_or(now)),
                _ => {}
            }
        }
        // the hum: a press and a let-go in one step are taken in the order they came, which what R2
        // is doing now tells: still held, it was a let-go and a fresh press
        let regrasp = hands.hum_down && hands.hum_up && hands.hum_held;
        if regrasp {
            self.hum_let_go(hands, now, out);
        }
        if self.phase != Phase::Dark && hands.hum_down {
            self.hum_press(hands, now, out);
        }
        if hands.hum_up && !regrasp {
            self.hum_let_go(hands, now, out);
        }
        if self.phase == Phase::Bar
            && let Some(b) = self.last_beat
        {
            let next = self.clock.at(b + 1) + samples(self.window());
            if now > next {
                self.count = 0;
                self.last_beat = None;
            }
        }
    }

    /// R2 went down: Hum hums, and the hum is judged where it came in, as a singer's entrance is.
    pub(crate) fn hum_press(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        self.done.hums += 1;
        if self.phase == Phase::Cave {
            self.done.hummed_under = true;
        }
        if !hands.sounded {
            out.push(Sound::Hum { at: now, on: true });
        }
        self.humming = true;
        self.hum_since = now;
        let press = hands.hum_at.unwrap_or(now);
        let (k, off) = self.clock.nearest(press);
        let after = self.clock.at_or_after(press);
        if self.phase == Phase::AskHum {
            if self.clock.started(press) && off <= self.window() {
                // in on his beat: Drip sings with him at once, and they are in
                self.join(k, press, now, out);
            } else {
                // off his beat Hum hums alone, and Drip keeps his beat for him; held through a bar,
                // Drip comes to him anyway, so that nobody is left outside
                self.hum_bar_from = Some(after);
                self.go(Phase::Humming, now);
            }
        } else if self.phase == Phase::Garden && self.at_last_stroke() {
            // at the pipe's last rung, coming in on a drop brings Drip in a fifth above
            if self.clock.started(press) && off <= self.window() {
                self.drip_joins(k, press, out);
            } else {
                self.hum_bar_from = Some(after);
            }
        }
    }

    /// R2 came up: Hum stops humming, and Drip with him, except while he sings them in at the
    /// opening's end, where he holds the fifth until the page has stood.
    pub(crate) fn hum_let_go(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        if self.humming {
            if !hands.sounded {
                out.push(Sound::Hum { at: now, on: false });
            }
            self.humming = false;
        }
        if self.drip_singing && !matches!(self.phase, Phase::Inside | Phase::Rise) {
            self.drip_lets_go(now, out);
        }
        self.hum_bar_from = None;
        if self.phase == Phase::Humming {
            // let go before Drip came in: he waits to be asked again
            self.go(Phase::AskHum, now);
        }
    }

    /// Hum came in on Drip's beat `k` at `at` (or held long enough that Drip came to him): Drip
    /// sings with him from there, his accent makes that beat the one, the home chord rings on the
    /// beat if Hum came in just before it and with him if just after, and they are in.
    pub(crate) fn join(&mut self, k: u64, at: u64, now: u64, out: &mut Vec<Sound>) {
        self.drip_joins(k, at, out);
        let home = Key::C.chord(Degree::Tonic);
        self.harmony.cell = sonido_theory::Cell::major(0);
        out.push(Sound::Chord {
            at: self.clock.at(k).max(at),
            chord: Some(home),
        });
        self.go(Phase::Inside, now);
    }

    /// The bar Hum is making, for the light: how many of its beats are done, of how many. The bar
    /// of calls on Drip's beat, and the bar hummed with him.
    #[must_use]
    pub fn marks(&self) -> Option<(u32, u32)> {
        let tm = self.n.time;
        match self.phase {
            Phase::Bar => Some((self.count.min(tm.bar), tm.bar)),
            _ => None,
        }
    }

    pub(crate) fn count_call(&mut self, now: u64) {
        let (k, off) = self.clock.nearest(now);
        if off > self.window() || self.last_beat == Some(k) {
            return;
        }
        self.count = if self.last_beat.is_some_and(|b| b + 1 == k) {
            self.count + 1
        } else {
            1
        };
        if self.count == 1 {
            self.clock.set_one(k);
        }
        self.last_beat = Some(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use accord_world::pulse::Clock;

    #[test]
    fn a_hum_already_sounding_at_the_last_rung_brings_drip_in_after_a_bar() {
        let mut o = at_the_last_stroke();
        o.humming = true;
        let mut out = Vec::new();
        let mut now = 20 * o.clock.beat();
        while !o.drip_singing {
            now += 800;
            o.step(
                &Hands {
                    hum_held: true,
                    ..Hands::default()
                },
                now,
                &mut out,
            );
            assert!(
                now < 30 * o.clock.beat(),
                "Drip never came to a hum held at the pipe"
            );
        }
    }

    #[test]
    fn drip_sings_only_the_cadence_and_lets_go_with_the_water() {
        // in on a drop at the last rung: Drip joins
        let mut o = at_the_last_stroke();
        let mut out = Vec::new();
        let beat = 20 * o.clock.beat();
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        assert!(o.drip_singing, "in on a drop, Drip joins");
        // turned under to A minor while he sings: he lets go rather than rub
        o.step(
            &Hands {
                under: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 900,
            &mut out,
        );
        assert!(
            !o.drip_singing && drip_off(&out),
            "off the cadence, Drip lets go"
        );
        // the stroke done: lean, in on a drop, home; the water comes and Drip lets go a beat later
        let mut o = at_the_last_stroke();
        let mut out = Vec::new();
        o.step(
            &Hands {
                sharp: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.clock.beat() + 100,
            &mut out,
        );
        assert!(o.drip_singing);
        o.step(
            &Hands {
                flat: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.clock.beat() + 900,
            &mut out,
        );
        assert!(o.spigot.flowing, "leaned, Drip in, home: the water");
        assert!(!o.drip_singing && drip_off(&out), "and Drip lets go");
    }

    #[test]
    fn a_tap_on_his_beat_still_sings_them_in_and_a_regrasp_keeps_the_hum() {
        let mut o = play();
        o.phase = Phase::AskHum;
        o.clock = Clock::new(o.clock.bpm(), 0);
        let mut out = Vec::new();
        let beat = 12 * o.clock.beat();
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Inside);
        // let go at once: Drip holds the fifth through the moment
        out.clear();
        o.step(
            &Hands {
                hum_up: true,
                ..Hands::default()
            },
            beat + 900,
            &mut out,
        );
        assert!(
            o.drip_singing && !drip_off(&out),
            "Drip sings them in even after a tap"
        );
        // a let-go and a fresh press in one step, R2 held after: still humming
        let mut o = play();
        o.phase = Phase::AskHum;
        o.clock = Clock::new(o.clock.bpm(), 0);
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.clock.beat() / 2,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Humming);
        o.step(
            &Hands {
                hum_up: true,
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.clock.beat() + 100,
            &mut out,
        );
        assert!(o.humming, "let go and pressed again: humming");
        assert_eq!(
            o.phase,
            Phase::Inside,
            "and the fresh press, on the beat, is in"
        );
    }

    #[test]
    fn a_hum_held_off_the_beat_is_joined_by_drip_after_a_bar() {
        let mut o = play();
        o.phase = Phase::AskHum;
        o.clock = Clock::new(o.clock.bpm(), 0);
        let mut out = Vec::new();
        // pressed half a beat off, and held
        let mut now = 10 * o.clock.beat() + o.clock.beat() / 2;
        o.step(
            &Hands {
                hum_down: true,
                ..Hands::default()
            },
            now,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Humming);
        while o.phase == Phase::Humming {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
            assert!(now < 20 * o.clock.beat(), "Drip never came");
        }
        assert_eq!(o.phase, Phase::Inside);
        assert!(o.drip_singing);
        // and the press is judged when it was made: a press a hair before the step took it, on the
        // beat, is in
        let mut o = play();
        o.phase = Phase::AskHum;
        o.clock = Clock::new(o.clock.bpm(), 0);
        let beat = 12 * o.clock.beat();
        o.step(
            &Hands {
                hum_down: true,
                hum_at: Some(beat + 200),
                ..Hands::default()
            },
            beat + o.clock.beat() / 3,
            &mut out,
        );
        assert_eq!(
            o.phase,
            Phase::Inside,
            "judged at the press, not at the step"
        );
    }

    #[test]
    fn a_call_a_little_off_drips_beat_still_counts_and_the_marks_show_it() {
        let mut o = play();
        o.phase = Phase::Bar;
        o.clock = Clock::new(o.clock.bpm(), 0);
        let late = (o.window() * 0.75 * RATE as f32) as u64;
        let mut out = Vec::new();
        for k in 1..=4u64 {
            // a little after each beat, as a person's thumb comes
            let at = k * o.clock.beat() + late;
            o.step(
                &Hands {
                    call: true,
                    ..Hands::default()
                },
                at,
                &mut out,
            );
            if k < 4 {
                assert_eq!(o.marks(), Some((k as u32, o.n.time.bar)), "beat {k}");
            }
        }
        assert_eq!(o.count, 4);
    }
}
