//! Hum's legs, carried from Gameguy (`game/src/world/world.zig`, the legs and the stick): two
//! stages, a quick start and then a climb to a run and a sprint, turns that arc at speed, and a
//! short slide when let go. Its numbers are `content/body.toml`, every one for the bench.

use serde::Deserialize;

use crate::content::Content;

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

/// What moves a body in a step: the left stick (x right, y down) and the sprint; the yaw that turns
/// the stick into the world (0 on the page, the view's yaw when standing); what the chord under it
/// makes of the body; and home's gravity.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub stick: [f32; 2],
    pub sprint: bool,
    pub yaw: f32,
    pub feel: Feel,
    pub gravity: f32,
}

/// The legs' numbers.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Legs {
    pub run_speed: f32,
    pub sprint_speed: f32,
    pub go_ease: f32,
    pub stop_ease: f32,
    pub quick_speed: f32,
    pub run_climb: f32,
    pub sprint_climb: f32,
    pub turn_slow: f32,
    pub turn_radius_run: f32,
    pub turn_radius_sprint: f32,
    pub stick_dead: f32,
    pub stick_full: f32,
    pub stick_power: f32,
}

impl Legs {
    pub fn from_content(c: &Content) -> Result<Legs, String> {
        c.file("body.toml")
    }
}

/// Hum's body on the ground: where, how fast, and which way it faces (0 is up the page, -z).
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub x: f32,
    pub z: f32,
    pub speed: f32,
    pub face: f32,
    /// Height off the ground, and how fast it is rising.
    pub y: f32,
    pub vy: f32,
}

impl Body {
    /// Leaves the ground for a jump `height` metres high and `air` seconds long at home. False if
    /// already in the air.
    pub fn jump(&mut self, height: f32, air: f32) -> bool {
        if self.y > 0.0 {
            return false;
        }
        self.vy = 4.0 * height / air.max(0.05);
        self.y = 0.001;
        true
    }

    /// One step of a sixtieth of a second, as `m` moves the body. Returns the speed of a landing.
    pub fn step_feeling(&mut self, legs: &Legs, m: Motion) -> Option<f32> {
        let Motion {
            stick,
            sprint,
            yaw,
            feel,
            gravity,
        } = m;
        let (speed, slide, pull) = (feel.speed, feel.slide, feel.pull);
        let mut l = *legs;
        l.run_speed *= speed;
        l.sprint_speed *= speed;
        l.stop_ease *= slide;
        self.step(&l, stick, sprint, yaw);
        if self.y > 0.0 {
            let dt = 1.0 / 60.0;
            self.vy -= gravity * pull * dt;
            self.y += self.vy * dt;
            if self.y <= 0.0 {
                let landed = -self.vy;
                self.y = 0.0;
                self.vy = 0.0;
                return Some(landed);
            }
        }
        None
    }

    /// One step of a sixtieth of a second. `stick` is the left stick (x right, y down); `yaw` turns
    /// it into the world (0 on the page, the view's yaw when standing).
    pub fn step(&mut self, legs: &Legs, stick: [f32; 2], sprint: bool, yaw: f32) {
        let dt = 1.0 / 60.0;
        let size = (stick[0] * stick[0] + stick[1] * stick[1]).sqrt();
        let mut want = 0.0;
        if size > legs.stick_dead {
            let push =
                ((size - legs.stick_dead) / (legs.stick_full - legs.stick_dead)).clamp(0.0, 1.0);
            let top = if sprint {
                legs.sprint_speed
            } else {
                legs.run_speed
            };
            want = libm::powf(push, legs.stick_power) * top;
            // the stick's way in the world: up is up the page, turned by the view
            let (c, s) = (libm::cosf(yaw), libm::sinf(yaw));
            let wx = c * stick[0] - s * stick[1];
            let wz = s * stick[0] + c * stick[1];
            let target = libm::atan2f(wx, -wz);
            let mut turn = target - self.face;
            while turn > core::f32::consts::PI {
                turn -= core::f32::consts::TAU;
            }
            while turn < -core::f32::consts::PI {
                turn += core::f32::consts::TAU;
            }
            let rate = if self.speed < 2.0 {
                legs.turn_slow
            } else {
                let k = ((self.speed - legs.run_speed)
                    / (legs.sprint_speed - legs.run_speed).max(0.001))
                .clamp(0.0, 1.0);
                let radius =
                    legs.turn_radius_run + (legs.turn_radius_sprint - legs.turn_radius_run) * k;
                self.speed / radius.max(0.1)
            };
            let most = rate * dt;
            self.face += turn.clamp(-most, most);
        }
        if want > self.speed {
            let quick = want.min(legs.quick_speed);
            if self.speed < quick {
                self.speed += (quick - self.speed) * legs.go_ease;
            } else {
                let climb = if self.speed >= legs.run_speed {
                    legs.sprint_climb
                } else {
                    legs.run_climb
                };
                self.speed = (self.speed + climb * dt).min(want);
            }
        } else {
            self.speed += (want - self.speed) * legs.stop_ease;
            if self.speed < 0.01 {
                self.speed = 0.0;
            }
        }
        self.x += self.speed * libm::sinf(self.face) * dt;
        self.z -= self.speed * libm::cosf(self.face) * dt;
    }
}
