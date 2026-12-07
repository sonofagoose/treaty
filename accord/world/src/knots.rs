//! Dusk's knots (design/the-pulse.md, "The Garden, told again"; Gameguy's knots). Each is two
//! strands, its root chord's third and fifth, seen tangled; it pulses against the day at its root's
//! ratio, every knot on one short note, the day's two octaves up, so that it pulls at the time and
//! never at the harmony. While it
//! pulls it narrows the window a stroke must land in. Put its root chord under it, standing near,
//! and on the next one it falls in: its pulse joins the day's and the groove deepens. Its numbers
//! are `content/knots.toml`.

use serde::Deserialize;
use sonido_theory::{Cell, Chord, Key, Note, Voicing, pulse};

use crate::content::Content;

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct KnotFile {
    pub at: [f32; 2],
    pub ring: u8,
    pub cell: u8,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub dusk: f32,
    pub reach: f32,
    pub narrow: f32,
    pub fall_in_within: f32,
    pub gain: f32,
    pub deepen: f32,
    pub knot: Vec<KnotFile>,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        c.file("knots.toml")
    }
}

/// A knot.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub x: f32,
    pub z: f32,
    /// Its root chord.
    pub cell: Cell,
    /// Its two strands: the root chord's third and fifth.
    pub strands: [Note; 2],
    /// Its pulse against the day's: `num` pulses in `den` of the day's beats.
    pub against: (u64, u64),
    /// It has fallen in, from this sample on.
    pub fell_in: Option<u64>,
    /// It will fall in on this sample (the next one), if its chord is under Hum.
    falling: Option<u64>,
    meet: u64,
    ticks: u64,
    /// When it last pulsed.
    pub pulsed: u64,
}

/// What the knots ask for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// A strand pulsing, against the day.
    Pulse { at: u64, note: Note, gain: f32 },
    /// A knot falling in: its strands together, on the one.
    FellIn { at: u64, chord: Chord },
}

/// The knots, once they are out.
#[derive(Clone, Debug)]
pub struct Knots {
    pub n: Numbers,
    pub knots: Vec<Knot>,
    /// Since when they are out, if they are.
    pub out_since: Option<u64>,
}

impl Knots {
    pub fn new(n: Numbers, day: Note) -> Knots {
        let knots = n
            .knot
            .iter()
            .map(|k| {
                let cell = if k.ring == 1 { Cell::minor(k.cell) } else { Cell::major(k.cell) };
                let chord = Key::C.chord_on(cell);
                let triad = chord.plain(Voicing::TRIAD);
                let notes = triad.notes();
                let strands = [notes.get(2).copied().unwrap_or(chord.root), notes.get(1).copied().unwrap_or(chord.root)];
                let against = pulse::against(chord.root, day).unwrap_or((1, 1));
                Knot { x: k.at[0], z: k.at[1], cell, strands, against, fell_in: None, falling: None, meet: 0, ticks: 0, pulsed: 0 }
            })
            .collect();
        Knots { n, knots, out_since: None }
    }

    /// Brings them out at `now`, their pulses starting on the next meeting with the day's beats.
    pub fn come_out(&mut self, now: u64, origin: u64, beat: u64) {
        if self.out_since.is_some() {
            return;
        }
        self.out_since = Some(now);
        for k in &mut self.knots {
            let b = (now.saturating_sub(origin)) / beat + 1;
            k.meet = origin + b.div_ceil(k.against.1) * k.against.1 * beat;
            k.ticks = 0;
        }
    }

    /// How many are pulling at the strokes from where Hum stands.
    pub fn pulling(&self, x: f32, z: f32) -> usize {
        if self.out_since.is_none() {
            return 0;
        }
        self.knots.iter().filter(|k| k.fell_in.is_none() && ((k.x - x).powi(2) + (k.z - z).powi(2)).sqrt() < self.n.reach).count()
    }

    /// The nearest knot still pulling, for Drip to tick.
    pub fn nearest_pulling(&self, x: f32, z: f32) -> Option<&Knot> {
        if self.out_since.is_none() {
            return None;
        }
        self.knots
            .iter()
            .filter(|k| k.fell_in.is_none())
            .filter(|k| ((k.x - x).powi(2) + (k.z - z).powi(2)).sqrt() < self.n.reach)
            .min_by(|a, b| ((a.x - x).powi(2) + (a.z - z).powi(2)).total_cmp(&((b.x - x).powi(2) + (b.z - z).powi(2))))
    }

    /// One step: each pulling knot pulses against the day; one with its root chord under Hum,
    /// near, falls in on the next one. Returns how much the groove deepens.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, now: u64, origin: u64, beat: u64, x: f32, z: f32, chord: Cell, out: &mut Vec<Out>) -> f32 {
        if self.out_since.is_none() {
            return 0.0;
        }
        let mut deepen = 0.0;
        for k in &mut self.knots {
            if k.fell_in.is_some() {
                continue;
            }
            let near = ((k.x - x).powi(2) + (k.z - z).powi(2)).sqrt() < self.n.fall_in_within;
            if near && chord == k.cell {
                if k.falling.is_none() {
                    let b = (now.saturating_sub(origin)) / beat + 1;
                    k.falling = Some(origin + b.div_ceil(4) * 4 * beat);
                }
            } else {
                k.falling = None;
            }
            if let Some(at) = k.falling {
                if now >= at {
                    k.fell_in = Some(at);
                    deepen += self.n.deepen;
                    out.push(Out::FellIn { at, chord: Key::C.chord_on(k.cell) });
                    continue;
                }
            }
            let (num, den) = k.against;
            loop {
                let at = k.meet + k.ticks * den * beat / num.max(1);
                if at > now + beat / 2 {
                    break;
                }
                // every knot ticks one short note, the day's two octaves up: they pull at the time
                // and never at the harmony, and their ticks can only ever meet in unison
                // a pulse more than a beat gone (the Garden was left a while) is passed over, not
                // sounded late
                if at + beat >= now {
                    let note = Note { octaves: 2, ..Note::C };
                    out.push(Out::Pulse { at, note, gain: self.n.gain });
                    k.pulsed = at;
                }
                k.ticks += 1;
            }
        }
        deepen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knots() -> Knots {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        Knots::new(Numbers::from_content(&Content::load(dir).unwrap()).unwrap(), Note::C)
    }

    #[test]
    fn a_knots_strands_are_its_root_chords_third_and_fifth_and_it_pulses_at_its_roots_ratio() {
        let k = knots();
        let f = k.knots.iter().find(|k| k.cell == Cell::major(11)).unwrap();
        // F's third is A and its fifth is C
        assert_eq!(f.strands[0].cell(), Note::from_ratio(5, 3).unwrap().cell());
        assert_eq!(f.strands[1].cell(), Note::C.cell());
        assert_eq!(f.against, (4, 3));
        let g = k.knots.iter().find(|k| k.cell == Cell::major(1)).unwrap();
        assert_eq!(g.against, (3, 2));
    }

    #[test]
    fn its_root_chord_under_hum_near_it_makes_it_fall_in_on_the_next_one() {
        let mut k = knots();
        let beat = 46_966;
        k.come_out(0, 0, beat);
        let target = k.knots[0];
        assert_eq!(k.pulling(target.x, target.z), k.knots.iter().filter(|o| ((o.x - target.x).powi(2) + (o.z - target.z).powi(2)).sqrt() < k.n.reach).count());
        let mut out = Vec::new();
        let mut now = 0;
        let mut deepened = 0.0;
        while now < 8 * beat {
            deepened += k.step(now, 0, beat, target.x, target.z, target.cell, &mut out);
            now += 800;
        }
        assert!(k.knots[0].fell_in.is_some());
        assert_eq!(k.knots[0].fell_in.unwrap() % (4 * beat), 0, "on the one");
        assert!(deepened > 0.0);
        assert!(out.iter().any(|o| matches!(o, Out::FellIn { .. })));
        assert!(out.iter().any(|o| matches!(o, Out::Pulse { .. })));
    }
}
