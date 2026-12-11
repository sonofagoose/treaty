//! The band: the creatures brought home, sounding with Hum. It keeps no time of its own, since
//! Drip is the only metronome: it answers a change of chord once, and plays on the bar's one only
//! while Drip ticks.

use accord_world::Family;
use accord_world::harmony::Strike;
use sonido_theory::Note;

use crate::{Play, RATE, Sound, Source};

impl Play {
    /// How many creatures are home.
    #[must_use]
    pub fn band_size(&self) -> usize {
        self.combat.band.len()
    }

    /// The band sounds from `at`: each creature home the root of the chord under Hum, low, a
    /// twentieth of a second after the one before it.
    pub(crate) fn band_sounds(&self, at: u64, out: &mut Vec<Sound>) {
        let root = self.harmony.chord().root;
        let low = root
            .checked_down(Note::OCTAVE)
            .and_then(|n| n.checked_down(Note::OCTAVE))
            .unwrap_or(root);
        for i in 0..self.band_size() as u64 {
            out.push(Sound::Strike(Strike {
                at: at + i * u64::from(RATE) / 20,
                family: Family::String,
                note: low,
                gain: self.n.fight.band_gain,
                dull: 0.2,
                source: Source::Band.id(),
                ring: 0.0,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use accord_world::combat::State;
    use sonido_theory::Cell;

    use crate::testing::in_the_garden;
    use crate::{Hands, Sound, Source};

    fn band(out: &[Sound]) -> usize {
        out.iter()
            .filter(|s| matches!(s, Sound::Strike(k) if k.source == Source::Band.id()))
            .count()
    }

    #[test]
    fn the_band_keeps_no_time_while_drip_sleeps_and_answers_a_change_of_chord_once() {
        let mut o = in_the_garden();
        let mut c = o.garden.pack.creatures.remove(0);
        c.state = State::Healed { orbit: 0.0 };
        o.combat.band.push(c);
        let mut out = Vec::new();
        // eight bars with nothing to wake Drip: not a sound from the band
        let bars = 8 * 4 * o.clock.beat();
        let mut now = 0;
        while now < bars {
            o.step(&Hands::default(), now, &mut out);
            now += 800;
        }
        assert!(!o.drip.awake);
        assert_eq!(band(&out), 0, "asleep, the band is silent");
        // the chord steps: one answer, and no more after it
        out.clear();
        o.step(
            &Hands {
                flat: true,
                ..Hands::default()
            },
            now,
            &mut out,
        );
        assert_eq!(o.harmony.cell, Cell::major(11));
        assert_eq!(band(&out), 1, "one creature home, one answer");
        out.clear();
        for _ in 0..600 {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
        }
        assert_eq!(band(&out), 0);
    }
}
