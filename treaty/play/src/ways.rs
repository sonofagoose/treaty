//! The four ways home (`HELD.md`: "the four ways home, as four landings"), in the key of the place
//! Hum is in, as Sonido's table has them (`sonido_theory::change::cadence`): the full close (the
//! lean home), the amen (the lift home), the turn (the lean to the relative minor), and the long
//! way (a fifth falling anywhere else). Each change of chord sounds and is seen: the nearest things
//! it wakes chime, and on Drip's tick a fork strikes its root. And each way does to Hum what it
//! means: the full close throws him forward, farther the longer the lean stood, on the tick, and
//! after the long way; the amen cushions a fall; the turn and the long way only count toward the
//! next full close. The things lean in while the chord leans and spring back past upright on the
//! full close (`accord_world::things`). The numbers are `content/chords.toml`, `[ways]`.

use accord_world::Family;
use accord_world::harmony::{Call, Strike};
use sonido_theory::{Cadence, Cell, Note};

use crate::{ANSWERS, Play, RATE, Sound, Source};

impl Play {
    /// How wound the lean is now, 0 to 1: a third at once, whole once it has stood `wound_s`.
    fn wound(&self, now: u64) -> f32 {
        let w = self.harmony.ways;
        let stood = now.saturating_sub(self.chords.leaned_at) as f32 / RATE as f32;
        (stood / w.wound_s.max(0.01)).clamp(1.0 / 3.0, 1.0)
    }

    /// Each step free in a place, before the chord may change: how wound the lean is, for the
    /// things that lean in with it.
    pub(crate) fn wind(&mut self, now: u64) {
        self.harmony.wound = if self.harmony.leans(self.harmony.cell) {
            self.wound(now)
        } else {
            0.0
        };
    }

    /// The chord stepped from `before` to the chord under Hum now: the change chimes, and if it
    /// came home, or toward it, by one of the four ways, the way does what it means.
    pub(crate) fn came(&mut self, before: Cell, now: u64, out: &mut Vec<Sound>) {
        let after = self.harmony.cell;
        let w = self.harmony.ways;
        let on_tick = self.drip.awake && self.clock.nearest(now).1 <= self.window();
        // the nearest things the new chord wakes chime; on the tick, whole, and a fork on its root
        let call = Call {
            at: now,
            from: [self.hum.body.x, self.hum.body.z],
            source: ANSWERS,
            strength: 1.0,
        };
        let mut chimes = Vec::new();
        let things = if self.in_cave() {
            &mut self.below.things
        } else {
            &mut self.garden.things
        };
        things.chime(
            &self.harmony,
            call,
            if on_tick { 1.0 } else { 0.8 },
            &mut chimes,
        );
        out.extend(chimes.into_iter().map(Sound::Strike));
        if on_tick {
            out.push(Sound::Strike(Strike {
                at: now,
                family: Family::Fork,
                note: self.harmony.chord().root.up(Note::OCTAVE),
                gain: w.fork,
                dull: 0.0,
                source: Source::Chord.id(),
                ring: 0.42,
            }));
        }
        let way = self.harmony.way(before, after);
        match way {
            Some(Cadence::Authentic) => {
                // what leaned springs home: Hum thrown forward, the things back past upright
                let wound = if self.harmony.leans(before) {
                    self.wound(now)
                } else {
                    1.0 / 3.0
                };
                let chain = 1.0 + w.chain * self.chords.chain.min(w.chain_most) as f32;
                let far =
                    (w.throw * wound * if on_tick { w.on_tick } else { 1.0 } * chain).max(w.least);
                let b = &self.hum.body;
                let way = [libm::sinf(b.face), -libm::cosf(b.face)];
                self.hum.body.throw(way, far, w.throw_s);
                self.harmony.sprung = Some(wound);
                self.chords.chain = 0;
            }
            Some(Cadence::Plagal) => {
                // what rose settles: a fall cushioned
                self.hum.body.cushion(w.cushion, w.cushion_from);
            }
            Some(Cadence::Circle) => self.chords.chain += 1,
            Some(Cadence::Deceptive) | None => {}
        }
        if self.harmony.leans(after) {
            self.chords.leaned_at = now;
        }
        if let Some(way) = way {
            self.chords.came = Some((way, now));
            self.tell(format!(
                "the chord comes {} ({} to {}), at {:.1} s",
                match way {
                    Cadence::Authentic => "home, the full close",
                    Cadence::Plagal => "home, the amen",
                    Cadence::Deceptive => "round, the turn",
                    Cadence::Circle => "a step of the long way",
                },
                before.name(),
                after.name(),
                now as f32 / RATE as f32
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use sonido_theory::Cell;

    use crate::Hands;
    use crate::testing::in_the_garden;

    /// Hum in the Garden on `from`, standing still facing up the page, the lean having stood two
    /// seconds; the chord stepped by `hands` and four steps more. Where he ends, and how fast he
    /// falls.
    fn step(from: Cell, hands: Hands, airborne: bool) -> ([f32; 2], f32) {
        let mut o = in_the_garden();
        o.harmony.cell = from;
        o.chords.leaned_at = 0;
        o.hum.body.face = 0.0;
        if airborne {
            o.hum.body.y = 6.0;
            o.hum.body.vy = -10.0;
            o.hum.body.grounded = false;
        }
        let now = 2 * 48_000;
        let mut out = Vec::new();
        o.step(&hands, now, &mut out);
        let vy = o.hum.body.vy;
        for k in 1..=9u64 {
            o.step(&Hands::default(), now + k * 800, &mut out);
        }
        ([o.hum.body.x, o.hum.body.z], vy)
    }

    #[test]
    fn the_full_close_throws_hum_forward_and_the_amen_cushions_a_fall() {
        let still = step(Cell::major(1), Hands::default(), false).0;
        // G to C: the full close, the lean wound whole, off the tick: thrown 6 m up the page
        let close = Hands {
            flat: true,
            ..Hands::default()
        };
        let thrown = step(Cell::major(1), close, false).0;
        let gone = still[1] - thrown[1];
        assert!((5.5..6.5).contains(&gone), "thrown {gone} m");
        // F to C: the amen; falling at 10 m/s, his fall cushioned to 4.5 and the pull after it
        let amen = Hands {
            sharp: true,
            ..Hands::default()
        };
        let (_, vy) = step(Cell::major(11), amen, true);
        let (_, plain) = step(Cell::major(11), Hands::default(), true);
        assert!(vy > -6.0 && plain < -9.0, "cushioned {vy}, not {plain}");
        // C to G: no way home, and nothing thrown
        let lean = Hands {
            sharp: true,
            ..Hands::default()
        };
        let from_home = step(Cell::major(0), lean, false).0;
        assert!((from_home[1] - still[1]).abs() < 0.01);
    }
}
