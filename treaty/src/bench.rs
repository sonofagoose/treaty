//! The bench, in the pause menu: every number in `content/`, nudged by hand and heard at once, kept
//! with A into `content/hand.toml` (and so held), let go with B. Every move has a sound and a light.
//! Its first row begins the story again from the dark: nudged on, then A.

use accord_draw::{Draw, hud};
use accord_plat::{Buttons, Input};
use accord_sound::{Control, Cue, Message, Palette};
use accord_world::Content;
use treaty_play::Source;

use crate::shell::Numbers;

/// What a frame of the bench did, for the program to act on.
pub enum Did {
    Nothing,
    /// A number changed for now (a preview) or for good (kept): here is the content to play from.
    Changed(Box<Content>),
    /// The first row, nudged on and kept: the story begins again from the dark.
    FromTheDark,
    /// The bench was closed: play from the kept content again.
    Closed,
}

#[derive(Default)]
pub struct Bench {
    pub open: bool,
    cursor: usize,
    held: u32,
    preview: Option<(String, f64)>,
    /// The first row nudged on.
    dark: bool,
}

/// The first row's words.
const DARK: &str = "from the dark: nudge on, then A begins again";

impl Bench {
    pub fn open(&mut self) {
        self.open = true;
        self.held = 0;
        self.preview = None;
        self.dark = false;
    }

    pub fn input(
        &mut self,
        input: &Input,
        content: &mut Content,
        palette: &Palette,
        day: sonido_theory::Note,
        now: u64,
        control: &mut Control,
    ) -> Did {
        let numbers = content.numbers();
        // the rows: the first begins again from the dark, then every number
        let rows = numbers.len() + 1;
        let cue = |control: &mut Control, c: Cue| {
            control.send(Message::Event(palette.cue(c, now, day, Source::Shell.id())));
        };
        if input.pressed.has(Buttons::BOTTOM) {
            self.open = false;
            cue(control, Cue::Back);
            return Did::Closed;
        }
        if input.pressed.has(Buttons::DPAD_UP) && self.cursor > 0 {
            self.cursor -= 1;
            self.preview = None;
            self.dark = false;
            cue(control, Cue::Move);
        }
        if input.pressed.has(Buttons::DPAD_DOWN) && self.cursor + 1 < rows {
            self.cursor += 1;
            self.preview = None;
            self.dark = false;
            cue(control, Cue::Move);
        }
        // L1 and L2 jump to the group before or after: the numbers of one table go together
        let group = |k: usize| match k {
            0 => String::new(),
            k => {
                let key = &numbers[k - 1].key;
                key.rsplit_once('.')
                    .map_or(key.as_str(), |g| g.0)
                    .to_string()
            }
        };
        if input.pressed.has(Buttons::L2) {
            let here = group(self.cursor);
            if let Some(k) = (self.cursor + 1..rows).find(|&k| group(k) != here) {
                self.cursor = k;
                self.preview = None;
                self.dark = false;
                cue(control, Cue::Move);
            }
        }
        if input.pressed.has(Buttons::L1) && self.cursor > 0 {
            let mut k = self.cursor - 1;
            let target = group(k);
            while k > 0 && group(k - 1) == target {
                k -= 1;
            }
            self.cursor = k;
            self.preview = None;
            self.dark = false;
            cue(control, Cue::Move);
        }
        self.cursor = self.cursor.min(rows - 1);
        if self.cursor == 0 {
            // the first row: either way flips it, and A with it on begins again
            let side =
                input.pressed.has(Buttons::DPAD_RIGHT) || input.pressed.has(Buttons::DPAD_LEFT);
            if side {
                self.dark = !self.dark;
                cue(control, if self.dark { Cue::Up } else { Cue::Down });
            }
            if input.pressed.has(Buttons::RIGHT) && self.dark {
                self.dark = false;
                self.open = false;
                cue(control, Cue::Confirm);
                return Did::FromTheDark;
            }
            return Did::Nothing;
        }
        let row = &numbers[self.cursor - 1];
        let side = if input.held.has(Buttons::DPAD_RIGHT) {
            1.0
        } else if input.held.has(Buttons::DPAD_LEFT) {
            -1.0
        } else {
            0.0
        };
        if side == 0.0 {
            self.held = 0;
        } else {
            self.held += 1;
        }
        let fire =
            self.held == 1 || (!row.boolean && self.held > 12 && self.held.is_multiple_of(3));
        if side != 0.0 && fire {
            let speed = if self.held > 60 {
                16.0
            } else if self.held > 30 {
                4.0
            } else {
                1.0
            };
            let now_value = self
                .preview
                .as_ref()
                .filter(|p| p.0 == row.key)
                .map_or(row.value, |p| p.1);
            let step = if row.integer {
                1.0
            } else {
                (now_value.abs() * 0.02).max(0.001)
            };
            let value = if row.boolean {
                // true or false: either way flips it
                1.0 - now_value.round().clamp(0.0, 1.0)
            } else {
                let v = now_value + side * step * speed;
                if row.integer { v.round() } else { v }
            };
            self.preview = Some((row.key.clone(), value));
            cue(control, if side > 0.0 { Cue::Up } else { Cue::Down });
            let mut trial = content.clone();
            if trial.set_by_hand(&row.key, value).is_ok() {
                return Did::Changed(Box::new(trial));
            }
        }
        if input.pressed.has(Buttons::RIGHT)
            && let Some((key, value)) = self.preview.take()
            && content.set_by_hand(&key, value).is_ok()
            && content.save_hand().is_ok()
        {
            cue(control, Cue::Confirm);
            return Did::Changed(Box::new(content.clone()));
        }
        Did::Nothing
    }

    pub fn draw(&self, d: &mut Draw, content: &Content) {
        let numbers = content.numbers();
        let first = hud::Row {
            key: DARK,
            value: f64::from(u8::from(self.dark)),
            by_hand: false,
            integer: false,
            boolean: true,
        };
        let rows: Vec<hud::Row<'_>> = std::iter::once(first)
            .chain(numbers.iter().map(|n| {
                let value = self
                    .preview
                    .as_ref()
                    .filter(|p| p.0 == n.key)
                    .map_or(n.value, |p| p.1);
                hud::Row {
                    key: &n.key,
                    value,
                    by_hand: n.by_hand,
                    integer: n.integer,
                    boolean: n.boolean,
                }
            }))
            .collect();
        hud::bench(d, &rows, self.cursor);
    }
}

/// The shell's numbers from content, or the old ones if the file is wrong.
pub fn numbers_or(content: &Content, old: Numbers) -> Numbers {
    Numbers::from_content(content).unwrap_or(old)
}
