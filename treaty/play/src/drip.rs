//! Drip: when he sings with Hum, when he ticks, where he is. He is the only metronome there is:
//! nothing else in the play ticks. He wakes when Hum makes music (R2 held, the whole wheel open)
//! and to count a danger in, and sleeps again after two bars of peace. Woken by Hum's music, his
//! first tick is the one. His numbers are `content/drip.toml`.

use accord_world::Content;
use serde::Deserialize;
use sonido_theory::{Note, Role, Voicing};

use crate::{Act, Here, Opening, Play, Sound, secs};

/// His tick: his note over the day's, the one's over his note, how loud the one is and the three
/// and the two and four as parts of it, and how long a tick rings.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tick {
    pub ratio: [u32; 2],
    pub one_up: [u32; 2],
    pub gain: f32,
    pub three: f32,
    pub two_four: f32,
    pub ring: f32,
}

/// How his body shows the beat (`content/drip.toml`, `[body]`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub tall: f32,
    pub narrow: f32,
    pub one_squash: f32,
    pub three_squash: f32,
    pub squash: f32,
    pub spring: f32,
    pub asleep: f32,
    pub breath: f32,
    pub breath_hz: f32,
    pub pop: f32,
    pub pop_s: f32,
    pub tilt: f32,
    pub halo: f32,
    pub point: f32,
}

/// On his tick everything blooms (`content/drip.toml`, `[bloom]`): a move louder and longer, a
/// call wider and brighter, a change of chord whole (off the tick it is `change` as loud).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bloom {
    pub move_gain: f32,
    pub move_ring: f32,
    pub call: f32,
    pub change: f32,
}

/// Drip's numbers.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// Beats of peace before he sleeps again.
    pub sleep_after: u32,
    pub tick: Tick,
    pub body: Body,
    pub bloom: Bloom,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        c.file("drip.toml")
    }
}

/// Why Drip is awake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Hum is making music: humming, or the whole wheel open, or Drip singing with him.
    Music,
    /// A danger to count in.
    Fight,
}

/// Drip, as he is now: singing with Hum, ticking, falling to his head.
#[derive(Clone, Copy, Debug)]
pub struct Drip {
    pub n: Numbers,
    /// He is singing with Hum, and since when.
    pub singing: bool,
    pub(crate) joined_at: u64,
    /// He is ticking the beat; the next beat he ticks; and when he last ticked.
    pub awake: bool,
    pub(crate) next: u64,
    pub ticked: u64,
    /// When he began to fall to Hum's head, if he has.
    pub fall: Option<u64>,
    /// His next tick wobbles, after a blow.
    pub(crate) wobble: bool,
    /// The next beat of his theme, in the opening.
    pub(crate) next_theme: u64,
    /// When he last woke, the beat of the bar his last tick was on (1 to 4), and the beats of peace
    /// he has ticked through.
    pub woke_at: u64,
    pub ticked_beat: u8,
    pub(crate) peaceful: u32,
}

impl Drip {
    /// Drip asleep, with these numbers.
    #[must_use]
    pub fn new(n: Numbers) -> Drip {
        Drip {
            n,
            singing: false,
            joined_at: 0,
            awake: false,
            next: 0,
            ticked: 0,
            fall: None,
            wobble: false,
            next_theme: 0,
            woke_at: 0,
            ticked_beat: 1,
            peaceful: 0,
        }
    }
}

impl Play {
    /// Drip sings with Hum, a fifth above, from `at`, the beat `k` the one.
    pub(crate) fn drip_joins(&mut self, k: u64, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: true });
        self.drip.singing = true;
        self.drip.joined_at = at;
        self.clock.set_one(k);
        self.voice.bar_from = None;
    }

    /// Drip stops singing at `at`.
    pub(crate) fn drip_lets_go(&mut self, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: false });
        self.drip.singing = false;
    }

    /// Whether the sample `at` is on Drip's tick: he is awake, and it is within his window of a
    /// beat. On it everything blooms.
    #[must_use]
    pub fn on_tick(&self, at: u64) -> bool {
        self.drip.awake && self.clock.nearest(at).1 <= self.window()
    }

    /// Why Drip would be awake now, if anything would wake him: free in a place, Hum's music (R2
    /// held, the whole wheel open, Drip singing with him) or a danger to count in. Everywhere else
    /// he sleeps.
    #[must_use]
    pub fn drip_woken(&self, now: u64) -> Option<Why> {
        if !self.free() {
            return None;
        }
        if self.combat.engaged(&self.here().pack, self.hum_at()) {
            Some(Why::Fight)
        } else if self.voice.humming || self.drip.singing || self.wheel_open(now) {
            Some(Why::Music)
        } else {
            None
        }
    }

    /// Where Drip points Hum when nothing threatens: the way on, once there is one to show. The
    /// spigot once it is lit; the pool once the water runs to it. None before, and none after.
    #[must_use]
    pub fn beckons(&self) -> Option<[f32; 3]> {
        if self.act != Act::Free(Here::Above) || self.under.second {
            return None;
        }
        if self.spigot.flowing {
            let p = self.pool();
            Some([p[0], 0.0, p[1]])
        } else if self.spigot.lit() {
            Some(self.foot())
        } else {
            None
        }
    }

    /// The note Drip ticks on beat `k` while he counts a danger in: its chord's root as it begins
    /// to wind up, its third and fifth on the way, its octave on the landing.
    #[must_use]
    pub fn count_note(&self, k: u64) -> Option<Note> {
        let count = self.combat.count_at(&self.here().pack, k)?;
        let chord = self.harmony.home.chord_on(count.cell);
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

    /// Drip ticking the beat while he is awake, each tick sent half a beat ahead; asleep, silent.
    /// He wakes on the next beat, and woken by Hum's music that beat is the one. After two bars
    /// with nothing to wake him he sleeps. The only metronome there is.
    pub(crate) fn tick_drip(&mut self, now: u64, out: &mut Vec<Sound>) {
        let why = self.drip_woken(now);
        if !self.drip.awake {
            let Some(why) = why else {
                return;
            };
            self.drip.awake = true;
            self.drip.woke_at = now;
            self.drip.peaceful = 0;
            self.drip.next = self.clock.next(now);
            if why == Why::Music {
                // he comes in with Hum: his first tick is the one
                self.clock.set_one(self.drip.next);
            }
        }
        // a tick more than a beat gone (the world was waiting) is passed over, not sounded late
        loop {
            let at = self.clock.at(self.drip.next);
            if at > now + self.clock.beat() / 2 {
                break;
            }
            if at + self.clock.beat() >= now {
                let beat = self.clock.in_bar(self.drip.next) as u8;
                out.push(Sound::DripTick {
                    at,
                    beat,
                    pitch: self.count_note(self.drip.next),
                    wobble: std::mem::take(&mut self.drip.wobble),
                });
                self.drip.ticked = at;
                self.drip.ticked_beat = beat;
                // while he ticks, the band plays the one with him, and a hum held swells
                if beat == 1 {
                    self.band_sounds(at, out);
                    if self.voice.humming && self.free() {
                        self.swell_bar(at, out);
                    }
                }
                // two bars of peace, and he sleeps
                self.drip.peaceful = if why.is_some() {
                    0
                } else {
                    self.drip.peaceful + 1
                };
                if self.drip.peaceful >= self.drip.n.sleep_after {
                    self.drip.awake = false;
                    self.drip.next += 1;
                    break;
                }
            }
            self.drip.next += 1;
        }
    }

    /// Drip's theme, from the moment the frame closes on him until he rides on Hum's head.
    pub(crate) fn theme(&mut self, now: u64, out: &mut Vec<Sound>) {
        // Drip's theme, from the moment the frame closes on him until he rides on Hum's head
        if matches!(
            self.act,
            Act::Opening(Opening::Close)
                | Act::Opening(Opening::Hello)
                | Act::Opening(Opening::Who)
                | Act::Opening(Opening::AskCall)
                | Act::Opening(Opening::Called)
                | Act::Opening(Opening::What)
                | Act::Opening(Opening::Bar)
                | Act::Opening(Opening::AskHum)
                | Act::Opening(Opening::Humming)
                | Act::Opening(Opening::Inside)
        ) {
            if self.drip.next_theme == 0 {
                self.drip.next_theme = self.clock.next(now);
            }
            while self.clock.at(self.drip.next_theme) <= now + self.clock.beat() / 2 {
                let at = self.clock.at(self.drip.next_theme);
                out.push(Sound::Theme {
                    at,
                    one: self.clock.is_one(self.drip.next_theme),
                });
                self.drip.next_theme += 1;
            }
        }
    }

    /// How much of the fifth's shape is drawn between Hum and Drip, 0 to 1: it blooms over half a
    /// beat from the moment Drip comes in with him.
    #[must_use]
    pub fn hum_through(&self, now: u64) -> f32 {
        if !self.drip.singing
            && !matches!(
                self.act,
                Act::Opening(Opening::Inside) | Act::Opening(Opening::Rise)
            )
        {
            return 0.0;
        }
        (now.saturating_sub(self.drip.joined_at) as f32 / (self.clock.beat() as f32 * 0.5).max(1.0))
            .clamp(0.0, 1.0)
    }

    /// Where Drip is: at the lip until the page stands, then falling to Hum's head, then riding it.
    pub fn drip_at(&self, now: u64) -> [f32; 3] {
        let lip = self.mouth();
        let head = self.hum.pose.place([0.0, self.hum.figure.perch, 0.0]);
        match self.drip.fall {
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
        !matches!(
            self.act,
            Act::Opening(Opening::Dark) | Act::Opening(Opening::Wake) | Act::Opening(Opening::Walk)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hands;
    use crate::testing::*;
    use accord_world::pulse::Clock;

    #[test]
    fn with_nothing_to_count_in_drip_sleeps_in_the_garden_whatever_the_chord() {
        let ticks = |cell: sonido_theory::Cell, metres_off: f32| {
            let mut o = play();
            o.act = Act::Free(Here::Above);
            o.scene.stand = 1.0;
            o.clock = Clock::new(o.clock.bpm(), 0);
            let f = o.foot();
            o.hum.body.x = f[0] + metres_off;
            o.hum.body.z = f[2];
            o.harmony.cell = cell;
            let mut out = Vec::new();
            let mut now = 0;
            while now < 20 * o.clock.beat() {
                o.step(&Hands::default(), now, &mut out);
                now += 800;
            }
            out.iter()
                .filter(|s| matches!(s, Sound::DripTick { .. }))
                .count()
        };
        for cell in [
            sonido_theory::Cell::major(1),
            sonido_theory::Cell::major(11),
            sonido_theory::Cell::major(0),
        ] {
            assert_eq!(ticks(cell, 2.0), 0, "{cell:?} by the spigot: asleep");
        }
        assert_eq!(
            ticks(sonido_theory::Cell::major(1), 40.0),
            0,
            "away: asleep"
        );
    }

    #[test]
    fn drip_points_to_the_spigot_once_it_is_lit_and_then_to_the_pool() {
        let mut o = play();
        o.act = Act::Free(Here::Above);
        o.scene.stand = 1.0;
        assert_eq!(o.beckons(), None, "nothing to show yet");
        o.spigot.lit_since = Some(0);
        assert_eq!(o.beckons(), Some(o.foot()));
        o.spigot.flowing = true;
        let p = o.pool();
        assert_eq!(o.beckons(), Some([p[0], 0.0, p[1]]));
    }

    #[test]
    fn a_hum_wakes_him_on_the_next_beat_which_is_the_one_and_two_bars_of_peace_put_him_to_sleep() {
        let mut o = crate::testing::in_the_garden();
        let beats = |out: &[Sound]| -> Vec<u8> {
            out.iter()
                .filter_map(|s| match s {
                    Sound::DripTick { beat, .. } => Some(*beat),
                    _ => None,
                })
                .collect()
        };
        let mut out = Vec::new();
        // three beats with nothing to wake him: silent
        let mut now = 0;
        while now < 3 * o.clock.beat() {
            o.step(&Hands::default(), now, &mut out);
            now += 800;
        }
        assert!(beats(&out).is_empty(), "asleep");
        // R2 held: he wakes, and his first tick is the one
        let press = Hands {
            hum_down: true,
            hum_held: true,
            ..Hands::default()
        };
        let held = Hands {
            hum_held: true,
            ..Hands::default()
        };
        o.step(&press, now, &mut out);
        let woke = now;
        while now < woke + 2 * o.clock.beat() {
            now += 800;
            o.step(&held, now, &mut out);
        }
        let ticks = beats(&out);
        assert_eq!(ticks.first(), Some(&1), "{ticks:?}");
        assert_eq!(ticks.get(1), Some(&2), "{ticks:?}");
        // let go: he keeps the beat two bars more, then sleeps
        out.clear();
        o.step(
            &Hands {
                hum_up: true,
                ..Hands::default()
            },
            now,
            &mut out,
        );
        let let_go = now;
        while now < let_go + 16 * o.clock.beat() {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
        }
        let after = beats(&out).len();
        assert!(
            (8..=10).contains(&after),
            "{after} ticks after the hum, then asleep"
        );
        assert!(!o.drip.awake);
    }
}
