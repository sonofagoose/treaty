//! Hum: his body among the solids. The eye on him is in `view.rs`.

use accord_world::Family;
use accord_world::body::{Body, Fall, Landing, Motion, Moved, Moves};
use accord_world::eye::Follow;
use accord_world::figure::{Figure, Pose, Poser, Voiced};
use accord_world::harmony::Strike;
use accord_world::solid::{self, Solid};
use accord_world::steer::Steer;
use accord_world::terrain::Support;
use sonido_theory::Degree;

use crate::{Act, Hands, Here, Play, Sound, Source};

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
            if !self.hum.touching && came > 1.0 {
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
                .collect()
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn under_the_garden_a_pillar_stops_hum_and_the_eye() {
        let mut o = play();
        o.act = Act::Free(Here::Below);
        o.scene.stand = 1.0;
        o.hum.follow.look = [0.0, 0.0];
        let p = o.below.terrain.platforms[0].shape.middle();
        o.hum.body.x = p[0] + 5.0;
        o.hum.body.z = p[1];
        // walking at it for five seconds, the stick turned by the view as the eye follows him
        let mut out = Vec::new();
        for k in 0..300u64 {
            let (dx, dz) = (p[0] - o.hum.body.x, p[1] - o.hum.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let walk = Hands {
                stick: accord_world::body::world_to_stick([dx / l, dz / l], o.hum.steer.yaw()),
                ..Hands::default()
            };
            o.step(&walk, 1_000_000 + k * 800, &mut out);
            let (dx, dz) = (o.hum.body.x - p[0], o.hum.body.z - p[1]);
            assert!(
                (dx * dx + dz * dz).sqrt() >= 1.4 + 0.42 - 0.01,
                "inside the pillar at step {k}"
            );
        }
        // and he did come against it, and it sounded as he did
        let (dx, dz) = (o.hum.body.x - p[0], o.hum.body.z - p[1]);
        assert!((dx * dx + dz * dz).sqrt() < 1.4 + 0.42 + 0.3);
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Strike(st) if st.source == Source::Knock.id()))
        );
        // the eye wishes to be behind him, which is inside the pillar: it is not
        o.hum.body.x = p[0];
        o.hum.body.z = p[1] - 2.3;
        let e = o.eye(2_000_000).eye;
        let (dx, dz) = (e[0] - p[0], e[2] - p[1]);
        assert!(
            (dx * dx + dz * dz).sqrt() >= 1.4 + 0.45,
            "the eye is in the pillar: {e:?}"
        );
        assert!(e[2] < p[1], "the eye went behind the pillar: {e:?}");
    }

    #[test]
    fn hum_rides_a_lift_up_on_f_and_the_eye_keeps_out_of_the_terrace() {
        let mut o = play();
        o.act = Act::Free(Here::Above);
        o.scene.stand = 1.0;
        // on the second disc, a lift on F
        let lift = o
            .garden
            .terrain
            .platforms
            .iter()
            .position(|p| p.lift.is_some())
            .unwrap();
        let m = o.garden.terrain.platforms[lift].shape.middle();
        let rest = o.garden.terrain.platforms[lift].top;
        o.hum.body.x = m[0];
        o.hum.body.z = m[1];
        o.hum.body.y = rest;
        o.harmony.cell = sonido_theory::Cell::major(11);
        let mut out = Vec::new();
        for k in 0..180u64 {
            o.step(&Hands::default(), 1_000_000 + k * 800, &mut out);
        }
        let (h, top) = (
            o.garden.terrain.platforms[lift].lift.unwrap().1,
            o.garden.terrain.platforms[lift].top,
        );
        assert!((top - (rest + h)).abs() < 0.05, "{top}");
        assert!(
            (o.hum.body.y - top).abs() < 0.01,
            "he rode it up: {} {top}",
            o.hum.body.y
        );
        // by the terrace's foot, the view looking away from it (east, a bearing of a quarter turn),
        // the eye would stand inside it: it does not
        let terrace = o
            .garden
            .terrain
            .platforms
            .iter()
            .max_by(|a, b| a.top.total_cmp(&b.top))
            .unwrap()
            .shape;
        let accord_world::terrain::Shape::Disc { x, z, r } = terrace else {
            panic!("the terrace is a disc")
        };
        o.hum.body.x = x + r + 1.0;
        o.hum.body.z = z;
        o.hum.body.y = 0.0;
        o.harmony.cell = sonido_theory::Cell::major(0);
        o.hum.follow.look = [core::f32::consts::FRAC_PI_2, 0.0];
        let e = o.eye(2_000_000).eye;
        let (dx, dz) = (e[0] - x, e[2] - z);
        assert!(
            (dx * dx + dz * dz).sqrt() >= r,
            "the eye is in the terrace: {e:?}"
        );
    }
}
