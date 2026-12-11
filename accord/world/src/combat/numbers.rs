//! The fight's numbers, read from `content/fight.toml`.

use serde::Deserialize;

use super::creature::Kind;
use crate::body::Dodge;

/// How strikes calm.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Strikes {
    /// How near a creature must be for a strike to reach it, in metres.
    pub reach: f32,
    /// Hum turns to face the nearest creature not yet calm within this many times the reach
    /// (0: he never turns).
    pub turn: f32,
    /// Past `near` metres, only what is in front of him is struck: within the angle whose cosine
    /// is `front`.
    pub near: f32,
    pub front: f32,
    /// Its note carries as a wave at the speed of sound out to `wave` metres, and strikes each
    /// creature past the reach once as it arrives: whole at the reach, `wave_least` of it at the
    /// wave's end.
    pub wave: f32,
    pub wave_least: f32,
    /// Seconds between strikes; in the pocket a sixth of a beat, but within these.
    pub cooldown: f32,
    pub flurry_min: f32,
    pub flurry_max: f32,
    /// How much a strike calms; times this in the creature's own chord, and this on the beat.
    pub calm: f32,
    pub in_chord: f32,
    pub on_tick: f32,
    /// How far above or below Hum a creature may be and still be struck, in metres.
    pub height: f32,
}

/// The round-up.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lasso {
    /// How near a listening creature is tethered by the hum.
    pub range: f32,
    /// Bars a calmed creature listens for, and bars it listens for again when its tether drops.
    pub listening_bars: u32,
    pub dropped_bars: u32,
}

/// A blow, and Hum's composure.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hits {
    /// How hard Hum is knocked back, metres a second.
    pub knockback: f32,
    /// Blows before he is knocked down; bars without one for a point back.
    pub composure: u8,
    pub regain_bars: u32,
    /// Seconds he is down.
    pub knockdown: f32,
    /// How far above or below a landing Hum may be and still be struck by it, or meet it with a
    /// dodge, in metres.
    pub height: f32,
}

/// The pocket.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pocket {
    /// About how long it lasts, made an even number of beats so it ends on one.
    pub target_secs: f32,
    /// How fast the world goes in it.
    pub world_scale: f32,
    /// Beats at its end over which the world comes back up to speed.
    pub exit_beats: f32,
    /// A dodge up to this part of the beat's window after a landing still meets it, so the grace
    /// goes with the tempo as the window does: the blow waits that long for it.
    pub late_part: f32,
    /// A dodge meets a landing only this near its mark, metres past the landing's reach.
    pub near: f32,
    /// The sound's warmth comes in over this part of a beat, but within these seconds; and goes
    /// over this part of a beat.
    pub enter_slew_beats: f32,
    pub enter_slew_min_s: f32,
    pub enter_slew_max_s: f32,
    pub exit_slew_beats: f32,
}

impl Pocket {
    /// Its beats at a beat of `beat_s` seconds: 2, 4, 6 or 8, ending on a beat.
    #[must_use]
    pub fn beats(&self, beat_s: f32) -> u64 {
        match (self.target_secs / beat_s.max(0.05)).round() as u64 {
            0..=2 => 2,
            3..=5 => 4,
            6..=7 => 6,
            _ => 8,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    pub(super) dodge: Dodge,
    pub(super) strike: Strikes,
    pub(super) lasso: Lasso,
    pub(super) hit: Hits,
    pub(super) pocket: Pocket,
}

/// A place's creatures, each by its name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PackFile {
    #[serde(default)]
    pub(super) creature: toml::Table,
}

/// The fight's numbers.
#[derive(Clone, Debug)]
pub struct Numbers {
    pub dodge: Dodge,
    pub strike: Strikes,
    pub lasso: Lasso,
    pub hit: Hits,
    pub pocket: Pocket,
    pub kinds: Vec<Kind>,
}
