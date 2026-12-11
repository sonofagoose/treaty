//! The songbook's pages for the fight and the swell: the strike, the dodge and the pocket, the
//! tether and the way home, the swell and its landing. Drawn without words, as every page is: the
//! moment drawn small, Drip's beats across its foot, and the handheld with the control lit in the
//! rhythm the thing wants.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use accord_draw::hud::Control;
use accord_draw::{BONE, Draw, TEAL, colour_of};
use treaty_play::done::Page;

use super::book::{Creature, Sheet, alpha, arc, aster, creature, drip, hum, ripple, ticks};

/// The pocket's warm, as the world draws it.
const WARM: [f32; 4] = [1.0, 0.72, 0.42, 1.0];
/// The lift's root, F: the terrace's nipper.
const LIFT: i32 = -1;

/// A press on beat `on` of a phrase now at beat `at`: bright on the beat, fading within it.
fn pressed(at: f32, on: f32) -> f32 {
    let d = at - on;
    if (0.0..1.0).contains(&d) {
        (-d * 5.0).exp()
    } else {
        0.0
    }
}

fn mix(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

fn toward(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[1] - a[1]).atan2(b[0] - a[0])
}

pub(super) fn page(d: &mut Draw, s: &Sheet, p: Page, t: f32, beat_s: f32, drawn: f32) {
    match p {
        Page::Strike => strike(d, s, t, beat_s, drawn),
        Page::Dodge => dodge(d, s, t, beat_s, drawn),
        Page::Tether => tether(d, s, t, beat_s, drawn),
        Page::Swell => swell(d, s, t, beat_s, drawn),
        _ => {}
    }
}

/// A strike from `me` toward `to`, `since` beats ago: an arc sweeping out before Hum in a fifth of a
/// second, in the colour of the note it plays.
fn sweep(
    d: &mut Draw,
    s: &Sheet,
    me: [f32; 2],
    to: [f32; 2],
    since: f32,
    beat_s: f32,
    c: [f32; 4],
) {
    if !(0.0..1.0).contains(&since) {
        return;
    }
    let reach = 100.0;
    let out = (since * beat_s / 0.2).min(1.0);
    let face = toward(me, to);
    // within about 69 degrees of the way he faces
    arc(
        d,
        s,
        me,
        reach * (0.55 + 0.45 * out),
        [face - 1.2, face + 1.2],
        2.4,
        alpha(c, (1.0 - since) * 0.9),
    );
}

/// The left face on each of three beats: before Hum an arc sweeps out in the colour of the note the
/// strike plays (the chord's next: root, fifth, root), the creature in front flashes and calms a
/// step, and the note runs on as a ring that strikes a farther one more weakly; on the fourth beat
/// the near one is calm, and listens.
fn strike(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
    let at = (t % (4.0 * beat_s)) / beat_s;
    let me = [100.0, 280.0];
    let near = [195.0, 262.0];
    let far_one = [330.0, 226.0];
    let notes = [0, 1, 0];
    let mut hit = 0.0_f32;
    let mut wave_hit = 0.0_f32;
    for (k, &n) in notes.iter().enumerate() {
        let since = at - k as f32;
        sweep(d, s, me, near, since, beat_s, alpha(colour_of(n), drawn));
        hit = hit.max(pressed(at, k as f32));
        // the wave: on from the reach at the speed of sound, weaker as it goes, to 25 m
        if (0.0..1.0).contains(&since) {
            let r = 100.0 + since * 260.0;
            let weak = 1.0 - 0.6 * ((r - 100.0) / 180.0).clamp(0.0, 1.0);
            if r < 290.0 {
                ripple(d, s, me, r, 1.4, alpha(colour_of(n), 0.35 * weak * drawn));
            }
            let past = r - far(me, far_one);
            if past > 0.0 {
                wave_hit = wave_hit.max(0.4 * (1.0 - past / 40.0).max(0.0));
            }
        }
    }
    let struck = (at.floor() + 1.0).min(3.0);
    let calm = at >= 3.0;
    creature(
        d,
        s,
        Creature {
            at: near,
            r: 16.0,
            fifths: LIFT,
            jag: 1.0 - struck / 3.0,
            light: 0.55 + 0.45 * hit,
        },
        t,
        drawn,
    );
    if calm {
        // calm, it stops and listens: a soft ring round it
        let u = at - 3.0;
        s.ring(
            d,
            near,
            22.0 + 6.0 * u,
            1.2,
            alpha(BONE, 0.5 * (1.0 - u) * drawn),
        );
    }
    creature(
        d,
        s,
        Creature {
            at: far_one,
            r: 13.0,
            fifths: LIFT,
            jag: 1.0,
            light: 0.4 + wave_hit,
        },
        t,
        drawn,
    );
    hum(d, s, me, 10.0, 0.5 + 0.5 * hit, drawn);
    drip(d, s, [me[0], me[1] - 32.0], 0.5, drawn);
    ticks(d, s, 4.0, beat_s, t, drawn);
    let ctl: &[Control] = if at < 3.0 { &[Control::Left] } else { &[] };
    s.hands(d, ctl, hit, drawn);
}

/// The pocket's arcs in the page's corners, warm, `depth` deep.
fn pocket(d: &mut Draw, s: &Sheet, depth: f32, drawn: f32) {
    for (c, a0) in [
        ([26.0, 26.0], 0.0),
        ([614.0, 26.0], FRAC_PI_2),
        ([614.0, 440.0], PI),
        ([26.0, 440.0], PI + FRAC_PI_2),
    ] {
        arc(
            d,
            s,
            c,
            70.0,
            [a0, a0 + FRAC_PI_2],
            2.0,
            alpha(WARM, 0.45 * depth * drawn),
        );
    }
}

/// A creature winds up on Hum for a beat, drawing in and brightening, and Drip on his head turns
/// to it in its colour; it lands on the next tick, and A on that tick steps Hum aside: the pocket
/// opens, warm in the corners, the creature carried on slowly to where he stood, and his strikes on
/// the beats after ring bright.
fn dodge(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
    let at = (t % (4.0 * beat_s)) / beat_s;
    let stood = [130.0, 212.0];
    let aside = [130.0, 300.0];
    let from = [290.0, 190.0];
    let land = 1.0;
    let step = ((at - land) / 0.25).clamp(0.0, 1.0);
    let me = mix(stood, aside, 1.0 - (1.0 - step) * (1.0 - step));
    let open = at >= land;
    let depth = if open {
        ((at - land) / 0.2).min(1.0) * ((4.0 - at) / 0.3).min(1.0)
    } else {
        0.0
    };
    if open {
        pocket(d, s, depth, drawn);
        // where the dodge was, a ring left behind
        let u = at - land;
        s.ring(
            d,
            stood,
            12.0 + 8.0 * u,
            1.2,
            alpha(BONE, 0.5 * depth * drawn),
        );
    }
    // winding up it draws in and brightens; landed, it slides on at the pocket's pace
    let (c_at, r, light) = if open {
        (mix(from, stood, ((at - land) / 2.0).min(1.0)), 12.0, 0.9)
    } else {
        (from, 18.0 - 6.0 * at, 0.6 + 0.4 * at)
    };
    let mut hit = 0.0_f32;
    for b in [2.0, 3.0] {
        hit = hit.max(pressed(at, b));
        sweep(d, s, me, c_at, at - b, beat_s, alpha(TEAL, drawn));
    }
    creature(
        d,
        s,
        Creature {
            at: c_at,
            r,
            fifths: LIFT,
            jag: 1.0 - 0.3 * (at - land).max(0.0) / 3.0,
            light: (light + 0.4 * hit).min(1.0),
        },
        t,
        drawn,
    );
    hum(d, s, me, 10.0, 0.5 + 0.5 * hit, drawn);
    // Drip on Hum's head, turned to the danger in its colour while it winds
    let head = [me[0], me[1] - 32.0];
    drip(d, s, head, 0.5, drawn);
    if !open {
        let a = toward(head, from);
        s.line(
            d,
            head,
            [head[0] + 16.0 * a.cos(), head[1] + 16.0 * a.sin()],
            2.0,
            alpha(colour_of(LIFT), (0.6 + 0.4 * at) * drawn),
        );
    }
    ticks(d, s, 4.0, beat_s, t, drawn);
    let (ctl, glow): (&[Control], f32) = if (land..2.0).contains(&at) {
        (&[Control::Right], pressed(at, land))
    } else if at >= 2.0 {
        (&[Control::Left], hit)
    } else {
        (&[], 0.0)
    };
    s.hands(d, ctl, glow, drawn);
}

/// R2 held by a calm creature that listens: a tether runs to it; L1 steps the chord to its own and
/// it locks; L2 steps home, and it blooms into a light that circles Hum.
fn tether(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
    let at = (t % (8.0 * beat_s)) / beat_s;
    let me = [130.0, 280.0];
    let one = [260.0, 250.0];
    let humming = at < 7.0;
    let chord = if (2.0..4.0).contains(&at) { LIFT } else { 0 };
    let locked = at >= 2.0;
    let home = at >= 4.0;
    // the chord under Hum, a ring at his feet in its colour
    s.ring(
        d,
        [me[0], me[1] + 8.0],
        24.0,
        1.6,
        alpha(colour_of(chord), 0.6 * drawn),
    );
    if home {
        // it blooms where it was and comes round to circle Hum
        let u = ((at - 4.0) / 0.75).min(1.0);
        let a = (at - 4.0) * TAU / 4.0 - FRAC_PI_2;
        let round = [me[0] + 34.0 * a.cos(), me[1] - 10.0 + 14.0 * a.sin()];
        let p = mix(one, round, u * u * (3.0 - 2.0 * u));
        let bloom = (1.0 - (at - 4.0) / 0.6).max(0.0);
        if bloom > 0.0 {
            s.ring(
                d,
                one,
                14.0 + 30.0 * (1.0 - bloom),
                1.6,
                alpha(colour_of(LIFT), bloom * drawn),
            );
        }
        s.ring(d, p, 4.0, 2.4, alpha(colour_of(LIFT), 0.95 * drawn));
    } else {
        creature(
            d,
            s,
            Creature {
                at: one,
                r: 15.0,
                fifths: LIFT,
                jag: 0.0,
                light: if locked { 1.0 } else { 0.7 },
            },
            t,
            drawn,
        );
        if locked {
            s.ring(d, one, 22.0, 1.6, alpha(colour_of(LIFT), 0.8 * drawn));
        }
        // the tether, a line that quivers from Hum to it
        if at >= 0.25 {
            let n = 14;
            let pt = |k: usize| {
                let f = k as f32 / n as f32;
                let p = mix(me, one, f);
                let wave = (f * PI).sin() * 3.0 * (t * 7.0 + f * 9.0).sin();
                [p[0], p[1] + wave]
            };
            for k in 0..n {
                s.line(
                    d,
                    pt(k),
                    pt(k + 1),
                    1.4,
                    alpha(colour_of(LIFT), if locked { 0.85 } else { 0.5 } * drawn),
                );
            }
        }
    }
    hum(
        d,
        s,
        me,
        10.0 + if humming { 2.0 } else { 0.0 },
        if humming { 1.0 } else { 0.5 },
        drawn,
    );
    drip(d, s, [me[0], me[1] - 34.0], 0.5, drawn);
    ticks(d, s, 8.0, beat_s, t, drawn);
    let mut ctl = Vec::with_capacity(2);
    if humming {
        ctl.push(Control::R2);
    }
    if (2.0..2.5).contains(&at) {
        ctl.push(Control::L1);
    }
    if (4.0..4.5).contains(&at) {
        ctl.push(Control::L2);
    }
    s.hands(d, &ctl, 1.0, drawn);
}

/// R2 held from the one, Drip awake and ticking and Hum growing through the bar, a ring round him
/// for each beat held; let go on the next one and the chord rings out from him across the ground,
/// each thing in the chord answering as it reaches it, and one not in the chord keeping still.
fn swell(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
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
