//! The band: a part for each of its voices, each one of Sonido's synths (`MultiSynth`, four voices)
//! playing a factory patch. A note is stamped like every other sound and let go here after its
//! hold. A part with nothing sounding is not rendered. Everything is made on the main thread; the
//! sound thread only strikes, lets go, loads a patch (which asks for no memory: Sonido's own test)
//! and renders. A synth starts on the vocal wavetable, the one bank any factory patch uses, so no
//! patch loaded here rebuilds a table on the sound thread.

use sonido_synth::{FACTORY_PATCHES, MultiSynth};
use sonido_theory::Note;

use super::CHUNK;
use crate::message::BandNote;
use crate::palette::{BandShape, PARTS};

/// Notes a part holds at once, waiting to be let go.
const HELD: usize = 8;

/// A note's MIDI number in twelve-tone equal temperament, C4 60: the one place a band note becomes
/// a number. Sonido's synth tunes MIDI to A4 at 440 Hz, which is the palette's own tuning while its
/// C4 is 261.63 Hz.
pub(crate) fn midi_of(note: Note) -> i32 {
    60 + libm::round(note.equal_cents() / 100.0) as i32
}

struct Part {
    synth: Box<MultiSynth<4>>,
    patch: usize,
    /// Notes sounding, and the sample each is let go on; 0: a free place.
    held: [(u8, u64); HELD],
    source: u32,
    level: f32,
}

pub(super) struct Band {
    parts: [Part; PARTS],
    left: [f32; CHUNK],
    right: [f32; CHUNK],
}

impl Band {
    pub(super) fn new(rate: f32, shape: &BandShape) -> Band {
        Band {
            parts: std::array::from_fn(|k| {
                let mut synth: Box<MultiSynth<4>> = Box::new(MultiSynth::new(rate));
                let patch = shape.parts[k].patch.min(FACTORY_PATCHES.len() - 1);
                synth.load_patch(FACTORY_PATCHES[patch]);
                Part {
                    synth,
                    patch,
                    held: [(0, 0); HELD],
                    source: 0,
                    level: 0.0,
                }
            }),
            left: [0.0; CHUNK],
            right: [0.0; CHUNK],
        }
    }

    /// New numbers: a part whose patch changed loads it, letting go of what it held.
    pub(super) fn tune(&mut self, shape: &BandShape) {
        for (p, s) in self.parts.iter_mut().zip(&shape.parts) {
            let patch = s.patch.min(FACTORY_PATCHES.len() - 1);
            if patch != p.patch {
                p.synth.load_patch(FACTORY_PATCHES[patch]);
                p.patch = patch;
            }
        }
    }

    /// Strikes a note now, to be let go `hold` seconds on.
    pub(super) fn strike(&mut self, b: &BandNote, shape: &BandShape, speaker: bool, rate: f32) {
        let k = usize::from(b.part);
        if k >= shape.n {
            return;
        }
        let mut midi = midi_of(b.note) + 12 * i32::from(shape.parts[k].octave);
        if speaker && midi < i32::from(shape.speaker_lowest) {
            midi += 12;
        }
        let midi = midi.clamp(0, 127) as u8;
        let velocity = (b.velocity.clamp(0.0, 1.0) * 127.0).round().max(1.0) as u8;
        let p = &mut self.parts[k];
        let off = b.at + (b.hold.max(0.01) * rate) as u64;
        // the same note again takes its place; else a free one; else the one let go soonest
        let at = p
            .held
            .iter()
            .position(|&(n, t)| t != 0 && n == midi)
            .or_else(|| p.held.iter().position(|&(_, t)| t == 0))
            .unwrap_or_else(|| {
                let mut soonest = 0;
                for (i, h) in p.held.iter().enumerate() {
                    if h.1 < p.held[soonest].1 {
                        soonest = i;
                    }
                }
                p.synth.note_off(p.held[soonest].0);
                soonest
            });
        p.synth.note_on(midi, velocity);
        p.held[at] = (midi, off.max(1));
        p.source = b.source;
    }

    /// Renders `n` samples from `now` into `dry` (stereo) and `send` (what goes to the room), adding
    /// to what is there: each part at its gain, and the notes due let go first.
    pub(super) fn render(
        &mut self,
        now: u64,
        n: usize,
        shape: &BandShape,
        dry: &mut [[f32; CHUNK]; 2],
        send: &mut [f32; CHUNK],
    ) {
        for (k, p) in self.parts.iter_mut().enumerate().take(shape.n) {
            for h in &mut p.held {
                if h.1 != 0 && h.1 <= now {
                    p.synth.note_off(h.0);
                    *h = (0, 0);
                }
            }
            if p.synth.active_voice_count() == 0 {
                p.level = 0.0;
                continue;
            }
            let s = shape.parts[k];
            p.synth
                .process_block(&mut self.left[..n], &mut self.right[..n]);
            let mut peak = 0.0f32;
            for i in 0..n {
                let (l, r) = (self.left[i] * s.gain, self.right[i] * s.gain);
                dry[0][i] += l;
                dry[1][i] += r;
                send[i] += (l + r) * 0.5 * s.send;
                peak = peak.max(l.abs()).max(r.abs());
            }
            p.level = peak.max(p.level * 0.9);
        }
    }

    /// Each part's source and level, for the light.
    pub(super) fn levels(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        self.parts.iter().map(|p| (p.source, p.level))
    }
}

#[cfg(test)]
mod tests {
    use super::midi_of;
    use crate::message::BandNote;
    use sonido_theory::Note;

    #[test]
    fn a_band_note_is_heard_and_a_part_not_in_the_file_is_not() {
        let palette = crate::palette::tests::palette();
        let loudest = |part: u8| {
            let (mut control, mut voice) = crate::engine(48_000, palette.clone());
            control.send(
                BandNote {
                    at: 0,
                    part,
                    note: Note::C,
                    velocity: 0.8,
                    hold: 0.3,
                    source: 1,
                }
                .into(),
            );
            let mut out = [0.0f32; 256];
            let mut peak = 0.0f32;
            for k in 0..100u64 {
                voice.render(&mut out, k * 128);
                peak = out.iter().fold(peak, |p, s| p.max(s.abs()));
            }
            peak
        };
        for part in 0..palette.band.n as u8 {
            assert!(loudest(part) > 0.001, "part {part} is silent");
        }
        assert_eq!(loudest(9), 0.0, "no part 9");
    }

    #[test]
    fn a_note_is_its_midi_number_c4_sixty() {
        assert_eq!(midi_of(Note::C), 60);
        assert_eq!(midi_of(Note::C.up(Note::OCTAVE)), 72);
        assert_eq!(midi_of(Note::C.up(Note::FIFTH)), 67, "G4");
        let a5 = Note::C.up(Note::FIFTH).up(Note::FIFTH).up(Note::FIFTH);
        assert_eq!(midi_of(a5), 81, "three fifths over C4: A5");
        let f3 = Note::C.down(Note::FIFTH);
        assert_eq!(midi_of(f3), 53, "F3, a fifth down");
    }
}
