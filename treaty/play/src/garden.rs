//! The Garden's play: the chords under Hum, the wheel, the spigot, and its beats.

use sonido_theory::Degree;

use crate::spigot::Lights;
use crate::{Act, Ending, Hands, Here, Play, Sound, samples, secs};

impl Play {
    /// A step in the Garden: the chords, the wheel, dusk, the spigot, Drip, Hum's legs.
    pub(crate) fn garden_step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let before = self.harmony.cell;
        // R1 held: the whole wheel. The right stick points at a cell, letting go goes there
        if hands.wheel && self.chords.wheel_since.is_none() {
            self.chords.wheel_since = Some(now);
        }
        let open = self.wheel_open(now);
        if open {
            let (x, y) = (hands.look[0], hands.look[1]);
            let r = (x * x + y * y).sqrt();
            if r > 0.5 {
                let a = libm::atan2f(x, -y).rem_euclid(core::f32::consts::TAU);
                let at = ((a / core::f32::consts::TAU * 12.0).round() as i32).rem_euclid(12) as u8;
                self.chords.pointing = Some(if r > 0.85 {
                    sonido_theory::Cell::major(at)
                } else {
                    sonido_theory::Cell::minor(at)
                });
            }
        }
        if hands.wheel_up {
            if open {
                self.done.wheels += 1;
                if let Some(c) = self.chords.pointing.take() {
                    self.harmony.cell = c;
                }
            }
            self.chords.wheel_since = None;
            self.chords.pointing = None;
        }
        if hands.flat {
            self.harmony.cell = self.harmony.cell.turned(-1);
        }
        if hands.sharp {
            self.harmony.cell = self.harmony.cell.turned(1);
        }
        if hands.under && self.harmony.cell.ring == sonido_theory::Ring::Major {
            self.harmony.cell = self.harmony.cell.relative();
            self.done.unders += 1;
        }
        if hands.over && self.harmony.cell.ring == sonido_theory::Ring::Minor {
            self.harmony.cell = self.harmony.cell.relative();
            self.done.unders += 1;
        }
        if hands.flat || hands.sharp {
            self.done.chords += 1;
        }
        if self.harmony.cell != before {
            out.push(Sound::Chord {
                at: now,
                chord: Some(self.harmony.chord()),
            });
            if !self.under.second {
                self.chords.played.push(self.harmony.cell);
            }
            // the band answers a change of chord, once; not as he goes under with the water,
            // where the chord falls quiet
            if !self.goes_down(hands) {
                self.band_sounds(now, out);
            }
        }
        // dusk falls once the spigot lights
        if self.place.spigot.lit() && self.dusk.since.is_none() {
            self.dusk.since = Some(now);
        }
        // Drip sings with Hum only over home and the lean: turned anywhere else his G would rub
        // (under A minor, or F, the chord's A a whole tone above him)
        if self.drip.singing
            && !matches!(
                self.harmony.home.degree(self.harmony.cell),
                Some(Degree::Dominant | Degree::Tonic)
            )
        {
            self.drip_lets_go(now, out);
        }
        // the spigot: lit once every landmark's water is in the basin, the third found at it
        {
            let mut said = Vec::new();
            self.place.spigot.step(
                Lights {
                    filled: self.place.terrain.filled(now),
                    near: self.near_spigot(),
                    chord: self.harmony.chord(),
                    changed: self.harmony.cell != before,
                    now,
                    beat: self.clock.beat(),
                },
                &mut said,
            );
            for o in said {
                match o {
                    crate::spigot::Out::Pipe { at, note, gain } => {
                        out.push(Sound::Pipe { at, note, gain })
                    }
                    crate::spigot::Out::Lit { at } => self.tell(format!(
                        "the spigot lights: every landmark's water is in the basin, at {:.1} s",
                        secs(at)
                    )),
                    crate::spigot::Out::Third { at } => {
                        self.harmony.third = true;
                        out.push(Sound::Open { third: true });
                        out.push(Sound::Chord {
                            at,
                            chord: Some(self.harmony.chord()),
                        });
                        // the voices' fifth and the pipe's third ring a beat as a major chord,
                        // then Drip lets go: his part in the stroke is done
                        if self.drip.singing {
                            self.drip_lets_go(at + self.clock.beat(), out);
                        }
                    }
                }
            }
        }
        // the ground moves with the chord, at the world's speed, and the fight goes on
        let dt = accord_world::STEP as f32 / crate::RATE as f32 * self.fight.feel.world_scale;
        self.place.terrain.step(self.harmony.cell, dt);
        self.fight_step(hands, now, out);
        // Drip, the only metronome, awake or asleep as drip.rs says
        self.tick_drip(now, out);
        self.walk(hands, now, out);
    }

    /// Hum is near the spigot's foot.
    #[must_use]
    pub fn near_spigot(&self) -> bool {
        let foot = self.foot();
        let (dx, dz) = (self.hum.body.x - foot[0], self.hum.body.z - foot[2]);
        (dx * dx + dz * dz).sqrt() < self.place.spigot.n.near
    }

    /// Whether these hands take Hum down the well: standing in it, going under home.
    fn goes_down(&self, hands: &Hands) -> bool {
        self.act == Act::Free(Here::Above)
            && self.in_well()
            && hands.under
            && self.harmony.cell == self.harmony.home.cell().relative()
    }

    /// Whether the whole wheel is open: R1 held long enough, in the Garden.
    pub fn wheel_open(&self, now: u64) -> bool {
        self.act == Act::Free(Here::Above)
            && self
                .chords
                .wheel_since
                .is_some_and(|t| secs(now.saturating_sub(t)) >= self.n.view.wheel_after)
    }

    /// The Garden's beats: down the well, or lying down in the water.
    pub(crate) fn garden_beats(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        match self.act {
            Act::Free(Here::Above) if self.goes_down(hands) => {
                // standing in the well, going under home takes Hum down with the water: the
                // chord falls quiet, the ground's open fifth rises to meet him, the room turns to stone
                self.under.from = [self.hum.body.x, self.hum.body.z];
                out.push(Sound::Chord {
                    at: now,
                    chord: None,
                });
                // the ground's fifth rises to meet him from halfway down, once the Garden's room has
                // mostly rung out (its C and the ground's E's twelfth, a B, rubbed a semitone apart)
                let halfway = now + samples(self.place.well.seconds * 0.5);
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Held {
                            at: halfway,
                            slot: 1 + i as u8,
                            note,
                            gain: self.cave.ground_gain,
                        });
                    }
                }
                out.push(Sound::Room(self.cave.room.clone()));
                self.go(Act::Down, now);
            }
            Act::Free(Here::Above) if self.place.spigot.flowing && !self.under.second => {
                // the water reached the pool: lying down in it
                let p = self.pool();
                let (dx, dz) = (self.hum.body.x - p[0], self.hum.body.z - p[1]);
                if (dx * dx + dz * dz).sqrt() < self.place.pool.radius && self.hum.body.y <= 0.0 {
                    if self.voice.humming {
                        out.push(Sound::Hum { at: now, on: false });
                        self.voice.humming = false;
                    }
                    if self.drip.singing {
                        self.drip_lets_go(now, out);
                    }
                    self.dusk.river_from = [self.hum.body.x, self.hum.body.z];
                    self.done.lay = true;
                    self.go(Act::Ending(Ending::Lie), now);
                }
            }
            _ => {}
        }
    }
}
