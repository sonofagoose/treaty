//! A take: a person's hands as the world took them, by the world's step, in the scripted hands'
//! lines (`script.rs`), so that `--hands` plays it back headless with its frames and its sound.
//! Written on a thread of its own, so that no frame ever waits on the handheld's card; the thread
//! flushes once a second and at the end.
//!
//! What goes in: every press and let-go the world took, and what is held kept as the frame held it
//! (a press that went to the bench comes back as `held`, never as a press); the sticks whenever
//! they move, exactly as the world took them, so that a replay walks the very same path; R1 and R2
//! with the sample the sound thread read them at; every number of the content at the start and each
//! one changed since (the bench, a reload); and a mark for L3.

use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use accord_plat::{Buttons, Input};
use accord_world::Content;

use crate::script::{Line, write};

pub struct Recorder {
    to: Option<Sender<String>>,
    writer: Option<JoinHandle<()>>,
    /// What a reader of the take holds so far: what the next frame is written against.
    held: Buttons,
    stick: [f32; 2],
    look: [f32; 2],
    numbers: BTreeMap<String, f64>,
}

impl Recorder {
    /// A take into `path`, starting with `header` as comments.
    pub fn create(path: &Path, header: &[String]) -> Result<Recorder, String> {
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (to, from) = mpsc::channel::<String>();
        let writer = std::thread::Builder::new()
            .name("take".into())
            .spawn(move || {
                let mut out = BufWriter::new(file);
                loop {
                    match from.recv_timeout(Duration::from_secs(1)) {
                        Ok(line) => {
                            let _ = writeln!(out, "{line}");
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            let _ = out.flush();
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
                let _ = out.flush();
            })
            .map_err(|e| format!("the take's thread: {e}"))?;
        let r = Recorder {
            to: Some(to),
            writer: Some(writer),
            held: Buttons::NONE,
            stick: [0.0; 2],
            look: [0.0; 2],
            numbers: BTreeMap::new(),
        };
        for h in header {
            r.send(format!("# {h}"));
        }
        Ok(r)
    }

    fn send(&self, line: String) {
        if let Some(to) = &self.to {
            let _ = to.send(line);
        }
    }

    fn line(&self, step: u64, line: &Line) {
        self.send(write(step, line));
    }

    /// R1 and R2 are read by the sound thread, as on the handheld: their presses come stamped
    /// ([`Recorder::stamped`]), and the frames' own say only what is held. Played back, the take
    /// takes its presses the same way.
    pub fn kernel(&mut self) {
        self.line(0, &Line::Kernel);
    }

    /// A frame's hands that went to the world, taken at the world's step `step`: all of them, R1
    /// and R2 too, which say what is held (the wheel, the hum) when their presses come stamped.
    pub fn input(&mut self, step: u64, input: &Input) {
        for i in 0..16 {
            let button = Buttons(1 << i);
            let (pressed, released) = (input.pressed.has(button), input.released.has(button));
            let now = input.held.has(button);
            let edge = |down| Line::Edge {
                button,
                down,
                at: None,
            };
            // a press and a let-go in one frame: in the order that leaves it held as it is now
            let edges: &[bool] = match (pressed, released) {
                (true, true) if now => &[false, true],
                (true, true) => &[true, false],
                (true, false) => &[true],
                (false, true) => &[false],
                (false, false) => &[],
            };
            for &down in edges {
                self.line(step, &edge(down));
            }
            let read = if let Some(&last) = edges.last() {
                last
            } else {
                self.held.has(button)
            };
            if read != now {
                self.line(step, &Line::Hold { button, on: now });
            }
            self.held = if now {
                self.held | button
            } else {
                self.held.without(button)
            };
        }
        // every change, however small: a stick rounded or held still drifts a replay off his path
        let moved = |a: [f32; 2], b: [f32; 2]| a != b;
        if moved(input.left, self.stick) {
            self.stick = input.left;
            self.line(step, &Line::Stick(input.left));
        }
        if moved(input.right, self.look) {
            self.look = input.right;
            self.line(step, &Line::Look(input.right));
        }
    }

    /// R1 or R2 as the sound thread read it, at `at` in the world's samples.
    pub fn stamped(&mut self, step: u64, button: Buttons, down: bool, at: u64) {
        self.line(
            step,
            &Line::Edge {
                button,
                down,
                at: Some(at),
            },
        );
    }

    /// Every number of `content` the take does not have yet, or has at another value.
    pub fn content(&mut self, step: u64, content: &Content) {
        for n in content.numbers() {
            if self.numbers.get(&n.key) != Some(&n.value) {
                self.line(step, &Line::Set(n.key.clone(), n.value));
                self.numbers.insert(n.key, n.value);
            }
        }
    }

    /// L3: a moment asked to be looked at.
    pub fn mark(&mut self, step: u64) {
        self.line(step, &Line::Mark);
    }

    /// The bench began the story again from the dark.
    pub fn dark(&mut self, step: u64) {
        self.line(step, &Line::Dark);
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        // the thread writes what is left and ends once nothing more can come
        self.to = None;
        if let Some(w) = self.writer.take() {
            let _ = w.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::Script;

    #[test]
    fn a_take_plays_back_as_the_frames_held_it() {
        let dir = std::env::temp_dir().join(format!("treaty-take-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("take.txt");
        let frames = [
            Input {
                held: Buttons::BOTTOM,
                pressed: Buttons::BOTTOM,
                left: [0.7, -0.3],
                ..Input::default()
            },
            // held on, and the right face held without a press the world took
            Input {
                held: Buttons::BOTTOM | Buttons::RIGHT,
                left: [0.7, -0.3],
                ..Input::default()
            },
            // a tap of the top face within one frame, and the bottom let go
            Input {
                held: Buttons::RIGHT,
                pressed: Buttons::TOP,
                released: Buttons::TOP | Buttons::BOTTOM,
                right: [-0.25, 0.5],
                ..Input::default()
            },
        ];
        {
            let mut r = Recorder::create(&path, &["a test".to_string()]).unwrap();
            for (step, f) in frames.iter().enumerate() {
                r.input(step as u64, f);
            }
            r.stamped(2, Buttons::R2, true, 1600);
            r.mark(2);
        }
        let mut s = Script::load(&path).unwrap();
        for (step, f) in frames.iter().enumerate() {
            let due = s.due(step as u64);
            assert_eq!(due.input.held, f.held, "held at {step}");
            assert_eq!(due.input.pressed, f.pressed, "pressed at {step}");
            assert_eq!(due.input.released, f.released, "let go at {step}");
            assert_eq!(due.input.left, f.left);
            assert_eq!(due.input.right, f.right);
            if step == 2 {
                assert_eq!(due.stamped, vec![(Buttons::R2, true, 1600)]);
                assert_eq!(due.marks, 1);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_take_made_as_the_handheld_makes_it_plays_back_to_the_very_same_places() {
        use crate::app::{Game, Log};
        let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let dir = std::env::temp_dir().join(format!("treaty-path-take-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("take.txt");
        let start = || {
            Game::start(content.clone(), false, false, Log(None))
                .map_err(|e| e.1)
                .unwrap()
        };
        let place = |g: &Game| {
            g.opening
                .as_deref()
                .map(|o| [o.hum.body.x, o.hum.body.y, o.hum.body.z])
        };
        // live, as on the handheld: its frames at 59.73 a second against the world's 60, so now
        // and then a frame takes no step, or two; both sticks wander, never quite still
        let (mut live, _voice) = start();
        live.record = Some(Recorder::create(&path, &[]).unwrap());
        let mut places = BTreeMap::new();
        let frame = f64::from(accord_world::RATE) / 59.73;
        for f in 0..1500u64 {
            let w = f as f32 * 0.05;
            let input = Input {
                left: [0.55 + 0.013 * w.sin(), -0.75 + 0.0011 * (3.1 * w).cos()],
                right: [0.3 * (0.7 * w).sin(), 0.0],
                ..Input::default()
            };
            live.frame(&input, (f as f64 * frame) as u64, false);
            if let Some(p) = place(&live) {
                places.insert(live.step, p);
            }
        }
        live.record = None;
        // played back as --hands plays it: a step a frame
        let (mut back, _voice) = start();
        let mut s = Script::load(&path).unwrap();
        let step = u64::from(accord_world::STEP);
        let mut checked = 0;
        for f in 0..1400u64 {
            let due = s.due(f);
            back.frame(&due.input, f * step, s.kernel());
            if let (Some(p), Some(want)) = (place(&back), places.get(&back.step)) {
                assert_eq!(p, *want, "parted at step {}", back.step);
                checked += 1;
            }
        }
        assert!(checked > 1300, "{checked}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The hands the world takes, frame by frame: what is held (the wheel on R1, the hum on R2).
    fn held(g: &crate::app::Game) -> (bool, bool) {
        (g.pending.wheel, g.pending.hum_held)
    }

    #[test]
    fn a_take_made_with_the_kernel_plays_back_the_held_wheel_and_hum() {
        use crate::app::{Game, Log};
        let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let dir = std::env::temp_dir().join(format!("treaty-kernel-take-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("take.txt");
        let start = || {
            Game::start(content.clone(), false, false, Log(None))
                .map_err(|e| e.1)
                .unwrap()
        };
        let step = u64::from(accord_world::STEP);
        // the handheld: the sound thread stamps R1's and R2's presses, and the frames hold them as
        // the pad does, R1 from frame 10 to 40 (the wheel) and R2 from 20 to 50 (the hum)
        let (mut live, _voice) = start();
        let mut r = Recorder::create(&path, &[]).unwrap();
        r.kernel();
        live.record = Some(r);
        let mut seen = Vec::new();
        for f in 0..60u64 {
            let mut input = Input::default();
            for (b, from, to) in [(Buttons::R1, 10, 40), (Buttons::R2, 20, 50)] {
                if f == from {
                    live.kernel_edge(b, true, f * step + 300);
                    input.pressed |= b;
                }
                if f == to {
                    live.kernel_edge(b, false, f * step + 300);
                    input.released |= b;
                }
                if (from..to).contains(&f) {
                    input.held |= b;
                }
            }
            live.frame(&input, f * step, true);
            seen.push(held(&live));
        }
        live.record = None;
        // played back from the take alone
        let (mut back, _voice) = start();
        let mut s = Script::load(&path).unwrap();
        assert!(s.kernel());
        let mut again = Vec::new();
        for f in 0..60u64 {
            let due = s.due(f);
            for (b, down, at) in due.stamped {
                back.kernel_edge(b, down, at);
            }
            back.frame(&due.input, f * step, s.kernel());
            again.push(held(&back));
        }
        assert_eq!(seen, again, "the take holds what the handheld held");
        assert_eq!(
            seen.iter().filter(|h| h.0).count(),
            30,
            "R1 held: the wheel"
        );
        assert_eq!(seen.iter().filter(|h| h.1).count(), 30, "R2 held: the hum");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
