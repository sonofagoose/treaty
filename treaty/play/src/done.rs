//! The songbook's pages as the world knows them (Gameguy's `world/pages.zig`, carried): what Hum has
//! done, and which page the moment asks for. The program draws them without words; a page's name
//! waits until it is asked for, and so do a verse's letters and numbers.

use accord_world::Home;
use sonido_theory::{Cell, Ring};

use crate::{Act, Here, Opening, Play};

/// What Hum has done, for the songbook: each thing counted the first times it is done.
#[derive(Clone, Copy, Debug, Default)]
pub struct Done {
    /// Walked up to the spigot, where the drops stopped.
    pub walked: bool,
    /// Hummed his way in with Drip, at the opening's end.
    pub sung_in: bool,
    pub calls: u32,
    pub hums: u32,
    /// The chord stepped with L1 or L2, in the Garden.
    pub chords: u32,
    /// Under to the minor chord, or back, in the Garden.
    pub unders: u32,
    pub jumps: u32,
    /// Steps run with the right face held and the stick pushed.
    pub runs: u32,
    /// The whole wheel opened and let go.
    pub wheels: u32,
    /// Lain down in the water.
    pub lay: bool,
    /// Hummed under the Garden.
    pub hummed_under: bool,
    /// Dodges, and the pockets they opened.
    pub dodges: u32,
    pub pockets: u32,
    /// Strikes, and creatures brought home.
    pub strikes: u32,
    /// Stalks brushed hard enough to ring.
    pub brushes: u32,
    /// Chord steps that raised a lift near Hum, and creatures tethered.
    pub lifts: u32,
    pub tethers: u32,
    pub healed: u32,
    /// Hums let go on Drip's tick, landed.
    pub landings: u32,
}

/// A page: one thing Hum can do, in the order the evenings meet them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Walk,
    Call,
    Hum,
    Chords,
    Third,
    Jump,
    Run,
    Under,
    Wheel,
    Pool,
    Well,
    Cave,
}

/// Every page, in the book's order.
pub const PAGES: [Page; 12] = [
    Page::Walk,
    Page::Call,
    Page::Hum,
    Page::Chords,
    Page::Third,
    Page::Jump,
    Page::Run,
    Page::Under,
    Page::Wheel,
    Page::Pool,
    Page::Well,
    Page::Cave,
];

impl Page {
    /// Its name, one plain line, for when it is asked for.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Page::Walk => "walking, and looking round",
            Page::Call => "the call, and a bar of them on Drip's beat",
            Page::Hum => "hum: hold R2, in on Drip's beat, and he sings with you",
            Page::Chords => "the lift and the lean",
            Page::Third => "the spigot lit: every landmark's water is in, so go to it",
            Page::Jump => "the jump",
            Page::Run => "the run",
            Page::Under => "under, and back",
            Page::Wheel => "the whole wheel",
            Page::Pool => "lying in the water",
            Page::Well => "down the well",
            Page::Cave => "under the Garden, your note is the third",
        }
    }
}

/// Whether Hum has done a page's thing yet.
#[must_use]
pub fn learned(o: &Play, p: Page) -> bool {
    match p {
        Page::Walk => o.done.walked,
        Page::Call => o.done.calls > 0,
        Page::Hum => o.done.sung_in,
        Page::Chords => o.done.chords > 0,
        Page::Third => o.spigot.flowing,
        Page::Jump => o.done.jumps > 0,
        Page::Run => o.done.runs > 0,
        Page::Under => o.done.unders > 0,
        Page::Wheel => o.done.wheels > 0,
        Page::Pool => o.done.lay,
        Page::Well => o.under.since > 0,
        Page::Cave => o.done.hummed_under,
    }
}

/// The page the moment asks for, if it asks for one.
#[must_use]
pub fn needed(o: &Play) -> Option<Page> {
    match o.act {
        Act::Opening(Opening::Dark) | Act::Opening(Opening::Wake) | Act::Opening(Opening::Walk) => {
            Some(Page::Walk)
        }
        Act::Opening(Opening::Hang)
        | Act::Opening(Opening::Close)
        | Act::Opening(Opening::Hello)
        | Act::Opening(Opening::Who)
        | Act::Opening(Opening::AskCall)
        | Act::Opening(Opening::Called)
        | Act::Opening(Opening::What)
        | Act::Opening(Opening::Bar) => Some(Page::Call),
        Act::Opening(Opening::AskHum) | Act::Opening(Opening::Humming) => Some(Page::Hum),
        Act::Free(Here::Above) if !o.under.second => Some(if o.spigot.flowing {
            Page::Pool
        } else if o.spigot.lit() {
            Page::Third
        } else {
            // the landmark first: its steps rise on the lift
            Page::Chords
        }),
        Act::Free(Here::Above) if o.under.since == 0 => Some(Page::Well),
        Act::Free(Here::Below) => Some(Page::Cave),
        _ => None,
    }
}

/// A chord's number in the key of `home`, as the songbook writes it under the line: I, IV, V, vi.
/// In the wheel's order: the majors clockwise from the key's own, then the minors under them.
#[must_use]
pub fn numeral(home: Home, cell: Cell) -> &'static str {
    const MAJOR: [&str; 12] = [
        "I", "V", "II", "VI", "III", "VII", "#IV", "bII", "bVI", "bIII", "bVII", "IV",
    ];
    const MINOR: [&str; 12] = [
        "vi", "iii", "vii", "#iv", "#i", "#v", "#ii", "bvii", "iv", "i", "v", "ii",
    ];
    let at = usize::from(sonido_theory::wheel::clockwise(
        home.key.tonic_cell(),
        cell.at,
    ));
    match cell.ring {
        Ring::Major => MAJOR[at],
        Ring::Minor => MINOR[at],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sonido_theory::{Degree, Key};

    #[test]
    fn the_numbers_under_the_line_are_the_chords_degrees() {
        // home, the lift, the lean and the one under home, as the key of C names them
        assert_eq!(numeral(Home::default(), Cell::major(0)), "I");
        assert_eq!(numeral(Home::default(), Cell::major(11)), "IV");
        assert_eq!(numeral(Home::default(), Cell::major(1)), "V");
        assert_eq!(numeral(Home::default(), Cell::minor(0)), "vi");
        assert_eq!(numeral(Home::default(), Cell::minor(11)), "ii");
        assert_eq!(numeral(Home::default(), Cell::minor(1)), "iii");
        // and they agree with the key's own degrees for the three that have them
        assert_eq!(Key::C.chord_degree(Cell::major(0)), Some(Degree::Tonic));
        assert_eq!(
            Key::C.chord_degree(Cell::major(11)),
            Some(Degree::Subdominant)
        );
        assert_eq!(Key::C.chord_degree(Cell::major(1)), Some(Degree::Dominant));
    }
}
