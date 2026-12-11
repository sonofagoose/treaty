//! The round-up: with the hum held, listening creatures are tethered; each locks as the chord
//! passes its own; home, every locked one blooms into the band. Let go, and the tethers drop.

use super::motion::near;
use super::{Combat, Out, Pack, State, Turn};

impl Combat {
    pub(super) fn round_up(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        if !t.hum_held {
            for c in &mut pack.creatures {
                if let State::Lassoed { .. } = c.state {
                    c.state = State::Listening {
                        bars_left: self.n.lasso.dropped_bars,
                    };
                }
            }
            return;
        }
        for (id, c) in pack.creatures.iter_mut().enumerate() {
            match c.state {
                State::Listening { .. } if near(c.at, t.hum, self.n.lasso.range) => {
                    let locked = c.cell == t.cell;
                    c.state = State::Lassoed { locked };
                    out.push(Out::Tethered { id, at: t.now });
                    if locked {
                        out.push(Out::Locked {
                            id,
                            at: t.now,
                            note: t.home.chord_on(c.cell).root,
                        });
                    }
                }
                State::Lassoed { locked: false } if c.cell == t.cell => {
                    c.state = State::Lassoed { locked: true };
                    out.push(Out::Locked {
                        id,
                        at: t.now,
                        note: t.home.chord_on(c.cell).root,
                    });
                }
                _ => {}
            }
        }
        let locked = |c: &&mut super::Creature| c.state == State::Lassoed { locked: true };
        if t.cell != t.home.cell() || !pack.creatures.iter_mut().any(|c| locked(&c)) {
            return;
        }
        // home: every locked one blooms, fuller on the one
        let (k, off) = t.clock.nearest(t.now);
        let full = off <= t.window && t.clock.is_one(k);
        let mut groups = Vec::new();
        for (id, c) in pack.creatures.iter_mut().enumerate() {
            if c.state == (State::Lassoed { locked: true }) {
                c.state = State::Healed {
                    orbit: id as f32 * 2.1,
                };
                out.push(Out::Healed {
                    id,
                    at: t.now,
                    note: t.home.chord_on(c.cell).root,
                    full,
                });
                if !groups.contains(&c.group) {
                    groups.push(c.group);
                }
            }
        }
        for g in groups {
            if pack
                .creatures
                .iter()
                .filter(|c| c.group == g)
                .all(|c| c.healed())
            {
                out.push(Out::GroupHealed {
                    group: g,
                    at: t.now,
                });
            }
        }
    }
}
