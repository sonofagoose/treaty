//! Hands as lines: scripted hands for headless runs, and takes of a person's play on the handheld
//! (`record.rs`), in one format and read by one reader. One line a thing, by the world's step (a
//! pause leaves no gap: the world takes no step while the songbook or the bench lies over it), `#`
//! for comments:
//!
//! ```text
//! 120 R1 down               a button pressed, named as accord-plat names it (R1, L2, up, start...)
//! 124 R1 up                 and let go
//! 300 R2 down at 240512     pressed, read by the sound thread at that sample of the world's time
//! 310 start held            held without a press the world took (it went to the bench), or
//! 340 start free            let go without one: what is held stays as it was, and nothing fires
//! 130 stick 0.85 -0.1234567  the left stick from this step on (x right, y down), exactly: the
//!                           shortest number that reads back as the same f32
//! 140 look -0.5 0           the right stick
//! 0 set body.toml:run.run_speed 12.5   a number, by its key on the bench, as the content had it
//! 900 mark                  L3 pressed: a moment asked to be looked at
//! 960 dark                  the bench began the story again from the dark
//! 0 kernel                  R1 and R2 were read by the sound thread: their presses are the stamped
//!                           lines, and the frame's own R1 and R2 only say what is held (the wheel,
//!                           the hum), as on the handheld
//! ```

use accord_plat::{Buttons, Input};

/// One thing a line says.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// A press or a let-go, with the sample the sound thread read it at, if it did.
    Edge {
        button: Buttons,
        down: bool,
        at: Option<u64>,
    },
    /// Held or let go without a press or a let-go the world took.
    Hold {
        button: Buttons,
        on: bool,
    },
    Stick([f32; 2]),
    Look([f32; 2]),
    Set(String, f64),
    Mark,
    Dark,
    Kernel,
}

/// The line that says `line` at `step`: the one way lines are written.
#[must_use]
pub fn write(step: u64, line: &Line) -> String {
    match line {
        Line::Edge { button, down, at } => {
            let way = if *down { "down" } else { "up" };
            match at {
                Some(at) => format!("{step} {} {way} at {at}", button.name()),
                None => format!("{step} {} {way}", button.name()),
            }
        }
        Line::Hold { button, on } => {
            format!(
                "{step} {} {}",
                button.name(),
                if *on { "held" } else { "free" }
            )
        }
        Line::Stick([x, y]) => format!("{step} stick {x} {y}"),
        Line::Look([x, y]) => format!("{step} look {x} {y}"),
        Line::Set(key, value) => format!("{step} set {key} {value}"),
        Line::Mark => format!("{step} mark"),
        Line::Dark => format!("{step} dark"),
        Line::Kernel => format!("{step} kernel"),
    }
}

/// What a step of a script asks for.
#[derive(Debug, Default)]
pub struct Due {
    /// The buttons and sticks, as a frame's input.
    pub input: Input,
    /// R1 and R2 as the sound thread read them: the button, down or up, and the sample.
    pub stamped: Vec<(Buttons, bool, u64)>,
    /// Numbers to set before the step.
    pub sets: Vec<(String, f64)>,
    pub marks: usize,
    /// The story begun again from the dark.
    pub dark: bool,
}

pub struct Script {
    lines: Vec<(u64, Line)>,
    kernel: bool,
    next: usize,
    held: Buttons,
    stick: [f32; 2],
    look: [f32; 2],
}

impl Script {
    pub fn load(path: &std::path::Path) -> Result<Script, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Script::parse(&text, &path.display().to_string())
    }

    /// Reads the lines of `text`; `name` says where they came from, for a line that does not read.
    pub fn parse(text: &str, name: &str) -> Result<Script, String> {
        let mut lines = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let bad = || format!("{name}:{}: does not read: {line}", i + 1);
            let parts: Vec<&str> = line.split_whitespace().collect();
            let step: u64 = parts.first().and_then(|p| p.parse().ok()).ok_or_else(bad)?;
            let number = |k: usize| parts.get(k).and_then(|p| p.parse::<f32>().ok());
            let said = match parts.get(1).copied() {
                Some(which @ ("stick" | "look")) if parts.len() == 4 => {
                    let xy = [number(2).ok_or_else(bad)?, number(3).ok_or_else(bad)?];
                    if which == "stick" {
                        Line::Stick(xy)
                    } else {
                        Line::Look(xy)
                    }
                }
                Some("set") if parts.len() == 4 => {
                    let value = parts[3].parse::<f64>().map_err(|_| bad())?;
                    Line::Set(parts[2].to_string(), value)
                }
                Some("mark") if parts.len() == 2 => Line::Mark,
                Some("dark") if parts.len() == 2 => Line::Dark,
                Some("kernel") if parts.len() == 2 => Line::Kernel,
                Some(b) if parts.len() == 3 || parts.len() == 5 => {
                    let button = Buttons::named(b).ok_or_else(bad)?;
                    match (parts[2], parts.len()) {
                        ("down" | "up", 3) => Line::Edge {
                            button,
                            down: parts[2] == "down",
                            at: None,
                        },
                        ("down" | "up", 5) if parts[3] == "at" => Line::Edge {
                            button,
                            down: parts[2] == "down",
                            at: Some(parts[4].parse().map_err(|_| bad())?),
                        },
                        ("held" | "free", 3) => Line::Hold {
                            button,
                            on: parts[2] == "held",
                        },
                        _ => return Err(bad()),
                    }
                }
                _ => return Err(bad()),
            };
            lines.push((step, said));
        }
        // in step order, each step's lines in the order they were written
        lines.sort_by_key(|l| l.0);
        let kernel = lines.iter().any(|l| l.1 == Line::Kernel);
        Ok(Script {
            lines,
            kernel,
            next: 0,
            held: Buttons::NONE,
            stick: [0.0; 2],
            look: [0.0; 2],
        })
    }

    pub fn empty() -> Script {
        Script {
            lines: Vec::new(),
            kernel: false,
            next: 0,
            held: Buttons::NONE,
            stick: [0.0; 2],
            look: [0.0; 2],
        }
    }

    /// Whether R1 and R2 were read by the sound thread, as on the handheld: a frame's own R1 and R2
    /// are then no presses, only what is held.
    #[must_use]
    pub fn kernel(&self) -> bool {
        self.kernel
    }

    /// The step of the last line, or none.
    #[must_use]
    pub fn last_step(&self) -> Option<u64> {
        self.lines.last().map(|l| l.0)
    }

    /// What the script asks for at `step`: every line up to it not yet taken.
    pub fn due(&mut self, step: u64) -> Due {
        let mut due = Due::default();
        let (mut pressed, mut released) = (Buttons::NONE, Buttons::NONE);
        while self.next < self.lines.len() && self.lines[self.next].0 <= step {
            match &self.lines[self.next].1 {
                Line::Edge {
                    button,
                    down,
                    at: Some(at),
                } => due.stamped.push((*button, *down, *at)),
                Line::Edge {
                    button,
                    down,
                    at: None,
                } => {
                    if *down {
                        self.held |= *button;
                        pressed |= *button;
                    } else {
                        self.held = self.held.without(*button);
                        released |= *button;
                    }
                }
                Line::Hold { button, on } => {
                    self.held = if *on {
                        self.held | *button
                    } else {
                        self.held.without(*button)
                    };
                }
                Line::Stick(xy) => self.stick = *xy,
                Line::Look(xy) => self.look = *xy,
                Line::Set(key, value) => due.sets.push((key.clone(), *value)),
                Line::Mark => due.marks += 1,
                Line::Dark => due.dark = true,
                Line::Kernel => {}
            }
            self.next += 1;
        }
        due.input = Input {
            held: self.held,
            pressed,
            released,
            left: self.stick,
            right: self.look,
            ..Input::default()
        };
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_written_reads_back_as_itself() {
        let said = [
            (0, Line::Set("body.toml:run_speed".to_string(), 12.5)),
            (
                3,
                Line::Edge {
                    button: Buttons::BOTTOM,
                    down: true,
                    at: None,
                },
            ),
            (
                4,
                Line::Edge {
                    button: Buttons::R2,
                    down: true,
                    at: Some(240_512),
                },
            ),
            (
                5,
                Line::Hold {
                    button: Buttons::START,
                    on: false,
                },
            ),
            (6, Line::Stick([0.85, -0.12])),
            (6, Line::Stick([0.703_431_84, -1.0e-7])),
            (7, Line::Look([-0.5, 0.0])),
            (8, Line::Mark),
            (8, Line::Kernel),
            (9, Line::Dark),
        ];
        let text: String = said.iter().map(|(s, l)| write(*s, l) + "\n").collect();
        let script = Script::parse(&text, "test").unwrap();
        assert_eq!(script.lines, said.to_vec());
    }

    #[test]
    fn a_step_takes_its_presses_once_and_holds_what_is_held() {
        let text = "2 bottom down\n2 stick 1.0 0.0\n4 bottom up\n5 R2 down at 4800\n6 right held\n";
        let mut s = Script::parse(text, "test").unwrap();
        assert_eq!(s.due(1).input.pressed, Buttons::NONE);
        let at2 = s.due(2);
        assert!(at2.input.pressed.has(Buttons::BOTTOM) && at2.input.held.has(Buttons::BOTTOM));
        assert_eq!(at2.input.left, [1.0, 0.0]);
        let at3 = s.due(3);
        assert!(!at3.input.pressed.has(Buttons::BOTTOM) && at3.input.held.has(Buttons::BOTTOM));
        assert_eq!(
            at3.input.left,
            [1.0, 0.0],
            "the stick stays where it was put"
        );
        assert!(s.due(4).input.released.has(Buttons::BOTTOM));
        assert_eq!(s.due(5).stamped, vec![(Buttons::R2, true, 4800)]);
        let at6 = s.due(6).input;
        assert!(at6.held.has(Buttons::RIGHT) && !at6.pressed.has(Buttons::RIGHT));
    }
}
