//! The chord under Hum and what answers it: a place's things as columns, kinds as data, and the
//! one way they answer the chord
//! (docs/engine.md, "What holds", 4). What is in the chord is awake; the chord's root shines; an
//! awake head lifts. A call travels out at the speed of sound, and each thing it reaches answers in
//! its own sound and light. What the chord makes of Hum's body is Gameguy's six bodies.

use serde::Deserialize;
use sonido_theory::{Cell, Chord, Degree, Note, Role, Voicing};

use crate::body::Feel;
use crate::content::{Content, rows};
use crate::event::Family;
use crate::home::Home;

pub use crate::things::{Call, Kind, Things, note_of_cell};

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

/// What each chord makes of the body.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChordsFile {
    faces: Faces,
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
    /// The home the chord is heard from: the place's Hum is in.
    pub home: Home,
    /// The chord under Hum.
    pub cell: Cell,
    /// Whether Hum's voice has found the third.
    pub third: bool,
}

impl Harmony {
    /// The chord under the body: the kinds of thing, and what each chord makes of the body.
    pub fn from_content(c: &Content) -> Result<Harmony, String> {
        let kinds: Vec<(String, Kind)> = rows(KINDS, "kind", c.file(KINDS)?)?;
        let chords: ChordsFile = c.file(CHORDS)?;
        Ok(Harmony {
            kinds,
            faces: chords.faces,
            home: Home::default(),
            cell: Home::default().cell(),
            third: false,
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
            *self = g;
        }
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
