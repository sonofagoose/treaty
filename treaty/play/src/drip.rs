//! Drip: when he sings with Hum, when he ticks, where he is. He is the only metronome there is:
//! nothing else in the play ticks.

use sonido_theory::{Degree, Key, Note, Role, Voicing};

use crate::{Phase, Play, Sound, secs};

impl Play {
    /// Drip sings with Hum, a fifth above, from `at`, the beat `k` the one.
    pub(crate) fn drip_joins(&mut self, k: u64, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: true });
        self.drip_singing = true;
        self.joined_at = at;
        self.clock.set_one(k);
        self.hum_bar_from = None;
    }

    /// Drip stops singing at `at`.
    pub(crate) fn drip_lets_go(&mut self, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: false });
        self.drip_singing = false;
    }

    /// Whether Drip is awake to tick. He sleeps while things are simple: in the Garden he wakes at
    /// the spigot while its handle is worked away from home, ticking the beat a stroke comes home
    /// on, and while he sings with Hum. Everywhere else he sleeps.
    #[must_use]
    pub fn drip_wakes(&self) -> bool {
        if self.phase != Phase::Garden {
            return false;
        }
        let away = Key::C.chord_degree(self.harmony.cell) != Some(Degree::Tonic);
        (self.near_spigot() && away && !self.spigot.flowing)
            || self.drip_singing
            || self.combat.engaged(self.hum_at())
    }

    /// The note Drip ticks on beat `k` while he counts a danger in: its chord's root as it begins
    /// to wind up, its third and fifth on the way, its octave on the landing.
    #[must_use]
    pub fn count_note(&self, k: u64) -> Option<Note> {
        let count = self.combat.count_at(k)?;
        let chord = Key::C.chord_on(count.cell);
        let root = chord.root;
        let members = chord.plain(Voicing::TRIAD);
        let of = |role: Role| {
            members
                .iter()
                .find(|&(_, r)| r == role)
                .map_or(root, |(n, _)| n)
        };
        let from_start = count.of - count.left;
        Some(if count.left == 0 {
            root.up(Note::OCTAVE)
        } else if from_start == 0 {
            root
        } else if count.left == 1 {
            of(Role::Fifth)
        } else if self.harmony.third {
            of(Role::Third)
        } else {
            of(Role::Fifth)
        })
    }

    /// Drip ticking the beat while he wakes, each tick sent half a beat ahead; asleep, silent. The
    /// only metronome there is.
    pub(crate) fn tick_drip(&mut self, now: u64, out: &mut Vec<Sound>) {
        let awake = self.drip_wakes();
        if awake && !self.drip_awake {
            // he wakes on the next beat
            self.drip_next = self.clock.next(now);
        }
        self.drip_awake = awake;
        if !awake {
            return;
        }
        // a tick more than a beat gone (the world was waiting) is passed over, not sounded late
        loop {
            let at = self.clock.at(self.drip_next);
            if at > now + self.clock.beat() / 2 {
                break;
            }
            if at + self.clock.beat() >= now {
                out.push(Sound::DripTick {
                    at,
                    one: self.clock.is_one(self.drip_next),
                    pitch: self.count_note(self.drip_next),
                    wobble: std::mem::take(&mut self.drip_wobble),
                });
                self.drip_ticked = at;
            }
            self.drip_next += 1;
        }
    }

    /// Drip's theme, from the moment the frame closes on him until he rides on Hum's head.
    pub(crate) fn theme(&mut self, now: u64, out: &mut Vec<Sound>) {
        // Drip's theme, from the moment the frame closes on him until he rides on Hum's head
        if matches!(
            self.phase,
            Phase::Close
                | Phase::Hello
                | Phase::Who
                | Phase::AskCall
                | Phase::Called
                | Phase::What
                | Phase::Bar
                | Phase::AskHum
                | Phase::Humming
                | Phase::Inside
        ) {
            if self.next_theme == 0 {
                self.next_theme = self.clock.next(now);
            }
            while self.clock.at(self.next_theme) <= now + self.clock.beat() / 2 {
                let at = self.clock.at(self.next_theme);
                out.push(Sound::Theme {
                    at,
                    one: self.clock.is_one(self.next_theme),
                });
                self.next_theme += 1;
            }
        }
    }

    /// How much of the fifth's shape is drawn between Hum and Drip, 0 to 1: it blooms over half a
    /// beat from the moment Drip comes in with him.
    #[must_use]
    pub fn hum_through(&self, now: u64) -> f32 {
        if !self.drip_singing && !matches!(self.phase, Phase::Inside | Phase::Rise) {
            return 0.0;
        }
        (now.saturating_sub(self.joined_at) as f32 / (self.clock.beat() as f32 * 0.5).max(1.0))
            .clamp(0.0, 1.0)
    }

    /// Where Drip is: at the lip until the page stands, then falling to Hum's head, then riding it.
    pub fn drip(&self, now: u64) -> [f32; 3] {
        let lip = self.mouth();
        let head = [self.body.x, self.figure.perch + self.body.y, self.body.z];
        match self.drip_fall {
            Some(from) if now >= from => {
                let t = (secs(now - from) / 0.6).clamp(0.0, 1.0);
                let y = lip[1] + (head[1] - lip[1]) * t * t;
                [
                    lip[0] + (head[0] - lip[0]) * t,
                    y,
                    lip[2] + (head[2] - lip[2]) * t,
                ]
            }
            _ => lip,
        }
    }

    /// Whether Drip is there to be seen: from the moment the drops stop.
    pub fn drip_shown(&self) -> bool {
        !matches!(self.phase, Phase::Dark | Phase::Wake | Phase::Walk)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hands;
    use crate::testing::*;
    use accord_world::pulse::Clock;

    #[test]
    fn at_the_spigot_away_from_home_drip_ticks_every_beat_and_sleeps_at_home() {
        let ticks = |cell: sonido_theory::Cell, metres_off: f32| {
            let mut o = play();
            o.phase = Phase::Garden;
            o.stand = 1.0;
            o.clock = Clock::new(o.clock.bpm(), 0);
            let f = o.foot();
            o.body.x = f[0] + metres_off;
            o.body.z = f[2];
            o.harmony.cell = cell;
            let mut out = Vec::new();
            let mut now = 0;
            while now < 20 * o.clock.beat() {
                o.step(&Hands::default(), now, &mut out);
                now += 800;
            }
            let (from, to) = (6 * o.clock.beat(), 18 * o.clock.beat());
            let ticks: Vec<u64> = out
                .iter()
                .filter_map(|s| match s {
                    Sound::DripTick { at, .. } if *at >= from && *at < to => Some(*at),
                    _ => None,
                })
                .collect();
            // never two on one beat, and every one on a beat
            assert!(ticks.iter().all(|at| at % o.clock.beat() == 0), "{ticks:?}");
            ticks.len()
        };
        assert_eq!(
            ticks(sonido_theory::Cell::major(1), 2.0),
            12,
            "the lean at the spigot: every beat"
        );
        assert_eq!(
            ticks(sonido_theory::Cell::major(11), 2.0),
            12,
            "the lift at the spigot: every beat"
        );
        assert_eq!(ticks(sonido_theory::Cell::major(0), 2.0), 0, "home: asleep");
        assert_eq!(
            ticks(sonido_theory::Cell::major(1), 40.0),
            0,
            "away from the spigot: asleep"
        );
    }
}
