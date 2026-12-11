//! A body's figure: its sizes, for everything that asks how big it is (the solids that stop it,
//! where a rider sits, where the eye looks at it, how high its hands reach), and what it is made
//! of for the light (rings, struts and a nose: a lantern). Content gives it, so that another
//! figure, a person of lines, is a file and its drawing, and nothing that moves the body changes.

mod breath;

use breath::Breathing;
pub use breath::{Breath, Voiced};

use serde::Deserialize;

use crate::body::{Act, Body, Flip, Moved, Moves};
use crate::content::Content;
use crate::solid;

/// A figure, as content gives it. Heights are over its feet, in metres.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// How tall it stands, and how far its skin is from its middle line: for the solids.
    pub tall: f32,
    pub reach: f32,
    /// Its middle: where the eye's line of sight and a tether meet it.
    pub middle: f32,
    /// Where a rider sits.
    pub perch: f32,
    /// How high its hands reach.
    pub hands: f32,
    /// Its shadow's radius on what is under it.
    pub shadow: f32,
    /// Level rings, from its feet up.
    pub ring: Vec<Ring>,
    /// Upright lines from its first ring to its last.
    pub struts: Struts,
    /// The way it faces.
    pub nose: Nose,
    /// How its moves show.
    pub pose: Moving,
    /// How its sound shows.
    pub breath: Breath,
}

/// A level ring of the figure: at this height, this wide.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ring {
    pub at: f32,
    pub radius: f32,
}

/// Struts from the first ring to the last: this many, the first turned this far round (radians).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Struts {
    pub count: u32,
    pub turn: f32,
}

/// A line out of the figure the way it faces, at this height, this long.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Nose {
    pub at: f32,
    pub length: f32,
}

impl Figure {
    pub fn from_content(c: &Content) -> Result<Figure, String> {
        c.file("figure.toml")
    }

    /// Its size against the solids.
    #[must_use]
    pub fn solid(&self) -> solid::Body {
        solid::Body {
            reach: self.reach,
            tall: self.tall,
        }
    }
}

/// How the figure stands now, for the light: where its feet are, the way it faces (a bearing, as a
/// body's face is), how far it leans forward and rolls aside and spins round (radians), all about a
/// point `pivot` over its feet, and how much it is squashed (its height times `squash`, its width
/// the other way); and as its sound has it, its `size`, and its width and height apart (`wide`,
/// `high`), each a part of itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub feet: [f32; 3],
    pub face: f32,
    pub lean: f32,
    pub roll: f32,
    pub spin: f32,
    pub squash: f32,
    pub pivot: f32,
    pub size: f32,
    pub wide: f32,
    pub high: f32,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            feet: [0.0; 3],
            face: 0.0,
            lean: 0.0,
            roll: 0.0,
            spin: 0.0,
            squash: 1.0,
            pivot: 0.5,
            size: 1.0,
            wide: 1.0,
            high: 1.0,
        }
    }
}

impl Pose {
    /// A way of the figure's own (x right, y up, z ahead) turned and squashed as it stands, in the
    /// world.
    #[must_use]
    pub fn turn(&self, v: [f32; 3]) -> [f32; 3] {
        let (s, w) = (
            self.tall(),
            self.size * self.wide / self.squash.max(0.1).sqrt(),
        );
        let v = [v[0] * w, v[1] * s, v[2] * w];
        let (c, n) = (libm::cosf(self.spin), libm::sinf(self.spin));
        let v = [c * v[0] + n * v[2], v[1], -n * v[0] + c * v[2]];
        // leaning forward the top goes ahead
        let (c, n) = (libm::cosf(self.lean), libm::sinf(self.lean));
        let v = [v[0], c * v[1] - n * v[2], n * v[1] + c * v[2]];
        // rolling aside the top goes right
        let (c, n) = (libm::cosf(self.roll), libm::sinf(self.roll));
        let v = [c * v[0] + n * v[1], -n * v[0] + c * v[1], v[2]];
        let (fs, fc) = (libm::sinf(self.face), libm::cosf(self.face));
        // right (cos, 0, sin), up, ahead (sin, 0, -cos)
        [fc * v[0] + fs * v[2], v[1], fs * v[0] - fc * v[2]]
    }

    /// How much of its own height it stands now.
    fn tall(&self) -> f32 {
        self.squash * self.size * self.high
    }

    /// A point of the figure's own (metres over its feet: x right, y up, z ahead) where it stands
    /// in the world.
    #[must_use]
    pub fn place(&self, p: [f32; 3]) -> [f32; 3] {
        let pivot = self.pivot * self.tall();
        let t = self.turn([p[0], p[1] - self.pivot, p[2]]);
        [
            self.feet[0] + t[0],
            self.feet[1] + pivot + t[1],
            self.feet[2] + t[2],
        ]
    }
}

/// How the moves show on the figure, `[pose]` in its file.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moving {
    /// Landing, it squashes to this part of its height at `land_full` metres a second of fall or
    /// more, less for less, and springs back over `land_spring_s` with no bounce.
    pub land_squash: f32,
    pub land_full: f32,
    pub land_spring_s: f32,
    /// Leaving the ground it stretches to this part.
    pub rise_stretch: f32,
    /// It leans into a turn by this much of the turn's pull, at most `lean_most`, eased
    /// `lean_ease` of the way each step; back by `skid_lean` in a skid; in toward the wall by
    /// `hang_tilt` hanging.
    pub turn_lean: f32,
    pub lean_most: f32,
    pub lean_ease: f32,
    pub skid_lean: f32,
    pub hang_tilt: f32,
}

/// The pose as the moves leave it, from what the body does and what happened to it: never from
/// where it is, so that a cut never jolts it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Poser {
    squash: f32,
    lean: f32,
    roll: f32,
    was_face: Option<f32>,
    /// A jump turning over: how, whether it spins, how long so far, and how long it is aloft.
    flip: Option<(Flip, bool, f32, f32)>,
    /// How its sound has it.
    breathing: Breathing,
}

impl Poser {
    /// One step: the pose of `figure`'s `body` after `moved`, under a pull of `gravity`, as it
    /// sounds `voiced`.
    pub fn step(
        &mut self,
        figure: &Figure,
        body: &Body,
        moves: &Moves,
        moved: &[Moved],
        gravity: f32,
        voiced: &Voiced,
    ) -> Pose {
        const DT: f32 = 1.0 / 60.0;
        let n = &figure.pose;
        if self.squash == 0.0 {
            self.squash = 1.0;
        }
        for m in moved {
            match *m {
                Moved::Jumped { row } => {
                    if let Some((_, j)) = moves.row(row) {
                        let up = body.vy.max(0.0) / gravity.max(0.1);
                        let aloft = up * (1.0 + 1.0 / j.fall.max(0.05).sqrt());
                        self.flip = Some((j.flip, j.spin, 0.0, aloft.max(0.1)));
                    }
                    self.squash = n.rise_stretch;
                }
                Moved::Landed { speed, .. } => {
                    let k = (speed / n.land_full.max(0.1)).min(1.0);
                    self.squash = 1.0 - (1.0 - n.land_squash) * k;
                    self.flip = None;
                }
                Moved::Caught | Moved::Climbed | Moved::Dropped => self.flip = None,
                _ => {}
            }
        }
        // the squash springs back, no bounce
        self.squash +=
            (1.0 - self.squash) * (1.0 - libm::expf(-3.0 * DT / n.land_spring_s.max(0.01)));
        // leaning: into a turn as it runs, back in a skid, in toward a wall it hangs from
        let turned = self
            .was_face
            .map_or(0.0, |w| crate::body::wrap(body.face - w))
            / DT;
        self.was_face = Some(body.face);
        let (lean, roll) = match body.act {
            Act::Skid { .. } => (-n.skid_lean, 0.0),
            Act::Hang { .. } => (n.hang_tilt, 0.0),
            _ => (
                0.0,
                (turned * body.speed * n.turn_lean).clamp(-n.lean_most, n.lean_most),
            ),
        };
        self.lean += (lean - self.lean) * n.lean_ease;
        self.roll += (roll - self.roll) * n.lean_ease;
        // a jump turning over through its time aloft
        let (mut over, mut aside, mut round) = (0.0, 0.0, 0.0);
        if let Some((flip, spins, t, aloft)) = self.flip {
            let t = t + DT;
            let k = (t / aloft).min(1.0);
            let turn = core::f32::consts::TAU * crate::ease(k);
            match flip {
                Flip::Forward => over = turn,
                Flip::Back => over = -turn,
                Flip::Side => aside = turn,
                Flip::None => {}
            }
            if spins {
                round = 2.0 * turn;
            }
            self.flip = Some((flip, spins, t, aloft));
        }
        // and as it sounds
        let grounded = matches!(body.act, Act::Stand | Act::Run | Act::Skid { .. });
        let b = self.breathing.step(
            &figure.breath,
            voiced,
            body.speed,
            moves.run.run_speed,
            grounded,
        );
        Pose {
            feet: [body.x, body.y + b.bob, body.z],
            face: body.face,
            lean: self.lean + over,
            roll: self.roll + aside,
            spin: round,
            squash: self.squash,
            pivot: figure.middle,
            size: b.size,
            wide: b.wide,
            high: b.high,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The figure as its file has it, its landing as Gameguy's.
    fn figure() -> Figure {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        let mut f = Figure::from_content(&crate::content::Content::load(dir).unwrap()).unwrap();
        f.pose.land_squash = 0.85;
        f.pose.land_full = 15.0;
        f.pose.land_spring_s = 0.25;
        f.middle = 0.6;
        f
    }

    #[test]
    fn at_rest_the_pose_places_the_figure_as_it_stands() {
        let p = Pose {
            feet: [1.0, 2.0, 3.0],
            face: 0.5,
            pivot: 0.6,
            ..Pose::default()
        };
        let head = p.place([0.0, 1.25, 0.0]);
        assert!((head[0] - 1.0).abs() < 1e-5 && (head[1] - 3.25).abs() < 1e-5);
        assert!((head[2] - 3.0).abs() < 1e-5, "{head:?}");
        let ahead = p.turn([0.0, 0.0, 1.0]);
        assert!((ahead[0] - libm::sinf(0.5)).abs() < 1e-5);
        assert!((ahead[2] + libm::cosf(0.5)).abs() < 1e-5, "{ahead:?}");
    }

    #[test]
    fn a_landing_squashes_and_springs_back_with_no_bounce() {
        let figure = figure();
        let moves = crate::body::tests_moves();
        let body = Body::default();
        let mut p = Poser::default();
        let landed = [Moved::Landed {
            speed: 15.0,
            row: None,
        }];
        let first = p
            .step(&figure, &body, &moves, &landed, 51.9, &Voiced::default())
            .squash;
        assert!(first < 0.9, "squashed: {first}");
        let mut last = first;
        for _ in 0..60 {
            let s = p
                .step(&figure, &body, &moves, &[], 51.9, &Voiced::default())
                .squash;
            assert!(s >= last && s <= 1.0, "{s} after {last}");
            last = s;
        }
        assert!(last > 0.999, "back: {last}");
    }
}
