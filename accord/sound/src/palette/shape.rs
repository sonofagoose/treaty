//! The palette as the sound thread reads it: fixed-size shapes made from the file.

use super::*;

/// Which pitch a partial is: a ratio of 2, 3, 5 and 7 over the note, or a body's own mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pitch {
    Ratio(Note),
    Mult(f32),
}

/// One partial as the file gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Partial {
    pub pitch: Pitch,
    /// Its ratio in a minor place, if it changes there.
    pub minor: Option<Note>,
    pub gain: f32,
    /// 0 always; 5 once the third is found; 7 once the seventh is.
    pub opens: u8,
    /// Its own time to fall 60 dB, or 0 for the instrument's ring rule.
    pub ring: f32,
}

impl Partial {
    pub(super) const NONE: Partial = Partial {
        pitch: Pitch::Mult(0.0),
        minor: None,
        gain: 0.0,
        opens: 0,
        ring: 0.0,
    };

    /// Its multiple of the note, as this place tunes it.
    pub fn mult(&self, minor: bool) -> f32 {
        let pitch = match (minor, self.minor, self.pitch) {
            (true, Some(m), _) => Pitch::Ratio(m),
            _ => self.pitch,
        };
        match pitch {
            Pitch::Ratio(n) => n.ratio() as f32,
            Pitch::Mult(m) => m,
        }
    }

    /// Whether it sounds, by what is open.
    pub fn sounds(&self, open: Open) -> bool {
        match self.opens {
            5 => open.third,
            7 => open.seventh,
            _ => true,
        }
    }
}

/// A fixed list of partials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Partials {
    pub list: [Partial; MOST_PARTIALS],
    pub len: usize,
}

impl Partials {
    pub fn iter(&self) -> impl Iterator<Item = &Partial> {
        self.list[..self.len].iter()
    }
}

/// What strikes a bank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Exciter {
    /// Sonido's mallet, with its hardness.
    Mallet(f32),
    /// Noise fading to nothing over so many samples.
    Burst(u32),
    /// Noise under a raised cosine so many samples long.
    Breath(u32),
}

/// A struck instrument: what strikes it, how hard, how its partials ring, and the partials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Instrument {
    pub exciter: Exciter,
    /// The strike per unit of event gain.
    pub level: f32,
    pub tilt: f32,
    /// The ring when an event gives none.
    pub ring: f32,
    pub partials: Partials,
}

/// The call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CallPatch {
    pub instrument: Instrument,
    /// The bottom of its window over the day's note.
    pub fold: Note,
    pub voices: usize,
}

/// The drop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropPatch {
    pub instrument: Instrument,
    pub note: Note,
    pub one: Note,
    pub gain: f32,
    pub one_gain: f32,
    pub rise_from: f32,
    pub rise_ms: f32,
}

/// One resonance of a vowel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Formant {
    pub hz: f32,
    pub width: f32,
    pub level: f32,
    pub speaker: f32,
}

/// A vowel: its resonances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vowel {
    pub formants: [Formant; MOST_FORMANTS],
    pub len: usize,
}

/// The sung voices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceShape {
    pub ease: f32,
    pub breath: f32,
    pub out: f32,
    /// Each pulse shared between two samples.
    pub split: bool,
    pub difference: f32,
    pub settle: f32,
    /// mm, oh, ah and oo.
    pub vowels: [Vowel; 4],
    /// The vowel each of the four voices sings.
    pub sings: [usize; 4],
    pub hum_note: Note,
    pub second_note: Note,
}

/// The chord held under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChordShape {
    /// Close in the window over a ground; or else the root's own overtones.
    pub close: bool,
    pub window: Note,
    pub ground: Note,
    pub gain: f32,
    pub root: f32,
    pub fifth: f32,
    pub third: f32,
    pub ground_gain: f32,
    pub saw: f32,
    pub triangle: f32,
    pub track: f32,
    pub bloom: f32,
    pub bloom_ms: f32,
    pub cutoff_floor_hz: f32,
    pub resonance: f32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sustain: f32,
    pub release_ms: f32,
    pub ground_release_ms: f32,
    pub voices: usize,
}

/// The held tones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToneShape {
    pub slots: usize,
    pub ease: f32,
    pub plain: Partials,
    pub stopped: Partials,
    pub open: Partials,
}

/// The speaker's floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Floor {
    pub floor_hz: f32,
    pub to_octave: f32,
    pub to_twelfth: f32,
    pub cut_hz: f32,
    pub pipe_lift: f32,
    pub pipe_lift_gain: f32,
}

/// The pocket's warmth: how low the bed's cutoff goes, its resonance, how much of that Drip's
/// ticks take, and how much of the strikes stays dry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PocketShape {
    pub cutoff_hz: f32,
    pub resonance: f32,
    pub beat_warmth: f32,
    pub strike_bypass: f32,
}

/// The limit at the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limit {
    /// Gameguy's soft knee; or else Sonido's true-peak limiter.
    pub soft: bool,
    pub knee: f32,
    pub ceiling_db: f32,
    pub release_ms: f32,
}

/// How a room is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoomKind {
    /// Damped combs into allpasses, Sonido's.
    Combs,
    /// Sonido's harmonic habitat.
    Habitat,
}

/// A room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoomShape {
    pub kind: RoomKind,
    pub combs: [u32; MOST_COMBS],
    pub n_combs: usize,
    pub comb_spread: u32,
    pub size: f32,
    pub feedback: f32,
    pub damping: f32,
    pub passes: [u32; MOST_PASSES],
    pub n_passes: usize,
    pub pass_spread: u32,
    pub pass_feedback: f32,
    pub decay: f32,
    pub predelay_ms: f32,
    pub width: f32,
    /// The habitat's six resonances on the output, 0 to 1.
    pub colour: f32,
    pub mode: u8,
    pub mode_warm: u8,
    pub centre: Note,
    pub wet: f32,
    /// By [`Stream`] number.
    pub sends: [f32; STREAMS],
    /// The band's, beside each part's own.
    pub send_band: f32,
}

/// How a room is built: when this changes, a new room has to be made, off the sound thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RoomFrame {
    pub kind: RoomKind,
    /// The left combs' lengths in samples; the right's are `spread` longer.
    pub combs: [usize; MOST_COMBS],
    pub n_combs: usize,
    pub comb_spread: usize,
    pub passes: [usize; MOST_PASSES],
    pub n_passes: usize,
    pub pass_spread: usize,
}

impl RoomShape {
    /// How it is built.
    pub fn frame(&self) -> RoomFrame {
        let mut frame = RoomFrame {
            kind: self.kind,
            combs: [0; MOST_COMBS],
            n_combs: 0,
            comb_spread: 0,
            passes: [0; MOST_PASSES],
            n_passes: 0,
            pass_spread: 0,
        };
        if self.kind == RoomKind::Combs {
            frame.n_combs = self.n_combs;
            for k in 0..self.n_combs {
                frame.combs[k] = ((self.combs[k] as f32 * self.size) as usize).max(1);
            }
            frame.comb_spread = self.comb_spread as usize;
            frame.n_passes = self.n_passes;
            frame.passes[..self.n_passes].copy_from_slice(&self.passes_samples()[..self.n_passes]);
            frame.pass_spread = self.pass_spread as usize;
        }
        frame
    }

    fn passes_samples(&self) -> [usize; MOST_PASSES] {
        let mut out = [0; MOST_PASSES];
        for (o, &p) in out.iter_mut().zip(&self.passes).take(self.n_passes) {
            *o = (p as usize).max(1);
        }
        out
    }
}

/// One of the shell's cues, as the palette makes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CuePatch {
    pub family: Family,
    pub ratio: Note,
    pub gain: f32,
    pub ring: f32,
}
