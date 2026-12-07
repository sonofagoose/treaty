//! The hands, read from the buttons and sticks into what the play takes.

use accord_plat::{Buttons, Input};
use treaty_play::Hands;

/// The hands as the opening takes them.
pub fn hands(input: &Input, sounded: bool) -> Hands {
    Hands {
        stick: input.left,
        look: input.right,
        call: input.pressed.has(Buttons::R1),
        hum_down: input.pressed.has(Buttons::R2),
        hum_up: input.released.has(Buttons::R2),
        sprint: input.held.has(Buttons::RIGHT),
        flat: input.pressed.has(Buttons::L1),
        sharp: input.pressed.has(Buttons::L2),
        under: input.pressed.has(Buttons::DPAD_DOWN),
        over: input.pressed.has(Buttons::DPAD_UP),
        jump: input.pressed.has(Buttons::BOTTOM),
        wheel: input.held.has(Buttons::R1),
        wheel_up: input.released.has(Buttons::R1),
        sounded,
        call_at: None,
        hum_at: None,
        hum_held: input.held.has(Buttons::R2),
    }
}

/// Leaves out R1 and R2 when the sound thread reads them from the kernel: they come as edges.
pub trait KernelHands {
    fn without_kernel(self, kernel: bool) -> Hands;
}

impl KernelHands for Hands {
    fn without_kernel(mut self, kernel: bool) -> Hands {
        if kernel {
            self.call = false;
            self.hum_down = false;
            self.hum_up = false;
        }
        self
    }
}
