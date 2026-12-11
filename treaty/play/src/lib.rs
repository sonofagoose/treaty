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

mod asks;
pub mod band;
pub mod bot;
mod call;
mod cave;
mod chords;
pub mod count;
pub mod done;
pub mod drip;
mod evening;
mod fight;
mod garden;
mod hands;
mod hum;
#[cfg(test)]
mod landmarks;
mod mix;
pub mod moves;
pub mod numbers;
pub mod opening;
pub mod place;
mod reveal;
pub mod save;
mod setup;
mod shows;
mod singing;
mod sound;
pub mod spigot;
pub mod swell;
#[cfg(test)]
pub(crate) mod testing;
mod view;
mod way;
mod ways;

pub use accord_world::eye::Eye;
pub use asks::{Asks, Button, Lit, Need, Shown};
pub use cave::{Under, Yesterday};
pub use chords::Chords;
pub use done::Done;
pub use drip::Drip;
pub use evening::{Dusk, Ending};
pub use fight::Fight;
pub use hands::Hands;
pub use hum::Hum;
pub use numbers::{Cave, Evening, Numbers, Water};
pub use opening::{Opening, Scene};
pub use place::Place;
pub use way::{Beckon, Way};

use crate::spigot::Spigot;
pub use singing::Singing;
pub use sound::{ANSWERS, BAND, CRIES, SPRINGS, Sound, Source};

use accord_world::body::Moves;
use accord_world::combat::Combat;
use accord_world::figure::Figure;
use accord_world::harmony::Harmony;
use accord_world::mix::Mix;
use accord_world::pulse::{Clock, PulseNumbers};
use accord_world::{Content, RATE};
use sonido_theory::Note;

/// Where the story stands: in one of its scenes, or with Hum free in a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The opening, from the dark to the page standing.
    Opening(Opening),
    /// Hum free in a place: every hand of his is his own.
    Free(Here),
    /// The evening's end, from lying down in the water to the night.
    Ending(Ending),
    /// The night lifting; then the second evening, which is the Garden again, the water running
    /// down the well in the pool.
    Dawn,
    /// Going down the well with the water.
    Down,
    /// Back up the well.
    Up,
}

/// Which place Hum is free in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Here {
    /// The Garden.
    Above,
    /// Under the Garden: the ground is A and E, and Hum is the third.
    Below,
}

impl Act {
    /// Its name, for the log: one word, as the log has always had it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Act::Opening(o) => o.name(),
            Act::Free(Here::Above) => "Garden",
            Act::Free(Here::Below) => "Cave",
            Act::Ending(e) => e.name(),
            Act::Dawn => "Dawn",
            Act::Down => "Descend",
            Act::Up => "Ascend",
        }
    }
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
    /// Hum: his body, his moves, his figure, and the eye on him.
    pub hum: Hum,
    pub act: Act,
    /// The sample the act, or its moment, began on.
    pub since: u64,
    /// The beat: Drip's, the only one there is.
    pub clock: Clock,
    /// The beat's numbers.
    pub pulse: PulseNumbers,
    /// The last step's first sample.
    now: u64,
    /// The opening's scene: the drops, the page standing, the bar of calls, the caption.
    pub scene: Scene,
    /// Hum's call and hum.
    pub voice: Singing,
    /// The count-in: R2 tapped.
    pub count: count::Count,
    /// Drip: singing with Hum, ticking, falling to his head.
    pub drip: Drip,
    /// The swell's numbers: R2 held free in a place, and its landing.
    pub swell: swell::Numbers,
    /// How hard and how long the band plays (`content/band.toml`); its members are
    /// `combat.band`.
    pub band: band::Numbers,
    /// The day's note, the wheel held open, and the chords played through the day.
    pub chords: Chords,
    /// The chord under Hum, and what each chord makes of him.
    pub harmony: Harmony,
    /// The Garden, where the story begins, and the place under it.
    pub garden: Place,
    pub below: Place,
    /// The Garden's instrument, and its water: the pool, and the well in it.
    pub spigot: Spigot,
    pub water: numbers::Water,
    /// The evening's end: its numbers, and how far it has come.
    pub evening: Evening,
    pub dusk: Dusk,
    /// The second evening: its numbers, and what is kept of the first.
    pub cave: Cave,
    pub under: Under,
    /// What Hum has done, for the songbook.
    pub done: Done,
    /// The governor on answers: what rings, and how many answers this sixtieth of a second.
    pub mix: Mix,
    /// The fight, and Hum's side of it for the light and the sound.
    pub combat: Combat,
    pub fight: Fight,
    /// How far Hum has come toward a landmark, for where Drip points.
    pub way: Way,
    /// What Drip asks of the hands, by need.
    pub asks: Asks,
    /// The songbook's words.
    pub book: done::Words,
    /// What happened worth a line in the log, for the program to take.
    pub told: Vec<String>,
    /// The play began in the Garden (the bench's `begin_in_garden`, or a save): its first step asks
    /// for the Garden's room and the home chord, as the opening would have.
    begun_late: bool,
    /// A turn of the story has passed, to be kept (`save.rs`).
    pub(crate) keep: bool,
}

fn secs(samples: u64) -> f32 {
    samples as f32 / RATE as f32
}

fn samples(s: f32) -> u64 {
    (s.max(0.0) * RATE as f32) as u64
}

use accord_world::ease;

impl Play {
    /// The note a call strikes: the chord's root in the Garden, the day's note before it.
    pub fn call_root(&self) -> Note {
        if matches!(self.act, Act::Free(Here::Above)) {
            self.harmony.chord().root
        } else {
            self.chords.day
        }
    }

    fn go(&mut self, phase: Act, now: u64) {
        // the story's turns are kept: the opening's end, the night, and back up from under
        self.keep |= matches!(
            (self.act, phase),
            (Act::Opening(_) | Act::Up, Act::Free(Here::Above)) | (_, Act::Ending(Ending::Night))
        );
        self.act = phase;
        if !self.free() {
            // out of a place, Drip sleeps
            self.drip.awake = false;
        }
        self.since = now;
        if phase == Act::Opening(Opening::Close) {
            self.scene.close_from = [self.hum.body.x, self.hum.body.z];
        }
        let say = |s: &str| {
            if s.is_empty() {
                None
            } else {
                Some((s.to_string(), now))
            }
        };
        match phase {
            Act::Opening(Opening::Hello) => self.scene.caption = say(&self.n.captions.hello),
            Act::Opening(Opening::Who) => self.scene.caption = say(&self.n.captions.who),
            Act::Opening(Opening::What) => self.scene.caption = say(&self.n.captions.what),

            Act::Free(Here::Above) => self.scene.caption = say(&self.n.captions.help),
            _ => {}
        }
    }

    /// How near a beat a press is on it, in seconds, at the tempo now.
    #[must_use]
    pub fn window(&self) -> f32 {
        self.clock.window_s(&self.pulse)
    }

    /// Where the spigot stands.
    pub fn foot(&self) -> [f32; 3] {
        let at = self.spigot.n.at;
        [at[0], 0.0, at[1]]
    }

    /// The spout's mouth, where the drops leave and Drip hangs.
    pub fn mouth(&self) -> [f32; 3] {
        let f = self.foot();
        [
            f[0],
            self.spigot.n.tall * 0.45 - 0.35,
            f[2] + self.spigot.n.spout_out,
        ]
    }

    /// How far the place lies down toward the page as the view nears the top of its dial: from
    /// `page_from` of the way up, flat at the top, seen from above as the opening showed it.
    #[must_use]
    pub fn dial_page(&self) -> f32 {
        if !self.free() {
            return 0.0;
        }
        let v = &self.n.view;
        let u = self.hum.follow.dial(v);
        let from = v.page_from.min(0.99);
        accord_world::ease(((u - from) / (1.0 - from)).clamp(0.0, 1.0))
    }

    /// Lays a point flat on the page as far as the page lies: its height becomes a way up the page.
    pub fn lay(&self, p: [f32; 3]) -> [f32; 3] {
        let stand = self.scene.stand * (1.0 - self.dial_page());
        let a = (1.0 - stand) * core::f32::consts::FRAC_PI_2;
        [p[0], p[1] * libm::cosf(a), p[2] - p[1] * libm::sinf(a)]
    }

    /// One step, `now` being its first sample. Each part takes its turn in this order.
    pub fn step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let from = out.len();
        self.now = now;
        self.hum.moved.clear();
        if std::mem::take(&mut self.begun_late) {
            self.begin_late(now, out);
        }
        let t = secs(now.saturating_sub(self.since));
        // the hands: a call rings whenever Hum is awake; a hum is his own
        self.take_hands(hands, now, out);
        // the body: free on the page and in the Garden, held while Drip speaks
        if self.act == Act::Opening(Opening::Walk) {
            self.hum
                .body
                .step(&self.hum.moves.run, hands.stick, hands.sprint, 0.0);
        }
        if matches!(self.act, Act::Opening(Opening::Rise) | Act::Free(_)) {
            let things = if self.in_cave() {
                &mut self.below.things
            } else {
                &mut self.garden.things
            };
            things.react(&self.harmony);
            self.harmony.sprung = None;
        }
        self.keep_yesterday(now);
        // the eye and the stick's frame first, so that the walk and the fight read this step's view
        if matches!(self.act, Act::Free(Here::Above) | Act::Free(Here::Below))
            && !self.wheel_open(now)
        {
            self.reveal(hands, now, out);
            self.follow(hands);
        } else {
            self.hum.follow.let_go();
        }
        self.well(t);
        if self.free() {
            self.free_step(hands, now, out);
        }
        self.drops(now, out);
        self.theme(now, out);
        if let Some((_, since)) = &self.scene.caption
            && secs(now.saturating_sub(*since)) > self.n.captions.seconds
        {
            self.scene.caption = None;
        }
        self.close_in(t);
        // the beats of the scene, timed from the phase as it is now: a press above may have begun a
        // new one this very step
        let t = secs(now.saturating_sub(self.since));
        match self.act {
            Act::Free(Here::Above) => self.garden_beats(hands, now, out),
            Act::Ending(Ending::Lie)
            | Act::Ending(Ending::River)
            | Act::Ending(Ending::Island)
            | Act::Ending(Ending::Song)
            | Act::Ending(Ending::Night) => self.evening_beats(t, now, out),
            Act::Dawn | Act::Down | Act::Free(Here::Below) | Act::Up => {
                self.cave_beats(t, hands, now, out)
            }
            _ => self.opening_beats(t, now, out),
        }
        // how he stands, as his moves show
        let gravity = self.hum.moves.air.gravity * self.harmony.feel().pull;
        let voiced = self.voiced(now);
        self.hum.pose = self.hum.poser.step(
            &self.hum.figure,
            &self.hum.body,
            &self.hum.moves,
            &self.hum.moved,
            gravity,
            &voiced,
        );
        // what the things answer is kept sweet against what rings
        self.govern(out, from);
    }

    /// The root of where Hum stands, in the octave under the day's note: the day's own note above
    /// ground; under the Garden the cave's first ground note, so that what is sung over it stands
    /// as far below as the cave does.
    pub fn place_root(&self) -> Note {
        if self.act != Act::Free(Here::Below) {
            return self.chords.day;
        }
        let Some(n) = self.cave_note(0) else {
            return self.chords.day;
        };
        n.checked_down(self.chords.day)
            .and_then(|r| r.checked_in_octave())
            .and_then(|r| self.chords.day.checked_up(r))
            .and_then(|n| n.checked_down(Note::OCTAVE))
            .unwrap_or(self.chords.day)
    }

    /// Where Hum's feet are.
    #[must_use]
    pub fn hum_at(&self) -> [f32; 3] {
        [self.hum.body.x, self.hum.body.y, self.hum.body.z]
    }

    /// A line for the log.
    pub(crate) fn tell(&mut self, line: String) {
        self.told.push(line);
    }

    /// How awake Hum's light is, 0 to 1.
    pub fn awake(&self, now: u64) -> f32 {
        match self.act {
            Act::Opening(Opening::Dark) => 0.0,
            Act::Opening(Opening::Wake) => ease(secs(now - self.since) / self.n.time.wake.max(0.1)),
            _ => 1.0,
        }
    }
}
