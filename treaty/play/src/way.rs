//! The way on, as Drip points it when nothing threatens (a danger comes first: `Play::points`):
//! - in the Garden, the lit spigot, then the pool;
//! - before that, once Hum has come no nearer a landmark for a while, the next thing on the way to
//!   the nearest one not yet won, in its chord's colour: its first step, then the next, as each
//!   stands on its chord, then its creature, then its spring;
//! - on the second evening the well, in the pool;
//! - under the Garden, once Hum has hummed there, where the water falls: the way back up.
//!
//! Its numbers are `content/drip.toml`, `[point]`.

use accord_world::event::Family;
use accord_world::harmony::Strike;
use sonido_theory::{Cell, Note};

use crate::{Act, Here, Play, Sound, Source, secs};

/// Where Drip points, and in whose colour: a landmark's chord or a danger's, or his own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beckon {
    pub at: [f32; 3],
    pub cell: Option<Cell>,
}

/// How far Hum has come toward a landmark: the highest he has stood on one not yet won, how calm
/// its creatures are, and since when he has come no farther; and whether Drip points at one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Way {
    height: f32,
    calm: u32,
    pub since: u64,
    pointing: bool,
}

impl Play {
    /// Each step free in the Garden: whether Hum has come any farther toward a landmark; and as
    /// Drip turns to point at one, a soft note of its chord's root.
    pub(crate) fn way_step(&mut self, now: u64, out: &mut Vec<Sound>) {
        let t = &self.garden.terrain;
        let b = &self.hum.body;
        let height = t
            .platforms
            .iter()
            .filter(|p| p.group.is_some_and(|g| !t.won(g)))
            .filter(|p| b.grounded && p.shape.holds(b.x, b.z, 0.0) && (p.top - b.y).abs() < 0.3)
            .map(|p| p.top)
            .fold(0.0, f32::max);
        let calm: u32 = self
            .garden
            .pack
            .creatures
            .iter()
            .map(|c| match c.state {
                accord_world::combat::State::Listening { .. } => 1,
                accord_world::combat::State::Lassoed { locked } => 2 + u32::from(locked),
                _ => 0,
            })
            .sum();
        if height > self.way.height + 0.2 || calm > self.way.calm {
            self.way.since = now;
            self.way.height = self.way.height.max(height);
        }
        self.way.calm = calm;
        let to = self.beckons().and_then(|b| b.cell);
        if let Some(cell) = to
            && !self.way.pointing
        {
            let root = self.harmony.home.chord_on(cell).root;
            out.push(Sound::Strike(Strike {
                at: now,
                family: Family::Fork,
                note: root.up(Note::OCTAVE),
                gain: self.drip.n.point.gain,
                dull: 0.0,
                source: Source::Drip.id(),
                ring: 0.6,
            }));
            self.tell(format!(
                "Drip points the way to a landmark, at {:.1} s",
                secs(now)
            ));
        }
        self.way.pointing = to.is_some();
    }

    /// A landmark is won: the way begins again from here.
    pub(crate) fn way_won(&mut self, now: u64) {
        self.way.since = now;
        self.way.height = 0.0;
    }

    /// Where Drip points now: the danger landing soonest, in its chord's colour; or the way on.
    #[must_use]
    pub fn points(&self) -> Option<Beckon> {
        self.free()
            .then(|| self.combat.threat(&self.here().pack, &self.clock))
            .flatten()
            .map(|t| Beckon {
                at: t.at,
                cell: Some(t.cell),
            })
            .or_else(|| self.beckons())
    }

    /// Where Drip points Hum when nothing threatens, if anywhere.
    #[must_use]
    pub fn beckons(&self) -> Option<Beckon> {
        let own = |at: [f32; 3]| Some(Beckon { at, cell: None });
        match self.act {
            Act::Free(Here::Above) if self.under.second => {
                let p = self.pool();
                (self.under.since == 0)
                    .then_some(())
                    .and_then(|()| own([p[0], 0.0, p[1]]))
            }
            Act::Free(Here::Above) => {
                if self.spigot.flowing {
                    let p = self.pool();
                    own([p[0], 0.0, p[1]])
                } else if self.spigot.lit() {
                    own(self.foot())
                } else {
                    self.landmark_way()
                }
            }
            Act::Free(Here::Below) if self.done.hummed_under => {
                let f = self.cave.falls;
                own([f[0], 0.0, f[1]])
            }
            _ => None,
        }
    }

    /// Once Hum has come no nearer a landmark for a while: the next thing on the way to the nearest
    /// one not yet won.
    fn landmark_way(&self) -> Option<Beckon> {
        let since = self.way.since.max(self.since);
        if secs(self.now.saturating_sub(since)) < self.drip.n.point.after {
            return None;
        }
        let t = &self.garden.terrain;
        let b = &self.hum.body;
        let far = |s: [f32; 3]| (s[0] - b.x).powi(2) + (s[2] - b.z).powi(2);
        let l = t
            .landmarks
            .iter()
            .filter(|l| !t.won(l.group))
            .min_by(|x, y| far(x.spring).total_cmp(&far(y.spring)))?;
        let cell = Some(l.cell);
        // its platforms as they stand on its own chord, low to high: the lowest still above him
        let mut steps: Vec<(f32, usize)> = (0..t.platforms.len())
            .filter(|&p| t.platforms[p].group == Some(l.group))
            .filter_map(|p| Some((t.top_on(p, l.cell)?, p)))
            .collect();
        steps.sort_by(|x, y| x.0.total_cmp(&y.0));
        if let Some(&(top, p)) = steps.iter().find(|(top, _)| *top > b.y + t.step_up) {
            let m = t.platforms[p].shape.middle();
            return Some(Beckon {
                at: [m[0], top, m[1]],
                cell,
            });
        }
        // up on it: its creature, then its spring
        let at = self
            .garden
            .pack
            .creatures
            .iter()
            .find(|c| c.group == l.group && !c.healed())
            .map_or(l.spring, |c| c.at);
        Some(Beckon { at, cell })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{in_the_garden, play};
    use crate::{RATE, Sound};

    #[test]
    fn drip_points_to_the_spigot_once_it_is_lit_and_then_to_the_pool() {
        let mut o = play();
        o.act = Act::Free(Here::Above);
        o.scene.stand = 1.0;
        assert_eq!(o.beckons(), None, "nothing to show yet");
        o.spigot.lit_since = Some(0);
        assert_eq!(o.beckons().map(|b| b.at), Some(o.foot()));
        o.spigot.flowing = true;
        let p = o.pool();
        assert_eq!(o.beckons().map(|b| b.at), Some([p[0], 0.0, p[1]]));
    }

    #[test]
    fn drip_points_at_a_landmark_only_after_a_while_without_progress_and_a_danger_comes_first() {
        let mut o = in_the_garden();
        let terrace = o.garden.terrain.landmarks[0];
        let mut out: Vec<Sound> = Vec::new();
        o.now = 5 * u64::from(RATE);
        o.way_step(o.now, &mut out);
        assert_eq!(o.beckons(), None, "not yet: he has only just come");
        o.now = 21 * u64::from(RATE);
        o.way_step(o.now, &mut out);
        let b = o.beckons().expect("a while without progress: he points");
        assert_eq!(b.cell, Some(terrace.cell), "in the landmark's colour");
        // at the first step on the way, standing as it will on the landmark's chord
        let step = o.garden.terrain.platforms[0];
        assert_eq!([b.at[0], b.at[2]], step.shape.middle());
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Strike(st) if st.source == Source::Drip.id())),
            "he says so, softly"
        );
        // standing on it, the next
        let next = o.garden.terrain.platforms[1].shape.middle();
        o.hum.body.y = step.top;
        o.hum.body.grounded = true;
        let m = step.shape.middle();
        o.hum.body.x = m[0];
        o.hum.body.z = m[1];
        o.way_step(o.now, &mut out);
        assert_eq!(o.beckons(), None, "a step up is progress: he waits again");
        o.now += 21 * u64::from(RATE);
        let b = o.beckons().expect("and then the next");
        assert_eq!([b.at[0], b.at[2]], next);
        // a danger outranks the way: one winding up, Drip faces it in its colour
        let c = &mut o.garden.pack.creatures[0];
        c.state = accord_world::combat::State::WindUp {
            from: 0,
            land: 1,
            aim: [m[0], step.top, m[1]],
        };
        let (at, cell) = (c.at, c.cell);
        assert_eq!(
            o.points(),
            Some(Beckon {
                at,
                cell: Some(cell)
            })
        );
    }
}
