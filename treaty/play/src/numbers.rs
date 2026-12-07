//! The play's numbers, read from content: the opening's (`opening.toml`), the evening's end
//! (`evening.toml`) and the second evening's (`cave.toml`).

use accord_world::Content;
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
