//! The jumps, after Super Mario Sunshine (`MarioMove.cpp`'s `setStatusToJumping`, `MarioRun.cpp`'s
//! `jumpSlipEvents`, `MarioMove.cpp`'s `checkStickRotate`): every jump is a row of data on one
//! launch, and what the body is doing when B goes down picks the row, the most particular first:
//! against a wall a kick, in a skid a side somersault, the stick spun a spin, pulled round from
//! standing a backflip, landing at speed the next of a chain, else a plain jump. A row says how
//! high it goes standing and at a run, what of the speed it keeps or sets, which way it faces,
//! how it falls, whether the stick may steer it rising, whether a tap cuts it, and how it looks and
//! sounds. In the air the stick steers gently, as Sunshine's does.

use serde::Deserialize;

use super::{
    Act, BUFFER_STEPS, Body, DT, Motion, Moved, Moves, Run, STICK_MEMORY, stick_to_world, wrap,
};

/// The air, `[air]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Air {
    /// The pull at home, metres a second each second (a chord makes it lighter or heavier).
    pub gravity: f32,
    /// A tap (B let go while rising) peaks at this part of the jump's height.
    pub tap: f32,
    /// The speed kept each step in the air.
    pub keep: f32,
    /// The stick adds this along its way and takes this pulling against it (metres a second each
    /// second), up to `most` of a run, never slowing a faster leap; it bends the way at most `turn`
    /// radians a second.
    pub push: f32,
    pub brake: f32,
    pub most: f32,
    pub turn: f32,
    /// Falling no faster than this, metres a second.
    pub fall_most: f32,
    /// The arc: slower than `float_below` metres a second up or down, near a jump's top, the pull
    /// is `float` of itself; falling faster, `fall` of itself (Gameguy's 0.75 and 1.25, under his
    /// "heights are perfect"; 1 and 1, a plain arc, as slice B2 has it).
    pub float: f32,
    pub float_below: f32,
    pub fall: f32,
}

/// When each kind of jump goes, `[when]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct When {
    /// A chain: B within `chain_s` of landing from a jump, at `chain_speed` of a run or more.
    pub chain_s: f32,
    pub chain_speed: f32,
    /// A side somersault: B in a skid or within `skid_s` of one.
    pub skid_s: f32,
    /// A spin: the stick pushed `spun_push` or more, sweeping one way through `spun_sweep`
    /// radians within `spun_s`.
    pub spun_push: f32,
    pub spun_sweep: f32,
    pub spun_s: f32,
    /// A backflip: slower than `still`, the stick pulled more than `turned_angle` round from the
    /// way it faces, B within `turned_s` of it.
    pub turned_angle: f32,
    pub turned_s: f32,
    pub still: f32,
    /// A wall kick: B within `wall_s` of meeting a wall at least `kick_wall` tall in the air; such
    /// a wall slows a fall down it to `slide_fall`.
    pub wall_s: f32,
    pub kick_wall: f32,
    pub slide_fall: f32,
}

/// What the body must be doing for a jump to go.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Context {
    Ground,
    Chain,
    Skid,
    Spun,
    Turned,
    Wall,
}

/// Which way a jump faces.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    Keep,
    Stick,
    Away,
}

/// How a jump turns over, for the light.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Flip {
    None,
    Forward,
    Back,
    Side,
}

/// A jump, as content gives it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Jump {
    /// What the body must be doing, and for a chain, the jump it lands from (its name).
    pub when: Context,
    #[serde(default)]
    pub after: Option<String>,
    /// Tried before the rows under it.
    pub priority: u32,
    /// How high it goes at home standing, and at a run, metres.
    pub rise: f32,
    pub run_rise: f32,
    /// The part of the speed it keeps; or, if set, the speed it leaves at, a part of a run (less
    /// than nought: backward).
    pub keep: f32,
    #[serde(default)]
    pub forward: Option<f32>,
    pub face: Facing,
    /// The part of the pull it falls by once past its top.
    pub fall: f32,
    /// The stick may not steer it until its top.
    pub steer_after_top: bool,
    /// A tap cuts it short.
    pub cut: bool,
    /// How it looks and sounds: its turn over, a spin, and the note of the chord (0 its root up).
    pub flip: Flip,
    pub spin: bool,
    pub tone: u8,
}

impl Body {
    /// B went down. Hanging, it climbs. Otherwise the first jump by priority whose context holds
    /// goes; in the air with none, the press is kept for the landing. True if it jumped.
    pub fn jump(&mut self, mv: &Moves, m: &Motion, out: &mut Vec<Moved>) -> bool {
        if self.rescue.is_some() {
            return false;
        }
        if self.hang.is_some() {
            self.climb(mv, out);
            return true;
        }
        let ground = self.grounded || self.coyote > 0;
        let w = &mv.when;
        let mut rows: Vec<(usize, &str, &Jump)> = mv
            .jumps
            .iter()
            .enumerate()
            .map(|(i, (k, j))| (i, k.as_ref(), j))
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.2.priority));
        for (i, _, row) in rows {
            let holds = match row.when {
                Context::Ground => ground,
                Context::Chain => {
                    ground
                        && self.speed >= w.chain_speed * mv.run.run_speed
                        && self.landed.is_some_and(|(r, t)| {
                            t <= w.chain_s && mv.row(r).map(|x| x.0) == row.after.as_deref()
                        })
                }
                Context::Skid => {
                    ground && (matches!(self.act, Act::Skid { .. }) || self.since_skid <= w.skid_s)
                }
                Context::Spun => ground && self.spun(w),
                Context::Turned => {
                    ground && self.speed < w.still && self.pulled.is_some_and(|t| t <= w.turned_s)
                }
                Context::Wall => {
                    !self.grounded
                        && self
                            .wall
                            .is_some_and(|(_, tall, t)| t <= w.wall_s && tall >= w.kick_wall)
                }
            };
            if holds {
                self.launch(mv, i, row, m, out);
                return true;
            }
        }
        if !ground {
            self.buffered = BUFFER_STEPS;
        }
        false
    }

    /// Off the ground on `row`: its height by the speed it leaves at (Sunshine's launch, a part of
    /// the forward speed added), its way, its speed.
    fn launch(&mut self, mv: &Moves, i: usize, row: &Jump, m: &Motion, out: &mut Vec<Moved>) {
        let g = mv.air.gravity;
        let k = (self.speed.abs() / mv.run.run_speed.max(0.1)).clamp(0.0, 1.0);
        let (stand, run) = ((2.0 * g * row.rise).sqrt(), (2.0 * g * row.run_rise).sqrt());
        let v = stand + (run - stand) * k;
        match row.face {
            Facing::Keep => {}
            Facing::Stick => {
                let size = (m.stick[0] * m.stick[0] + m.stick[1] * m.stick[1]).sqrt();
                if size > mv.run.stick_dead {
                    let [wx, wz] = stick_to_world(m.stick, m.yaw);
                    self.face = libm::atan2f(wx, -wz);
                }
            }
            Facing::Away => {
                if let Some((n, _, _)) = self.wall {
                    self.face = libm::atan2f(n[0], -n[1]);
                }
            }
        }
        self.speed = match row.forward {
            Some(f) => f * mv.run.run_speed,
            None => self.speed * row.keep,
        };
        if row.when == Context::Wall {
            out.push(Moved::Kicked);
        }
        let pull = g * m.feel.pull;
        self.vy = v;
        self.grounded = false;
        self.coyote = 0;
        self.buffered = 0;
        self.row = Some(i);
        self.held = m.jump_held;
        self.from_y = self.y;
        self.tap_top = if row.cut {
            mv.air.tap * v * v / (2.0 * pull.max(0.1))
        } else {
            f32::MAX
        };
        self.fall_part = row.fall;
        self.locked = row.steer_after_top;
        self.landed = None;
        self.wall = None;
        self.since_skid = f32::MAX;
        self.pulled = None;
        self.act = Act::Jump { row: i, t: 0.0 };
        out.push(Moved::Jumped { row: i });
    }

    /// One step in the air: it keeps most of its speed, and the stick steers it gently.
    pub(super) fn air(&mut self, a: &super::Air, r: &Run, m: &Motion) {
        self.speed *= a.keep;
        let size = (m.stick[0] * m.stick[0] + m.stick[1] * m.stick[1]).sqrt();
        if size > r.stick_dead && !self.locked {
            let push = ((size - r.stick_dead) / (r.stick_full - r.stick_dead)).clamp(0.0, 1.0);
            let [wx, wz] = stick_to_world(m.stick, m.yaw);
            let diff = wrap(libm::atan2f(wx, -wz) - self.face);
            let along = libm::cosf(diff) * push;
            if along > 0.0 {
                let most = (a.most * r.run_speed).max(self.speed);
                self.speed = (self.speed + a.push * along * DT).min(most);
            } else if self.speed > 0.0 {
                self.speed = (self.speed + a.brake * along * DT).max(0.0);
            }
            let turn = a.turn * push * DT;
            self.face += diff.clamp(-turn, turn);
        }
        self.x += self.speed * libm::sinf(self.face) * DT;
        self.z -= self.speed * libm::cosf(self.face) * DT;
    }

    /// The step's stick, remembered: its way while pushed (for a spin), and how long it has been
    /// pulled round from standing (for a backflip); and the other clocks the jumps read.
    pub(super) fn watch_stick(&mut self, w: &When, r: &Run, m: &Motion) {
        let size = (m.stick[0] * m.stick[0] + m.stick[1] * m.stick[1]).sqrt();
        self.ways[self.way_at] = if size >= w.spun_push {
            libm::atan2f(m.stick[0], -m.stick[1])
        } else {
            f32::NAN
        };
        self.way_at = (self.way_at + 1) % STICK_MEMORY;
        let pulled = size > r.stick_dead && self.speed < w.still && {
            let [wx, wz] = stick_to_world(m.stick, m.yaw);
            wrap(libm::atan2f(wx, -wz) - self.face).abs() > w.turned_angle
        };
        self.pulled = if pulled {
            Some(self.pulled.map_or(0.0, |t| t + DT))
        } else {
            None
        };
        self.since_skid = if matches!(self.act, Act::Skid { .. }) {
            0.0
        } else {
            self.since_skid + DT
        };
        self.landed = self.landed.map(|(r, t)| (r, t + DT));
        self.wall = self.wall.map(|(n, tall, t)| (n, tall, t + DT));
        self.catch_rest = (self.catch_rest - DT).max(0.0);
    }

    /// Whether the stick has swept one way through a spin within the window, pushed all along: a
    /// reversal through the stick's middle (a skid's throw) breaks the sweep, so it is no spin.
    fn spun(&self, w: &When) -> bool {
        let n = ((w.spun_s / DT) as usize).clamp(2, STICK_MEMORY);
        let mut sum = 0.0f32;
        let mut most = 0.0f32;
        let mut last: Option<f32> = None;
        for k in 0..n {
            let at = (self.way_at + STICK_MEMORY - n + k) % STICK_MEMORY;
            let a = self.ways[at];
            if a.is_nan() {
                sum = 0.0;
                last = None;
                continue;
            }
            if let Some(l) = last {
                let d = wrap(a - l);
                if sum != 0.0 && d.signum() != sum.signum() && d.abs() > 0.05 {
                    sum = 0.0;
                }
                sum += d;
                most = most.max(sum.abs());
            }
            last = Some(a);
        }
        most >= w.spun_sweep
    }
}
