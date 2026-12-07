//! The eye that follows a body: behind it as the view faces, a little to one side, never inside a
//! solid nor behind one. The right stick turns and tilts it; once the stick rests it swings in
//! behind where the body is going, faster the faster it goes, as Gameguy's did. Its numbers are a
//! game's (`View`, read from content).

use serde::Deserialize;

use crate::body::Body;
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
}

/// The eye's turn and tilt, as the hand and the body leave them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Follow {
    /// The view's turn and tilt.
    pub look: [f32; 2],
    /// Steps since the right stick last moved, and how far the follow has eased in.
    rested: u32,
    follow_in: f32,
    /// How much of a run the view is pulled back for, eased.
    pub view_run: f32,
}

/// Eased 0 to 1.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Follow {
    /// One step: the right stick `stick` turns and tilts the view; once it rests the view swings in
    /// behind where `body` is going, faster the faster it goes (`run_speed` its running speed);
    /// running at the screen leaves it where it is.
    pub fn step(&mut self, v: &View, stick: [f32; 2], sprint: bool, body: &Body, run_speed: f32) {
        self.look[0] += stick[0] * 2.5 / 60.0;
        self.look[1] = (self.look[1] - stick[1] * 1.5 / 60.0).clamp(-0.9, 1.4);
        self.rested = if stick[0].abs() + stick[1].abs() > 0.1 {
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

    /// The eye behind `body` as the view faces (-z turned by its yaw), a little to its right,
    /// looking `gaze` higher than the view's own tilt; pulled in along its line to the body's
    /// middle so that it is never inside one of `solids` nor behind one.
    #[must_use]
    pub fn behind(&self, v: &View, body: &Body, gaze: f32, solids: &[Solid]) -> Eye {
        let yaw = self.look[0];
        let pitch = self.look[1] - gaze;
        let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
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
            body.x + back[0] + right[0],
            rise + body.y,
            body.z + back[2] + right[2],
        ];
        let middle = [body.x, body.y + 0.6, body.z];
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
