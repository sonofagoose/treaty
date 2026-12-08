//! Hum's body among the solids, and the eye on him.

use accord_world::Family;
use accord_world::body::{Context, Fall, Landing, Motion};
use accord_world::eye::{Eye, Watch};
use accord_world::harmony::Strike;
use accord_world::solid::{self, Solid};
use accord_world::terrain::Support;

use crate::{Hands, Phase, Play, Sound, Source, ease, secs};

impl Play {
    /// Hum on his legs, as the chord under him lets him: a jump, a step, the walls and solids that
    /// stop him, what holds him up, a landing; and a fall into a gap, lifted back out.
    pub(crate) fn walk(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let feel = self.harmony.feel();
        let garden = self.phase == Phase::Garden;
        let down = self.combat.down(now);
        let motion = Motion {
            stick: if down { [0.0; 2] } else { hands.stick },
            sprint: hands.sprint && !down,
            yaw: self.steer.yaw(),
            feel,
            jump_held: hands.jump_held && !down,
        };
        // B: the jump what he is doing picks (accord_world::body, jump.rs)
        if hands.jump && !down && self.body.jump(&self.moves, &motion, &mut self.moved) {
            self.done.jumps += 1;
        }
        if hands.sprint && hands.stick[0] * hands.stick[0] + hands.stick[1] * hands.stick[1] > 0.25
        {
            self.done.runs += 1;
        }
        let gravity = self.moves.air.gravity * feel.pull;
        let (x0, z0) = (self.body.x, self.body.z);
        self.body.walk(
            &self.moves,
            &motion,
            self.combat.n.dodge.speed,
            &mut self.moved,
        );
        // the terrain's box sides, then every upright solid, stop him: the step is pushed out of
        // whatever it would end inside, and what it went in with is taken away; a touch sounds the
        // solid as it begins, as hard as he came
        let asked = [self.body.x - x0, self.body.z - z0];
        let (go, side) = if garden {
            self.terrain
                .walls([x0, z0], asked, self.body.y, self.figure.solid())
        } else {
            (asked, None)
        };
        let solids = self.solids();
        let met = solid::against(&solids, [x0, z0], go, self.body.y, self.figure.solid());
        // a wall met in the air: a kick may follow, and a tall one slows a fall down it
        if let Some((way, tall)) = met.out.or(side) {
            self.body.touched(way, tall);
        }
        self.body.x = x0 + met.go[0];
        self.body.z = z0 + met.go[1];
        let walled = met.against.is_some() || go != asked;
        if walled {
            let (a, g) = (asked[0].hypot(asked[1]), met.go[0].hypot(met.go[1]));
            let came = self.body.speed;
            if a > 1e-5 {
                self.body.speed *= (g / a).min(1.0);
            }
            if !self.touching && came > 1.0 {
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
        self.touching = walled;
        let support = if garden {
            self.terrain
                .support(self.body.x, self.body.z, self.body.y, self.figure.reach)
        } else {
            Support {
                y: 0.0,
                carry: 0.0,
                platform: None,
                void: None,
            }
        };
        // a ledge just missed, or the one he holds
        let ledge = if garden {
            match self.body.hanging() {
                Some(i) => self.terrain.ledge_of(i, self.body.x, self.body.z),
                None => self.terrain.ledge(
                    self.body.x,
                    self.body.z,
                    self.body.y,
                    self.figure.hands,
                    self.figure.reach + self.moves.catch.reach,
                ),
            }
        } else {
            None
        };
        let fall = Fall {
            support,
            gravity,
            ledge,
            moves: &self.moves,
            motion: &motion,
            hands: self.figure.hands,
        };
        match self.body.fall(&fall, &mut self.moved) {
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
                if self.body.jump_waiting() && self.body.jump(&self.moves, &motion, &mut self.moved)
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
        if self.phase == Phase::Garden {
            self.terrain
                .support(self.body.x, self.body.z, self.body.y, self.figure.reach)
                .y
        } else {
            self.body.y.min(0.0)
        }
    }

    /// The solids where Hum is: the spigot once the page has stood, the pillars under the Garden.
    #[must_use]
    pub fn solids(&self) -> Vec<Solid> {
        match self.phase {
            Phase::Cave => self
                .cave
                .pillars
                .iter()
                .map(|p| Solid {
                    x: p[0],
                    z: p[1],
                    r: 1.4,
                    y0: 0.0,
                    y1: self.cave.pillar_height,
                })
                .collect(),
            Phase::Garden if self.stand >= 0.99 => {
                let f = self.foot();
                let tall = self.n.page.tall;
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
                        z: f[2] + self.n.page.spout_out,
                        r: 0.35,
                        y0: 0.45 * tall,
                        y1: 0.78 * tall,
                    },
                ]
                .into_iter()
                // and the platforms he cannot step onto from where his feet are
                .chain(self.terrain.solids(self.body.y))
                .collect()
            }
            _ => Vec::new(),
        }
    }

    /// The eye follows (`accord_world::eye`): the right stick and R3 move it, it rides the ground
    /// Hum stands on, and rises in a fight; then the left stick's frame is taken from it, held while
    /// the stick holds its way (`accord_world::steer`). Before the fight and the walk, so that both
    /// read this step's view.
    pub(crate) fn follow(&mut self, hands: &Hands) {
        let threat = (self.phase == Phase::Garden)
            .then(|| self.combat.threat(&self.clock))
            .flatten();
        let solids = self.solids();
        let watch = Watch {
            look: hands.look,
            stick: hands.stick,
            recentre: hands.recentre,
            // R3 turns to what Drip points at: a danger, or the way on
            focus: threat.map(|t| t.at).or_else(|| self.beckons()),
            fight: threat.is_some(),
            sprint: hands.sprint,
            body: &self.body,
            run_speed: self.moves.run.run_speed,
            launch: self.moves.launch_of(Context::Ground),
            solids: &solids,
            middle: self.figure.middle,
        };
        self.follow.step(&self.n.view, &watch);
        let v = &self.n.view;
        let by_hand = hands.look[0].abs().max(hands.look[1].abs()) > v.look_dead;
        self.steer.step(
            hands.stick,
            self.follow.look[0],
            by_hand,
            v.latch_least,
            v.latch_within,
        );
    }

    /// Where the eye is: from straight above while the page lies flat, behind Hum once it stands.
    pub fn eye(&self, now: u64) -> Eye {
        let page = self.n.page;
        let closing = match self.phase {
            Phase::Dark | Phase::Wake | Phase::Walk | Phase::Hang => 0.0,
            Phase::Close => ease(secs(now - self.since) / self.n.time.close.max(0.1)),
            _ => 1.0,
        };
        let frame = page.frame + (page.close - page.frame) * closing;
        let m = self.mouth();
        let lip = self.lay(m);
        let hum = [self.body.x, self.body.z];
        // at first Hum is low on the page, the commotion above him; closing, the frame holds both
        // closing, it centres near Drip, Hum below him: `on_drip` of the way from Drip to Hum
        let cx = hum[0] + (lip[0] + (hum[0] - lip[0]) * page.on_drip - hum[0]) * closing;
        let cz = (hum[1] - page.frame * 0.22)
            + (lip[2] + (hum[1] - lip[2]) * page.on_drip - (hum[1] - page.frame * 0.22)) * closing;
        let fov = page.fov.to_radians();
        let height = frame * 0.5 / libm::tanf(fov * 0.5);
        let above = Eye {
            eye: [cx, height, cz + 0.001],
            look: [cx, 0.0, cz],
            up: [0.0, 0.0, -1.0],
            fov_deg: page.fov,
        };
        if self.stand <= 0.0 {
            return above;
        }
        if matches!(
            self.phase,
            Phase::Lie | Phase::River | Phase::Island | Phase::Song | Phase::Night | Phase::Dawn
        ) {
            let t = secs(now.saturating_sub(self.since));
            let rise = match self.phase {
                Phase::Lie => ease(t / self.evening.lie.max(0.1)),
                _ => 1.0,
            };
            let h = 4.0 + (self.evening.river_height - 4.0) * rise;
            return Eye {
                eye: [self.body.x, h, self.body.z + 6.0 + 10.0 * rise],
                look: [self.body.x, 0.0, self.body.z - 4.0 * rise],
                up: [0.0, 1.0, 0.0],
                fov_deg: self.evening.river_fov,
            };
        }
        let v = &self.n.view;
        // the reveal: as the page stands the eye looks up at the asters' heads, then settles
        let gaze = match self.phase {
            Phase::Rise => v.reveal_look * self.stand,
            Phase::Garden if !self.second => {
                v.reveal_look
                    * (1.0 - ease(secs(now.saturating_sub(self.since)) / v.reveal_settle.max(0.1)))
            }
            _ => 0.0,
        };
        // behind Hum, never inside a solid nor behind one
        let behind = self
            .follow
            .behind(v, &self.body, gaze, &self.solids(), self.figure.middle);
        let k = self.stand;
        let mix = |a: [f32; 3], b: [f32; 3]| {
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ]
        };
        let up = mix(above.up, behind.up);
        let l = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2])
            .sqrt()
            .max(1e-6);
        Eye {
            eye: mix(above.eye, behind.eye),
            look: mix(above.look, behind.look),
            up: [up[0] / l, up[1] / l, up[2] / l],
            fov_deg: above.fov_deg + (behind.fov_deg - above.fov_deg) * k,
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
        o.phase = Phase::Cave;
        o.stand = 1.0;
        o.follow.look = [0.0, 0.0];
        let p = o.cave.pillars[0];
        o.body.x = p[0] + 5.0;
        o.body.z = p[1];
        // walking at it for five seconds, the stick turned by the view as the eye follows him
        let mut out = Vec::new();
        for k in 0..300u64 {
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let walk = Hands {
                stick: accord_world::body::world_to_stick([dx / l, dz / l], o.steer.yaw()),
                ..Hands::default()
            };
            o.step(&walk, 1_000_000 + k * 800, &mut out);
            let (dx, dz) = (o.body.x - p[0], o.body.z - p[1]);
            assert!(
                (dx * dx + dz * dz).sqrt() >= 1.4 + 0.42 - 0.01,
                "inside the pillar at step {k}"
            );
        }
        // and he did come against it, and it sounded as he did
        let (dx, dz) = (o.body.x - p[0], o.body.z - p[1]);
        assert!((dx * dx + dz * dz).sqrt() < 1.4 + 0.42 + 0.3);
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Strike(st) if st.source == Source::Knock.id()))
        );
        // the eye wishes to be behind him, which is inside the pillar: it is not
        o.body.x = p[0];
        o.body.z = p[1] - 2.3;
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
        o.phase = Phase::Garden;
        o.stand = 1.0;
        // on the second disc, a lift on F
        let lift = o
            .terrain
            .platforms
            .iter()
            .position(|p| p.lift.is_some())
            .unwrap();
        let m = o.terrain.platforms[lift].shape.middle();
        let rest = o.terrain.platforms[lift].top;
        o.body.x = m[0];
        o.body.z = m[1];
        o.body.y = rest;
        o.harmony.cell = sonido_theory::Cell::major(11);
        let mut out = Vec::new();
        for k in 0..180u64 {
            o.step(&Hands::default(), 1_000_000 + k * 800, &mut out);
        }
        let (h, top) = (
            o.terrain.platforms[lift].lift.unwrap().1,
            o.terrain.platforms[lift].top,
        );
        assert!((top - (rest + h)).abs() < 0.05, "{top}");
        assert!(
            (o.body.y - top).abs() < 0.01,
            "he rode it up: {} {top}",
            o.body.y
        );
        // by the terrace's foot, the view looking away from it (east, a bearing of a quarter turn),
        // the eye would stand inside it: it does not
        let terrace = o
            .terrain
            .platforms
            .iter()
            .max_by(|a, b| a.top.total_cmp(&b.top))
            .unwrap()
            .shape;
        let accord_world::terrain::Shape::Disc { x, z, r } = terrace else {
            panic!("the terrace is a disc")
        };
        o.body.x = x + r + 1.0;
        o.body.z = z;
        o.body.y = 0.0;
        o.harmony.cell = sonido_theory::Cell::major(0);
        o.follow.look = [core::f32::consts::FRAC_PI_2, 0.0];
        let e = o.eye(2_000_000).eye;
        let (dx, dz) = (e[0] - x, e[2] - z);
        assert!(
            (dx * dx + dz * dz).sqrt() >= r,
            "the eye is in the terrace: {e:?}"
        );
    }
}
