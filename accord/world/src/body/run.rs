//! The body on the ground, after Super Mario Sunshine (its decompiled `MarioRun.cpp`): the speed
//! sought is the stick's push; it climbs toward it quickly and eases near the top (Sunshine's
//! `1.1 - v/43` an update: a curve aimed past the speed sought); turns get quicker as it goes
//! faster, so they stay tight at a run; easing the stick brakes, letting go slides a little
//! (Gameguy's); and pulled round past a right angle at speed, it skids, then turns the new way
//! (Gameguy's skid, the side somersault's moment). Its numbers are `content/body.toml`.

use serde::Deserialize;

use super::{Act, Body, DT, Motion, Moved, stick_to_world};
use crate::content::Content;

/// The ground's numbers, `[run]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// A run at the stick's full push, and a sprint, metres a second.
    pub run_speed: f32,
    pub sprint_speed: f32,
    /// From standing to a run in this long, and to a sprint in this long, seconds.
    pub full_s: f32,
    pub full_sprint_s: f32,
    /// The climb aims this far past the speed sought, so it is quick at first and eases near it.
    pub reach: f32,
    /// Easing the stick off, the speed comes down this fast, metres a second each second.
    pub brake: f32,
    /// Let go: this part of the speed is gone each step.
    pub stop_ease: f32,
    /// Standing, a turn this fast (radians a second), fading out by `pivot_below` (metres a
    /// second); past it this fast at a walk, rising to `turn_run` at a run; at a sprint no tighter
    /// than a circle `turn_radius_sprint` round.
    pub turn_slow: f32,
    pub pivot_below: f32,
    pub turn_walk: f32,
    pub turn_run: f32,
    pub turn_radius_sprint: f32,
    /// Nothing inside the stick's dead middle; a full run from `stick_full` out; between, the push
    /// raised to `stick_power`.
    pub stick_dead: f32,
    pub stick_full: f32,
    pub stick_power: f32,
}

/// The skid's numbers, `[skid]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Skid {
    /// The stick pulled round more than this (radians) from the way it goes, faster than `speed`.
    pub angle: f32,
    pub speed: f32,
    /// It brakes this hard, metres a second each second, and once slower than `turn_below` faces
    /// the stick's way, leaving at `leave`.
    pub brake: f32,
    pub turn_below: f32,
    pub leave: f32,
}

/// The body's moves, as `content/body.toml` gives them.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub run: Run,
    pub skid: Skid,
}

impl Moves {
    pub fn from_content(c: &Content) -> Result<Moves, String> {
        c.file("body.toml")
    }
}

impl Run {
    /// How fast the body turns at `speed`, radians a second: one curve with no step in it.
    #[must_use]
    pub fn turn_rate(&self, speed: f32) -> f32 {
        let pivot = self.turn_slow * (1.0 - speed / self.pivot_below.max(0.01)).max(0.0);
        let run = self.turn_walk
            + (self.turn_run - self.turn_walk) * (speed / self.run_speed.max(0.01)).min(1.0);
        let k = ((speed - self.run_speed) / (self.sprint_speed - self.run_speed).max(0.01))
            .clamp(0.0, 1.0);
        let sprint = speed / self.turn_radius_sprint.max(0.1);
        pivot.max(run * (1.0 - k) + sprint.min(run) * k)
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

impl Body {
    /// One step on the ground of a sixtieth of a second. `stick` is the left stick (x right, y
    /// down); `yaw` turns it into the world (0 on the page, the stick's frame when standing).
    pub fn step(&mut self, r: &Run, stick: [f32; 2], sprint: bool, yaw: f32) {
        let size = (stick[0] * stick[0] + stick[1] * stick[1]).sqrt();
        let mut want = 0.0;
        if size > r.stick_dead {
            let push = ((size - r.stick_dead) / (r.stick_full - r.stick_dead)).clamp(0.0, 1.0);
            let top = if sprint { r.sprint_speed } else { r.run_speed };
            want = libm::powf(push, r.stick_power) * top;
            // the stick's way in the world: up is the way the view looks
            let [wx, wz] = stick_to_world(stick, yaw);
            let turn = wrap(libm::atan2f(wx, -wz) - self.face);
            let most = r.turn_rate(self.speed) * DT;
            self.face += turn.clamp(-most, most);
        }
        if want > self.speed {
            // Sunshine's climb: aimed `reach` past the speed sought, timed to reach it in `full`
            let full = if sprint { r.full_sprint_s } else { r.full_s };
            let reach = r.reach.max(1.01);
            let tau = full.max(0.01) / libm::logf(reach / (reach - 1.0));
            self.speed = (self.speed + (reach * want - self.speed) * DT / tau).min(want);
        } else if want > 0.0 {
            self.speed = (self.speed - r.brake * DT).max(want);
        } else {
            self.speed -= self.speed * r.stop_ease;
            if self.speed < 0.01 {
                self.speed = 0.0;
            }
        }
        self.x += self.speed * libm::sinf(self.face) * DT;
        self.z -= self.speed * libm::cosf(self.face) * DT;
    }

    /// The skid: pulled round past `s.angle` faster than `s.speed`, the body brakes along the way
    /// it was going, then faces the stick's way. True while it skids (it has moved this step).
    pub(super) fn skid(&mut self, s: &Skid, r: &Run, m: &Motion, out: &mut Vec<Moved>) -> bool {
        let size = (m.stick[0] * m.stick[0] + m.stick[1] * m.stick[1]).sqrt();
        let to = (size > r.stick_dead).then(|| {
            let [wx, wz] = stick_to_world(m.stick, m.yaw);
            libm::atan2f(wx, -wz)
        });
        let t = match self.act {
            Act::Skid { t } => t,
            _ => match to {
                Some(to) if self.speed >= s.speed && wrap(to - self.face).abs() > s.angle => {
                    out.push(Moved::Skidded);
                    0.0
                }
                _ => return false,
            },
        };
        self.speed = (self.speed - s.brake * DT).max(0.0);
        self.x += self.speed * libm::sinf(self.face) * DT;
        self.z -= self.speed * libm::cosf(self.face) * DT;
        if self.speed < s.turn_below {
            if let Some(to) = to {
                self.face = to;
                self.speed = s.leave;
            }
            self.act = Act::Run;
        } else {
            self.act = Act::Skid { t: t + DT };
        }
        true
    }
}
