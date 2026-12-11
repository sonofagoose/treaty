//! A place's things: what each is (its kind, data made of the shared reactions), and the one way
//! they answer the chord under Hum and a call that reaches them (`docs/engine.md`, "What holds", 4).
//! What is in the chord is awake; the chord's root shines; an awake head lifts. A call travels out
//! at the speed of sound, and each thing it reaches answers in its own sound and light.

use serde::Deserialize;
use sonido_theory::{Note, Voicing};

use crate::RATE;
use crate::content::{Content, rows};
use crate::event::Family;
use crate::harmony::{Harmony, Strike};
use crate::home::Home;
use crate::solid::Solid;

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
    /// On the lean it leans toward Hum this far for each metre of its height, this much further
    /// wound, on a spring this stiff and this damped; the full close throws it back past upright
    /// this hard.
    pub lean: f32,
    pub lean_wind: f32,
    pub spring: f32,
    pub damp: f32,
    pub kick: f32,
    /// Its stalk is solid, this far from its middle at its foot and at its top (0: a strand of
    /// light, gone through); come against faster than `brush` metres a second it rings, the shake
    /// running up it at the speed of sound to its head, as loud as `brush_ring` of its answer at a
    /// full run.
    pub foot: f32,
    pub top: f32,
    pub brush: f32,
    pub brush_ring: f32,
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

/// A call going out over a place: the sample it rang on, where from (x and z), the source its first
/// thing answers as, each thing after it the next, and how strong it is: 1 a call, reaching as far
/// as each kind is heard, and as loud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub at: u64,
    pub from: [f32; 2],
    pub source: u32,
    pub strength: f32,
}

/// Hum coming against a stalk: how fast, against a full run, on what sample; the source its knock
/// sounds as, and the first of the things' answers (each thing's head the next by its place).
#[derive(Clone, Copy, Debug)]
pub struct Brush {
    pub speed: f32,
    pub run: f32,
    pub at: u64,
    pub knock: u32,
    pub answers: u32,
}

/// A place's things, a column each.
#[derive(Clone, Debug, Default)]
pub struct Things {
    /// The file they were read from, to be read again while the game runs; and their names.
    file: String,
    names: Vec<String>,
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
    /// How far it leans toward Hum, metres for each metre of its height, and how fast that moves.
    pub tilt: Vec<f32>,
    pub tilt_v: Vec<f32>,
    /// The sample it last answered on, and the one its stalk was last brushed on (0: never).
    pub rang: Vec<u64>,
    pub brushed: Vec<u64>,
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

impl Things {
    /// A place's things from the content file `file`, each of one of `kinds`.
    pub fn from_content(
        c: &Content,
        file: &str,
        kinds: &[(String, Kind)],
        home: Home,
    ) -> Result<Things, String> {
        let placed: ThingsFile = c.file(file)?;
        let placed: Vec<(String, ThingFile)> = rows(file, "thing", placed.thing)?;
        let mut t = Things {
            file: file.to_string(),
            ..Things::default()
        };
        for (name, th) in &placed {
            t.names.push(name.clone());
            let k = kinds
                .iter()
                .position(|(n, _)| *n == th.kind)
                .ok_or_else(|| format!("{file}: thing {name}: no kind \"{}\"", th.kind))?;
            t.kind.push(k);
            t.x.push(th.at[0]);
            t.z.push(th.at[1]);
            t.tall.push(th.tall);
            t.head.push(th.head);
            let note = home.note(th.fifths);
            t.note.push(note);
            t.cell.push(note.cell());
            t.light.push(kinds[k].1.resting_light);
            t.rise.push(0.0);
            t.tilt.push(0.0);
            t.tilt_v.push(0.0);
            t.rang.push(0);
            t.brushed.push(0);
        }
        Ok(t)
    }

    /// Takes new numbers, each thing keeping what it was doing, by its name.
    pub fn renew(&mut self, c: &Content, kinds: &[(String, Kind)], home: Home) {
        if let Ok(mut t) = Things::from_content(c, &self.file, kinds, home) {
            for (i, name) in t.names.iter().enumerate() {
                if let Some(o) = self.names.iter().position(|n| n == name) {
                    t.light[i] = self.light[o];
                    t.rise[i] = self.rise[o];
                    t.tilt[i] = self.tilt[o];
                    t.tilt_v[i] = self.tilt_v[o];
                    t.rang[i] = self.rang[o];
                    t.brushed[i] = self.brushed[o];
                }
            }
            *self = t;
        }
    }

    /// The one way things answer the chord, each step.
    pub fn react(&mut self, h: &Harmony) {
        let t = self;
        let chord = h.chord();
        let members = chord.plain(if h.third {
            Voicing::TRIAD
        } else {
            Voicing::OPEN_FIFTH
        });
        let cells = members.cells();
        let root = chord.root.cell();
        let leaning = h.leans(h.cell);
        for i in 0..t.x.len() {
            let k = h.kinds[t.kind[i]].1;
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
            // on the lean it leans in, winding the longer the lean stands; the full close throws
            // it back past upright, on its spring
            let lean = if leaning {
                k.lean * (1.0 + k.lean_wind * h.wound)
            } else {
                0.0
            };
            if let Some(wound) = h.sprung {
                t.tilt_v[i] -= k.kick * (1.0 + wound);
            }
            t.tilt_v[i] += (lean - t.tilt[i]) * k.spring;
            t.tilt_v[i] -= t.tilt_v[i] * k.damp;
            t.tilt[i] += t.tilt_v[i];
        }
    }

    /// A change of chord, heard as `call` is: the nearest things it wakes chime, nearer louder,
    /// `full` as whole as the change was (on Drip's tick, whole).
    pub fn chime(&mut self, h: &Harmony, call: Call, full: f32, out: &mut Vec<Strike>) {
        let w = h.ways;
        let cells = h
            .chord()
            .plain(if h.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            })
            .cells();
        let mut near: Vec<(f32, usize)> = (0..self.len())
            .filter(|&i| cells.has(self.note[i].cell()))
            .map(|i| {
                let (dx, dz) = (self.x[i] - call.from[0], self.z[i] - call.from[1]);
                ((dx * dx + dz * dz).sqrt(), i)
            })
            .filter(|&(d, _)| d <= w.chime_most)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(d, i) in near.iter().take(w.chimes as usize) {
            let k = h.kinds[self.kind[i]].1;
            let when = call.at + (d / h.faces.sound_speed * RATE as f32) as u64;
            self.rang[i] = when;
            out.push(Strike {
                at: when,
                family: family_of(k.family),
                note: self.note[i],
                gain: w.chime * full / (1.0 + (d / w.chime_near.max(0.1)).powi(2)),
                dull: 0.0,
                source: call.source + i as u32,
                ring: 0.38,
            });
        }
    }

    /// The stalks of the things whose kind has a solid one, as upright rounds from the ground to
    /// their tops at their foot's width: what stops Hum and the eye.
    pub fn solids(&self, h: &Harmony, out: &mut Vec<Solid>) {
        for i in 0..self.len() {
            let k = h.kinds[self.kind[i]].1;
            if k.foot > 0.0 {
                out.push(Solid {
                    x: self.x[i],
                    z: self.z[i],
                    r: k.foot,
                    y0: 0.0,
                    y1: self.tall[i],
                });
            }
        }
    }

    /// The thing whose stalk stands at `x`, `z`, if one does.
    #[must_use]
    pub fn stalk_at(&self, x: f32, z: f32) -> Option<usize> {
        (0..self.len()).find(|&i| self.x[i] == x && self.z[i] == z)
    }

    /// Hum came against thing `i`'s stalk as `b` says: faster than its kind's brush, a knock in its
    /// note where he met it, the shake running up the stalk at the speed of sound, and its head
    /// ringing in its own sound as the shake reaches it. Whether it rang.
    pub fn brush(&mut self, h: &Harmony, i: usize, b: Brush, out: &mut Vec<Strike>) -> bool {
        let k = h.kinds[self.kind[i]].1;
        if b.speed <= k.brush || k.foot <= 0.0 {
            return false;
        }
        let now = b.at;
        let hard = ((b.speed - k.brush) / (b.run - k.brush).max(0.1)).clamp(0.0, 1.0);
        let strength = k.brush_ring * (0.25 + 0.75 * hard);
        let up = self.tall[i] / h.faces.sound_speed.max(1.0);
        let head = now + (up * RATE as f32) as u64;
        self.brushed[i] = now;
        self.rang[i] = head;
        out.push(Strike {
            at: now,
            family: Family::Bar,
            note: self.note[i],
            gain: k.answer * strength * 0.6,
            dull: 0.3,
            source: b.knock,
            ring: 0.25,
        });
        out.push(Strike {
            at: head,
            family: family_of(k.family),
            note: self.note[i],
            gain: k.answer * strength,
            dull: 0.0,
            source: b.answers + i as u32,
            ring: 0.0,
        });
        true
    }

    /// A call over the things: each in reach answers when the call reaches it, in its own
    /// sound, louder if awake and nearer, duller further off.
    pub fn answer(&mut self, h: &Harmony, call: Call, out: &mut Vec<Strike>) {
        let t = self;
        let chord = h.chord();
        let cells = chord
            .plain(if h.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            })
            .cells();
        for i in 0..t.x.len() {
            let k = h.kinds[t.kind[i]].1;
            let (dx, dz) = (t.x[i] - call.from[0], t.z[i] - call.from[1]);
            let d = (dx * dx + dz * dz).sqrt();
            let reach = k.reach * call.strength;
            if d > reach || reach <= 0.0 {
                continue;
            }
            let when = call.at + (d / h.faces.sound_speed * RATE as f32) as u64;
            let awake = cells.has(t.note[i].cell());
            let near = 1.0 - d / reach;
            let gain = k.answer
                * near
                * near
                * call.strength.min(1.0)
                * if awake { 1.0 } else { k.resting_answer };
            t.rang[i] = when;
            out.push(Strike {
                at: when,
                family: family_of(k.family),
                note: t.note[i],
                gain,
                dull: d / (reach * 4.0),
                source: call.source + i as u32,
                ring: 0.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sonido_theory::Cell;

    /// The chord's law and the Garden's things, from the repository's own content.
    fn harmony() -> (Harmony, Things) {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        let c = Content::load(dir).unwrap();
        let g = Harmony::from_content(&c).unwrap();
        let t = Things::from_content(&c, "places/garden/things.toml", &g.kinds, g.home).unwrap();
        (g, t)
    }

    #[test]
    fn what_is_in_the_chord_wakes() {
        let (mut g, mut t) = harmony();
        g.cell = Cell::major(0);
        for _ in 0..200 {
            t.react(&g);
        }
        for i in 0..t.len() {
            let in_c = matches!(t.cell[i], 0 | 1);
            assert_eq!(t.light[i] > 0.5, in_c, "thing {i} at cell {}", t.cell[i]);
        }
    }

    #[test]
    fn a_call_reaches_the_near_first() {
        let (g, mut t) = harmony();
        let mut out = Vec::new();
        let call = Call {
            at: 0,
            from: [0.0, 0.0],
            source: 100,
            strength: 1.0,
        };
        t.answer(&g, call, &mut out);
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
