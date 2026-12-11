//! Hum free in a place: the chords under him, the wheel, the place's ground and creatures, Drip;
//! and in the Garden its spigot, and its beats: down the well, or lying down in the water.

use sonido_theory::Degree;

use crate::spigot::Lights;
use crate::{Act, Ending, Hands, Here, Play, Sound, samples, secs};

impl Play {
    /// A step free in a place: the chords, the wheel, dusk, the Garden's spigot, the place's ground
    /// and creatures, Drip, Hum's legs.
    pub(crate) fn free_step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        self.wind(now);
        let before = self.harmony.cell;
        // a lift near him, on another chord: a step onto its chord raises it
        let within = self
            .asks
            .rows
            .iter()
            .find(|(_, r)| r.need == crate::Need::Lift)
            .map_or(8.0, |(_, r)| r.within);
        let lift = self.near_lift(within);
        // R1 held: the whole wheel. The right stick points at a cell, letting go goes there
        if hands.wheel && self.chords.wheel_since.is_none() {
            self.chords.wheel_since = Some(now);
        }
        let open = self.wheel_open(now);
        if open {
            self.point(hands.look, now, out);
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
            if lift == Some(self.harmony.cell) {
                self.done.lifts += 1;
            }
            self.chords.changed_at = Some(now);
            out.push(Sound::Chord {
                at: now,
                chord: Some(self.harmony.chord()),
            });
            if !self.under.second {
                self.chords.played.push(self.harmony.cell);
            }
            // the band answers a change of chord, once, and the change chimes and comes home its
            // way; not as he goes down or up the well, where the chord falls quiet or the place
            // changes
            if !self.goes_down(hands) && !self.goes_up(hands) {
                self.band_answers_change(now, out);
                self.came(before, now, out);
            }
        }
        // dusk falls once the spigot lights
        if self.spigot.lit() && self.dusk.since.is_none() {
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
        if self.in_garden() {
            let mut said = Vec::new();
            self.spigot.step(
                Lights {
                    filled: self.garden.terrain.filled(now),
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
                        self.keep = true;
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
        let here = if self.in_cave() {
            &mut self.below
        } else {
            &mut self.garden
        };
        here.terrain.step(self.harmony.cell, dt);
        self.fight_step(hands, now, out);
        // Drip, the only metronome, awake or asleep as drip.rs says; he comes to a hum held a bar
        self.tick_drip(now, out);
        self.swell_step(now, out);
        self.walk(hands, now, out);
        // what a call has struck rings, and passes it on
        self.ring_out(now, out);
        // how far he has come toward a landmark, for where Drip points
        if self.in_garden() {
            self.way_step(now, out);
        }
    }

    /// Hum is near the spigot's foot.
    #[must_use]
    pub fn near_spigot(&self) -> bool {
        let foot = self.foot();
        let (dx, dz) = (self.hum.body.x - foot[0], self.hum.body.z - foot[2]);
        (dx * dx + dz * dz).sqrt() < self.spigot.n.near
    }

    /// Whether these hands take Hum down the well: standing in it, going under home.
    fn goes_down(&self, hands: &Hands) -> bool {
        self.act == Act::Free(Here::Above)
            && self.in_well()
            && hands.under
            && self.harmony.cell == self.harmony.home.cell().relative()
    }

    /// The whole wheel open, the right stick at `look`: it points at a wedge, held steady, the inner
    /// ring or the outer by how far it is pushed, never flickering between them; a new wedge chimes
    /// its chord's root, and one rested on a while hums its chord softly, before it is chosen.
    fn point(&mut self, look: [f32; 2], now: u64, out: &mut Vec<Sound>) {
        use core::f32::consts::TAU;
        let w = self.harmony.wheel;
        let r = (look[0] * look[0] + look[1] * look[1]).sqrt();
        if r <= w.point {
            return;
        }
        let a = libm::atan2f(look[0], -look[1]).rem_euclid(TAU);
        let was = self.chords.pointing;
        // the wedge held until the stick is past its edge and a little more
        let at = match was {
            Some(c) => {
                let mid = f32::from(c.at) / 12.0 * TAU;
                let off = (a - mid + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
                if off.abs() <= TAU / 24.0 + w.hold {
                    c.at
                } else {
                    ((a / TAU * 12.0).round() as i32).rem_euclid(12) as u8
                }
            }
            None => ((a / TAU * 12.0).round() as i32).rem_euclid(12) as u8,
        };
        let inner = match was.map(|c| c.ring) {
            Some(sonido_theory::Ring::Minor) => r < w.inner_out,
            Some(sonido_theory::Ring::Major) => r < w.inner_in,
            None => r < w.inner,
        };
        let cell = if inner {
            sonido_theory::Cell::minor(at)
        } else {
            sonido_theory::Cell::major(at)
        };
        let root = self.harmony.home.chord_on(cell).root;
        if was != Some(cell) {
            self.chords.rested = 0;
            out.push(Sound::Strike(accord_world::harmony::Strike {
                at: now,
                family: accord_world::Family::Tone,
                note: root.up(sonido_theory::Note::OCTAVE),
                gain: w.chime,
                dull: 0.0,
                source: crate::Source::Chord.id(),
                ring: 0.16,
            }));
        } else {
            self.chords.rested += 1;
            if self.chords.rested == w.rest_steps && cell != self.harmony.cell {
                // rested on, it hums its chord softly before it is chosen
                let chord = self.harmony.home.chord_on(cell);
                let voicing = if self.harmony.third {
                    sonido_theory::Voicing::TRIAD
                } else {
                    sonido_theory::Voicing::OPEN_FIFTH
                };
                for (note, _) in chord.plain(voicing).iter() {
                    out.push(Sound::Strike(accord_world::harmony::Strike {
                        at: now,
                        family: accord_world::Family::Tone,
                        note,
                        gain: w.rest,
                        dull: 0.2,
                        source: crate::Source::Chord.id(),
                        ring: 1.2,
                    }));
                }
            }
        }
        self.chords.pointing = Some(cell);
    }

    /// Whether these hands take Hum back up: under the Garden, standing where the water falls from
    /// the well, going over its home.
    pub(crate) fn goes_up(&self, hands: &Hands) -> bool {
        self.in_cave()
            && hands.over
            && self.at_the_way_up()
            && self.harmony.cell == self.harmony.home.cell().relative()
    }

    /// Whether Hum stands where the well's water falls, under the Garden: the way back up.
    #[must_use]
    pub fn at_the_way_up(&self) -> bool {
        let f = self.cave.falls;
        let (dx, dz) = (self.hum.body.x - f[0], self.hum.body.z - f[1]);
        (dx * dx + dz * dz).sqrt() < self.water.well.radius
    }

    /// Whether the whole wheel is open: R1 held long enough, free in a place.
    pub fn wheel_open(&self, now: u64) -> bool {
        self.free()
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
                let halfway = now + samples(self.water.well.seconds * 0.5);
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Held {
                            at: halfway,
                            slot: 1 + i as u8,
                            note,
                            gain: self.cave.ground_gain,
                            source: crate::Source::Ground,
                        });
                    }
                }
                out.push(Sound::Room(self.below.room.clone()));
                self.go(Act::Down, now);
            }
            Act::Free(Here::Above) if self.spigot.flowing && !self.under.second => {
                // the water reached the pool: lying down in it
                let p = self.pool();
                let (dx, dz) = (self.hum.body.x - p[0], self.hum.body.z - p[1]);
                if (dx * dx + dz * dz).sqrt() < self.water.pool.radius && self.hum.body.y <= 0.0 {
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
