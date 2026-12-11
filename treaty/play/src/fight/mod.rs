//! The fight in the play: the dodge and the strike from the hands, the fight's step, and what each
//! of its outcomes sounds like and does to Hum. The pocket slows the world and warms the sound.

use accord_world::Family;
use accord_world::STEP;
use accord_world::body::stick_to_world;
use accord_world::combat::{Out, Turn};
use accord_world::harmony::{Strike, arpeggio};
use accord_world::pulse::{AudioFeel, TimeFeel};
use sonido_theory::Note;

use crate::{Hands, Play, RATE, Sound, Source, secs};

/// Hum's side of the fight, for the light and the sound.
#[derive(Clone, Debug)]
pub struct Fight {
    /// How time moves now: the world, the beat, Hum, the sound's warmth.
    pub feel: TimeFeel,
    /// When Hum last took a blow (0: never), and where and when he last dodged.
    pub hit_at: u64,
    pub dodged: Option<([f32; 3], u64)>,
    /// Hum's last strike: when, in what chord, the way he faced, and whether it was on the tick.
    pub struck: Option<Struck>,
    /// The landings of the last second: when, where, and in what chord, for their flash.
    pub landings: Vec<(u64, [f32; 3], sonido_theory::Cell)>,
}

impl Default for Fight {
    fn default() -> Fight {
        Fight {
            feel: TimeFeel::still(),
            hit_at: 0,
            dodged: None,
            struck: None,
            landings: Vec::new(),
        }
    }
}

/// A strike, for its light.
#[derive(Clone, Copy, Debug)]
pub struct Struck {
    pub at: u64,
    pub cell: sonido_theory::Cell,
    pub face: f32,
    pub on_tick: bool,
}

/// The first held-tone slot a creature's swell sounds in: the cave's ground has 1 and 2.
const SWELL_SLOT: u8 = 4;

/// How far over `from` the next `to` above it is: more than a unison, an octave at most.
pub(crate) fn up_to(to: Note, from: Note) -> Note {
    to.checked_down(from)
        .and_then(Note::checked_in_octave)
        .filter(|i| i.cents() > 1.0)
        .unwrap_or(Note::OCTAVE)
}

impl Play {
    /// A step of the fight in the Garden.
    pub(crate) fn fight_step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let dodge = self.combat.n.dodge;
        let way = stick_to_world(hands.stick, self.hum.steer.yaw());
        // A pressed: with a danger near, the dodge; with none, a dash that covers ground
        let danger = self.combat.engaged(&self.here().pack, self.hum_at());
        let pressed = hands.dodge && !self.combat.down(now);
        let dodged = pressed && danger && self.hum.body.dodge(way, &dodge);
        let dashed = pressed && !danger && self.hum.body.dash(way, &dodge);
        if dodged {
            self.done.dodges += 1;
            self.fight.dodged = Some(([self.hum.body.x, self.hum.body.y, self.hum.body.z], now));
        }
        if dodged || dashed {
            // a dodge or a dash is a move like any other: a note of the chord under him, breathed
            let n = self.n.fight;
            let root = self.harmony.chord().root;
            out.push(Sound::Strike(Strike {
                at: now,
                family: Family::OpenPipe,
                note: root.checked_up(Note::OCTAVE).unwrap_or(root),
                gain: n.dodge_gain,
                dull: 0.0,
                source: Source::Move.id(),
                ring: n.dodge_ring,
            }));
        }
        let window = self.window();
        let turn = Turn {
            now,
            dt: STEP as f32 / RATE as f32 * self.fight.feel.world_scale,
            clock: &self.clock,
            window,
            hum: [self.hum.body.x, self.hum.body.y, self.hum.body.z],
            face: self.hum.body.face,
            untouchable: self.hum.body.iframes > 0.0,
            aloft: !self.hum.body.grounded,
            home: self.harmony.home,
            cell: self.harmony.cell,
            third: self.harmony.third,
            strike: hands.strike,
            dodged,
            hum_held: hands.hum_held,
            held: self.wheel_open(now),
            sound_speed: self.harmony.faces.sound_speed,
        };
        let mut said = Vec::new();
        let pack = if self.in_cave() {
            &mut self.below.pack
        } else {
            &mut self.garden.pack
        };
        self.combat.step(&turn, pack, &mut said);
        let blooming = said
            .iter()
            .filter(|o| matches!(o, Out::Healed { .. }))
            .count();
        for o in said {
            self.fought(o, blooming, out);
        }
        // those brought home leave the place for the band, and each new voice is heard: several
        // come home together, each strums a beat after the last, a band coming in one by one
        // (Claude's), not all at once
        let pack = if self.in_cave() {
            &mut self.below.pack
        } else {
            &mut self.garden.pack
        };
        let before = self.combat.band.len();
        self.combat.gather(pack);
        for m in before..self.combat.band.len() {
            let after = (m - before) as u64 * self.clock.beat();
            self.band_welcomes(m, now + after, out);
        }
        self.time_feel(now, out);
    }

    /// What one outcome of the fight sounds like, and does; `blooming` come home in this step.
    fn fought(&mut self, o: Out, blooming: usize, out: &mut Vec<Sound>) {
        let strike = |at, family, note, gain, dull, source: Source| {
            Sound::Strike(Strike {
                at,
                family,
                note,
                gain,
                dull,
                source: source.id(),
                ring: 0.0,
            })
        };
        let root_of = |p: &Play, id: usize| {
            p.harmony
                .home
                .chord_on(p.garden.pack.creatures[id].cell)
                .root
        };
        match o {
            Out::WindUp {
                id,
                at,
                land_at,
                note,
            } => {
                // it swells in its chord as it winds up, and lets go as it lands
                let slot = SWELL_SLOT + (id % 8) as u8;
                let note = note.up(Note::OCTAVE);
                out.push(Sound::Held {
                    at,
                    slot,
                    note,
                    gain: 0.035,
                    source: Source::Creature,
                });
                out.push(Sound::Held {
                    at: land_at,
                    slot,
                    note,
                    gain: 0.0,
                    source: Source::Creature,
                });
                self.tell(format!(
                    "the fight: a creature winds up, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Landed { id, at } => {
                let low = root_of(self, id)
                    .checked_down(Note::OCTAVE)
                    .unwrap_or(root_of(self, id));
                out.push(strike(at, Family::Skin, low, 0.05, 0.3, Source::Creature));
                // where it lands flashes, in its chord's colour
                let c = &self.here().pack.creatures[id];
                let (mark, cell) = (c.at, c.cell);
                self.fight.landings.retain(|l| at < l.0 + RATE as u64);
                self.fight.landings.push((at, mark, cell));
                self.tell(format!("the fight: it lands, at {:.1} s", secs(at)));
            }
            Out::Ring { id, at } => {
                // a ring runs out along the ground: its root two octaves down, a long dull drum
                let root = root_of(self, id);
                let low = root
                    .checked_down(Note::OCTAVE)
                    .and_then(|n| n.checked_down(Note::OCTAVE))
                    .unwrap_or(root);
                let n = self.n.fight;
                out.push(Sound::Strike(Strike {
                    at,
                    family: Family::Skin,
                    note: low,
                    gain: n.ring_gain,
                    dull: 0.5,
                    source: Source::Creature.id(),
                    ring: n.ring_ring,
                }));
                self.tell(format!("the fight: a ring runs out, at {:.1} s", secs(at)));
            }
            Out::Cleared { at, .. } => {
                // jumped: the pocket opens with its own sound
                self.done.cleared += 1;
                self.tell(format!(
                    "the fight: Hum clears a ring, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Hit { at, way } => {
                self.tell(format!("the fight: Hum takes a blow, at {:.1} s", secs(at)));
                self.drip.wobble = true;
                self.hum.body.knock(way, self.combat.n.hit.knockback);
                self.fight.hit_at = at.max(1);
                let low = self
                    .place_root()
                    .checked_down(Note::OCTAVE)
                    .unwrap_or(self.place_root());
                out.push(strike(at, Family::Skin, low, 0.07, 0.6, Source::Creature));
            }
            Out::Down { at } => {
                // the chord's fifth, then its root, low and dull: he goes down
                let low = self
                    .place_root()
                    .checked_down(Note::OCTAVE)
                    .unwrap_or(self.place_root());
                let fifth = low.checked_up(Note::FIFTH).unwrap_or(low);
                let gain = self.n.fight.down_gain;
                out.push(strike(at, Family::Skin, fifth, gain, 0.7, Source::Creature));
                out.push(strike(
                    at + RATE as u64 / 6,
                    Family::Skin,
                    low,
                    gain,
                    0.7,
                    Source::Creature,
                ));
                self.tell(format!(
                    "the fight: Hum is knocked down, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Pocket { at, .. } => {
                self.done.pockets += 1;
                // the pocket opens with a long fork on the chord's root
                let root = self.harmony.chord().root.up(Note::OCTAVE);
                let n = self.n.fight;
                out.push(strike(
                    at,
                    Family::Fork,
                    root,
                    n.pocket_gain,
                    0.0,
                    Source::Strike,
                ));
                if let Some(Sound::Strike(s)) = out.last_mut() {
                    s.ring = n.pocket_ring;
                }
                self.tell(format!("the fight: the pocket opens, at {:.1} s", secs(at)));
            }
            Out::Struck {
                at,
                note,
                in_chord,
                on_tick,
                face,
                ..
            } => {
                self.done.strikes += 1;
                // he turns to the nearest; on the tick a fork with its octave rings an octave over
                // the note, in Gameguy's fork's register, clear of the chords below it
                if let Some(face) = face {
                    self.hum.body.face = face;
                }
                self.fight.struck = Some(Struck {
                    at,
                    cell: self.harmony.cell,
                    face: self.hum.body.face,
                    on_tick,
                });
                if on_tick {
                    let n = self.n.fight;
                    out.push(strike(
                        at,
                        Family::ForkOctave,
                        note.up(Note::OCTAVE).up(Note::OCTAVE),
                        n.tick_fork_gain,
                        0.0,
                        Source::Strike,
                    ));
                    if let Some(Sound::Strike(s)) = out.last_mut() {
                        s.ring = n.tick_fork_ring;
                    }
                }
                let (family, dull) = if in_chord {
                    (Family::Bell, 0.0)
                } else {
                    (Family::Bar, 0.5)
                };
                let gain = if on_tick { 0.075 } else { 0.06 };
                out.push(strike(
                    at,
                    family,
                    note.up(Note::OCTAVE),
                    gain,
                    dull,
                    Source::Strike,
                ));
            }
            Out::Waved { id, at, strength } => {
                // the note arriving: the creature rings its root, as hard as the wave met it
                let note = root_of(self, id).up(Note::OCTAVE);
                let gain = self.n.fight.wave_gain * strength;
                out.push(strike(
                    at,
                    Family::String,
                    note,
                    gain,
                    0.0,
                    Source::Creature,
                ));
                if let Some(Sound::Strike(s)) = out.last_mut() {
                    s.ring = 0.6;
                }
            }
            Out::Listening { id, at } => {
                let note = root_of(self, id).up(Note::OCTAVE).up(Note::OCTAVE);
                out.push(strike(at, Family::Bell, note, 0.05, 0.0, Source::Creature));
                self.tell(format!(
                    "the fight: a creature is calm and listens, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Tethered { id, at } => {
                self.done.tethers += 1;
                let note = root_of(self, id).up(Note::OCTAVE);
                out.push(strike(at, Family::Tone, note, 0.03, 0.0, Source::Creature));
            }
            Out::Locked { at, note, .. } => {
                out.push(strike(
                    at,
                    Family::Fork,
                    note.up(Note::OCTAVE),
                    0.05,
                    0.0,
                    Source::Creature,
                ));
            }
            Out::Healed { at, note, full, .. } => {
                self.done.healed += 1;
                // its own root, then home's over it: the terrace's F then C, as he played it, and
                // for any creature its own note come home (Claude's: the fifth over its root,
                // which F's is, rubbed against home over G or E). Several blooming together share
                // the strength, so a bigger win is fuller, not louder.
                let share = 1.0 / (blooming.max(1) as f32).sqrt();
                let gain = if full { 0.08 } else { 0.06 } * share;
                let first = note.up(Note::OCTAVE);
                let home = self.harmony.home;
                let over = up_to(home.chord_on(home.cell()).root, first);
                out.push(strike(at, Family::Bell, first, gain, 0.0, Source::Band));
                out.push(strike(
                    at + RATE as u64 / 20,
                    Family::Bell,
                    first.up(over),
                    gain * 0.8,
                    0.0,
                    Source::Band,
                ));
                self.tell(format!(
                    "the fight: a creature comes home, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Unsettled { id, at } => {
                // calm run out unheard: a short sour note sinking to its root
                let root = root_of(self, id);
                let sour = root.up(Note::DIATONIC_SEMITONE);
                let gain = self.n.fight.sour_gain;
                out.push(strike(at, Family::Bar, sour, gain, 0.5, Source::Creature));
                out.push(strike(
                    at + RATE as u64 / 8,
                    Family::Bar,
                    root,
                    gain,
                    0.5,
                    Source::Creature,
                ));
                self.tell(format!(
                    "the fight: a calm creature, untethered, is wild again, at {:.1} s",
                    secs(at)
                ));
            }
            Out::GroupHealed { group, at } => {
                // the water runs down the landmark's channel into the basin, and its creatures have
                // come home: a run falling through the home chord to its root as it goes (the
                // bloom has just sounded the landmark's own chord; its root again over home's fifth
                // would rub a whole tone for a second)
                let a = arpeggio(self.harmony.chord(), self.harmony.third);
                let notes = if self.harmony.third {
                    vec![a[3], a[2], a[1], a[0]]
                } else {
                    vec![a[2], a[1], a[0]]
                };
                let fill = self.here().terrain.basin.map_or(1.5, |b| b.fill_s);
                let gain = self.n.fight.run_gain;
                for (k, note) in notes.iter().enumerate() {
                    let when = at + (fill * k as f32 / notes.len() as f32 * RATE as f32) as u64;
                    out.push(strike(when, Family::Bell, *note, gain, 0.0, Source::Band));
                }
                if self.in_cave() {
                    self.below.terrain.flow(group, at);
                } else {
                    self.garden.terrain.flow(group, at);
                }
                self.way_won(at);
                self.keep = true;
                self.tell(format!(
                    "landmark {} won: its channel runs, at {:.1} s",
                    group + 1,
                    secs(at)
                ));
            }
        }
    }

    /// How time moves now: in the pocket the world at the pocket's speed, coming back up over its
    /// last half beat, and the sound warm; else everything at its own speed. A change in the sound's
    /// warmth is told to the sound.
    fn time_feel(&mut self, now: u64, out: &mut Vec<Sound>) {
        let p = self.combat.n.pocket;
        let beat_s = self.clock.beat_s();
        let feel = match self.combat.pocket {
            Some((until, end)) if now < until => {
                let left = (end as f64 - self.clock.position(now)) as f32;
                let k = if left > p.exit_beats {
                    0.0
                } else {
                    1.0 - left / p.exit_beats.max(0.01)
                };
                TimeFeel {
                    world_scale: p.world_scale + (1.0 - p.world_scale) * k,
                    audio: AudioFeel {
                        stretch: 1.0,
                        depth: 1.0 - k,
                        slew_s: if k > 0.0 {
                            beat_s * p.exit_slew_beats
                        } else {
                            (beat_s * p.enter_slew_beats)
                                .clamp(p.enter_slew_min_s, p.enter_slew_max_s)
                        },
                    },
                }
            }
            _ => TimeFeel {
                audio: AudioFeel {
                    stretch: 1.0,
                    depth: 0.0,
                    slew_s: beat_s * p.exit_slew_beats,
                },
                ..TimeFeel::still()
            },
        };
        // the whole wheel open: the world and what rings at the wheel's thick time
        let mut feel = feel;
        if self.wheel_open(now) {
            let w = self.harmony.wheel;
            feel.world_scale = feel.world_scale.min(w.thick);
            feel.audio.stretch = w.stretch;
        }
        let was = self.fight.feel.audio;
        if (feel.audio.depth - was.depth).abs() > 1e-3 || feel.audio.stretch != was.stretch {
            out.push(Sound::Feel(feel.audio));
        }
        self.fight.feel = feel;
    }
}

#[cfg(test)]
mod tests;
