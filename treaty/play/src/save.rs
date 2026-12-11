//! The save: where the story stands, kept on the handheld's card at its turns (the opening's end, a
//! landmark won, the third found, the night, and back up from under the Garden) and read at the
//! start, so that the Garden is as he left it. Small, because a place's state is small: which
//! landmarks are won and which creatures are home, by their names in the place's files; the third;
//! the evenings slept; the tempo counted in; the first day as the pools under the Garden keep it;
//! and what Hum has done, for the songbook and the asks.
//!
//! Read by the same strict reader as content (`accord_world::content::read`): a field it does not
//! know, or a value of the wrong kind, and the save does not read, and the game starts from the
//! dark. One leniency, Claude's (2026-12-10): a count of the songbook's that the save lacks starts
//! at nothing, so that a build adding a page keeps his Garden. A landmark or a creature it names
//! that the place no longer has is left out and said in the log.

use std::collections::BTreeMap;

use accord_world::pulse::Clock;
use serde::{Deserialize, Serialize};
use sonido_theory::{Cell, Ring};

use crate::done::Done;
use crate::evening::Ending;
use crate::{Act, Here, Play, Sound, place};

/// Where the story is to begin again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Moment {
    /// Free in the place, where he stood.
    Day,
    /// A night slept: the morning comes over the island, then the second evening.
    Dawn,
}

/// The save, as written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    pub moment: Moment,
    /// The place Hum is in, by its folder's name; where in it (x, the ground's height, z); and the
    /// way he faces.
    pub place: String,
    pub at: [f32; 3],
    pub face: f32,
    /// Evenings slept.
    pub evenings: u32,
    /// Whether he has been under the Garden.
    pub been_under: bool,
    /// The tempo, a minute.
    pub bpm: u32,
    /// The third, found at the spigot.
    pub third: bool,
    /// The chords he played through the first day, for the evening's song: each its place round
    /// the wheel (0 to 11, clockwise from C) and its ring (0 major, 1 minor).
    pub played: Vec<[u8; 2]>,
    /// The first day as the pools under the Garden play it back: his way (the sample, x, z, and
    /// the chord as above), and his calls (the sample, x, z).
    pub path: Vec<(u64, f32, f32, u8, u8)>,
    pub calls: Vec<(u64, f32, f32)>,
    /// Each place's landmarks won and creatures home, by their names.
    pub places: BTreeMap<String, Kept>,
    /// What Hum has done.
    pub done: Done,
}

/// A place, as the save keeps it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    pub won: Vec<String>,
    pub home: Vec<String>,
}

fn pair(c: Cell) -> [u8; 2] {
    [c.at, u8::from(c.ring == Ring::Minor)]
}

fn cell([at, ring]: [u8; 2]) -> Cell {
    if ring == 0 {
        Cell::major(at % 12)
    } else {
        Cell::minor(at % 12)
    }
}

impl Save {
    /// The save from its text; `name` says where it came from.
    pub fn read(text: &str, name: &str) -> Result<Save, String> {
        accord_world::content::read(text, name)
    }

    /// Its text.
    pub fn write(&self) -> Result<String, String> {
        accord_world::content::write(self)
    }

    /// In a few words, for the log.
    #[must_use]
    pub fn told(&self) -> String {
        let won: usize = self.places.values().map(|k| k.won.len()).sum();
        let home: usize = self.places.values().map(|k| k.home.len()).sum();
        format!(
            "{}, {} landmark{} won, {} creature{} home{}, {} evening{} slept, at {} a minute",
            match self.moment {
                Moment::Day => "the day",
                Moment::Dawn => "the dawn",
            },
            won,
            if won == 1 { "" } else { "s" },
            home,
            if home == 1 { "" } else { "s" },
            if self.third { ", the third found" } else { "" },
            self.evenings,
            if self.evenings == 1 { "" } else { "s" },
            self.bpm
        )
    }
}

impl Play {
    /// The story as it stands, to keep.
    #[must_use]
    pub fn save(&self) -> Save {
        let b = &self.hum.body;
        let ground = self
            .garden
            .terrain
            .support(b.x, b.z, b.y, self.hum.figure.reach)
            .y;
        let slept = self.under.second || matches!(self.act, Act::Ending(Ending::Night) | Act::Dawn);
        let mut places = BTreeMap::new();
        for p in [&self.garden, &self.below] {
            let t = &p.terrain;
            places.insert(
                p.name().to_string(),
                Kept {
                    won: t
                        .landmarks
                        .iter()
                        .filter(|l| t.won(l.group))
                        .filter_map(|l| t.landmark_name(l.group).map(str::to_string))
                        .collect(),
                    home: p.pack.home_names().to_vec(),
                },
            );
        }
        Save {
            moment: if matches!(self.act, Act::Ending(Ending::Night) | Act::Dawn) {
                Moment::Dawn
            } else {
                Moment::Day
            },
            place: self.garden.name().to_string(),
            at: [b.x, ground, b.z],
            face: b.face,
            evenings: u32::from(slept),
            been_under: self.under.since > 0,
            bpm: self.clock.bpm(),
            third: self.harmony.third,
            played: self.chords.played.iter().map(|&c| pair(c)).collect(),
            path: self
                .under
                .yesterday
                .path
                .iter()
                .map(|&(t, p, c)| {
                    let [at, ring] = pair(c);
                    (t, p[0], p[1], at, ring)
                })
                .collect(),
            calls: self
                .under
                .yesterday
                .calls
                .iter()
                .map(|&(t, p)| (t, p[0], p[1]))
                .collect(),
            places,
            done: self.done,
        }
    }

    /// A turn of the story has passed since the last ask: the save to keep now.
    pub fn save_due(&mut self) -> Option<Save> {
        std::mem::take(&mut self.keep).then(|| self.save())
    }

    /// The story put where `s` left it, the play just made from content, its first sample `now`.
    /// Either nothing is changed and the reason comes back, or all of it is, and what the save names
    /// that the world no longer has comes back to be said.
    pub fn restore(&mut self, s: &Save, now: u64) -> Result<Vec<String>, String> {
        if s.place != place::GARDEN {
            return Err(format!(
                "the save puts Hum in {}, where no story begins",
                s.place
            ));
        }
        let mut said = Vec::new();
        self.begin_in_garden(now);
        self.done = s.done;
        let bpm = s.bpm.clamp(self.pulse.min_bpm, self.pulse.max_bpm);
        self.clock = Clock::new(bpm, now);
        self.chords.played = s.played.iter().map(|&c| cell(c)).collect();
        self.under.yesterday.path = s
            .path
            .iter()
            .map(|&(t, x, z, at, ring)| (t, [x, z], cell([at, ring])))
            .collect();
        self.under.yesterday.calls = s.calls.iter().map(|&(t, x, z)| (t, [x, z])).collect();
        // each place's water and its creatures home
        for p in [&mut self.garden, &mut self.below] {
            let Some(kept) = s.places.get(p.name()) else {
                continue;
            };
            for name in &kept.won {
                match p.terrain.landmark_named(name) {
                    Some(group) => p.terrain.flow(group, now),
                    None => said.push(format!(
                        "the save: {} has no landmark {name} now: left out",
                        p.name()
                    )),
                }
            }
            for (i, name) in kept.home.iter().enumerate() {
                if !p.pack.bring_home(name, i as f32 * 2.1) {
                    said.push(format!(
                        "the save: {} has no creature {name} now: left out",
                        p.name()
                    ));
                }
            }
            self.combat.gather(&mut p.pack);
            // the ground as the chord under him leaves it, won ground whole
            p.terrain.step(self.harmony.cell, 60.0);
        }
        self.way_won(now);
        // the third: the spigot's water running, dusk falling again, the chords triads
        if s.third {
            self.harmony.third = true;
            self.spigot.lit_since = Some(now);
            self.spigot.flowing = true;
            self.spigot.flowing_since = now;
            self.dusk.since = Some(now);
        }
        let island = self.island_at();
        let b = &mut self.hum.body;
        (b.x, b.y, b.z, b.face) = (s.at[0], s.at[1], s.at[2], s.face);
        match s.moment {
            Moment::Day => {
                self.under.second = s.evenings > 0;
                if s.been_under {
                    // the cave has been seen; when, the save does not keep
                    self.under.since = now.max(1);
                }
            }
            Moment::Dawn => {
                // the night as the evening left it, out on the island, and the morning coming
                (b.x, b.y, b.z, b.face) = (island[0], 0.0, island[1], 0.0);
                self.act = Act::Dawn;
            }
        }
        let face = self.hum.body.face;
        self.hum.follow.snap([face, 0.0]);
        self.hum.steer.reset(face);
        Ok(said)
    }

    /// What the first step of a play begun in the middle asks of the sound: the place's room, the
    /// chord under Hum if he is free, and the third if it is found.
    pub(crate) fn begin_late(&self, now: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Room(self.garden.room.clone()));
        if self.harmony.third {
            out.push(Sound::Open { third: true });
        }
        if matches!(self.act, Act::Free(Here::Above)) {
            out.push(Sound::Chord {
                at: now,
                chord: Some(self.harmony.chord()),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use accord_world::RATE;

    /// A Garden part played: the terrace and the hollow won and their creatures home, the third
    /// found, 108 a minute, a few chords and steps of the first day, Hum on the terrace.
    fn played() -> Play {
        let mut o = in_the_garden();
        let now = 90 * u64::from(RATE);
        for name in ["terrace", "hollow"] {
            let g = o.garden.terrain.landmark_named(name).unwrap();
            o.garden.terrain.flow(g, now);
        }
        for name in ["terrace-nipper", "hollow-heavy"] {
            assert!(o.garden.pack.bring_home(name, 0.0));
        }
        o.combat.gather(&mut o.garden.pack);
        o.harmony.third = true;
        o.clock = Clock::new(108, now);
        o.chords.played = vec![Cell::major(11), Cell::major(0), Cell::minor(0)];
        o.under.yesterday.path = vec![
            (10, [1.0, -4.5], Cell::major(0)),
            (20, [2.25, -5.0], Cell::minor(0)),
        ];
        o.under.yesterday.calls = vec![(15, [1.5, -4.75])];
        o.done.strikes = 7;
        o.done.counts = 1;
        (o.hum.body.x, o.hum.body.z, o.hum.body.face) = (-27.0, -25.0, 1.25);
        o.hum.body.y = 12.0;
        o
    }

    #[test]
    fn a_save_read_back_puts_the_story_where_it_was() {
        let o = played();
        let s = o.save();
        let text = s.write().unwrap();
        let back = Save::read(&text, "the save").unwrap();
        assert_eq!(back, s);
        let mut p = play();
        let said = p.restore(&back, 0).unwrap();
        assert!(said.is_empty(), "{said:?}");
        assert_eq!(p.act, Act::Free(Here::Above));
        assert_eq!(p.clock.bpm(), 108);
        assert!(p.harmony.third && p.spigot.flowing);
        for name in ["terrace", "hollow"] {
            assert!(
                p.garden
                    .terrain
                    .won(p.garden.terrain.landmark_named(name).unwrap())
            );
        }
        assert!(
            !p.garden
                .terrain
                .won(p.garden.terrain.landmark_named("chasm").unwrap())
        );
        assert_eq!(
            p.garden.pack.home_names(),
            ["terrace-nipper", "hollow-heavy"]
        );
        assert_eq!(p.combat.band.len(), 2);
        assert_eq!(p.chords.played, o.chords.played);
        assert_eq!(p.under.yesterday.path, o.under.yesterday.path);
        assert_eq!(p.under.yesterday.calls, o.under.yesterday.calls);
        assert_eq!(p.done, o.done);
        let b = &p.hum.body;
        assert_eq!([b.x, b.y, b.z, b.face], [-27.0, 12.0, -25.0, 1.25]);
        // the terrace's top holds him where he was
        let under = p.garden.terrain.support(b.x, b.z, b.y, p.hum.figure.reach);
        assert_eq!(under.y, 12.0);
    }

    #[test]
    fn a_night_slept_begins_with_the_dawn_and_a_save_that_does_not_read_changes_nothing() {
        let mut o = played();
        o.act = Act::Ending(Ending::Night);
        let s = o.save();
        assert_eq!((s.moment, s.evenings), (Moment::Dawn, 1));
        let mut p = play();
        p.restore(&s, 0).unwrap();
        assert_eq!(p.act, Act::Dawn);
        // a field no build wrote, a count missing, and a place where nothing begins
        let text = s.write().unwrap();
        assert!(Save::read(&format!("{text}\nlater = 1\n"), "the save").is_err());
        let lacking = text.replace("strikes = 7\n", "");
        assert_eq!(Save::read(&lacking, "the save").unwrap().done.strikes, 0);
        let mut elsewhere = s.clone();
        elsewhere.place = "the-moon".into();
        let mut q = play();
        assert!(q.restore(&elsewhere, 0).is_err());
        assert_eq!(q.act, play().act);
    }

    #[test]
    fn the_story_is_kept_at_its_turns() {
        let mut o = play();
        assert!(o.save_due().is_none());
        o.go(Act::Free(Here::Above), 0);
        assert!(o.save_due().is_some());
        assert!(o.save_due().is_none());
        o.go(Act::Ending(Ending::Night), 0);
        assert_eq!(o.save_due().map(|s| s.moment), Some(Moment::Dawn));
    }
}
