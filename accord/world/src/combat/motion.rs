//! How the creatures move: wild ones roam or come for Hum within their leash, a wind-up follows him
//! with its aim until half a beat before it lands, a lunge flies and lands, the calm and the
//! tethered drift to him, the healed circle him.

use super::creature::Attack;
use super::{Combat, Creature, Out, Pack, State, Turn};

impl Combat {
    /// The creatures move: wild ones roam or come for Hum within their leash, a wind-up follows
    /// him with its aim until half a beat before it lands, a lunge flies and lands.
    pub(super) fn move_creatures(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        let half = t.clock.beat() / 2;
        for id in 0..pack.creatures.len() {
            let c = pack.creatures[id];
            let kind = self.n.kinds[c.kind].clone();
            match c.state {
                State::Wild => {
                    let want = if near(c.at, t.hum, kind.aggro_range)
                        && (t.hum[1] - c.home[1]).abs() < kind.aggro_height
                    {
                        toward(t.hum, c.at, kind.attack_range * 0.7)
                    } else {
                        [c.home[0], c.home[2]]
                    };
                    let to = leashed(c.home, want, kind.leash);
                    pack.creatures[id].at = walk(c.at, to, kind.walk_speed * t.dt);
                    pack.creatures[id].face = facing(c.at, t.hum);
                }
                State::WindUp { from, land, aim } => {
                    let land_at = t.clock.at(land);
                    // a ring gathers where it stands; a lunge and a line follow Hum until half a
                    // beat before they come down
                    let aim = match kind.attack {
                        Attack::Ring => c.at,
                        _ if t.now + half < land_at => t.hum,
                        _ => aim,
                    };
                    let target = line_end(&kind, c, aim);
                    let dist = flat(target, c.at);
                    let lead = ((dist / kind.lunge_speed.max(1.0)) * crate::RATE as f32) as u64;
                    if kind.attack != Attack::Ring {
                        pack.creatures[id].face = facing(c.at, aim);
                    }
                    if t.now + lead.min(half) >= land_at {
                        pack.creatures[id].state = State::Lunge {
                            land,
                            start: c.at,
                            aim: target,
                        };
                    } else {
                        pack.creatures[id].state = State::WindUp { from, land, aim };
                    }
                }
                State::Lunge { land, start, aim } => {
                    let land_at = t.clock.at(land);
                    let dist = flat(aim, start);
                    let lead = dist / kind.lunge_speed.max(1.0) * crate::RATE as f32;
                    let left = land_at.saturating_sub(t.now) as f32;
                    let k = if lead > 0.0 {
                        (1.0 - left / lead).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let at = [
                        start[0] + (aim[0] - start[0]) * k,
                        c.home[1],
                        start[2] + (aim[2] - start[2]) * k,
                    ];
                    pack.creatures[id].at = leashed_point(c.home, at, kind.leash + 2.0);
                    if t.now >= land_at {
                        let from = if kind.attack == Attack::Line {
                            start
                        } else {
                            aim
                        };
                        self.land(pack, id, land, from, aim, t, out);
                    }
                }
                State::Landing { land, from, aim } => {
                    self.settle(pack, id, land, from, aim, t, out);
                }
                State::Recover { until } => {
                    if t.clock.at(until) <= t.now {
                        pack.creatures[id].state = State::Wild;
                    }
                }
                State::Listening { .. } => {
                    // calm, it drifts toward Hum and stops a little short, on its own height
                    let to = leashed(c.home, toward(t.hum, c.at, 3.0), kind.leash);
                    pack.creatures[id].at = walk(c.at, to, kind.walk_speed * 0.5 * t.dt);
                    pack.creatures[id].face = facing(c.at, t.hum);
                }
                State::Lassoed { .. } => {
                    let to = toward(t.hum, c.at, 2.5);
                    pack.creatures[id].at = walk(c.at, to, kind.walk_speed * 1.5 * t.dt);
                    pack.creatures[id].at[1] += (t.hum[1] + 1.0 - c.at[1]) * (t.dt * 3.0).min(1.0);
                }
                State::Healed { .. } => orbit(&mut pack.creatures[id], t),
            }
        }
    }
}

/// Where a creature of `kind` at `c` aiming at `aim` comes to on its beat: for a line, on through
/// the aim and `through` metres past it, kept within reach of its home; anything else, the aim.
impl Combat {
    /// The line creature `c` draws on the ground, if its kind charges along one and it is winding
    /// up or charging: from where it stands, or set off, to its end past where it aims.
    #[must_use]
    pub fn line(&self, c: &Creature) -> Option<([f32; 3], [f32; 3])> {
        let kind = &self.n.kinds[c.kind];
        if kind.attack != Attack::Line {
            return None;
        }
        match c.state {
            State::WindUp { aim, .. } => Some((c.at, line_end(kind, *c, aim))),
            State::Lunge { start, aim, .. } => Some((start, aim)),
            _ => None,
        }
    }
}

pub(super) fn line_end(kind: &super::Kind, c: Creature, aim: [f32; 3]) -> [f32; 3] {
    if kind.attack != Attack::Line {
        return aim;
    }
    let (dx, dz) = (aim[0] - c.at[0], aim[2] - c.at[2]);
    let d = (dx * dx + dz * dz).sqrt().max(1e-4);
    let end = [
        aim[0] + dx / d * kind.through,
        aim[1],
        aim[2] + dz / d * kind.through,
    ];
    leashed_point(c.home, end, kind.leash + 2.0)
}

/// How far `p` is from the way `a` to `b`, seen from above.
pub(super) fn off_path(a: [f32; 3], b: [f32; 3], p: [f32; 3]) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let l2 = dx * dx + dz * dz;
    let k = if l2 > 1e-6 {
        (((p[0] - a[0]) * dx + (p[2] - a[2]) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (qx, qz) = (a[0] + dx * k, a[2] + dz * k);
    ((p[0] - qx) * (p[0] - qx) + (p[2] - qz) * (p[2] - qz)).sqrt()
}

/// A creature brought home circles Hum, a light about his head.
pub(super) fn orbit(c: &mut Creature, t: &Turn) {
    if let State::Healed { orbit } = c.state {
        let orbit = orbit + t.dt * 1.2;
        let r = 1.6;
        c.state = State::Healed { orbit };
        c.at = [
            t.hum[0] + r * libm::cosf(orbit),
            t.hum[1] + 1.6 + 0.2 * libm::sinf(orbit * 2.0),
            t.hum[2] + r * libm::sinf(orbit),
        ];
    }
}

pub(super) fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
}

pub(super) fn near(a: [f32; 3], b: [f32; 3], r: f32) -> bool {
    flat(a, b) <= r
}

pub(super) fn facing(from: [f32; 3], to: [f32; 3]) -> f32 {
    libm::atan2f(to[0] - from[0], -(to[2] - from[2]))
}

/// A place `gap` short of `target`, on the way from `from`.
pub(super) fn toward(target: [f32; 3], from: [f32; 3], gap: f32) -> [f32; 2] {
    let (dx, dz) = (target[0] - from[0], target[2] - from[2]);
    let d = (dx * dx + dz * dz).sqrt().max(1e-4);
    let k = ((d - gap) / d).max(0.0);
    [from[0] + dx * k, from[2] + dz * k]
}

/// `want` kept within `leash` of `home`.
pub(super) fn leashed(home: [f32; 3], want: [f32; 2], leash: f32) -> [f32; 2] {
    let (dx, dz) = (want[0] - home[0], want[1] - home[2]);
    let d = (dx * dx + dz * dz).sqrt();
    if d <= leash || d < 1e-4 {
        want
    } else {
        [home[0] + dx / d * leash, home[2] + dz / d * leash]
    }
}

pub(super) fn leashed_point(home: [f32; 3], p: [f32; 3], leash: f32) -> [f32; 3] {
    let l = leashed(home, [p[0], p[2]], leash);
    [l[0], p[1], l[1]]
}

/// A step from `at` toward `to` of at most `most` metres.
pub(super) fn walk(at: [f32; 3], to: [f32; 2], most: f32) -> [f32; 3] {
    let (dx, dz) = (to[0] - at[0], to[1] - at[2]);
    let d = (dx * dx + dz * dz).sqrt();
    if d <= most || d < 1e-5 {
        [to[0], at[1], to[1]]
    } else {
        [at[0] + dx / d * most, at[1], at[2] + dz / d * most]
    }
}
