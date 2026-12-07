//! Hum's body among the solids, and the eye on him.

use accord_world::Family;
use accord_world::garden::Strike;
use accord_world::solid::{self, Solid};

use crate::{Hands, Phase, Play, Sound, ease, secs};

/// Hum's body as solids meet it: about as wide as he is drawn, and a metre tall.
const HUM_BODY: solid::Body = solid::Body {
    reach: 0.42,
    tall: 1.0,
};

/// How far the eye keeps off a solid's skin, so that the screen's near edge never slices it.
const EYE_CLEAR: f32 = 0.5;

/// Where the eye is, for the light.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    pub up: [f32; 3],
    pub fov_deg: f32,
}

impl Play {
    /// Hum on his legs, as the chord under him lets him: a jump, a step, a landing.
    pub(crate) fn walk(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let feel = self.garden.feel();
        let f = self.garden.faces;
        if hands.jump && self.body.jump(f.jump_height, f.jump_air) {
            self.done.jumps += 1;
        }
        if hands.sprint && hands.stick[0] * hands.stick[0] + hands.stick[1] * hands.stick[1] > 0.25
        {
            self.done.runs += 1;
        }
        let gravity = 8.0 * f.jump_height / (f.jump_air * f.jump_air).max(0.01);
        let (x0, z0) = (self.body.x, self.body.z);
        let landed = self.body.step_feeling(
            &self.legs,
            hands.stick,
            hands.sprint,
            self.look[0],
            feel.speed,
            feel.slide,
            feel.pull,
            gravity,
        );
        // solids stop him: the step is pushed out of whatever it would end inside, and what it went
        // in with is taken away; a touch sounds the solid as it begins, as hard as he came
        let asked = [self.body.x - x0, self.body.z - z0];
        let solids = self.solids();
        let met = solid::against(&solids, [x0, z0], asked, self.body.y, HUM_BODY);
        self.body.x = x0 + met.go[0];
        self.body.z = z0 + met.go[1];
        if met.against.is_some() {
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
                    source: 91,
                    ring: 0.0,
                }));
            }
        }
        self.touching = met.against.is_some();
        if let Some(speed) = landed {
            // landing: the chord's root under him, low and short, as hard as he came down
            let root = self.garden.chord().root;
            out.push(Sound::Strike(Strike {
                at: now,
                family: Family::Tone,
                note: root
                    .checked_down(sonido_theory::Note::OCTAVE)
                    .unwrap_or(root),
                gain: (speed / 60.0).min(0.08),
                dull: 0.0,
                source: 90,
                ring: 0.0,
            }));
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
            }
            _ => Vec::new(),
        }
    }

    /// The eye follows: the right stick turns and tilts it, and once the stick rests it swings in
    /// behind where Hum is going, as Gameguy's did.
    pub(crate) fn follow(&mut self, hands: &Hands) {
        self.look[0] += hands.look[0] * 2.5 / 60.0;
        self.look[1] = (self.look[1] - hands.look[1] * 1.5 / 60.0).clamp(-0.9, 1.4);
        // Gameguy's follow: once the right stick rests, the view swings in behind where Hum
        // is going, faster the faster he goes; running at the screen leaves it where it is
        let v = self.n.view;
        self.rested = if hands.look[0].abs() + hands.look[1].abs() > 0.1 {
            0
        } else {
            self.rested.saturating_add(1)
        };
        let going = self.body.speed;
        let following = self.rested > v.follow_after && going > 0.5;
        self.follow_in = if following {
            (self.follow_in + 1.0 / v.follow_ease_in.max(1) as f32).min(1.0)
        } else {
            0.0
        };
        if following {
            let mut gap = self.body.face - self.look[0];
            while gap > core::f32::consts::PI {
                gap -= core::f32::consts::TAU;
            }
            while gap < -core::f32::consts::PI {
                gap += core::f32::consts::TAU;
            }
            let run = (going / self.legs.run_speed).min(1.0);
            let rate = if hands.sprint {
                v.follow_sprint
            } else {
                v.follow_rate * run
            };
            let e = ease(self.follow_in);
            if gap.abs() < v.follow_within {
                self.look[0] += gap * rate / 60.0 * e;
            }
        }
        let want_run = going / self.legs.run_speed.max(0.1);
        self.view_run += (want_run - self.view_run) * v.view_run_ease;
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
                fov_deg: self.n.view.fov,
            };
        }
        let v = self.n.view;
        let yaw = self.look[0];
        // the reveal: as the page stands the eye looks up at the asters' heads, then settles
        let gaze = match self.phase {
            Phase::Rise => v.reveal_look * self.stand,
            Phase::Garden if !self.second => {
                v.reveal_look
                    * (1.0 - ease(secs(now.saturating_sub(self.since)) / v.reveal_settle.max(0.1)))
            }
            _ => 0.0,
        };
        let pitch = self.look[1] - gaze;
        let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
        // behind Hum as the view faces (-z turned by yaw), a little to his right
        let back = [s * v.back, 0.0, c * v.back];
        let right = [c * v.shoulder, 0.0, -s * v.shoulder];
        let rise = v.up + v.back * libm::sinf(pitch.max(0.0));
        let up_look = v.back * libm::tanf((-pitch).clamp(0.0, 1.2));
        let pull = v.run_back * self.view_run;
        let back = [
            back[0] * (1.0 + pull / v.back.max(0.1)),
            0.0,
            back[2] * (1.0 + pull / v.back.max(0.1)),
        ];
        let rise = rise + v.run_up * self.view_run;
        let wish = [
            self.body.x + back[0] + right[0],
            rise + self.body.y,
            self.body.z + back[2] + right[2],
        ];
        // never inside a solid nor behind one: pulled in along its line to Hum's middle
        let middle = [self.body.x, self.body.y + 0.6, self.body.z];
        let eye = solid::sight(&self.solids(), middle, wish, EYE_CLEAR);
        let behind = Eye {
            eye,
            look: [
                self.body.x + right[0],
                v.look_height + up_look + self.body.y,
                self.body.z + right[2],
            ],
            up: [0.0, 1.0, 0.0],
            fov_deg: v.fov + v.run_wider * self.view_run,
        };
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
        o.look = [0.0, 0.0];
        let p = o.cave.pillars[0];
        o.body.x = p[0] + 5.0;
        o.body.z = p[1];
        // walking at it for five seconds, the stick turned by the view as the eye follows him
        let mut out = Vec::new();
        for k in 0..300u64 {
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let (c, sn) = (libm::cosf(o.look[0]), libm::sinf(o.look[0]));
            let walk = Hands {
                stick: [(c * dx + sn * dz) / l, (-sn * dx + c * dz) / l],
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
                .any(|s| matches!(s, Sound::Strike(st) if st.source == 91))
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
}
