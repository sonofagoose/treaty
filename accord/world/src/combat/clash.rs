//! Where the fight touches Hum: a landing met by a dodge or a blow, and a strike.

use sonido_theory::{Cell, Key, Note, Role, Voicing};

use super::motion::{flat, near};
use super::{Combat, Out, State, Turn};

impl Combat {
    /// Creature `id` comes down on beat `land` at `aim`, on the beat. A dodge near its mark just
    /// before it meets it and opens the pocket. Hum there and touchable, the blow waits a moment
    /// for a dodge just after it ([`Combat::settle`]).
    pub(super) fn land(
        &mut self,
        id: usize,
        land: u64,
        aim: [f32; 3],
        t: &Turn,
        out: &mut Vec<Out>,
    ) {
        let kind = &self.n.kinds[self.creatures[id].kind];
        let recover = State::Recover {
            until: land + kind.recover_beats.max(1),
        };
        let land_at = t.clock.at(land);
        let there = near(aim, t.hum, kind.hit_radius + 0.6)
            && (t.hum[1] - aim[1]).abs() < self.n.hit.height;
        out.push(Out::Landed { id, at: land_at });
        let early = (t.window * crate::RATE as f32) as u64;
        let late = self.late(t);
        if self.met(id, aim, land_at.saturating_sub(early), land_at + late) {
            self.creatures[id].state = recover;
            self.open_pocket(land, t, out);
        } else if there && !t.untouchable && !self.in_pocket(t.now) {
            self.creatures[id].state = State::Landing { land, aim };
        } else {
            self.creatures[id].state = recover;
        }
    }

    /// A landing on Hum, waiting: a dodge near its mark within the late grace meets it after all,
    /// and opens the pocket; once the grace is gone, the blow.
    pub(super) fn settle(
        &mut self,
        id: usize,
        land: u64,
        aim: [f32; 3],
        t: &Turn,
        out: &mut Vec<Out>,
    ) {
        let kind = &self.n.kinds[self.creatures[id].kind];
        let recover = State::Recover {
            until: land + kind.recover_beats.max(1),
        };
        let land_at = t.clock.at(land);
        let late = self.late(t);
        if self.met(id, aim, land_at, land_at + late) {
            self.creatures[id].state = recover;
            self.open_pocket(land, t, out);
        } else if t.untouchable {
            self.creatures[id].state = recover;
        } else if t.now >= land_at + late {
            self.creatures[id].state = recover;
            self.blow(t, [t.hum[0] - aim[0], t.hum[2] - aim[2]], out);
        }
    }

    /// The grace after a landing, in samples: a part of the beat's window.
    pub(super) fn late(&self, t: &Turn) -> u64 {
        (self.n.pocket.late_part.clamp(0.0, 1.0) * t.window * crate::RATE as f32) as u64
    }

    /// Whether a dodge between the samples `from` and `to` met creature `id`'s landing at `aim`:
    /// made near enough its mark.
    fn met(&self, id: usize, aim: [f32; 3], from: u64, to: u64) -> bool {
        let kind = &self.n.kinds[self.creatures[id].kind];
        let reach = kind.hit_radius + self.n.pocket.near;
        self.dodged_at.is_some_and(|d| (from..=to).contains(&d))
            && near(aim, self.dodged_from, reach)
            && (self.dodged_from[1] - aim[1]).abs() < self.n.hit.height
    }

    /// The pocket opens from a landing on beat `land`, unless it is open: an even number of beats,
    /// ending on one. Landings due in it wait for its end.
    fn open_pocket(&mut self, land: u64, t: &Turn, out: &mut Vec<Out>) {
        if self.in_pocket(t.now) {
            return;
        }
        let beats = self.n.pocket.beats(t.clock.beat_s());
        let end = land + beats;
        let until = t.clock.at(end);
        self.pocket = Some((until, end));
        out.push(Out::Pocket { at: t.now, until });
        for o in &mut self.creatures {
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
    pub(super) fn blow(&mut self, t: &Turn, way: [f32; 2], out: &mut Vec<Out>) {
        self.calm_bars = 0;
        self.composure = self.composure.saturating_sub(1);
        out.push(Out::Hit { at: t.now, way });
        for c in &mut self.creatures {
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
            for c in &mut self.creatures {
                if c.wild() {
                    c.calm = 0.0;
                    c.state = State::Wild;
                    c.at = c.home;
                }
            }
        }
    }

    /// A strike, if the hands ask and one may come: the arpeggio's next note, on the nearest
    /// creature within reach if there is one.
    pub(super) fn strike(&mut self, t: &Turn, out: &mut Vec<Out>) {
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
        let note = arpeggio(t.cell, t.third)[self.arp % 4];
        self.arp += 1;
        let (_, off) = t.clock.nearest(t.now);
        let on_tick = off <= t.window;
        let target = self
            .creatures
            .iter()
            .enumerate()
            .filter(|(_, c)| c.wild() || matches!(c.state, State::Listening { .. }))
            .map(|(i, c)| (i, flat(c.at, t.hum), (c.at[1] - t.hum[1]).abs()))
            .filter(|&(_, d, dy)| d <= s.reach && dy < s.height)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let mut id = None;
        let mut in_chord = false;
        if let Some((i, _, _)) = target {
            let c = &mut self.creatures[i];
            in_chord = c.cell == t.cell;
            let gain = s.calm
                * if in_chord { s.in_chord } else { 1.0 }
                * if on_tick { s.on_tick } else { 1.0 };
            c.flash = 1.0;
            if c.wild() {
                c.calm += gain;
                let max = self.n.kinds[c.kind].calm_max;
                if c.calm >= max {
                    c.calm = max;
                    c.state = State::Listening {
                        bars_left: self.n.lasso.listening_bars,
                    };
                    out.push(Out::Listening { id: i, at: t.now });
                }
            }
            id = Some(i);
        }
        out.push(Out::Struck {
            id,
            at: t.now,
            note,
            in_chord,
            on_tick,
        });
    }
}

/// The chord's arpeggio under `cell`: root, third, fifth, octave once the third is found; before,
/// root, fifth, octave, and the fifth over it.
#[must_use]
pub fn arpeggio(cell: Cell, third: bool) -> [Note; 4] {
    let chord = Key::C.chord_on(cell);
    let root = chord.root;
    let members = chord.plain(Voicing::TRIAD);
    let of = |role: Role| {
        members
            .iter()
            .find(|&(_, r)| r == role)
            .map_or(root, |(n, _)| n)
    };
    let fifth = of(Role::Fifth);
    if third {
        [root, of(Role::Third), fifth, root.up(Note::OCTAVE)]
    } else {
        [root, fifth, root.up(Note::OCTAVE), fifth.up(Note::OCTAVE)]
    }
}
