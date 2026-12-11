//! The governor on answers in the play (`accord_world::mix`): each step every sound is heard, in
//! the order it sounds, and each thing's answer is judged against what rings: whole, quieter, or
//! left as light only (its light is the thing's own, and stays).

use accord_world::mix::Stream;
use sonido_theory::{Note, Voicing};

use crate::{ANSWERS, Play, Sound};

/// How loud the chord held under, a call and a held tone are to the governor, as a strike's gain:
/// a guess at their level in the mix (Claude's), for the bench to tell.
const BED: f32 = 0.04;

/// A note's hertz in equal temperament over C4 at 261.6256 Hz, as the sound tunes it.
fn hz(n: Note) -> f32 {
    (261.625_6 * libm::exp2(n.equal_cents() / 1200.0)) as f32
}

/// When a sound sounds, if it has a time.
fn at_of(s: &Sound) -> u64 {
    match s {
        Sound::Call { at, .. }
        | Sound::Hum { at, .. }
        | Sound::Drip { at, .. }
        | Sound::Drop { at, .. }
        | Sound::Theme { at, .. }
        | Sound::Chord { at, .. }
        | Sound::Pipe { at, .. }
        | Sound::DripTick { at, .. }
        | Sound::Held { at, .. }
        | Sound::Band { at, .. } => *at,
        Sound::Strike(s) => s.at,
        Sound::Room(_) | Sound::Open { .. } | Sound::Feel(_) => 0,
    }
}

impl Play {
    /// Governs the sounds of this step, `out[from..]`.
    pub(crate) fn govern(&mut self, out: &mut Vec<Sound>, from: usize) {
        let mut order: Vec<usize> = (from..out.len()).collect();
        order.sort_by_key(|&i| at_of(&out[i]));
        let mut gone = Vec::new();
        for i in order {
            match &mut out[i] {
                Sound::Strike(s) => {
                    let stream = if s.source >= ANSWERS {
                        Stream::Answer
                    } else {
                        Stream::Kept
                    };
                    let ring = if s.ring > 0.0 { s.ring } else { 0.8 };
                    let k = self.mix.admit(stream, hz(s.note), s.gain, ring, s.at);
                    if k <= 0.0 {
                        gone.push(i);
                    } else {
                        s.gain *= k;
                    }
                }
                Sound::Chord { at, chord: Some(c) } => {
                    let voicing = if self.harmony.third {
                        Voicing::TRIAD
                    } else {
                        Voicing::OPEN_FIFTH
                    };
                    for &n in c.plain(voicing).notes() {
                        self.mix.admit(Stream::Kept, hz(n), BED, 3.0, *at);
                    }
                }
                Sound::Call { at, root } => {
                    self.mix.admit(Stream::Kept, hz(*root), BED, 1.0, *at);
                }
                Sound::Held { at, note, gain, .. } if *gain > 0.0 => {
                    self.mix.admit(Stream::Kept, hz(*note), *gain, 2.0, *at);
                }
                Sound::DripTick {
                    at, pitch: Some(p), ..
                } => {
                    self.mix.admit(Stream::Kept, hz(*p), BED, 0.2, *at);
                }
                // the band is never thinned, and an answer is judged against it; its part's
                // register is the sound's, so it is heard here at the chord's own
                Sound::Band {
                    at,
                    note,
                    velocity,
                    hold,
                    ..
                } => {
                    self.mix
                        .admit(Stream::Kept, hz(*note), BED * *velocity, *hold, *at);
                }
                _ => {}
            }
        }
        gone.sort_unstable();
        for i in gone.into_iter().rev() {
            out.remove(i);
        }
    }
}
