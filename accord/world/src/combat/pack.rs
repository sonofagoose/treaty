//! A place's creatures: wild, calmed or tethered, each by its name in the place's file. A creature
//! brought home leaves its place for Hum's band ([`super::Combat::gather`]), and travels with him.

use super::creature::{Creature, CreatureFile, Kind, State};
use super::numbers::PackFile;
use crate::content::{Content, rows};
use crate::home::Home;

/// A place's creatures, as they are now.
#[derive(Clone, Debug, Default)]
pub struct Pack {
    /// The file they were read from, to be read again while the game runs; each one's name; and
    /// the names of those brought home, which a reload leaves in the band.
    file: String,
    names: Vec<String>,
    gone: Vec<String>,
    pub creatures: Vec<Creature>,
}

impl Pack {
    /// The creatures of the content file `file`, each of one of `kinds`, their chords written from
    /// `home`.
    pub fn from_content(
        c: &Content,
        file: &str,
        kinds: &[Kind],
        home: Home,
    ) -> Result<Pack, String> {
        let placed: PackFile = c.file(file)?;
        let placed: Vec<(String, CreatureFile)> = rows(file, "creature", placed.creature)?;
        let mut names = Vec::with_capacity(placed.len());
        let mut creatures = Vec::with_capacity(placed.len());
        for (name, cf) in &placed {
            let kind = kinds
                .iter()
                .position(|k| k.name == cf.kind)
                .ok_or_else(|| format!("{file}: creature {name} is of no kind: {}", cf.kind))?;
            names.push(name.clone());
            creatures.push(Creature {
                kind,
                cell: home.written(cf.chord),
                group: cf.group,
                home: cf.home,
                at: cf.home,
                face: 0.0,
                calm: 0.0,
                state: State::Wild,
                flash: 0.0,
            });
        }
        Ok(Pack {
            file: file.to_string(),
            names,
            gone: Vec::new(),
            creatures,
        })
    }

    /// New numbers while the game runs: each creature keeps where it is and what it is doing, by
    /// its name, and one brought home stays in the band.
    pub fn renew(&mut self, c: &Content, kinds: &[Kind], home: Home) {
        let Ok(fresh) = Pack::from_content(c, &self.file, kinds, home) else {
            return;
        };
        let mut names = Vec::with_capacity(fresh.names.len());
        let mut creatures = Vec::with_capacity(fresh.creatures.len());
        for (name, mut n) in fresh.names.into_iter().zip(fresh.creatures) {
            if self.gone.contains(&name) {
                continue;
            }
            if let Some(i) = self.names.iter().position(|o| *o == name) {
                let o = &self.creatures[i];
                (n.at, n.face, n.calm, n.state, n.flash) = (o.at, o.face, o.calm, o.state, o.flash);
            }
            names.push(name);
            creatures.push(n);
        }
        self.names = names;
        self.creatures = creatures;
    }

    /// The names of the creatures brought home from here, in the order they came.
    #[must_use]
    pub fn home_names(&self) -> &[String] {
        &self.gone
    }

    /// Brings the creature named `name` home at once, to orbit Hum at `orbit`: a save read back.
    /// [`super::Combat::gather`] then takes it into the band. False if the place has no such
    /// creature here.
    pub fn bring_home(&mut self, name: &str, orbit: f32) -> bool {
        let Some(i) = self.names.iter().position(|n| n == name) else {
            return false;
        };
        self.creatures[i].state = State::Healed { orbit };
        true
    }

    /// The creatures brought home, taken out of the place.
    pub(super) fn take_home(&mut self) -> Vec<Creature> {
        let mut home = Vec::new();
        let mut i = 0;
        while i < self.creatures.len() {
            if self.creatures[i].healed() {
                home.push(self.creatures.remove(i));
                self.gone.push(self.names.remove(i));
            } else {
                i += 1;
            }
        }
        home
    }
}
