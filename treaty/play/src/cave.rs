//! The second evening: the Garden again with the water running down the well, the well, and the
//! cave under the Garden, where the first evening is kept in still pools.

use sonido_theory::Note;

use crate::{Act, Hands, Here, Play, RATE, Sound, ease};

/// What the first evening was, kept for the cave's pools as it was played: where Hum went and the
/// chord under him, with the sample it was at, kept whenever he had moved half a metre, the chord
/// had changed or a second had passed; and when and where he called.
#[derive(Clone, Debug, Default)]
pub struct Yesterday {
    pub path: Vec<(u64, [f32; 2], sonido_theory::Cell)>,
    pub calls: Vec<(u64, [f32; 2])>,
}

/// The second evening, as far as it has come.
#[derive(Clone, Debug, Default)]
pub struct Under {
    /// The first evening, kept.
    pub yesterday: Yesterday,
    /// When the cave was entered; 0 before.
    pub since: u64,
    /// The second evening: the water runs down the well.
    pub second: bool,
    /// Where Hum stood when he went under.
    pub(crate) from: [f32; 2],
}

impl Play {
    /// The first evening, kept as it is played.
    pub(crate) fn keep_yesterday(&mut self, now: u64) {
        if self.act == Act::Free(Here::Above) && !self.under.second {
            let (x, z, cell) = (self.hum.body.x, self.hum.body.z, self.harmony.cell);
            let keep = self.under.yesterday.path.last().is_none_or(|&(at, p, c)| {
                let (dx, dz) = (x - p[0], z - p[1]);
                dx * dx + dz * dz >= 0.25 || c != cell || now >= at + u64::from(RATE)
            });
            if keep {
                self.under.yesterday.path.push((now, [x, z], cell));
            }
        }
    }

    /// Down the well with the water, and back up it.
    pub(crate) fn well(&mut self, t: f32) {
        if matches!(self.act, Act::Down | Act::Up) {
            let k = ease(t / self.water.well.seconds.max(0.1));
            let p = self.pool();
            if self.act == Act::Down {
                self.hum.body.x = self.under.from[0] + (p[0] - self.under.from[0]) * k;
                self.hum.body.z = self.under.from[1] + (p[1] - self.under.from[1]) * k;
                self.hum.body.y = -self.water.well.depth * k * k;
            } else {
                self.hum.body.x = p[0];
                self.hum.body.z = p[1];
                self.hum.body.y = -self.water.well.depth * (1.0 - k);
            }
            self.hum.body.vy = 0.0;
            self.hum.body.speed = 0.0;
        }
    }

    /// One of the cave's ground notes, in the day's register.
    pub fn cave_note(&self, i: usize) -> Option<Note> {
        let g = self.cave.ground.get(i)?;
        Note::from_ratio(g[0], g[1]).and_then(|r| self.chords.day.checked_up(r))
    }

    /// Whether Hum stands in the well, in the pool, on the second evening.
    pub fn in_well(&self) -> bool {
        let p = self.pool();
        let (dx, dz) = (self.hum.body.x - p[0], self.hum.body.z - p[1]);
        self.under.second && (dx * dx + dz * dz).sqrt() < self.water.well.radius
    }

    /// The second evening's beats: dawn, down the well, the cave, back up.
    pub(crate) fn cave_beats(&mut self, t: f32, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        match self.act {
            Act::Dawn if t >= self.evening.dawn => {
                // the second evening: Hum by the pool, facing it, the water running past him down
                // the groove and down the well
                let p = self.pool();
                self.hum.body.x = p[0];
                self.hum.body.z = p[1] - self.water.pool.radius - 2.0;
                self.hum.body.y = 0.0;
                self.hum.body.face = core::f32::consts::PI;
                self.hum.follow.snap([core::f32::consts::PI, 0.0]);
                self.hum.steer.reset(core::f32::consts::PI);
                self.under.second = true;
                self.harmony.cell = self.harmony.home.cell();
                out.push(Sound::Chord {
                    at: now,
                    chord: Some(self.harmony.chord()),
                });
                self.go(Act::Free(Here::Above), now);
            }
            Act::Down if t >= self.water.well.seconds => {
                // under the Garden, where the water falls: the ground sings A and E, and Hum's own
                // note is the third; home here is its relative minor
                let f = self.cave.falls;
                self.hum.body.x = f[0];
                self.hum.body.z = f[1];
                self.harmony.enter(self.below.home);
                self.hum.body.y = 0.0;
                self.hum.body.face = 0.0;
                self.hum.follow.snap([0.0, 0.0]);
                self.hum.steer.reset(0.0);
                self.under.since = now;
                self.go(Act::Free(Here::Below), now);
            }
            Act::Free(Here::Below) if self.goes_up(hands) => {
                // back up the way he came, from where the water falls: home again, the ground
                // quiet, the Garden's room
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Held {
                            at: now,
                            slot: 1 + i as u8,
                            note,
                            gain: 0.0,
                            source: crate::Source::Ground,
                        });
                    }
                }
                self.tick_drip(now, out);
                let was = self.harmony.cell;
                self.harmony.enter(self.garden.home);
                if self.harmony.cell != was {
                    out.push(Sound::Chord {
                        at: now,
                        chord: Some(self.harmony.chord()),
                    });
                }
                out.push(Sound::Room(self.garden.room.clone()));
                self.go(Act::Up, now);
            }
            Act::Up if t >= self.water.well.seconds => {
                self.hum.body.y = 0.0;
                self.go(Act::Free(Here::Above), now);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn under_the_garden_everything_stands_a_minor_third_lower() {
        let mut o = play();
        assert_eq!(o.place_root(), Note::C);
        o.act = Act::Free(Here::Below);
        // the cave's A, folded to just under the day's C: five sixths of it, so Drip's G is an E
        assert_eq!(
            Some(o.place_root()),
            Note::from_ratio(5, 6).and_then(|r| Note::C.checked_up(r))
        );
        // the ground is A and E, and the day's own note stands between them
        let below = |n: Note| {
            n.checked_down(Note::C)
                .and_then(|r| r.fraction())
                .map(|(a, b)| a < b)
        };
        assert_eq!(below(o.cave_note(0).unwrap()), Some(true));
        assert_eq!(below(o.cave_note(1).unwrap()), Some(false));
    }
}
