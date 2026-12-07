//! The buttons and sticks, as a frame reads them.

/// A set of buttons, a bit to a button. The face buttons are named by where they sit, never by the
/// letters printed on them (on the R36S: bottom B, right A, left Y, top X).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct Buttons(pub u32);

impl Buttons {
    /// No button.
    pub const NONE: Buttons = Buttons(0);
    /// The bottom face button (printed B): jump; in a menu, back.
    pub const BOTTOM: Buttons = Buttons(1);
    /// The right face button (printed A): dash; in a menu, keep.
    pub const RIGHT: Buttons = Buttons(1 << 1);
    /// The left face button (printed Y): strike.
    pub const LEFT: Buttons = Buttons(1 << 2);
    /// The top face button (printed X): take hold.
    pub const TOP: Buttons = Buttons(1 << 3);
    pub const L1: Buttons = Buttons(1 << 4);
    pub const L2: Buttons = Buttons(1 << 5);
    pub const R1: Buttons = Buttons(1 << 6);
    pub const R2: Buttons = Buttons(1 << 7);
    pub const L3: Buttons = Buttons(1 << 8);
    pub const R3: Buttons = Buttons(1 << 9);
    pub const DPAD_UP: Buttons = Buttons(1 << 10);
    pub const DPAD_DOWN: Buttons = Buttons(1 << 11);
    pub const DPAD_LEFT: Buttons = Buttons(1 << 12);
    pub const DPAD_RIGHT: Buttons = Buttons(1 << 13);
    pub const START: Buttons = Buttons(1 << 14);
    pub const SELECT: Buttons = Buttons(1 << 15);

    /// Every button of `b` is in this set.
    pub fn has(self, b: Buttons) -> bool {
        b.0 != 0 && self.0 & b.0 == b.0
    }

    /// The buttons in this set and not in `b`.
    pub fn without(self, b: Buttons) -> Buttons {
        Buttons(self.0 & !b.0)
    }

    /// The name of a single button, as the bench and the logs say it.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 16] = [
            "bottom",
            "right",
            "left",
            "top",
            "L1",
            "L2",
            "R1",
            "R2",
            "L3",
            "R3",
            "up",
            "down",
            "dpad-left",
            "dpad-right",
            "start",
            "select",
        ];
        if self.0.count_ones() == 1 {
            NAMES[self.0.trailing_zeros() as usize]
        } else {
            "?"
        }
    }

    /// A single button by its name, as scripted hands write it.
    pub fn named(name: &str) -> Option<Buttons> {
        (0..16)
            .map(|i| Buttons(1 << i))
            .find(|b| b.name().eq_ignore_ascii_case(name))
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, b: Buttons) -> Buttons {
        Buttons(self.0 | b.0)
    }
}

impl std::ops::BitOrAssign for Buttons {
    fn bitor_assign(&mut self, b: Buttons) {
        self.0 |= b.0;
    }
}

/// The hands at one look.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// What is held now.
    pub held: Buttons,
    /// What went down since the last look.
    pub pressed: Buttons,
    /// What came up since the last look.
    pub released: Buttons,
    /// The left stick, each axis from -1 to 1, down and right positive.
    pub left: [f32; 2],
    /// The right stick.
    pub right: [f32; 2],
    /// The window was closed, or Select and Start were held half a second.
    pub quit: bool,
}
