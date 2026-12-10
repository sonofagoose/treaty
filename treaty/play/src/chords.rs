//! The chords in Hum's hands: the day's note, the whole wheel held open on R1, and the chords he
//! has played through the day. The chord under him, and what answers it, is the engine's
//! (`accord_world::harmony`).

use sonido_theory::{Cell, Note};

/// The chords in Hum's hands, as they are now.
#[derive(Clone, Debug)]
pub struct Chords {
    /// The day's note.
    pub day: Note,
    /// R1 held since this sample, if it is; and the cell the right stick points at on the wheel.
    pub wheel_since: Option<u64>,
    pub pointing: Option<Cell>,
    /// The chords Hum played through the day, in order, for the song.
    pub played: Vec<Cell>,
}

impl Chords {
    /// The chords on the day's note `day`, nothing played yet.
    #[must_use]
    pub fn new(day: Note) -> Chords {
        Chords {
            day,
            wheel_since: None,
            pointing: None,
            played: Vec::new(),
        }
    }
}
