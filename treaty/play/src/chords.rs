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
    /// When the chord last came onto the lean; the steps of the long way taken since the last full
    /// close; and the last way home, and when.
    pub leaned_at: u64,
    pub chain: u32,
    pub came: Option<(sonido_theory::Cadence, u64)>,
    /// When the chord under Hum last changed, for the compass; and how many steps the wheel has
    /// rested on the wedge it points at.
    pub changed_at: Option<u64>,
    pub rested: u32,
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
            leaned_at: 0,
            chain: 0,
            came: None,
            changed_at: None,
            rested: 0,
        }
    }
}
