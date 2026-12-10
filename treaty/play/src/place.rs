//! A place: its ground, its things, and what stands in it for the story: its instrument, the pool
//! its water runs to, and the well in the pool. A place is a folder of content, `places/<name>/`:
//! `place.toml` (the instrument, the pool, the well), `terrain.toml`, `things.toml`,
//! `creatures.toml`.

use accord_world::Content;
use accord_world::harmony::{Kind, Things};
use accord_world::terrain::Terrain;
use serde::Deserialize;

use crate::spigot::{self, Spigot};

/// Where the story begins: the first Garden.
pub const GARDEN: &str = "garden";

/// The pool a place's water runs to.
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    spigot: spigot::Numbers,
    pool: Pool,
    well: Well,
}

/// A place, as it is now.
pub struct Place {
    name: String,
    /// Its height: platforms, gaps, channels and the basin.
    pub terrain: Terrain,
    /// Its things, which answer the chord under Hum.
    pub things: Things,
    /// Its instrument.
    pub spigot: Spigot,
    pub pool: Pool,
    pub well: Well,
}

impl Place {
    /// The place named `name`, from its folder; its things each of one of `kinds`.
    pub fn from_content(
        c: &Content,
        name: &str,
        kinds: &[(String, Kind)],
    ) -> Result<Place, String> {
        let file = |f: &str| format!("places/{name}/{f}");
        let f: File = c.file(&file("place.toml"))?;
        if f.spigot.lit.is_empty() {
            return Err(format!(
                "{}: spigot.lit, it calls one overtone at least",
                file("place.toml")
            ));
        }
        Ok(Place {
            terrain: Terrain::from_content(c, &file("terrain.toml"))?,
            things: Things::from_content(c, &file("things.toml"), kinds)?,
            spigot: Spigot::new(f.spigot),
            pool: f.pool,
            well: f.well,
            name: name.to_string(),
        })
    }

    /// New numbers while the game runs: every part's again, its state kept. A part whose numbers
    /// do not read keeps its old ones.
    pub fn renew(&mut self, c: &Content, kinds: &[(String, Kind)]) {
        if let Ok(f) = c.file::<File>(&self.file("place.toml"))
            && !f.spigot.lit.is_empty()
        {
            self.spigot.n = f.spigot;
            self.pool = f.pool;
            self.well = f.well;
        }
        self.terrain.renew(c);
        self.things.renew(c, kinds);
    }

    /// The name of one of its files, such as `places/garden/creatures.toml`.
    #[must_use]
    pub fn file(&self, f: &str) -> String {
        format!("places/{}/{f}", self.name)
    }
}
