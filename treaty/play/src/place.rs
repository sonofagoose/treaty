//! A place: its room, its key and home, its ground, its things and its creatures. Every place is
//! made the same way, from a folder of content, `places/<name>/`: `place.toml` (its room, key and
//! home), `terrain.toml`, and, if it has any, `things.toml` and `creatures.toml`. What the story
//! puts in a place (the Garden's spigot and water, the still pools under it) is the story's, read
//! from files in the same folder.

use accord_world::combat::{self, Pack};
use accord_world::harmony::{Kind, Things};
use accord_world::terrain::Terrain;
use accord_world::{Content, Home};
use serde::Deserialize;

/// Where the story begins: the first Garden.
pub const GARDEN: &str = "garden";

/// The place under the Garden.
pub const UNDER: &str = "garden-under";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    /// The room it rings in, by its name in the palette.
    room: String,
    /// Its key, in fifths from C; and the chord it comes home to: the key's own major chord (0),
    /// or its relative minor (1).
    key: i8,
    home: u8,
}

impl File {
    fn home(&self) -> Home {
        Home::new(self.key, self.home != 0)
    }
}

/// What answered a call, besides the things: a creature, by its place in the pack; a landmark's
/// spring, by its landmark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    Creature(usize),
    Spring(u8),
}

/// A place, as it is now.
pub struct Place {
    name: String,
    /// Its key, and the chord it comes home to.
    pub home: Home,
    /// The room it rings in, by its name in the palette.
    pub room: String,
    /// Its height: platforms, gaps, channels and the basin.
    pub terrain: Terrain,
    /// Its things, which answer the chord under Hum.
    pub things: Things,
    /// Its creatures, until they are brought home.
    pub pack: Pack,
    /// What answered a call lately, and when, for the light.
    pub heard: Vec<(Heard, u64)>,
}

impl Place {
    /// Its name: its folder's under `places/`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The place named `name`, from its folder; its things each of one of `kinds`, its creatures
    /// of one of `creatures`.
    pub fn from_content(
        c: &Content,
        name: &str,
        kinds: &[(String, Kind)],
        creatures: &[combat::Kind],
    ) -> Result<Place, String> {
        let file = |f: &str| format!("places/{name}/{f}");
        let f: File = c.file(&file("place.toml"))?;
        let (things, creatures_file) = (file("things.toml"), file("creatures.toml"));
        Ok(Place {
            home: f.home(),
            room: f.room.clone(),
            terrain: Terrain::from_content(c, &file("terrain.toml"), f.home())?,
            things: if c.has(&things) {
                Things::from_content(c, &things, kinds, f.home())?
            } else {
                Things::default()
            },
            pack: if c.has(&creatures_file) {
                Pack::from_content(c, &creatures_file, creatures, f.home())?
            } else {
                Pack::default()
            },
            heard: Vec::new(),
            name: name.to_string(),
        })
    }

    /// How bright `what`'s answer to a call is at `now`: 1 as it answers, fading over half a
    /// second; 0 before it answers.
    #[must_use]
    pub fn lit(&self, what: Heard, now: u64) -> f32 {
        self.heard
            .iter()
            .filter(|(w, at)| *w == what && now >= *at)
            .map(|(_, at)| libm::expf(-((now - at) as f32 / accord_world::RATE as f32) * 4.0))
            .fold(0.0, f32::max)
    }

    /// How bright landmark `group`'s spring is with its answer at `now`.
    #[must_use]
    pub fn answered(&self, group: u8, now: u64) -> f32 {
        self.lit(Heard::Spring(group), now)
    }

    /// New numbers while the game runs: every part's again, its state kept. A part whose numbers
    /// do not read keeps its old ones.
    pub fn renew(&mut self, c: &Content, kinds: &[(String, Kind)], creatures: &[combat::Kind]) {
        if let Ok(f) = c.file::<File>(&self.file("place.toml")) {
            self.home = f.home();
            self.room = f.room.clone();
        }
        self.terrain.renew(c, self.home);
        self.things.renew(c, kinds, self.home);
        self.pack.renew(c, creatures, self.home);
    }

    /// The name of one of its files, such as `places/garden/creatures.toml`.
    #[must_use]
    pub fn file(&self, f: &str) -> String {
        format!("places/{}/{f}", self.name)
    }
}
