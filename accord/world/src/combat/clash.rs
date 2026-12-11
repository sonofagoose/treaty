//! Where the fight touches Hum: a landing met by a dodge or a blow, and a strike.

use super::creature::Attack;
use super::motion::{flat, off_path};
use super::ring::GroundRing;
use super::{Combat, Out, Pack, State, Turn};

impl Combat {
    /// Creature `id` comes down on beat `land` at `aim`, on the beat, having come from `from` (a
    /// line's start, else the aim): Hum anywhere on that way is there. A dodge near it just before
    /// meets it and opens the pocket. Hum there and touchable, the blow waits a moment for a dodge
    /// just after it ([`Combat::settle`]). A ring kind's ring runs out from where it came down.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn land(
        &mut self,
        pack: &mut Pack,
        id: usize,
        land: u64,
        from: [f32; 3],
        aim: [f32; 3],
        t: &Turn,
        out: &mut Vec<Out>,
    ) {
        let kind = &self.n.kinds[pack.creatures[id].kind];
        let recover = State::Recover {
            until: land + kind.recover_beats.max(1),
        };
        let land_at = t.clock.at(land);
        let there = off_path(from, aim, t.hum) <= kind.hit_radius + 0.6
            && (t.hum[1] - aim[1]).abs() < self.n.hit.height;
        out.push(Out::Landed { id, at: land_at });
        if kind.attack == Attack::Ring {
            self.rings.push(GroundRing {
                id,
                cell: pack.creatures[id].cell,
                from: aim,
                land,
                radius: 0.0,
                speed: kind.ring_speed,
                reach: kind.ring_reach,
                passed: there,
            });
            out.push(Out::Ring { id, at: land_at });
        }
        let early = (t.window * crate::RATE as f32) as u64;
        let late = self.late(t);
        if self.met(
            pack,
            id,
            from,
            aim,
            land_at.saturating_sub(early),
            land_at + late,
        ) {
            pack.creatures[id].state = recover;
            self.open_pocket(pack, land, t, out);
        } else if there && !t.untouchable && !self.in_pocket(t.now) {
            pack.creatures[id].state = State::Landing { land, from, aim };
        } else {
            pack.creatures[id].state = recover;
        }
    }

    /// A landing on Hum, waiting: a dodge near its mark within the late grace meets it after all,
    /// and opens the pocket; once the grace is gone, the blow.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn settle(
        &mut self,
        pack: &mut Pack,
        id: usize,
        land: u64,
        from: [f32; 3],
        aim: [f32; 3],
        t: &Turn,
        out: &mut Vec<Out>,
    ) {
        let kind = &self.n.kinds[pack.creatures[id].kind];
        let recover = State::Recover {
            until: land + kind.recover_beats.max(1),
        };
        let land_at = t.clock.at(land);
        let late = self.late(t);
        if self.met(pack, id, from, aim, land_at, land_at + late) {
            pack.creatures[id].state = recover;
            self.open_pocket(pack, land, t, out);
        } else if t.untouchable {
            pack.creatures[id].state = recover;
        } else if t.now >= land_at + late {
            pack.creatures[id].state = recover;
            self.blow(pack, t, [t.hum[0] - aim[0], t.hum[2] - aim[2]], out);
        }
    }

    /// The grace after a landing, in samples: a part of the beat's window.
    pub(super) fn late(&self, t: &Turn) -> u64 {
        (self.n.pocket.late_part.clamp(0.0, 1.0) * t.window * crate::RATE as f32) as u64
    }

    /// Whether a dodge between the samples `early` and `late` met creature `id`'s landing on the
    /// way `from` to `aim`: made near enough it.
    #[allow(clippy::too_many_arguments)]
    fn met(
        &self,
        pack: &Pack,
        id: usize,
        from: [f32; 3],
        aim: [f32; 3],
        early: u64,
        late: u64,
    ) -> bool {
        let kind = &self.n.kinds[pack.creatures[id].kind];
        let reach = kind.hit_radius + self.n.pocket.near;
        self.dodged_at.is_some_and(|d| (early..=late).contains(&d))
            && off_path(from, aim, self.dodged_from) <= reach
            && (self.dodged_from[1] - aim[1]).abs() < self.n.hit.height
    }

    /// The pocket opens from a landing on beat `land`, unless it is open: an even number of beats,
    /// ending on one. Landings due in it wait for its end.
    pub(super) fn open_pocket(&mut self, pack: &mut Pack, land: u64, t: &Turn, out: &mut Vec<Out>) {
        if self.in_pocket(t.now) {
            return;
        }
        let beats = self.n.pocket.beats(t.clock.beat_s());
        let end = land + beats;
        let until = t.clock.at(end);
        self.pocket = Some((until, end));
        out.push(Out::Pocket { at: t.now, until });
        for o in &mut pack.creatures {
            if let State::WindUp { from, land, aim } = o.state
                && land < end
            {
                o.state = State::WindUp {
                    from,
                    land: land + beats,
                    aim,
                };
            }
        }
    }

    /// Hum takes a blow along `way`.
    pub(super) fn blow(&mut self, pack: &mut Pack, t: &Turn, way: [f32; 2], out: &mut Vec<Out>) {
        self.calm_bars = 0;
        self.composure = self.composure.saturating_sub(1);
        out.push(Out::Hit { at: t.now, way });
        for c in &mut pack.creatures {
            if let State::Lassoed { .. } = c.state {
                c.state = State::Listening {
                    bars_left: self.n.lasso.dropped_bars,
                };
            }
        }
        if self.composure == 0 {
            self.composure = self.n.hit.composure;
            self.down_until = Some(t.now + (self.n.hit.knockdown * crate::RATE as f32) as u64);
            out.push(Out::Down { at: t.now });
            for c in &mut pack.creatures {
                if c.wild() {
                    c.calm = 0.0;
                    c.state = State::Wild;
                    c.at = c.home;
                }
            }
        }
    }

    /// A strike, if the hands ask and one may come: the arpeggio's next note. Hum turns to the
    /// nearest creature not yet calm within the turn's reach; every creature within reach and in
    /// front of him is struck, and the note goes on as a wave to the ones farther off.
    pub(super) fn strike(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        if !t.strike || t.now < self.strike_ready || self.down(t.now) {
            return;
        }
        let s = self.n.strike;
        let gap = if self.in_pocket(t.now) {
            (t.clock.beat_s() / 6.0).clamp(s.flurry_min, s.flurry_max)
        } else {
            s.cooldown
        };
        self.strike_ready = t.now + (gap * crate::RATE as f32) as u64;
        let note = crate::harmony::arpeggio(t.home.chord_on(t.cell), t.third)[self.arp % 4];
        self.arp += 1;
        let (_, off) = t.clock.nearest(t.now);
        let on_tick = off <= t.window;
        let strikeable = |c: &super::Creature| {
            (c.wild() || matches!(c.state, State::Listening { .. }))
                && (c.at[1] - t.hum[1]).abs() < s.height
        };
        // he turns to the nearest within the turn's reach not yet calm, else the nearest calm one
        let turn_to = |wild: bool| {
            pack.creatures
                .iter()
                .filter(|c| strikeable(c) && c.wild() == wild)
                .map(|c| (c.at, flat(c.at, t.hum)))
                .filter(|&(_, d)| d <= s.reach * s.turn)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let nearest = turn_to(true).or_else(|| turn_to(false));
        let face = nearest.map(|(at, _)| libm::atan2f(at[0] - t.hum[0], -(at[2] - t.hum[2])));
        let facing = face.unwrap_or(t.face);
        let (fx, fz) = (libm::sinf(facing), -libm::cosf(facing));
        // everything within reach and in front of him is struck
        let mut first: Option<(usize, f32)> = None;
        for i in 0..pack.creatures.len() {
            let c = &pack.creatures[i];
            let d = flat(c.at, t.hum);
            if !strikeable(c) || d > s.reach {
                continue;
            }
            let (dx, dz) = (c.at[0] - t.hum[0], c.at[2] - t.hum[2]);
            if d > s.near && (dx * fx + dz * fz) / d < s.front {
                continue;
            }
            if first.is_none_or(|(_, n)| d < n) {
                first = Some((i, d));
            }
            let blow = Blow {
                cell: t.cell,
                on_tick,
                strength: 1.0,
                at: t.now,
            };
            self.calm(pack, i, blow, out);
        }
        let id = first.map(|(i, _)| i);
        let in_chord = id.is_some_and(|i| pack.creatures[i].cell == t.cell);
        out.push(Out::Struck {
            id,
            at: t.now,
            note,
            in_chord,
            on_tick,
            face,
        });
        // and its note carries
        self.waves.push(super::Wave {
            from: t.hum,
            reach: 0.0,
            cell: t.cell,
            on_tick,
        });
    }

    /// Creature `id` struck by `b`: it flashes, and calms if it is wild, listening once it is calm
    /// enough.
    pub(super) fn calm(&self, pack: &mut Pack, id: usize, b: Blow, out: &mut Vec<Out>) {
        let s = self.n.strike;
        let c = &mut pack.creatures[id];
        let gain = s.calm
            * b.strength
            * if c.cell == b.cell { s.in_chord } else { 1.0 }
            * if b.on_tick { s.on_tick } else { 1.0 };
        c.flash = c.flash.max(b.strength);
        if c.wild() {
            c.calm += gain;
            let max = self.n.kinds[c.kind].calm_max;
            if c.calm >= max {
                c.calm = max;
                c.state = State::Listening {
                    bars_left: self.n.lasso.listening_bars,
                };
                out.push(Out::Listening { id, at: b.at });
            }
        }
    }
}

/// What strikes a creature: a strike made on `cell`, on the tick or not, at `at`, and how much of
/// one reaches it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blow {
    pub cell: sonido_theory::Cell,
    pub on_tick: bool,
    pub strength: f32,
    pub at: u64,
}
