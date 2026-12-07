//! The shell: the wheel of fifths, the chord held under it, the call and the hum. Step A1 of
//! "Treaty on Accord": the first touch of Sonido in Treaty's own shell. Its numbers are
//! `content/shell.toml`.

use accord_draw::{Draw, HUM, colour_of, hud};
use accord_plat::{Buttons, Input};
use accord_sound::{Control, Levels, Message, Palette};
use accord_world::Content;
use serde::Deserialize;
use sonido_theory::{Cell, Chord, Key, Note, Ring};

/// The sources the light follows.
pub const CHORD: u32 = 1;
pub const CALL: u32 = 2;
pub const HUM_SOURCE: u32 = 3;
pub const SHELL: u32 = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    day: DayFile,
    wheel: WheelFile,
    call: CallFile,
    light: LightFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DayFile {
    home: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WheelFile {
    radius: f64,
    under: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CallFile {
    ring_px: f64,
    ring_s: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LightFile {
    afterglow: f64,
}

/// The shell's numbers.
#[derive(Clone, Copy, Debug)]
pub struct Numbers {
    /// The day's note, from C.
    pub home: Note,
    /// The wheel's radius, in pixels.
    pub radius: f32,
    /// How lit the chord's relative is.
    pub under: f32,
    /// How far a call's ring grows, and over how long.
    pub ring_px: f32,
    pub ring_s: f32,
    /// How much of the last frame's light each frame keeps.
    pub afterglow: f32,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        let f: File = c.file("shell.toml")?;
        let home = Note::from_ratio(f.day.home[0], f.day.home[1])
            .ok_or_else(|| "shell.toml: day.home is not a ratio of 2, 3, 5 and 7".to_string())?;
        Ok(Numbers {
            home,
            radius: f.wheel.radius as f32,
            under: f.wheel.under as f32,
            ring_px: f.call.ring_px as f32,
            ring_s: f.call.ring_s.max(0.1) as f32,
            afterglow: f.light.afterglow.clamp(0.0, 0.98) as f32,
        })
    }
}

/// The wheel's cell as `hud` counts it: the majors 0 to 11, the minors 12 to 23.
pub fn hud_cell(cell: Cell) -> usize {
    match cell.ring {
        Ring::Major => usize::from(cell.at),
        Ring::Minor => 12 + usize::from(cell.at),
    }
}

/// The shell, as it is now.
pub struct Shell {
    pub numbers: Numbers,
    pub cell: Cell,
    pub humming: bool,
    rings: Vec<(u64, usize)>,
}

impl Shell {
    pub fn new(numbers: Numbers) -> Shell {
        Shell {
            numbers,
            cell: Cell::major(0),
            humming: false,
            rings: Vec::new(),
        }
    }

    /// The day's note.
    pub fn day(&self) -> Note {
        self.numbers.home
    }

    /// The chord under Hum. (The day is C's in A1; the day's own key comes with the world.)
    pub fn chord(&self) -> Chord {
        Key::C.chord_on(self.cell)
    }

    /// The chord as a message to the sound.
    pub fn chord_message(&self, palette: &Palette, at: u64) -> Message {
        palette
            .chord(at, Some(self.chord()), self.day(), CHORD)
            .into()
    }

    /// The hands, a frame at a time. `kernel` is true when R1 and R2 are read on the sound
    /// thread, which has already started their sounds; then only the light is the frame's.
    pub fn input(
        &mut self,
        input: &Input,
        now: u64,
        kernel: bool,
        palette: &Palette,
        control: &mut Control,
    ) {
        let before = self.cell;
        if input.pressed.has(Buttons::L1) {
            self.cell = self.cell.turned(-1);
        }
        if input.pressed.has(Buttons::L2) {
            self.cell = self.cell.turned(1);
        }
        if input.pressed.has(Buttons::DPAD_DOWN) && self.cell.ring == Ring::Major {
            self.cell = self.cell.relative();
        }
        if input.pressed.has(Buttons::DPAD_UP) && self.cell.ring == Ring::Minor {
            self.cell = self.cell.relative();
        }
        if self.cell != before {
            control.send(self.chord_message(palette, now));
        }
        if !kernel {
            if input.pressed.has(Buttons::R1) {
                control.send(
                    palette
                        .call(now, self.chord().root, self.day(), CALL)
                        .into(),
                );
                self.edge(Buttons::R1, true, now);
            }
            if input.pressed.has(Buttons::R2) {
                control.send(palette.hum(now, true, self.day(), HUM_SOURCE).into());
                self.edge(Buttons::R2, true, now);
            }
            if input.released.has(Buttons::R2) {
                control.send(palette.hum(now, false, self.day(), HUM_SOURCE).into());
                self.edge(Buttons::R2, false, now);
            }
        }
    }

    /// A press the sound has started, for the light.
    pub fn edge(&mut self, button: Buttons, down: bool, sample: u64) {
        if button == Buttons::R1 && down {
            self.rings.push((sample, hud_cell(self.cell)));
        }
        if button == Buttons::R2 {
            self.humming = down;
        }
    }

    /// The wheel, the call's rings and Hum's hum, in light.
    pub fn draw(&mut self, d: &mut Draw, now: u64, levels: &Levels) {
        let (w, h) = d.size();
        let centre = [w as f32 * 0.5, h as f32 * 0.5];
        let r = self.numbers.radius;
        let here = hud_cell(self.cell);
        let other = hud_cell(self.cell.relative());
        hud::wheel(d, centre, r, &[(here, 1.0), (other, self.numbers.under)]);
        let span = (self.numbers.ring_s * accord_world::RATE as f32) as u64;
        self.rings.retain(|&(at, _)| now.saturating_sub(at) < span);
        let call = levels.get(CALL).min(1.0);
        for &(at, cell) in &self.rings {
            let t = now.saturating_sub(at) as f32 / span as f32;
            let mut c = colour_of(hud::root_fifths(cell));
            c[3] = (0.25 + 2.5 * call).min(1.0) * (1.0 - t);
            let at_px = hud::cell_centre(centre, r, cell);
            d.ring(at_px, r * 0.15 + self.numbers.ring_px * t, 2.5, c);
        }
        let hum = levels.get(HUM_SOURCE);
        if self.humming || hum > 0.002 {
            let mut c = HUM;
            c[3] = (0.3 + 8.0 * hum).min(1.0);
            d.ring(centre, r * 0.2, 3.0, c);
            d.ring(centre, r * 0.2 + 4.0 + 40.0 * hum, 1.5, c);
        }
    }
}
