//! A place's home: the key everything in it is heard from, and the chord it comes home to. What a
//! place's content names (the chord a lift rises on, a creature's chord, a thing's note) is written
//! from the key, so that a layout written once can stand in any key.

use sonido_theory::{Cell, Chord, Degree, Key, Note, Ring};

use crate::harmony::note_of_cell;

/// A place's home.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Home {
    /// Its key.
    pub key: Key,
    /// The chord it comes home to: the key's own major chord, or its relative minor.
    pub ring: Ring,
}

impl Home {
    /// Home in the key `fifths` from C (sharpward up, flatward down): its own major chord, or, for
    /// a place `under` another, its relative minor.
    #[must_use]
    pub const fn new(fifths: i8, under: bool) -> Home {
        Home {
            key: Key::new(fifths),
            ring: if under { Ring::Minor } else { Ring::Major },
        }
    }

    /// The chord home.
    #[must_use]
    pub const fn cell(self) -> Cell {
        Cell {
            ring: self.ring,
            at: self.key.tonic_cell(),
        }
    }

    /// The chord content writes as fifths from the key and a ring (0 major, 1 minor): `[0, 0]` is
    /// the key's own chord, `[-1, 0]` the one a fifth flatward, `[0, 1]` the relative minor.
    #[must_use]
    pub const fn written(self, chord: [i8; 2]) -> Cell {
        let own = Cell::major(self.key.tonic_cell()).turned(chord[0] as i32);
        if chord[1] == 0 { own } else { own.relative() }
    }

    /// The chord of a cell, as the key hears it.
    #[must_use]
    pub fn chord_on(self, cell: Cell) -> Chord {
        self.key.chord_on(cell)
    }

    /// What a cell is in the key, if it is one of the six chords nearest home.
    #[must_use]
    pub const fn degree(self, cell: Cell) -> Option<Degree> {
        self.key.chord_degree(cell)
    }

    /// The note `fifths` up from the key's own, in the octave over C.
    #[must_use]
    pub fn note(self, fifths: i32) -> Note {
        note_of_cell(i32::from(self.key.fifths) + fifths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chord_written_from_the_key_is_the_same_degree_in_every_key() {
        let six = [
            ([0, 0], Degree::Tonic),
            ([-1, 0], Degree::Subdominant),
            ([1, 0], Degree::Dominant),
            ([0, 1], Degree::Submediant),
            ([-1, 1], Degree::Supertonic),
            ([1, 1], Degree::Mediant),
        ];
        for fifths in -5..=6 {
            let (over, under) = (Home::new(fifths, false), Home::new(fifths, true));
            for (written, degree) in six {
                assert_eq!(over.degree(over.written(written)), Some(degree), "{fifths}");
                assert_eq!(over.written(written), under.written(written));
            }
            assert_eq!(over.cell(), over.written([0, 0]));
            assert_eq!(under.cell(), under.written([0, 1]));
            assert_eq!(over.note(0).cell(), over.key.tonic_cell());
        }
    }
}
