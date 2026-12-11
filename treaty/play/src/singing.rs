//! Hum's call and hum: a call rings whenever he is awake; a hum is judged where it comes in, as a
//! singer's entrance is; a bar of calls on Drip's beat earns the hum.

use accord_world::harmony::Call;

use crate::{ANSWERS, Act, Hands, Here, Opening, Play, Sound, samples, secs};

/// Hum's call and hum, as they are now.
#[derive(Clone, Debug, Default)]
pub struct Singing {
    /// He is humming.
    pub humming: bool,
    /// The first beat of the bar Hum and Drip are humming together.
    pub(crate) bar_from: Option<u64>,
    /// Calls and landings, for their rings of light: when, where Hum stood, and how strong.
    pub rings: Vec<(u64, [f32; 3], f32)>,
    /// The hum held free in a place, swelling.
    pub swell: Option<crate::swell::Swell>,
}

impl Play {
    /// This step's presses: the call, then the hum's let-go and press in the order they came.
    pub(crate) fn take_hands(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        // the hands: a call rings whenever Hum is awake; a hum is his own
        if self.act != Act::Opening(Opening::Dark) && hands.call {
            self.done.calls += 1;
            if !hands.sounded {
                out.push(Sound::Call {
                    at: now,
                    root: self.call_root(),
                });
            }
            // on Drip's tick the call blooms: its ring wider and brighter, the things answering whole
            let strength = if self.on_tick(hands.call_at.unwrap_or(now)) {
                self.drip.n.bloom.call
            } else {
                1.0
            };
            self.voice.rings.push((
                now,
                [self.hum.body.x, self.hum.body.y, self.hum.body.z],
                strength,
            ));
            if self.free() {
                if self.in_garden() && !self.under.second {
                    self.under
                        .yesterday
                        .calls
                        .push((now, [self.hum.body.x, self.hum.body.z]));
                }
                let mut answers = Vec::new();
                let call = Call {
                    at: now,
                    from: [self.hum.body.x, self.hum.body.z],
                    source: ANSWERS,
                    strength,
                };
                let things = if self.in_cave() {
                    &mut self.below.things
                } else {
                    &mut self.garden.things
                };
                things.answer(&self.harmony, call, &mut answers);
                out.extend(answers.into_iter().map(Sound::Strike));
            }
            match self.act {
                Act::Opening(Opening::AskCall) => self.go(Act::Opening(Opening::Called), now),
                Act::Opening(Opening::Bar) => self.count_call(hands.call_at.unwrap_or(now)),
                _ => {}
            }
        }
        // the hum: a press and a let-go in one step are taken in the order they came, which what R2
        // is doing now tells: still held, it was a let-go and a fresh press
        let regrasp = hands.hum_down && hands.hum_up && hands.hum_held;
        if regrasp {
            self.hum_let_go(hands, now, out);
        }
        if self.act != Act::Opening(Opening::Dark) && hands.hum_down {
            self.hum_press(hands, now, out);
        }
        if hands.hum_up && !regrasp {
            self.hum_let_go(hands, now, out);
        }
        // a beat of the bar missed, and the bar begins again; unless it has been asked for so long
        // that any four calls earn the hum
        if self.act == Act::Opening(Opening::Bar)
            && !self.bar_free(now)
            && let Some(b) = self.scene.last_beat
        {
            let next = self.clock.at(b + 1) + samples(self.bar_window(now));
            if now > next {
                self.scene.count = 0;
                self.scene.last_beat = None;
            }
        }
    }

    /// How many bars the bar of calls has been asked for.
    fn bar_waited(&self, now: u64) -> f32 {
        if self.act != Act::Opening(Opening::Bar) {
            return 0.0;
        }
        secs(now.saturating_sub(self.since)) / (4.0 * self.clock.beat_s()).max(0.01)
    }

    /// How much help the bar of calls is giving, 0 to 1: none until it has been asked for
    /// `bar_widen_after` bars, all of it by `bar_free_after`. Timing amplifies and never blocks.
    #[must_use]
    pub fn bar_help(&self, now: u64) -> f32 {
        let tm = self.n.time;
        let over = (tm.bar_free_after - tm.bar_widen_after).max(0.1);
        ((self.bar_waited(now) - tm.bar_widen_after) / over).clamp(0.0, 1.0)
    }

    /// How near a beat a call counts in the bar, in seconds: Drip's window, widening with the help
    /// to half a beat, where every call counts for the beat nearest it.
    fn bar_window(&self, now: u64) -> f32 {
        let w = self.window();
        let half = self.clock.beat_s() * 0.5;
        w + (half - w).max(0.0) * self.bar_help(now)
    }

    /// Whether the bar has been asked for so long that four calls on any four beats earn the hum.
    fn bar_free(&self, now: u64) -> bool {
        self.bar_waited(now) >= self.n.time.bar_free_after
    }

    /// R2 went down: Hum hums, and the hum is judged where it came in, as a singer's entrance is.
    pub(crate) fn hum_press(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        self.done.hums += 1;
        if self.act == Act::Free(Here::Below) {
            self.done.hummed_under = true;
        }
        if !hands.sounded {
            out.push(Sound::Hum { at: now, on: true });
        }
        self.voice.humming = true;
        let press = hands.hum_at.unwrap_or(now);
        if self.free() {
            self.swell_begins(press, out);
        }
        let (k, off) = self.clock.nearest(press);
        let after = self.clock.at_or_after(press);
        if self.act == Act::Opening(Opening::AskHum) {
            if self.clock.started(press) && off <= self.window() {
                // in on his beat: Drip sings with him at once, and they are in
                self.join(k, press, now, out);
            } else {
                // off his beat Hum hums alone, and Drip keeps his beat for him; held through a bar,
                // Drip comes to him anyway, so that nobody is left outside
                self.voice.bar_from = Some(after);
                self.go(Act::Opening(Opening::Humming), now);
            }
        }
    }

    /// R2 came up: Hum stops humming, and Drip with him, except while he sings them in at the
    /// opening's end, where he holds the fifth until the page has stood.
    pub(crate) fn hum_let_go(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        if self.voice.humming {
            if !hands.sounded {
                out.push(Sound::Hum { at: now, on: false });
            }
            self.voice.humming = false;
        }
        if self.drip.singing
            && !matches!(
                self.act,
                Act::Opening(Opening::Inside) | Act::Opening(Opening::Rise)
            )
        {
            self.drip_lets_go(now, out);
        }
        self.voice.bar_from = None;
        if self.free() {
            self.swell_ends(hands.hum_up_at.unwrap_or(now), out);
        }
        if self.act == Act::Opening(Opening::Humming) {
            // let go before Drip came in: he waits to be asked again
            self.go(Act::Opening(Opening::AskHum), now);
        }
    }

    /// Hum came in on Drip's beat `k` at `at` (or held long enough that Drip came to him): Drip
    /// sings with him from there, his accent makes that beat the one, the home chord rings on the
    /// beat if Hum came in just before it and with him if just after, and they are in.
    pub(crate) fn join(&mut self, k: u64, at: u64, now: u64, out: &mut Vec<Sound>) {
        self.drip_joins(k, at, out);
        self.harmony.cell = self.harmony.home.cell();
        let home = self.harmony.chord();
        out.push(Sound::Chord {
            at: self.clock.at(k).max(at),
            chord: Some(home),
        });
        self.done.sung_in = true;
        self.go(Act::Opening(Opening::Inside), now);
    }

    /// The bar Hum is making, for the light: how many of its beats are done, of how many. The bar
    /// of calls on Drip's beat, and the bar hummed with him.
    #[must_use]
    pub fn marks(&self) -> Option<(u32, u32)> {
        let tm = self.n.time;
        match self.act {
            Act::Opening(Opening::Bar) => Some((self.scene.count.min(tm.bar), tm.bar)),
            _ => None,
        }
    }

    pub(crate) fn count_call(&mut self, now: u64) {
        let (k, off) = self.clock.nearest(now);
        if off > self.bar_window(now) || self.scene.last_beat == Some(k) {
            return;
        }
        self.scene.count = if self.scene.last_beat.is_some_and(|b| b + 1 == k) || self.bar_free(now)
        {
            self.scene.count + 1
        } else {
            1
        };
        if self.scene.count == 1 {
            self.clock.set_one(k);
        }
        self.scene.last_beat = Some(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;
    use crate::testing::*;
    use accord_world::pulse::Clock;

    #[test]
    fn singing_into_the_garden_drip_lets_go_rather_than_rub() {
        // humming still as the page stood, Drip with him: turned under to A minor, he lets go
        let mut o = play();
        o.act = Act::Free(Here::Above);
        o.scene.stand = 1.0;
        o.clock = Clock::new(o.clock.bpm(), 0);
        o.voice.humming = true;
        o.drip.singing = true;
        let mut out = Vec::new();
        o.step(
            &Hands {
                under: true,
                hum_held: true,
                ..Hands::default()
            },
            20 * o.clock.beat() + 900,
            &mut out,
        );
        assert!(
            !o.drip.singing && drip_off(&out),
            "off home and the lean, Drip lets go"
        );
    }

    #[test]
    fn a_tap_on_his_beat_still_sings_them_in_and_a_regrasp_keeps_the_hum() {
        let mut o = play();
        o.act = Act::Opening(Opening::AskHum);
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
        assert_eq!(o.act, Act::Opening(Opening::Inside));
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
            o.drip.singing && !drip_off(&out),
            "Drip sings them in even after a tap"
        );
        // a let-go and a fresh press in one step, R2 held after: still humming
        let mut o = play();
        o.act = Act::Opening(Opening::AskHum);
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
        assert_eq!(o.act, Act::Opening(Opening::Humming));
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
        assert!(o.voice.humming, "let go and pressed again: humming");
        assert_eq!(
            o.act,
            Act::Opening(Opening::Inside),
            "and the fresh press, on the beat, is in"
        );
    }

    #[test]
    fn a_hum_held_off_the_beat_is_joined_by_drip_after_a_bar() {
        let mut o = play();
        o.act = Act::Opening(Opening::AskHum);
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
        assert_eq!(o.act, Act::Opening(Opening::Humming));
        while o.act == Act::Opening(Opening::Humming) {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
            assert!(now < 20 * o.clock.beat(), "Drip never came");
        }
        assert_eq!(o.act, Act::Opening(Opening::Inside));
        assert!(o.drip.singing);
        // and the press is judged when it was made: a press a hair before the step took it, on the
        // beat, is in
        let mut o = play();
        o.act = Act::Opening(Opening::AskHum);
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
            o.act,
            Act::Opening(Opening::Inside),
            "judged at the press, not at the step"
        );
    }

    #[test]
    fn a_call_a_little_off_drips_beat_still_counts_and_the_marks_show_it() {
        let mut o = play();
        o.act = Act::Opening(Opening::Bar);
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
        assert_eq!(o.scene.count, 4);
    }

    /// The bar of calls, asked from sample 0, with a call every `every` beats from `first` beats in:
    /// the bars gone when it is earned, if it is within `most` bars.
    fn bars_to_earn(first: f32, every: f32, most: u32) -> Option<f32> {
        let mut o = play();
        o.act = Act::Opening(Opening::Bar);
        o.clock = Clock::new(o.clock.bpm(), 0);
        let beat = o.clock.beat() as f32;
        let mut out = Vec::new();
        let mut next = first * beat;
        let mut now = 0u64;
        while now < u64::from(most) * 4 * o.clock.beat() {
            let call = now as f32 >= next;
            if call {
                next += every * beat;
            }
            o.step(
                &Hands {
                    call,
                    ..Hands::default()
                },
                now,
                &mut out,
            );
            if o.act == Act::Opening(Opening::AskHum) {
                return Some(now as f32 / (4.0 * beat));
            }
            now += 800;
        }
        None
    }

    #[test]
    fn a_player_never_on_the_beat_still_earns_the_hum() {
        // half a beat off every beat, as far from Drip's tick as a call can be: let through once
        // the window has widened to half a beat
        let off = bars_to_earn(0.5, 1.0, 12).expect("off the beat, never let through");
        assert!(off > 2.0 && off <= 8.0, "{off} bars");
        // slower than the beat, one call every two beats and off it: never four beats in a row,
        // so let through once any four calls will do
        let slow = bars_to_earn(0.5, 2.0, 12).expect("slower than the beat, never let through");
        assert!(slow > 6.0 && slow <= 9.0, "{slow} bars");
        // on the beat it is earned in its own bar, with no help
        let on = bars_to_earn(1.0, 1.0, 12).expect("on the beat");
        assert!(on <= 1.5, "{on} bars");
    }
}
