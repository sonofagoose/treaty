//! What the play asks the sound for. The program turns each into Sonido's messages.

use accord_world::harmony::Strike;
use accord_world::pulse::AudioFeel;
use sonido_theory::{Chord, Note};

/// What the opening asks the sound for. The program turns each into Sonido's messages.
#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    Call {
        at: u64,
        root: Note,
    },
    Hum {
        at: u64,
        on: bool,
    },
    Drip {
        at: u64,
        on: bool,
    },
    Drop {
        at: u64,
        one: bool,
    },
    Theme {
        at: u64,
        one: bool,
    },
    Chord {
        at: u64,
        chord: Option<Chord>,
    },
    Room(String),
    /// A thing answering, or Hum's body on the ground.
    Strike(Strike),
    /// The spigot's held tone (`gain` 0: silent).
    Pipe {
        at: u64,
        note: Note,
        gain: f32,
    },
    /// What of Hum's voice the world has opened: the third, once found.
    Open {
        third: bool,
    },
    /// The sound's warmth: the pocket muffles the world and keeps Hum's strikes bright.
    Feel(AudioFeel),
    /// Drip, awake on Hum's head, ticking the beat: his theme, or `pitch` while he counts a danger
    /// in; `wobble`, soft and off-kilter, the beat after a blow.
    DripTick {
        at: u64,
        /// The beat of the bar it is: 1 to 4.
        beat: u8,
        pitch: Option<Note>,
        wobble: bool,
    },
    /// A note of the band: a creature home of `kind`, on its kind's part, let go after `hold`
    /// seconds.
    Band {
        at: u64,
        kind: usize,
        note: Note,
        velocity: f32,
        hold: f32,
    },
    /// A held tone in a slot (`gain` 0: quiet): the cave's ground, a creature winding up; and
    /// whose it is, for the light.
    Held {
        at: u64,
        slot: u8,
        note: Note,
        gain: f32,
        source: Source,
    },
}

impl Sound {
    /// The same sound, `by` samples later: the world's time made the sound's, after a pause. Every
    /// sound is named, so that a new one cannot be left out.
    #[must_use]
    pub fn later(self, by: u64) -> Sound {
        match self {
            Sound::Call { at, root } => Sound::Call { at: at + by, root },
            Sound::Hum { at, on } => Sound::Hum { at: at + by, on },
            Sound::Drip { at, on } => Sound::Drip { at: at + by, on },
            Sound::Drop { at, one } => Sound::Drop { at: at + by, one },
            Sound::Theme { at, one } => Sound::Theme { at: at + by, one },
            Sound::Chord { at, chord } => Sound::Chord { at: at + by, chord },
            Sound::Room(name) => Sound::Room(name),
            Sound::Strike(st) => Sound::Strike(Strike {
                at: st.at + by,
                ..st
            }),
            Sound::Pipe { at, note, gain } => Sound::Pipe {
                at: at + by,
                note,
                gain,
            },
            Sound::Open { third } => Sound::Open { third },
            Sound::Band {
                at,
                kind,
                note,
                velocity,
                hold,
            } => Sound::Band {
                at: at + by,
                kind,
                note,
                velocity,
                hold,
            },
            Sound::Feel(f) => Sound::Feel(f),
            Sound::DripTick {
                at,
                beat,
                pitch,
                wobble,
            } => Sound::DripTick {
                at: at + by,
                beat,
                pitch,
                wobble,
            },
            Sound::Held {
                at,
                slot,
                note,
                gain,
                source,
            } => Sound::Held {
                at: at + by,
                slot,
                note,
                gain,
                source,
            },
        }
    }
}

/// Every source of sound the game names. A sound's source says what it is: the light follows its
/// level by it, and the sound finds its voice by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Source {
    /// The chord held under.
    Chord = 1,
    /// Hum's call, on R1.
    Call = 2,
    /// Hum's hum, on R2.
    Hum = 3,
    /// The shell's cues.
    Shell = 4,
    /// Drip singing.
    Drip = 5,
    /// The drops before Drip hangs on.
    Drop = 6,
    /// Drip's theme, and his ticks.
    Theme = 7,
    /// The spigot's pipe.
    Pipe = 8,
    /// Hum landing.
    Landing = 90,
    /// A knock: a stroke of the handle out of time, or Hum coming against a solid.
    Knock = 91,
    /// Hum's moves: a jump, a kick, a skid, a catch, a climb.
    Move = 92,
    /// The cave's ground.
    Ground = 94,
    /// A creature: its swell and its landing.
    Creature = 95,
    /// Hum's strikes.
    Strike = 96,
    /// The band: creatures home.
    Band = 97,
}

impl Source {
    /// Its number, as the sound and the light take it.
    #[must_use]
    pub const fn id(self) -> u32 {
        self as u32
    }
}

/// The things that answer a call are sources numbered from here, one each.
pub const ANSWERS: u32 = 100;

/// A wild creature answering a call, by its place in its pack; and a landmark's spring, by its
/// landmark. Answers too, so the governor judges them.
pub const CRIES: u32 = 600;
pub const SPRINGS: u32 = 700;

/// The band's notes, by the kind of the creature home that plays them.
pub const BAND: u32 = 800;
