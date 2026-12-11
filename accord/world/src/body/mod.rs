//! Hum's body, after Super Mario Sunshine (its decompiled source) and Gameguy. On the ground it runs
//! and skids (`run.rs`); B jumps, the jump picked by what it is doing, each jump a row of data
//! (`jump.rs`); in the air it falls exactly, a tap cuts the rise, a wall slows it and a ledge just
//! missed is caught (`fall.rs`); how high each jump goes is a table (`reach.rs`). A jump forgives a
//! moment late off an edge and a press a moment early before landing; a dodge dashes, a blow knocks
//! it back, and a fall into a gap lifts it back to where it last stood. What it is doing (`Act`)
//! and what happened to it (`Moved`) are for the light and the sounds. Its numbers are
//! `content/body.toml`, every one for the bench.

mod fall;
mod jump;
mod reach;
mod run;
#[cfg(test)]
mod tests;

/// The moves the tests run on, for tests outside the body.
#[cfg(test)]
pub(crate) fn tests_moves() -> Moves {
    tests::moves()
}

pub use fall::{Catch, Fall, Ledge};
pub use jump::{Air, Context, Facing, Flip, Jump, When};
pub use run::{Run, Skid};

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::content::Content;

/// Steps after leaving an edge in which a jump still goes, and steps a jump pressed in the air is
/// kept for the landing: a tenth of a second each.
const COYOTE_STEPS: u8 = 6;
const BUFFER_STEPS: u8 = 6;
/// How far a body standing on something follows it down without leaving it, in metres a step.
const STICK_DOWN: f32 = 0.3;
/// Seconds a lift out of a gap takes.
const RESCUE_S: f32 = 0.8;
/// How many steps of the stick the body remembers, for a spin.
const STICK_MEMORY: usize = 32;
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

/// `a` brought round to within half a turn of nought.
pub(crate) fn wrap(mut a: f32) -> f32 {
    while a > core::f32::consts::PI {
        a -= core::f32::consts::TAU;
    }
    while a < -core::f32::consts::PI {
        a += core::f32::consts::TAU;
    }
    a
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
/// the stick into the world (0 on the page, the stick's frame when standing); what the chord under
/// it makes of the body; and whether B is held (a jump let go early is a short hop).
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub stick: [f32; 2],
    pub sprint: bool,
    pub yaw: f32,
    pub feel: Feel,
    pub jump_held: bool,
}

/// The body's moves, as `content/body.toml` gives them: the run, the skid, the air, when each jump
/// goes, the jumps themselves by name, and the catch.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub run: Run,
    pub skid: Skid,
    pub air: Air,
    pub when: When,
    pub jumps: BTreeMap<String, Jump>,
    pub catch: Catch,
}

impl Moves {
    pub fn from_content(c: &Content) -> Result<Moves, String> {
        c.file("body.toml")
    }

    /// The jump at `i` among the rows, and its name.
    #[must_use]
    pub fn row(&self, i: usize) -> Option<(&str, &Jump)> {
        self.jumps.iter().nth(i).map(|(k, j)| (k.as_ref(), j))
    }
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
    /// With nothing threatening, the same press is a dash: this far, over this long, on top of
    /// whatever the legs do (Gameguy's, after Morgan: "dashes should actually cover some ground").
    pub dash: f32,
    pub dash_s: f32,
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
    /// Up in a jump, the row at `row` among the jumps, this long so far.
    Jump {
        row: usize,
        t: f32,
    },
    /// In the air with no jump: walked off an edge, or knocked.
    Air,
    /// Hanging from a ledge just missed, this long so far.
    Hang {
        t: f32,
    },
    Dash,
    Lifted,
}

/// What happened to the body in a step, for the sounds and the light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moved {
    /// Pulled round at speed: a skid began.
    Skidded,
    /// A jump, the row at `row`.
    Jumped {
        row: usize,
    },
    /// Came down this fast, from the jump at `row` if one.
    Landed {
        speed: f32,
        row: Option<usize>,
    },
    /// Kicked off a wall.
    Kicked,
    /// Caught a ledge, climbed onto it, or let it go.
    Caught,
    Climbed,
    Dropped,
}

/// A ledge held: the platform, where on its rim, which way out, how high its top.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hang {
    ledge: Ledge,
    t: f32,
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
    /// A throw: metres a second, on top of its legs, and the steps left of it.
    throw: [f32; 2],
    throw_steps: u32,
    /// Aloft, whether its one burst (a dash or a dodge) and its one leap (a throw) are spent;
    /// landing gives both back (Claude's call: without it, A tapped or the chord stepped again and
    /// again in the air carries it over any gap).
    burst_spent: bool,
    leap_spent: bool,
    /// Where it last stood on firm ground, and a lift back to it: from where, how far along.
    pub safe: [f32; 3],
    rescue: Option<([f32; 3], f32)>,
    /// The jump it is in (its row), B still held since it left, the height it left from, the
    /// height over that a tap peaks at, the part of the pull it falls by, and whether the stick
    /// may steer it yet.
    row: Option<usize>,
    held: bool,
    from_y: f32,
    tap_top: f32,
    fall_part: f32,
    locked: bool,
    /// The jump it last landed from and how long ago, for a chain.
    landed: Option<(usize, f32)>,
    /// How long since a skid, for the side somersault.
    since_skid: f32,
    /// The stick's way, a step at a time, while pushed (nought when not), for a spin; and how long
    /// it has been pulled round from standing, for a backflip.
    ways: [f32; STICK_MEMORY],
    way_at: usize,
    pulled: Option<f32>,
    /// A wall met in the air: which way out of it, how tall, how long ago.
    wall: Option<([f32; 2], f32, f32)>,
    /// A ledge held, and how long before another may be caught.
    hang: Option<Hang>,
    catch_rest: f32,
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
            throw: [0.0; 2],
            throw_steps: 0,
            burst_spent: false,
            leap_spent: false,
            safe: [0.0; 3],
            rescue: None,
            row: None,
            held: false,
            from_y: 0.0,
            tap_top: f32::MAX,
            fall_part: 1.0,
            locked: false,
            landed: None,
            since_skid: f32::MAX,
            ways: [0.0; STICK_MEMORY],
            way_at: 0,
            pulled: None,
            wall: None,
            hang: None,
            catch_rest: 0.0,
        }
    }
}

impl Body {
    /// Whether a jump pressed in the air is waiting for the landing: the caller jumps on landing.
    #[must_use]
    pub fn jump_waiting(&self) -> bool {
        self.buffered > 0
    }

    /// A dodge along `way` (the world's x and z; none: the way it faces), unless one was too
    /// recent. True if it went.
    pub fn dodge(&mut self, way: [f32; 2], d: &Dodge) -> bool {
        if self.cooldown > 0.0 || self.rescue.is_some() || self.burst_spent {
            return false;
        }
        self.burst_spent = !self.grounded;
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

    /// A blow: knocked back along `way` at `speed` metres a second, and off its feet a little (off
    /// a ledge it holds, too).
    pub fn knock(&mut self, way: [f32; 2], speed: f32) {
        let l = (way[0] * way[0] + way[1] * way[1]).sqrt().max(1e-3);
        self.push = [way[0] / l * speed, way[1] / l * speed];
        self.hang = None;
        self.row = None;
        if self.grounded {
            self.grounded = false;
            self.vy = 3.0;
        }
    }

    /// A dash along `way` (the world's x and z; none: the way it faces), as `d` has it, unless one
    /// was too recent: a throw on top of its legs, and no untouchability. True if it went.
    pub fn dash(&mut self, way: [f32; 2], d: &Dodge) -> bool {
        if self.cooldown > 0.0 || self.rescue.is_some() || self.burst_spent {
            return false;
        }
        self.burst_spent = !self.grounded;
        self.throw(way, d.dash, d.dash_s);
        self.cooldown = d.cooldown;
        true
    }

    /// Thrown along `way` (the world's x and z; none: the way it faces), `far` metres over
    /// `seconds`, on top of whatever its legs do.
    pub fn throw(&mut self, way: [f32; 2], far: f32, seconds: f32) {
        let l = (way[0] * way[0] + way[1] * way[1]).sqrt();
        let dir = if l > 0.2 {
            [way[0] / l, way[1] / l]
        } else {
            [libm::sinf(self.face), -libm::cosf(self.face)]
        };
        let steps = (seconds / DT).round().max(1.0);
        let speed = far / (steps * DT);
        self.throw = [dir[0] * speed, dir[1] * speed];
        self.throw_steps = steps as u32;
    }

    /// A leap: thrown as `throw` does, once while aloft. False if this leap's throw is spent.
    pub fn leap(&mut self, way: [f32; 2], far: f32, seconds: f32) -> bool {
        if self.leap_spent || self.rescue.is_some() {
            return false;
        }
        self.leap_spent = !self.grounded;
        self.throw(way, far, seconds);
        true
    }

    /// Falling faster than `from`, its fall is cushioned to `part` of what it was, once. True if
    /// it was.
    pub fn cushion(&mut self, part: f32, from: f32) -> bool {
        if self.grounded || self.vy >= -from {
            return false;
        }
        self.vy *= part;
        true
    }

    /// The platform of the ledge it hangs from, if it hangs.
    #[must_use]
    pub fn hanging(&self) -> Option<usize> {
        self.hang.map(|h| h.ledge.platform)
    }

    /// A wall met in the air, `out` the way out of it and `tall` its height: a wall kick may follow.
    pub fn touched(&mut self, out: [f32; 2], tall: f32) {
        if !self.grounded {
            self.wall = Some((out, tall, 0.0));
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
        if self.grounded {
            self.burst_spent = false;
            self.leap_spent = false;
        }
        if self.rescue.is_some() {
            self.act = Act::Lifted;
            return;
        }
        let mut r = moves.run;
        r.run_speed *= m.feel.speed;
        r.sprint_speed *= m.feel.speed;
        r.stop_ease *= m.feel.slide;
        self.watch_stick(&moves.when, &r, m);
        if self.hang.is_some() {
            // hanging: the stick pulling away lets go (`fall` holds the rest)
            return;
        }
        if self.dash_left > 0.0 {
            self.dash_left -= DT;
            self.x += self.dash[0] * dodge_speed * DT;
            self.z += self.dash[1] * dodge_speed * DT;
            self.act = Act::Dash;
        } else if !self.grounded {
            self.air(&moves.air, &r, m);
            self.act = match self.row {
                Some(row) => Act::Jump {
                    row,
                    t: match self.act {
                        Act::Jump { t, .. } => t + DT,
                        _ => 0.0,
                    },
                },
                None => Act::Air,
            };
        } else if !self.skid(&moves.skid, &r, m, out) {
            self.step(&r, m.stick, m.sprint, m.yaw);
            self.act = if self.speed > 0.01 {
                Act::Run
            } else {
                Act::Stand
            };
        }
        if self.throw_steps > 0 {
            self.x += self.throw[0] * DT;
            self.z += self.throw[1] * DT;
            self.throw_steps -= 1;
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
}
