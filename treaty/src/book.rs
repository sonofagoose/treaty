//! The songbook, on Start: the world waits while it is open (Gameguy's songbook, carried; and
//! archive/design/the-depths.md, "Endless composition"). A page for each thing Hum can do, drawn in lines
//! of light without words: the moment it belongs to, drawn small, and the handheld by its layout
//! with the control's place lit in the rhythm the thing wants. A page is drawn whole once Hum has
//! done its thing and half drawn before; the book opens on the page the moment asks for. After
//! them, a page for the day's song: its eight bars on a line, in their chords' colours. Hold the
//! top face and one plain line names the page; on the song, the chords' letters stand above the
//! line and their numbers below. The cross turns the pages; the bottom face or Start closes it.

use accord_draw::hud::{self, Control};
use accord_draw::{DRIP, Draw, HUM, colour_of};
use accord_plat::{Buttons, Input};
use accord_world::book::{self, PAGES, Page};
use accord_world::opening::Opening;
use sonido_theory::{Cell, Key, Ring};

const RATE: f32 = 48_000.0;

/// A leaf of the book: a thing Hum can do, or the day's song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Hands(Page),
    Song,
}

/// What a frame of the book did, for a sound.
pub enum Turned {
    Nothing,
    Page,
    Closed,
}

#[derive(Default)]
pub struct Book {
    pub open: bool,
    at: usize,
    /// When it opened, in seconds of the program's own clock, for the pages' motion.
    opened: f64,
}

/// A page that is a moment rather than a thing always to hand: in the book once met.
fn moment(p: Page) -> bool {
    matches!(
        p,
        Page::Stroke | Page::Third | Page::Pool | Page::Well | Page::Cave
    )
}

/// The leaves the book holds now, in order.
#[must_use]
pub fn leaves(o: &Opening) -> Vec<Leaf> {
    let needed = book::needed(o);
    let mut out: Vec<Leaf> = PAGES
        .iter()
        .copied()
        .filter(|&p| !moment(p) || book::learned(o, p) || needed == Some(p))
        .map(Leaf::Hands)
        .collect();
    if o.song_from > 0 {
        out.push(Leaf::Song);
    }
    out
}

impl Book {
    /// Opens on the page the moment asks for, or else the last thing done.
    pub fn open(&mut self, o: &Opening, now_s: f64) {
        self.open = true;
        self.opened = now_s;
        let leaves = leaves(o);
        let want = book::needed(o).map(Leaf::Hands);
        self.at = want
            .and_then(|w| leaves.iter().position(|&l| l == w))
            .or_else(|| {
                leaves
                    .iter()
                    .rposition(|l| matches!(l, Leaf::Hands(p) if book::learned(o, *p)))
            })
            .unwrap_or(0);
    }

    /// The hands while the book is open: the cross turns the pages, the bottom face closes it.
    pub fn input(&mut self, input: &Input, o: &Opening, now_s: f64) -> Turned {
        let n = leaves(o).len();
        if input.pressed.has(Buttons::BOTTOM) {
            self.open = false;
            return Turned::Closed;
        }
        let before = self.at;
        if input.pressed.has(Buttons::DPAD_RIGHT) && self.at + 1 < n {
            self.at += 1;
        }
        if input.pressed.has(Buttons::DPAD_LEFT) && self.at > 0 {
            self.at -= 1;
        }
        if self.at != before {
            self.opened = now_s;
            return Turned::Page;
        }
        Turned::Nothing
    }

    /// The open page, over the world drawn dim; `names` while the top face is held.
    pub fn draw(&self, d: &mut Draw, o: &Opening, now_s: f64, names: bool) {
        let leaves = leaves(o);
        let at = self.at.min(leaves.len().saturating_sub(1));
        let t = (now_s - self.opened).max(0.0) as f32;
        leaf(d, o, leaves[at], t, names, None);
        // where this page is in the book: a small ring for each, this one bright
        let s = Sheet::of(d);
        let n = leaves.len() as f32;
        for k in 0..leaves.len() {
            let x = 320.0 + (k as f32 - (n - 1.0) * 0.5) * 16.0;
            let here = k == at;
            d.ring(
                s.at(x, 452.0),
                s.k * if here { 4.0 } else { 2.5 },
                s.k * 1.4,
                with(HUM, if here { 0.9 } else { 0.3 }),
            );
        }
    }
}

/// Draws one leaf, `t` seconds after it was turned to: whole if Hum has done its thing, half drawn
/// if not, unless `whole` says.
pub fn leaf(d: &mut Draw, o: &Opening, l: Leaf, t: f32, names: bool, whole: Option<f32>) {
    let s = Sheet::of(d);
    // the page's own edge
    let edge = with(HUM, 0.18);
    for (a, b) in [
        ((26.0, 26.0), (614.0, 26.0)),
        ((26.0, 440.0), (614.0, 440.0)),
        ((26.0, 26.0), (26.0, 440.0)),
        ((614.0, 26.0), (614.0, 440.0)),
    ] {
        d.line(s.at(a.0, a.1), s.at(b.0, b.1), s.k * 1.2, edge);
    }
    let beat_s = o.beat as f32 / RATE;
    match l {
        Leaf::Hands(p) => {
            let whole = whole.unwrap_or(if book::learned(o, p) { 1.0 } else { 0.55 });
            page(d, &s, o, p, t, beat_s, whole);
            if names {
                s.name(d, p.name());
            }
        }
        Leaf::Song => song(d, &s, o, t, beat_s, names),
    }
}

/// The page laid out on a 640 by 480 sheet, scaled to the screen.
struct Sheet {
    k: f32,
    ox: f32,
    oy: f32,
}

impl Sheet {
    fn of(d: &Draw) -> Sheet {
        let (w, h) = d.size();
        let (w, h) = (w as f32, h as f32);
        let k = (w / 640.0).min(h / 480.0);
        Sheet {
            k,
            ox: (w - 640.0 * k) * 0.5,
            oy: (h - 480.0 * k) * 0.5,
        }
    }

    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [self.ox + x * self.k, self.oy + y * self.k]
    }

    fn line(&self, d: &mut Draw, a: [f32; 2], b: [f32; 2], wide: f32, c: [f32; 4]) {
        d.line(self.at(a[0], a[1]), self.at(b[0], b[1]), wide * self.k, c);
    }

    fn ring(&self, d: &mut Draw, c: [f32; 2], r: f32, wide: f32, colour: [f32; 4]) {
        d.ring(self.at(c[0], c[1]), r * self.k, wide * self.k, colour);
    }

    /// The handheld on the right of the page.
    fn hands(&self, d: &mut Draw, lit: &[Control], glow: f32, drawn: f32) {
        hud::handheld(d, self.at(430.0, 120.0), 1.8 * self.k, lit, glow, drawn);
    }

    /// One plain line naming what the page is, under the scene.
    fn name(&self, d: &mut Draw, text: &str) {
        let size = 11.0 * self.k;
        let w = Draw::text_width(size, text);
        d.text(
            [self.ox + 320.0 * self.k - w * 0.5, self.oy + 408.0 * self.k],
            size,
            HUM,
            text,
        );
    }
}

fn with(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a.clamp(0.0, 1.0)]
}

/// Whether a control held to a phrase is down at `t`: from beat `from` to beat `to` of a phrase
/// `beats` long.
fn held(beats: f32, from: f32, to: f32, beat_s: f32, t: f32) -> f32 {
    let at = (t % (beats * beat_s)) / beat_s;
    if at >= from && at < to { 1.0 } else { 0.0 }
}

/// Where in its phrase `t` is, 0 to 1.
fn through(beats: f32, beat_s: f32, t: f32) -> f32 {
    (t % (beats * beat_s)) / (beats * beat_s)
}

/// The beats of a phrase across the foot of the scene, each flashing as it passes, and a mark for
/// now.
fn ticks(d: &mut Draw, s: &Sheet, beats: f32, beat_s: f32, t: f32, drawn: f32) {
    let (x, y, wide) = (70.0, 350.0, 260.0);
    let at = (t % (beats * beat_s)) / beat_s;
    for k in 0..=(beats as usize) {
        let kx = x + wide * k as f32 / beats;
        let flash = (1.0 - (at - k as f32).abs() * 4.0).clamp(0.0, 1.0);
        s.ring(
            d,
            [kx, y],
            3.0 + 3.0 * flash,
            2.0,
            with(DRIP, (0.35 + 0.65 * flash) * drawn),
        );
    }
    let nx = x + wide * at / beats;
    s.line(
        d,
        [nx, y - 10.0],
        [nx, y + 10.0],
        1.6,
        with(HUM, 0.6 * drawn),
    );
}

/// Hum, small: feet, middle and head, and a tick for where he faces.
fn hum(d: &mut Draw, s: &Sheet, at: [f32; 2], r: f32, glow: f32, drawn: f32) {
    let c = with(HUM, (0.6 + 0.4 * glow) * drawn);
    s.ring(d, at, r, 2.2, c);
    s.ring(d, [at[0], at[1] - r * 1.7], r * 0.6, 2.0, c);
}

/// Drip, small, on or beside Hum.
fn drip(d: &mut Draw, s: &Sheet, at: [f32; 2], glow: f32, drawn: f32) {
    let c = with(DRIP, (0.5 + 0.5 * glow) * drawn);
    s.ring(d, at, 5.0, 2.2, c);
    s.line(d, [at[0], at[1] - 5.0], [at[0], at[1] - 11.0], 1.8, c);
}

/// An aster, small: its stalk and head in its note's colour, bright when awake.
fn aster(d: &mut Draw, s: &Sheet, foot: [f32; 2], tall: f32, fifths: i32, light: f32, drawn: f32) {
    let c = with(colour_of(fifths), light * drawn);
    let top = [foot[0], foot[1] - tall];
    s.line(d, foot, top, 2.0, c);
    for k in 0..6 {
        let a = k as f32 / 6.0 * std::f32::consts::TAU;
        s.line(
            d,
            top,
            [top[0] + 9.0 * a.cos(), top[1] + 4.0 * a.sin() - 3.0],
            1.6,
            c,
        );
    }
}

/// The pipe's ladder beside the spigot: a mark for each rung, lit as far as Hum has climbed it, the
/// next one breathing.
fn ladder(d: &mut Draw, s: &Sheet, o: &Opening, at: [f32; 2], t: f32, drawn: f32) {
    let rungs = o.spigot.n.ladder.len();
    for k in 0..rungs {
        let y = at[1] - k as f32 * 22.0;
        let done = k < o.spigot.rung || o.spigot.flowing;
        let next = k == o.spigot.rung && !o.spigot.flowing;
        let light = if done {
            0.95
        } else if next {
            0.35 + 0.3 * (t * 4.0).sin().abs()
        } else {
            0.15
        };
        s.line(
            d,
            [at[0] - 9.0, y],
            [at[0] + 9.0, y],
            if done { 3.0 } else { 2.0 },
            with(colour_of(0), light * drawn),
        );
    }
}

/// The spigot, small: its post, its spout, and the handle's wheel `lift` up.
fn spigot(d: &mut Draw, s: &Sheet, foot: [f32; 2], lift: f32, light: f32, drawn: f32) {
    let c = with(colour_of(0), light * drawn);
    let (x, y) = (foot[0], foot[1]);
    s.line(d, [x - 10.0, y], [x - 10.0, y - 70.0], 2.0, c);
    s.line(d, [x + 10.0, y], [x + 10.0, y - 70.0], 2.0, c);
    s.line(d, [x - 10.0, y - 70.0], [x + 10.0, y - 70.0], 2.0, c);
    s.line(d, [x + 10.0, y - 55.0], [x + 34.0, y - 55.0], 2.0, c);
    s.line(d, [x + 34.0, y - 55.0], [x + 34.0, y - 42.0], 2.0, c);
    let wheel_y = y - 80.0 - 18.0 * lift;
    s.line(d, [x, y - 70.0], [x, wheel_y], 1.6, c);
    s.line(d, [x - 16.0, wheel_y], [x + 16.0, wheel_y], 2.4, c);
}

fn page(d: &mut Draw, s: &Sheet, o: &Opening, p: Page, t: f32, beat_s: f32, drawn: f32) {
    match p {
        Page::Walk => {
            // the left stick walks Hum up to the spigot, where the drops fall; the right stick
            // turns the view round him
            let along = (t % 3.0) / 3.0;
            let at = [190.0, 340.0 - along * 150.0];
            s.line(
                d,
                [190.0, 344.0],
                [190.0, at[1] + 4.0],
                1.4,
                with(HUM, 0.35 * drawn),
            );
            spigot(d, s, [190.0, 170.0], 0.0, 0.5, drawn);
            let fall = (t / beat_s) % 1.0;
            s.line(
                d,
                [224.0, 128.0 + 30.0 * fall * fall],
                [224.0, 132.0 + 30.0 * fall * fall],
                2.0,
                with(DRIP, drawn),
            );
            hum(d, s, at, 10.0, 0.3, drawn);
            let turn = t * 0.8;
            for k in 0..3 {
                let a = turn + k as f32 * 2.1;
                s.line(
                    d,
                    [190.0 + 70.0 * a.cos(), 140.0 + 22.0 * a.sin()],
                    [
                        190.0 + 70.0 * (a + 0.6).cos(),
                        140.0 + 22.0 * (a + 0.6).sin(),
                    ],
                    1.6,
                    with(DRIP, 0.5 * drawn),
                );
            }
            s.hands(
                d,
                &[Control::LeftStick, Control::RightStick],
                0.6 + 0.4 * (t * 3.0).sin(),
                drawn,
            );
        }
        Page::Call => {
            // R1 on each beat of a bar: a ring runs out from Hum, and far off an aster answers as
            // the ring reaches it
            let g = held(1.0, 0.0, 0.3, beat_s, t);
            let age = through(1.0, beat_s, t);
            let me = [100.0, 280.0];
            hum(d, s, me, 10.0, g, drawn);
            drip(d, s, [me[0], me[1] - 32.0], g, drawn);
            s.ring(
                d,
                me,
                12.0 + age * 190.0,
                2.0,
                with(HUM, (1.0 - age) * 0.8 * drawn),
            );
            // the aster stands 160 from Hum: it flashes as the ring reaches it, and fades
            let past = age * 190.0 - 160.0;
            let flash = if past > 0.0 {
                (1.0 - past / 30.0).max(0.0)
            } else {
                0.0
            };
            aster(d, s, [260.0, 200.0], 80.0, 0, 0.3 + 0.7 * flash, drawn);
            ticks(d, s, 4.0, beat_s, t, drawn);
            s.hands(d, &[Control::R1], g, drawn);
        }
        Page::Hum => {
            // R2 in on Drip's beat: he sings with Hum at once, and the shape of the fifth they
            // sing blooms between them; in off the beat, Hum hums alone and Drip keeps his beat
            let at = (t % (4.0 * beat_s)) / beat_s;
            let joined = at >= 1.0;
            let bloom = ((at - 1.0) * 2.0).clamp(0.0, 1.0);
            hum(
                d,
                s,
                [110.0, 250.0],
                12.0 + if joined { 3.0 } else { 0.0 },
                if joined { 1.0 } else { 0.4 },
                drawn,
            );
            drip(d, s, [230.0, 250.0], if joined { 1.0 } else { 0.4 }, drawn);
            let (cx, cy) = (170.0, 250.0);
            let n = 60;
            let shown = (n as f32 * bloom) as usize;
            for k in 0..shown {
                let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
                let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
                s.line(
                    d,
                    [
                        cx + 30.0 * (3.0 * a0 + t * 0.5).sin(),
                        cy + 24.0 * (2.0 * a0).sin(),
                    ],
                    [
                        cx + 30.0 * (3.0 * a1 + t * 0.5).sin(),
                        cy + 24.0 * (2.0 * a1).sin(),
                    ],
                    1.8,
                    with(DRIP, 0.85 * drawn),
                );
            }
            if (1.0..2.0).contains(&at) {
                let u = at - 1.0;
                s.ring(
                    d,
                    [cx, cy],
                    30.0 + 90.0 * u,
                    2.0,
                    with(colour_of(0), (1.0 - u) * drawn),
                );
            }
            ticks(d, s, 4.0, beat_s, t, drawn);
            // R2 goes down on the beat and is held
            s.hands(
                d,
                &[Control::R2],
                if joined {
                    1.0
                } else {
                    (-(at % 1.0) * 5.0).exp() * 0.5
                },
                drawn,
            );
        }
        Page::Chords => {
            // L1 the lift (F), L2 the lean (G), back home between: the asters of the chord wake,
            // and Hum's body leaps on the lift and runs on the lean
            let k = ((t / (2.0 * beat_s)) as usize) % 4;
            let (lit, root, ctl): (&[i32], i32, Option<Control>) = match k {
                1 => (&[11, 3, 0], 11, Some(Control::L1)),
                3 => (&[1, 5, 2], 1, Some(Control::L2)),
                _ => (&[0, 4, 1], 0, None),
            };
            for (i, f) in [0, 4, 1, 11, 3, 5, 2].iter().enumerate() {
                let x = 70.0 + i as f32 * 40.0;
                let awake = lit.contains(f);
                aster(
                    d,
                    s,
                    [x, 230.0],
                    70.0 + 10.0 * (i % 2) as f32,
                    *f,
                    if awake { 1.0 } else { 0.18 },
                    drawn,
                );
            }
            let u = (t % (2.0 * beat_s)) / (2.0 * beat_s);
            let lift = if root == 11 {
                40.0 * (std::f32::consts::PI * u).sin()
            } else {
                0.0
            };
            let run = if root == 1 { 60.0 * u } else { 0.0 };
            hum(d, s, [170.0 + run, 300.0 - lift], 10.0, 0.5, drawn);
            let first = u < 0.25;
            let lit: Vec<Control> = ctl.filter(|_| first).into_iter().collect();
            s.hands(d, &lit, 1.0, drawn);
        }
        Page::Stroke => {
            // near the spigot, L1 lifts the handle and the spout drips on the beat; L2 on a drop
            // brings it home: in time, the pipe sounds and climbs
            let at = (t % (2.0 * beat_s)) / beat_s;
            let lift_on = at < 1.0;
            let lift = if lift_on {
                (at * 3.0).min(1.0)
            } else {
                1.0 - ((at - 1.0) * 4.0).min(1.0)
            };
            spigot(d, s, [200.0, 310.0], lift, 0.8, drawn);
            if lift_on {
                let fall = at * at;
                s.line(
                    d,
                    [234.0, 268.0 + 40.0 * fall],
                    [234.0, 272.0 + 40.0 * fall],
                    2.2,
                    with(DRIP, drawn),
                );
            } else if at < 1.5 {
                let u = (at - 1.0) * 2.0;
                s.ring(
                    d,
                    [234.0, 312.0],
                    4.0 + 18.0 * u,
                    1.6,
                    with(DRIP, (1.0 - u) * drawn),
                );
            }
            ladder(d, s, o, [290.0, 300.0], t, drawn);
            hum(d, s, [120.0, 310.0], 10.0, 0.4, drawn);
            if !lift_on {
                let ring = (at - 1.0).min(1.0);
                s.ring(
                    d,
                    [200.0, 240.0],
                    10.0 + 60.0 * ring,
                    1.8,
                    with(colour_of(0), (1.0 - ring) * drawn),
                );
            }
            ticks(d, s, 2.0, beat_s, t, drawn);
            let near_beat = (at % 1.0) < 0.3;
            let lit: &[Control] = if near_beat {
                if lift_on {
                    &[Control::L1]
                } else {
                    &[Control::L2]
                }
            } else {
                &[]
            };
            s.hands(d, lit, 1.0, drawn);
        }
        Page::Third => {
            // the last stroke: lean (L2) and the spout drips; come in humming on a drop (R2) and
            // Drip sings with Hum; come home (L1): the pipe sounds the third between them, the
            // water comes
            let at = (t % (4.0 * beat_s)) / beat_s;
            let leaning = (0.3..3.0).contains(&at);
            let joined = (1.0..4.0).contains(&at);
            let home = at >= 3.0;
            spigot(
                d,
                s,
                [200.0, 310.0],
                0.0,
                if leaning { 1.0 } else { 0.8 },
                drawn,
            );
            ladder(d, s, o, [290.0, 300.0], t, drawn);
            hum(
                d,
                s,
                [120.0, 310.0],
                10.0 + if joined { 3.0 } else { 0.0 },
                if joined { 1.0 } else { 0.3 },
                drawn,
            );
            drip(d, s, [120.0, 268.0], if joined { 1.0 } else { 0.3 }, drawn);
            if leaning {
                let fall = (at % 1.0) * (at % 1.0);
                s.line(
                    d,
                    [234.0, 268.0 + 40.0 * fall],
                    [234.0, 272.0 + 40.0 * fall],
                    2.2,
                    with(DRIP, drawn),
                );
            }
            if home {
                let w = ((at - 3.0) / 0.8).min(1.0);
                for k in 0..4 {
                    let x = 234.0 + k as f32 * 12.0;
                    s.line(
                        d,
                        [x, 270.0 + 40.0 * w],
                        [x + 4.0, 280.0 + 40.0 * w],
                        2.0,
                        with(DRIP, (1.0 - w) * drawn),
                    );
                }
            }
            ticks(d, s, 4.0, beat_s, t, drawn);
            let mut lit = Vec::new();
            if (0.3..0.6).contains(&at) {
                lit.push(Control::L2);
            }
            if joined {
                lit.push(Control::R2);
            }
            if (3.0..3.3).contains(&at) {
                lit.push(Control::L1);
            }
            s.hands(d, &lit, 1.0, drawn);
        }
        Page::Jump => {
            // the bottom face: up, and down again
            let u = through(4.0, beat_s, t);
            let up = 110.0 * (std::f32::consts::PI * (u * 1.6).min(1.0)).sin();
            s.line(
                d,
                [60.0, 312.0],
                [320.0, 312.0],
                1.4,
                with(HUM, 0.3 * drawn),
            );
            hum(d, s, [80.0 + u * 220.0, 300.0 - up], 10.0, 0.5, drawn);
            s.hands(d, &[Control::Bottom], held(4.0, 0.0, 0.3, beat_s, t), drawn);
        }
        Page::Run => {
            // the right face held while the left stick walks: faster
            let u = (t % 2.0) / 2.0;
            let x = 60.0 + u * 250.0;
            hum(d, s, [x, 280.0], 10.0, 0.5, drawn);
            for k in 0..4 {
                let back = (k + 1) as f32 * 14.0;
                s.line(
                    d,
                    [x - back - 8.0, 278.0 + k as f32 * 3.0],
                    [x - back + 4.0, 278.0 + k as f32 * 3.0],
                    1.4,
                    with(HUM, 0.5 * drawn),
                );
            }
            s.hands(d, &[Control::Right, Control::LeftStick], 1.0, drawn);
        }
        Page::Under => {
            // down on the cross: the chord under home, its colours one step under; up: back
            let under = held(4.0, 0.0, 2.0, beat_s, t) > 0.0;
            let lit: &[i32] = if under { &[3, 0, 4] } else { &[0, 4, 1] };
            for (i, f) in [3, 0, 4, 1].iter().enumerate() {
                let x = 90.0 + i as f32 * 55.0;
                aster(
                    d,
                    s,
                    [x, 250.0 + if under { 20.0 } else { 0.0 }],
                    80.0,
                    *f,
                    if lit.contains(f) { 1.0 } else { 0.18 },
                    drawn,
                );
            }
            hum(d, s, [190.0, 320.0], 10.0, 0.5, drawn);
            let at = (t % (4.0 * beat_s)) / beat_s;
            let ctl: &[Control] = if at < 0.3 {
                &[Control::Down]
            } else if (2.0..2.3).contains(&at) {
                &[Control::Up]
            } else {
                &[]
            };
            s.hands(d, ctl, 1.0, drawn);
        }
        Page::Wheel => {
            // R1 held: the whole wheel; the right stick points at a chord; let go there
            let u = (t % 4.0) / 4.0;
            let (cx, cy) = (190.0, 230.0);
            let open = (u * 3.0).min(1.0);
            s.ring(d, [cx, cy], 110.0 * open, 1.6, with(HUM, 0.5 * drawn));
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                let pointed = k == 1 && u > 0.45;
                let c = colour_of(k as i32);
                s.line(
                    d,
                    [cx + 40.0 * a.sin() * open, cy - 40.0 * a.cos() * open],
                    [cx + 110.0 * a.sin() * open, cy - 110.0 * a.cos() * open],
                    if pointed { 3.5 } else { 1.2 },
                    with(c, if pointed { 0.95 } else { 0.35 } * drawn),
                );
            }
            hum(d, s, [cx, cy], 10.0, 0.5, drawn);
            let holding = u < 0.8;
            let ctl: &[Control] = if u > 0.45 && holding {
                &[Control::R1, Control::RightStick]
            } else if holding {
                &[Control::R1]
            } else {
                &[]
            };
            s.hands(d, ctl, 1.0, drawn);
        }
        Page::Pool => {
            // once the water runs: walk into the pool, and lie down in it
            let u = (t % 5.0) / 5.0;
            s.ring(d, [230.0, 260.0], 60.0, 2.0, with(DRIP, 0.7 * drawn));
            for k in 0..3 {
                let f = ((t * 0.6 + k as f32 / 3.0) % 1.0) as f32;
                s.ring(
                    d,
                    [230.0, 260.0],
                    10.0 + 50.0 * f,
                    1.2,
                    with(DRIP, 0.4 * (1.0 - f) * drawn),
                );
            }
            let x = 80.0 + 150.0 * (u * 1.6).min(1.0);
            if u < 0.7 {
                hum(d, s, [x, 270.0], 10.0, 0.5, drawn);
            } else {
                s.line(
                    d,
                    [x - 14.0, 266.0],
                    [x + 14.0, 266.0],
                    3.0,
                    with(HUM, 0.8 * drawn),
                );
            }
            s.hands(
                d,
                &[Control::LeftStick],
                if u < 0.6 { 1.0 } else { 0.0 },
                drawn,
            );
        }
        Page::Well => {
            // the second evening: stand in the well and go under home, down with the water
            let at = (t % (4.0 * beat_s)) / beat_s;
            let down = if at > 1.0 {
                ((at - 1.0) / 2.5).min(1.0)
            } else {
                0.0
            };
            for k in 0..6 {
                let f = ((t * 0.5 + k as f32 / 6.0) % 1.0) as f32;
                s.ring(
                    d,
                    [190.0, 200.0 + 140.0 * f],
                    50.0 * (1.0 - 0.5 * f),
                    1.2,
                    with(DRIP, 0.6 * (1.0 - f) * drawn),
                );
            }
            s.line(
                d,
                [130.0, 200.0],
                [250.0, 200.0],
                1.4,
                with(HUM, 0.35 * drawn),
            );
            hum(
                d,
                s,
                [190.0, 200.0 + 120.0 * down],
                10.0,
                0.5,
                drawn * (1.0 - 0.6 * down),
            );
            s.hands(d, if at < 0.3 { &[Control::Down] } else { &[] }, 1.0, drawn);
        }
        Page::Cave => {
            // under the Garden the ground sings A and E; held, R2 sings Hum's own note between
            // them, and the place is minor because he is standing in it
            let g = held(4.0, 0.5, 3.5, beat_s, t);
            let me = [190.0, 250.0];
            let (a, e) = (o.cave_note(0), o.cave_note(1));
            let fifths = |n: Option<sonido_theory::Note>| n.map_or(0, |n| i32::from(n.cell()));
            s.ring(d, me, 90.0, 2.4, with(colour_of(fifths(a)), 0.7 * drawn));
            s.ring(d, me, 60.0, 2.4, with(colour_of(fifths(e)), 0.7 * drawn));
            s.ring(
                d,
                me,
                75.0,
                2.4 + 1.0 * g,
                with(colour_of(i32::from(o.day.cell())), g * drawn),
            );
            hum(d, s, me, 10.0 + 3.0 * g, g, drawn);
            ticks(d, s, 4.0, beat_s, t, drawn);
            s.hands(d, &[Control::R2], g, drawn);
        }
    }
}

/// The day's song: its bars on a line, each its chord's ring in its root's colour, a mark moving
/// through them in time; asked for, the letters above the line and the numbers below.
fn song(d: &mut Draw, s: &Sheet, o: &Opening, t: f32, beat_s: f32, names: bool) {
    let chords = o.song_chords();
    let n = chords.len().max(1) as f32;
    let (x0, x1, y) = (70.0, 570.0, 230.0);
    s.line(d, [x0, y], [x1, y], 1.4, with(HUM, 0.45));
    let bar_w = (x1 - x0) / n;
    let now = (t / (4.0 * beat_s)) % n;
    for (b, &cell) in chords.iter().enumerate() {
        let cx = x0 + bar_w * (b as f32 + 0.5);
        let root = i32::from(Key::C.chord_on(cell).root.cell());
        let here = (now as usize) == b;
        let c = colour_of(root);
        s.ring(
            d,
            [cx, y],
            if here { 20.0 } else { 16.0 },
            if here { 3.0 } else { 2.0 },
            with(c, if here { 1.0 } else { 0.6 }),
        );
        if b > 0 {
            let bx = x0 + bar_w * b as f32;
            s.line(d, [bx, y - 28.0], [bx, y + 28.0], 1.0, with(HUM, 0.25));
        }
        if names {
            let size = 16.0 * s.k;
            let letter =
                hud::NAMES[usize::from(cell.ring == Ring::Minor)][usize::from(cell.at) % 12];
            let w = Draw::text_width(size, letter);
            let at = s.at(cx, y - 60.0);
            d.text([at[0] - w * 0.5, at[1]], size, c, letter);
            let number = book::numeral(cell);
            let w = Draw::text_width(size, number);
            let at = s.at(cx, y + 42.0);
            d.text([at[0] - w * 0.5, at[1]], size, with(HUM, 0.85), number);
        }
    }
    let mx = x0 + bar_w * now;
    s.line(d, [mx, y - 34.0], [mx, y + 34.0], 1.6, with(HUM, 0.7));
    if names {
        s.name(d, "the day's song");
    }
}

/// Every leaf, so that they can all be looked at.
#[must_use]
pub fn every() -> Vec<Leaf> {
    let mut out: Vec<Leaf> = PAGES.iter().map(|&p| Leaf::Hands(p)).collect();
    out.push(Leaf::Song);
    out
}

/// A leaf's short name, for a file.
#[must_use]
pub fn file_name(l: Leaf) -> String {
    match l {
        Leaf::Hands(p) => format!("{p:?}").to_lowercase(),
        Leaf::Song => "song".to_string(),
    }
}

/// A cell's name as the wheel writes it, for the log.
#[must_use]
pub fn chord_name(cell: Cell) -> &'static str {
    hud::NAMES[usize::from(cell.ring == Ring::Minor)][usize::from(cell.at) % 12]
}
