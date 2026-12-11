//! The eye that follows a body, as Tears of the Kingdom's camera and Gameguy's did.
//!
//! The hand moves it: the right stick turns it round the body and moves it along one dial, from
//! low at the body's feet looking up, through the walking view, to high over the land looking down
//! (`dial.rs`), read as Gameguy read it (`hand.rs`). R3 brings it in behind the body, or round to
//! face a danger. By itself it never swings round unless content asks (`follow_rate`); the body
//! pulls it round a little as it runs across it, like a camera on a string (`drag`). It rides on
//! the ground the body stands on, and on the body's own height only past `band_up`, so a jump
//! never bobs it. A solid between them pulls it in at once, and it goes back out only while a stick
//! moves. In a fight and in a long fall the dial rises, once the hand has rested. Its numbers are a
//! game's (`View`, read from content).
//!
//! The view's turn is a bearing, as a body's face is: 0 up the page (-z), growing clockwise seen
//! from above. So the left stick read in the view (`body::stick_to_world`) walks the way the eye
//! looks, and the view turns right as its bearing grows.

mod dial;
mod hand;
#[cfg(test)]
mod tests;

pub use dial::{Key, at as dial_at};

use serde::Deserialize;

use crate::body::Body;
use crate::ease;
use crate::solid::{self, Solid};

const DT: f32 = 1.0 / 60.0;

/// Where the eye is, for the light.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    pub up: [f32; 3],
    pub fov_deg: f32,
}

/// How the eye follows.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// The walking view, the dial's middle: the eye `back` behind and `up` over the ground, looking
    /// `aim` radians over level, `fov` degrees wide, `shoulder` to the right.
    pub back: f32,
    pub up: f32,
    pub aim: f32,
    pub fov: f32,
    pub shoulder: f32,
    /// The dial goes round a point this high over the ground the body stands on.
    pub pivot: f32,
    /// Past this far up the dial the shoulder folds away, gone by its top.
    pub shoulder_fold: f32,
    /// Past this far up the dial the place lies down toward the page, flat at its top (Morgan,
    /// 2026-11-25: the page at the top of the right stick's dial).
    pub page_from: f32,
    /// The reveal (the play's): as the page stands the eye looks `reveal_look` up at the asters'
    /// heads; then in the Garden it turns to the first landmark in `reveal_turn` seconds, up the
    /// dial to `reveal_dial` and looking `reveal_gaze` higher, so that it stands whole in the frame
    /// with Hum before it; passes each of the others in `reveal_pass`; holds `reveal_hold` on the
    /// last, the nearest; and comes in behind him in `reveal_in`.
    pub reveal_look: f32,
    pub reveal_dial: f32,
    pub reveal_gaze: f32,
    pub reveal_turn: f32,
    pub reveal_pass: f32,
    pub reveal_hold: f32,
    pub reveal_in: f32,
    /// Gameguy's swing in behind where the body goes, once the right stick has rested
    /// `follow_after` steps (nought: never, as Tears of the Kingdom's camera).
    pub follow_rate: f32,
    pub follow_sprint: f32,
    pub follow_after: u32,
    pub follow_within: f32,
    pub follow_ease_in: u32,
    /// The camera on a string: this part of the body's pull round it as it runs across the view,
    /// at most `trail_most` radians a second, and none as it runs at the eye.
    pub drag: f32,
    pub trail_most: f32,
    pub run_back: f32,
    pub run_up: f32,
    pub run_wider: f32,
    pub view_run_ease: f32,
    pub wheel_after: f32,
    /// How far the eye keeps off a solid's skin, so that the screen's near edge never slices it.
    pub clear: f32,
    /// The right stick, as Gameguy read it: nothing inside its dead middle; past it the push
    /// raised to `look_power`, so a small push is fine and a full one fast; turning the view at
    /// most `turn_most` radians a second and moving it along the dial at most `dial_most` a
    /// second; the rate easing `look_ease` of the way to what the stick asks each step; the dial
    /// slowing over its last `dial_soft` part toward either end.
    pub look_dead: f32,
    pub look_power: f32,
    pub turn_most: f32,
    pub dial_most: f32,
    pub look_ease: f32,
    pub dial_soft: f32,
    /// The stick pushed left turns the view left and pushed up looks up; either reversed if set.
    pub invert_turn: bool,
    pub invert_tilt: bool,
    /// The ground the eye rides on: what the body last stood on, and the body's own height only
    /// past `band_up` over it or `band_down` under it, eased `anchor_ease` of the way each step, at
    /// once past `anchor_snap`.
    pub band_up: f32,
    pub band_down: f32,
    pub anchor_ease: f32,
    pub anchor_snap: f32,
    /// Pulled in by a solid, the eye goes back out this many metres a second while a stick moves,
    /// and this many while none does.
    pub return_rate: f32,
    pub return_idle: f32,
    /// R3: the view in behind the body in this many seconds; facing a danger, the dial here.
    pub recentre_s: f32,
    pub focus_dial: f32,
    /// The dial's floors, once the right stick has rested `floors_after` steps, easing in over
    /// `floors_ease_s`: in a fight at least `fight_floor` (rising over a second, lingering
    /// `fight_linger` steps once the danger has gone); falling faster than `fall_past` of a
    /// jump's launch, at least `fall_floor`.
    pub fight_floor: f32,
    pub fight_linger: u32,
    pub fall_floor: f32,
    pub fall_past: f32,
    pub floors_after: u32,
    pub floors_ease_s: f32,
    /// The left stick keeps the frame it was set in (`crate::steer`): set at least this far, and
    /// held while within this of where it was set (Gameguy's 15°).
    pub latch_least: f32,
    pub latch_within: f32,
    /// The dial's keys besides the walking view, from low to high.
    pub dial: Vec<Key>,
}

/// What the eye takes in each step.
#[derive(Clone, Copy, Debug)]
pub struct Watch<'a> {
    /// The right stick and the left.
    pub look: [f32; 2],
    pub stick: [f32; 2],
    /// R3 pressed: in behind the body, or round to face `focus`.
    pub recentre: bool,
    pub focus: Option<[f32; 3]>,
    /// A danger near: the dial's fight floor.
    pub fight: bool,
    pub sprint: bool,
    pub body: &'a Body,
    pub run_speed: f32,
    /// How fast a jump leaves the ground, metres a second.
    pub launch: f32,
    pub solids: &'a [Solid],
    /// The body's middle over its feet: where the eye's line of sight meets it.
    pub middle: f32,
}

/// The eye's state, as the hand and the body leave it.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    /// The view's turn, a bearing (0 up the page, growing clockwise: the view turns right), and
    /// its place on the dial (the hand's: -1 low, 0 walking, 1 high).
    pub look: [f32; 2],
    /// How fast the hand is turning the view and moving the dial now, eased toward the stick.
    turn_v: f32,
    dial_v: f32,
    /// Steps since the right stick last moved, and how far the swing has eased in.
    rested: u32,
    follow_in: f32,
    /// How much of a run the view is pulled back for, eased.
    pub view_run: f32,
    /// The ground the eye rides on, once it has one, and what the body last stood on.
    anchor: Option<f32>,
    stood: Option<f32>,
    /// How far out along its line the eye stands: 1 where the dial puts it, less when a solid
    /// pulled it in.
    pull: f32,
    /// A swing (R3's, or a scene's): the bearing and the dial it set out from and goes to, how
    /// far along, and in how many seconds.
    turning: Option<([f32; 2], [f32; 2], f32, f32)>,
    /// The floors: how far each has risen, the fight's linger, and how far the hand lets them in.
    fight_view: f32,
    fight_after: u32,
    fall_view: f32,
    lifts_on: f32,
    /// Where the eye stood on the ground last step, for the string's pull.
    was: Option<[f32; 2]>,
}

impl Default for Follow {
    fn default() -> Follow {
        Follow {
            look: [0.0; 2],
            turn_v: 0.0,
            dial_v: 0.0,
            rested: 0,
            follow_in: 0.0,
            view_run: 0.0,
            anchor: None,
            stood: None,
            pull: 1.0,
            turning: None,
            fight_view: 0.0,
            fight_after: 0,
            fall_view: 0.0,
            lifts_on: 1.0,
            was: None,
        }
    }
}

/// `a` brought round to within half a turn of nought.
fn wrap(mut a: f32) -> f32 {
    while a > core::f32::consts::PI {
        a -= core::f32::consts::TAU;
    }
    while a < -core::f32::consts::PI {
        a += core::f32::consts::TAU;
    }
    a
}

impl Follow {
    /// One step of the eye.
    pub fn step(&mut self, v: &View, w: &Watch) {
        let body = w.body;
        // the hand, and the hand wins: taking the stick stops R3's swing, starts the dial from where
        // the view is, and keeps the floors off until it has rested
        let looking = hand::step(self, v, w.look);
        if looking {
            self.turning = None;
            if self.lifts_on > 0.0 {
                self.look[1] = self.dial(v);
                self.lifts_on = 0.0;
            }
        }
        self.rested = if looking {
            0
        } else {
            self.rested.saturating_add(1)
        };
        if self.rested > v.floors_after {
            self.lifts_on = (self.lifts_on + DT / v.floors_ease_s.max(0.01)).min(1.0);
        }
        // R3: in behind the body, or round to face the danger, the dial with it
        if w.recentre {
            let to = match w.focus {
                Some(f) => [libm::atan2f(f[0] - body.x, -(f[2] - body.z)), v.focus_dial],
                None => [body.face, 0.0],
            };
            self.turning = Some((self.look, to, 0.0, v.recentre_s));
        }
        if let Some((from, to, t, s)) = self.turning {
            let t = t + DT / s.max(0.05);
            let k = ease(t.min(1.0));
            self.look[0] = from[0] + wrap(to[0] - from[0]) * k;
            self.look[1] = from[1] + (to[1] - from[1]) * k;
            self.turning = (t < 1.0).then_some((from, to, t, s));
        }
        self.swing(v, w);
        self.trail(v, body);
        // the floors: a fight, and a fall faster than a jump ever lands
        if w.fight {
            self.fight_after = v.fight_linger;
            self.fight_view = (self.fight_view + DT).min(1.0);
        } else if self.fight_after > 0 {
            self.fight_after -= 1;
        } else {
            self.fight_view = (self.fight_view - DT).max(0.0);
        }
        let falling = !body.grounded && body.vy < -w.launch * v.fall_past;
        self.fall_view = if falling {
            (self.fall_view + DT / 0.4).min(1.0)
        } else {
            (self.fall_view - DT).max(0.0)
        };
        let want_run = body.speed / w.run_speed.max(0.1);
        self.view_run += (want_run - self.view_run) * v.view_run_ease;
        // the ground it rides on: what he last stood on, so that a jump never moves it, from disc to
        // disc as from the ground; his own height past the band over it or under it
        if body.grounded {
            self.stood = Some(body.y);
        }
        let stood = self.stood.unwrap_or(body.y);
        let want = if body.y < stood - v.band_down {
            body.y
        } else {
            stood + (body.y - stood - v.band_up).max(0.0)
        };
        self.anchor = Some(match self.anchor {
            Some(a) if (want - a).abs() <= v.anchor_snap => a + (want - a) * v.anchor_ease,
            _ => want,
        });
        // what stands between: in at once, back out only while a stick moves
        let middle = [body.x, body.y + w.middle, body.z];
        let wish = self.place(v, body, 1.0);
        let seen = solid::sight(w.solids, middle, wish, v.clear);
        let full = dist(wish, middle).max(1e-3);
        let can = (dist(seen, middle) / full).clamp(0.0, 1.0);
        if can < self.pull {
            self.pull = can;
        } else {
            let moving =
                looking || w.stick[0].abs().max(w.stick[1].abs()) > v.look_dead || body.speed > 0.5;
            let rate = if moving { v.return_rate } else { v.return_idle };
            let key = dial_at(v, self.dial(v));
            self.pull = (self.pull + rate * DT / key.far.max(1.0)).min(can);
        }
    }

    /// Gameguy's swing in behind where the body goes, once the right stick has rested (off when
    /// `follow_rate` and `follow_sprint` are nought).
    fn swing(&mut self, v: &View, w: &Watch) {
        let body = w.body;
        let going = body.speed;
        let following = self.rested > v.follow_after && going > 0.5 && self.turning.is_none();
        self.follow_in = if following {
            (self.follow_in + 1.0 / v.follow_ease_in.max(1) as f32).min(1.0)
        } else {
            0.0
        };
        if following {
            let gap = wrap(body.face - self.look[0]);
            let run = (going / w.run_speed).min(1.0);
            let rate = if w.sprint {
                v.follow_sprint
            } else {
                v.follow_rate * run
            };
            if gap.abs() < v.follow_within {
                self.look[0] += gap * rate * DT * ease(self.follow_in);
            }
        }
    }

    /// The camera on a string: as the body runs across the view, the eye's bearing turns a part
    /// of the way toward the body from where the eye stood; none as the body runs at the eye.
    fn trail(&mut self, v: &View, body: &Body) {
        let (fx, fz) = (libm::sinf(self.look[0]), -libm::cosf(self.look[0]));
        if let Some(e) = self.was
            && v.drag > 0.0
        {
            let to = libm::atan2f(body.x - e[0], -(body.z - e[1]));
            let (mx, mz) = (libm::sinf(body.face), -libm::cosf(body.face));
            let toward_eye = (-(mx * fx + mz * fz)).max(0.0);
            let fade = if body.speed > 0.5 {
                1.0 - toward_eye
            } else {
                0.0
            };
            let most = v.trail_most * DT;
            self.look[0] += (wrap(to - self.look[0]) * v.drag * fade).clamp(-most, most);
        }
        let key_back = self.back(v);
        let (fx, fz) = (libm::sinf(self.look[0]), -libm::cosf(self.look[0]));
        self.was = Some([body.x - fx * key_back, body.z - fz * key_back]);
    }

    /// The dial where the eye stands now: the hand's, raised by its floors as far as the hand lets
    /// them in.
    #[must_use]
    pub fn dial(&self, v: &View) -> f32 {
        let on = ease(self.lifts_on);
        let mut u = self.look[1];
        for floor in [
            v.fight_floor * ease(self.fight_view),
            v.fall_floor * ease(self.fall_view),
        ] {
            u = u.max(floor * on + u * (1.0 - on));
        }
        u.clamp(-1.0, 1.0)
    }

    /// How far behind the body the eye stands on the ground, with the run's pull-back.
    fn back(&self, v: &View) -> f32 {
        let k = dial_at(v, self.dial(v));
        k.far * libm::cosf(k.rise) + self.view_run * v.run_back
    }

    /// Where the eye stands, `pull` of the way out along its line.
    fn place(&self, v: &View, body: &Body, pull: f32) -> [f32; 3] {
        let u = self.dial(v);
        let k = dial_at(v, u);
        let back = (k.far * libm::cosf(k.rise) + self.view_run * v.run_back) * pull;
        let up = (k.far * libm::sinf(k.rise) + self.view_run * v.run_up) * pull;
        let (fx, fz) = (libm::sinf(self.look[0]), -libm::cosf(self.look[0]));
        let fold = if u > v.shoulder_fold {
            1.0 - ease((u - v.shoulder_fold) / (1.0 - v.shoulder_fold).max(0.01))
        } else {
            1.0
        };
        let shoulder = v.shoulder * fold * pull;
        let base = self.anchor.unwrap_or(body.y) + v.pivot;
        [
            body.x - fx * back - fz * shoulder,
            base + up,
            body.z - fz * back + fx * shoulder,
        ]
    }

    /// A scene's swing: round to the bearing and the dial of `to` in `seconds`, eased, as R3's.
    /// The hand taking the stick stops it.
    pub fn swing_to(&mut self, to: [f32; 2], seconds: f32) {
        self.turning = Some((self.look, to, 0.0, seconds));
    }

    /// The right stick taken for something else (the wheel): the view stops turning at once.
    pub fn let_go(&mut self) {
        self.turn_v = 0.0;
        self.dial_v = 0.0;
    }

    /// A cut: the view at `look`, the walking dial, nothing between, nothing remembered.
    pub fn snap(&mut self, look: [f32; 2]) {
        *self = Follow {
            look,
            ..Follow::default()
        };
    }

    /// The eye behind `body` as the view faces, looking `gaze` higher than the dial says; never
    /// inside one of `solids` nor behind one, as seen from the body's middle (`middle` over its
    /// feet).
    #[must_use]
    pub fn behind(&self, v: &View, body: &Body, gaze: f32, solids: &[Solid], middle: f32) -> Eye {
        let u = self.dial(v);
        let k = dial_at(v, u);
        let placed = self.place(v, body, self.pull);
        let from = [body.x, body.y + middle, body.z];
        let eye = solid::sight(solids, from, placed, v.clear);
        let pitch = k.aim - k.rise + gaze;
        let (fx, fz) = (libm::sinf(self.look[0]), -libm::cosf(self.look[0]));
        let (cp, sp) = (libm::cosf(pitch), libm::sinf(pitch));
        Eye {
            eye,
            look: [
                eye[0] + fx * cp * 10.0,
                eye[1] + sp * 10.0,
                eye[2] + fz * cp * 10.0,
            ],
            // turning toward the body's way as the view looks down, so that straight overhead the
            // picture never flips
            up: [-fx * sp, cp, -fz * sp],
            fov_deg: k.fov + v.run_wider * self.view_run,
        }
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
