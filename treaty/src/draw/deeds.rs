//! The songbook's pages for the fight: the jump over a ring, the strike, the dodge and the pocket,
//! the tether and the way home. The swell's is in `swell.rs`. Drawn without words, as every page is: the
//! moment drawn small, Drip's beats across its foot, and the handheld with the control lit in the
//! rhythm the thing wants.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use accord_draw::hud::Control;
use accord_draw::{BONE, Draw, TEAL, colour_of};
use treaty_play::done::Page;

use super::book::{Creature, Sheet, alpha, arc, creature, drip, hum, ripple, ticks};

/// The pocket's warm, as the world draws it.
const WARM: [f32; 4] = [1.0, 0.72, 0.42, 1.0];
/// The lift's root, F: the terrace's nipper.
const LIFT: i32 = -1;
/// E, the root of the hollow's heavy (Em).
const HEAVY: i32 = 4;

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
        Page::Jump => jump(d, s, t, beat_s, drawn),
        Page::Strike => strike(d, s, t, beat_s, drawn),
        Page::Dodge => dodge(d, s, t, beat_s, drawn),
        Page::Tether => tether(d, s, t, beat_s, drawn),
        Page::Swell => super::swell::page(d, s, t, beat_s, drawn),
        Page::Count => super::swell::count(d, s, t, beat_s, drawn),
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

/// A ring on the ground about `foot`, seen from the side and a little above: a flat ellipse, drawn
/// only inside the page's edge.
fn ground_ring(d: &mut Draw, s: &Sheet, foot: [f32; 2], r: f32, wide: f32, c: [f32; 4]) {
    let n = 40;
    let p = |k: usize| {
        let a = k as f32 / n as f32 * TAU;
        [foot[0] + r * a.cos(), foot[1] + 0.22 * r * a.sin()]
    };
    for k in 0..n {
        let (a, b) = (p(k), p(k + 1));
        if (30.0..=340.0).contains(&a[0]) && (30.0..=340.0).contains(&b[0]) {
            s.line(d, a, b, wide, c);
        }
    }
}

/// The bottom face over a ring, seen from the side: a heavy gathers for a whole bar, drawing in and
/// brightening, Drip on Hum's head turned to it in its colour; it comes down on the one and a ring
/// runs out from it along the ground; B on that tick and Hum is in the air as it passes under him,
/// so the pocket opens, warm in the corners, and his strikes on the beats after ring bright.
fn jump(d: &mut Draw, s: &Sheet, t: f32, beat_s: f32, drawn: f32) {
    let at = (t % (8.0 * beat_s)) / beat_s;
    let ground = 312.0;
    let heavy = [270.0, 290.0];
    let land = 4.0;
    // the ring reaches Hum's feet six tenths of a beat after it comes down
    let (stand, speed) = (120.0, 250.0);
    let passes = land + (heavy[0] - stand) / speed;
    s.line(
        d,
        [50.0, ground],
        [330.0, ground],
        1.4,
        alpha(BONE, 0.3 * drawn),
    );
    // in the air for about the 0.68 s of a standing jump, 1.1 beats at 96
    let aloft = ((at - land) / 1.1).clamp(0.0, 1.0);
    let up = 70.0 * (PI * aloft).sin();
    let me = [stand, ground - 12.0 - up];
    let open = at >= passes;
    let depth = if open {
        ((at - passes) / 0.2).min(1.0) * ((8.0 - at) / 0.3).min(1.0)
    } else {
        0.0
    };
    if open {
        pocket(d, s, depth, drawn);
    }
    if at >= land {
        let r = (at - land) * speed;
        let fade = (1.0 - r / 220.0).max(0.0);
        let c = colour_of(HEAVY);
        ground_ring(
            d,
            s,
            [heavy[0], ground],
            r,
            2.4,
            alpha(c, 0.95 * fade * drawn),
        );
        ground_ring(
            d,
            s,
            [heavy[0], ground - 7.0],
            r,
            1.2,
            alpha(c, 0.5 * fade * drawn),
        );
    }
    let mut hit = 0.0_f32;
    for b in [6.0, 7.0] {
        hit = hit.max(pressed(at, b));
        sweep(d, s, me, heavy, at - b, beat_s, alpha(TEAL, drawn));
    }
    let gather = (at / land).min(1.0);
    let (r, light) = if at < land {
        (24.0 - 6.0 * gather, 0.5 + 0.5 * gather)
    } else {
        (20.0, 0.9 + 0.3 * pressed(at, land))
    };
    creature(
        d,
        s,
        Creature {
            at: heavy,
            r,
            fifths: HEAVY,
            jag: 1.0 - 0.3 * (at - land).max(0.0) / 4.0,
            light: (light + 0.4 * hit).min(1.0),
        },
        t,
        drawn,
    );
    hum(d, s, me, 10.0, 0.5 + 0.5 * hit, drawn);
    let head = [me[0], me[1] - 32.0];
    drip(d, s, head, 0.5, drawn);
    if at < land {
        let a = toward(head, heavy);
        s.line(
            d,
            head,
            [head[0] + 16.0 * a.cos(), head[1] + 16.0 * a.sin()],
            2.0,
            alpha(colour_of(HEAVY), (0.5 + 0.5 * gather) * drawn),
        );
    }
    ticks(d, s, 8.0, beat_s, t, drawn);
    let (ctl, glow): (&[Control], f32) = if (3.0..6.0).contains(&at) {
        (&[Control::Bottom], pressed(at, land))
    } else if at >= 6.0 {
        (&[Control::Left], hit)
    } else {
        (&[], 0.0)
    };
    s.hands(d, ctl, glow, drawn);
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
