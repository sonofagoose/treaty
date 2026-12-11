//! The hands, as the play takes them: what was pressed this step and what is held.

/// The hands, as the opening takes them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    /// The left stick, x right and y down, -1 to 1.
    pub stick: [f32; 2],
    /// The right stick.
    pub look: [f32; 2],
    /// R1 went down this step.
    pub call: bool,
    /// R2 went down this step, or came up.
    pub hum_down: bool,
    pub hum_up: bool,
    /// The right face held: a sprint.
    pub sprint: bool,
    /// L1 and L2 went down: the chord a fifth flatward or sharpward. Down and up on the D-pad: under
    /// to the minor chord, and back.
    pub flat: bool,
    pub sharp: bool,
    pub under: bool,
    pub over: bool,
    /// The bottom face went down: a jump; and it is held (let go while rising, a short hop).
    pub jump: bool,
    pub jump_held: bool,
    /// The dodge's face went down (the right, or the top, as content says): a dodge.
    pub dodge: bool,
    /// The left face went down: a strike.
    pub strike: bool,
    /// R3 (the right stick pressed) went down: the view in behind Hum, or round to face a danger.
    pub recentre: bool,
    /// R1 is held, and R1 came up this step: held long, it is the whole wheel.
    pub wheel: bool,
    pub wheel_up: bool,
    /// The call and the hum have sounded already, started on the sound thread at the press: the
    /// opening does everything else a press does, and asks for no sound of them.
    pub sounded: bool,
    /// When R1 and R2 went down, in the world's samples, when that is known better than the step
    /// (the sound thread reads them from the kernel at the buffer): a press is judged by the beat
    /// when it was made, not when the step took it.
    pub call_at: Option<u64>,
    pub hum_at: Option<u64>,
    /// When R2 came up, in the world's samples, when that is known better than the step: a hum's
    /// landing is judged where it was let go.
    pub hum_up_at: Option<u64>,
    /// R2 is down as of the latest frame: with a press and a let-go in one step, it tells their
    /// order (held: let go, then pressed again).
    pub hum_held: bool,
}

impl Hands {
    /// These hands, then `later`'s, as one step takes them when a frame brings no step: a press in
    /// either counts, and what is held is as `later` holds it. Every field is named, so that a new
    /// one cannot be left out.
    #[must_use]
    pub fn then(self, later: Hands) -> Hands {
        Hands {
            stick: later.stick,
            look: later.look,
            jump_held: later.jump_held,
            sprint: later.sprint,
            wheel: later.wheel,
            call: self.call | later.call,
            hum_down: self.hum_down | later.hum_down,
            hum_up: self.hum_up | later.hum_up,
            flat: self.flat | later.flat,
            sharp: self.sharp | later.sharp,
            under: self.under | later.under,
            over: self.over | later.over,
            jump: self.jump | later.jump,
            dodge: self.dodge | later.dodge,
            strike: self.strike | later.strike,
            recentre: self.recentre | later.recentre,
            wheel_up: self.wheel_up | later.wheel_up,
            sounded: self.sounded | later.sounded,
            call_at: self.call_at.or(later.call_at),
            hum_at: self.hum_at.or(later.hum_at),
            hum_up_at: self.hum_up_at.or(later.hum_up_at),
            hum_held: later.hum_held,
        }
    }

    /// What is still held once a step has taken these hands' presses.
    #[must_use]
    pub fn held(self) -> Hands {
        Hands {
            stick: self.stick,
            look: self.look,
            jump_held: self.jump_held,
            sprint: self.sprint,
            wheel: self.wheel,
            hum_held: self.hum_held,
            ..Hands::default()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_between_steps_waits_for_the_next() {
        let pressed = Hands {
            call: true,
            hum_down: true,
            hum_up: true,
            flat: true,
            sharp: true,
            under: true,
            over: true,
            jump: true,
            wheel_up: true,
            sounded: true,
            ..Hands::default()
        };
        let later = Hands {
            stick: [0.5, 0.0],
            wheel: true,
            ..Hands::default()
        };
        let both = pressed.then(later);
        assert!(
            both.call
                && both.hum_down
                && both.hum_up
                && both.flat
                && both.sharp
                && both.under
                && both.over
        );
        assert!(both.jump && both.wheel_up && both.sounded && both.wheel);
        assert_eq!(both.stick, [0.5, 0.0]);
        let after = both.held();
        assert!(!after.call && !after.flat && !after.under && !after.jump && !after.wheel_up);
        assert!(after.wheel);
        assert_eq!(after.stick, [0.5, 0.0]);
    }
}
