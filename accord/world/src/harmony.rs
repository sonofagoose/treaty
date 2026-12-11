//! The chord under Hum and what answers it: a place's things as columns, kinds as data, and the
//! one way they answer the chord
//! (docs/engine.md, "What holds", 4). What is in the chord is awake; the chord's root shines; an
//! awake head lifts. A call travels out at the speed of sound, and each thing it reaches answers in
//! its own sound and light. What the chord makes of Hum's body is Gameguy's six bodies.

use serde::Deserialize;
use sonido_theory::change::cadence;
use sonido_theory::{Cadence, Cell, Chord, Degree, Note, Role, Voicing};

use crate::body::Feel;
use crate::content::{Content, rows};
use crate::event::Family;
use crate::home::Home;

pub use crate::things::{Brush, Call, Kind, Things, note_of_cell};

/// What each chord makes of Hum's body.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Faces {
    pub lift_pull: f32,
    pub lean_speed: f32,
    pub runs_speed: f32,
    pub runs_slide: f32,
    pub remembers_speed: f32,
    pub aches_speed: f32,
    /// The supertonic's pull: the cave that runs makes jumps this much lighter.
    pub runs_pull: f32,
    pub sound_speed: f32,
}

/// The four ways home, and what each does (`content/chords.toml`, `[ways]`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ways {
    /// The full close throws the body forward this far, over this long; whole once the lean has
    /// stood `wound_s`, a third of it at once; this much farther on the tick, and farther for each
    /// step of the long way just before it (up to `chain_most`); never less than `least`.
    pub throw: f32,
    pub throw_s: f32,
    pub wound_s: f32,
    pub on_tick: f32,
    pub chain: f32,
    pub chain_most: u32,
    pub least: f32,
    /// The amen: a body falling faster than `cushion_from`, its fall this part of what it was.
    pub cushion: f32,
    pub cushion_from: f32,
    /// A change of chord: the nearest things it wakes chime, this many, this loud, softer past
    /// `chime_near` metres, none past `chime_most`; and on the tick a fork strikes its root.
    pub chimes: u32,
    pub chime: f32,
    pub chime_near: f32,
    pub chime_most: f32,
    pub fork: f32,
}

/// The whole wheel, R1 held (`content/chords.toml`, `[wheel]`): time thickens to `thick` and what
/// is struck rings `stretch` times as long; the right stick points past `point`, at the inner ring
/// inside `inner` (once there, until past `inner_out`; from the outer, only inside `inner_in`), a
/// wedge held until the stick is `hold` radians past its edge; a new wedge chimes, and one rested
/// on `rest_steps` steps hums its chord.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Wheel {
    pub thick: f32,
    pub stretch: f32,
    pub point: f32,
    pub inner: f32,
    pub inner_in: f32,
    pub inner_out: f32,
    pub hold: f32,
    pub chime: f32,
    pub rest_steps: u32,
    pub rest: f32,
}

/// How an answer passes from thing to thing (Gameguy's cascade, `game/src/world/world.zig`): each
/// thing that rings passes it on to its `most` nearest kin within `within` metres (the same note, or
/// a fifth away, sharing `fifth` as much), `keeps` of how hard it rang, softer again by the way it
/// has come (half at `carry` metres); a ring under `floor` passes nothing on, and a thing that rang
/// within `rests` seconds does not ring again.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kin {
    pub most: u32,
    pub within: f32,
    pub fifth: f32,
    pub keeps: f32,
    pub carry: f32,
    pub floor: f32,
    pub rests: f32,
}

/// What each chord makes of the body.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChordsFile {
    faces: Faces,
    ways: Ways,
    wheel: Wheel,
    kin: Kin,
}

/// The kinds of thing, and what each chord makes of the body.
const KINDS: &str = "kinds/things.toml";
const CHORDS: &str = "chords.toml";

/// A thing struck, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub at: u64,
    pub family: Family,
    pub note: Note,
    pub gain: f32,
    pub dull: f32,
    pub source: u32,
    /// How long it rings, in seconds; 0 for its family's own.
    pub ring: f32,
}

/// The chord under Hum, whether the third is found, and the things that answer it.
pub struct Harmony {
    pub kinds: Vec<(String, Kind)>,
    pub faces: Faces,
    pub ways: Ways,
    pub wheel: Wheel,
    pub kin: Kin,
    /// The home the chord is heard from: the place's Hum is in.
    pub home: Home,
    /// The chord under Hum.
    pub cell: Cell,
    /// Whether Hum's voice has found the third.
    pub third: bool,
    /// How wound the lean is, 0 to 1: how long the chord has stood on it; and the full close that
    /// sprang it this step, if one did, with how wound it was.
    pub wound: f32,
    pub sprung: Option<f32>,
}

impl Harmony {
    /// The chord under the body: the kinds of thing, and what each chord makes of the body.
    pub fn from_content(c: &Content) -> Result<Harmony, String> {
        let kinds: Vec<(String, Kind)> = rows(KINDS, "kind", c.file(KINDS)?)?;
        let chords: ChordsFile = c.file(CHORDS)?;
        Ok(Harmony {
            kinds,
            faces: chords.faces,
            ways: chords.ways,
            wheel: chords.wheel,
            kin: chords.kin,
            home: Home::default(),
            cell: Home::default().cell(),
            third: false,
            wound: 0.0,
            sprung: None,
        })
    }

    /// Into a place whose home is `home`: the chord under Hum is its own.
    pub fn enter(&mut self, home: Home) {
        self.home = home;
        self.cell = home.cell();
    }

    /// Takes new numbers, keeping the chord and what the voice has found.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(mut g) = Harmony::from_content(c) {
            g.home = self.home;
            g.cell = self.cell;
            g.third = self.third;
            g.wound = self.wound;
            *self = g;
        }
    }

    /// How a step from the chord `from` to `to` comes home, or toward it, in the home's key, if it
    /// does: the four ways home (`sonido_theory::change::cadence`).
    #[must_use]
    pub fn way(&self, from: Cell, to: Cell) -> Option<Cadence> {
        cadence(self.home.degree(from)?, self.home.degree(to)?)
    }

    /// Whether the chord `cell` is the lean: the dominant, a fifth sharpward of home.
    #[must_use]
    pub fn leans(&self, cell: Cell) -> bool {
        self.home.degree(cell) == Some(Degree::Dominant)
    }

    /// The chord under Hum.
    pub fn chord(&self) -> Chord {
        self.home.chord_on(self.cell)
    }

    /// What the chord makes of Hum's body: Gameguy's six bodies, and outside the day, its axis.
    pub fn feel(&self) -> Feel {
        self.feel_of(self.cell)
    }

    /// What the chord `cell` would make of Hum's body.
    #[must_use]
    pub fn feel_of(&self, cell: Cell) -> Feel {
        let f = self.faces;
        match self.home.degree(cell) {
            Some(Degree::Subdominant) => Feel {
                pull: f.lift_pull,
                ..Feel::default()
            },
            Some(Degree::Dominant) => Feel {
                speed: f.lean_speed,
                ..Feel::default()
            },
            Some(Degree::Supertonic) => Feel {
                speed: f.runs_speed,
                pull: f.runs_pull,
                slide: f.runs_slide,
            },
            Some(Degree::Submediant) => Feel {
                speed: f.remembers_speed,
                ..Feel::default()
            },
            Some(Degree::Mediant) => Feel {
                speed: f.aches_speed,
                ..Feel::default()
            },
            Some(Degree::Tonic) | None => Feel::default(),
            Some(_) => Feel::default(),
        }
    }
}

/// A chord's arpeggio: root, third, fifth, octave once the third is found; before,
/// root, fifth, octave, and the fifth over it.
#[must_use]
pub fn arpeggio(chord: Chord, third: bool) -> [Note; 4] {
    let root = chord.root;
    let members = chord.plain(Voicing::TRIAD);
    let of = |role: Role| {
        members
            .iter()
            .find(|&(_, r)| r == role)
            .map_or(root, |(n, _)| n)
    };
    let fifth = of(Role::Fifth);
    if third {
        [root, of(Role::Third), fifth, root.up(Note::OCTAVE)]
    } else {
        [root, fifth, root.up(Note::OCTAVE), fifth.up(Note::OCTAVE)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn harmony() -> Harmony {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        Harmony::from_content(&Content::load(dir).unwrap()).unwrap()
    }

    #[test]
    fn the_lift_leaps_and_the_lean_runs() {
        let mut g = harmony();
        g.cell = Cell::major(11);
        assert!(g.feel().pull < 1.0, "F lifts");
        g.cell = Cell::major(1);
        assert!(g.feel().speed > 1.0, "G leans");
        g.cell = Cell::major(0);
        assert_eq!(g.feel(), Feel::default(), "C is home");
    }
}
