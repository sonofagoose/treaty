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

use serde::Deserialize;
use sonido_theory::{Chord, Degree, Key, Note, REFERENCE_C_HZ, pulse};

use crate::RATE;
use crate::body::{Body, Legs};
use crate::content::Content;
use crate::garden::{Garden, Strike};
use crate::solid::{self, Solid};
use crate::spigot::{self, Spigot};

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Captions {
    pub hello: String,
    pub who: String,
    pub what: String,
    pub inside: String,
    pub help: String,
    pub seconds: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Prompt {
    pub call: String,
    pub bar: String,
    pub hum: String,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub spigot: [f32; 2],
    pub tall: f32,
    pub spout_out: f32,
    pub frame: f32,
    pub close: f32,
    pub fov: f32,
    pub stop_within: f32,
    pub before_drip: f32,
    pub on_drip: f32,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Time {
    pub dark: f32,
    pub wake: f32,
    pub first_drop: f32,
    pub hang: f32,
    pub close: f32,
    pub called: f32,
    pub bar: u32,
    pub window: f32,
    pub hum_bar: u32,
    pub together: f32,
    pub inside: f32,
    pub stand: f32,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub ratio: [u32; 2],
    pub gain: f32,
    pub one_gain: f32,
    pub ring: f32,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub back: f32,
    pub up: f32,
    pub shoulder: f32,
    pub look_height: f32,
    pub fov: f32,
    pub reveal_look: f32,
    pub reveal_settle: f32,
    pub follow_rate: f32,
    pub follow_sprint: f32,
    pub follow_after: u32,
    pub follow_within: f32,
    pub follow_ease_in: u32,
    pub run_back: f32,
    pub run_up: f32,
    pub run_wider: f32,
    pub view_run_ease: f32,
    pub wheel_after: f32,
}

/// The opening's numbers.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub captions: Captions,
    pub prompt: Prompt,
    pub page: Page,
    pub time: Time,
    pub theme: Theme,
    pub view: View,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        c.file("opening.toml")
    }
}

/// The evening's end: the pool, the river, the island and the day sung back.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Evening {
    pub pool: f32,
    pub pool_radius: f32,
    pub lake: f32,
    pub island: f32,
    pub island_radius: f32,
    pub lie: f32,
    pub river: f32,
    pub arrive: f32,
    pub bars: u32,
    pub night: f32,
    pub dusk: f32,
    pub river_height: f32,
    pub song_gain: f32,
}

impl Evening {
    pub fn from_content(c: &Content) -> Result<Evening, String> {
        c.file("evening.toml")
    }
}

/// The second evening: the well, and the cave under the Garden.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Cave {
    pub dawn: f32,
    pub well_radius: f32,
    pub well_depth: f32,
    pub descend: f32,
    pub ground: [[u32; 2]; 2],
    pub ground_gain: f32,
    pub pool_radius: f32,
    pub pools: Vec<[f32; 2]>,
    pub pillars: Vec<[f32; 2]>,
    pub pillar_height: f32,
}

impl Cave {
    pub fn from_content(c: &Content) -> Result<Cave, String> {
        c.file("cave.toml")
    }
}

/// What the first evening was, kept for the cave's pools as it was played: where Hum went and the
/// chord under him, with the sample it was at, kept whenever he had moved half a metre, the chord
/// had changed or a second had passed; and when and where he called.
#[derive(Clone, Debug, Default)]
pub struct Yesterday {
    pub path: Vec<(u64, [f32; 2], sonido_theory::Cell)>,
    pub calls: Vec<(u64, [f32; 2])>,
}

/// The hands, as the opening takes them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    /// The left stick, x right and y down, -1 to 1.
    pub stick: [f32; 2],
    /// The right stick.
    pub look: [f32; 2],
    /// R1 went down this step.
    pub call: bool,
    /// R2 went down this step, or came up.
    pub hum_down: bool,
    pub hum_up: bool,
    /// The right face held: a sprint.
    pub sprint: bool,
    /// L1 and L2 went down: the chord a fifth flatward or sharpward. Down and up on the D-pad: under
    /// to the minor chord, and back.
    pub flat: bool,
    pub sharp: bool,
    pub under: bool,
    pub over: bool,
    /// The bottom face went down: a jump.
    pub jump: bool,
    /// R1 is held, and R1 came up this step: held long, it is the whole wheel.
    pub wheel: bool,
    pub wheel_up: bool,
    /// The call and the hum have sounded already, started on the sound thread at the press: the
    /// opening does everything else a press does, and asks for no sound of them.
    pub sounded: bool,
    /// When R1 and R2 went down, in the world's samples, when that is known better than the step
    /// (the sound thread reads them from the kernel at the buffer): a press is judged by the beat
    /// when it was made, not when the step took it.
    pub call_at: Option<u64>,
    pub hum_at: Option<u64>,
    /// R2 is down as of the latest frame: with a press and a let-go in one step, it tells their
    /// order (held: let go, then pressed again).
    pub hum_held: bool,
}

impl Hands {
    /// These hands, then `later`'s, as one step takes them when a frame brings no step: a press in
    /// either counts, and what is held is as `later` holds it. Every field is named, so that a new
    /// one cannot be left out.
    #[must_use]
    pub fn then(self, later: Hands) -> Hands {
        Hands {
            stick: later.stick,
            look: later.look,
            sprint: later.sprint,
            wheel: later.wheel,
            call: self.call | later.call,
            hum_down: self.hum_down | later.hum_down,
            hum_up: self.hum_up | later.hum_up,
            flat: self.flat | later.flat,
            sharp: self.sharp | later.sharp,
            under: self.under | later.under,
            over: self.over | later.over,
            jump: self.jump | later.jump,
            wheel_up: self.wheel_up | later.wheel_up,
            sounded: self.sounded | later.sounded,
            call_at: self.call_at.or(later.call_at),
            hum_at: self.hum_at.or(later.hum_at),
            hum_held: later.hum_held,
        }
    }

    /// What is still held once a step has taken these hands' presses.
    #[must_use]
    pub fn held(self) -> Hands {
        Hands {
            stick: self.stick,
            look: self.look,
            sprint: self.sprint,
            wheel: self.wheel,
            hum_held: self.hum_held,
            ..Hands::default()
        }
    }
}

/// What the opening asks the sound for. The program turns each into Sonido's messages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Call {
        at: u64,
        root: Note,
    },
    Hum {
        at: u64,
        on: bool,
    },
    Drip {
        at: u64,
        on: bool,
    },
    Drop {
        at: u64,
        one: bool,
    },
    Theme {
        at: u64,
        one: bool,
    },
    Chord {
        at: u64,
        chord: Option<Chord>,
    },
    Room {
        which: usize,
    },
    /// A thing answering, or Hum's body on the ground.
    Strike(Strike),
    /// The spigot's held tone (`gain` 0: silent).
    Pipe {
        at: u64,
        note: Note,
        gain: f32,
    },
    /// What of Hum's voice the world has opened: the third, once found.
    Open {
        third: bool,
    },
    /// Drip, awake on Hum's head, ticking the chord's pulse against the day's.
    DripTick {
        at: u64,
        one: bool,
    },
    /// The cave's ground singing a note, held (`gain` 0: quiet).
    Ground {
        at: u64,
        slot: u8,
        note: Note,
        gain: f32,
    },
}

impl Sound {
    /// The same sound, `by` samples later: the world's time made the sound's, after a pause. Every
    /// sound is named, so that a new one cannot be left out.
    #[must_use]
    pub fn later(self, by: u64) -> Sound {
        match self {
            Sound::Call { at, root } => Sound::Call { at: at + by, root },
            Sound::Hum { at, on } => Sound::Hum { at: at + by, on },
            Sound::Drip { at, on } => Sound::Drip { at: at + by, on },
            Sound::Drop { at, one } => Sound::Drop { at: at + by, one },
            Sound::Theme { at, one } => Sound::Theme { at: at + by, one },
            Sound::Chord { at, chord } => Sound::Chord { at: at + by, chord },
            Sound::Room { which } => Sound::Room { which },
            Sound::Strike(st) => Sound::Strike(Strike {
                at: st.at + by,
                ..st
            }),
            Sound::Pipe { at, note, gain } => Sound::Pipe {
                at: at + by,
                note,
                gain,
            },
            Sound::Open { third } => Sound::Open { third },
            Sound::DripTick { at, one } => Sound::DripTick { at: at + by, one },
            Sound::Ground {
                at,
                slot,
                note,
                gain,
            } => Sound::Ground {
                at: at + by,
                slot,
                note,
                gain,
            },
        }
    }
}

/// Hum's body as solids meet it: about as wide as he is drawn, and a metre tall.
const HUM_BODY: solid::Body = solid::Body {
    reach: 0.42,
    tall: 1.0,
};

/// How far the eye keeps off a solid's skin, so that the screen's near edge never slices it.
const EYE_CLEAR: f32 = 0.5;

/// What Hum has done, for the songbook: each thing counted the first times it is done.
#[derive(Clone, Copy, Debug, Default)]
pub struct Done {
    pub calls: u32,
    pub hums: u32,
    /// The chord stepped with L1 or L2, in the Garden.
    pub chords: u32,
    /// Under to the minor chord, or back, in the Garden.
    pub unders: u32,
    pub jumps: u32,
    /// Steps run with the right face held and the stick pushed.
    pub runs: u32,
    /// The whole wheel opened and let go.
    pub wheels: u32,
    /// Lain down in the water.
    pub lay: bool,
    /// Hummed under the Garden.
    pub hummed_under: bool,
}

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

/// Where the eye is, for the light.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    pub up: [f32; 3],
    pub fov_deg: f32,
}

/// The opening, as it is now.
pub struct Opening {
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

impl Opening {
    pub fn new(
        n: Numbers,
        legs: Legs,
        garden: Garden,
        spigot: Spigot,
        evening: Evening,
        cave: Cave,
        now: u64,
    ) -> Opening {
        let day = Note::C;
        let per_minute = pulse::of(day, REFERENCE_C_HZ);
        let beat = (pulse::beat_seconds(per_minute) * f64::from(RATE)) as u64;
        Opening {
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

    /// One step, `now` being its first sample.
    pub fn step(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let t = secs(now.saturating_sub(self.since));
        let tm = self.n.time;
        // the hands: a call rings whenever Hum is awake; a hum is his own
        if self.phase != Phase::Dark && hands.call {
            self.done.calls += 1;
            if !hands.sounded {
                out.push(Sound::Call {
                    at: now,
                    root: self.call_root(),
                });
            }
            self.rings.push((now, [self.body.x, self.body.z]));
            if self.phase == Phase::Garden {
                if !self.second {
                    self.yesterday.calls.push((now, [self.body.x, self.body.z]));
                }
                let mut answers = Vec::new();
                self.garden
                    .answer(now, self.body.x, self.body.z, RATE, 100, &mut answers);
                out.extend(answers.into_iter().map(Sound::Strike));
            }
            match self.phase {
                Phase::AskCall => self.go(Phase::Called, now),
                Phase::Bar => self.count_call(hands.call_at.unwrap_or(now)),
                _ => {}
            }
        }
        // the hum: a press and a let-go in one step are taken in the order they came, which what R2
        // is doing now tells: still held, it was a let-go and a fresh press
        let regrasp = hands.hum_down && hands.hum_up && hands.hum_held;
        if regrasp {
            self.hum_let_go(hands, now, out);
        }
        if self.phase != Phase::Dark && hands.hum_down {
            self.hum_press(hands, now, out);
        }
        if hands.hum_up && !regrasp {
            self.hum_let_go(hands, now, out);
        }
        if self.phase == Phase::Bar {
            if let Some(b) = self.last_beat {
                let next = self.origin + (b + 1) * self.beat + samples(tm.window);
                if now > next {
                    self.count = 0;
                    self.last_beat = None;
                }
            }
        }
        // the body: free on the page and in the Garden, held while Drip speaks
        if self.phase == Phase::Walk {
            self.body.step(&self.legs, hands.stick, hands.sprint, 0.0);
        }
        if matches!(self.phase, Phase::Rise | Phase::Garden) {
            self.garden.react();
        }
        if self.phase == Phase::Garden && !self.second {
            let (x, z, cell) = (self.body.x, self.body.z, self.garden.cell);
            let keep = self.yesterday.path.last().is_none_or(|&(at, p, c)| {
                let (dx, dz) = (x - p[0], z - p[1]);
                dx * dx + dz * dz >= 0.25 || c != cell || now >= at + u64::from(RATE)
            });
            if keep {
                self.yesterday.path.push((now, [x, z], cell));
            }
        }
        // under the Garden Hum walks as the chord under him lets him; Drip sleeps
        if self.phase == Phase::Cave {
            self.tick_drip(false, now, out);
            self.walk(hands, now, out);
        }
        // down the well with the water, and back up it
        if matches!(self.phase, Phase::Descend | Phase::Ascend) {
            let k = ease(t / self.cave.descend.max(0.1));
            let p = self.pool();
            if self.phase == Phase::Descend {
                self.body.x = self.descend_from[0] + (p[0] - self.descend_from[0]) * k;
                self.body.z = self.descend_from[1] + (p[1] - self.descend_from[1]) * k;
                self.body.y = -self.cave.well_depth * k * k;
            } else {
                self.body.x = p[0];
                self.body.z = p[1];
                self.body.y = -self.cave.well_depth * (1.0 - k);
            }
            self.body.vy = 0.0;
            self.body.speed = 0.0;
        }
        if self.phase == Phase::Garden {
            let before = self.garden.cell;
            // R1 held: the whole wheel. The right stick points at a cell, letting go goes there
            if hands.wheel && self.wheel_since.is_none() {
                self.wheel_since = Some(now);
            }
            let open = self.wheel_open(now);
            if open {
                let (x, y) = (hands.look[0], hands.look[1]);
                let r = (x * x + y * y).sqrt();
                if r > 0.5 {
                    let a = libm::atan2f(x, -y).rem_euclid(core::f32::consts::TAU);
                    let at =
                        ((a / core::f32::consts::TAU * 12.0).round() as i32).rem_euclid(12) as u8;
                    self.pointing = Some(if r > 0.85 {
                        sonido_theory::Cell::major(at)
                    } else {
                        sonido_theory::Cell::minor(at)
                    });
                }
            }
            if hands.wheel_up {
                if open {
                    self.done.wheels += 1;
                    if let Some(c) = self.pointing.take() {
                        self.garden.cell = c;
                    }
                }
                self.wheel_since = None;
                self.pointing = None;
            }
            if hands.flat {
                self.garden.cell = self.garden.cell.turned(-1);
            }
            if hands.sharp {
                self.garden.cell = self.garden.cell.turned(1);
            }
            if hands.under && self.garden.cell.ring == sonido_theory::Ring::Major {
                self.garden.cell = self.garden.cell.relative();
                self.done.unders += 1;
            }
            if hands.over && self.garden.cell.ring == sonido_theory::Ring::Minor {
                self.garden.cell = self.garden.cell.relative();
                self.done.unders += 1;
            }
            if hands.flat || hands.sharp {
                self.done.chords += 1;
            }
            if self.garden.cell != before {
                out.push(Sound::Chord {
                    at: now,
                    chord: Some(self.garden.chord()),
                });
                if !self.second {
                    self.day_chords.push(self.garden.cell);
                }
            }
            // dusk falls once the pipe first sounds
            if self.spigot.rung >= 1 && !self.spigot.flowing && self.dusk_since.is_none() {
                self.dusk_since = Some(now);
            }
            // at the last rung, humming through a bar off the beat, Drip comes in anyway; a hum that
            // was already sounding when Hum came to the spot is counted from there
            if self.humming && !self.drip_singing && self.at_last_stroke() && now >= self.origin {
                let k0 = *self
                    .hum_bar_from
                    .get_or_insert((now - self.origin) / self.beat.max(1) + 1);
                let k = k0 + u64::from(tm.hum_bar.max(1));
                let on = self.origin + k * self.beat;
                if now >= on {
                    self.drip_joins(k, on, out);
                }
            }
            // Drip sings only the cadence at the pipe, on the lean and at home: turned anywhere else
            // his G would rub (under A minor, or F, the chord's A a whole tone above him)
            if self.drip_singing
                && !matches!(
                    Key::C.chord_degree(self.garden.cell),
                    Some(Degree::Dominant | Degree::Tonic)
                )
            {
                self.drip_lets_go(now, out);
            }
            // the spigot, worked with the chords
            let near = self.near_spigot();
            let away = Key::C.chord_degree(self.garden.cell) != Some(Degree::Tonic);
            {
                let (_, off) = self.nearest_beat(now);
                let mut said = Vec::new();
                self.spigot.step(
                    near,
                    Key::C.chord_degree(before),
                    Key::C.chord_degree(self.garden.cell),
                    self.drip_singing,
                    now,
                    off,
                    self.day,
                    &mut said,
                );
                for o in said {
                    match o {
                        spigot::Out::Pipe { at, note, gain } => {
                            out.push(Sound::Pipe { at, note, gain })
                        }
                        spigot::Out::Knock { at, note, gain } => out.push(Sound::Strike(Strike {
                            at,
                            family: crate::event::Family::Bar,
                            note,
                            gain,
                            dull: 0.1,
                            source: 91,
                            ring: 0.0,
                        })),
                        spigot::Out::Third { at } => {
                            self.garden.third = true;
                            out.push(Sound::Open { third: true });
                            out.push(Sound::Chord {
                                at,
                                chord: Some(self.garden.chord()),
                            });
                            // the voices' fifth and the pipe's third ring a beat as a major chord,
                            // then Drip lets go: his part in the stroke is done
                            if self.drip_singing {
                                self.drip_lets_go(at + self.beat, out);
                            }
                        }
                    }
                }
            }
            // Drip sleeps while things are simple. At the spigot, while its handle is worked away
            // from home, he wakes and ticks the beat a stroke comes home on; he ticks while he
            // sings with Hum too. He is the only metronome.
            let awake = (near && away && !self.spigot.flowing) || self.drip_singing;
            self.tick_drip(awake, now, out);
            self.walk(hands, now, out);
        }
        if matches!(self.phase, Phase::Garden | Phase::Cave) && !self.wheel_open(now) {
            self.look[0] += hands.look[0] * 2.5 / 60.0;
            self.look[1] = (self.look[1] - hands.look[1] * 1.5 / 60.0).clamp(-0.9, 1.4);
            // Gameguy's follow: once the right stick rests, the view swings in behind where Hum
            // is going, faster the faster he goes; running at the screen leaves it where it is
            let v = self.n.view;
            self.rested = if hands.look[0].abs() + hands.look[1].abs() > 0.1 {
                0
            } else {
                self.rested.saturating_add(1)
            };
            let going = self.body.speed;
            let following = self.rested > v.follow_after && going > 0.5;
            self.follow_in = if following {
                (self.follow_in + 1.0 / v.follow_ease_in.max(1) as f32).min(1.0)
            } else {
                0.0
            };
            if following {
                let mut gap = self.body.face - self.look[0];
                while gap > core::f32::consts::PI {
                    gap -= core::f32::consts::TAU;
                }
                while gap < -core::f32::consts::PI {
                    gap += core::f32::consts::TAU;
                }
                let run = (going / self.legs.run_speed).min(1.0);
                let rate = if hands.sprint {
                    v.follow_sprint
                } else {
                    v.follow_rate * run
                };
                let e = ease(self.follow_in);
                if gap.abs() < v.follow_within {
                    self.look[0] += gap * rate / 60.0 * e;
                }
            }
            let want_run = going / self.legs.run_speed.max(0.1);
            self.view_run += (want_run - self.view_run) * v.view_run_ease;
        }
        // the drops: one to a beat, from the mouth, landing on the beat
        if matches!(self.phase, Phase::Walk) {
            while self.origin + self.next_drop * self.beat <= now + self.beat {
                let lands = self.origin + self.next_drop * self.beat;
                let one = self.next_drop % 4 == 0;
                self.drops.push(Drop {
                    born: lands - self.beat,
                    lands,
                    one,
                });
                out.push(Sound::Drop { at: lands, one });
                self.next_drop += 1;
            }
        }
        self.drops.retain(|d| now < d.lands + RATE as u64 / 2);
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
                self.next_theme = (now.saturating_sub(self.origin)) / self.beat + 1;
            }
            while self.origin + self.next_theme * self.beat <= now + self.beat / 2 {
                let at = self.origin + self.next_theme * self.beat;
                out.push(Sound::Theme {
                    at,
                    one: (self.next_theme + 4 - self.bar_one % 4) % 4 == 0,
                });
                self.next_theme += 1;
            }
        }
        if let Some((_, since)) = &self.caption {
            if secs(now.saturating_sub(*since)) > self.n.captions.seconds {
                self.caption = None;
            }
        }
        // as the frame closes on Drip, Hum walks the last steps to stand before him, facing him
        if self.phase == Phase::Close {
            let k = ease(t / tm.close.max(0.1));
            let m = self.mouth();
            let mark = [m[0], m[2] + self.n.page.before_drip];
            self.body.x = self.close_from[0] + (mark[0] - self.close_from[0]) * k;
            self.body.z = self.close_from[1] + (mark[1] - self.close_from[1]) * k;
            let (dx, dz) = (m[0] - self.body.x, m[2] - self.body.z);
            if dx * dx + dz * dz > 1e-4 {
                self.body.face = libm::atan2f(dx, -dz);
            }
        }
        // the beats of the scene, timed from the phase as it is now: a press above may have begun a
        // new one this very step
        let t = secs(now.saturating_sub(self.since));
        match self.phase {
            Phase::Dark if t >= tm.dark => self.go(Phase::Wake, now),
            Phase::Wake if t >= tm.wake => {
                self.origin = now + samples(tm.first_drop);
                self.next_drop = 0;
                self.go(Phase::Walk, now);
            }
            Phase::Walk => {
                let m = self.mouth();
                let (dx, dz) = (self.body.x - m[0], self.body.z - m[2]);
                if (dx * dx + dz * dz).sqrt() < self.n.page.stop_within
                    && self.body.speed < 0.5
                    && now > self.origin
                {
                    self.go(Phase::Hang, now);
                }
            }
            Phase::Hang if t >= tm.hang => self.go(Phase::Close, now),
            Phase::Close if t >= tm.close => self.go(Phase::Hello, now),
            Phase::Hello if self.caption.is_none() || t >= self.n.captions.seconds => {
                self.go(Phase::Who, now)
            }
            Phase::Who if self.caption.is_none() || t >= self.n.captions.seconds => {
                self.go(Phase::AskCall, now)
            }
            Phase::Called if t >= tm.called => self.go(Phase::What, now),
            Phase::What if self.caption.is_none() || t >= self.n.captions.seconds => {
                self.count = 0;
                self.last_beat = None;
                self.go(Phase::Bar, now);
            }
            Phase::Bar if self.count >= tm.bar => self.go(Phase::AskHum, now),
            // a bar hummed together lands on its own, on the beat after it: the home chord blooms
            // held through a bar off his beat, Drip comes to him on the beat after it
            Phase::Humming
                if self.hum_bar_from.is_some_and(|k0| {
                    now >= self.origin + (k0 + u64::from(tm.hum_bar.max(1))) * self.beat
                }) =>
            {
                let k = self.hum_bar_from.unwrap_or(0) + u64::from(tm.hum_bar.max(1));
                let on = self.origin + k * self.beat;
                self.join(k, on, now, out);
            }
            // the harmony first, a breath of it; then "Oh, you're in."; then the page stands
            Phase::Inside
                if t >= tm.together
                    && self.caption.is_none()
                    && t < tm.together + tm.inside
                    && !self.said_inside =>
            {
                self.said_inside = true;
                if !self.n.captions.inside.is_empty() {
                    self.caption = Some((self.n.captions.inside.clone(), now));
                }
            }
            Phase::Inside if t >= tm.together + tm.inside => {
                out.push(Sound::Room { which: 1 });
                self.drip_fall = Some(now + samples(tm.stand * 0.5));
                self.go(Phase::Rise, now);
            }
            Phase::Rise => {
                self.stand = ease(t / tm.stand.max(0.1));
                if t >= tm.stand {
                    self.stand = 1.0;
                    if self.drip_singing {
                        self.drip_lets_go(now, out);
                    }
                    self.go(Phase::Garden, now);
                }
            }
            Phase::Garden
                if self.in_well()
                    && hands.under
                    && self.garden.cell == sonido_theory::Cell::minor(0) =>
            {
                // standing in the well, going under home takes Hum down with the water: the
                // chord falls quiet, the ground's open fifth rises to meet him, the room turns to stone
                self.descend_from = [self.body.x, self.body.z];
                out.push(Sound::Chord {
                    at: now,
                    chord: None,
                });
                // the ground's fifth rises to meet him from halfway down, once the Garden's room has
                // mostly rung out (its C and the ground's E's twelfth, a B, rubbed a semitone apart)
                let halfway = now + samples(self.cave.descend * 0.5);
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Ground {
                            at: halfway,
                            slot: 1 + i as u8,
                            note,
                            gain: self.cave.ground_gain,
                        });
                    }
                }
                out.push(Sound::Room { which: 3 });
                self.go(Phase::Descend, now);
            }
            Phase::Garden if self.spigot.flowing && !self.second => {
                // the water reached the pool: lying down in it
                let p = self.pool();
                let (dx, dz) = (self.body.x - p[0], self.body.z - p[1]);
                if (dx * dx + dz * dz).sqrt() < self.evening.pool_radius && self.body.y <= 0.0 {
                    if self.humming {
                        out.push(Sound::Hum { at: now, on: false });
                        self.humming = false;
                    }
                    if self.drip_singing {
                        self.drip_lets_go(now, out);
                    }
                    self.river_from = [self.body.x, self.body.z];
                    self.done.lay = true;
                    self.go(Phase::Lie, now);
                }
            }
            Phase::Lie if t >= self.evening.lie => self.go(Phase::River, now),
            Phase::River => {
                let k = ease(t / self.evening.river.max(0.1));
                let to = self.island_at();
                self.body.x = self.river_from[0] + (to[0] - self.river_from[0]) * k;
                self.body.z = self.river_from[1] + (to[1] - self.river_from[1]) * k;
                self.body.face = 0.0;
                if t >= self.evening.river {
                    self.go(Phase::Island, now);
                }
            }
            Phase::Island if t >= self.evening.arrive => {
                // the song begins on the next one
                let k = (now.saturating_sub(self.origin)) / self.beat + 1;
                self.song_from = self.origin + k.div_ceil(4) * 4 * self.beat;
                let bars = self.evening.bars.max(1) as u64;
                let chords = self.song_chords();
                for b in 0..bars {
                    let at = self.song_from + b * 4 * self.beat;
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
                    out.push(Sound::DripTick { at, one: true });
                    for beat in 1..4 {
                        out.push(Sound::DripTick {
                            at: at + beat * self.beat,
                            one: false,
                        });
                    }
                }
                out.push(Sound::Chord {
                    at: self.song_from + bars * 4 * self.beat + 2 * self.beat,
                    chord: None,
                });
                self.go(Phase::Song, now);
            }
            Phase::Song
                if now
                    >= self.song_from + (self.evening.bars.max(1) as u64 * 4 + 2) * self.beat =>
            {
                self.go(Phase::Night, now)
            }
            Phase::Night if t >= 3.0 => self.go(Phase::Dawn, now),
            Phase::Dawn if t >= self.cave.dawn => {
                // the second evening: Hum by the pool, facing it, the water running past him down
                // the groove and down the well
                let p = self.pool();
                self.body.x = p[0];
                self.body.z = p[1] - self.evening.pool_radius - 2.0;
                self.body.y = 0.0;
                self.body.face = core::f32::consts::PI;
                self.look = [core::f32::consts::PI, 0.0];
                self.second = true;
                self.garden.cell = sonido_theory::Cell::major(0);
                out.push(Sound::Chord {
                    at: now,
                    chord: Some(self.garden.chord()),
                });
                self.go(Phase::Garden, now);
            }
            Phase::Descend if t >= self.cave.descend => {
                // under the Garden: the ground sings A and E, and Hum's own note is the third
                self.body.x = 0.0;
                self.body.z = 0.0;
                self.body.y = 0.0;
                self.body.face = 0.0;
                self.look = [0.0, 0.0];
                self.cave_since = now;
                self.go(Phase::Cave, now);
            }
            Phase::Cave if hands.over => {
                // back up the way he came: home again, the ground quiet, the Garden's room
                for i in 0..self.cave.ground.len() {
                    if let Some(note) = self.cave_note(i) {
                        out.push(Sound::Ground {
                            at: now,
                            slot: 1 + i as u8,
                            note,
                            gain: 0.0,
                        });
                    }
                }
                self.tick_drip(false, now, out);
                self.garden.cell = sonido_theory::Cell::major(0);
                out.push(Sound::Chord {
                    at: now,
                    chord: Some(self.garden.chord()),
                });
                out.push(Sound::Room { which: 1 });
                self.go(Phase::Ascend, now);
            }
            Phase::Ascend if t >= self.cave.descend => {
                self.body.y = 0.0;
                self.go(Phase::Garden, now);
            }
            _ => {}
        }
    }

    /// R2 went down: Hum hums, and the hum is judged where it came in, as a singer's entrance is.
    fn hum_press(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let tm = self.n.time;
        self.done.hums += 1;
        if self.phase == Phase::Cave {
            self.done.hummed_under = true;
        }
        if !hands.sounded {
            out.push(Sound::Hum { at: now, on: true });
        }
        self.humming = true;
        self.hum_since = now;
        let press = hands.hum_at.unwrap_or(now);
        let (k, off) = self.nearest_beat(press);
        let after = (press.saturating_sub(self.origin)).div_ceil(self.beat.max(1));
        if self.phase == Phase::AskHum {
            if press >= self.origin && off <= tm.window {
                // in on his beat: Drip sings with him at once, and they are in
                self.join(k, press, now, out);
            } else {
                // off his beat Hum hums alone, and Drip keeps his beat for him; held through a bar,
                // Drip comes to him anyway, so that nobody is left outside
                self.hum_bar_from = Some(after);
                self.go(Phase::Humming, now);
            }
        } else if self.phase == Phase::Garden && self.at_last_stroke() {
            // at the pipe's last rung, coming in on a drop brings Drip in a fifth above
            if press >= self.origin && off <= self.spigot.n.window {
                self.drip_joins(k, press, out);
            } else {
                self.hum_bar_from = Some(after);
            }
        }
    }

    /// R2 came up: Hum stops humming, and Drip with him, except while he sings them in at the
    /// opening's end, where he holds the fifth until the page has stood.
    fn hum_let_go(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        if self.humming {
            if !hands.sounded {
                out.push(Sound::Hum { at: now, on: false });
            }
            self.humming = false;
        }
        if self.drip_singing && !matches!(self.phase, Phase::Inside | Phase::Rise) {
            self.drip_lets_go(now, out);
        }
        self.hum_bar_from = None;
        if self.phase == Phase::Humming {
            // let go before Drip came in: he waits to be asked again
            self.go(Phase::AskHum, now);
        }
    }

    /// Hum came in on Drip's beat `k` at `at` (or held long enough that Drip came to him): Drip
    /// sings with him from there, his accent makes that beat the one, the home chord rings on the
    /// beat if Hum came in just before it and with him if just after, and they are in.
    fn join(&mut self, k: u64, at: u64, now: u64, out: &mut Vec<Sound>) {
        self.drip_joins(k, at, out);
        let home = Key::C.chord(Degree::Tonic);
        self.garden.cell = sonido_theory::Cell::major(0);
        out.push(Sound::Chord {
            at: (self.origin + k * self.beat).max(at),
            chord: Some(home),
        });
        self.go(Phase::Inside, now);
    }

    /// Drip sings with Hum, a fifth above, from `at`, the beat `k` the one.
    fn drip_joins(&mut self, k: u64, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: true });
        self.drip_singing = true;
        self.joined_at = at;
        self.bar_one = k % 4;
        self.hum_bar_from = None;
    }

    /// Drip stops singing at `at`.
    fn drip_lets_go(&mut self, at: u64, out: &mut Vec<Sound>) {
        out.push(Sound::Drip { at, on: false });
        self.drip_singing = false;
    }

    /// Whether Hum is at the pipe's last stroke: near it, on its last rung, the water not yet come.
    #[must_use]
    pub fn at_last_stroke(&self) -> bool {
        self.near_spigot()
            && !self.spigot.flowing
            && self.spigot.rung + 1 >= self.spigot.n.ladder.len()
    }

    /// Drip ticking the beat while he is `awake`, each tick sent half a beat ahead; asleep, silent.
    /// The only metronome there is.
    fn tick_drip(&mut self, awake: bool, now: u64, out: &mut Vec<Sound>) {
        if awake && !self.drip_awake {
            // he wakes on the next beat
            self.drip_next = now.saturating_sub(self.origin) / self.beat.max(1) + 1;
        }
        self.drip_awake = awake;
        if !awake {
            return;
        }
        // a tick more than a beat gone (the world was waiting) is passed over, not sounded late
        loop {
            let at = self.origin + self.drip_next * self.beat;
            if at > now + self.beat / 2 {
                break;
            }
            if at + self.beat >= now {
                out.push(Sound::DripTick {
                    at,
                    one: self.is_one(self.drip_next),
                });
                self.drip_ticked = at;
            }
            self.drip_next += 1;
        }
    }

    /// Hum is near the spigot's foot.
    #[must_use]
    pub fn near_spigot(&self) -> bool {
        let foot = self.foot();
        let (dx, dz) = (self.body.x - foot[0], self.body.z - foot[2]);
        (dx * dx + dz * dz).sqrt() < self.spigot.n.near
    }

    /// Hum on his legs, as the chord under him lets him: a jump, a step, a landing.
    fn walk(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        let feel = self.garden.feel();
        let f = self.garden.faces;
        if hands.jump && self.body.jump(f.jump_height, f.jump_air) {
            self.done.jumps += 1;
        }
        if hands.sprint && hands.stick[0] * hands.stick[0] + hands.stick[1] * hands.stick[1] > 0.25
        {
            self.done.runs += 1;
        }
        let gravity = 8.0 * f.jump_height / (f.jump_air * f.jump_air).max(0.01);
        let (x0, z0) = (self.body.x, self.body.z);
        let landed = self.body.step_feeling(
            &self.legs,
            hands.stick,
            hands.sprint,
            self.look[0],
            feel.speed,
            feel.slide,
            feel.pull,
            gravity,
        );
        // solids stop him: the step is pushed out of whatever it would end inside, and what it went
        // in with is taken away; a touch sounds the solid as it begins, as hard as he came
        let asked = [self.body.x - x0, self.body.z - z0];
        let solids = self.solids();
        let met = solid::against(&solids, [x0, z0], asked, self.body.y, HUM_BODY);
        self.body.x = x0 + met.go[0];
        self.body.z = z0 + met.go[1];
        if met.against.is_some() {
            let (a, g) = (asked[0].hypot(asked[1]), met.go[0].hypot(met.go[1]));
            let came = self.body.speed;
            if a > 1e-5 {
                self.body.speed *= (g / a).min(1.0);
            }
            if !self.touching && came > 1.0 {
                out.push(Sound::Strike(Strike {
                    at: now,
                    family: crate::event::Family::Bar,
                    note: self.place_root(),
                    gain: (came / 40.0).min(0.06),
                    dull: 0.2,
                    source: 91,
                    ring: 0.0,
                }));
            }
        }
        self.touching = met.against.is_some();
        if let Some(speed) = landed {
            // landing: the chord's root under him, low and short, as hard as he came down
            let root = self.garden.chord().root;
            out.push(Sound::Strike(Strike {
                at: now,
                family: crate::event::Family::Tone,
                note: root
                    .checked_down(sonido_theory::Note::OCTAVE)
                    .unwrap_or(root),
                gain: (speed / 60.0).min(0.08),
                dull: 0.0,
                source: 90,
                ring: 0.0,
            }));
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

    /// The solids where Hum is: the spigot once the page has stood, the pillars under the Garden.
    #[must_use]
    pub fn solids(&self) -> Vec<Solid> {
        match self.phase {
            Phase::Cave => self
                .cave
                .pillars
                .iter()
                .map(|p| Solid {
                    x: p[0],
                    z: p[1],
                    r: 1.4,
                    y0: 0.0,
                    y1: self.cave.pillar_height,
                })
                .collect(),
            Phase::Garden if self.stand >= 0.99 => {
                let f = self.foot();
                let tall = self.n.page.tall;
                vec![
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 0.9,
                        y0: 0.0,
                        y1: 0.7 * tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 1.7,
                        y0: 0.7 * tall,
                        y1: 0.86 * tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2],
                        r: 0.18,
                        y0: 0.86 * tall,
                        y1: tall,
                    },
                    Solid {
                        x: f[0],
                        z: f[2] + self.n.page.spout_out,
                        r: 0.35,
                        y0: 0.45 * tall,
                        y1: 0.78 * tall,
                    },
                ]
            }
            _ => Vec::new(),
        }
    }

    /// One of the cave's ground notes, in the day's register.
    pub fn cave_note(&self, i: usize) -> Option<Note> {
        let g = self.cave.ground.get(i)?;
        Note::from_ratio(g[0], g[1]).and_then(|r| self.day.checked_up(r))
    }

    /// Whether Hum stands in the well, in the pool, on the second evening.
    pub fn in_well(&self) -> bool {
        let p = self.pool();
        let (dx, dz) = (self.body.x - p[0], self.body.z - p[1]);
        self.second && (dx * dx + dz * dz).sqrt() < self.cave.well_radius
    }

    /// The bar Hum is making, for the light: how many of its beats are done, of how many. The bar
    /// of calls on Drip's beat, and the bar hummed with him.
    #[must_use]
    pub fn marks(&self) -> Option<(u32, u32)> {
        let tm = self.n.time;
        match self.phase {
            Phase::Bar => Some((self.count.min(tm.bar), tm.bar)),
            _ => None,
        }
    }

    /// How much of the fifth's shape is drawn between Hum and Drip, 0 to 1: it blooms over half a
    /// beat from the moment Drip comes in with him.
    #[must_use]
    pub fn hum_through(&self, now: u64) -> f32 {
        if !self.drip_singing && !matches!(self.phase, Phase::Inside | Phase::Rise) {
            return 0.0;
        }
        (now.saturating_sub(self.joined_at) as f32 / (self.beat as f32 * 0.5).max(1.0))
            .clamp(0.0, 1.0)
    }

    /// Whether the beat `k` (counted from the origin) is the one of the bar Hum is making.
    #[must_use]
    pub fn is_one(&self, k: u64) -> bool {
        (k + 4 - self.bar_one % 4) % 4 == 0
    }

    /// Whether the whole wheel is open: R1 held long enough, in the Garden.
    pub fn wheel_open(&self, now: u64) -> bool {
        self.phase == Phase::Garden
            && self
                .wheel_since
                .is_some_and(|t| secs(now.saturating_sub(t)) >= self.n.view.wheel_after)
    }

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
        match self.phase {
            Phase::River => full * ease(t / self.evening.river.max(0.1)),
            Phase::Island | Phase::Song | Phase::Night => full,
            Phase::Dawn => {
                full * (1.0 - ease(t / self.cave.dawn.max(0.1)))
                    + 0.25 * ease(t / self.cave.dawn.max(0.1))
            }
            Phase::Descend => 0.25 + 0.7 * ease(t / self.cave.descend.max(0.1)),
            Phase::Ascend => 0.95 - 0.7 * ease(t / self.cave.descend.max(0.1)),
            Phase::Cave => 0.0,
            Phase::Garden => match self.dusk_since {
                Some(since) => self.evening.dusk * ease(secs(now.saturating_sub(since)) / 6.0),
                None => 0.0,
            },
            _ => 0.0,
        }
    }

    /// The bar of the song playing now, if it is playing.
    pub fn song_bar(&self, now: u64) -> Option<u64> {
        (matches!(self.phase, Phase::Song) && now >= self.song_from)
            .then(|| (now - self.song_from) / (4 * self.beat))
    }

    /// The day's chords as eight bars: the chords he played, in order, spread over the bars, and
    /// the last bar home, warm with the third once it is found.
    pub fn song_chords(&self) -> Vec<sonido_theory::Cell> {
        let bars = self.evening.bars.max(1) as usize;
        let home = sonido_theory::Cell::major(0);
        let played: Vec<sonido_theory::Cell> = self.day_chords.iter().copied().collect();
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

    fn count_call(&mut self, now: u64) {
        let (k, off) = self.nearest_beat(now);
        if off > self.n.time.window || self.last_beat == Some(k) {
            return;
        }
        self.count = if self.last_beat.is_some_and(|b| b + 1 == k) {
            self.count + 1
        } else {
            1
        };
        if self.count == 1 {
            self.bar_one = k % 4;
        }
        self.last_beat = Some(k);
    }

    /// Where Drip is: at the lip until the page stands, then falling to Hum's head, then riding it.
    pub fn drip(&self, now: u64) -> [f32; 3] {
        let lip = self.mouth();
        let head = [self.body.x, 1.25 + self.body.y, self.body.z];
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

    /// How awake Hum's light is, 0 to 1.
    pub fn awake(&self, now: u64) -> f32 {
        match self.phase {
            Phase::Dark => 0.0,
            Phase::Wake => ease(secs(now - self.since) / self.n.time.wake.max(0.1)),
            _ => 1.0,
        }
    }

    /// Where the eye is: from straight above while the page lies flat, behind Hum once it stands.
    pub fn eye(&self, now: u64) -> Eye {
        let page = self.n.page;
        let closing = match self.phase {
            Phase::Dark | Phase::Wake | Phase::Walk | Phase::Hang => 0.0,
            Phase::Close => ease(secs(now - self.since) / self.n.time.close.max(0.1)),
            _ => 1.0,
        };
        let frame = page.frame + (page.close - page.frame) * closing;
        let m = self.mouth();
        let lip = self.lay(m);
        let hum = [self.body.x, self.body.z];
        // at first Hum is low on the page, the commotion above him; closing, the frame holds both
        // closing, it centres near Drip, Hum below him: `on_drip` of the way from Drip to Hum
        let cx = hum[0] + (lip[0] + (hum[0] - lip[0]) * page.on_drip - hum[0]) * closing;
        let cz = (hum[1] - page.frame * 0.22)
            + (lip[2] + (hum[1] - lip[2]) * page.on_drip - (hum[1] - page.frame * 0.22)) * closing;
        let fov = page.fov.to_radians();
        let height = frame * 0.5 / libm::tanf(fov * 0.5);
        let above = Eye {
            eye: [cx, height, cz + 0.001],
            look: [cx, 0.0, cz],
            up: [0.0, 0.0, -1.0],
            fov_deg: page.fov,
        };
        if self.stand <= 0.0 {
            return above;
        }
        if matches!(
            self.phase,
            Phase::Lie | Phase::River | Phase::Island | Phase::Song | Phase::Night | Phase::Dawn
        ) {
            let t = secs(now.saturating_sub(self.since));
            let rise = match self.phase {
                Phase::Lie => ease(t / self.evening.lie.max(0.1)),
                _ => 1.0,
            };
            let h = 4.0 + (self.evening.river_height - 4.0) * rise;
            return Eye {
                eye: [self.body.x, h, self.body.z + 6.0 + 10.0 * rise],
                look: [self.body.x, 0.0, self.body.z - 4.0 * rise],
                up: [0.0, 1.0, 0.0],
                fov_deg: self.n.view.fov,
            };
        }
        let v = self.n.view;
        let yaw = self.look[0];
        // the reveal: as the page stands the eye looks up at the asters' heads, then settles
        let gaze = match self.phase {
            Phase::Rise => v.reveal_look * self.stand,
            Phase::Garden if !self.second => {
                v.reveal_look
                    * (1.0 - ease(secs(now.saturating_sub(self.since)) / v.reveal_settle.max(0.1)))
            }
            _ => 0.0,
        };
        let pitch = self.look[1] - gaze;
        let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
        // behind Hum as the view faces (-z turned by yaw), a little to his right
        let back = [s * v.back, 0.0, c * v.back];
        let right = [c * v.shoulder, 0.0, -s * v.shoulder];
        let rise = v.up + v.back * libm::sinf(pitch.max(0.0));
        let up_look = v.back * libm::tanf((-pitch).clamp(0.0, 1.2));
        let pull = v.run_back * self.view_run;
        let back = [
            back[0] * (1.0 + pull / v.back.max(0.1)),
            0.0,
            back[2] * (1.0 + pull / v.back.max(0.1)),
        ];
        let rise = rise + v.run_up * self.view_run;
        let wish = [
            self.body.x + back[0] + right[0],
            rise + self.body.y,
            self.body.z + back[2] + right[2],
        ];
        // never inside a solid nor behind one: pulled in along its line to Hum's middle
        let middle = [self.body.x, self.body.y + 0.6, self.body.z];
        let eye = solid::sight(&self.solids(), middle, wish, EYE_CLEAR);
        let behind = Eye {
            eye,
            look: [
                self.body.x + right[0],
                v.look_height + up_look + self.body.y,
                self.body.z + right[2],
            ],
            up: [0.0, 1.0, 0.0],
            fov_deg: v.fov + v.run_wider * self.view_run,
        };
        let k = self.stand;
        let mix = |a: [f32; 3], b: [f32; 3]| {
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ]
        };
        let up = mix(above.up, behind.up);
        let l = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2])
            .sqrt()
            .max(1e-6);
        Eye {
            eye: mix(above.eye, behind.eye),
            look: mix(above.look, behind.look),
            up: [up[0] / l, up[1] / l, up[2] / l],
            fov_deg: above.fov_deg + (behind.fov_deg - above.fov_deg) * k,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opening() -> Opening {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        let c = Content::load(dir).unwrap();
        Opening::new(
            Numbers::from_content(&c).unwrap(),
            Legs::from_content(&c).unwrap(),
            Garden::from_content(&c).unwrap(),
            Spigot::new(spigot::Numbers::from_content(&c).unwrap()),
            Evening::from_content(&c).unwrap(),
            Cave::from_content(&c).unwrap(),
            0,
        )
    }

    /// An opening in the Garden at the pipe's last rung, Hum at its foot, the drops' beat at 0.
    fn at_the_last_stroke() -> Opening {
        let mut o = opening();
        o.phase = Phase::Garden;
        o.stand = 1.0;
        o.origin = 0;
        o.spigot.rung = o.spigot.n.ladder.len() - 1;
        let f = o.foot();
        o.body.x = f[0] + 3.0;
        o.body.z = f[2] + 3.0;
        o
    }

    fn drip_off(out: &[Sound]) -> bool {
        out.iter()
            .any(|s| matches!(s, Sound::Drip { on: false, .. }))
    }

    #[test]
    fn a_hum_already_sounding_at_the_last_rung_brings_drip_in_after_a_bar() {
        let mut o = at_the_last_stroke();
        o.humming = true;
        let mut out = Vec::new();
        let mut now = 20 * o.beat;
        while !o.drip_singing {
            now += 800;
            o.step(
                &Hands {
                    hum_held: true,
                    ..Hands::default()
                },
                now,
                &mut out,
            );
            assert!(
                now < 30 * o.beat,
                "Drip never came to a hum held at the pipe"
            );
        }
    }

    #[test]
    fn drip_sings_only_the_cadence_and_lets_go_with_the_water() {
        // in on a drop at the last rung: Drip joins
        let mut o = at_the_last_stroke();
        let mut out = Vec::new();
        let beat = 20 * o.beat;
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        assert!(o.drip_singing, "in on a drop, Drip joins");
        // turned under to A minor while he sings: he lets go rather than rub
        o.step(
            &Hands {
                under: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 900,
            &mut out,
        );
        assert!(
            !o.drip_singing && drip_off(&out),
            "off the cadence, Drip lets go"
        );
        // the stroke done: lean, in on a drop, home; the water comes and Drip lets go a beat later
        let mut o = at_the_last_stroke();
        let mut out = Vec::new();
        o.step(
            &Hands {
                sharp: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.beat + 100,
            &mut out,
        );
        assert!(o.drip_singing);
        o.step(
            &Hands {
                flat: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.beat + 900,
            &mut out,
        );
        assert!(o.spigot.flowing, "leaned, Drip in, home: the water");
        assert!(!o.drip_singing && drip_off(&out), "and Drip lets go");
    }

    #[test]
    fn a_tap_on_his_beat_still_sings_them_in_and_a_regrasp_keeps_the_hum() {
        let mut o = opening();
        o.phase = Phase::AskHum;
        o.origin = 0;
        let mut out = Vec::new();
        let beat = 12 * o.beat;
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + 100,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Inside);
        // let go at once: Drip holds the fifth through the moment
        out.clear();
        o.step(
            &Hands {
                hum_up: true,
                ..Hands::default()
            },
            beat + 900,
            &mut out,
        );
        assert!(
            o.drip_singing && !drip_off(&out),
            "Drip sings them in even after a tap"
        );
        // a let-go and a fresh press in one step, R2 held after: still humming
        let mut o = opening();
        o.phase = Phase::AskHum;
        o.origin = 0;
        o.step(
            &Hands {
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.beat / 2,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Humming);
        o.step(
            &Hands {
                hum_up: true,
                hum_down: true,
                hum_held: true,
                ..Hands::default()
            },
            beat + o.beat + 100,
            &mut out,
        );
        assert!(o.humming, "let go and pressed again: humming");
        assert_eq!(
            o.phase,
            Phase::Inside,
            "and the fresh press, on the beat, is in"
        );
    }

    #[test]
    fn lying_down_in_the_pool_lets_drip_go() {
        let mut o = opening();
        o.phase = Phase::Garden;
        o.stand = 1.0;
        o.origin = 0;
        o.spigot.flowing = true;
        o.humming = true;
        o.drip_singing = true;
        let p = o.pool();
        o.body.x = p[0];
        o.body.z = p[1];
        let mut out = Vec::new();
        o.step(
            &Hands {
                hum_held: true,
                ..Hands::default()
            },
            50 * o.beat,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Lie);
        assert!(!o.drip_singing && drip_off(&out));
    }

    #[test]
    fn a_hum_held_off_the_beat_is_joined_by_drip_after_a_bar() {
        let mut o = opening();
        o.phase = Phase::AskHum;
        o.origin = 0;
        let mut out = Vec::new();
        // pressed half a beat off, and held
        let mut now = 10 * o.beat + o.beat / 2;
        o.step(
            &Hands {
                hum_down: true,
                ..Hands::default()
            },
            now,
            &mut out,
        );
        assert_eq!(o.phase, Phase::Humming);
        while o.phase == Phase::Humming {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
            assert!(now < 20 * o.beat, "Drip never came");
        }
        assert_eq!(o.phase, Phase::Inside);
        assert!(o.drip_singing);
        // and the press is judged when it was made: a press a hair before the step took it, on the
        // beat, is in
        let mut o = opening();
        o.phase = Phase::AskHum;
        o.origin = 0;
        let beat = 12 * o.beat;
        o.step(
            &Hands {
                hum_down: true,
                hum_at: Some(beat + 200),
                ..Hands::default()
            },
            beat + o.beat / 3,
            &mut out,
        );
        assert_eq!(
            o.phase,
            Phase::Inside,
            "judged at the press, not at the step"
        );
    }

    #[test]
    fn a_call_a_little_off_drips_beat_still_counts_and_the_marks_show_it() {
        let mut o = opening();
        o.phase = Phase::Bar;
        o.origin = 0;
        let late = (o.n.time.window * 0.75 * RATE as f32) as u64;
        let mut out = Vec::new();
        for k in 1..=4u64 {
            // a little after each beat, as a person's thumb comes
            let at = k * o.beat + late;
            o.step(
                &Hands {
                    call: true,
                    ..Hands::default()
                },
                at,
                &mut out,
            );
            if k < 4 {
                assert_eq!(o.marks(), Some((k as u32, o.n.time.bar)), "beat {k}");
            }
        }
        assert_eq!(o.count, 4);
    }

    #[test]
    fn under_the_garden_a_pillar_stops_hum_and_the_eye() {
        let mut o = opening();
        o.phase = Phase::Cave;
        o.stand = 1.0;
        o.look = [0.0, 0.0];
        let p = o.cave.pillars[0];
        o.body.x = p[0] + 5.0;
        o.body.z = p[1];
        // walking at it for five seconds, the stick turned by the view as the eye follows him
        let mut out = Vec::new();
        for k in 0..300u64 {
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let (c, sn) = (libm::cosf(o.look[0]), libm::sinf(o.look[0]));
            let walk = Hands {
                stick: [(c * dx + sn * dz) / l, (-sn * dx + c * dz) / l],
                ..Hands::default()
            };
            o.step(&walk, 1_000_000 + k * 800, &mut out);
            let (dx, dz) = (o.body.x - p[0], o.body.z - p[1]);
            assert!(
                (dx * dx + dz * dz).sqrt() >= 1.4 + 0.42 - 0.01,
                "inside the pillar at step {k}"
            );
        }
        // and he did come against it, and it sounded as he did
        let (dx, dz) = (o.body.x - p[0], o.body.z - p[1]);
        assert!((dx * dx + dz * dz).sqrt() < 1.4 + 0.42 + 0.3);
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Strike(st) if st.source == 91))
        );
        // the eye wishes to be behind him, which is inside the pillar: it is not
        o.body.x = p[0];
        o.body.z = p[1] - 2.3;
        let e = o.eye(2_000_000).eye;
        let (dx, dz) = (e[0] - p[0], e[2] - p[1]);
        assert!(
            (dx * dx + dz * dz).sqrt() >= 1.4 + 0.45,
            "the eye is in the pillar: {e:?}"
        );
        assert!(e[2] < p[1], "the eye went behind the pillar: {e:?}");
    }

    #[test]
    fn a_press_between_steps_waits_for_the_next() {
        let pressed = Hands {
            call: true,
            hum_down: true,
            hum_up: true,
            flat: true,
            sharp: true,
            under: true,
            over: true,
            jump: true,
            wheel_up: true,
            sounded: true,
            ..Hands::default()
        };
        let later = Hands {
            stick: [0.5, 0.0],
            wheel: true,
            ..Hands::default()
        };
        let both = pressed.then(later);
        assert!(
            both.call
                && both.hum_down
                && both.hum_up
                && both.flat
                && both.sharp
                && both.under
                && both.over
        );
        assert!(both.jump && both.wheel_up && both.sounded && both.wheel);
        assert_eq!(both.stick, [0.5, 0.0]);
        let after = both.held();
        assert!(!after.call && !after.flat && !after.under && !after.jump && !after.wheel_up);
        assert!(after.wheel);
        assert_eq!(after.stick, [0.5, 0.0]);
    }

    #[test]
    fn under_the_garden_everything_stands_a_minor_third_lower() {
        let mut o = opening();
        assert_eq!(o.place_root(), Note::C);
        o.phase = Phase::Cave;
        // the cave's A, folded to just under the day's C: five sixths of it, so Drip's G is an E
        assert_eq!(
            Some(o.place_root()),
            Note::from_ratio(5, 6).and_then(|r| Note::C.checked_up(r))
        );
        // the ground is A and E, and the day's own note stands between them
        let below = |n: Note| {
            n.checked_down(Note::C)
                .and_then(|r| r.fraction())
                .map(|(a, b)| a < b)
        };
        assert_eq!(below(o.cave_note(0).unwrap()), Some(true));
        assert_eq!(below(o.cave_note(1).unwrap()), Some(false));
    }

    #[test]
    fn at_the_spigot_away_from_home_drip_ticks_every_beat_and_sleeps_at_home() {
        let ticks = |cell: sonido_theory::Cell, metres_off: f32| {
            let mut o = opening();
            o.phase = Phase::Garden;
            o.stand = 1.0;
            o.origin = 0;
            let f = o.foot();
            o.body.x = f[0] + metres_off;
            o.body.z = f[2];
            o.garden.cell = cell;
            let mut out = Vec::new();
            let mut now = 0;
            while now < 20 * o.beat {
                o.step(&Hands::default(), now, &mut out);
                now += 800;
            }
            let (from, to) = (6 * o.beat, 18 * o.beat);
            let ticks: Vec<u64> = out
                .iter()
                .filter_map(|s| match s {
                    Sound::DripTick { at, .. } if *at >= from && *at < to => Some(*at),
                    _ => None,
                })
                .collect();
            // never two on one beat, and every one on a beat
            assert!(ticks.iter().all(|at| at % o.beat == 0), "{ticks:?}");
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

    #[test]
    fn the_scene_follows_his_beats_from_waking_to_the_page_standing() {
        let mut o = opening();
        let mut out = Vec::new();
        let mut now = 0u64;
        let step = |o: &mut Opening, h: Hands, out: &mut Vec<Sound>, now: &mut u64| {
            o.step(&h, *now, out);
            *now += 800;
        };
        while o.phase != Phase::Walk {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        // walk up the page to the spigot and stop
        for _ in 0..600 {
            let m = o.mouth();
            let dz = m[2] - o.body.z;
            let stick = if dz.abs() > 2.0 {
                [0.0, dz.signum() * 0.6]
            } else {
                [0.0, 0.0]
            };
            step(
                &mut o,
                Hands {
                    stick,
                    ..Hands::default()
                },
                &mut out,
                &mut now,
            );
            if o.phase != Phase::Walk {
                break;
            }
        }
        assert_eq!(
            o.phase,
            Phase::Hang,
            "the drops stop when Hum stops by the pipe"
        );
        assert!(
            out.iter().any(|s| matches!(s, Sound::Drop { .. })),
            "drops fell"
        );
        while o.phase != Phase::AskCall {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                call: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::Called);
        while o.phase != Phase::Bar {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        // four calls on four beats in a row
        for _ in 0..4 {
            let (k, _) = o.nearest_beat(now);
            let mut target = o.origin + (k + 1) * o.beat;
            while target <= now {
                target += o.beat;
            }
            while now + 800 <= target {
                step(&mut o, Hands::default(), &mut out, &mut now);
            }
            step(
                &mut o,
                Hands {
                    call: true,
                    ..Hands::default()
                },
                &mut out,
                &mut now,
            );
        }
        assert_eq!(o.phase, Phase::AskHum, "a bar of calls earns the hum");
        // half a beat off his beat: Hum hums alone, and letting go, Drip asks again
        let (k, _) = o.nearest_beat(now);
        let off = o.origin + (k + 1) * o.beat + o.beat / 2;
        while now + 800 <= off {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                hum_down: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::Humming, "off the beat, Hum hums alone");
        assert!(!o.drip_singing);
        step(
            &mut o,
            Hands {
                hum_up: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert_eq!(o.phase, Phase::AskHum);
        // in on his beat
        let (k, _) = o.nearest_beat(now);
        let mut on = o.origin + (k + 1) * o.beat;
        while on <= now {
            on += o.beat;
        }
        while now + 800 <= on {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        step(
            &mut o,
            Hands {
                hum_down: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        // it came in on his beat: Drip sings with him at once, and they are in
        assert_eq!(o.phase, Phase::Inside, "in on Drip's beat, they are in");
        assert!(o.drip_singing);
        assert!(
            out.iter()
                .any(|s| matches!(s, Sound::Chord { chord: Some(_), .. }))
        );
        // letting go after, Drip holds the fifth and sings them in, and lets go as the page stands
        step(
            &mut o,
            Hands {
                hum_up: true,
                ..Hands::default()
            },
            &mut out,
            &mut now,
        );
        assert!(o.drip_singing, "Drip sings them in");
        while o.phase != Phase::Garden {
            step(&mut o, Hands::default(), &mut out, &mut now);
        }
        assert!(
            !o.drip_singing
                && matches!(
                    out.iter().rev().find(|s| matches!(s, Sound::Drip { .. })),
                    Some(Sound::Drip { on: false, .. })
                )
        );
        assert_eq!(o.stand, 1.0);
        assert!(out.iter().any(|s| matches!(s, Sound::Room { .. })));
    }
}
