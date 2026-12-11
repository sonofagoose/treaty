//! The songbook's leaves: the sheet a page is laid out on, the small figures every page draws
//! with, and the day's song.

use accord_draw::hud::{self, Control};
use accord_draw::{BONE, Draw, TEAL, colour_of};
use treaty_play::Play;
use treaty_play::done as book;

use super::pages::page;
use crate::book::Leaf;

/// Draws one leaf, `t` seconds after it was turned to: whole if Hum has done its thing, half drawn
/// if not, unless `whole` says.
pub fn leaf(d: &mut Draw, o: &Play, l: Leaf, t: f32, names: bool, whole: Option<f32>) {
    let s = Sheet::of(d);
    // the page's own edge
    let edge = alpha(BONE, 0.18);
    for (a, b) in [
        ((26.0, 26.0), (614.0, 26.0)),
        ((26.0, 440.0), (614.0, 440.0)),
        ((26.0, 26.0), (26.0, 440.0)),
        ((614.0, 26.0), (614.0, 440.0)),
    ] {
        d.line(s.at(a.0, a.1), s.at(b.0, b.1), s.k * 1.2, edge);
    }
    let beat_s = o.clock.beat_s();
    match l {
        Leaf::Hands(p) => {
            let whole = whole.unwrap_or(if book::learned(o, p) { 1.0 } else { 0.55 });
            page(d, &s, o, p, t, beat_s, whole);
            if names {
                s.name(d, o.book.name(p));
            }
        }
        Leaf::Song => song(d, &s, o, t, beat_s, names),
    }
}

/// The page laid out on a 640 by 480 sheet, scaled to the screen.
pub struct Sheet {
    pub k: f32,
    ox: f32,
    oy: f32,
}

impl Sheet {
    pub fn of(d: &Draw) -> Sheet {
        let (w, h) = d.size();
        let (w, h) = (w as f32, h as f32);
        let k = (w / 640.0).min(h / 480.0);
        Sheet {
            k,
            ox: (w - 640.0 * k) * 0.5,
            oy: (h - 480.0 * k) * 0.5,
        }
    }

    pub fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [self.ox + x * self.k, self.oy + y * self.k]
    }

    pub fn line(&self, d: &mut Draw, a: [f32; 2], b: [f32; 2], wide: f32, c: [f32; 4]) {
        d.line(self.at(a[0], a[1]), self.at(b[0], b[1]), wide * self.k, c);
    }

    pub fn ring(&self, d: &mut Draw, c: [f32; 2], r: f32, wide: f32, colour: [f32; 4]) {
        d.ring(self.at(c[0], c[1]), r * self.k, wide * self.k, colour);
    }

    /// The handheld on the right of the page.
    pub fn hands(&self, d: &mut Draw, lit: &[Control], glow: f32, drawn: f32) {
        hud::handheld(d, self.at(430.0, 120.0), 1.8 * self.k, lit, glow, drawn);
    }

    /// One plain line naming what the page is, under the scene.
    pub fn name(&self, d: &mut Draw, text: &str) {
        let size = 11.0 * self.k;
        let w = Draw::text_width(size, text);
        d.text(
            [self.ox + 320.0 * self.k - w * 0.5, self.oy + 408.0 * self.k],
            size,
            BONE,
            text,
        );
    }
}

pub fn alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a.clamp(0.0, 1.0)]
}

/// Whether a control held to a phrase is down at `t`: from beat `from` to beat `to` of a phrase
/// `beats` long.
pub(super) fn held(beats: f32, from: f32, to: f32, beat_s: f32, t: f32) -> f32 {
    let at = (t % (beats * beat_s)) / beat_s;
    if at >= from && at < to { 1.0 } else { 0.0 }
}

/// Where in its phrase `t` is, 0 to 1.
pub(super) fn through(beats: f32, beat_s: f32, t: f32) -> f32 {
    (t % (beats * beat_s)) / (beats * beat_s)
}

/// The beats of a phrase across the foot of the scene, each flashing as it passes, and a mark for
/// now.
pub(super) fn ticks(d: &mut Draw, s: &Sheet, beats: f32, beat_s: f32, t: f32, drawn: f32) {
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
            alpha(TEAL, (0.35 + 0.65 * flash) * drawn),
        );
    }
    let nx = x + wide * at / beats;
    s.line(
        d,
        [nx, y - 10.0],
        [nx, y + 10.0],
        1.6,
        alpha(BONE, 0.6 * drawn),
    );
}

/// Hum, small: feet, middle and head, and a tick for where he faces.
pub(super) fn hum(d: &mut Draw, s: &Sheet, at: [f32; 2], r: f32, glow: f32, drawn: f32) {
    let c = alpha(BONE, (0.6 + 0.4 * glow) * drawn);
    s.ring(d, at, r, 2.2, c);
    s.ring(d, [at[0], at[1] - r * 1.7], r * 0.6, 2.0, c);
}

/// Drip, small, on or beside Hum.
pub(super) fn drip(d: &mut Draw, s: &Sheet, at: [f32; 2], glow: f32, drawn: f32) {
    let c = alpha(TEAL, (0.5 + 0.5 * glow) * drawn);
    s.ring(d, at, 5.0, 2.2, c);
    s.line(d, [at[0], at[1] - 5.0], [at[0], at[1] - 11.0], 1.8, c);
}

/// An aster, small: its stalk and head in its note's colour, bright when awake.
pub(super) fn aster(
    d: &mut Draw,
    s: &Sheet,
    foot: [f32; 2],
    tall: f32,
    fifths: i32,
    light: f32,
    drawn: f32,
) {
    let c = alpha(colour_of(fifths), light * drawn);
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

/// A creature on a page: where it is, its size, its chord's root (fifths from C), how wild (1) or
/// calm (0) its edge, and how bright.
#[derive(Clone, Copy)]
pub(super) struct Creature {
    pub at: [f32; 2],
    pub r: f32,
    pub fifths: i32,
    pub jag: f32,
    pub light: f32,
}

/// A creature, small, as the world draws one: five points, and between them an edge that quivers
/// while it is wild and smooths as it calms.
pub(super) fn creature(d: &mut Draw, s: &Sheet, c: Creature, t: f32, drawn: f32) {
    let colour = alpha(colour_of(c.fifths), c.light * drawn);
    let n = 20;
    let corner = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let spike = if k.is_multiple_of(4) {
            1.0
        } else {
            0.55 + c.jag * 0.5 * (t * 9.0 + k as f32 * 1.7).sin()
        };
        [
            c.at[0] + c.r * spike * a.sin(),
            c.at[1] - 0.8 * c.r * spike * a.cos(),
        ]
    };
    for k in 0..n {
        s.line(d, corner(k), corner(k + 1), 1.8, colour);
    }
}

/// An arc on the page round `centre`, from `a0` to `a1` radians (0 to the right, clockwise down the
/// page).
pub(super) fn arc(
    d: &mut Draw,
    s: &Sheet,
    centre: [f32; 2],
    r: f32,
    a: [f32; 2],
    wide: f32,
    c: [f32; 4],
) {
    let n = 16;
    let p = |k: usize| {
        let t = a[0] + (a[1] - a[0]) * k as f32 / n as f32;
        [centre[0] + r * t.cos(), centre[1] + r * t.sin()]
    };
    for k in 0..n {
        s.line(d, p(k), p(k + 1), wide, c);
    }
}

/// A ring running out over the page, as a call's or a landing's: drawn only inside the page's
/// edge.
pub(super) fn ripple(d: &mut Draw, s: &Sheet, centre: [f32; 2], r: f32, wide: f32, c: [f32; 4]) {
    let n = 48;
    let p = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [centre[0] + r * a.cos(), centre[1] + r * a.sin()]
    };
    let inside = |q: [f32; 2]| (30.0..=610.0).contains(&q[0]) && (30.0..=436.0).contains(&q[1]);
    for k in 0..n {
        let (a, b) = (p(k), p(k + 1));
        if inside(a) && inside(b) {
            s.line(d, a, b, wide, c);
        }
    }
}

/// The basin under a spigot on a page: a line for each landmark's ring, lit once its water is in.
pub(super) fn basin(d: &mut Draw, s: &Sheet, o: &Play, foot: [f32; 2], drawn: f32) {
    let channels = &o.garden.terrain.channels;
    let won = channels
        .iter()
        .filter(|c| c.flowing_since.is_some())
        .count();
    let rings = channels
        .iter()
        .map(|c| c.group)
        .max()
        .map_or(1, |g| g as usize + 1);
    for k in 0..rings {
        let (w, y) = (40.0 + 16.0 * k as f32, foot[1] + 8.0 + 7.0 * k as f32);
        let lit = k < won;
        s.line(
            d,
            [foot[0] - w, y],
            [foot[0] + w, y],
            if lit { 2.4 } else { 1.4 },
            alpha(
                if lit { TEAL } else { BONE },
                if lit { 0.95 } else { 0.25 } * drawn,
            ),
        );
    }
}

/// The spigot, small: its post, its spout, and the handle's wheel `lift` up.
pub(super) fn spigot(d: &mut Draw, s: &Sheet, foot: [f32; 2], lift: f32, light: f32, drawn: f32) {
    let c = alpha(colour_of(0), light * drawn);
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

/// The day's song: its bars on a line, each its chord's ring in its root's colour, a mark moving
/// through them in time; asked for, the letters above the line and the numbers below.
fn song(d: &mut Draw, s: &Sheet, o: &Play, t: f32, beat_s: f32, names: bool) {
    let chords = o.song_chords();
    let n = chords.len().max(1) as f32;
    let (x0, x1, y) = (70.0, 570.0, 230.0);
    s.line(d, [x0, y], [x1, y], 1.4, alpha(BONE, 0.45));
    let bar_w = (x1 - x0) / n;
    let now = (t / (4.0 * beat_s)) % n;
    for (b, &cell) in chords.iter().enumerate() {
        let cx = x0 + bar_w * (b as f32 + 0.5);
        let here = (now as usize) == b;
        let c = super::chord_colour(cell);
        s.ring(
            d,
            [cx, y],
            if here { 20.0 } else { 16.0 },
            if here { 3.0 } else { 2.0 },
            alpha(c, if here { 1.0 } else { 0.6 }),
        );
        if b > 0 {
            let bx = x0 + bar_w * b as f32;
            s.line(d, [bx, y - 28.0], [bx, y + 28.0], 1.0, alpha(BONE, 0.25));
        }
        if names {
            let size = 16.0 * s.k;
            let letter = cell.name();
            let w = Draw::text_width(size, letter);
            let at = s.at(cx, y - 60.0);
            d.text([at[0] - w * 0.5, at[1]], size, c, letter);
            let number = book::numeral(o.harmony.home, cell);
            let w = Draw::text_width(size, number);
            let at = s.at(cx, y + 42.0);
            d.text([at[0] - w * 0.5, at[1]], size, alpha(BONE, 0.85), number);
        }
    }
    let mx = x0 + bar_w * now;
    s.line(d, [mx, y - 34.0], [mx, y + 34.0], 1.6, alpha(BONE, 0.7));
    if names {
        s.name(d, &o.book.song);
    }
}
