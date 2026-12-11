//! The save on the card (`treaty_play::save`): read as the game starts, written at the story's turns
//! on a thread of its own so that no frame waits on the card, and set aside when the bench begins
//! the story again from the dark. On the handheld the launcher names it (`keep/save.toml`, beside
//! `results/`) for his play and never for the bot's or a take's; a take begun from a save has a
//! copy of it beside it in `results/`, which `./dev.sh take` hands back with `--from`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use accord_world::STEP;
use treaty_play::save::Save;
use treaty_play::{Play, Sound};

use crate::app::Game;
use crate::voice;

/// Where the save is kept, the thread writing it, and what the thread has to say.
pub struct Keep {
    path: Option<PathBuf>,
    writer: Option<JoinHandle<()>>,
    said_tx: Sender<String>,
    said_rx: Receiver<String>,
}

impl Drop for Keep {
    /// The game ends only once the last save is on the card.
    fn drop(&mut self) {
        if let Some(w) = self.writer.take() {
            let _ = w.join();
        }
    }
}

impl Keep {
    /// Kept at `path`, or nowhere.
    pub fn at(path: Option<PathBuf>) -> Keep {
        let (said_tx, said_rx) = mpsc::channel();
        Keep {
            path,
            writer: None,
            said_tx,
            said_rx,
        }
    }
}

/// `path` renamed to `name` in its own folder, if it is there: what was moved, or why not.
fn set_aside(path: &Path, name: &str) -> Option<String> {
    if !path.exists() {
        return None;
    }
    let to = path.with_file_name(name);
    Some(match std::fs::rename(path, &to) {
        Ok(()) => format!("set aside as {}", to.display()),
        Err(e) => format!("not set aside: {e}"),
    })
}

impl Game {
    /// The save at `path` read, and the play put where it left the story; `kept` if it is the save
    /// this run keeps, so that one that does not read is set aside before a turn writes over it.
    pub fn read_save(&mut self, path: &Path, kept: bool) {
        let Some(o) = self.opening.as_mut() else {
            return;
        };
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                self.log.line(&format!(
                    "the save: none at {}: a new story",
                    path.display()
                ));
                return;
            }
        };
        match Save::read(&text, &path.display().to_string()).and_then(|s| {
            let said = o.restore(&s, 0)?;
            Ok((s, said))
        }) {
            Ok((s, said)) => {
                self.log
                    .line(&format!("the save: {} read: {}", path.display(), s.told()));
                for line in said {
                    self.log.line(&line);
                }
                self.log
                    .line(&format!("the clock: {} a minute", o.clock.bpm()));
            }
            Err(e) => {
                let aside = if kept {
                    set_aside(path, "save-unread.toml").unwrap_or_default()
                } else {
                    String::new()
                };
                self.log.line(&format!(
                    "the save does not read, so the story begins from the dark ({e}); {aside}"
                ));
            }
        }
    }

    /// The save written, if a turn of the story has passed, on a thread of its own; and what the
    /// last one's thread said, into the log.
    pub fn keep_save(&mut self) {
        while let Ok(line) = self.keep.said_rx.try_recv() {
            self.log.line(&line);
        }
        let Some(s) = self.opening.as_mut().and_then(|o| o.save_due()) else {
            return;
        };
        let Some(path) = self.keep.path.clone() else {
            return;
        };
        // the one before is long done: turns come seconds apart
        if let Some(w) = self.keep.writer.take() {
            let _ = w.join();
        }
        let to = self.keep.said_tx.clone();
        let at = self.step as f64 * f64::from(STEP) / f64::from(accord_world::RATE);
        let spawned = std::thread::Builder::new()
            .name("save".into())
            .spawn(move || {
                let said = s.write().and_then(|text| {
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                    }
                    // whole or not at all: a new file, then over the old one
                    let new = path.with_extension("toml.new");
                    std::fs::write(&new, text).map_err(|e| e.to_string())?;
                    std::fs::rename(&new, &path).map_err(|e| e.to_string())
                });
                let _ = to.send(match said {
                    Ok(()) => format!(
                        "the save: kept at {} ({}), at {at:.1} s",
                        path.display(),
                        s.told()
                    ),
                    Err(e) => format!("the save: not kept at {}: {e}", path.display()),
                });
            });
        match spawned {
            Ok(w) => self.keep.writer = Some(w),
            Err(e) => self
                .log
                .line(&format!("the save: no thread to keep it: {e}")),
        }
    }

    /// The story begun again from the dark (the bench's first row, or a take's `dark`): a new play,
    /// the old one's sound let go, the room the palette starts in, and the save set aside as
    /// `save-before.toml`, so that one slip of the hand never loses a Garden.
    pub fn begin_again(&mut self) {
        let now = self.step * u64::from(STEP);
        let fresh = match Play::from_the_dark(&self.content, now) {
            Ok(p) => p,
            Err(e) => {
                self.log.line(&format!("from the dark: {e}"));
                return;
            }
        };
        if let Some(r) = self.record.as_mut() {
            r.dark(self.step);
        }
        let quiet: Vec<Sound> = [
            Sound::Hum { at: now, on: false },
            Sound::Drip { at: now, on: false },
            Sound::Chord {
                at: now,
                chord: None,
            },
            Sound::Open { third: false },
        ]
        .into_iter()
        .map(|s| s.later(self.paused_total))
        .collect();
        let mut messages = Vec::new();
        voice::sounds(&fresh, &quiet, &mut self.palette, &mut messages);
        for m in messages {
            self.control.send(m);
        }
        self.opening = Some(Box::new(fresh));
        self.room = None;
        let content = self.content.clone();
        self.play_from(&content, "from the dark");
        let aside = self
            .keep
            .path
            .as_deref()
            .and_then(|p| set_aside(p, "save-before.toml"))
            .map_or(String::new(), |s| format!(": the save {s}"));
        self.log.line(&format!(
            "from the dark, at {:.1} s{aside}",
            now as f64 / f64::from(accord_world::RATE)
        ));
    }
}
