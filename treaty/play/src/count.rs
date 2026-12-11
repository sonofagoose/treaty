//! The count-in (Morgan, 2026-12-06: "R2 is also a tap tempo... after 4 taps it sets Drip's
//! tempo"; to another model, 2026-12-07: the tap's length "should be adjusted and based on the
//! actual range of allowed tempos to set... and maybe a tap tempo should round to it's nearest
//! whole number for simplicity"). R2 let go within half the shortest beat the pulse allows is a
//! tap: a short "mm", and a ring at Hum's feet. Held longer it is a hum, and the count begins
//! again. Four taps (`pulse.toml`: `count_taps`) whose gaps agree (`count_even`), at a tempo the
//! pulse allows, free in a place with nothing threatening: Drip lifts his head at the second, and on
//! the beat where the next tap would land he comes in on the one, at the tempo the taps made to the
//! nearest whole number a minute, and the band falls in with him. A tap never lands a hum: a
//! landing needs a bar held.

use crate::{Play, RATE, secs};

/// The most taps a count may ask for.
const MOST: usize = 8;

/// The count so far.
#[derive(Clone, Copy, Debug, Default)]
pub struct Count {
    /// When each tap of the count so far went down, oldest first.
    taps: [u64; MOST],
    n: usize,
    /// When the press held now went down, free in a place.
    pressed: Option<u64>,
    /// The beat Drip comes in on, as the one, once a count is made while he sleeps.
    pub(crate) one: Option<u64>,
    /// The last few taps, for their rings of light, whatever became of their count.
    rung: [u64; 4],
}

impl Count {
    /// When the taps of the count so far went down, oldest first.
    #[must_use]
    pub fn taps(&self) -> &[u64] {
        &self.taps[..self.n]
    }

    /// When the last few taps went down, for their rings.
    #[must_use]
    pub fn rung(&self) -> &[u64] {
        &self.rung
    }

    /// The oldest tap goes, and the rest may yet make a count.
    fn drop_oldest(&mut self) {
        self.taps.copy_within(1..self.n, 0);
        self.n -= 1;
    }
}

impl Play {
    /// Samples within which R2 let go is a tap: half the shortest beat the pulse allows.
    pub(crate) fn tap(&self) -> u64 {
        (f64::from(RATE) * 30.0 / f64::from(self.pulse.max_bpm.max(1))).round() as u64
    }

    /// Samples after which a tap no longer belongs to the count before it: the longest beat the
    /// pulse allows, and as much again as a gap may be off.
    fn tap_gap(&self) -> u64 {
        let p = self.pulse;
        let beat = f64::from(RATE) * 60.0 / f64::from(p.min_bpm.max(1));
        (beat * (1.0 + f64::from(p.count_even))).round() as u64
    }

    /// Whether Hum's hum has been held longer than a tap: a hum, and not a count's tap.
    #[must_use]
    pub fn hum_past_tap(&self, now: u64) -> bool {
        self.voice.humming && self.count.pressed.is_none_or(|p| now >= p + self.tap())
    }

    /// How many taps the count has, while it is still going: Drip lifts his head at the second.
    #[must_use]
    pub fn counting(&self, now: u64) -> usize {
        match self.count.taps().last() {
            Some(&t) if now <= t + self.tap_gap() => self.count.n,
            _ => 0,
        }
    }

    /// R2 went down at `press`: free in a place, it may be a tap.
    pub(crate) fn count_press(&mut self, press: u64) {
        self.count.pressed = self.free().then_some(press);
    }

    /// R2 came up at `at`: short, free and with nothing threatening, it is a tap, and enough taps
    /// that agree count Drip in. Held longer, or in a fight, the count begins again.
    pub(crate) fn count_let_go(&mut self, at: u64, now: u64) {
        let Some(press) = self.count.pressed.take() else {
            return;
        };
        let calm = self.free() && !self.combat.engaged(&self.here().pack, self.hum_at());
        if !calm || at.saturating_sub(press) > self.tap() {
            self.count.n = 0;
            return;
        }
        let gap = self.tap_gap();
        let c = &mut self.count;
        if c.n > 0 && press.saturating_sub(c.taps[c.n - 1]) > gap {
            c.n = 0;
        }
        if c.n == MOST {
            c.drop_oldest();
        }
        c.taps[c.n] = press;
        c.n += 1;
        c.rung.rotate_left(1);
        c.rung[3] = press;
        let want = (self.pulse.count_taps as usize).clamp(2, MOST);
        if self.count.n >= want {
            self.judge(want, now);
        }
    }

    /// The last `want` taps: if their gaps agree at a tempo the pulse allows, Drip comes in on the
    /// one where the next would land, at that tempo; if not, the oldest goes.
    fn judge(&mut self, want: usize, now: u64) {
        let c = &self.count;
        let taps = &c.taps[c.n - want..c.n];
        let gaps: Vec<f64> = taps.windows(2).map(|w| (w[1] - w[0]) as f64).collect();
        let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
        let p = self.pulse;
        let even = gaps
            .iter()
            .all(|g| (g - mean).abs() <= f64::from(p.count_even) * mean);
        let bpm = if mean > 0.0 {
            (60.0 * f64::from(RATE) / mean).round() as u32
        } else {
            0
        };
        if !even || !(p.min_bpm..=p.max_bpm).contains(&bpm) {
            self.count.drop_oldest();
            return;
        }
        let next = (taps[want - 1] + mean.round() as u64).max(now + 1);
        let k = self.clock.count_in(now, next, bpm);
        self.count.n = 0;
        if self.drip.awake {
            // ticking already: his next tick is the one, at the new tempo
            self.drip.next = k;
            self.drip.peaceful = 0;
        } else {
            self.count.one = Some(k);
        }
        self.done.counts += 1;
        self.tell(format!(
            "the count-in: {want} taps at {bpm} a minute, and Drip comes in on the one at {:.1} s, \
             at {:.1} s",
            secs(next),
            secs(now)
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::in_the_garden;
    use crate::{Hands, Play, RATE, Sound};

    /// R2 pressed at `press` and let go `held` seconds later, stepping every 800 samples between;
    /// then steps on to `until`.
    fn tap(o: &mut Play, now: &mut u64, press: u64, held: f32, out: &mut Vec<Sound>) {
        while *now + 800 <= press {
            *now += 800;
            o.step(&Hands::default(), *now, out);
        }
        *now = press;
        let down = Hands {
            hum_down: true,
            hum_held: true,
            hum_at: Some(press),
            ..Hands::default()
        };
        o.step(&down, *now, out);
        let release = press + (held * RATE as f32) as u64;
        while *now + 800 < release {
            *now += 800;
            o.step(
                &Hands {
                    hum_held: true,
                    ..Hands::default()
                },
                *now,
                out,
            );
        }
        *now = release;
        let up = Hands {
            hum_up: true,
            hum_up_at: Some(release),
            ..Hands::default()
        };
        o.step(&up, *now, out);
    }

    fn ticks(out: &[Sound]) -> Vec<(u64, u8)> {
        out.iter()
            .filter_map(|s| match s {
                Sound::DripTick { at, beat, .. } => Some((*at, *beat)),
                _ => None,
            })
            .collect()
    }

    /// Taps `gaps` seconds apart from a start a few beats in, each held `held`; then two beats on.
    fn count(gaps: &[f32], held: f32) -> (Play, Vec<Sound>, u64) {
        let mut o = in_the_garden();
        let mut out = Vec::new();
        let mut now = 0;
        let mut at = 3 * o.clock.beat() + 7_000;
        tap(&mut o, &mut now, at, held, &mut out);
        for g in gaps {
            at += (g * RATE as f32) as u64;
            tap(&mut o, &mut now, at, held, &mut out);
        }
        let last = at;
        let end = now + 2 * o.clock.beat();
        while now < end {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
        }
        (o, out, last)
    }

    #[test]
    fn four_even_taps_count_drip_in_on_the_one_where_a_fifth_would_land() {
        // 0.55 s apart: 109.09 a minute, to the nearest whole number 109
        let (o, out, last) = count(&[0.55, 0.55, 0.55], 0.1);
        assert_eq!(o.clock.bpm(), 109);
        let fifth = last + (0.55 * RATE as f32) as u64;
        let t = ticks(&out);
        assert!(!t.is_empty(), "Drip came in");
        assert_eq!(t[0].1, 1, "on the one: {t:?}");
        assert!(
            t[0].0.abs_diff(fifth) <= 2,
            "where a fifth tap would land: {t:?} {fifth}"
        );
        assert!(
            t.iter().all(|&(at, _)| at >= fifth),
            "and not before: {t:?}"
        );
        assert_eq!(o.done.counts, 1);
    }

    #[test]
    fn taps_alone_never_wake_drip_and_a_hum_does_after_a_taps_length() {
        // three taps: no count, and no tick
        let (mut o, mut out, last) = count(&[0.55, 0.55], 0.1);
        assert!(ticks(&out).is_empty(), "three taps: Drip sleeps");
        assert_eq!(o.clock.bpm(), 96, "and the tempo stays");
        assert_eq!(o.counting(last), 3, "his head lifted");
        let later = last + 2 * RATE as u64;
        assert_eq!(o.counting(later), 0, "and the count lapses");
        // a hum held past a tap's length wakes him
        let mut now = later;
        tap(&mut o, &mut now, later, 1.5, &mut out);
        assert!(!ticks(&out).is_empty(), "a hum wakes him");
    }

    #[test]
    fn uneven_too_fast_too_slow_or_held_long_and_nothing_is_counted() {
        for (gaps, held, why) in [
            (vec![0.5, 0.7, 0.5], 0.1, "uneven"),
            (vec![0.3, 0.3, 0.3], 0.1, "200 a minute: too fast"),
            (vec![1.2, 1.2, 1.2], 0.1, "50 a minute: too slow"),
            (vec![0.55, 0.55, 0.55], 0.3, "held past a tap: hums"),
        ] {
            let (o, _, _) = count(&gaps, held);
            assert_eq!(o.clock.bpm(), 96, "{why}");
            assert_eq!(o.done.counts, 0, "{why}");
        }
    }

    #[test]
    fn a_steady_tapper_is_counted_once_the_last_four_agree() {
        // a stumble, then four even: the stumble drops off and the four count
        let (o, _, _) = count(&[0.9, 0.5, 0.5, 0.5], 0.1);
        assert_eq!(o.clock.bpm(), 120);
        assert_eq!(o.done.counts, 1);
    }

    #[test]
    fn a_count_in_a_fight_is_no_count() {
        let mut o = in_the_garden();
        let wild = o.garden.pack.creatures[0].at;
        [o.hum.body.x, o.hum.body.y, o.hum.body.z] = wild;
        let mut out = Vec::new();
        let mut now = 0;
        let mut at = 3 * o.clock.beat();
        for _ in 0..4 {
            tap(&mut o, &mut now, at, 0.1, &mut out);
            at += (0.55 * RATE as f32) as u64;
        }
        assert_eq!(o.done.counts, 0);
        assert_eq!(o.clock.bpm(), 96);
    }
}
