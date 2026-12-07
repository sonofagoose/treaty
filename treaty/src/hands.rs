//! Scripted hands for headless runs: lines of "step button down" and "step button up", with `#`
//! for comments. A button is named as accord-plat names it: R1, L2, up, down, start, right...

use accord_plat::{Buttons, Input};

pub struct Script {
    edges: Vec<(u64, Buttons, bool)>,
    held: Buttons,
    next: usize,
}

impl Script {
    pub fn load(path: &std::path::Path) -> Result<Script, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut edges = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            let bad = || format!("{}:{}: want \"step button down|up\"", path.display(), i + 1);
            if parts.len() != 3 {
                return Err(bad());
            }
            let step: u64 = parts[0].parse().map_err(|_| bad())?;
            let button = Buttons::named(parts[1]).ok_or_else(bad)?;
            let down = match parts[2] {
                "down" => true,
                "up" => false,
                _ => return Err(bad()),
            };
            edges.push((step, button, down));
        }
        edges.sort_by_key(|e| e.0);
        Ok(Script {
            edges,
            held: Buttons::NONE,
            next: 0,
        })
    }

    pub fn empty() -> Script {
        Script {
            edges: Vec::new(),
            held: Buttons::NONE,
            next: 0,
        }
    }

    /// The hands at this step.
    pub fn input(&mut self, step: u64) -> Input {
        let mut pressed = Buttons::NONE;
        let mut released = Buttons::NONE;
        while self.next < self.edges.len() && self.edges[self.next].0 <= step {
            let (_, b, down) = self.edges[self.next];
            if down {
                self.held |= b;
                pressed |= b;
            } else {
                self.held = self.held.without(b);
                released |= b;
            }
            self.next += 1;
        }
        Input {
            held: self.held,
            pressed,
            released,
            ..Input::default()
        }
    }
}
