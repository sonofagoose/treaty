//! The songbook's page for the swell and its landing. Drawn without words, as every page is: the
//! moment drawn small, Drip's beats across its foot, and the handheld with the control lit in the
//! rhythm the thing wants.

use accord_draw::hud::Control;
use accord_draw::{Draw, colour_of};

use super::book::{Sheet, alpha, aster, drip, hum, ripple, ticks};

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// R2 held from the one, Drip awake and ticking and Hum growing through the bar, a ring round him
/// for each beat held; let go on the next one and the chord rings out from him across the ground,
/// each thing in the chord answering as it reaches it, and one not in the chord keeping still.
pub(super) fn page(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
    let at = (t % (8.0 * beat_s)) / beat_s;
    let me = [110.0, 290.0];
    let holding = at < 4.0;
    let tick = (-(at % 1.0) * 5.0).exp();
    // the asters: two in the chord (C and G, the open fifth) and one not (D)
    let asters = [
        ([205.0, 262.0], 0),
        ([275.0, 318.0], 1),
        ([335.0, 250.0], 2),
    ];
    let ring = if holding {
        0.0
    } else {
        14.0 + (at - 4.0) * 150.0
    };
    for (foot, f) in asters {
        let past = ring - far(me, foot);
        let answer = if f < 2 && !holding && past > 0.0 {
            (1.0 - past / 60.0).max(0.0)
        } else {
            0.0
        };
        aster(d, s, foot, 56.0, f, 0.3 + 0.7 * answer, drawn);
    }
    if !holding && ring < 300.0 {
        let fade = 1.0 - (ring / 300.0);
        ripple(d, s, me, ring, 2.4, alpha(colour_of(0), 0.9 * fade * drawn));
    }
    // a ring round Hum for each beat of the bar held
    if holding {
        for k in 0..=(at.floor() as usize).min(3) {
            s.ring(
                d,
                me,
                18.0 + 5.0 * k as f32,
                1.2,
                alpha(colour_of(0), 0.5 * drawn),
            );
        }
    }
    let size = if holding {
        12.0 + at * 0.5
    } else {
        10.0 + 4.0 * (-(at - 4.0) * 3.0).exp()
    };
    hum(d, s, me, size, if holding { 1.0 } else { 0.6 }, drawn);
    let awake = if holding { 0.4 + 0.6 * tick } else { 0.3 };
    drip(d, s, [me[0], me[1] - 1.9 * size - 12.0], awake, drawn);
    ticks(d, s, 8.0, beat_s, t, drawn);
    let ctl: &[Control] = if holding { &[Control::R2] } else { &[] };
    s.hands(d, ctl, 1.0, drawn);
}
