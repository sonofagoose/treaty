//! The right stick, as Gameguy read it: nothing inside its dead middle; past it the push raised to
//! a power, so a small push is fine and a full one fast; the turn and the dial's travel easing
//! toward what the stick asks; the dial slowing toward either end. Pushed left the view turns
//! left; pushed up the eye comes down and looks up; either reversed if content says.

use super::{DT, Follow, View};

/// One step of the hand on `f`: true while the stick is pushed past its dead middle.
pub(super) fn step(f: &mut Follow, v: &View, stick: [f32; 2]) -> bool {
    let rate = |push: f32| {
        let t = ((push.abs() - v.look_dead) / (1.0 - v.look_dead).max(1e-3)).clamp(0.0, 1.0);
        libm::powf(t, v.look_power).copysign(push)
    };
    let way = |invert: bool| if invert { -1.0 } else { 1.0 };
    // pushed right the view turns right (its bearing grows); pushed down the dial rises, the eye
    // going up to look down; pushed up, down to look up
    let want_turn = way(v.invert_turn) * rate(stick[0]) * v.turn_most;
    let want_dial = way(v.invert_tilt) * rate(stick[1]) * v.dial_most;
    f.turn_v += (want_turn - f.turn_v) * v.look_ease;
    f.dial_v += (want_dial - f.dial_v) * v.look_ease;
    if want_turn == 0.0 && f.turn_v.abs() < 1e-3 {
        f.turn_v = 0.0;
    }
    if want_dial == 0.0 && f.dial_v.abs() < 1e-3 {
        f.dial_v = 0.0;
    }
    f.look[0] += f.turn_v * DT;
    // the dial slows over its last part toward either end
    let room = 1.0 - f.look[1].abs();
    let mut dial_v = f.dial_v;
    if (dial_v > 0.0) == (f.look[1] > 0.0) && room < v.dial_soft {
        dial_v *= (room / v.dial_soft.max(1e-3)).max(0.1);
    }
    f.look[1] = (f.look[1] + dial_v * DT).clamp(-1.0, 1.0);
    stick[0].abs() > v.look_dead || stick[1].abs() > v.look_dead
}
