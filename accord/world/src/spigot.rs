//! The Garden's instrument: the spigot, worked with the chords (design/the-pulse.md, "The Garden,
//! told again").
//!
//! - Near it, the lift raises the handle and home brings it down: an amen is one stroke.
//! - Kept in time, each stroke holds what the last one raised, and the pipe's note climbs its own
//!   ladder: the root, then the twelfth. Out of time, it sinks back. Nobody is told they missed.
//! - Each stroke in time cuts the groove deeper: it is the bed the water will run in.
//! - The last stroke is the game's oldest gesture: lean, hold your breath, step home, and let go
//!   on the one. The pipe sounds its fifth overtone, a note Hum has never had, and the water comes.
//!
//! Its numbers are `content/spigot.toml`.

use serde::Deserialize;
use sonido_theory::{Degree, Note};

use crate::content::Content;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub near: f32,
    pub window: f32,
    pub climb: u32,
    pub pipe: [u32; 2],
    pub gain: f32,
    pub ladder: Vec<u32>,
    pub handle_ease: f32,
    pub groove_strokes: u32,
    pub knock: f32,
    pub ring: f32,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        let n: Numbers = c.file("spigot.toml")?;
        if n.ladder.len() < 2 {
            return Err("spigot.toml: the ladder needs two rungs at least".into());
        }
        Ok(n)
    }
}

/// What the spigot asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// Its held tone: the pipe's note times an overtone of its ladder, or silent (`gain` 0).
    Pipe { at: u64, note: Note, gain: f32 },
    /// A stroke's knock, or the handle lifting.
    Knock { at: u64, note: Note, gain: f32 },
    /// The last stroke landed: the third is found, and the water comes.
    Third { at: u64 },
}

/// The spigot, as it is now.
#[derive(Clone, Debug)]
pub struct Spigot {
    pub n: Numbers,
    /// The handle, shown: 0 down, 1 up.
    pub handle: f32,
    raised: bool,
    /// Which rung it sounds: 0 shut, then 1 to the ladder's length.
    pub rung: usize,
    strokes: u32,
    /// How deep the groove is cut, 0 to 1.
    pub groove: f32,
    /// The water runs.
    pub flowing: bool,
    pub flowing_since: u64,
    leaned: bool,
    stepped_home: bool,
    /// How much of its window a stroke has now: the knots narrow it, 1 when none pull.
    pub narrow: f32,
    /// The pipe sounds until this sample, then rings out.
    sounding_until: Option<u64>,
}

impl Spigot {
    pub fn new(n: Numbers) -> Spigot {
        Spigot { n, handle: 0.0, raised: false, rung: 0, strokes: 0, groove: 0.0, flowing: false, flowing_since: 0, leaned: false, stepped_home: false, narrow: 1.0, sounding_until: None }
    }

    fn pipe_note(&self, day: Note, overtone: u32) -> Note {
        let base = Note::from_ratio(self.n.pipe[0], self.n.pipe[1]).unwrap_or(Note::C);
        let over = Note::from_ratio(overtone, 1).unwrap_or(Note::C);
        day.checked_up(base).and_then(|n| n.checked_up(over)).unwrap_or(day)
    }

    /// One step. `was` and `now_degree` are the chord's place in the day before and after this
    /// step; `beat_off` is how far `now` is from the nearest beat, in seconds; `one` whether that
    /// beat is the one of a bar.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, near: bool, was: Option<Degree>, now_degree: Option<Degree>, humming: bool, released: bool, now: u64, beat_off: f32, one: bool, day: Note, out: &mut Vec<Out>) {
        self.handle += ((if self.raised { 1.0 } else { 0.0 }) - self.handle) * self.n.handle_ease;
        // the pipe breathes with the strokes: it sounds as the handle comes down and rings out
        if self.sounding_until.is_some_and(|t| now >= t) {
            self.sounding_until = None;
            out.push(Out::Pipe { at: now, note: day, gain: 0.0 });
        }
        if self.flowing || !near {
            return;
        }
        let changed = was != now_degree;
        let last_rung = self.n.ladder.len() - 1;
        // the last stroke: lean, hold your breath, step home, let go on the one
        if self.rung == last_rung {
            if changed && now_degree == Some(Degree::Dominant) {
                self.leaned = true;
                self.stepped_home = false;
            }
            if changed && now_degree == Some(Degree::Tonic) && self.leaned && humming {
                self.stepped_home = true;
                return;
            }
            if released {
                if self.stepped_home && one && beat_off <= self.n.window {
                    self.rung = last_rung + 1;
                    self.flowing = true;
                    self.flowing_since = now;
                    let note = self.pipe_note(day, self.n.ladder[last_rung]);
                    out.push(Out::Pipe { at: now, note, gain: self.n.gain * 1.3 });
                    self.sounding_until = Some(now + (self.n.ring * 2.0 * crate::RATE as f32) as u64);
                    out.push(Out::Third { at: now });
                }
                self.leaned = false;
                self.stepped_home = false;
                return;
            }
        }
        if !changed {
            return;
        }
        if now_degree == Some(Degree::Subdominant) && !self.raised {
            self.raised = true;
            out.push(Out::Knock { at: now, note: self.pipe_note(day, 3), gain: self.n.knock * 0.5 });
            if self.sounding_until.take().is_some() {
                out.push(Out::Pipe { at: now, note: day, gain: 0.0 });
            }
        } else if now_degree == Some(Degree::Tonic) && self.raised {
            // an amen: one stroke
            self.raised = false;
            let in_time = beat_off <= self.n.window * self.narrow;
            if in_time {
                self.strokes += 1;
                self.groove = (self.groove + 1.0 / self.n.groove_strokes.max(1) as f32).min(1.0);
                if self.strokes >= self.n.climb && self.rung < last_rung {
                    self.rung += 1;
                    self.strokes = 0;
                }
            } else {
                self.rung = self.rung.saturating_sub(1);
                self.strokes = 0;
            }
            out.push(Out::Knock { at: now, note: self.pipe_note(day, 1), gain: self.n.knock });
            if self.rung > 0 {
                let note = self.pipe_note(day, self.n.ladder[self.rung - 1]);
                out.push(Out::Pipe { at: now, note, gain: self.n.gain });
                self.sounding_until = Some(now + (self.n.ring * crate::RATE as f32) as u64);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spigot() -> Spigot {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        Spigot::new(Numbers::from_content(&Content::load(dir).unwrap()).unwrap())
    }

    /// One amen, lift then home, the home landing `off` seconds from a beat.
    fn amen(s: &mut Spigot, off: f32, out: &mut Vec<Out>) {
        s.step(true, Some(Degree::Tonic), Some(Degree::Subdominant), false, false, 0, 0.5, false, Note::C, out);
        s.step(true, Some(Degree::Subdominant), Some(Degree::Tonic), false, false, 0, off, false, Note::C, out);
    }

    #[test]
    fn strokes_in_time_climb_the_ladder_and_out_of_time_sink_back() {
        let mut s = spigot();
        let mut out = Vec::new();
        amen(&mut s, 0.02, &mut out);
        amen(&mut s, 0.03, &mut out);
        assert_eq!(s.rung, 1, "two in time: the root sounds");
        amen(&mut s, 0.4, &mut out);
        assert_eq!(s.rung, 0, "out of time: it sinks back");
        for _ in 0..4 {
            amen(&mut s, 0.01, &mut out);
        }
        assert_eq!(s.rung, 2, "the twelfth");
        assert!(s.groove > 0.5);
        // a stopped pipe's ladder: the root, the twelfth (3/1), and then the third (5/1)
        let pipes: Vec<Note> = out.iter().filter_map(|o| if let Out::Pipe { note, gain, .. } = o { (*gain > 0.0).then_some(*note) } else { None }).collect();
        assert_eq!(pipes.last().copied(), Note::from_ratio(3, 2));
    }

    #[test]
    fn the_last_stroke_is_lean_breath_home_and_let_go_on_the_one() {
        let mut s = spigot();
        let mut out = Vec::new();
        for _ in 0..4 {
            amen(&mut s, 0.01, &mut out);
        }
        assert_eq!(s.rung, 2);
        let d = Note::C;
        s.step(true, Some(Degree::Tonic), Some(Degree::Dominant), false, false, 0, 0.5, false, d, &mut out);
        s.step(true, Some(Degree::Dominant), Some(Degree::Dominant), true, false, 0, 0.5, false, d, &mut out);
        s.step(true, Some(Degree::Dominant), Some(Degree::Tonic), true, false, 0, 0.5, false, d, &mut out);
        // let go off the one: nothing yet
        s.step(true, Some(Degree::Tonic), Some(Degree::Tonic), false, true, 0, 0.01, false, d, &mut out);
        assert!(!s.flowing);
        s.step(true, Some(Degree::Tonic), Some(Degree::Dominant), false, false, 0, 0.5, false, d, &mut out);
        s.step(true, Some(Degree::Dominant), Some(Degree::Tonic), true, false, 0, 0.5, false, d, &mut out);
        s.step(true, Some(Degree::Tonic), Some(Degree::Tonic), false, true, 0, 0.02, true, d, &mut out);
        assert!(s.flowing, "on the one, the water comes");
        assert!(out.iter().any(|o| matches!(o, Out::Third { .. })));
        let third = out.iter().rev().find_map(|o| if let Out::Pipe { note, .. } = o { Some(*note) } else { None }).unwrap();
        assert_eq!(Some(third), Note::from_ratio(5, 2), "the pipe sounds its fifth overtone: the pure third");
    }
}
