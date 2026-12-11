//! The Garden's instrument, the spigot, and how the first Garden ends (`DESIGN.md`, "The first
//! Garden"): each landmark won runs its channel down to the basin round the spigot's foot and lights
//! a ring there; once every landmark's water is in the basin, the spigot lights and calls, its root
//! and then the twelfth over it, an open fifth. Hum walks to it, and there it sounds the third that
//! open fifths lack: the chords turn warm, and the water comes. Nothing in it waits on a beat.
//!
//! A stopped pipe sounds its odd overtones, and this one is tuned to the chord under Hum, so that it
//! answers in tune whatever he stands in: lit, the overtones `lit` of the chord's root (an octave
//! down, `pipe`); found, the chord's own third two octaves over that, which at home is the pipe's
//! fifth overtone, the pure third. A tone lets go when the chord leaves the one it rang in.
//!
//! Its numbers are `places/garden/spigot.toml`.

use serde::Deserialize;
use sonido_theory::{Chord, Note, Quality};

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// Where it stands; how tall; and how far its spout reaches before it bends down.
    pub at: [f32; 2],
    pub tall: f32,
    pub spout_out: f32,
    /// Hum is at it this near its foot, in metres.
    pub near: f32,
    /// Its note against the chord's root: 1/2, an octave down.
    pub pipe: [u32; 2],
    /// Lit, it calls these overtones of its note, a beat apart.
    pub lit: Vec<u32>,
    /// How loud it sounds, and how long a tone rings, in seconds.
    pub gain: f32,
    pub ring: f32,
}

impl Numbers {
    pub fn from_content(c: &accord_world::Content) -> Result<Numbers, String> {
        let file = "places/garden/spigot.toml";
        let n: Numbers = c.file(file)?;
        if n.lit.is_empty() {
            return Err(format!("{file}: lit, it calls one overtone at least"));
        }
        Ok(n)
    }
}

/// What a step of the spigot finds: when the basin filled, if it has; whether Hum is near; the
/// chord under him and whether it changed this step; the step's first sample, and a beat's length.
#[derive(Clone, Copy, Debug)]
pub struct Lights {
    pub filled: Option<u64>,
    pub near: bool,
    pub chord: Chord,
    pub changed: bool,
    pub now: u64,
    pub beat: u64,
}

/// What the spigot asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// A tone of the pipe, ringing out (`gain` 0: silent).
    Pipe { at: u64, note: Note, gain: f32 },
    /// Every landmark's water is in the basin: it lights.
    Lit { at: u64 },
    /// Hum came to it lit: the third is found, and the water comes.
    Third { at: u64 },
}

/// The spigot, as it is now.
#[derive(Clone, Debug)]
pub struct Spigot {
    pub n: Numbers,
    /// Since when it is lit, if it is.
    pub lit_since: Option<u64>,
    /// The water runs.
    pub flowing: bool,
    pub flowing_since: u64,
    /// Its call is over from this sample: Hum at it from then finds the third.
    called_by: u64,
    /// A tone sounds until this sample, then rings out.
    sounding_until: Option<u64>,
}

impl Spigot {
    pub fn new(n: Numbers) -> Spigot {
        Spigot {
            n,
            lit_since: None,
            flowing: false,
            flowing_since: 0,
            called_by: 0,
            sounding_until: None,
        }
    }

    /// Whether it is lit, the water not yet come.
    #[must_use]
    pub fn lit(&self) -> bool {
        self.lit_since.is_some() && !self.flowing
    }

    /// Its note on `root`: the root against its `pipe`, then the overtone `over`.
    fn note(&self, root: Note, over: u32) -> Note {
        let base = Note::from_ratio(self.n.pipe[0], self.n.pipe[1]).unwrap_or(Note::OCTAVE);
        let over = Note::from_ratio(over.max(1), 1).unwrap_or(Note::OCTAVE);
        root.checked_up(base)
            .and_then(|n| n.checked_up(over))
            .unwrap_or(root)
    }

    /// The third it sounds over `chord`: the chord's own, two octaves over its note.
    fn third(&self, chord: Chord) -> Note {
        let third = match chord.quality {
            Quality::Major => Note::MAJOR_THIRD,
            _ => Note::MINOR_THIRD,
        };
        self.note(chord.root, 4)
            .checked_up(third)
            .unwrap_or(chord.root)
    }

    /// Sounds `note` from `at`, ringing until `until`.
    fn sound(&mut self, at: u64, note: Note, gain: f32, until: u64, out: &mut Vec<Out>) {
        out.push(Out::Pipe { at, note, gain });
        self.sounding_until = Some(until);
    }

    /// One step, as `l` finds the basin, Hum and the chord.
    pub fn step(&mut self, l: Lights, out: &mut Vec<Out>) {
        let ring = (self.n.ring * crate::RATE as f32) as u64;
        // a tone rings out, or lets go of a chord that is no longer under Hum
        if self
            .sounding_until
            .is_some_and(|t| l.now >= t || (l.changed && self.lit_since.is_some()))
        {
            self.sounding_until = None;
            out.push(Out::Pipe {
                at: l.now,
                note: l.chord.root,
                gain: 0.0,
            });
        }
        if self.flowing {
            return;
        }
        if self.lit_since.is_none() {
            if l.filled.is_none() {
                return;
            }
            // lit: it calls, its overtones a beat apart
            self.lit_since = Some(l.now);
            out.push(Out::Lit { at: l.now });
            let lit = self.n.lit.clone();
            let mut at = l.now;
            for over in lit {
                let note = self.note(l.chord.root, over);
                self.sound(at, note, self.n.gain, at + ring, out);
                at += l.beat;
            }
            self.called_by = at;
            return;
        }
        if l.near && l.now >= self.called_by {
            // Hum came to it: the third, and the water
            self.flowing = true;
            self.flowing_since = l.now;
            let note = self.third(l.chord);
            self.sound(l.now, note, self.n.gain * 1.3, l.now + 2 * ring, out);
            out.push(Out::Third { at: l.now });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sonido_theory::Key;

    fn spigot() -> Spigot {
        crate::testing::play().spigot
    }

    fn lights(filled: Option<u64>, near: bool, cell: sonido_theory::Cell, now: u64) -> Lights {
        Lights {
            filled,
            near,
            chord: Key::C.chord_on(cell),
            changed: false,
            now,
            beat: 30_000,
        }
    }

    fn sounded(out: &[Out]) -> Vec<Note> {
        out.iter()
            .filter_map(|o| match o {
                Out::Pipe { note, gain, .. } if *gain > 0.0 => Some(*note),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn it_lights_once_every_landmarks_water_is_in_and_calls_its_open_fifth() {
        let (mut s, mut out) = (spigot(), Vec::new());
        let home = sonido_theory::Cell::major(0);
        s.step(lights(None, true, home, 0), &mut out);
        assert!(!s.lit() && out.is_empty(), "dry: nothing, Hum by it or not");
        s.step(lights(Some(100), false, home, 200), &mut out);
        assert!(s.lit() && out.contains(&Out::Lit { at: 200 }));
        // its root an octave down, then the twelfth over it: C3, then G4
        let c4 = Key::C.chord_on(home).root;
        let call = sounded(&out);
        assert_eq!(call.first().copied(), c4.checked_down(Note::OCTAVE));
        assert_eq!(
            call.last().copied(),
            c4.checked_up(Note::FIFTH),
            "the twelfth over C3 is G4"
        );
        // away from it, it waits however long; nothing waits on a beat
        for k in 1..50 {
            s.step(lights(Some(100), false, home, 200 + k * 9_000), &mut out);
        }
        assert!(s.lit() && !s.flowing);
    }

    #[test]
    fn hum_come_to_it_finds_the_chords_own_third_and_the_water_comes() {
        for (cell, third) in [
            (sonido_theory::Cell::major(0), Note::MAJOR_THIRD),
            (sonido_theory::Cell::minor(0), Note::MINOR_THIRD),
        ] {
            let (mut s, mut out) = (spigot(), Vec::new());
            s.step(lights(Some(0), false, cell, 0), &mut out);
            // at it while it still calls: the call first
            s.step(lights(Some(0), true, cell, 30_000), &mut out);
            assert!(!s.flowing, "the call goes on");
            s.step(lights(Some(0), true, cell, 200_000), &mut out);
            assert!(s.flowing && out.contains(&Out::Third { at: 200_000 }));
            let root = Key::C.chord_on(cell).root;
            let want = root
                .checked_up(Note::OCTAVE)
                .and_then(|n| n.checked_up(third));
            assert_eq!(
                sounded(&out).last().copied(),
                want,
                "{cell:?}: its own third, two octaves over the pipe's note"
            );
        }
    }
}
