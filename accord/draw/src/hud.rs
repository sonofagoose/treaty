//! What is drawn over the world: the wheel of fifths and the bench's screen.

use crate::{Draw, HUM, colour_of};

/// The wheel's 24 cells, clockwise from the top: the majors, then the minors under them.
pub const NAMES: [[&str; 12]; 2] = [
    ["C", "G", "D", "A", "E", "B", "F#", "Db", "Ab", "Eb", "Bb", "F"],
    ["Am", "Em", "Bm", "F#m", "C#m", "G#m", "D#m", "Bbm", "Fm", "Cm", "Gm", "Dm"],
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
    if cell < 12 { cell as i32 } else { (cell as i32 - 12) + 3 }
}

/// The wheel of fifths: each cell a ring in its root's colour and its name, the lit ones bright by
/// their strength (0 to 1), the rest dim.
pub fn wheel(d: &mut Draw, centre: [f32; 2], radius: f32, lit: &[(usize, f32)]) {
    for cell in 0..24 {
        let strength = lit.iter().filter(|l| l.0 == cell).map(|l| l.1).fold(0.0, f32::max);
        let mut c = colour_of(root_fifths(cell));
        c[3] = 0.22 + 0.78 * strength;
        let at = cell_centre(centre, radius, cell);
        let r = if cell < 12 { radius * 0.15 } else { radius * 0.11 };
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
    d.text([size * 9.0, size * 1.6], size * 0.8, dim, "up/down choose  L1/L2 jump  left/right nudge  A keeps  B back");
    let shown = (((h - size * 5.0) / line) as usize).max(1);
    let first = cursor.saturating_sub(shown / 2).min(rows.len().saturating_sub(shown));
    for (k, row) in rows.iter().enumerate().skip(first).take(shown) {
        let y = size * 4.5 + (k - first) as f32 * line;
        let here = k == cursor;
        let colour = if here { HUM } else { dim };
        if here {
            d.line([size * 0.5, y + size * 1.4], [w - size * 0.5, y + size * 1.4], 1.5, colour_of(0));
        }
        if row.by_hand {
            d.text([size * 0.4, y], size, warm, "*");
        }
        d.text([size * 1.6, y], size * 0.9, colour, row.key);
        let value = if row.integer { format!("{}", row.value as i64) } else { format!("{:.4}", row.value) };
        let vw = Draw::text_width(size, &value);
        d.text([w - size * 1.5 - vw, y], size, if here { warm } else { HUM }, &value);
    }
}
