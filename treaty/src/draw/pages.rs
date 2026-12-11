//! The songbook's pages, one for each thing Hum can do, drawn without words.

use accord_draw::hud::Control;
use accord_draw::{BONE, Draw, TEAL, colour_of};
use treaty_play::Play;
use treaty_play::done::Page;

use super::book::{Sheet, alpha, aster, basin, drip, held, hum, ripple, spigot, through, ticks};

pub(super) fn page(d: &mut Draw, s: &Sheet, o: &Play, p: Page, t: f32, beat_s: f32, drawn: f32) {
    match p {
        Page::Strike | Page::Dodge | Page::Tether | Page::Swell => {
            super::deeds::page(d, s, p, t, beat_s, drawn);
        }
        Page::Walk => {
            // the left stick walks Hum up to the spigot, where the drops fall; the right stick
            // turns the view round him
            let along = (t % 3.0) / 3.0;
            let at = [190.0, 340.0 - along * 150.0];
            s.line(
                d,
                [190.0, 344.0],
                [190.0, at[1] + 4.0],
                1.4,
                alpha(BONE, 0.35 * drawn),
            );
            spigot(d, s, [190.0, 170.0], 0.0, 0.5, drawn);
            let fall = (t / beat_s) % 1.0;
            s.line(
                d,
                [224.0, 128.0 + 30.0 * fall * fall],
                [224.0, 132.0 + 30.0 * fall * fall],
                2.0,
                alpha(TEAL, drawn),
            );
            hum(d, s, at, 10.0, 0.3, drawn);
            let turn = t * 0.8;
            for k in 0..3 {
                let a = turn + k as f32 * 2.1;
                s.line(
                    d,
                    [190.0 + 70.0 * a.cos(), 140.0 + 22.0 * a.sin()],
                    [
                        190.0 + 70.0 * (a + 0.6).cos(),
                        140.0 + 22.0 * (a + 0.6).sin(),
                    ],
                    1.6,
                    alpha(TEAL, 0.5 * drawn),
                );
            }
            s.hands(
                d,
                &[Control::LeftStick, Control::RightStick],
                0.6 + 0.4 * (t * 3.0).sin(),
                drawn,
            );
        }
        Page::Call => {
            // R1 on each beat of a bar: a ring runs out from Hum, and far off an aster answers as
            // the ring reaches it
            let g = held(1.0, 0.0, 0.3, beat_s, t);
            let age = through(1.0, beat_s, t);
            let me = [100.0, 280.0];
            hum(d, s, me, 10.0, g, drawn);
            drip(d, s, [me[0], me[1] - 32.0], g, drawn);
            ripple(
                d,
                s,
                me,
                12.0 + age * 190.0,
                2.0,
                alpha(BONE, (1.0 - age) * 0.8 * drawn),
            );
            // the aster stands 160 from Hum: it flashes as the ring reaches it, and fades
            let past = age * 190.0 - 160.0;
            let flash = if past > 0.0 {
                (1.0 - past / 30.0).max(0.0)
            } else {
                0.0
            };
            aster(d, s, [260.0, 200.0], 80.0, 0, 0.3 + 0.7 * flash, drawn);
            ticks(d, s, 4.0, beat_s, t, drawn);
            s.hands(d, &[Control::R1], g, drawn);
        }
        Page::Hum => {
            // R2 in on Drip's beat: he sings with Hum at once, and the shape of the fifth they
            // sing blooms between them; in off the beat, Hum hums alone and Drip keeps his beat
            let at = (t % (4.0 * beat_s)) / beat_s;
            let joined = at >= 1.0;
            let bloom = ((at - 1.0) * 2.0).clamp(0.0, 1.0);
            hum(
                d,
                s,
                [110.0, 250.0],
                12.0 + if joined { 3.0 } else { 0.0 },
                if joined { 1.0 } else { 0.4 },
                drawn,
            );
            drip(d, s, [230.0, 250.0], if joined { 1.0 } else { 0.4 }, drawn);
            let (cx, cy) = (170.0, 250.0);
            let n = 60;
            let shown = (n as f32 * bloom) as usize;
            for k in 0..shown {
                let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
                let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
                s.line(
                    d,
                    [
                        cx + 30.0 * (3.0 * a0 + t * 0.5).sin(),
                        cy + 24.0 * (2.0 * a0).sin(),
                    ],
                    [
                        cx + 30.0 * (3.0 * a1 + t * 0.5).sin(),
                        cy + 24.0 * (2.0 * a1).sin(),
                    ],
                    1.8,
                    alpha(TEAL, 0.85 * drawn),
                );
            }
            if (1.0..2.0).contains(&at) {
                let u = at - 1.0;
                s.ring(
                    d,
                    [cx, cy],
                    30.0 + 90.0 * u,
                    2.0,
                    alpha(colour_of(0), (1.0 - u) * drawn),
                );
            }
            ticks(d, s, 4.0, beat_s, t, drawn);
            // R2 goes down on the beat and is held
            s.hands(
                d,
                &[Control::R2],
                if joined {
                    1.0
                } else {
                    (-(at % 1.0) * 5.0).exp() * 0.5
                },
                drawn,
            );
        }
        Page::Chords => {
            // L1 the lift (F), L2 the lean (G), back home between: the asters of the chord wake,
            // and Hum's body leaps on the lift and runs on the lean
            let k = ((t / (2.0 * beat_s)) as usize) % 4;
            let (lit, root, ctl): (&[i32], i32, Option<Control>) = match k {
                1 => (&[11, 3, 0], 11, Some(Control::L1)),
                3 => (&[1, 5, 2], 1, Some(Control::L2)),
                _ => (&[0, 4, 1], 0, None),
            };
            for (i, f) in [0, 4, 1, 11, 3, 5, 2].iter().enumerate() {
                let x = 70.0 + i as f32 * 40.0;
                let awake = lit.contains(f);
                aster(
                    d,
                    s,
                    [x, 230.0],
                    70.0 + 10.0 * (i % 2) as f32,
                    *f,
                    if awake { 1.0 } else { 0.18 },
                    drawn,
                );
            }
            let u = (t % (2.0 * beat_s)) / (2.0 * beat_s);
            let lift = if root == 11 {
                40.0 * (std::f32::consts::PI * u).sin()
            } else {
                0.0
            };
            let run = if root == 1 { 60.0 * u } else { 0.0 };
            hum(d, s, [170.0 + run, 300.0 - lift], 10.0, 0.5, drawn);
            let first = u < 0.25;
            let lit: Vec<Control> = ctl.filter(|_| first).into_iter().collect();
            s.hands(d, &lit, 1.0, drawn);
        }
        Page::Third => {
            // every landmark's water is in the basin and its rings are lit, so the spigot lights;
            // the left stick walks Hum to it, and there the third rings out over him and the
            // water comes
            let along = (t % 4.0) / 4.0;
            let walk = (along / 0.7).min(1.0);
            let come = along >= 0.7;
            spigot(d, s, [300.0, 300.0], 0.0, 1.0, drawn);
            s.ring(d, [334.0, 252.0], 7.0, 1.8, alpha(TEAL, drawn));
            basin(d, s, o, [300.0, 300.0], drawn);
            let at = [80.0 + 186.0 * walk * (2.0 - walk), 300.0];
            hum(d, s, at, 10.0, if come { 1.0 } else { 0.4 }, drawn);
            drip(
                d,
                s,
                [at[0], at[1] - 42.0],
                if come { 1.0 } else { 0.5 },
                drawn,
            );
            if come {
                let u = ((along - 0.7) / 0.3).min(1.0);
                // the third, the chord's warmth, ringing out from the spigot
                s.ring(
                    d,
                    [300.0, 220.0],
                    12.0 + 80.0 * u,
                    2.0,
                    alpha(colour_of(4), (1.0 - u) * drawn),
                );
                for k in 0..4 {
                    let x = 334.0 + k as f32 * 10.0;
                    s.line(
                        d,
                        [x, 262.0 + 40.0 * u],
                        [x + 3.0, 272.0 + 40.0 * u],
                        2.0,
                        alpha(TEAL, (1.0 - u) * drawn),
                    );
                }
            }
            let lit: &[Control] = if come { &[] } else { &[Control::LeftStick] };
            s.hands(d, lit, 1.0, drawn);
        }
        Page::Jump => {
            // the bottom face: up, and down again
            let u = through(4.0, beat_s, t);
            let up = 110.0 * (std::f32::consts::PI * (u * 1.6).min(1.0)).sin();
            s.line(
                d,
                [60.0, 312.0],
                [320.0, 312.0],
                1.4,
                alpha(BONE, 0.3 * drawn),
            );
            hum(d, s, [80.0 + u * 220.0, 300.0 - up], 10.0, 0.5, drawn);
            s.hands(d, &[Control::Bottom], held(4.0, 0.0, 0.3, beat_s, t), drawn);
        }
        Page::Run => {
            // the right face held while the left stick walks: faster; then, standing, the right face
            // pressed alone with nothing near: a dash that covers ground in an instant
            let u = t % 4.0;
            let (x, ctl, glow): (f32, &[Control], f32) = if u < 2.0 {
                let x = 60.0 + u / 2.0 * 140.0;
                for k in 0..4 {
                    let back = (k + 1) as f32 * 14.0;
                    s.line(
                        d,
                        [x - back - 8.0, 278.0 + k as f32 * 3.0],
                        [x - back + 4.0, 278.0 + k as f32 * 3.0],
                        1.4,
                        alpha(BONE, 0.5 * drawn),
                    );
                }
                (x, &[Control::Right, Control::LeftStick], 1.0)
            } else if u < 2.6 {
                (200.0, &[], 0.0)
            } else {
                let dash = ((u - 2.6) / 0.15).min(1.0);
                let x = 200.0 + 120.0 * dash;
                let fade = (1.0 - (u - 2.6) / 0.6).max(0.0);
                s.line(
                    d,
                    [200.0, 280.0],
                    [x - 12.0, 280.0],
                    2.0,
                    alpha(BONE, 0.6 * fade * drawn),
                );
                (x, &[Control::Right], (-(u - 2.6) * 5.0).exp())
            };
            hum(d, s, [x, 280.0], 10.0, 0.5, drawn);
            s.hands(d, ctl, glow, drawn);
        }
        Page::Under => {
            // down on the cross: the chord under home, its colours one step under; up: back
            let under = held(4.0, 0.0, 2.0, beat_s, t) > 0.0;
            let lit: &[i32] = if under { &[3, 0, 4] } else { &[0, 4, 1] };
            for (i, f) in [3, 0, 4, 1].iter().enumerate() {
                let x = 90.0 + i as f32 * 55.0;
                aster(
                    d,
                    s,
                    [x, 250.0 + if under { 20.0 } else { 0.0 }],
                    80.0,
                    *f,
                    if lit.contains(f) { 1.0 } else { 0.18 },
                    drawn,
                );
            }
            hum(d, s, [190.0, 320.0], 10.0, 0.5, drawn);
            let at = (t % (4.0 * beat_s)) / beat_s;
            let ctl: &[Control] = if at < 0.3 {
                &[Control::Down]
            } else if (2.0..2.3).contains(&at) {
                &[Control::Up]
            } else {
                &[]
            };
            s.hands(d, ctl, 1.0, drawn);
        }
        Page::Wheel => {
            // R1 held: the whole wheel; the right stick points at a chord; let go there
            let u = (t % 4.0) / 4.0;
            let (cx, cy) = (190.0, 230.0);
            let open = (u * 3.0).min(1.0);
            s.ring(d, [cx, cy], 110.0 * open, 1.6, alpha(BONE, 0.5 * drawn));
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                let pointed = k == 1 && u > 0.45;
                let c = colour_of(k);
                s.line(
                    d,
                    [cx + 40.0 * a.sin() * open, cy - 40.0 * a.cos() * open],
                    [cx + 110.0 * a.sin() * open, cy - 110.0 * a.cos() * open],
                    if pointed { 3.5 } else { 1.2 },
                    alpha(c, if pointed { 0.95 } else { 0.35 } * drawn),
                );
            }
            hum(d, s, [cx, cy], 10.0, 0.5, drawn);
            let holding = u < 0.8;
            let ctl: &[Control] = if u > 0.45 && holding {
                &[Control::R1, Control::RightStick]
            } else if holding {
                &[Control::R1]
            } else {
                &[]
            };
            s.hands(d, ctl, 1.0, drawn);
        }
        Page::Pool => {
            // once the water runs: walk into the pool, and lie down in it
            let u = (t % 5.0) / 5.0;
            s.ring(d, [230.0, 260.0], 60.0, 2.0, alpha(TEAL, 0.7 * drawn));
            for k in 0..3 {
                let f = (t * 0.6 + k as f32 / 3.0) % 1.0;
                s.ring(
                    d,
                    [230.0, 260.0],
                    10.0 + 50.0 * f,
                    1.2,
                    alpha(TEAL, 0.4 * (1.0 - f) * drawn),
                );
            }
            let x = 80.0 + 150.0 * (u * 1.6).min(1.0);
            if u < 0.7 {
                hum(d, s, [x, 270.0], 10.0, 0.5, drawn);
            } else {
                s.line(
                    d,
                    [x - 14.0, 266.0],
                    [x + 14.0, 266.0],
                    3.0,
                    alpha(BONE, 0.8 * drawn),
                );
            }
            s.hands(
                d,
                &[Control::LeftStick],
                if u < 0.6 { 1.0 } else { 0.0 },
                drawn,
            );
        }
        Page::Well => {
            // the second evening: stand in the well and go under home, down with the water
            let at = (t % (4.0 * beat_s)) / beat_s;
            let down = if at > 1.0 {
                ((at - 1.0) / 2.5).min(1.0)
            } else {
                0.0
            };
            for k in 0..6 {
                let f = (t * 0.5 + k as f32 / 6.0) % 1.0;
                s.ring(
                    d,
                    [190.0, 200.0 + 140.0 * f],
                    50.0 * (1.0 - 0.5 * f),
                    1.2,
                    alpha(TEAL, 0.6 * (1.0 - f) * drawn),
                );
            }
            s.line(
                d,
                [130.0, 200.0],
                [250.0, 200.0],
                1.4,
                alpha(BONE, 0.35 * drawn),
            );
            hum(
                d,
                s,
                [190.0, 200.0 + 120.0 * down],
                10.0,
                0.5,
                drawn * (1.0 - 0.6 * down),
            );
            s.hands(d, if at < 0.3 { &[Control::Down] } else { &[] }, 1.0, drawn);
        }
        Page::Cave => {
            // under the Garden the ground sings A and E; held, R2 sings Hum's own note between
            // them, and the place is minor because he is standing in it
            let g = held(4.0, 0.5, 3.5, beat_s, t);
            let me = [190.0, 250.0];
            let (a, e) = (o.cave_note(0), o.cave_note(1));
            let fifths = |n: Option<sonido_theory::Note>| n.map_or(0, |n| i32::from(n.cell()));
            s.ring(d, me, 90.0, 2.4, alpha(colour_of(fifths(a)), 0.7 * drawn));
            s.ring(d, me, 60.0, 2.4, alpha(colour_of(fifths(e)), 0.7 * drawn));
            s.ring(
                d,
                me,
                75.0,
                2.4 + 1.0 * g,
                alpha(colour_of(i32::from(o.chords.day.cell())), g * drawn),
            );
            hum(d, s, me, 10.0 + 3.0 * g, g, drawn);
            ticks(d, s, 4.0, beat_s, t, drawn);
            s.hands(d, &[Control::R2], g, drawn);
        }
    }
}
