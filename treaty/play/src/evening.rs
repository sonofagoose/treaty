//! The evening's end: the pool, the river to the island as night falls, the day sung back.

use sonido_theory::Key;

use crate::{Act, Here, Play, Sound, ease, secs};

/// Where the evening's end stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Hum lies down in the running water.
    Lie,
    /// The river carries him to the island, as night falls.
    River,
    /// He comes to rest on the island.
    Island,
    /// The day comes back as eight bars.
    Song,
    /// Night, after the song.
    Night,
}

impl Ending {
    /// Its name, for the log.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Ending::Lie => "Lie",
            Ending::River => "River",
            Ending::Island => "Island",
            Ending::Song => "Song",
            Ending::Night => "Night",
        }
    }
}

/// The evening's end, as far as it has come.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dusk {
    /// When dusk began to fall: the pipe's first sound.
    pub since: Option<u64>,
    /// Where the river took Hum from.
    pub(crate) river_from: [f32; 2],
    /// When the song of the day began; 0 before it is sung.
    pub song_from: u64,
}

impl Play {
    /// The pool, where the groove ends: x and z.
    pub fn pool(&self) -> [f32; 2] {
        let m = self.mouth();
        [m[0], m[2] + self.evening.pool]
    }

    /// The island, out in the lake: x and z.
    pub fn island_at(&self) -> [f32; 2] {
        let m = self.mouth();
        [m[0], m[2] + self.evening.island]
    }

    /// How far night has fallen, 0 to 1.
    pub fn night(&self, now: u64) -> f32 {
        let t = secs(now.saturating_sub(self.since));
        let full = self.evening.night;
        match self.act {
            Act::Ending(Ending::River) => full * ease(t / self.evening.river.max(0.1)),
            Act::Ending(Ending::Island)
            | Act::Ending(Ending::Song)
            | Act::Ending(Ending::Night) => full,
            Act::Dawn => {
                full * (1.0 - ease(t / self.cave.dawn.max(0.1)))
                    + 0.25 * ease(t / self.cave.dawn.max(0.1))
            }
            Act::Down => 0.25 + 0.7 * ease(t / self.cave.descend.max(0.1)),
            Act::Up => 0.95 - 0.7 * ease(t / self.cave.descend.max(0.1)),
            Act::Free(Here::Below) => 0.0,
            Act::Free(Here::Above) => match self.dusk.since {
                Some(since) => self.evening.dusk * ease(secs(now.saturating_sub(since)) / 6.0),
                None => 0.0,
            },
            _ => 0.0,
        }
    }

    /// The bar of the song playing now, if it is playing.
    pub fn song_bar(&self, now: u64) -> Option<u64> {
        (matches!(self.act, Act::Ending(Ending::Song)) && now >= self.dusk.song_from)
            .then(|| (now - self.dusk.song_from) / (4 * self.clock.beat()))
    }

    /// The day's chords as eight bars: the chords he played, in order, spread over the bars, and
    /// the last bar home, warm with the third once it is found.
    pub fn song_chords(&self) -> Vec<sonido_theory::Cell> {
        let bars = self.evening.bars.max(1) as usize;
        let home = sonido_theory::Cell::major(0);
        let played: Vec<sonido_theory::Cell> = self.chords.played.to_vec();
        let mut out = Vec::with_capacity(bars);
        for b in 0..bars - 1 {
            out.push(if played.is_empty() {
                home
            } else {
                played[b * played.len() / (bars - 1)]
            });
        }
        out.push(home);
        out
    }

    /// The evening's beats: lying in the water, the river, the island, the song, the night.
    pub(crate) fn evening_beats(&mut self, t: f32, now: u64, out: &mut Vec<Sound>) {
        match self.act {
            Act::Ending(Ending::Lie) if t >= self.evening.lie => {
                self.go(Act::Ending(Ending::River), now)
            }
            Act::Ending(Ending::River) => {
                let k = ease(t / self.evening.river.max(0.1));
                let to = self.island_at();
                self.hum.body.x = self.dusk.river_from[0] + (to[0] - self.dusk.river_from[0]) * k;
                self.hum.body.z = self.dusk.river_from[1] + (to[1] - self.dusk.river_from[1]) * k;
                self.hum.body.face = 0.0;
                if t >= self.evening.river {
                    self.go(Act::Ending(Ending::Island), now);
                }
            }
            Act::Ending(Ending::Island) if t >= self.evening.arrive => {
                // the song begins on the next one
                let k = self.clock.next(now);
                self.dusk.song_from = self.clock.at(k.div_ceil(4) * 4);
                let bars = self.evening.bars.max(1) as u64;
                let chords = self.song_chords();
                for b in 0..bars {
                    let at = self.dusk.song_from + b * 4 * self.clock.beat();
                    let cell = chords[b as usize];
                    let chord = Key::C.chord_on(cell);
                    out.push(Sound::Chord {
                        at,
                        chord: Some(chord),
                    });
                    out.push(Sound::Call {
                        at,
                        root: chord.root,
                    });
                    out.push(Sound::DripTick {
                        at,
                        one: true,
                        pitch: None,
                        wobble: false,
                    });
                    for beat in 1..4 {
                        out.push(Sound::DripTick {
                            at: at + beat * self.clock.beat(),
                            one: false,
                            pitch: None,
                            wobble: false,
                        });
                    }
                }
                out.push(Sound::Chord {
                    at: self.dusk.song_from + (bars * 4 + 2) * self.clock.beat(),
                    chord: None,
                });
                self.go(Act::Ending(Ending::Song), now);
            }
            Act::Ending(Ending::Song)
                if now
                    >= self.dusk.song_from
                        + (self.evening.bars.max(1) as u64 * 4 + 2) * self.clock.beat() =>
            {
                self.go(Act::Ending(Ending::Night), now)
            }
            Act::Ending(Ending::Night) if t >= 3.0 => self.go(Act::Dawn, now),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hands;
    use crate::testing::*;
    use accord_world::pulse::Clock;

    #[test]
    fn lying_down_in_the_pool_lets_drip_go() {
        let mut o = play();
        o.act = Act::Free(Here::Above);
        o.scene.stand = 1.0;
        o.clock = Clock::new(o.clock.bpm(), 0);
        o.spigot.flowing = true;
        o.voice.humming = true;
        o.drip.singing = true;
        let p = o.pool();
        o.hum.body.x = p[0];
        o.hum.body.z = p[1];
        let mut out = Vec::new();
        o.step(
            &Hands {
                hum_held: true,
                ..Hands::default()
            },
            50 * o.clock.beat(),
            &mut out,
        );
        assert_eq!(o.act, Act::Ending(Ending::Lie));
        assert!(!o.drip.singing && drip_off(&out));
    }
}
