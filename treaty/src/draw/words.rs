//! Over the world: the whole wheel while R1 is held, and Drip's words and asks beside him.

use accord_draw::{DRIP, Draw, HUM};
use accord_world::RATE;
use treaty_play::{Act, Opening, Play};

use super::with;

/// The wheel, the caption, the ask and the marks of the bar, over the world at `now`.
pub fn draw(o: &Play, d: &mut Draw, now: u64) {
    let g = &o.harmony;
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
                with(HUM, 0.5 * depth),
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
    if o.wheel_open(now) {
        d.set_camera(None);
        let (w, h) = d.size();
        let centre = [w as f32 * 0.5, h as f32 * 0.5];
        let radius = h as f32 * 0.36;
        let mut lit: Vec<(usize, f32)> = [0u8, 1, 11].iter().map(|&a| (a as usize, 0.45)).collect();
        lit.extend([0u8, 1, 11].iter().map(|&a| (12 + a as usize, 0.3)));
        lit.push((usize::from(g.cell.index()), 1.0));
        accord_draw::hud::wheel(d, centre, radius, &lit);
        if let Some(p) = o.chords.pointing {
            let at = accord_draw::hud::cell_centre(centre, radius, usize::from(p.index()));
            d.ring(at, radius * 0.2, 2.5, HUM);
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
            with(DRIP, fade),
            text,
        );
    }
    let shoulder = match o.act {
        Act::Opening(Opening::AskCall) | Act::Opening(Opening::Bar) => {
            Some(accord_draw::hud::Control::R1)
        }
        Act::Opening(Opening::AskHum) | Act::Opening(Opening::Humming) => {
            Some(accord_draw::hud::Control::R2)
        }
        _ => None,
    };
    // the handheld and the marks stand to the right of the spigot, clear of its outline
    let side = [(anchor[0] + w * 0.25).min(w - 70.0), anchor[1]];
    if let Some(c) = shoulder {
        let bp = if o.clock.started(now) {
            o.clock.part(now)
        } else {
            1.0
        };
        // both flash on Drip's beat: a call and a hum are each judged where they come in
        let glow = (-bp * 5.0).exp();
        let scale = 0.55;
        let at = [side[0] - 50.0 * scale, side[1] - 120.0 * scale];
        accord_draw::hud::handheld(d, at, scale, &[c], glow, 0.95);
        let label = match o.act {
            Act::Opening(Opening::AskCall) => o.n.prompt.call.as_str(),
            Act::Opening(Opening::Bar) => o.n.prompt.bar.as_str(),
            _ => o.n.prompt.hum.as_str(),
        };
        let size = 13.0;
        let lw = Draw::text_width(size, label);
        d.text(
            [(side[0] - lw * 0.5).min(w - lw - 8.0), side[1] + 44.0],
            size,
            with(accord_draw::hud::LIT, 0.55 + 0.45 * glow),
            label,
        );
    }
    if let Some((done, of)) = o.marks() {
        let of = of.max(1);
        for i in 0..of {
            let x = side[0] + (i as f32 - (of - 1) as f32 * 0.5) * 20.0;
            let y = side[1] + 76.0;
            if i < done {
                d.ring([x, y], 6.0, 2.6, with(DRIP, 1.0));
                d.ring([x, y], 2.0, 2.0, with(DRIP, 1.0));
            } else {
                d.ring([x, y], 6.0, 1.4, with(HUM, 0.35));
            }
        }
    }
}
