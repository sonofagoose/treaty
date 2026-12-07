//! The fight in the play: the dodge and the strike from the hands, the fight's step, and what each
//! of its outcomes sounds like and does to Hum. The pocket slows the world and warms the sound.

use accord_world::Family;
use accord_world::STEP;
use accord_world::combat::{Out, Turn};
use accord_world::harmony::Strike;
use accord_world::pulse::{AudioFeel, TimeFeel};
use sonido_theory::{Key, Note};

use crate::{Hands, Play, RATE, Sound, Source};

/// The first held-tone slot a creature's swell sounds in: the cave's ground has 1 and 2.
const SWELL_SLOT: u8 = 4;

impl Play {
    /// A step of the fight in the Garden.
    pub(crate) fn fight(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let dodge = self.combat.n.dodge;
        let way = self.stick_way(hands.stick);
        let dodged = hands.dodge && !self.combat.down(now) && self.body.dodge(way, &dodge);
        if dodged {
            self.done.dodges += 1;
            self.dodged = Some(([self.body.x, self.body.y, self.body.z], now));
        }
        let window = self.window();
        let turn = Turn {
            now,
            dt: STEP as f32 / RATE as f32 * self.feel.world_scale,
            clock: &self.clock,
            window,
            hum: [self.body.x, self.body.y, self.body.z],
            untouchable: self.body.iframes > 0.0,
            cell: self.harmony.cell,
            third: self.harmony.third,
            strike: hands.strike,
            dodged,
            hum_held: hands.hum_held,
        };
        let mut said = Vec::new();
        self.combat.step(&turn, &mut said);
        for o in said {
            self.fought(o, out);
        }
        self.time_feel(now, out);
    }

    /// What one outcome of the fight sounds like, and does.
    fn fought(&mut self, o: Out, out: &mut Vec<Sound>) {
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
        let root_of = |p: &Play, id: usize| Key::C.chord_on(p.combat.creatures[id].cell).root;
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
                });
                out.push(Sound::Held {
                    at: land_at,
                    slot,
                    note,
                    gain: 0.0,
                });
                self.tell(format!(
                    "the fight: a creature winds up, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Landed { id, at, on_hum } => {
                let low = root_of(self, id)
                    .checked_down(Note::OCTAVE)
                    .unwrap_or(root_of(self, id));
                out.push(strike(at, Family::Skin, low, 0.05, 0.3, Source::Creature));
                self.tell(format!(
                    "the fight: it lands{}, at {:.1} s",
                    if on_hum { " on Hum" } else { "" },
                    secs(at)
                ));
            }
            Out::Hit { at, way } => {
                self.body.knock(way, self.combat.n.hit.knockback);
                self.hit_at = at.max(1);
                let low = self
                    .place_root()
                    .checked_down(Note::OCTAVE)
                    .unwrap_or(self.place_root());
                out.push(strike(at, Family::Skin, low, 0.07, 0.6, Source::Creature));
            }
            Out::Down { at } => {
                self.tell(format!(
                    "the fight: Hum is knocked down, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Pocket { at, .. } => {
                self.done.pockets += 1;
                self.tell(format!(
                    "the fight: a dodge on the beat opens the pocket, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Struck {
                at,
                note,
                in_chord,
                on_tick,
                ..
            } => {
                self.done.strikes += 1;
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
            Out::Listening { id, at } => {
                let note = root_of(self, id).up(Note::OCTAVE).up(Note::OCTAVE);
                out.push(strike(at, Family::Bell, note, 0.05, 0.0, Source::Creature));
                self.tell(format!(
                    "the fight: a creature is calm and listens, at {:.1} s",
                    secs(at)
                ));
            }
            Out::Tethered { id, at } => {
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
                let gain = if full { 0.08 } else { 0.06 };
                out.push(strike(
                    at,
                    Family::Bell,
                    note.up(Note::OCTAVE),
                    gain,
                    0.0,
                    Source::Band,
                ));
                out.push(strike(
                    at + RATE as u64 / 20,
                    Family::Bell,
                    note.up(Note::FIFTH).up(Note::OCTAVE),
                    gain * 0.8,
                    0.0,
                    Source::Band,
                ));
                self.tell(format!(
                    "the fight: a creature comes home, at {:.1} s",
                    secs(at)
                ));
            }
            Out::GroupHealed { group, at } => {
                self.terrain.flow(group, at);
                self.tell(format!(
                    "landmark {} won: its channel runs, at {:.1} s",
                    group + 1,
                    secs(at)
                ));
            }
            Out::Band { at, note, .. } => {
                out.push(strike(at, Family::String, note, 0.05, 0.2, Source::Band));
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
                    clock_scale: 1.0,
                    hum_scale: 1.0,
                    audio: AudioFeel {
                        depth: 1.0 - k,
                        slew_s: if k > 0.0 {
                            beat_s * 0.25
                        } else {
                            (beat_s * 0.08).clamp(0.025, 0.06)
                        },
                    },
                }
            }
            _ => TimeFeel {
                audio: AudioFeel {
                    depth: 0.0,
                    slew_s: beat_s * 0.25,
                },
                ..TimeFeel::still()
            },
        };
        if (feel.audio.depth - self.feel.audio.depth).abs() > 1e-3 {
            out.push(Sound::Feel(feel.audio));
        }
        self.feel = feel;
    }

    /// The left stick's way in the world, as the view turns it.
    pub(crate) fn stick_way(&self, stick: [f32; 2]) -> [f32; 2] {
        let yaw = self.follow.look[0];
        let (c, s) = (libm::cosf(yaw), libm::sinf(yaw));
        [c * stick[0] - s * stick[1], s * stick[0] + c * stick[1]]
    }
}

fn secs(at: u64) -> f32 {
    at as f32 / RATE as f32
}
