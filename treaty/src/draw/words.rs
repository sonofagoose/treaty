//! Over the world: the whole wheel while R1 is held, and Drip's words and asks beside him.

use accord_draw::hud::Control;
use accord_draw::{BONE, Draw, TEAL};
use accord_world::RATE;
use treaty_play::{Button, Lit, Play};

/// The handheld's control for an ask's button.
fn control_of(b: Button) -> Control {
    match b {
        Button::L1 | Button::Toward => Control::L1,
        Button::L2 => Control::L2,
        Button::R1 => Control::R1,
        Button::R2 => Control::R2,
        Button::Top => Control::Top,
        Button::Left => Control::Left,
        Button::Right => Control::Right,
        Button::Bottom => Control::Bottom,
        Button::Up => Control::Up,
        Button::Down => Control::Down,
    }
}

use super::with;

/// The wheel, the caption, the ask and the marks of the bar, over the world at `now`.
pub fn draw(o: &Play, d: &mut Draw, now: u64) {
    let g = &o.harmony;
    // in a place, Drip rides on Hum's head: the asks stand small beside him there (found while the
    // world's camera is still set)
    let by_head = if o.free() && o.drip_shown() {
        d.project(o.lay(o.drip_at(now)))
    } else {
        None
    };
    // the pocket: warm arcs in the corners while time is thick, and where the dodge was, a ring
    // left behind
    if o.combat.in_pocket(now) {
        let depth = o.fight.feel.audio.depth;
        if let Some((at, when)) = o.fight.dodged {
            let t = now.saturating_sub(when) as f32 / RATE as f32;
            d.ground_ring(
                [at[0], at[1] + 0.03, at[2]],
                0.6 + 0.4 * t,
                0.06,
                with(BONE, 0.5 * depth),
            );
        }
        d.set_camera(None);
        let (w, h) = d.size();
        let (w, h) = (w as f32, h as f32);
        let warm = [1.0, 0.72, 0.42, 1.0];
        for (cx, cy, a0) in [(0.0, 0.0, 0.0), (w, 0.0, 1.0), (w, h, 2.0), (0.0, h, 3.0)] {
            let n = 10;
            for k in 0..n {
                let t0 = (a0 + k as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
                let t1 = (a0 + (k + 1) as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
                let r = h * 0.18;
                d.line(
                    [cx + r * t0.cos(), cy + r * t0.sin()],
                    [cx + r * t1.cos(), cy + r * t1.sin()],
                    2.0,
                    with(warm, 0.35 * depth),
                );
            }
        }
    }
    // the whole wheel, R1 held: the key's six chords lit, the chord under Hum brightest, each creature
    // of the place a mark on its wedge, bright as it winds up; and after any change of chord, the
    // compass, the same wheel small at the top right for three seconds, naming the chord
    let key = g.home.key.tonic_cell();
    let mut lit: Vec<(usize, f32)> = Vec::with_capacity(8);
    for by in [-1i32, 0, 1] {
        let at = sonido_theory::Cell::major(key).turned(by).at as usize;
        lit.push((at, 0.45));
        lit.push((12 + at, 0.3));
    }
    lit.push((usize::from(g.cell.index()), 1.0));
    let (w, h) = d.size();
    if o.wheel_open(now) {
        d.set_camera(None);
        let centre = [w as f32 * 0.5, h as f32 * 0.5];
        let radius = h as f32 * 0.36;
        accord_draw::hud::wheel(d, centre, radius, &lit, 1.0);
        for c in &o.here().pack.creatures {
            let at = accord_draw::hud::cell_centre(centre, radius, usize::from(c.cell.index()));
            let winding = matches!(
                c.state,
                accord_world::combat::State::WindUp { .. }
                    | accord_world::combat::State::Lunge { .. }
            );
            d.ring(
                at,
                radius * 0.05,
                3.0,
                super::with(
                    super::chord_colour(c.cell),
                    if winding { 1.0 } else { 0.55 },
                ),
            );
        }
        if let Some(p) = o.chords.pointing {
            let at = accord_draw::hud::cell_centre(centre, radius, usize::from(p.index()));
            d.ring(at, radius * 0.2, 2.5, BONE);
        }
    } else if let Some(changed) = o.chords.changed_at
        && now >= changed
    {
        let t = (now - changed) as f32 / RATE as f32;
        let alpha = ((t + 0.1) / 0.17).min((3.0 - t) / 0.75).clamp(0.0, 1.0);
        if alpha > 0.0 {
            d.set_camera(None);
            let centre = [w as f32 - 72.0, 68.0];
            accord_draw::hud::wheel(d, centre, 52.0, &lit, alpha);
            let name = g.cell.name();
            let size = 13.0;
            let tw = Draw::text_width(size, name);
            d.text(
                [centre[0] - tw * 0.5, centre[1] + 60.0],
                size,
                super::with(super::chord_colour(g.cell), alpha),
                name,
            );
        }
    }
    // the words and the asks sit by Drip, the one who speaks and keeps the beat: his line above
    // him, the handheld beside him with the shoulder he asks for lit (R1 flashing on his beat, R2
    // glowing to be held), and under him the marks of the bar being made
    let (w, h) = d.size();
    let (w, h) = (w as f32, h as f32);
    let by_drip = if o.drip_shown() && o.scene.stand < 0.01 {
        d.project(o.lay(o.drip_at(now)))
    } else {
        None
    };
    let anchor = by_drip.map_or([w * 0.5, h * 0.3], |a| {
        [
            a[0].clamp(w * 0.25, w * 0.75),
            a[1].clamp(h * 0.18, h * 0.7),
        ]
    });
    d.set_camera(None);
    if let Some((text, since)) = &o.scene.caption {
        let s = (now.saturating_sub(*since)) as f32 / RATE as f32;
        let fade = (s / 0.3).min(1.0) * ((o.n.captions.seconds - s) / 0.4).clamp(0.0, 1.0);
        let size = 17.0;
        let tw = Draw::text_width(size, text);
        let y = if by_drip.is_some() {
            (anchor[1] - 78.0).max(h * 0.04)
        } else {
            h * 0.82
        };
        d.text(
            [((anchor[0] - tw * 0.5).clamp(12.0, w - tw - 12.0)), y],
            size,
            with(TEAL, fade),
            text,
        );
    }
    // the handheld and the marks stand to the right of the spigot, clear of its outline; in a
    // place, small beside Drip on Hum's head
    let side = [(anchor[0] + w * 0.25).min(w - 70.0), anchor[1]];
    if let Some(a) = o.ask() {
        let bp = if o.clock.started(now) {
            o.clock.part(now)
        } else {
            1.0
        };
        // flashing on Drip's beat for what is judged where it comes in (a call, a hum, a dodge, a
        // let-go), glowing for what is held or simply done
        let glow = match a.lit {
            Lit::Tick => (-bp * 5.0).exp(),
            // breathing, so that the eye finds it
            Lit::Glow => {
                let s = now as f32 / RATE as f32;
                0.6 + 0.4 * (s * std::f32::consts::TAU * 0.7).sin().abs()
            }
        };
        let (scale, at, words_at) = match by_head {
            Some(p) => {
                let s = 0.5;
                let x = (p[0] + 26.0).clamp(8.0, w - 100.0 * s - 8.0);
                let y = (p[1] - 150.0 * s - 18.0).clamp(8.0, h - 150.0 * s - 30.0);
                (s, [x, y], [x + 50.0 * s, y + 150.0 * s + 14.0])
            }
            None => {
                let s = 0.55;
                (
                    s,
                    [side[0] - 50.0 * s, side[1] - 120.0 * s],
                    [side[0], side[1] + 44.0],
                )
            }
        };
        accord_draw::hud::handheld(d, at, scale, &[control_of(a.button)], glow, 0.95);
        if !a.words.is_empty() {
            let size = 13.0;
            let lw = Draw::text_width(size, a.words);
            d.text(
                [
                    (words_at[0] - lw * 0.5).clamp(8.0, w - lw - 8.0),
                    words_at[1],
                ],
                size,
                with(accord_draw::hud::LIT, 0.55 + 0.45 * glow),
                a.words,
            );
        }
    }
    if let Some((done, of)) = o.marks() {
        let of = of.max(1);
        for i in 0..of {
            let x = side[0] + (i as f32 - (of - 1) as f32 * 0.5) * 20.0;
            let y = side[1] + 76.0;
            if i < done {
                d.ring([x, y], 6.0, 2.6, with(TEAL, 1.0));
                d.ring([x, y], 2.0, 2.0, with(TEAL, 1.0));
            } else {
                d.ring([x, y], 6.0, 1.4, with(BONE, 0.35));
            }
        }
    }
}
