//! The beat: a tempo map on the count of samples. A beat's sample is worked out from one anchor (a
//! sample where the beat's position is known) and the samples a beat lasts, so that the tempo can
//! change without a jolt: changing it moves the anchor to the moment it changes, and the beats go
//! on from there. At 96 a minute a beat is exactly 30,000 samples.
//!
//! The tempo is free: it never comes from pitch. Its numbers are `content/pulse.toml`.

use serde::Deserialize;

use crate::RATE;
use crate::content::Content;

/// The pulse's numbers.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct PulseNumbers {
    /// The tempo a game starts at, beats a minute.
    pub default_bpm: u32,
    /// The slowest and fastest a tempo may be.
    pub min_bpm: u32,
    pub max_bpm: u32,
    /// How near a beat a press is on it: this part of a beat, but never less than the floor nor more
    /// than the ceiling, in seconds.
    pub window_beat_frac: f32,
    pub window_floor_s: f32,
    pub window_ceil_s: f32,
    /// A count-in: so many taps (R2 let go within half the shortest beat allowed), their gaps
    /// each within this part of their mean (Morgan, 2026-12-06: "after 4 taps it sets Drip's
    /// tempo").
    pub count_taps: u32,
    pub count_even: f32,
}

impl PulseNumbers {
    pub fn from_content(c: &Content) -> Result<PulseNumbers, String> {
        let n: PulseNumbers = c.file("pulse.toml")?;
        if n.min_bpm == 0 || n.min_bpm > n.max_bpm {
            return Err(format!(
                "pulse.toml: min_bpm {} and max_bpm {} make no range",
                n.min_bpm, n.max_bpm
            ));
        }
        if !(2..=8).contains(&n.count_taps) {
            return Err(format!(
                "pulse.toml: count_taps {} is not from 2 to 8",
                n.count_taps
            ));
        }
        if !(n.min_bpm..=n.max_bpm).contains(&n.default_bpm) {
            return Err(format!(
                "pulse.toml: default_bpm {} is outside {}..={}",
                n.default_bpm, n.min_bpm, n.max_bpm
            ));
        }
        Ok(n)
    }
}

/// The beat, as a tempo map.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// A sample where the beat's position is known exactly, and that position (beats since beat 0).
    anchor_sample: u64,
    anchor_beat: f64,
    /// Samples a beat.
    beat_samples: f64,
    bpm: u32,
    /// Which beat of every four is the one.
    bar_one: u64,
}

impl Clock {
    /// A clock at `bpm` beats a minute whose beat 0 is the sample `zero`.
    #[must_use]
    pub fn new(bpm: u32, zero: u64) -> Clock {
        Clock {
            anchor_sample: zero,
            anchor_beat: 0.0,
            beat_samples: samples_a_beat(bpm),
            bpm: bpm.max(1),
            bar_one: 0,
        }
    }

    /// Beats a minute.
    #[must_use]
    pub fn bpm(&self) -> u32 {
        self.bpm
    }

    /// Samples a beat lasts now.
    #[must_use]
    pub fn beat(&self) -> u64 {
        self.beat_samples.round() as u64
    }

    /// Seconds a beat lasts now.
    #[must_use]
    pub fn beat_s(&self) -> f32 {
        (self.beat_samples / f64::from(RATE)) as f32
    }

    /// Beats since beat 0 at the sample `t`: negative before it.
    #[must_use]
    pub fn position(&self, t: u64) -> f64 {
        self.anchor_beat + (t as f64 - self.anchor_sample as f64) / self.beat_samples
    }

    /// The sample of beat `k`.
    #[must_use]
    pub fn at(&self, k: u64) -> u64 {
        let s = self.anchor_sample as f64 + (k as f64 - self.anchor_beat) * self.beat_samples;
        s.round().max(0.0) as u64
    }

    /// Whether beat 0 has come by the sample `t`.
    #[must_use]
    pub fn started(&self, t: u64) -> bool {
        t >= self.at(0)
    }

    /// The beat the sample `t` is in: 0 before beat 0.
    #[must_use]
    pub fn index(&self, t: u64) -> u64 {
        self.position(t).floor().max(0.0) as u64
    }

    /// The beat after the one the sample `t` is in: beat 1 before beat 0 has come.
    #[must_use]
    pub fn next(&self, t: u64) -> u64 {
        self.index(t) + 1
    }

    /// The first beat at or after the sample `t`.
    #[must_use]
    pub fn at_or_after(&self, t: u64) -> u64 {
        self.position(t).ceil().max(0.0) as u64
    }

    /// The beat nearest the sample `t`, and how far from it in seconds.
    #[must_use]
    pub fn nearest(&self, t: u64) -> (u64, f32) {
        let k = (self.position(t) + 0.5).floor().max(0.0) as u64;
        (k, self.at(k).abs_diff(t) as f32 / RATE as f32)
    }

    /// How far into its beat the sample `t` is, 0 to 1; 0 before beat 0.
    #[must_use]
    pub fn part(&self, t: u64) -> f32 {
        let p = self.position(t);
        if p < 0.0 { 0.0 } else { p.fract() as f32 }
    }

    /// How far into its bar the sample `t` is: 0 at the one, to 1; 0 before beat 0.
    #[must_use]
    pub fn bar_part(&self, t: u64) -> f32 {
        let p = self.position(t);
        if p < 0.0 {
            return 0.0;
        }
        ((p - (self.bar_one % 4) as f64).rem_euclid(4.0) / 4.0) as f32
    }

    /// Whether beat `k` is the one of the bar.
    #[must_use]
    pub fn is_one(&self, k: u64) -> bool {
        (k + 4 - self.bar_one % 4).is_multiple_of(4)
    }

    /// Where beat `k` falls in the bar: 1 for the one, to 4.
    #[must_use]
    pub fn in_bar(&self, k: u64) -> u64 {
        (k + 4 - self.bar_one % 4) % 4 + 1
    }

    /// Makes beat `k` the one of the bar.
    pub fn set_one(&mut self, k: u64) {
        self.bar_one = k % 4;
    }

    /// A count-in: from `now` on, `bpm` beats a minute, with a beat at the sample `t` (after `now`)
    /// that is the one. That beat is numbered past every beat begun by `now`, so that none comes
    /// twice; it is returned.
    pub fn count_in(&mut self, now: u64, t: u64, bpm: u32) -> u64 {
        let k = (self.position(now).floor() + 2.0).max(1.0) as u64;
        self.anchor_sample = t;
        self.anchor_beat = k as f64;
        self.beat_samples = samples_a_beat(bpm);
        self.bpm = bpm.max(1);
        self.set_one(k);
        k
    }

    /// From the sample `t` on, `bpm` beats a minute: the beat's place at `t` is kept, so nothing
    /// jumps.
    pub fn retime(&mut self, t: u64, bpm: u32) {
        self.anchor_beat = self.position(t);
        self.anchor_sample = t;
        self.beat_samples = samples_a_beat(bpm);
        self.bpm = bpm.max(1);
    }

    /// How near a beat a press is on it, in seconds, at this tempo.
    #[must_use]
    pub fn window_s(&self, n: &PulseNumbers) -> f32 {
        (self.beat_s() * n.window_beat_frac).clamp(n.window_floor_s, n.window_ceil_s)
    }
}

/// How the sound feels: how deep into the pocket's warmth (0 bright, 1 warm and muffled), and how
/// many seconds it takes to get most of the way there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioFeel {
    pub depth: f32,
    pub slew_s: f32,
    /// What is struck rings this many times as long: 1 at its own speed, more as time thickens.
    pub stretch: f32,
}

/// How time moves now: the world's things against the beat, and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeFeel {
    pub world_scale: f32,
    pub audio: AudioFeel,
}

impl TimeFeel {
    /// Time as it is: everything at its own speed, the sound bright.
    #[must_use]
    pub fn still() -> TimeFeel {
        TimeFeel {
            world_scale: 1.0,
            audio: AudioFeel {
                depth: 0.0,
                slew_s: 0.1,
                stretch: 1.0,
            },
        }
    }
}

fn samples_a_beat(bpm: u32) -> f64 {
    f64::from(RATE) * 60.0 / f64::from(bpm.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers() -> PulseNumbers {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        PulseNumbers::from_content(&Content::load(dir).unwrap()).unwrap()
    }

    #[test]
    fn at_96_a_beat_is_30000_samples_and_at_nearest_and_part_agree() {
        let n = numbers();
        assert_eq!(n.default_bpm, 96);
        let c = Clock::new(96, 1_000);
        assert_eq!(c.beat(), 30_000);
        assert_eq!(c.at(0), 1_000);
        assert_eq!(c.at(7), 1_000 + 7 * 30_000);
        assert!((c.beat_s() - 0.625).abs() < 1e-6);
        for k in [0u64, 1, 5, 400] {
            let t = c.at(k);
            assert_eq!(c.index(t), k);
            assert_eq!(c.nearest(t), (k, 0.0));
            assert_eq!(c.nearest(t + 14_000).0, k, "under half a beat after");
            assert_eq!(c.nearest(t + 16_000).0, k + 1, "over half a beat after");
            assert!((c.part(t + 7_500) - 0.25).abs() < 1e-6);
            assert_eq!(c.at_or_after(t), k);
            assert_eq!(c.next(t + 29_999), k + 1);
            assert_eq!(c.at_or_after(t + 1), k + 1);
        }
        // before beat 0
        assert!(!c.started(999));
        assert_eq!(c.index(0), 0);
        assert_eq!(c.part(0), 0.0);
        assert_eq!(c.nearest(0), (0, 1_000.0 / RATE as f32));
        // the window at 96: 0.28 of a beat, 0.175 s, inside its floor and ceiling
        assert!((c.window_s(&n) - 0.175).abs() < 1e-6);
    }

    #[test]
    fn retiming_keeps_the_beats_place_and_goes_on_at_the_new_tempo() {
        let mut c = Clock::new(96, 0);
        // a third of the way into beat 10, the tempo becomes 120 (24,000 samples a beat)
        let t = c.at(10) + 10_000;
        let before = c.position(t);
        c.retime(t, 120);
        assert!((c.position(t) - before).abs() < 1e-9, "nothing jumps");
        assert_eq!(c.beat(), 24_000);
        assert_eq!(
            c.at(11),
            t + 16_000,
            "two thirds of a beat at the new tempo"
        );
        assert_eq!(c.at(12), t + 40_000);
        assert_eq!(c.index(t), 10);
        // and the one stays where it was
        c.set_one(2);
        assert!(c.is_one(2) && c.is_one(6) && !c.is_one(4));
    }

    #[test]
    fn a_count_in_puts_the_one_where_the_next_tap_would_land_and_no_beat_comes_twice() {
        // late in beat 10 at 96 and early in it, counted in at 80 (36,000 samples a beat) and at
        // 150 (19,200), the next tap a little after now
        for (into, bpm, ahead) in [
            (29_000u64, 80u32, 30_000u64),
            (1_000, 80, 30_000),
            (29_000, 150, 15_000),
            (15_000, 150, 19_000),
        ] {
            let mut c = Clock::new(96, 0);
            let now = c.at(10) + into;
            let before = c.position(now);
            let t = now + ahead;
            let k = c.count_in(now, t, bpm);
            assert_eq!(c.at(k), t, "the counted beat where the next tap would land");
            assert!(c.is_one(k), "and it is the one");
            assert_eq!(c.bpm(), bpm);
            assert_eq!(c.at(k + 1) - t, c.beat(), "then on at the counted tempo");
            assert!(
                c.position(now) >= before.floor(),
                "{into} into beat 10 at {bpm}: no beat begun comes again ({} from {before})",
                c.position(now)
            );
            assert!(k > c.index(now), "the one still to come");
        }
    }

    #[test]
    fn the_window_keeps_to_its_floor_and_ceiling() {
        let n = numbers();
        let slow = Clock::new(n.min_bpm, 0);
        let fast = Clock::new(n.max_bpm, 0);
        assert!((slow.window_s(&n) - n.window_ceil_s).abs() < 1e-6);
        assert!((fast.window_s(&n) - n.window_floor_s).abs() < 1e-6);
        // never wide enough that two beats' windows meet
        assert!(2.0 * fast.window_s(&n) < fast.beat_s());
    }
}
