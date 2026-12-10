//! The chord under Hum and what answers it: things as columns, kinds as data, and the one way they
//! answer the chord
//! (docs/engine.md, "What holds", 4). What is in the chord is awake; the chord's root shines; an
//! awake head lifts. A call travels out at the speed of sound, and each thing it reaches answers in
//! its own sound and light. What the chord makes of Hum's body is Gameguy's six bodies.

use serde::Deserialize;
use sonido_theory::{Cell, Chord, Degree, Key, Note, Role, Voicing};

use crate::body::Feel;
use crate::content::{Content, rows};
use crate::event::Family;

/// A kind: data made of the shared reactions.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub family: u8,
    pub petals: u32,
    pub awake_light: f32,
    pub resting_light: f32,
    pub root_glow: f32,
    pub awake_rise: f32,
    pub ease: f32,
    pub answer: f32,
    pub resting_answer: f32,
    pub reach: f32,
}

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThingFile {
    kind: String,
    at: [f32; 2],
    tall: f32,
    head: f32,
    fifths: i32,
}

/// A place's things, each by its name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThingsFile {
    #[serde(default)]
    thing: toml::Table,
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

/// Every thing, a column each.
#[derive(Clone, Debug, Default)]
pub struct Things {
    pub kind: Vec<usize>,
    pub x: Vec<f32>,
    pub z: Vec<f32>,
    pub tall: Vec<f32>,
    pub head: Vec<f32>,
    pub note: Vec<Note>,
    /// Its colour: its note's place on the wheel of fifths, 0 to 11.
    pub cell: Vec<u8>,
    pub light: Vec<f32>,
    pub rise: Vec<f32>,
    /// The sample it last answered on.
    pub rang: Vec<u64>,
}

impl Things {
    pub fn len(&self) -> usize {
        self.x.len()
    }

    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }
}

/// The note `cell` fifths round the wheel from C, on the flat side past the tritone, in the octave
/// over C.
pub fn note_of_cell(fifths: i32) -> Note {
    let k = fifths.rem_euclid(12);
    let k = if k > 6 { k - 12 } else { k };
    Note {
        fifths: k as i8,
        thirds: 0,
        sevenths: 0,
        octaves: 0,
    }
    .in_octave()
}

fn family_of(n: u8) -> Family {
    match n {
        1 => Family::String,
        2 => Family::OpenPipe,
        3 => Family::StoppedPipe,
        4 => Family::Bar,
        5 => Family::Skin,
        6 => Family::Fork,
        7 => Family::ForkOctave,
        8 => Family::Tone,
        _ => Family::Bell,
    }
}

/// The chord under Hum, whether the third is found, and the things that answer it.
pub struct Harmony {
    /// The file its things were read from, to be read again while the game runs; and their names.
    file: String,
    names: Vec<String>,
    pub kinds: Vec<(String, Kind)>,
    pub faces: Faces,
    pub things: Things,
    /// The chord under Hum.
    pub cell: Cell,
    /// Whether Hum's voice has found the third.
    pub third: bool,
}

impl Harmony {
    /// The chord under the body, with the things of the content file `file`.
    pub fn from_content(c: &Content, file: &str) -> Result<Harmony, String> {
        let kinds: Vec<(String, Kind)> = rows(KINDS, "kind", c.file(KINDS)?)?;
        let chords: ChordsFile = c.file(CHORDS)?;
        let placed: ThingsFile = c.file(file)?;
        let placed: Vec<(String, ThingFile)> = rows(file, "thing", placed.thing)?;
        let mut t = Things::default();
        let mut names = Vec::with_capacity(placed.len());
        for (name, th) in &placed {
            names.push(name.clone());
            let k = kinds
                .iter()
                .position(|(n, _)| *n == th.kind)
                .ok_or_else(|| format!("{file}: thing {name}: no kind \"{}\"", th.kind))?;
            t.kind.push(k);
            t.x.push(th.at[0]);
            t.z.push(th.at[1]);
            t.tall.push(th.tall);
            t.head.push(th.head);
            t.note.push(note_of_cell(th.fifths));
            t.cell.push(th.fifths.rem_euclid(12) as u8);
            t.light.push(kinds[k].1.resting_light);
            t.rise.push(0.0);
            t.rang.push(0);
        }
        Ok(Harmony {
            file: file.to_string(),
            names,
            kinds,
            faces: chords.faces,
            things: t,
            cell: Cell::major(0),
            third: false,
        })
    }

    /// Takes new numbers, keeping what the things are doing.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(mut g) = Harmony::from_content(c, &self.file) {
            // each thing keeps what it was doing, by its name
            for (i, name) in g.names.iter().enumerate() {
                if let Some(o) = self.names.iter().position(|n| n == name) {
                    g.things.light[i] = self.things.light[o];
                    g.things.rise[i] = self.things.rise[o];
                    g.things.rang[i] = self.things.rang[o];
                }
            }
            g.cell = self.cell;
            g.third = self.third;
            *self = g;
        }
    }

    /// The chord under Hum.
    pub fn chord(&self) -> Chord {
        Key::C.chord_on(self.cell)
    }

    /// What the chord makes of Hum's body: Gameguy's six bodies, and outside the day, its axis.
    pub fn feel(&self) -> Feel {
        self.feel_of(self.cell)
    }

    /// What the chord `cell` would make of Hum's body.
    #[must_use]
    pub fn feel_of(&self, cell: Cell) -> Feel {
        let f = self.faces;
        match Key::C.chord_degree(cell) {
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

    /// The one way things answer the chord, each step.
    pub fn react(&mut self) {
        let chord = self.chord();
        let members = chord.plain(if self.third {
            Voicing::TRIAD
        } else {
            Voicing::OPEN_FIFTH
        });
        let cells = members.cells();
        let root = chord.root.cell();
        let t = &mut self.things;
        for i in 0..t.x.len() {
            let k = self.kinds[t.kind[i]].1;
            let cell = t.note[i].cell();
            let awake = cells.has(cell);
            let light = if awake {
                k.awake_light + if cell == root { k.root_glow } else { 0.0 }
            } else {
                k.resting_light
            };
            let rise = if awake { k.awake_rise * t.tall[i] } else { 0.0 };
            t.light[i] += (light - t.light[i]) * k.ease;
            t.rise[i] += (rise - t.rise[i]) * k.ease;
        }
    }

    /// A call from where Hum stands: each thing in reach answers when the call reaches it, in its
    /// own sound, louder if awake and nearer, duller further off.
    pub fn answer(
        &mut self,
        at: u64,
        x: f32,
        z: f32,
        rate: u32,
        source: u32,
        out: &mut Vec<Strike>,
    ) {
        let chord = self.chord();
        let cells = chord
            .plain(if self.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            })
            .cells();
        let t = &mut self.things;
        for i in 0..t.x.len() {
            let k = self.kinds[t.kind[i]].1;
            let (dx, dz) = (t.x[i] - x, t.z[i] - z);
            let d = (dx * dx + dz * dz).sqrt();
            if d > k.reach {
                continue;
            }
            let when = at + (d / self.faces.sound_speed * rate as f32) as u64;
            let awake = cells.has(t.note[i].cell());
            let near = 1.0 - d / k.reach;
            let gain = k.answer * near * near * if awake { 1.0 } else { k.resting_answer };
            t.rang[i] = when;
            out.push(Strike {
                at: when,
                family: family_of(k.family),
                note: t.note[i],
                gain,
                dull: d / (k.reach * 4.0),
                source: source + i as u32,
                ring: 0.0,
            });
        }
    }
}

/// The chord's arpeggio under `cell`: root, third, fifth, octave once the third is found; before,
/// root, fifth, octave, and the fifth over it.
#[must_use]
pub fn arpeggio(cell: Cell, third: bool) -> [Note; 4] {
    let chord = Key::C.chord_on(cell);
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
        Harmony::from_content(&Content::load(dir).unwrap(), "places/garden/things.toml").unwrap()
    }

    #[test]
    fn what_is_in_the_chord_wakes() {
        let mut g = harmony();
        g.cell = Cell::major(0);
        for _ in 0..200 {
            g.react();
        }
        for i in 0..g.things.len() {
            let in_c = matches!(g.things.cell[i], 0 | 1);
            assert_eq!(
                g.things.light[i] > 0.5,
                in_c,
                "thing {i} at cell {}",
                g.things.cell[i]
            );
        }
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

    #[test]
    fn a_call_reaches_the_near_first() {
        let mut g = harmony();
        let mut out = Vec::new();
        g.answer(0, 0.0, 0.0, 48_000, 100, &mut out);
        assert!(!out.is_empty());
        let near = out.iter().min_by_key(|s| s.at).unwrap();
        let far = out.iter().max_by_key(|s| s.at).unwrap();
        assert!(near.gain > far.gain);
    }

    #[test]
    fn cells_are_their_fifths() {
        assert_eq!(note_of_cell(1), Note::FIFTH);
        assert_eq!(note_of_cell(11), Note::FOURTH);
        assert_eq!(note_of_cell(0), Note::C);
        assert_eq!(note_of_cell(2), Note::MAJOR_TONE);
    }
}
