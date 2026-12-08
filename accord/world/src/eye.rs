//! The eye that follows a body: behind it as the view faces, a little to one side, never inside a
//! solid nor behind one. The right stick turns and tilts it as Gameguy's did (a dead middle, a
//! curve, an ease, soft ends); once the stick rests it swings in behind where the body is going,
//! faster the faster it goes. Its numbers are a game's (`View`, read from content).
//!
//! The view's turn is a bearing, as a body's face is: 0 up the page (-z), growing clockwise seen
//! from above. So the left stick read in the view (`body::stick_to_world`) walks the way the eye
//! looks, and the view turns right as its bearing grows.

use serde::Deserialize;

use crate::body::Body;
use crate::ease;
use crate::solid::{self, Solid};

/// Where the eye is, for the light.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    pub up: [f32; 3],
    pub fov_deg: f32,
}

/// How the eye follows.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub back: f32,
    pub up: f32,
    pub shoulder: f32,
    pub look_height: f32,
    pub fov: f32,
    pub reveal_look: f32,
    pub reveal_settle: f32,
    pub follow_rate: f32,
    pub follow_sprint: f32,
    pub follow_after: u32,
    pub follow_within: f32,
    pub follow_ease_in: u32,
    pub run_back: f32,
    pub run_up: f32,
    pub run_wider: f32,
    pub view_run_ease: f32,
    pub wheel_after: f32,
    /// How far the eye keeps off a solid's skin, so that the screen's near edge never slices it.
    pub clear: f32,
    /// The right stick, as Gameguy read it: nothing inside its dead middle; past it the push
    /// raised to `look_power`, so a small push is fine and a full one fast; turning the view at
    /// most `turn_most` and tilting it at most `tilt_most` radians a second; the rate easing
    /// `look_ease` of the way to what the stick asks each step; the tilt slowing over its last
    /// `tilt_soft` part toward either end.
    pub look_dead: f32,
    pub look_power: f32,
    pub turn_most: f32,
    pub tilt_most: f32,
    pub look_ease: f32,
    pub tilt_soft: f32,
    /// How far the view tilts up (the eye low, looking up) and down (high, looking down), radians.
    pub tilt_up: f32,
    pub tilt_down: f32,
    /// The stick pushed left turns the view left and pushed up looks up; either reversed if set.
    pub invert_turn: bool,
    pub invert_tilt: bool,
}

/// The eye's turn and tilt, as the hand and the body leave them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Follow {
    /// The view's turn, a bearing (0 up the page, growing clockwise: the view turns right), and
    /// its tilt (growing as the eye rises to look down).
    pub look: [f32; 2],
    /// How fast the hand is turning and tilting the view now, eased toward what the stick asks.
    turn_v: f32,
    tilt_v: f32,
    /// Steps since the right stick last moved, and how far the follow has eased in.
    rested: u32,
    follow_in: f32,
    /// How much of a run the view is pulled back for, eased.
    pub view_run: f32,
}

impl Follow {
    /// One step: the right stick `stick` turns and tilts the view; once it rests the view swings in
    /// behind where `body` is going, faster the faster it goes (`run_speed` its running speed);
    /// running at the screen leaves it where it is.
    pub fn step(&mut self, v: &View, stick: [f32; 2], sprint: bool, body: &Body, run_speed: f32) {
        let dt = 1.0 / 60.0;
        let rate = |push: f32| {
            let t = ((push.abs() - v.look_dead) / (1.0 - v.look_dead).max(1e-3)).clamp(0.0, 1.0);
            libm::powf(t, v.look_power).copysign(push)
        };
        let way = |invert: bool| if invert { -1.0 } else { 1.0 };
        // pushed right the view turns right (its bearing grows); pushed up (the stick's y below
        // nought) the eye comes down and looks up (its tilt shrinks)
        let want_turn = way(v.invert_turn) * rate(stick[0]) * v.turn_most;
        let want_tilt = way(v.invert_tilt) * rate(stick[1]) * v.tilt_most;
        self.turn_v += (want_turn - self.turn_v) * v.look_ease;
        self.tilt_v += (want_tilt - self.tilt_v) * v.look_ease;
        if want_turn == 0.0 && self.turn_v.abs() < 1e-3 {
            self.turn_v = 0.0;
        }
        if want_tilt == 0.0 && self.tilt_v.abs() < 1e-3 {
            self.tilt_v = 0.0;
        }
        self.look[0] += self.turn_v * dt;
        // the tilt slows over its last part toward either end
        let (low, high) = (-v.tilt_up, v.tilt_down);
        let room = if self.tilt_v > 0.0 {
            high - self.look[1]
        } else {
            self.look[1] - low
        };
        let soft = v.tilt_soft * (high - low);
        let mut tilt_v = self.tilt_v;
        if soft > 0.0 && room < soft {
            tilt_v *= (room / soft).max(0.1);
        }
        self.look[1] = (self.look[1] + tilt_v * dt).clamp(low, high);
        self.rested = if stick[0].abs() > v.look_dead || stick[1].abs() > v.look_dead {
            0
        } else {
            self.rested.saturating_add(1)
        };
        let going = body.speed;
        let following = self.rested > v.follow_after && going > 0.5;
        self.follow_in = if following {
            (self.follow_in + 1.0 / v.follow_ease_in.max(1) as f32).min(1.0)
        } else {
            0.0
        };
        if following {
            let mut gap = body.face - self.look[0];
            while gap > core::f32::consts::PI {
                gap -= core::f32::consts::TAU;
            }
            while gap < -core::f32::consts::PI {
                gap += core::f32::consts::TAU;
            }
            let run = (going / run_speed).min(1.0);
            let rate = if sprint {
                v.follow_sprint
            } else {
                v.follow_rate * run
            };
            let e = ease(self.follow_in);
            if gap.abs() < v.follow_within {
                self.look[0] += gap * rate / 60.0 * e;
            }
        }
        let want_run = going / run_speed.max(0.1);
        self.view_run += (want_run - self.view_run) * v.view_run_ease;
    }

    /// The right stick taken for something else (the wheel): the view stops turning at once.
    pub fn let_go(&mut self) {
        self.turn_v = 0.0;
        self.tilt_v = 0.0;
    }

    /// The eye behind `body` as the view faces (its bearing), a little to its right, looking
    /// `gaze` higher than the view's own tilt; pulled in along its line to the body's middle
    /// (`middle` over its feet) so that it is never inside one of `solids` nor behind one.
    #[must_use]
    pub fn behind(&self, v: &View, body: &Body, gaze: f32, solids: &[Solid], middle: f32) -> Eye {
        let yaw = self.look[0];
        let pitch = self.look[1] - gaze;
        // the view looks along its bearing, (s, -c); the eye stands behind that, its right (c, s)
        let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
        let back = [-s * v.back, 0.0, c * v.back];
        let right = [c * v.shoulder, 0.0, s * v.shoulder];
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
            body.x + back[0] + right[0],
            rise + body.y,
            body.z + back[2] + right[2],
        ];
        let middle = [body.x, body.y + middle, body.z];
        let eye = solid::sight(solids, middle, wish, v.clear);
        Eye {
            eye,
            look: [
                body.x + right[0],
                v.look_height + up_look + body.y,
                body.z + right[2],
            ],
            up: [0.0, 1.0, 0.0],
            fov_deg: v.fov + v.run_wider * self.view_run,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::stick_to_world;

    fn view() -> View {
        View {
            back: 4.5,
            up: 1.6,
            shoulder: 0.42,
            look_height: 1.0,
            fov: 60.0,
            reveal_look: 0.62,
            reveal_settle: 4.0,
            follow_rate: 1.1,
            follow_sprint: 1.6,
            follow_after: 45,
            follow_within: 2.2,
            follow_ease_in: 30,
            run_back: 3.0,
            run_up: 0.4,
            run_wider: 3.0,
            view_run_ease: 0.08,
            wheel_after: 0.33,
            clear: 0.5,
            look_dead: 0.15,
            look_power: 1.8,
            turn_most: 2.4,
            tilt_most: 1.9,
            look_ease: 0.24,
            tilt_soft: 0.15,
            tilt_up: 0.9,
            tilt_down: 1.4,
            invert_turn: false,
            invert_tilt: false,
        }
    }

    /// The eye's way into the screen on the ground, and the screen's right there.
    fn ways(f: &Follow) -> ([f32; 2], [f32; 2]) {
        let e = f.behind(&view(), &Body::default(), 0.0, &[], 0.6);
        let (dx, dz) = (e.look[0] - e.eye[0], e.look[2] - e.eye[2]);
        let l = (dx * dx + dz * dz).sqrt();
        let into = [dx / l, dz / l];
        // looking along `into` with up +y, the screen's right is into × up
        (into, [-into[1], into[0]])
    }

    fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
        a[0] * b[0] + a[1] * b[1]
    }

    #[test]
    fn the_left_stick_walks_the_way_the_eye_looks_at_any_turn() {
        for yaw in [0.0, 0.7, 1.571, 2.6, -1.2, 3.1] {
            let f = Follow {
                look: [yaw, 0.0],
                ..Follow::default()
            };
            let (into, right) = ways(&f);
            let up = stick_to_world([0.0, -1.0], yaw);
            let r = stick_to_world([1.0, 0.0], yaw);
            assert!(
                dot(up, into) > 0.999,
                "pushed up at {yaw}: {up:?}, the eye looks {into:?}"
            );
            assert!(
                dot(r, right) > 0.999,
                "pushed right at {yaw}: {r:?}, the right {right:?}"
            );
        }
    }

    #[test]
    fn the_right_stick_turns_and_tilts_the_view_the_way_it_is_pushed() {
        let (v, body) = (view(), Body::default());
        let mut f = Follow::default();
        let (into, _) = ways(&f);
        for _ in 0..20 {
            f.step(&v, [-1.0, 0.0], false, &body, 12.0);
        }
        let (turned, _) = ways(&f);
        let left = [into[1], -into[0]];
        assert!(
            dot(turned, left) > 0.2,
            "pushed left it looks left: {turned:?} from {into:?}"
        );
        let slope =
            |e: &Eye| (e.look[1] - e.eye[1]) / (e.look[0] - e.eye[0]).hypot(e.look[2] - e.eye[2]);
        let before = f.behind(&v, &body, 0.0, &[], 0.6);
        for _ in 0..20 {
            f.step(&v, [0.0, -1.0], false, &body, 12.0);
        }
        let after = f.behind(&v, &body, 0.0, &[], 0.6);
        assert!(
            slope(&after) > slope(&before) + 0.05,
            "pushed up it looks up: {} from {}",
            slope(&after),
            slope(&before)
        );
        // reversed, pushed left it looks right
        let v = View {
            invert_turn: true,
            ..view()
        };
        let mut f = Follow::default();
        for _ in 0..20 {
            f.step(&v, [-1.0, 0.0], false, &body, 12.0);
        }
        let (turned, _) = ways(&f);
        assert!(
            dot(turned, left) < -0.2,
            "inverted, pushed left it looks right"
        );
    }
}
