//! Treaty's world as data: the TOML files under `content/`, with the values Morgan set by hand on
//! top of them.
//!
//! Every number in every file has a key, `file:dotted.path`, such as
//! `sound/palette.toml:family.bell.gain`; an index in an array is a number in the path. The bench
//! lists every number, and a value set there is kept in `hand.toml` beside the files, as a table of
//! keys and values applied over them on every load. Everything in `hand.toml` is held (`HELD.md`).
//! Keys inside the files never contain a dot.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use toml::Value;

/// A table as a file writes it, its keys in the file's order: what [`rows`] reads.
pub use toml::Table;

/// The file, beside the others, that holds the values set by hand.
pub const HAND: &str = "hand.toml";

/// One number in the content, as the bench shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    /// `file:dotted.path`.
    pub key: String,
    /// Its value, with the hand's applied.
    pub value: f64,
    /// Whether Morgan set it by hand.
    pub by_hand: bool,
    /// Whether the file holds it as a whole number.
    pub integer: bool,
    /// Whether it is true or false (1 or 0 here, on or off on the bench).
    pub boolean: bool,
}

/// The rows of a table of named rows (`[platform.terrace]`, `[nipper]`), in the order the file
/// writes them. A row has a name and not a number, so that a value set by hand stays with its row
/// when rows are added.
pub fn rows<T: DeserializeOwned>(
    file: &str,
    what: &str,
    table: Table,
) -> Result<Vec<(String, T)>, String> {
    table
        .into_iter()
        .map(|(name, v)| {
            v.try_into()
                .map(|row| (name.clone(), row))
                .map_err(|e| format!("{file}: {what} {name}: {e}"))
        })
        .collect()
}

/// A text that is not content (a save), read as strictly as content is: `name` says where it came
/// from, for a text that does not read.
pub fn read<T: DeserializeOwned>(text: &str, name: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| format!("{name}: {e}"))
}

/// A value as the text [`read`] reads back.
pub fn write<T: Serialize>(value: &T) -> Result<String, String> {
    toml::to_string(value).map_err(|e| e.to_string())
}

/// Every file of the content, read once, with the hand's values applied.
#[derive(Clone, Debug)]
pub struct Content {
    dir: PathBuf,
    files: BTreeMap<String, Table>,
    hand: BTreeMap<String, f64>,
}

impl Content {
    /// Reads every `.toml` file under `dir` and applies `hand.toml` over them. A key in `hand.toml`
    /// that no longer names a number is kept, and skipped.
    pub fn load(dir: &Path) -> Result<Content, String> {
        let mut files = BTreeMap::new();
        for path in toml_files(dir)? {
            let name = relative(dir, &path);
            if name == HAND {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
            let table: Table = toml::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
            files.insert(name, table);
        }
        let mut hand = BTreeMap::new();
        let hand_path = dir.join(HAND);
        if hand_path.exists() {
            let text = std::fs::read_to_string(&hand_path).map_err(|e| format!("{HAND}: {e}"))?;
            let table: Table = toml::from_str(&text).map_err(|e| format!("{HAND}: {e}"))?;
            for (key, value) in table {
                let number = match value {
                    Value::Integer(i) => i as f64,
                    Value::Float(f) => f,
                    Value::Boolean(b) => f64::from(u8::from(b)),
                    _ => return Err(format!("{HAND}: {key} is not a number")),
                };
                hand.insert(key, number);
            }
        }
        let mut content = Content {
            dir: dir.to_path_buf(),
            files,
            hand,
        };
        let keys: Vec<(String, f64)> = content.hand.iter().map(|(k, v)| (k.clone(), *v)).collect();
        for (key, value) in keys {
            content.apply(&key, value);
        }
        Ok(content)
    }

    /// The folder it was read from.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The names of its files, relative to the folder, such as `sound/palette.toml`.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Whether it has a file of this name.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.files.contains_key(name)
    }

    /// A file as a typed value, with the hand's values applied.
    pub fn file<T: DeserializeOwned>(&self, name: &str) -> Result<T, String> {
        let table = self
            .files
            .get(name)
            .ok_or_else(|| format!("no content file {name}"))?;
        Value::Table(table.clone())
            .try_into()
            .map_err(|e| format!("{name}: {e}"))
    }

    /// Every number in every file, in file order and then in the order the file writes them.
    pub fn numbers(&self) -> Vec<Number> {
        let mut out = Vec::new();
        for (name, table) in &self.files {
            for (key, value) in table {
                walk(&format!("{name}:{key}"), value, &self.hand, &mut out);
            }
        }
        out
    }

    /// Sets a number by hand. It is applied at once and kept for [`Content::save_hand`].
    pub fn set_by_hand(&mut self, key: &str, value: f64) -> Result<(), String> {
        if !self.apply(key, value) {
            return Err(format!("{key} does not name a number"));
        }
        self.hand.insert(key.to_string(), value);
        Ok(())
    }

    /// Writes the values set by hand to `hand.toml` in the folder.
    pub fn save_hand(&self) -> Result<(), String> {
        let body = toml::to_string(&self.hand).map_err(|e| e.to_string())?;
        let text = format!(
            "# Values Morgan set by hand on the bench. Every one is held (HELD.md).\n{body}"
        );
        std::fs::write(self.dir.join(HAND), text).map_err(|e| format!("{HAND}: {e}"))
    }

    /// A mark that changes whenever any file under `dir` changes, for reloading while the game runs.
    pub fn stamp(dir: &Path) -> u64 {
        let mut hasher = DefaultHasher::new();
        if let Ok(paths) = toml_files(dir) {
            for path in paths {
                path.hash(&mut hasher);
                if let Ok(meta) = std::fs::metadata(&path) {
                    meta.len().hash(&mut hasher);
                    if let Ok(time) = meta.modified() {
                        time.hash(&mut hasher);
                    }
                }
            }
        }
        hasher.finish()
    }

    /// Puts a value at a key. False if the key names no number.
    fn apply(&mut self, key: &str, value: f64) -> bool {
        let Some((name, path)) = key.split_once(':') else {
            return false;
        };
        let Some(table) = self.files.get_mut(name) else {
            return false;
        };
        let mut parts = path.split('.');
        let Some(first) = parts.next() else {
            return false;
        };
        let Some(mut here) = table.get_mut(first) else {
            return false;
        };
        for part in parts {
            here = match here {
                Value::Table(t) => match t.get_mut(part) {
                    Some(v) => v,
                    None => return false,
                },
                Value::Array(a) => match part.parse::<usize>().ok().and_then(|i| a.get_mut(i)) {
                    Some(v) => v,
                    None => return false,
                },
                _ => return false,
            };
        }
        match here {
            Value::Integer(i) => *i = value.round() as i64,
            Value::Float(f) => *f = value,
            Value::Boolean(b) => *b = value >= 0.5,
            _ => return false,
        }
        true
    }

    /// The keys of `hand.toml` that no longer name a number of the content: kept, and skipped. Say
    /// them, since a number that moves or is renamed would otherwise lose its hand quietly.
    #[must_use]
    pub fn orphans(&self) -> Vec<String> {
        let known: std::collections::BTreeSet<String> =
            self.numbers().into_iter().map(|n| n.key).collect();
        self.hand
            .keys()
            .filter(|k| !known.contains(*k))
            .cloned()
            .collect()
    }
}

fn walk(key: &str, value: &Value, hand: &BTreeMap<String, f64>, out: &mut Vec<Number>) {
    match value {
        Value::Integer(i) => out.push(Number {
            key: key.to_string(),
            value: *i as f64,
            by_hand: hand.contains_key(key),
            integer: true,
            boolean: false,
        }),
        Value::Float(f) => out.push(Number {
            key: key.to_string(),
            value: *f,
            by_hand: hand.contains_key(key),
            integer: false,
            boolean: false,
        }),
        Value::Boolean(b) => out.push(Number {
            key: key.to_string(),
            value: f64::from(u8::from(*b)),
            by_hand: hand.contains_key(key),
            integer: true,
            boolean: true,
        }),
        Value::Table(t) => {
            for (k, v) in t {
                walk(&format!("{key}.{k}"), v, hand, out);
            }
        }
        Value::Array(a) => {
            for (i, v) in a.iter().enumerate() {
                walk(&format!("{key}.{i}"), v, hand, out);
            }
        }
        _ => {}
    }
}

fn toml_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(here) = stack.pop() {
        let entries = std::fs::read_dir(&here).map_err(|e| format!("{}: {e}", here.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "toml") {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

fn relative(dir: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(dir).unwrap_or(path);
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("accord-content-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sound")).unwrap();
        std::fs::write(
            dir.join("sound/palette.toml"),
            "[family.bell]\ngain = 0.5\nmodes = 8\npartials = [[1.0, 1.0], [2.756, 0.45]]\nname = \"bell\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("shell.toml"), "lead = 1600\n").unwrap();
        dir
    }

    #[test]
    fn every_number_has_a_key() {
        let dir = scratch("keys");
        let c = Content::load(&dir).unwrap();
        let keys: Vec<String> = c.numbers().into_iter().map(|n| n.key).collect();
        assert_eq!(
            keys,
            [
                "shell.toml:lead",
                "sound/palette.toml:family.bell.gain",
                "sound/palette.toml:family.bell.modes",
                "sound/palette.toml:family.bell.partials.0.0",
                "sound/palette.toml:family.bell.partials.0.1",
                "sound/palette.toml:family.bell.partials.1.0",
                "sound/palette.toml:family.bell.partials.1.1",
            ]
        );
    }

    #[test]
    fn true_and_false_are_numbers_on_the_bench_and_kept_by_hand() {
        let dir = scratch("bool");
        std::fs::write(dir.join("view.toml"), "invert = false\n").unwrap();
        let mut c = Content::load(&dir).unwrap();
        let n = c.numbers();
        let invert = n.iter().find(|n| n.key == "view.toml:invert").unwrap();
        assert_eq!((invert.value, invert.boolean), (0.0, true));
        c.set_by_hand("view.toml:invert", 1.0).unwrap();
        c.save_hand().unwrap();
        #[derive(serde::Deserialize)]
        struct View {
            invert: bool,
        }
        let again = Content::load(&dir).unwrap();
        assert!(again.file::<View>("view.toml").unwrap().invert);
        // a kept value whose number has gone is said, not lost quietly
        std::fs::write(dir.join("view.toml"), "turned = false\n").unwrap();
        let moved = Content::load(&dir).unwrap();
        assert_eq!(moved.orphans(), vec!["view.toml:invert".to_string()]);
    }

    #[test]
    fn a_value_set_by_hand_is_kept_and_applied_on_the_next_load() {
        let dir = scratch("hand");
        let mut c = Content::load(&dir).unwrap();
        c.set_by_hand("sound/palette.toml:family.bell.gain", 0.25)
            .unwrap();
        c.set_by_hand("sound/palette.toml:family.bell.modes", 6.4)
            .unwrap();
        c.set_by_hand("sound/palette.toml:family.bell.partials.1.0", 2.5)
            .unwrap();
        assert!(
            c.set_by_hand("sound/palette.toml:family.bell.name", 1.0)
                .is_err()
        );
        assert!(c.set_by_hand("nowhere.toml:x", 1.0).is_err());
        c.save_hand().unwrap();
        let again = Content::load(&dir).unwrap();
        let n: Vec<Number> = again.numbers();
        let gain = n.iter().find(|n| n.key.ends_with("bell.gain")).unwrap();
        assert_eq!((gain.value, gain.by_hand), (0.25, true));
        let modes = n.iter().find(|n| n.key.ends_with("bell.modes")).unwrap();
        assert_eq!((modes.value, modes.integer), (6.0, true));
        #[derive(serde::Deserialize)]
        struct Bell {
            gain: f64,
            partials: Vec<[f64; 2]>,
        }
        #[derive(serde::Deserialize)]
        struct Families {
            bell: Bell,
        }
        #[derive(serde::Deserialize)]
        struct Palette {
            family: Families,
        }
        let p: Palette = again.file("sound/palette.toml").unwrap();
        assert_eq!(p.family.bell.gain, 0.25);
        assert_eq!(p.family.bell.partials[1], [2.5, 0.45]);
        assert!(!again.names().any(|name| name == HAND));
    }

    #[test]
    fn the_stamp_moves_when_a_file_changes() {
        let dir = scratch("stamp");
        let before = Content::stamp(&dir);
        assert_eq!(before, Content::stamp(&dir));
        std::fs::write(dir.join("shell.toml"), "lead = 800\nmore = 1\n").unwrap();
        assert_ne!(before, Content::stamp(&dir));
    }
}
