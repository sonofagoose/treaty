//! The body up and down: it stands on what holds it up, riding it; off an edge it falls, exactly
//! (`y += vy·t − ½g·t²`, so a jump rises to its row's height and the reach table holds); B let go
//! while rising cuts the rise so the jump peaks at its tap's height (Gameguy's clamp); a spin falls
//! slower; a tall wall slows a fall down it; a ledge just missed is caught and climbed (Sunshine's
//! jump catch); a gap lifts it back to where it last stood; and a landing remembers its jump, for a
//! chain.

use serde::Deserialize;

use super::{
    Act, Body, COYOTE_STEPS, DT, Hang, Landing, Motion, Moved, Moves, RESCUE_S, STICK_DOWN,
    stick_to_world,
};
use crate::terrain::Support;

/// The catch, `[catch]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Catch {
    /// A ledge within this of the body's skin is caught, metres.
    pub reach: f32,
    /// It hangs this long, then climbs on.
    pub hold_s: f32,
    /// Let go or leapt from, no ledge is caught again for this long.
    pub rest_s: f32,
    /// Letting go pushes it off the wall this fast, metres a second.
    pub drop: f32,
}

/// What a step up or down takes: what holds the body up, the pull, the nearest ledge within reach
/// (or, hanging, the one it holds, if it still holds), its moves and the step's hands, and how high
/// its hands reach over its feet.
#[derive(Clone, Copy, Debug)]
pub struct Fall<'a> {
    pub support: Support,
    pub gravity: f32,
    pub ledge: Option<Ledge>,
    pub moves: &'a Moves,
    pub motion: &'a Motion,
    pub hands: f32,
}

/// A ledge: a platform's rim near the body, the way out of it, how high its top is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub platform: usize,
    pub top: f32,
    pub rim: [f32; 2],
    pub out: [f32; 2],
}

impl Body {
    /// One step up or down, as `f` says. Returns how it landed, if it did.
    pub fn fall(&mut self, f: &Fall, out: &mut Vec<Moved>) -> Option<Landing> {
        let (s, gravity, ledge, mv, m, hands) =
            (&f.support, f.gravity, f.ledge, f.moves, f.motion, f.hands);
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
        if let Some(h) = self.hang {
            self.hold(h, ledge, mv, m, hands, out);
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
        // B let go while rising: the rise cut so the jump peaks at its tap's height
        if self.held && !m.jump_held {
            self.held = false;
            if self.vy > 0.0 {
                let rem = self.tap_top - (self.y - self.from_y);
                self.vy = if rem > 0.0 {
                    self.vy.min((2.0 * gravity * rem).sqrt())
                } else {
                    0.0
                };
            }
        }
        if self.vy <= 0.0 {
            self.held = false;
            self.locked = false;
        }
        let falling = if self.vy < 0.0 { self.fall_part } else { 1.0 };
        let g = gravity
            * falling
            * if self.vy.abs() < mv.air.float_below {
                mv.air.float
            } else if self.vy < 0.0 {
                mv.air.fall
            } else {
                1.0
            };
        self.y += self.vy * DT - 0.5 * g * DT * DT;
        self.vy -= g * DT;
        // a tall wall met slows a fall down it; nothing falls faster than the air allows
        let sliding = self
            .wall
            .is_some_and(|(_, tall, t)| t <= 2.0 * DT && tall >= mv.when.kick_wall);
        let most = if sliding {
            mv.when.slide_fall
        } else {
            mv.air.fall_most
        };
        self.vy = self.vy.max(-most);
        // fallen far into a gap, with nothing over it to land on
        if s.void.is_some() && s.platform.is_none() && self.y <= s.y + 0.5 {
            self.rescue = Some(([self.x, self.y, self.z], 0.0));
            self.push = [0.0; 2];
            self.dash_left = 0.0;
            return Some(Landing::Lifted);
        }
        // a ledge just missed: falling, its top between the feet and the hands, facing it
        if let Some(l) = ledge
            && self.vy <= 0.0
            && self.catch_rest <= 0.0
            && l.top <= self.y + hands
            && l.top > self.y + mv.run.stick_dead.max(0.45)
        {
            let facing = [libm::sinf(self.face), -libm::cosf(self.face)];
            if facing[0] * l.out[0] + facing[1] * l.out[1] < 0.0 {
                self.hang = Some(Hang { ledge: l, t: 0.0 });
                self.y = l.top - hands;
                self.vy = 0.0;
                self.speed = 0.0;
                self.row = None;
                self.act = Act::Hang { t: 0.0 };
                out.push(Moved::Caught);
                return None;
            }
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
            out.push(Moved::Landed {
                speed: came,
                row: self.row,
            });
            self.landed = self.row.map(|r| (r, 0.0));
            self.row = None;
            self.fall_part = 1.0;
            self.wall = None;
            return Some(Landing::Ground(came));
        }
        None
    }

    /// A step hanging from a ledge: carried as it rises or sinks; climbed onto after a moment; let
    /// go if the stick pulls away or the ledge no longer holds.
    fn hold(
        &mut self,
        h: Hang,
        ledge: Option<Ledge>,
        mv: &Moves,
        m: &Motion,
        hands: f32,
        out: &mut Vec<Moved>,
    ) {
        let Some(l) = ledge.filter(|l| l.platform == h.ledge.platform) else {
            self.let_go(mv, out);
            return;
        };
        let size = (m.stick[0] * m.stick[0] + m.stick[1] * m.stick[1]).sqrt();
        if size > mv.run.stick_dead {
            let [wx, wz] = stick_to_world(m.stick, m.yaw);
            if (wx * l.out[0] + wz * l.out[1]) / size > 0.5 {
                self.let_go(mv, out);
                return;
            }
        }
        let t = h.t + DT;
        self.y = l.top - hands;
        self.vy = 0.0;
        if t >= mv.catch.hold_s {
            self.hang = Some(Hang { ledge: l, t });
            self.climb(mv, out);
        } else {
            self.hang = Some(Hang { ledge: l, t });
            self.act = Act::Hang { t };
        }
    }

    /// Up onto the ledge it holds.
    pub(super) fn climb(&mut self, mv: &Moves, out: &mut Vec<Moved>) {
        let Some(h) = self.hang.take() else {
            return;
        };
        let l = h.ledge;
        let inside = mv.catch.reach.max(0.3);
        self.x = l.rim[0] - l.out[0] * inside;
        self.z = l.rim[1] - l.out[1] * inside;
        self.y = l.top;
        self.vy = 0.0;
        self.speed = 0.0;
        self.grounded = true;
        self.act = Act::Stand;
        out.push(Moved::Climbed);
    }

    /// Off the ledge: pushed away from it, and none caught again for a while.
    fn let_go(&mut self, mv: &Moves, out: &mut Vec<Moved>) {
        if let Some(h) = self.hang.take() {
            self.push = [
                h.ledge.out[0] * mv.catch.drop,
                h.ledge.out[1] * mv.catch.drop,
            ];
        }
        self.catch_rest = mv.catch.rest_s;
        self.vy = 0.0;
        self.act = Act::Air;
        out.push(Moved::Dropped);
    }
}
