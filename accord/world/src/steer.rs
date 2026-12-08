//! The left stick's frame: the view's bearing the stick is read in (`body::stick_to_world`). It is
//! taken when the stick is set, pushed at least `least`, and held while the stick stays within
//! `within` of where it was set; a change, a let-go or the right stick turning the view takes the
//! view's bearing again. So a straight run stays straight while the view moves by itself, and
//! only the hand changes what the stick means (Gameguy's latch, `archive/DECISIONS.md`, "How does
//! the view move?": "Straight runs stay straight").

/// The stick's frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steer {
    yaw: f32,
    /// The stick's way when the frame was taken, while it holds.
    set: Option<f32>,
}

impl Steer {
    /// One step: `stick` (x right, y down), the view's bearing `view`, and whether the hand turned
    /// the view (`by_hand`). Returns the bearing the stick is read in.
    pub fn step(
        &mut self,
        stick: [f32; 2],
        view: f32,
        by_hand: bool,
        least: f32,
        within: f32,
    ) -> f32 {
        let push = (stick[0] * stick[0] + stick[1] * stick[1]).sqrt();
        if push < least || by_hand {
            self.set = None;
            self.yaw = view;
            return self.yaw;
        }
        let way = libm::atan2f(stick[0], -stick[1]);
        let holds = self.set.is_some_and(|s| {
            let mut d = way - s;
            while d > core::f32::consts::PI {
                d -= core::f32::consts::TAU;
            }
            while d < -core::f32::consts::PI {
                d += core::f32::consts::TAU;
            }
            d.abs() <= within
        });
        if !holds {
            self.set = Some(way);
            self.yaw = view;
        }
        self.yaw
    }

    /// The bearing the stick is read in now.
    #[must_use]
    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// A cut: the frame is the view's again.
    pub fn reset(&mut self, view: f32) {
        *self = Steer {
            yaw: view,
            set: None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_stick_keeps_its_way_while_the_view_turns_by_itself_and_the_hand_takes_it_again() {
        let mut s = Steer::default();
        let left = [-1.0, 0.0];
        assert_eq!(s.step(left, 0.0, false, 0.5, 0.26), 0.0);
        // the view swings round by itself a whole quarter: the stick still means what it meant
        for k in 1..=60 {
            let view = k as f32 * 0.026;
            assert_eq!(s.step(left, view, false, 0.5, 0.26), 0.0);
        }
        // a little wobble of the thumb keeps it
        assert_eq!(s.step([-1.0, 0.2], 1.56, false, 0.5, 0.26), 0.0);
        // swung past 15 degrees, it takes the view's way again
        assert_eq!(s.step([-0.7, -0.7], 1.56, false, 0.5, 0.26), 1.56);
        // the right stick turning the view: the stick is read in it at once
        assert_eq!(s.step([-0.7, -0.7], 1.9, true, 0.5, 0.26), 1.9);
        // let go: the next push takes the view as it is
        s.step([0.0, 0.0], 2.0, false, 0.5, 0.26);
        assert_eq!(s.step(left, 2.1, false, 0.5, 0.26), 2.1);
    }
}
