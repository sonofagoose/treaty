//! Hum's body. On the ground it runs as Super Mario Sunshine's does (`run.rs`), and skids when
//! pulled round at speed. In the air it stands on whatever holds it up (`terrain::Support`); a jump
//! forgives a moment late off an edge and a press a moment early before landing; a dodge dashes, a
//! blow knocks it back, and a fall into a gap lifts it back to where it last stood. What it is doing
//! (`Act`) and what happened to it (`Moved`) are for the light and the sounds. Its numbers are
//! `content/body.toml`, every one for the bench.

mod run;
#[cfg(test)]
mod tests;

pub use run::{Moves, Run, Skid};

use serde::Deserialize;

use crate::terrain::Support;

/// Steps after leaving an edge in which a jump still goes, and steps a jump pressed in the air is
/// kept for the landing: a tenth of a second each.
const COYOTE_STEPS: u8 = 6;
const BUFFER_STEPS: u8 = 6;
/// How far a body standing on something follows it down without leaving it, in metres a step.
const STICK_DOWN: f32 = 0.3;
/// Seconds a lift out of a gap takes.
const RESCUE_S: f32 = 0.8;
/// How fast a knock-back dies away, a second.
const PUSH_FADE: f32 = 6.0;
const DT: f32 = 1.0 / 60.0;

/// Hum's body under a chord: how fast, how hard gravity pulls (1 at home), how far a stop slides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub speed: f32,
    pub pull: f32,
    pub slide: f32,
}

impl Default for Feel {
    fn default() -> Feel {
        Feel {
            speed: 1.0,
            pull: 1.0,
            slide: 1.0,
        }
    }
}

/// The left stick's way in the world, turned by the view's `yaw` (0 on the page): the stick's x
/// right and y down, the world's x and z.
#[must_use]
pub fn stick_to_world(stick: [f32; 2], yaw: f32) -> [f32; 2] {
    let (c, s) = (libm::cosf(yaw), libm::sinf(yaw));
    [c * stick[0] - s * stick[1], s * stick[0] + c * stick[1]]
}

/// The stick that walks the way `way` in the world, as the view's `yaw` turns it: the turn back.
#[must_use]
pub fn world_to_stick(way: [f32; 2], yaw: f32) -> [f32; 2] {
    let (c, s) = (libm::cosf(yaw), libm::sinf(yaw));
    [c * way[0] + s * way[1], -s * way[0] + c * way[1]]
}

/// What moves a body in a step: the left stick (x right, y down) and the sprint; the yaw that turns
/// the stick into the world (0 on the page, the view's yaw when standing); and what the chord under
/// it makes of the body.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub stick: [f32; 2],
    pub sprint: bool,
    pub yaw: f32,
    pub feel: Feel,
}

/// A dodge: a dash this fast for this long, untouchable for a little less, and not again for a
/// while; and the face button it is on.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dodge {
    pub speed: f32,
    pub time: f32,
    pub iframes: f32,
    pub cooldown: f32,
    pub on: Face,
}

/// A face button, by where it sits.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Face {
    Right,
    Top,
}

/// How a step in the air ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    /// On its feet, coming down this fast.
    Ground(f32),
    /// Fallen into a gap: it is being lifted back to where it last stood.
    Lifted,
}

/// What the body is doing, for the light and the sounds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    Stand,
    Run,
    /// Skidding, this long so far.
    Skid {
        t: f32,
    },
    Air,
    Dash,
    Lifted,
}

/// What happened to the body in a step, for the sounds and the light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moved {
    /// Pulled round at speed: a skid began.
    Skidded,
}

/// Hum's body: where, how fast, and which way it faces (0 is up the page, -z); its height and how
/// fast it rises; and what it is doing.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub act: Act,
    pub x: f32,
    pub z: f32,
    pub speed: f32,
    pub face: f32,
    /// The height of its feet, and how fast they rise.
    pub y: f32,
    pub vy: f32,
    /// On something, and the steps left in which a jump still goes after leaving it.
    pub grounded: bool,
    coyote: u8,
    /// Steps a jump pressed in the air is kept for.
    buffered: u8,
    /// A dodge: its way, the seconds left of its dash, of its untouchability, and before the next.
    dash: [f32; 2],
    dash_left: f32,
    pub iframes: f32,
    cooldown: f32,
    /// A knock-back, metres a second, dying away.
    push: [f32; 2],
    /// Where it last stood on firm ground, and a lift back to it: from where, how far along.
    pub safe: [f32; 3],
    rescue: Option<([f32; 3], f32)>,
}

impl Default for Body {
    fn default() -> Body {
        Body {
            act: Act::Stand,
            x: 0.0,
            z: 0.0,
            speed: 0.0,
            face: 0.0,
            y: 0.0,
            vy: 0.0,
            grounded: true,
            coyote: 0,
            buffered: 0,
            dash: [0.0; 2],
            dash_left: 0.0,
            iframes: 0.0,
            cooldown: 0.0,
            push: [0.0; 2],
            safe: [0.0; 3],
            rescue: None,
        }
    }
}

impl Body {
    /// Leaves the ground for a jump `height` metres high and `air` seconds long at home, if it is
    /// on something or has only just left it. Pressed in the air, it is kept for the landing.
    pub fn jump(&mut self, height: f32, air: f32) -> bool {
        if self.rescue.is_some() {
            return false;
        }
        if !self.grounded && self.coyote == 0 {
            self.buffered = BUFFER_STEPS;
            return false;
        }
        self.vy = 4.0 * height / air.max(0.05);
        self.grounded = false;
        self.coyote = 0;
        self.buffered = 0;
        true
    }

    /// Whether a jump pressed in the air is waiting for the landing: the caller jumps on landing.
    #[must_use]
    pub fn jump_waiting(&self) -> bool {
        self.buffered > 0
    }

    /// A dodge along `way` (the world's x and z; none: the way it faces), unless one was too
    /// recent. True if it went.
    pub fn dodge(&mut self, way: [f32; 2], d: &Dodge) -> bool {
        if self.cooldown > 0.0 || self.rescue.is_some() {
            return false;
        }
        let l = (way[0] * way[0] + way[1] * way[1]).sqrt();
        self.dash = if l > 0.2 {
            [way[0] / l, way[1] / l]
        } else {
            [libm::sinf(self.face), -libm::cosf(self.face)]
        };
        self.face = libm::atan2f(self.dash[0], -self.dash[1]);
        self.dash_left = d.time;
        self.iframes = d.iframes;
        self.cooldown = d.cooldown;
        self.speed = self.speed.max(d.speed * 0.5);
        true
    }

    /// A blow: knocked back along `way` at `speed` metres a second, and off its feet a little.
    pub fn knock(&mut self, way: [f32; 2], speed: f32) {
        let l = (way[0] * way[0] + way[1] * way[1]).sqrt().max(1e-3);
        self.push = [way[0] / l * speed, way[1] / l * speed];
        if self.grounded {
            self.grounded = false;
            self.vy = 3.0;
        }
    }

    /// Being lifted back out of a gap.
    #[must_use]
    pub fn rescuing(&self) -> bool {
        self.rescue.is_some()
    }

    /// One step along the ground as `m` moves it, with a skid, a dodge's dash and a knock-back's
    /// push: the speeds as the chord makes them, a dodge `dodge_speed` fast. What happened goes to
    /// `out`.
    pub fn walk(&mut self, moves: &Moves, m: &Motion, dodge_speed: f32, out: &mut Vec<Moved>) {
        self.iframes = (self.iframes - DT).max(0.0);
        self.cooldown = (self.cooldown - DT).max(0.0);
        if self.rescue.is_some() {
            self.act = Act::Lifted;
            return;
        }
        let mut r = moves.run;
        r.run_speed *= m.feel.speed;
        r.sprint_speed *= m.feel.speed;
        r.stop_ease *= m.feel.slide;
        if self.dash_left > 0.0 {
            self.dash_left -= DT;
            self.x += self.dash[0] * dodge_speed * DT;
            self.z += self.dash[1] * dodge_speed * DT;
            self.act = Act::Dash;
        } else if !(self.grounded && self.skid(&moves.skid, &r, m, out)) {
            self.step(&r, m.stick, m.sprint, m.yaw);
            self.act = if !self.grounded {
                Act::Air
            } else if self.speed > 0.01 {
                Act::Run
            } else {
                Act::Stand
            };
        }
        if self.push[0] != 0.0 || self.push[1] != 0.0 {
            self.x += self.push[0] * DT;
            self.z += self.push[1] * DT;
            let k = libm::expf(-PUSH_FADE * DT);
            self.push = [self.push[0] * k, self.push[1] * k];
            if self.push[0].abs() + self.push[1].abs() < 0.05 {
                self.push = [0.0; 2];
            }
        }
    }

    /// One step up or down, over what holds it up, under `gravity`. Returns how it landed, if it
    /// did. On firm ground it keeps the place to be lifted back to.
    pub fn fall(&mut self, s: &Support, gravity: f32) -> Option<Landing> {
        if let Some((from, t)) = self.rescue {
            let t = t + DT / RESCUE_S;
            let k = t.min(1.0);
            let e = crate::ease(k);
            self.x = from[0] + (self.safe[0] - from[0]) * e;
            self.z = from[2] + (self.safe[2] - from[2]) * e;
            self.y = from[1]
                + (self.safe[1] - from[1]) * e
                + 2.0 * libm::sinf(k * core::f32::consts::PI);
            if t >= 1.0 {
                self.rescue = None;
                self.grounded = true;
                self.vy = 0.0;
                self.speed = 0.0;
            } else {
                self.rescue = Some((from, t));
            }
            return None;
        }
        if self.grounded {
            if s.y >= self.y - STICK_DOWN {
                // stand on it, riding it as it rises or sinks
                self.y = s.y;
                self.vy = 0.0;
                if s.void.is_none() {
                    self.safe = [self.x, self.y, self.z];
                }
                return None;
            }
            // walked off an edge
            self.grounded = false;
            self.coyote = COYOTE_STEPS;
            self.vy = 0.0;
        }
        self.coyote = self.coyote.saturating_sub(1);
        self.buffered = self.buffered.saturating_sub(1);
        self.vy -= gravity * DT;
        self.y += self.vy * DT;
        if s.void.is_some() && self.y <= s.y + 0.5 {
            self.rescue = Some(([self.x, self.y, self.z], 0.0));
            self.push = [0.0; 2];
            self.dash_left = 0.0;
            return Some(Landing::Lifted);
        }
        if self.y <= s.y && self.vy <= 0.0 {
            let came = -self.vy;
            self.y = s.y;
            self.vy = 0.0;
            self.grounded = true;
            self.push = [0.0; 2];
            if s.void.is_none() {
                self.safe = [self.x, self.y, self.z];
            }
            return Some(Landing::Ground(came));
        }
        None
    }
}
