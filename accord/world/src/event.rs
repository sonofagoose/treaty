//! What happens, said once, for both the sound and the light.
//!
//! Gameguy's cue (`game/src/sound/sound.zig`) also said who started a sound, so that the hands' own
//! sounds could begin on the sound thread at the very press, and it carried changes of pace. Whether
//! Accord keeps them is for the sound to settle in step A1; the press-to-sound path is one his hands
//! know.

use sonido_theory::Note;

/// What happened.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// Something was struck: it rings and dies away.
    Strike,
    /// A voice began to sing, and holds.
    VoiceOn,
    /// A voice let go.
    VoiceOff,
    /// A held tone began or changed; at no gain it ends.
    Tone,
}

/// The family of sound a thing makes: Gameguy's nine, each to become a Sonido instrument.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    /// A bell.
    Bell,
    /// A string.
    String,
    /// A pipe open at both ends.
    OpenPipe,
    /// A pipe stopped at one end.
    StoppedPipe,
    /// A struck bar.
    Bar,
    /// A skin.
    Skin,
    /// A tuning fork.
    Fork,
    /// A tuning fork with its octave.
    ForkOctave,
    /// A plain tone.
    Tone,
}

/// One thing that happened, stamped with the sample it sounds on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Event {
    /// The sample it sounds on, counted from the start.
    pub at: u64,
    /// What happened.
    pub what: What,
    /// The family of its sound.
    pub family: Family,
    /// Which voice or held tone, where that matters.
    pub voice: u8,
    /// The thing it came from, so that the light can follow its voice.
    pub source: u32,
    /// Its pitch, exact.
    pub note: Note,
    /// How loud, from 0 to 1.
    pub gain: f32,
    /// How long it rings, in seconds, to 60 dB down.
    pub ring: f32,
    /// How dull distance has made it, from 0.
    pub dull: f32,
}
