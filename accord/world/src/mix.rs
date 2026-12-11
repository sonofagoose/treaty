//! The governor on answers (Gameguy's `game/src/law/mix.zig`). On one small speaker too many
//! things answering at once fuse into mud. What rings is kept as a short table of tones, each dying
//! away as it rings; an answer is judged against them by Sethares' roughness over the first three
//! partials of each, and at most so many answers sound in a sixtieth of a second. Over the budget
//! an answer is made quieter; over twice the budget, or past the most, it is left as light only.
//! Hum's own sounds, Drip, the ground and the band are never thinned: they are what answers are
//! judged against. Its numbers are `content/mix.toml`.

use serde::Deserialize;

use crate::content::Content;
use crate::{RATE, STEP};

/// What a sound is to the governor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    /// Hum's own, Drip's, the ground's, the band's: heard, never thinned.
    Kept,
    /// A thing answering: judged.
    Answer,
}

/// The governor's numbers.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// At most this many answers sound in one sixtieth of a second.
    pub most: u8,
    /// The roughness an answer may add, as a part of the line halfway between a whole tone and a
    /// half step at 440 Hz; over it an answer is quieter by `duck` for each budget it is over, to
    /// no less than `least`; over twice it, light only.
    pub budget: f32,
    pub duck: f32,
    pub least: f32,
    /// Loudnesses are judged against the loudest ringing, or this if that is quieter.
    pub floor: f32,
}

/// A tone ringing: its hertz, how loud it began, the sample it began on, and the seconds it takes
/// to die to a tenth.
#[derive(Clone, Copy, Debug, Default)]
struct Tone {
    hz: f32,
    amp: f32,
    at: u64,
    ring: f32,
}

impl Tone {
    /// How loud it is at the sample `t`: nothing before it begins.
    fn at(&self, t: u64) -> f32 {
        if t < self.at || self.amp <= 0.0 {
            return 0.0;
        }
        let s = (t - self.at) as f32 / RATE as f32;
        self.amp * libm::expf(-2.3 * s / self.ring.max(0.08))
    }
}

/// The tones a mix keeps.
const TONES: usize = 24;

/// What rings, and how many answers each recent sixtieth of a second has let sound.
#[derive(Clone, Debug)]
pub struct Mix {
    pub n: Numbers,
    tones: [Tone; TONES],
    steps: [(u64, u8); 64],
}

/// Sethares' roughness of two partials (1993), the curve the ears tool hears by.
#[must_use]
pub fn pair_roughness(f1: f32, a1: f32, f2: f32, a2: f32) -> f32 {
    if a1 <= 0.0 || a2 <= 0.0 || f1 <= 1.0 || f2 <= 1.0 {
        return 0.0;
    }
    let s = 0.24 / (0.0207 * f1.min(f2) + 18.96);
    let df = (f2 - f1).abs();
    a1 * a2 * (libm::expf(-3.5 * s * df) - libm::expf(-5.75 * s * df))
}

/// The line between smooth and rough: halfway between a whole tone (9/8) and a half step (16/15)
/// over 440 Hz, as Gameguy drew it.
#[must_use]
pub fn rough_line() -> f32 {
    let whole = pair_roughness(440.0, 1.0, 440.0 * 9.0 / 8.0, 1.0);
    let half = pair_roughness(440.0, 1.0, 440.0 * 16.0 / 15.0, 1.0);
    0.5 * (whole + half)
}

/// The partials judged: the note, its octave and its twelfth, at these parts of its loudness.
const PARTIALS: [(f32, f32); 3] = [(1.0, 1.0), (2.0, 0.45), (3.0, 0.25)];

impl Mix {
    /// The governor from `content/mix.toml`, nothing ringing.
    pub fn from_content(c: &Content) -> Result<Mix, String> {
        Ok(Mix {
            n: c.file("mix.toml")?,
            tones: [Tone::default(); TONES],
            steps: [(u64::MAX, 0); 64],
        })
    }

    /// New numbers while the game runs; what rings rings on.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(m) = Mix::from_content(c) {
            self.n = m.n;
        }
    }

    /// A sound of `stream` at `hz`, `amp` loud, ringing `ring` seconds, beginning on the sample
    /// `at`: how loud it may be, as a part of itself (1 whole, 0 light only). What sounds is kept,
    /// to judge what comes after it.
    pub fn admit(&mut self, stream: Stream, hz: f32, amp: f32, ring: f32, at: u64) -> f32 {
        if amp <= 0.0 || hz < 16.0 {
            return 1.0;
        }
        if stream == Stream::Kept {
            self.keep(hz, amp, ring, at);
            return 1.0;
        }
        let step = at / u64::from(STEP);
        let slot = (step % self.steps.len() as u64) as usize;
        if self.steps[slot].0 != step {
            self.steps[slot] = (step, 0);
        }
        if self.steps[slot].1 >= self.n.most {
            return 0.0;
        }
        let budget = rough_line() * self.n.budget;
        let r = self.roughness(hz, amp, at);
        if r > 2.0 * budget {
            return 0.0;
        }
        self.steps[slot].1 += 1;
        let scale = if r > budget {
            (1.0 - self.n.duck * (r - budget) / budget).clamp(self.n.least, 1.0)
        } else {
            1.0
        };
        self.keep(hz, amp * scale, ring, at);
        scale
    }

    /// How rough a tone at `hz`, `amp` loud, would be against what rings at the sample `at`.
    fn roughness(&self, hz: f32, amp: f32, at: u64) -> f32 {
        let peak = self
            .tones
            .iter()
            .map(|t| t.at(at))
            .fold(amp, f32::max)
            .max(self.n.floor);
        let a = amp / peak;
        let mut sum = 0.0;
        for t in &self.tones {
            let b = t.at(at) / peak;
            if b <= 0.0 {
                continue;
            }
            for (m, ma) in PARTIALS {
                for (n, na) in PARTIALS {
                    sum += pair_roughness(hz * m, a * ma, t.hz * n, b * na);
                }
            }
        }
        sum
    }

    /// Keeps a tone: with one of nearly its pitch, the louder; else in a free place, or the place
    /// of the quietest.
    fn keep(&mut self, hz: f32, amp: f32, ring: f32, at: u64) {
        let tone = Tone { hz, amp, at, ring };
        if let Some(t) = self
            .tones
            .iter_mut()
            .find(|t| t.at(at) > 0.0 && (t.hz - hz).abs() < hz * 0.01)
        {
            if amp >= t.at(at) {
                *t = tone;
            }
            return;
        }
        let quietest = (0..TONES)
            .min_by(|&a, &b| self.tones[a].at(at).total_cmp(&self.tones[b].at(at)))
            .unwrap_or(0);
        self.tones[quietest] = tone;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix() -> Mix {
        Mix {
            n: Numbers {
                most: 8,
                budget: 1.15,
                duck: 0.65,
                least: 0.35,
                floor: 0.008,
            },
            tones: [Tone::default(); TONES],
            steps: [(u64::MAX, 0); 64],
        }
    }

    #[test]
    fn a_half_step_is_rough_and_a_whole_tone_and_a_fifth_are_not() {
        let line = rough_line();
        assert!(pair_roughness(440.0, 1.0, 440.0 * 16.0 / 15.0, 1.0) > line);
        assert!(pair_roughness(440.0, 1.0, 440.0 * 9.0 / 8.0, 1.0) < line);
        assert!(pair_roughness(440.0, 1.0, 440.0 * 3.0 / 2.0, 1.0) < 0.1 * line);
    }

    #[test]
    fn over_a_ringing_fifth_its_octaves_answer_whole_and_a_half_step_is_held_back() {
        let mut m = mix();
        let c4 = 261.63;
        assert_eq!(m.admit(Stream::Kept, c4, 0.06, 1.5, 0), 1.0);
        assert_eq!(m.admit(Stream::Kept, c4 * 1.5, 0.05, 1.5, 0), 1.0);
        assert_eq!(m.admit(Stream::Answer, c4 * 2.0, 0.03, 0.8, 0), 1.0);
        assert_eq!(m.admit(Stream::Answer, c4 * 3.0, 0.03, 0.8, 0), 1.0);
        // D-flat over C, as loud as the bed
        let clash = m.admit(Stream::Answer, c4 * 16.0 / 15.0, 0.06, 1.0, 0);
        assert!(clash < 1.0, "{clash}");
        // and once the bed has died away, it would sound whole
        let later = 10 * RATE as u64;
        assert_eq!(
            m.admit(Stream::Answer, c4 * 16.0 / 15.0, 0.06, 1.0, later),
            1.0
        );
    }

    #[test]
    fn at_most_eight_answers_sound_in_a_sixtieth_of_a_second() {
        let mut m = mix();
        let sounded = (0..16)
            .filter(|&k| {
                let hz = 261.63 * if k % 2 == 0 { 2.0 } else { 4.0 };
                m.admit(Stream::Answer, hz, 0.03, 0.6, 0) > 0.0
            })
            .count();
        assert_eq!(sounded, 8);
        // the next sixtieth lets more through
        assert!(m.admit(Stream::Answer, 523.26, 0.03, 0.6, u64::from(STEP)) > 0.0);
    }
}
