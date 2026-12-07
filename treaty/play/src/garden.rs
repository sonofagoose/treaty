//! The Garden's play: the chords under Hum, the wheel, the spigot, and its beats.

use accord_world::Family;
use accord_world::harmony::Strike;
use sonido_theory::{Degree, Key};

use crate::spigot::Stroke;
use crate::{Hands, Phase, Play, Sound, Source, samples, secs};

impl Play {
    /// A step in the Garden: the chords, the wheel, dusk, the spigot, Drip, Hum's legs.
    pub(crate) fn garden_step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let tm = self.n.time;
        let before = self.harmony.cell;
        // R1 held: the whole wheel. The right stick points at a cell, letting go goes there
        if hands.wheel && self.wheel_since.is_none() {
            self.wheel_since = Some(now);
        }
        let open = self.wheel_open(now);
        if open {
            let (x, y) = (hands.look[0], hands.look[1]);
            let r = (x * x + y * y).sqrt();
            if r > 0.5 {
                let a = libm::atan2f(x, -y).rem_euclid(core::f32::consts::TAU);
                let at = ((a / core::f32::consts::TAU * 12.0).round() as i32).rem_euclid(12) as u8;
                self.pointing = Some(if r > 0.85 {
                    sonido_theory::Cell::major(at)
                } else {
                    sonido_theory::Cell::minor(at)
                });
            }
        }
        if hands.wheel_up {
            if open {
                self.done.wheels += 1;
                if let Some(c) = self.pointing.take() {
                    self.harmony.cell = c;
                }
            }
            self.wheel_since = None;
            self.pointing = None;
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
            if !self.second {
                self.day_chords.push(self.harmony.cell);
            }
        }
        // dusk falls once the pipe first sounds
        if self.spigot.rung >= 1 && !self.spigot.flowing && self.dusk_since.is_none() {
            self.dusk_since = Some(now);
        }
        // at the last rung, humming through a bar off the beat, Drip comes in anyway; a hum that
        // was already sounding when Hum came to the spot is counted from there
        if self.humming && !self.drip_singing && self.at_last_stroke() && now >= self.origin {
            let k0 = *self
                .hum_bar_from
                .get_or_insert((now - self.origin) / self.beat.max(1) + 1);
            let k = k0 + u64::from(tm.hum_bar.max(1));
            let on = self.origin + k * self.beat;
            if now >= on {
                self.drip_joins(k, on, out);
            }
        }
        // Drip sings only the cadence at the pipe, on the lean and at home: turned anywhere else
        // his G would rub (under A minor, or F, the chord's A a whole tone above him)
        if self.drip_singing
            && !matches!(
                Key::C.chord_degree(self.harmony.cell),
                Some(Degree::Dominant | Degree::Tonic)
            )
        {
            self.drip_lets_go(now, out);
        }
        // the spigot, worked with the chords
        let near = self.near_spigot();
        let away = Key::C.chord_degree(self.harmony.cell) != Some(Degree::Tonic);
        {
            let (_, off) = self.nearest_beat(now);
            let mut said = Vec::new();
            self.spigot.step(
                Stroke {
                    near,
                    was: Key::C.chord_degree(before),
                    now_degree: Key::C.chord_degree(self.harmony.cell),
                    joined: self.drip_singing,
                    now,
                    beat_off: off,
                    day: self.day,
                },
                &mut said,
            );
            for o in said {
                match o {
                    crate::spigot::Out::Pipe { at, note, gain } => {
                        out.push(Sound::Pipe { at, note, gain })
                    }
                    crate::spigot::Out::Knock { at, note, gain } => {
                        out.push(Sound::Strike(Strike {
                            at,
                            family: Family::Bar,
                            note,
                            gain,
                            dull: 0.1,
                            source: Source::Knock.id(),
                            ring: 0.0,
                        }))
                    }
                    crate::spigot::Out::Third { at } => {
                        self.harmony.third = true;
                        out.push(Sound::Open { third: true });
                        out.push(Sound::Chord {
                            at,
                            chord: Some(self.harmony.chord()),
                        });
                        // the voices' fifth and the pipe's third ring a beat as a major chord,
                        // then Drip lets go: his part in the stroke is done
                        if self.drip_singing {
                            self.drip_lets_go(at + self.beat, out);
                        }
                    }
                }
            }
        }
        // Drip sleeps while things are simple. At the spigot, while its handle is worked away
        // from home, he wakes and ticks the beat a stroke comes home on; he ticks while he
        // sings with Hum too. He is the only metronome.
        let awake = (near && away && !self.spigot.flowing) || self.drip_singing;
        self.tick_drip(awake, now, out);
        self.walk(hands, now, out);
    }

    /// Whether Hum is at the pipe's last stroke: near it, on its last rung, the water not yet come.
    #[must_use]
    pub fn at_last_stroke(&self) -> bool {
        self.near_spigot()
            && !self.spigot.flowing
            && self.spigot.rung + 1 >= self.spigot.n.ladder.len()
    }

    /// Hum is near the spigot's foot.
    #[must_use]
    pub fn near_spigot(&self) -> bool {
        let foot = self.foot();
        let (dx, dz) = (self.body.x - foot[0], self.body.z - foot[2]);
        (dx * dx + dz * dz).sqrt() < self.spigot.n.near
    }

    /// Whether the whole wheel is open: R1 held long enough, in the Garden.
    pub fn wheel_open(&self, now: u64) -> bool {
        self.phase == Phase::Garden
            && self
                .wheel_since
                .is_some_and(|t| secs(now.saturating_sub(t)) >= self.n.view.wheel_after)
    }

    /// The Garden's beats: down the well, or lying down in the water.
    pub(crate) fn garden_beats(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        match self.phase {
            Phase::Garden
                if self.in_well()
                    && hands.under
                    && self.harmony.cell == sonido_theory::Cell::minor(0) =>
            {
                // standing in the well, going under home takes Hum down with the water: the
                // chord falls quiet, the ground's open fifth rises to meet him, the room turns to stone
                self.descend_from = [self.body.x, self.body.z];
                out.push(Sound::Chord {
                    at: now,
                    chord: None,
                });
                // the ground's fifth rises to meet him from halfway down, once the Garden's room has
                // mostly rung out (its C and the ground's E's twelfth, a B, rubbed a semitone apart)
                let halfway = now + samples(self.cave.descend * 0.5);
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Ground {
                            at: halfway,
                            slot: 1 + i as u8,
                            note,
                            gain: self.cave.ground_gain,
                        });
                    }
                }
                out.push(Sound::Room { which: 3 });
                self.go(Phase::Descend, now);
            }
            Phase::Garden if self.spigot.flowing && !self.second => {
                // the water reached the pool: lying down in it
                let p = self.pool();
                let (dx, dz) = (self.body.x - p[0], self.body.z - p[1]);
                if (dx * dx + dz * dz).sqrt() < self.evening.pool_radius && self.body.y <= 0.0 {
                    if self.humming {
                        out.push(Sound::Hum { at: now, on: false });
                        self.humming = false;
                    }
                    if self.drip_singing {
                        self.drip_lets_go(now, out);
                    }
                    self.river_from = [self.body.x, self.body.z];
                    self.done.lay = true;
                    self.go(Phase::Lie, now);
                }
            }
            _ => {}
        }
    }
}
