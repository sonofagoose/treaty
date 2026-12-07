//! Treaty's play: the rules and the story, over Accord's world. It takes the [`Hands`] and asks for
//! [`Sound`]s; it never draws, sounds or reads the machine (the program does those), and Accord
//! knows nothing of it.
//!
//! The opening, as Morgan told it (`material/the-opening.md`; `archive/design/the-pulse.md`, "The opening,
//! as Morgan told it"), followed beat by beat:
//!
//! 1. Black, then Hum wakes, seen from above on what looks like a flat page.
//! 2. Drops come in from the top and splash partway down to him, one to a beat.
//! 3. He walks up to the commotion: a spigot standing out of the ground, curving back down.
//! 4. As he stops, so do the drops; the last one hangs at the lip. That is Drip.
//! 5. The frame closes on Drip, and a small beat at the drops' tempo comes in: Drip's theme.
//! 6. Drip's hello, and "and who are you?", in captions.
//! 7. R1 is asked for; it rings; "Er, hum? what's that?"
//! 8. Drip pulses with his theme, and R1 is asked for in time: a bar of calls on the beat.
//! 9. The bar earns R2: Hum hums with Drip and lets go on his tick.
//! 10. "Oh, you're in.": the page stands up, the asters are as tall as cathedrals, and Drip lands
//!     on Hum's head.
//!
//! The scene is his. Its staging is Claude's and its numbers are `content/opening.toml`. Drip's
//! words are his, and an empty one shows nothing.
//!
//! Where each part lives: [`opening`] the dark to the page standing; `singing` the call and the
//! hum; `drip` Drip, the only metronome; `garden` the Garden's play; `evening` the evening's end;
//! `cave` the second evening; `hum` Hum's body and the eye; [`done`] what Hum has done and the
//! songbook's pages; [`spigot`] the Garden's instrument; [`numbers`] the numbers from content.

mod cave;
pub mod done;
mod drip;
mod evening;
mod garden;
mod hands;
mod hum;
pub mod numbers;
pub mod opening;
mod singing;
mod sound;
pub mod spigot;

pub use cave::Yesterday;
pub use done::Done;
pub use hands::Hands;
pub use hum::Eye;
pub use numbers::{Cave, Evening, Numbers};
pub use sound::Sound;

use accord_world::body::{Body, Legs};
use accord_world::garden::Garden;
use accord_world::{Content, RATE};
use sonido_theory::{Note, REFERENCE_C_HZ, pulse};

use crate::spigot::Spigot;

/// Where the opening stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Dark,
    Wake,
    Walk,
    Hang,
    Close,
    Hello,
    Who,
    AskCall,
    Called,
    What,
    Bar,
    AskHum,
    Humming,
    Inside,
    Rise,
    Garden,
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
    /// The night lifting; then the second evening, which is the Garden again, the water running
    /// down the well in the pool.
    Dawn,
    /// Going down the well with the water.
    Descend,
    /// Under the Garden: the ground is A and E, and Hum is the third.
    Cave,
    /// Back up the well.
    Ascend,
}

/// A drop: born at the spout's mouth one beat before it lands.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub born: u64,
    pub lands: u64,
    pub one: bool,
}

/// The opening, as it is now.
pub struct Play {
    pub n: Numbers,
    pub legs: Legs,
    pub body: Body,
    pub phase: Phase,
    /// The sample the phase began on.
    pub since: u64,
    /// Samples in a beat of the day's pulse, and the sample of beat nought.
    pub beat: u64,
    pub origin: u64,
    pub drops: Vec<Drop>,
    next_drop: u64,
    next_theme: u64,
    /// The page standing: 0 lying flat, 1 standing.
    pub stand: f32,
    /// Calls on the beat in a row, and the beat of the last.
    pub count: u32,
    last_beat: Option<u64>,
    hum_since: u64,
    /// Which beat of every four is the one of the bar Hum is making: Drip's accent follows him.
    bar_one: u64,
    /// The first beat of the bar Hum and Drip are humming together.
    hum_bar_from: Option<u64>,
    /// "Oh, you're in." has been said.
    said_inside: bool,
    /// Drip is singing with Hum, and since when.
    pub drip_singing: bool,
    joined_at: u64,
    /// Where Hum stood as the frame began to close on Drip.
    close_from: [f32; 2],
    pub humming: bool,
    /// The caption showing, and since when.
    pub caption: Option<(String, u64)>,
    /// The soft line asking for a button.
    pub prompt: Option<String>,
    /// Calls, for their rings of light: when, and where Hum stood.
    pub rings: Vec<(u64, [f32; 2])>,
    /// The view's turn and tilt, standing.
    pub look: [f32; 2],
    /// Steps since the right stick last moved, how far the follow has eased in, and the eased run.
    rested: u32,
    follow_in: f32,
    view_run: f32,
    /// Drip ticking the beat, the next beat he ticks, and when he last ticked.
    pub drip_awake: bool,
    drip_next: u64,
    pub drip_ticked: u64,
    /// When Drip began to fall to Hum's head, if he has.
    pub drip_fall: Option<u64>,
    /// The day's note.
    pub day: Note,
    /// The Garden, waiting under the page until it stands.
    pub garden: Garden,
    /// The Garden's instrument.
    pub spigot: Spigot,
    /// The evening's end.
    pub evening: Evening,
    /// When dusk began to fall: the pipe's first sound.
    pub dusk_since: Option<u64>,
    /// The second evening.
    pub cave: Cave,
    /// The first evening, kept.
    pub yesterday: Yesterday,
    /// When the cave was entered.
    pub cave_since: u64,
    /// The second evening: the water runs down the well.
    pub second: bool,
    /// What Hum has done, for the songbook.
    pub done: Done,
    /// Hum was against a solid last step: a touch sounds as it begins.
    touching: bool,
    /// Where Hum stood when he went under.
    descend_from: [f32; 2],
    /// R1 held since this sample, if it is; and the cell the right stick points at on the wheel.
    pub wheel_since: Option<u64>,
    pub pointing: Option<sonido_theory::Cell>,
    /// The chords Hum played through the day, in order, for the song.
    pub day_chords: Vec<sonido_theory::Cell>,
    /// Where the river took him from.
    river_from: [f32; 2],
    /// The song's first bar.
    /// When the song of the day began; 0 before it is sung.
    pub song_from: u64,
}

fn secs(samples: u64) -> f32 {
    samples as f32 / RATE as f32
}

fn samples(s: f32) -> u64 {
    (s.max(0.0) * RATE as f32) as u64
}

/// Eased 0 to 1.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Play {
    /// The play from content, its first sample `now`: every part read, or the first that does not
    /// read named.
    pub fn from_content(c: &Content, now: u64) -> Result<Play, String> {
        let n = Numbers::from_content(c).map_err(|e| format!("the opening: {e}"))?;
        let legs = Legs::from_content(c).map_err(|e| format!("the opening: {e}"))?;
        let garden = Garden::from_content(c).map_err(|e| format!("the Garden: {e}"))?;
        let spigot =
            Spigot::new(spigot::Numbers::from_content(c).map_err(|e| format!("the spigot: {e}"))?);
        let evening = Evening::from_content(c).map_err(|e| format!("the evening: {e}"))?;
        let cave = Cave::from_content(c).map_err(|e| format!("the cave: {e}"))?;
        let day = Note::C;
        let per_minute = pulse::of(day, REFERENCE_C_HZ);
        let beat = (pulse::beat_seconds(per_minute) * f64::from(RATE)) as u64;
        Ok(Play {
            n,
            legs,
            body: Body::default(),
            phase: Phase::Dark,
            since: now,
            beat,
            origin: now,
            drops: Vec::new(),
            next_drop: 0,
            next_theme: 0,
            stand: 0.0,
            count: 0,
            last_beat: None,
            hum_since: 0,
            bar_one: 0,
            hum_bar_from: None,
            drip_singing: false,
            joined_at: 0,
            said_inside: false,
            close_from: [0.0; 2],
            humming: false,
            caption: None,
            prompt: None,
            rings: Vec::new(),
            look: [0.0, 0.0],
            rested: 0,
            follow_in: 0.0,
            view_run: 0.0,
            drip_awake: false,
            drip_next: 0,
            drip_ticked: 0,
            drip_fall: None,
            day,
            garden,
            spigot,
            evening,
            dusk_since: None,
            cave,
            yesterday: Yesterday::default(),
            cave_since: 0,
            second: false,
            done: Done::default(),
            touching: false,
            descend_from: [0.0; 2],
            wheel_since: None,
            pointing: None,
            day_chords: Vec::new(),
            river_from: [0.0, 0.0],
            song_from: 0,
        })
    }

    /// New content while the game runs: every part's numbers again, its state kept. A part whose
    /// numbers do not read keeps its old ones.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(n) = Numbers::from_content(c) {
            self.n = n;
        }
        if let Ok(l) = Legs::from_content(c) {
            self.legs = l;
        }
        self.garden.renew(c);
        if let Ok(sn) = spigot::Numbers::from_content(c) {
            self.spigot.n = sn;
        }
        if let Ok(ev) = Evening::from_content(c) {
            self.evening = ev;
        }
        if let Ok(cv) = Cave::from_content(c) {
            self.cave = cv;
        }
    }

    /// The note a call strikes: the chord's root in the Garden, the day's note before it.
    pub fn call_root(&self) -> Note {
        if matches!(self.phase, Phase::Garden) {
            self.garden.chord().root
        } else {
            self.day
        }
    }

    /// The beats a minute of the day's pulse.
    pub fn per_minute(&self) -> f32 {
        RATE as f32 * 60.0 / self.beat as f32
    }

    fn go(&mut self, phase: Phase, now: u64) {
        self.phase = phase;
        self.since = now;
        if phase == Phase::Close {
            self.close_from = [self.body.x, self.body.z];
        }
        let say = |s: &str| {
            if s.is_empty() {
                None
            } else {
                Some((s.to_string(), now))
            }
        };
        match phase {
            Phase::Hello => self.caption = say(&self.n.captions.hello),
            Phase::Who => self.caption = say(&self.n.captions.who),
            Phase::What => self.caption = say(&self.n.captions.what),

            Phase::Garden => self.caption = say(&self.n.captions.help),
            _ => {}
        }
        self.prompt = match phase {
            Phase::AskCall => Some(self.n.prompt.call.clone()),
            Phase::Bar => Some(self.n.prompt.bar.clone()),
            Phase::AskHum => Some(self.n.prompt.hum.clone()),
            _ => None,
        };
    }

    /// The nearest beat to `now`, and how far from it in seconds.
    pub fn nearest_beat(&self, now: u64) -> (u64, f32) {
        if now < self.origin {
            return (0, secs(self.origin - now));
        }
        let k = (now - self.origin + self.beat / 2) / self.beat;
        let at = self.origin + k * self.beat;
        (k, secs(at.abs_diff(now)))
    }

    /// How far into the beat `now` is, 0 to 1.
    pub fn beat_part(&self, now: u64) -> f32 {
        if now < self.origin {
            return 0.0;
        }
        ((now - self.origin) % self.beat) as f32 / self.beat as f32
    }

    /// Where the spigot stands.
    pub fn foot(&self) -> [f32; 3] {
        [self.n.page.spigot[0], 0.0, self.n.page.spigot[1]]
    }

    /// The spout's mouth, where the drops leave and Drip hangs.
    pub fn mouth(&self) -> [f32; 3] {
        let f = self.foot();
        [
            f[0],
            self.n.page.tall * 0.45 - 0.35,
            f[2] + self.n.page.spout_out,
        ]
    }

    /// Lays a point flat on the page as far as the page lies: its height becomes a way up the page.
    pub fn lay(&self, p: [f32; 3]) -> [f32; 3] {
        let a = (1.0 - self.stand) * core::f32::consts::FRAC_PI_2;
        [p[0], p[1] * libm::cosf(a), p[2] - p[1] * libm::sinf(a)]
    }

    /// One step, `now` being its first sample. Each part takes its turn in this order.
    pub fn step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let t = secs(now.saturating_sub(self.since));
        // the hands: a call rings whenever Hum is awake; a hum is his own
        self.take_hands(hands, now, out);
        // the body: free on the page and in the Garden, held while Drip speaks
        if self.phase == Phase::Walk {
            self.body.step(&self.legs, hands.stick, hands.sprint, 0.0);
        }
        if matches!(self.phase, Phase::Rise | Phase::Garden) {
            self.garden.react();
        }
        self.keep_yesterday(now);
        if self.phase == Phase::Cave {
            self.cave_walk(hands, now, out);
        }
        self.well(t);
        if self.phase == Phase::Garden {
            self.garden_step(hands, now, out);
        }
        if matches!(self.phase, Phase::Garden | Phase::Cave) && !self.wheel_open(now) {
            self.follow(hands);
        }
        self.drops(now, out);
        self.theme(now, out);
        if let Some((_, since)) = &self.caption
            && secs(now.saturating_sub(*since)) > self.n.captions.seconds
        {
            self.caption = None;
        }
        self.close_in(t);
        // the beats of the scene, timed from the phase as it is now: a press above may have begun a
        // new one this very step
        let t = secs(now.saturating_sub(self.since));
        match self.phase {
            Phase::Garden => self.garden_beats(hands, now, out),
            Phase::Lie | Phase::River | Phase::Island | Phase::Song | Phase::Night => {
                self.evening_beats(t, now, out)
            }
            Phase::Dawn | Phase::Descend | Phase::Cave | Phase::Ascend => {
                self.cave_beats(t, hands, now, out)
            }
            _ => self.opening_beats(t, now, out),
        }
    }

    /// The root of where Hum stands, in the octave under the day's note: the day's own note above
    /// ground; under the Garden the cave's first ground note, so that what is sung over it stands
    /// as far below as the cave does.
    pub fn place_root(&self) -> Note {
        if self.phase != Phase::Cave {
            return self.day;
        }
        let Some(n) = self.cave_note(0) else {
            return self.day;
        };
        n.checked_down(self.day)
            .and_then(|r| r.checked_in_octave())
            .and_then(|r| self.day.checked_up(r))
            .and_then(|n| n.checked_down(Note::OCTAVE))
            .unwrap_or(self.day)
    }

    /// Whether the beat `k` (counted from the origin) is the one of the bar Hum is making.
    #[must_use]
    pub fn is_one(&self, k: u64) -> bool {
        (k + 4 - self.bar_one % 4).is_multiple_of(4)
    }

    /// How awake Hum's light is, 0 to 1.
    pub fn awake(&self, now: u64) -> f32 {
        match self.phase {
            Phase::Dark => 0.0,
            Phase::Wake => ease(secs(now - self.since) / self.n.time.wake.max(0.1)),
            _ => 1.0,
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// The play from the repository's own content, from sample 0.
    pub fn play() -> Play {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        Play::from_content(&Content::load(dir).unwrap(), 0).unwrap()
    }

    /// An opening in the Garden at the pipe's last rung, Hum at its foot, the drops' beat at 0.
    pub fn at_the_last_stroke() -> Play {
        let mut o = play();
        o.phase = Phase::Garden;
        o.stand = 1.0;
        o.origin = 0;
        o.spigot.rung = o.spigot.n.ladder.len() - 1;
        let f = o.foot();
        o.body.x = f[0] + 3.0;
        o.body.z = f[2] + 3.0;
        o
    }

    pub fn drip_off(out: &[Sound]) -> bool {
        out.iter()
            .any(|s| matches!(s, Sound::Drip { on: false, .. }))
    }
}
