//! What Drip asks of the hands, by need (Morgan, 2026-11-21, after his first real play, lost at
//! Drip: teach by the world, show each verb by need, answer every try). An ask is a row of
//! `content/asks.toml`: a need the play can see, the control shown lit on the handheld beside Drip,
//! flashing on his tick or glowing to be held, its words, and how many times its thing is done before
//! it goes for good. The rows are tried in their order and the first whose need is up shows.

use accord_world::Content;
use accord_world::combat::{Attack, Pack, State};
use accord_world::content::rows;
use serde::Deserialize;
use sonido_theory::{Cell, Ring};

use crate::{Act, Opening, Play};

const FILE: &str = "asks.toml";

/// What the play can see a need for.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Need {
    /// The opening asks for a call, a bar of calls on Drip's beat, a hum in on it.
    Call,
    Bar,
    Hum,
    /// Near a lift on another chord, below where it would stand.
    Lift,
    /// A creature winding up on Hum to come down on him: a lunge or a charge.
    Winding,
    /// A creature winding up to come down with a ring, or its ring running out at Hum.
    RingComing,
    /// A wild creature in the strike's reach.
    InReach,
    /// A creature calm and listening, near enough to tether.
    Listening,
    /// Creatures tethered.
    Tethered,
    /// A hum held a bar while Drip ticks.
    Swelling,
}

/// The control an ask shows lit: one of the handheld's, or `Toward`, the trigger (or the cross, for
/// under and over) that steps the chord toward what the need wants.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    L1,
    L2,
    R1,
    R2,
    Top,
    Left,
    Right,
    Bottom,
    Up,
    Down,
    Toward,
}

/// How an ask's control is lit: flashing on Drip's tick, or glowing to be held.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Lit {
    Tick,
    Glow,
}

/// An ask, as `asks.toml` writes it.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub need: Need,
    pub button: Button,
    pub lit: Lit,
    /// Gone for good once its thing has been done this many times; 0, asked while its need lasts.
    pub after: u32,
    /// How near, in metres, for a need about a place (a lift's edge).
    #[serde(default)]
    pub within: f32,
    pub words: String,
}

/// Every ask, in the order they are tried.
#[derive(Clone, Debug, Default)]
pub struct Asks {
    pub rows: Vec<(String, Row)>,
}

impl Asks {
    pub fn from_content(c: &Content) -> Result<Asks, String> {
        Ok(Asks {
            rows: rows(FILE, "ask", c.file(FILE)?)?,
        })
    }
}

/// An ask showing now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown<'a> {
    pub need: Need,
    /// Never `Toward`: the trigger or the cross it stands for now; or, where that would take the
    /// ground from under Hum, B first, so that the chord is taken in the air.
    pub button: Button,
    pub lit: Lit,
    pub words: &'a str,
}

/// The chord a press of `b` steps `from` to: L1 flatward, L2 sharpward, the cross to the relative.
#[must_use]
pub fn after(from: Cell, b: Button) -> Cell {
    match b {
        Button::L1 => from.turned(-1),
        Button::L2 => from.turned(1),
        Button::Down | Button::Up => from.relative(),
        _ => from,
    }
}

/// The trigger, or the cross for under and over, that steps the chord from `from` toward `to`.
#[must_use]
pub fn toward(from: Cell, to: Cell) -> Option<Button> {
    if from == to {
        None
    } else if from.ring != to.ring {
        Some(if to.ring == Ring::Minor {
            Button::Down
        } else {
            Button::Up
        })
    } else {
        // clockwise round the wheel is sharpward: L2; the other way, flatward: L1
        let d = (i32::from(to.at) - i32::from(from.at)).rem_euclid(12);
        Some(if d <= 6 { Button::L2 } else { Button::L1 })
    }
}

impl Play {
    /// The ask showing now, if any.
    #[must_use]
    pub fn ask(&self) -> Option<Shown<'_>> {
        self.asks.rows.iter().find_map(|(_, r)| {
            if r.after > 0 && self.done_toward(r.need) >= r.after {
                return None;
            }
            let wants = self.need_up(r)?;
            let button = match r.button {
                Button::Toward => {
                    let b = toward(self.harmony.cell, wants?)?;
                    // a chord the ground under him would not hold is taken in the air: B first
                    // (Claude's: as the chasm and the hollow are rounded up)
                    if self.would_drop(after(self.harmony.cell, b)) {
                        Button::Bottom
                    } else {
                        b
                    }
                }
                b => b,
            };
            Some(Shown {
                need: r.need,
                button,
                lit: r.lit,
                words: &r.words,
            })
        })
    }

    /// The need up now, the first in the asks' order, whether or not its ask has gone for good.
    #[must_use]
    pub fn need(&self) -> Option<Need> {
        self.asks
            .rows
            .iter()
            .find(|(_, r)| self.need_up(r).is_some())
            .map(|(_, r)| r.need)
    }

    /// How many times what answers `need` has been done.
    fn done_toward(&self, need: Need) -> u32 {
        let d = &self.done;
        match need {
            Need::Call | Need::Bar | Need::Hum => 0,
            Need::Lift => d.lifts,
            Need::Winding => d.pockets,
            Need::RingComing => d.cleared,
            Need::InReach => d.strikes,
            Need::Listening => d.tethers,
            Need::Tethered => d.healed,
            Need::Swelling => d.landings,
        }
    }

    /// Whether `r`'s need is up now; and if so the chord it wants, if it wants one.
    fn need_up(&self, r: &Row) -> Option<Option<Cell>> {
        let up = |b: bool| b.then_some(None);
        let pack = &self.here().pack;
        let b = &self.hum.body;
        let flat = |at: [f32; 3]| ((at[0] - b.x).powi(2) + (at[2] - b.z).powi(2)).sqrt();
        match r.need {
            Need::Call => up(self.act == Act::Opening(Opening::AskCall)),
            Need::Bar => up(self.act == Act::Opening(Opening::Bar)),
            Need::Hum => up(matches!(
                self.act,
                Act::Opening(Opening::AskHum | Opening::Humming)
            )),
            _ if !self.free() => None,
            Need::Lift => self.near_lift(r.within).map(Some),
            Need::Winding => up(self
                .combat
                .threat(pack, &self.clock)
                .is_some_and(|t| !self.rings(pack, t.id))),
            Need::RingComing => up(self
                .combat
                .threat(pack, &self.clock)
                .is_some_and(|t| self.rings(pack, t.id))
                || self.combat.rings.iter().any(|r| !r.passed)),
            Need::InReach => {
                let s = &self.combat.n.strike;
                up(pack.creatures.iter().any(|c| {
                    c.wild() && flat(c.at) <= s.reach && (c.at[1] - b.y).abs() <= s.height
                }))
            }
            Need::Listening => up(pack.creatures.iter().any(|c| {
                matches!(c.state, State::Listening { .. })
                    && flat(c.at) <= self.combat.n.lasso.range
            })),
            Need::Tethered => {
                let tethered: Vec<_> = pack
                    .creatures
                    .iter()
                    .filter(|c| matches!(c.state, State::Lassoed { .. }))
                    .collect();
                if tethered.is_empty() {
                    return None;
                }
                // the chord of one not yet locked, then home
                Some(Some(
                    tethered
                        .iter()
                        .find(|c| c.state == State::Lassoed { locked: false })
                        .map_or(self.harmony.home.cell(), |c| c.cell),
                ))
            }
            Need::Swelling => up(self.drip.awake && self.voice.swell.is_some_and(|s| s.bars >= 1)),
        }
    }

    /// Whether Hum stands on ground that holds now and that `cell` would not hold: a platform held
    /// by a chord, with nothing else under him.
    fn would_drop(&self, cell: Cell) -> bool {
        let b = &self.hum.body;
        let t = &self.here().terrain;
        let under: Vec<usize> = (0..t.platforms.len())
            .filter(|&p| {
                let q = &t.platforms[p];
                q.shape.holds(b.x, b.z, 0.0)
                    && (q.top - b.y).abs() < 0.3
                    && t.holds_on(p, self.harmony.cell)
            })
            .collect();
        b.grounded && !under.is_empty() && under.iter().all(|&p| !t.holds_on(p, cell))
    }

    /// Whether creature `id` of `pack` comes down with a ring.
    fn rings(&self, pack: &Pack, id: usize) -> bool {
        let kind = pack.creatures.get(id).map(|c| c.kind);
        kind.is_some_and(|k| self.combat.n.kinds[k].attack == Attack::Ring)
    }

    /// The chord of the nearest lift within `within` metres of its edge on another chord, not
    /// risen, that Hum stands below where it would rise to.
    #[must_use]
    pub fn near_lift(&self, within: f32) -> Option<Cell> {
        let t = &self.here().terrain;
        let b = &self.hum.body;
        t.platforms
            .iter()
            .filter_map(|p| {
                let (cell, h) = p.lift?;
                let risen = p.top >= p.base_top + 0.5 * h;
                (cell != self.harmony.cell
                    && !risen
                    && b.y < p.base_top + h
                    && p.shape.holds(b.x, b.z, within))
                .then_some(cell)
            })
            .next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::in_the_garden;
    use accord_world::combat::State;

    #[test]
    fn the_trigger_toward_a_chord_is_the_shorter_way_round_and_the_cross_for_under() {
        let c = Cell::major(0);
        assert_eq!(
            toward(c, Cell::major(11)),
            Some(Button::L1),
            "C to F: flatward"
        );
        assert_eq!(
            toward(c, Cell::major(1)),
            Some(Button::L2),
            "C to G: sharpward"
        );
        assert_eq!(
            toward(Cell::major(1), c),
            Some(Button::L1),
            "G to C: flatward"
        );
        assert_eq!(
            toward(Cell::major(11), c),
            Some(Button::L2),
            "F to C: sharpward"
        );
        assert_eq!(
            toward(c, c.relative()),
            Some(Button::Down),
            "C to Am: under"
        );
        assert_eq!(toward(c.relative(), c), Some(Button::Up), "Am to C: over");
        assert_eq!(toward(c, c), None);
    }

    #[test]
    fn an_ask_shows_on_its_need_and_goes_after_its_count() {
        let mut o = in_the_garden();
        assert_eq!(o.ask(), None, "by the spigot, nothing needed");
        // by the first lift, home under him: the trigger toward F
        let p = o
            .garden
            .terrain
            .platforms
            .iter()
            .find(|p| p.lift.is_some())
            .copied()
            .unwrap();
        let m = p.shape.middle();
        o.hum.body.x = m[0] + 4.0;
        o.hum.body.z = m[1];
        let a = o.ask().expect("near a lift on another chord");
        assert_eq!((a.need, a.button), (Need::Lift, Button::L1));
        o.done.lifts = 2;
        assert_eq!(o.ask(), None, "gone for good after two");
        // a creature calm and listening by him: R2, held
        let c = &mut o.garden.pack.creatures[0];
        c.state = State::Listening { bars_left: 2 };
        c.at = [m[0] + 5.0, 0.0, m[1]];
        let a = o.ask().expect("one listening near");
        assert_eq!(
            (a.need, a.button, a.lit),
            (Need::Listening, Button::R2, Lit::Glow)
        );
        // tethered and locked: the trigger toward home, from F
        o.garden.pack.creatures[0].state = State::Lassoed { locked: true };
        o.harmony.cell = Cell::major(11);
        let a = o.ask().expect("tethered");
        assert_eq!((a.need, a.button), (Need::Tethered, Button::L2));
        o.done.healed = 1;
        assert_eq!(o.ask(), None, "gone once one is home");
    }

    #[test]
    fn a_round_up_on_ground_its_chord_would_not_hold_asks_for_the_jump_first() {
        let mut o = in_the_garden();
        let home = o.harmony.home.cell();
        // the chasm's far side, which holds only on home, and one of its creatures, in G
        let t = &o.garden.terrain;
        let p = (0..t.platforms.len())
            .find(|&p| t.platforms[p].solid_on == Some(home))
            .expect("a platform holding only on home");
        let (m, top, group) = {
            let q = &t.platforms[p];
            (q.shape.middle(), q.top, q.group)
        };
        let id = o
            .garden
            .pack
            .creatures
            .iter()
            .position(|c| Some(c.group) == group)
            .expect("one of its creatures");
        for c in &mut o.garden.pack.creatures {
            if Some(c.group) == group {
                c.state = State::Lassoed { locked: false };
            }
        }
        let want = o.garden.pack.creatures[id].cell;
        assert_eq!(after(home, toward(home, want).unwrap()), want, "one step");
        let b = &mut o.hum.body;
        (b.x, b.y, b.z, b.grounded) = (m[0], top, m[1], true);
        let a = o.ask().expect("tethered, on ground G would not hold");
        assert_eq!((a.need, a.button), (Need::Tethered, Button::Bottom));
        o.hum.body.grounded = false;
        let a = o.ask().expect("tethered, in the air");
        assert_eq!((a.need, a.button), (Need::Tethered, Button::L2));
        // on ground that holds on every chord, the trigger at once
        let b = &mut o.hum.body;
        (b.x, b.y, b.z, b.grounded) = (0.0, 0.0, -4.0, true);
        assert_eq!(o.ask().map(|a| a.button), Some(Button::L2));
    }

    #[test]
    fn a_ring_coming_asks_for_the_jump_and_any_other_wind_up_for_the_dodge() {
        let mut o = in_the_garden();
        let kinds = &o.combat.n.kinds;
        let ring = kinds.iter().position(|k| k.attack == Attack::Ring);
        let other = kinds.iter().position(|k| k.attack != Attack::Ring);
        let (Some(ring), Some(other)) = (ring, other) else {
            panic!("a kind that rings and one that does not");
        };
        let at = [o.hum.body.x + 3.0, 0.0, o.hum.body.z];
        let land = o.clock.index(o.now) + 4;
        let c = &mut o.garden.pack.creatures[0];
        c.at = at;
        c.state = State::WindUp {
            from: land - 4,
            land,
            aim: at,
        };
        c.kind = ring;
        let a = o.ask().expect("a ring coming");
        assert_eq!(
            (a.need, a.button, a.lit),
            (Need::RingComing, Button::Bottom, Lit::Tick)
        );
        o.garden.pack.creatures[0].kind = other;
        let a = o.ask().expect("a lunge coming");
        assert_eq!((a.need, a.button), (Need::Winding, Button::Right));
        o.garden.pack.creatures[0].kind = ring;
        o.done.cleared = 2;
        assert_ne!(
            o.ask().map(|a| a.need),
            Some(Need::RingComing),
            "gone after two cleared (the strike's may show: it stands in reach)"
        );
    }
}
