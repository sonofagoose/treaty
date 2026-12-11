//! The play's numbers, read from content: the opening's (`opening.toml`), the evening's end
//! (`evening.toml`) and the second evening's (`cave.toml`).

use accord_world::Content;
use accord_world::eye::View;
use serde::Deserialize;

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
    pub hum_bar: u32,
    pub together: f32,
    pub inside: f32,
    pub stand: f32,
    /// The bar of calls helps whoever is not on the beat: after this many bars of asking, the
    /// beat's window widens bar by bar, to half a beat by `bar_free_after` bars; from then four
    /// calls on any four beats earn the hum.
    pub bar_widen_after: f32,
    pub bar_free_after: f32,
    /// A play begins in the Garden, the page already stood.
    pub begin_in_garden: bool,
}

/// The fight's sounds that are the play's own, `[fight]` in `opening.toml`.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct FightSounds {
    /// A dodge: how loud, how long it rings.
    pub dodge_gain: f32,
    pub dodge_ring: f32,
    /// Hum knocked down: how loud.
    pub down_gain: f32,
    /// A creature home, sounding in the band: how loud.
    pub band_gain: f32,
    /// The pocket opening: a fork on the chord's root, this loud, ringing this long.
    pub pocket_gain: f32,
    pub pocket_ring: f32,
    /// A calm creature wild again: a sour note sinking to its root, this loud.
    pub sour_gain: f32,
    /// A landmark's water running down its channel: a run down its chord, each note this loud.
    pub run_gain: f32,
    /// A strike on Drip's tick: the fork with its octave over its note, this loud, ringing this long.
    pub tick_fork_gain: f32,
    pub tick_fork_ring: f32,
    /// A strike's wave arriving at a creature: its root rings, this loud at a whole strike.
    pub wave_gain: f32,
}

/// What answers a call besides the things, `[call]` in `opening.toml`: a wild creature in its
/// chord's root, low and rough; a landmark's spring in its own chord's root, stopped and dull while
/// it is dry and clear once it is won. Each heard half as loud `carry` metres from Hum.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct CallSounds {
    pub cry: f32,
    pub cry_dull: f32,
    pub cry_ring: f32,
    pub dry: f32,
    pub dry_dull: f32,
    pub dry_ring: f32,
    pub won: f32,
    pub won_ring: f32,
    pub carry: f32,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub ratio: [u32; 2],
    pub gain: f32,
    pub one_gain: f32,
    pub ring: f32,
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
    pub moves: crate::moves::MoveSounds,
    pub fight: FightSounds,
    pub call: CallSounds,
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
    pub dawn: f32,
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
    pub river_fov: f32,
}

impl Evening {
    pub fn from_content(c: &Content) -> Result<Evening, String> {
        c.file("evening.toml")
    }
}

/// Under the Garden, as the story has it: the ground's tones, and the still pools that keep the
/// first evening.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Cave {
    /// Where the well's water falls, from the place's middle: where Hum comes down, and the way
    /// back up.
    pub falls: [f32; 2],
    pub ground: [[u32; 2]; 2],
    pub ground_gain: f32,
    pub pool_radius: f32,
    pub pools: Vec<[f32; 2]>,
}

impl Cave {
    pub fn from_content(c: &Content) -> Result<Cave, String> {
        c.file("places/garden-under/pools.toml")
    }
}

/// The pool the Garden's water runs to.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub at: [f32; 2],
    pub radius: f32,
}

/// The well in the pool: how wide, how far down it goes, and how long going down or up it takes.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Well {
    pub radius: f32,
    pub depth: f32,
    pub seconds: f32,
}

/// The Garden's water: its pool, and the well in it.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Water {
    pub pool: Pool,
    pub well: Well,
}

impl Water {
    pub fn from_content(c: &Content) -> Result<Water, String> {
        c.file("places/garden/water.toml")
    }
}
