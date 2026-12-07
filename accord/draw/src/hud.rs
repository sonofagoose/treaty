//! What is drawn over the world: the wheel of fifths, the handheld by its layout, and the bench's
//! screen.

use crate::{Draw, HUM, colour_of};

/// The wheel's 24 cells, clockwise from the top: the majors, then the minors under them.
pub const NAMES: [[&str; 12]; 2] = [
    [
        "C", "G", "D", "A", "E", "B", "F#", "Db", "Ab", "Eb", "Bb", "F",
    ],
    [
        "Am", "Em", "Bm", "F#m", "C#m", "G#m", "D#m", "Bbm", "Fm", "Cm", "Gm", "Dm",
    ],
];

/// A cell's centre: `cell` 0 to 11 on the outer ring (majors), 12 to 23 on the inner (minors).
#[must_use]
pub fn cell_centre(centre: [f32; 2], radius: f32, cell: usize) -> [f32; 2] {
    let r = if cell < 12 { radius } else { radius * 0.62 };
    let t = (cell % 12) as f32 / 12.0 * std::f32::consts::TAU;
    [centre[0] + r * t.sin(), centre[1] - r * t.cos()]
}

/// The fifths from home of a cell's root, for its colour: a minor's root is three cells on.
#[must_use]
pub fn root_fifths(cell: usize) -> i32 {
    if cell < 12 {
        cell as i32
    } else {
        (cell as i32 - 12) + 3
    }
}

/// The wheel of fifths: each cell a ring in its root's colour and its name, the lit ones bright by
/// their strength (0 to 1), the rest dim.
pub fn wheel(d: &mut Draw, centre: [f32; 2], radius: f32, lit: &[(usize, f32)]) {
    for cell in 0..24 {
        let strength = lit
            .iter()
            .filter(|l| l.0 == cell)
            .map(|l| l.1)
            .fold(0.0, f32::max);
        let mut c = colour_of(root_fifths(cell));
        c[3] = 0.22 + 0.78 * strength;
        let at = cell_centre(centre, radius, cell);
        let r = if cell < 12 {
            radius * 0.15
        } else {
            radius * 0.11
        };
        d.ring(at, r, 1.5 + 2.5 * strength, c);
        let name = NAMES[cell / 12][cell % 12];
        let size = r * 0.75;
        let w = Draw::text_width(size, name);
        d.text([at[0] - w * 0.5, at[1] - size * 0.5], size, c, name);
    }
}

/// One row of the bench.
pub struct Row<'a> {
    /// The number's key, `file:dotted.path`.
    pub key: &'a str,
    /// Its value now.
    pub value: f64,
    /// Whether he set it by hand.
    pub by_hand: bool,
    /// Whether it is a whole number.
    pub integer: bool,
}

/// The bench's screen in the pause menu: the rows round the cursor, each key and value, the cursor
/// lit, and a mark on what was set by hand.
pub fn bench(d: &mut Draw, rows: &[Row<'_>], cursor: usize) {
    let (w, h) = d.size();
    let (w, h) = (w as f32, h as f32);
    let size = (h / 40.0).max(8.0);
    let line = size * 2.0;
    let dim = [0.55, 0.55, 0.6, 1.0];
    let warm = colour_of(3);
    d.text([size * 1.5, size * 1.2], size * 1.3, HUM, "BENCH");
    d.text(
        [size * 9.0, size * 1.6],
        size * 0.8,
        dim,
        "up/down choose  L1/L2 jump  left/right nudge  A keeps  B back",
    );
    let shown = (((h - size * 5.0) / line) as usize).max(1);
    let first = cursor
        .saturating_sub(shown / 2)
        .min(rows.len().saturating_sub(shown));
    for (k, row) in rows.iter().enumerate().skip(first).take(shown) {
        let y = size * 4.5 + (k - first) as f32 * line;
        let here = k == cursor;
        let colour = if here { HUM } else { dim };
        if here {
            d.line(
                [size * 0.5, y + size * 1.4],
                [w - size * 0.5, y + size * 1.4],
                1.5,
                colour_of(0),
            );
        }
        if row.by_hand {
            d.text([size * 0.4, y], size, warm, "*");
        }
        d.text([size * 1.6, y], size * 0.9, colour, row.key);
        let value = if row.integer {
            format!("{}", row.value as i64)
        } else {
            format!("{:.4}", row.value)
        };
        let vw = Draw::text_width(size, &value);
        d.text(
            [w - size * 1.5 - vw, y],
            size,
            if here { warm } else { HUM },
            &value,
        );
    }
}

/// A control on the handheld, by its place: the faces by where they sit, never by a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    L1,
    L2,
    R1,
    R2,
    Top,
    Left,
    Right,
    Bottom,
    Up,
    Down,
    LeftStick,
    RightStick,
    Start,
    Select,
}

/// The light a lit control is drawn in: warm.
pub const LIT: [f32; 4] = [1.0, 0.95, 0.70, 1.0];

/// The handheld drawn by its real layout, its top left at `at`, `s` pixels to a unit (it is 100 by
/// 150 units): the screen above, the cross and the faces below it, a stick under each, the shoulders
/// on its top edge (the nearer pair below the farther), start and select at the foot. The `lit`
/// controls glow by `glow` (0 to 1); `drawn` (0 to 1) is how much of it is there at all.
pub fn handheld(d: &mut Draw, at: [f32; 2], s: f32, lit: &[Control], glow: f32, drawn: f32) {
    let (x, y) = (at[0], at[1]);
    let bone = |a: f32| [HUM[0], HUM[1], HUM[2], a];
    let dim = 0.5 * drawn;
    let is = |c: Control| lit.contains(&c);
    let colour = |on: bool| {
        if on {
            [LIT[0], LIT[1], LIT[2], (0.35 + 0.65 * glow) * drawn]
        } else {
            bone(dim)
        }
    };
    let p = |u: f32, v: f32| [x + u * s, y + v * s];
    let wb = 1.4;
    // the body, its bottom corners cut
    let (w, h) = (100.0, 150.0);
    for (a, b) in [
        ((0.0, 0.0), (w, 0.0)),
        ((0.0, 0.0), (0.0, h - 12.0)),
        ((w, 0.0), (w, h - 12.0)),
        ((12.0, h), (w - 12.0, h)),
        ((0.0, h - 12.0), (12.0, h)),
        ((w, h - 12.0), (w - 12.0, h)),
    ] {
        d.line(p(a.0, a.1), p(b.0, b.1), wb, bone(dim));
    }
    // the screen
    for (a, b) in [
        ((14.0, 10.0), (86.0, 10.0)),
        ((14.0, 64.0), (86.0, 64.0)),
        ((14.0, 10.0), (14.0, 64.0)),
        ((86.0, 10.0), (86.0, 64.0)),
    ] {
        d.line(p(a.0, a.1), p(b.0, b.1), wb, bone(dim));
    }
    // the shoulders: the nearer (L1, R1) as tabs on the top edge, the farther (L2, R2) above them
    for (c, u0, u1, v) in [
        (Control::L1, 4.0, 30.0, -4.0),
        (Control::L2, 2.0, 24.0, -10.0),
        (Control::R1, 70.0, 96.0, -4.0),
        (Control::R2, 76.0, 98.0, -10.0),
    ] {
        let on = is(c);
        d.line(p(u0, v), p(u1, v), if on { 4.0 } else { 2.2 }, colour(on));
    }
    // the cross, left of middle, each arm its own
    let (cx, cy) = (25.0, 85.0);
    for (c, du, dv) in [
        (Control::Up, 0.0, -1.0),
        (Control::Down, 0.0, 1.0),
        (Control::Left, -1.0, 0.0),
        (Control::Right, 1.0, 0.0),
    ] {
        // the cross's left and right arms are not the faces; only up and down are lit by pages
        let on = matches!(c, Control::Up | Control::Down) && is(c);
        d.line(
            p(cx + du * 2.0, cy + dv * 2.0),
            p(cx + du * 9.0, cy + dv * 9.0),
            if on { 4.0 } else { 3.0 },
            colour(on),
        );
    }
    // the faces: a diamond, right of middle
    let (fx, fy) = (75.0, 85.0);
    for (c, du, dv) in [
        (Control::Top, 0.0, -8.0),
        (Control::Left, -8.0, 0.0),
        (Control::Right, 8.0, 0.0),
        (Control::Bottom, 0.0, 8.0),
    ] {
        let on = is(c);
        d.ring(
            p(fx + du, fy + dv),
            if on { 4.2 } else { 3.2 } * s,
            if on { 3.0 } else { 1.6 },
            colour(on),
        );
    }
    // the sticks, under the cross and under the faces
    for (c, u) in [(Control::LeftStick, 30.0), (Control::RightStick, 70.0)] {
        let on = is(c);
        d.ring(p(u, 118.0), 9.0 * s, if on { 3.0 } else { 1.6 }, colour(on));
        let mut inner = colour(on);
        inner[3] *= 0.7;
        d.ring(p(u, 118.0), 4.0 * s, 1.4, inner);
    }
    // select and start, at the foot
    for (c, u0, u1) in [(Control::Select, 34.0, 42.0), (Control::Start, 58.0, 66.0)] {
        let on = is(c);
        d.line(
            p(u0, 140.0),
            p(u1, 140.0),
            if on { 4.0 } else { 2.4 },
            colour(on),
        );
    }
}
