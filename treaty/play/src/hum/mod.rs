//! Hum: his body among the solids. The eye on him is in `view.rs`.

use accord_world::Family;
use accord_world::body::{Body, Fall, Landing, Motion, Moved, Moves};
use accord_world::eye::Follow;
use accord_world::figure::{Figure, Pose, Poser, Voiced};
use accord_world::harmony::{Brush, Strike};
use accord_world::solid::{self, Solid};
use accord_world::steer::Steer;
use accord_world::terrain::Support;
use sonido_theory::Degree;

use crate::{ANSWERS, Act, Hands, Here, Play, Sound, Source};

/// Hum: his moves and what his body did this step, his figure and how he stands now, the left
/// stick's frame, his body, and the eye on him.
pub struct Hum {
    /// His moves: the run, the skid, the jumps.
    pub moves: Moves,
    /// What happened to his body this step, for the sounds and the light.
    pub moved: Vec<Moved>,
    /// His sizes and what he is made of for the light, and how he stands now as his moves show.
    pub figure: Figure,
    pub(crate) poser: Poser,
    pub pose: Pose,
    /// The left stick's frame: the view's bearing it is read in, held while it holds its way.
    pub steer: Steer,
    pub body: Body,
    /// The eye following him: the view's turn and tilt, standing.
    pub follow: Follow,
    /// He was against a solid last step: a touch sounds as it begins.
    pub(crate) touching: bool,
    /// When and where he last knocked against something, and how hard (0 to 1): the thing hit
    /// lights there.
    pub knocked: Option<(u64, [f32; 3], f32)>,
}

impl Hum {
    /// Hum at rest, with these moves and this figure.
    #[must_use]
    pub fn new(moves: Moves, figure: Figure) -> Hum {
        Hum {
            moves,
            moved: Vec::new(),
            figure,
            poser: Poser::default(),
            pose: Pose::default(),
            steer: Steer::default(),
            body: Body::default(),
            follow: Follow::default(),
            touching: false,
            knocked: None,
        }
    }
}

impl Play {
    /// What Hum sounds now, for his body to breathe with it: the hum and its bars, a call, a change
    /// of chord, how the chord under him stands him, and the bar while Drip ticks.
    pub(crate) fn voiced(&self, now: u64) -> Voiced {
        let b = &self.hum.figure.breath;
        let stance = match self.harmony.home.degree(self.harmony.cell) {
            Some(Degree::Subdominant) => b.lift,
            Some(Degree::Dominant) => b.lean,
            Some(Degree::Supertonic | Degree::Mediant | Degree::Submediant) => b.under,
            _ => [0.0, 0.0],
        };
        Voiced {
            humming: self.voice.humming,
            bars: self.voice.swell.map_or(0, |s| s.bars),
            called: self.voice.rings.last().is_some_and(|r| r.0 == now),
            changed: self.chords.changed_at == Some(now),
            stance,
            bar: self.drip.awake.then(|| self.clock.bar_part(now)),
        }
    }
    /// Hum on his legs, as the chord under him lets him: a jump, a step, the walls and solids that
    /// stop him, what holds him up, a landing; and a fall into a gap, lifted back out.
    pub(crate) fn walk(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let mut feel = self.harmony.feel();
        if self.wheel_open(now) {
            // time thick: his legs at its speed
            feel.speed *= self.harmony.wheel.thick;
        }
        let free = self.free();
        let down = self.combat.down(now);
        let motion = Motion {
            stick: if down { [0.0; 2] } else { hands.stick },
            sprint: hands.sprint && !down,
            yaw: self.hum.steer.yaw(),
            feel,
            jump_held: hands.jump_held && !down,
        };
        // B: the jump what he is doing picks (accord_world::body, jump.rs)
        if hands.jump
            && !down
            && self
                .hum
                .body
                .jump(&self.hum.moves, &motion, &mut self.hum.moved)
        {
            self.done.jumps += 1;
        }
        if hands.sprint && hands.stick[0] * hands.stick[0] + hands.stick[1] * hands.stick[1] > 0.25
        {
            self.done.runs += 1;
        }
        let gravity = self.hum.moves.air.gravity * feel.pull;
        let (x0, z0) = (self.hum.body.x, self.hum.body.z);
        self.hum.body.walk(
            &self.hum.moves,
            &motion,
            self.combat.n.dodge.speed,
            &mut self.hum.moved,
        );
        // the terrain's box sides, then every upright solid, stop him: the step is pushed out of
        // whatever it would end inside, and what it went in with is taken away; a touch sounds the
        // solid as it begins, as hard as he came
        let asked = [self.hum.body.x - x0, self.hum.body.z - z0];
        let (go, side) = if free {
            self.here()
                .terrain
                .walls([x0, z0], asked, self.hum.body.y, self.hum.figure.solid())
        } else {
            (asked, None)
        };
        let solids = self.solids();
        let met = solid::against(
            &solids,
            [x0, z0],
            go,
            self.hum.body.y,
            self.hum.figure.solid(),
        );
        // a wall met in the air: a kick may follow, and a tall one slows a fall down it
        if let Some((way, tall)) = met.out.or(side) {
            self.hum.body.touched(way, tall);
        }
        self.hum.body.x = x0 + met.go[0];
        self.hum.body.z = z0 + met.go[1];
        let walled = met.against.is_some() || go != asked;
        if walled {
            let (a, g) = (asked[0].hypot(asked[1]), met.go[0].hypot(met.go[1]));
            let came = self.hum.body.speed;
            if a > 1e-5 {
                self.hum.body.speed *= (g / a).min(1.0);
            }
            // a thing's stalk met at a run rings, its head answering as the shake reaches it
            let stalk = met
                .against
                .and_then(|i| solids.get(i))
                .and_then(|s| self.garden.things.stalk_at(s.x, s.z));
            let brushed = !self.hum.touching
                && stalk.is_some_and(|i| {
                    let b = Brush {
                        speed: came,
                        run: self.hum.moves.run.run_speed,
                        at: now,
                        knock: Source::Knock.id(),
                        answers: ANSWERS,
                    };
                    let mut rang = Vec::new();
                    let rings = self.garden.things.brush(&self.harmony, i, b, &mut rang);
                    out.extend(rang.into_iter().map(Sound::Strike));
                    rings
                });
            if brushed {
                self.done.brushes += 1;
            }
            if !self.hum.touching && !brushed && came > 1.0 {
                // where he met it: his edge, the way he was going, at his middle
                let r = self.hum.figure.solid().reach;
                let way = [asked[0] / a.max(1e-5), asked[1] / a.max(1e-5)];
                let b = &self.hum.body;
                let at = [b.x + way[0] * r, b.y + 0.6, b.z + way[1] * r];
                self.hum.knocked = Some((now, at, (came / 10.0).min(1.0)));
                out.push(Sound::Strike(Strike {
                    at: now,
                    family: Family::Bar,
                    note: self.place_root(),
                    gain: (came / 40.0).min(0.06),
                    dull: 0.2,
                    source: Source::Knock.id(),
                    ring: 0.0,
                }));
            }
        }
        self.hum.touching = walled;
        let support = if free {
            self.here().terrain.support(
                self.hum.body.x,
                self.hum.body.z,
                self.hum.body.y,
                self.hum.figure.reach,
            )
        } else {
            Support {
                y: 0.0,
                carry: 0.0,
                platform: None,
                void: None,
            }
        };
        // a ledge just missed, or the one he holds
        let ledge = if free {
            match self.hum.body.hanging() {
                Some(i) => self
                    .garden
                    .terrain
                    .ledge_of(i, self.hum.body.x, self.hum.body.z),
                None => self.here().terrain.ledge(
                    self.hum.body.x,
                    self.hum.body.z,
                    self.hum.body.y,
                    self.hum.figure.hands,
                    self.hum.figure.reach + self.hum.moves.catch.reach,
                ),
            }
        } else {
            None
        };
        let fall = Fall {
            support,
            gravity,
            ledge,
            moves: &self.hum.moves,
            motion: &motion,
            hands: self.hum.figure.hands,
        };
        match self.hum.body.fall(&fall, &mut self.hum.moved) {
            Some(Landing::Ground(speed)) => {
                // landing: the chord's root under him, low and short, as hard as he came down
                let root = self.harmony.chord().root;
                out.push(Sound::Strike(Strike {
                    at: now,
                    family: Family::Tone,
                    note: root
                        .checked_down(sonido_theory::Note::OCTAVE)
                        .unwrap_or(root),
                    gain: (speed / 60.0).min(0.08),
                    dull: 0.0,
                    source: Source::Landing.id(),
                    ring: 0.0,
                }));
                // a jump pressed just before the landing goes now, a chain if it lands at speed
                if self.hum.body.jump_waiting()
                    && self
                        .hum
                        .body
                        .jump(&self.hum.moves, &motion, &mut self.hum.moved)
                {
                    self.done.jumps += 1;
                }
            }
            Some(Landing::Lifted) => {
                // fallen into a gap: a soft chime, and he is lifted back to where he last stood
                out.push(Sound::Strike(Strike {
                    at: now,
                    family: Family::Bell,
                    note: self.place_root().up(sonido_theory::Note::OCTAVE),
                    gain: 0.04,
                    dull: 0.0,
                    source: Source::Landing.id(),
                    ring: 0.0,
                }));
                self.tell(format!(
                    "Hum fell into a gap and is lifted back, at {:.1} s",
                    now as f32 / crate::RATE as f32
                ));
            }
            None => {}
        }
        // what his body did, sounded: each move a note of the chord under him
        self.sound_moves(now, out);
    }

    /// The height of what is under Hum's feet: the platform or the ground beneath him in the Garden,
    /// where his shadow ring lies.
    #[must_use]
    pub fn footing(&self) -> f32 {
        if self.free() {
            self.here()
                .terrain
                .support(
                    self.hum.body.x,
                    self.hum.body.z,
                    self.hum.body.y,
                    self.hum.figure.reach,
                )
                .y
        } else {
            self.hum.body.y.min(0.0)
        }
    }

    /// The solids where Hum is: the spigot once the page has stood, and every place's ground that
    /// The stalks of the Garden's things that are solid, once the page stands.
    fn stalks(&self) -> Vec<Solid> {
        let mut out = Vec::new();
        self.garden.things.solids(&self.harmony, &mut out);
        out
    }

    /// he cannot step onto, such as the pillars under the Garden.
    #[must_use]
    pub fn solids(&self) -> Vec<Solid> {
        match self.act {
            Act::Free(Here::Below) => self.below.terrain.solids(self.hum.body.y),
            Act::Free(Here::Above) if self.scene.stand >= 0.99 => {
                let f = self.foot();
                let tall = self.spigot.n.tall;
                vec![
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 0.9,
                        y0: 0.0,
                        y1: 0.7 * tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 1.7,
                        y0: 0.7 * tall,
                        y1: 0.86 * tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 0.18,
                        y0: 0.86 * tall,
                        y1: tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2] + self.spigot.n.spout_out,
                        r: 0.35,
                        y0: 0.45 * tall,
                        y1: 0.78 * tall,
                    },
                ]
                .into_iter()
                // and the platforms he cannot step onto from where his feet are
                .chain(self.here().terrain.solids(self.hum.body.y))
                .chain(self.stalks())
                .collect()
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
