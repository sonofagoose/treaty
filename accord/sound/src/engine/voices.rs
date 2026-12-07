//! The voices the engine plays: the room every sound rings in, the two sung voices, the chord's
//! pads, and the held tones.

use super::*;

/// A room: damped feedback combs into allpasses, a channel each (the page toy's room, on Sonido's
/// comb and allpass). Built on the main thread, because its delay lines take memory.
pub struct Room {
    pub(super) combs: [[CombFilter; MOST_COMBS]; 2],
    pub(super) passes: [[AllpassFilter; MOST_PASSES]; 2],
    pub(super) frame: RoomFrame,
}

impl Room {
    pub(super) fn new(shape: &RoomShape) -> Room {
        let frame = shape.frame();
        let comb = |k: usize, extra: usize| {
            let len = if k < frame.n_combs {
                frame.combs[k] + extra
            } else {
                1
            };
            CombFilter::new(len)
        };
        let pass = |k: usize, extra: usize| {
            let len = if k < frame.n_passes {
                frame.passes[k] + extra
            } else {
                1
            };
            AllpassFilter::new(len)
        };
        let mut room = Room {
            combs: [
                std::array::from_fn(|k| comb(k, 0)),
                std::array::from_fn(|k| comb(k, frame.comb_spread)),
            ],
            passes: [
                std::array::from_fn(|k| pass(k, 0)),
                std::array::from_fn(|k| pass(k, frame.pass_spread)),
            ],
            frame,
        };
        room.tune(shape);
        room
    }

    /// New feedback and damping, in place.
    pub(super) fn tune(&mut self, shape: &RoomShape) {
        for ch in &mut self.combs {
            for c in ch.iter_mut() {
                c.set_feedback(shape.feedback);
                c.set_damp(shape.damping);
            }
        }
        for ch in &mut self.passes {
            for a in ch.iter_mut() {
                a.set_feedback(shape.pass_feedback);
            }
        }
    }

    #[inline]
    pub(super) fn process(&mut self, x: f32) -> (f32, f32) {
        if self.frame.kind != RoomKind::Combs || self.frame.n_combs == 0 {
            return (0.0, 0.0);
        }
        let mut out = [0.0f32; 2];
        let scale = 1.0 / self.frame.n_combs as f32;
        for (ch, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            for c in &mut self.combs[ch][..self.frame.n_combs] {
                y += c.process(x);
            }
            y *= scale;
            for a in &mut self.passes[ch][..self.frame.n_passes] {
                y = a.process(y);
            }
            *o = y;
        }
        (out[0], out[1])
    }
}

/// A sung voice: pulses at its note through a few resonances on Sonido's modal bank (Gameguy's
/// voice, carried as the designer measured it, equal to four digits).
pub(super) struct Sung {
    pub(super) bank: ModalBank<1>,
    pub(super) phase: f32,
    pub(super) step: f32,
    pub(super) level: f32,
    pub(super) target: f32,
    pub(super) noise: u32,
    pub(super) carry: f32,
    pub(super) source: u32,
    pub(super) vowel: usize,
}

impl Sung {
    pub(super) fn new(rate: f32, seed: u32, vowel: usize) -> Sung {
        Sung {
            bank: ModalBank::new(rate),
            phase: 0.0,
            step: 0.0,
            level: 0.0,
            target: 0.0,
            noise: seed,
            carry: 0.0,
            source: 0,
            vowel,
        }
    }

    /// The resonances of its vowel, for the speaker or for headphones: r = exp(-pi width / rate),
    /// and Gameguy's input gain level (1 - r) as the bank's gain sin(w).
    pub(super) fn tune(&mut self, shape: &VoiceShape, speaker: bool, rate: f32) {
        let vowel = &shape.vowels[self.vowel.min(3)];
        let mut modes = [(0.0f32, 0.0f32, 0.0f32); 4];
        for (k, f) in vowel.formants[..vowel.len].iter().enumerate() {
            let level = if speaker { f.speaker } else { f.level };
            let r = libm::expf(-core::f32::consts::PI * f.width / rate);
            let w = core::f32::consts::TAU * f.hz / rate;
            modes[k] = (
                f.hz,
                level * (1.0 - r) / libm::sinf(w),
                6.907_755 / (core::f32::consts::PI * f.width),
            );
        }
        self.bank.set_partials(&modes[..vowel.len]);
    }

    #[inline]
    pub(super) fn next(&mut self, shape: &VoiceShape) -> f32 {
        self.level += (self.target - self.level) * shape.ease;
        if self.level < 1e-6 && self.target == 0.0 {
            return self.bank.process(0.0) * shape.out;
        }
        let mut x = self.carry;
        self.carry = 0.0;
        if self.step > 0.0 {
            self.phase += self.step;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                if shape.split {
                    let d = self.phase / self.step;
                    x += d;
                    self.carry = 1.0 - d;
                } else {
                    x += 1.0;
                }
            }
        }
        let n = struck::noise(&mut self.noise);
        self.bank.process((x + n * shape.breath) * self.level) * shape.out
    }
}

/// A voice of the chord held under: a PolyBLEP saw and a triangle at the same exact pitch, through
/// a lowpass that opens bright when the note begins and settles (Sonido's JUNO WARM, made exact).
pub(super) struct Pad {
    pub(super) saw: Oscillator,
    pub(super) tri: Oscillator,
    pub(super) svf: StateVariableFilter,
    pub(super) amp: AdsrEnvelope,
    pub(super) bloom: AdsrEnvelope,
    pub(super) note: Option<Note>,
    pub(super) f0: f32,
    pub(super) gain: f32,
    pub(super) pan: f32,
    pub(super) count: u32,
}

impl Pad {
    pub(super) fn new(rate: f32) -> Pad {
        let mut saw = Oscillator::new(rate);
        saw.set_waveform(OscillatorWaveform::Saw);
        let mut tri = Oscillator::new(rate);
        tri.set_waveform(OscillatorWaveform::Triangle);
        let mut svf = StateVariableFilter::new(rate);
        svf.set_output_type(SvfOutput::Lowpass);
        Pad {
            saw,
            tri,
            svf,
            amp: AdsrEnvelope::new(rate),
            bloom: AdsrEnvelope::new(rate),
            note: None,
            f0: 0.0,
            gain: 0.0,
            pan: 0.0,
            count: 0,
        }
    }

    pub(super) fn start(
        &mut self,
        note: Note,
        f0: f32,
        gain: f32,
        pan: f32,
        release_ms: f32,
        shape: &ChordShape,
    ) {
        self.note = Some(note);
        self.f0 = f0;
        self.gain = gain;
        self.pan = pan;
        self.saw.reset();
        self.tri.reset();
        self.saw.set_frequency(f0);
        self.tri.set_frequency(f0);
        self.svf.set_resonance(shape.resonance);
        self.amp.reset();
        self.amp.set_attack_ms(shape.attack_ms);
        self.amp.set_decay_ms(shape.decay_ms);
        self.amp.set_sustain(shape.sustain);
        self.amp.set_release_ms(release_ms);
        self.amp.gate_on();
        self.bloom.reset();
        self.bloom.set_attack_ms(2.0);
        self.bloom.set_decay_ms(shape.bloom_ms);
        self.bloom.set_sustain(0.0);
        self.bloom.set_release_ms(shape.bloom_ms);
        self.bloom.gate_on();
        self.count = 0;
    }

    pub(super) fn held(&self) -> bool {
        self.amp.is_active() && self.amp.state() != EnvelopeState::Release
    }

    #[inline]
    pub(super) fn next(&mut self, shape: &ChordShape) -> f32 {
        if !self.amp.is_active() {
            return 0.0;
        }
        let bloom = self.bloom.advance();
        if self.count.is_multiple_of(16) {
            let cut = (self.f0 * (shape.track + shape.bloom * bloom))
                .max(shape.cutoff_floor_hz)
                .min(16_000.0);
            self.svf.set_cutoff(cut);
        }
        self.count = self.count.wrapping_add(1);
        let x = self.saw.advance() * shape.saw + self.tri.advance() * shape.triangle;
        self.svf.process(x) * self.amp.advance() * self.gain
    }
}

/// A held tone: its partials as phases turning at their own steps, its level easing to its target
/// (Gameguy's held tones, carried), so that it can change note without a click.
#[derive(Clone, Copy)]
pub(super) struct HeldTone {
    pub(super) phase: [f32; crate::palette::MOST_PARTIALS],
    pub(super) step: [f32; crate::palette::MOST_PARTIALS],
    pub(super) gain: [f32; crate::palette::MOST_PARTIALS],
    pub(super) n: usize,
    pub(super) level: f32,
    pub(super) target: f32,
    pub(super) source: u32,
}

impl HeldTone {
    pub(super) const SILENT: HeldTone = HeldTone {
        phase: [0.0; crate::palette::MOST_PARTIALS],
        step: [0.0; crate::palette::MOST_PARTIALS],
        gain: [0.0; crate::palette::MOST_PARTIALS],
        n: 0,
        level: 0.0,
        target: 0.0,
        source: 0,
    };

    pub(super) fn sounding(&self) -> bool {
        self.target > 0.0 || self.level > 1e-5
    }
}
