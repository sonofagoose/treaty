//! The voice: every event of the world played on Sonido. Each family is a Sonido instrument made of
//! the thing's own overtones; Hum and Drip sing; a chord is held under everything; each place has a
//! room; the mix is shaped for the speaker, and is stereo in headphones. The levels of the voices
//! are read back for the light. Its numbers are `content/sound/palette.toml`, designed for A1
//! (`target/a1-x.txt` holds the designer's account of every one).
//!
//! It runs on the sound thread: once made, it never asks for memory, never frees, never waits.

mod engine;
pub mod message;
pub mod palette;
pub mod partials;
pub mod struck;

pub use engine::{Control, Levels, Room, Voice, engine};
pub use message::{BandNote, Call, Droplet, Held, Message, Stream};
pub use palette::Cue;
pub use palette::Palette;
