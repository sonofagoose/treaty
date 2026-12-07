//! The songbook, on Start: the world waits while it is open (Gameguy's songbook, carried; and
//! archive/design/the-depths.md, "Endless composition"). A page for each thing Hum can do, drawn in lines
//! of light without words: the moment it belongs to, drawn small, and the handheld by its layout
//! with the control's place lit in the rhythm the thing wants. A page is drawn whole once Hum has
//! done its thing and half drawn before; the book opens on the page the moment asks for. After
//! them, a page for the day's song: its eight bars on a line, in their chords' colours. Hold the
//! top face and one plain line names the page; on the song, the chords' letters stand above the
//! line and their numbers below. The cross turns the pages; the bottom face or Start closes it.

use accord_draw::{Draw, HUM, hud};
use accord_plat::{Buttons, Input};
use sonido_theory::{Cell, Ring};
use treaty_play::Play;
use treaty_play::done::{self as book, PAGES, Page};

use crate::draw;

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
pub fn leaves(o: &Play) -> Vec<Leaf> {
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
    pub fn open(&mut self, o: &Play, now_s: f64) {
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
    pub fn input(&mut self, input: &Input, o: &Play, now_s: f64) -> Turned {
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
    pub fn draw(&self, d: &mut Draw, o: &Play, now_s: f64, names: bool) {
        let leaves = leaves(o);
        let at = self.at.min(leaves.len().saturating_sub(1));
        let t = (now_s - self.opened).max(0.0) as f32;
        draw::leaf(d, o, leaves[at], t, names, None);
        // where this page is in the book: a small ring for each, this one bright
        let s = draw::Sheet::of(d);
        let n = leaves.len() as f32;
        for k in 0..leaves.len() {
            let x = 320.0 + (k as f32 - (n - 1.0) * 0.5) * 16.0;
            let here = k == at;
            d.ring(
                s.at(x, 452.0),
                s.k * if here { 4.0 } else { 2.5 },
                s.k * 1.4,
                draw::alpha(HUM, if here { 0.9 } else { 0.3 }),
            );
        }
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
