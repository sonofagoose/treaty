//! What the main thread tells the sound.

use accord_world::Event;
use accord_world::pulse::AudioFeel;
use sonido_theory::{Chord, Note};

use crate::palette::{Open, Palette};

/// What the main thread tells the sound, through a ring that never waits. Everything stamped with
/// a sample waits for it, in the order of the samples, and starts on its own sample; anything whose
/// sample has passed plays at once. The rest is taken up at the start of the next buffer.
#[derive(Debug)]
pub enum Message {
    /// Something happened in the world: a thing struck ([`accord_world::What::Strike`], where
    /// `voice` is the number of its [`Stream`], 0 for an answer), a sung voice began or let go
    /// (`voice` 0 is Hum, 1 Drip), or a held tone began, changed or ended (`voice` is its slot).
    /// An event's `ring` of 0 means its family's own ring.
    Event(Event),
    /// New numbers for every sound, after a change in `content/` or on the bench. Held sounds take
    /// them at once, struck ones at their next strike. A room that has to be built anew is built
    /// on the main thread, inside [`crate::Control::send`], and the two rooms cross over in 50 ms.
    Palette(Box<Palette>),
    /// `true`: the built-in speaker, mono and shaped for it; `false`: headphones, in stereo.
    Speaker(bool),
    /// Hum's call (R1).
    Call(Call),
    /// The chord held under everything (L1, L2), or none.
    Chord(Held),
    /// A drop landing (A2's opening).
    Drop(Droplet),
    /// What of Hum's voice the world has opened. It adds to the palette's own `[open]`.
    Open(Open),
    /// How warm the sound is: the pocket muffles the world and keeps the strikes bright. It applies
    /// at once.
    Feel(AudioFeel),
    /// A note of the band, on a part's synth.
    Band(BandNote),
}

/// Hum's call: struck on `root`, moved by octaves into the call's window over `day`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    /// The sample it sounds on.
    pub at: u64,
    /// The root of the chord under Hum.
    pub root: Note,
    /// The day's note, which the call's window is counted from.
    pub day: Note,
    /// The event's gain: `levels.voice` times `levels.call` at full strength.
    pub gain: f32,
    /// What it came from, for the light.
    pub source: u32,
}

/// The chord held under everything. Each change keeps the tones the two chords share, lets go of
/// the ones that leave, and begins the new ones, each with its bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// The sample it changes on.
    pub at: u64,
    /// The chord now, or `None` to let it all go.
    pub chord: Option<Chord>,
    /// The day's note, which its window and ground are counted from.
    pub day: Note,
    /// Its loudness against the palette's own, 1 as written.
    pub gain: f32,
    /// What it came from, for the light.
    pub source: u32,
}

/// A drop landing: Drip's kind, sliding up into its note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Droplet {
    /// The sample it lands on.
    pub at: u64,
    /// The one of a bar, which is higher.
    pub one: bool,
    /// The day's note, which its note is counted from.
    pub day: Note,
    /// The event's gain.
    pub gain: f32,
    /// What it came from, for the light.
    pub source: u32,
}

/// A note of the band: struck on its sample on a part's synth (Sonido's `MultiSynth`), and let go
/// after `hold` seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandNote {
    /// The sample it sounds on.
    pub at: u64,
    /// Which part, in the order `sound/band.toml` writes them.
    pub part: u8,
    /// The note, before the part's register moves it.
    pub note: Note,
    /// How hard, 0 to 1.
    pub velocity: f32,
    /// Seconds until it is let go.
    pub hold: f32,
    /// What it came from, for the light.
    pub source: u32,
}

impl From<BandNote> for Message {
    fn from(b: BandNote) -> Message {
        Message::Band(b)
    }
}

impl From<Event> for Message {
    fn from(e: Event) -> Message {
        Message::Event(e)
    }
}

impl From<Call> for Message {
    fn from(c: Call) -> Message {
        Message::Call(c)
    }
}

impl From<Held> for Message {
    fn from(h: Held) -> Message {
        Message::Chord(h)
    }
}

impl From<Droplet> for Message {
    fn from(d: Droplet) -> Message {
        Message::Drop(d)
    }
}

impl From<Open> for Message {
    fn from(o: Open) -> Message {
        Message::Open(o)
    }
}

/// The mix's streams. Each reaches the room through its own send (`send_*` in the palette's
/// rooms). A struck event names its stream by its `voice`, so `0`, an answer, is the world's
/// default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stream {
    /// Things struck in the world.
    Answer = 0,
    /// Drip's ticks.
    Beat = 1,
    /// The menu's cues.
    Shell = 2,
    /// Drops landing.
    Drop = 3,
    /// Hum's call.
    Call = 4,
    /// The sung voices.
    Hum = 5,
    /// The chord held under.
    Chord = 6,
    /// Held tones.
    Tone = 7,
}

/// How many streams there are.
pub const STREAMS: usize = 8;

impl Stream {
    /// The stream a strike's `voice` names; anything past the last is an answer.
    #[must_use]
    pub fn of_strike(voice: u8) -> Stream {
        match voice {
            1 => Stream::Beat,
            2 => Stream::Shell,
            3 => Stream::Drop,
            4 => Stream::Call,
            5 => Stream::Hum,
            6 => Stream::Chord,
            7 => Stream::Tone,
            _ => Stream::Answer,
        }
    }
}
