//! A place's water: the channels that run from its landmarks to the basin once each is won, the
//! basin they fill, and each landmark's spring, where its water rises.

use serde::Deserialize;
use sonido_theory::Cell;

use super::Terrain;

/// A channel water runs down, from a landmark to the basin, once the landmark is won.
#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub group: u8,
    /// When the water began to run, if it does.
    pub flowing_since: Option<u64>,
}

/// A landmark: the group its platforms, its channel and its creatures share; its spring, where its
/// water rises on its top (x, the top's height there, z); and the chord that is its own, which
/// colours it and which it answers a call in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landmark {
    pub group: u8,
    pub spring: [f32; 3],
    pub cell: Cell,
}

/// Where the channels run: a round about `at`, the water of a channel reaching it `fill_s` after
/// its landmark is won.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Basin {
    pub at: [f32; 2],
    pub radius: f32,
    pub fill_s: f32,
}

impl Terrain {
    /// The name of landmark `group`, as its file names it.
    #[must_use]
    pub fn landmark_name(&self, group: u8) -> Option<&str> {
        let i = self.landmarks.iter().position(|l| l.group == group)?;
        self.landmark_names.get(i).map(String::as_str)
    }

    /// The group of the landmark named `name`.
    #[must_use]
    pub fn landmark_named(&self, name: &str) -> Option<u8> {
        let i = self.landmark_names.iter().position(|n| n == name)?;
        self.landmarks.get(i).map(|l| l.group)
    }

    /// Whether landmark `group` is won: its channel runs.
    #[must_use]
    pub fn won(&self, group: u8) -> bool {
        self.channels
            .iter()
            .any(|c| c.group == group && c.flowing_since.is_some())
    }

    /// The channel of landmark `group`, if it has one.
    #[must_use]
    pub fn channel_of(&self, group: u8) -> Option<&Channel> {
        self.channels.iter().find(|c| c.group == group)
    }

    /// When a channel's water, running since `since`, reaches the basin.
    fn reaches(&self, since: u64) -> u64 {
        let fill = self.basin.map_or(0.0, |b| b.fill_s.max(0.0));
        since + (fill * crate::RATE as f32) as u64
    }

    /// How many channels' water is in the basin at `now`.
    #[must_use]
    pub fn in_basin(&self, now: u64) -> usize {
        self.channels
            .iter()
            .filter(|c| c.flowing_since.is_some_and(|t| self.reaches(t) <= now))
            .count()
    }

    /// When the basin filled: the moment the last channel's water reached it, once every channel
    /// runs and its water is in at `now`. None while any is dry or on its way, or with no channel.
    #[must_use]
    pub fn filled(&self, now: u64) -> Option<u64> {
        let mut last: Option<u64> = None;
        for c in &self.channels {
            let reached = self.reaches(c.flowing_since?);
            last = Some(last.map_or(reached, |l| l.max(reached)));
        }
        last.filter(|&t| t <= now)
    }

    /// Sets the channels of landmark `group` running, from `now`.
    pub fn flow(&mut self, group: u8, now: u64) {
        for c in &mut self.channels {
            if c.group == group && c.flowing_since.is_none() {
                c.flowing_since = Some(now);
            }
        }
    }
}
