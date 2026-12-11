//! How things answer a call (Gameguy's, `game/src/world/world.zig`, `passOn` and `echoStep`): the
//! call strikes each thing in reach as it comes to it; each rings in its own sound, heard where Hum
//! is, softer and duller the farther off, faint if its note is out of the chord; and each passes it
//! on to its kin, more faintly each time (`Kin`). A thing that rang as hard a moment ago is passed
//! over, so that the land answers once, and its echoes die away.

use sonido_theory::Voicing;

use super::{Call, Things, family_of};
use crate::RATE;
use crate::harmony::{Harmony, Strike};

/// A ring on its way to a thing: which, when it comes to it, and how hard it strikes it (1, a
/// call).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Echo {
    thing: usize,
    due: u64,
    strength: f32,
}

impl Things {
    /// The flat distance between things `i` and `j`.
    fn apart(&self, i: usize, j: usize) -> f32 {
        let (dx, dz) = (self.x[j] - self.x[i], self.z[j] - self.z[i]);
        (dx * dx + dz * dz).sqrt()
    }

    /// A call over the things: each within its kind's reach (farther for a call on Drip's tick)
    /// is struck as hard as the call when it comes to it, at the speed of sound.
    pub fn answer(&mut self, h: &Harmony, call: Call) {
        for i in 0..self.len() {
            let k = h.kinds[self.kind[i]].1;
            let (dx, dz) = (self.x[i] - call.from[0], self.z[i] - call.from[1]);
            let d = (dx * dx + dz * dz).sqrt();
            if d > k.reach * call.strength.max(1.0) || k.reach <= 0.0 {
                continue;
            }
            let due = call.at + travel(h, d);
            self.strike(i, due, call.strength);
        }
    }

    /// Thing `i` struck `strength` hard at `due`: one ring waiting for each thing at a time, the
    /// stronger and the sooner.
    pub(super) fn strike(&mut self, i: usize, due: u64, strength: f32) {
        if let Some(e) = self.echoes.iter_mut().find(|e| e.thing == i) {
            e.strength = e.strength.max(strength);
            e.due = e.due.min(due);
        } else {
            self.echoes.push(Echo {
                thing: i,
                due,
                strength,
            });
        }
    }

    /// Rings every thing struck by the sample `until`, in the order they are struck, each heard at
    /// `listener` (x and z): in its own sound, its gain its kind's answer as hard as it was struck,
    /// softer the farther off (half at its kind's `carry`) and duller; out of the chord under Hum,
    /// faint. Each passes it on to its kin. The first thing sounds as `source`, each after it the
    /// next.
    pub fn echo(
        &mut self,
        h: &Harmony,
        until: u64,
        listener: [f32; 2],
        source: u32,
        out: &mut Vec<Strike>,
    ) {
        let cells = h
            .chord()
            .plain(if h.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            })
            .cells();
        let rests = (h.kin.rests * RATE as f32) as u64;
        while let Some(next) = self
            .echoes
            .iter()
            .enumerate()
            .filter(|(_, e)| e.due <= until)
            .min_by_key(|(_, e)| e.due)
            .map(|(k, _)| k)
        {
            let e = self.echoes.swap_remove(next);
            let i = e.thing;
            if self.rang[i] != 0
                && e.due.abs_diff(self.rang[i]) < rests
                && e.strength <= self.struck[i]
            {
                continue;
            }
            let k = h.kinds[self.kind[i]].1;
            let (dx, dz) = (self.x[i] - listener[0], self.z[i] - listener[1]);
            let far = (dx * dx + dz * dz).sqrt();
            let carry = k.carry.max(0.1);
            let awake = cells.has(self.note[i].cell());
            let gain = k.answer * e.strength.min(1.0) * if awake { 1.0 } else { k.resting_answer }
                / (1.0 + (far / carry) * (far / carry));
            self.rang[i] = e.due;
            self.struck[i] = e.strength;
            out.push(Strike {
                at: e.due,
                family: family_of(k.family),
                note: self.note[i],
                gain,
                dull: far / (carry * 4.0),
                source: source + i as u32,
                ring: 0.0,
            });
            self.pass_on(h, i, e.strength, e.due);
        }
    }

    /// Thing `i` rang `strength` hard at `at`: its nearest kin are struck in their turn as its
    /// sound comes to them (`Kin`).
    pub(super) fn pass_on(&mut self, h: &Harmony, i: usize, strength: f32, at: u64) {
        let kin = h.kin;
        if strength < kin.floor {
            return;
        }
        let from = self.note[i].cell();
        let mut near: Vec<(f32, usize, f32)> = (0..self.len())
            .filter(|&j| j != i)
            .filter_map(|j| {
                let share = match sonido_theory::wheel::apart(from, self.note[j].cell()) {
                    0 => 1.0,
                    1 => kin.fifth,
                    _ => return None,
                };
                let d = self.apart(i, j);
                (d <= kin.within).then_some((share / (1.0 + (d / 20.0) * (d / 20.0)), j, share))
            })
            .collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(_, j, share) in near.iter().take(kin.most as usize) {
            let d = self.apart(i, j);
            let s = strength * share * kin.keeps / (1.0 + (d / kin.carry.max(0.1)).powi(2));
            if s >= kin.floor {
                self.strike(j, at + travel(h, d), s);
            }
        }
    }
}

/// How long a sound takes to go `d` metres, in samples.
fn travel(h: &Harmony, d: f32) -> u64 {
    (d / h.faces.sound_speed.max(1.0) * RATE as f32) as u64
}
