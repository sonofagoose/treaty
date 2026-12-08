//! The play on the screen, in lines of light: the place Hum is in, Drip and Hum, the calls' rings,
//! the day's song over the island, and the words and asks over it all.

mod book;
mod cave;
mod creatures;
mod garden;
mod pages;
mod terrain;
mod words;

pub use book::{Sheet, alpha, leaf};

use accord_draw::{Camera, DRIP, Draw, HUM, colour_of};
use accord_sound::Levels;
use accord_world::RATE;
use treaty_play::Source;
use treaty_play::{Phase, Play};

pub(crate) fn with(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], (c[3] * a).clamp(0.0, 1.0)]
}

/// Where the spout's water meets the ground (x, z), and the mouth's height.
fn m_ground(o: &Play) -> [f32; 3] {
    let m = o.mouth();
    [m[0], m[2], m[1]]
}

/// Draws the opening as it is at `now`; with `words`, Drip's captions, the prompt and the wheel
/// over it (not while a page is laid over the world).
pub fn scene(o: &Play, d: &mut Draw, now: u64, levels: &Levels, words: bool) {
    let e = o.eye(now);
    d.set_camera(Some(Camera {
        eye: e.eye,
        look: e.look,
        up: e.up,
        fov_y: e.fov_deg.to_radians(),
        near: 0.3,
        far: 600.0,
    }));
    let lay = |p: [f32; 3]| o.lay(p);
    let awake = o.awake(now);
    let hum_level = levels.get(Source::Hum.id());
    let call_level = levels.get(Source::Call.id());
    let (bx, bz) = (o.body.x, o.body.z);
    let by = o.body.y;
    if o.phase == Phase::Cave {
        cave::draw(o, d, now, levels);
    } else {
        garden::draw(o, d, now, levels);
        terrain::draw(o, d, now);
        creatures::draw(o, d, now);
    }
    let g = &o.harmony;
    let ev = o.evening;
    let island = o.island_at();
    // Drip, at the lip: pulsing with his theme while the bar is asked for
    if o.drip_shown() {
        let mut p = o.drip(now);
        // the beat after a blow he wobbles on Hum's head
        if o.hit_at > 0 && now >= o.hit_at && now < o.hit_at + o.clock.beat() {
            let t = (now - o.hit_at) as f32 / RATE as f32;
            p[0] += 0.12 * (t * 40.0).sin() * (1.0 - t / o.clock.beat_s());
        }
        let pulse = if matches!(o.phase, Phase::Bar | Phase::AskHum | Phase::Humming) {
            1.0 + 0.45 * (-o.clock.part(now) * 7.0).exp()
        } else if o.phase == Phase::Garden {
            if o.drip_awake && now >= o.drip_ticked {
                1.0 + 0.5 * (-((now - o.drip_ticked) as f32 / RATE as f32) * 9.0).exp()
            } else {
                0.85 + 0.05 * ((now as f32 / RATE as f32) * 1.2).sin()
            }
        } else {
            1.0
        };
        let swell = if o.phase == Phase::Hang {
            ((now - o.since) as f32 / (RATE as f32 * o.n.time.hang)).min(1.0)
        } else {
            1.0
        };
        // while he asks, he is the one to look at: larger, and every beat ripples out of him the way
        // the drops rippled when they landed, wider on the one of the bar Hum is making
        let asking = asking(o.phase);
        let r = if asking { 0.45 } else { 0.3 } * pulse * (0.6 + 0.4 * swell);
        if asking && o.clock.started(now) {
            let bp = o.clock.part(now);
            let k = o.clock.index(now);
            let one = o.clock.is_one(k);
            let at = lay(p);
            let grow = if one { 3.2 } else { 2.2 };
            d.ground_ring(
                [at[0], 0.01, at[2]],
                0.5 + grow * bp,
                if one { 0.09 } else { 0.06 },
                with(DRIP, (if one { 0.9 } else { 0.6 }) * (1.0 - bp)),
            );
        }
        // facing a danger, Drip takes its colour and points at it, and on its last beat an arc
        // opens at Hum's feet toward it
        let threat = (o.phase == Phase::Garden)
            .then(|| o.combat.threat(&o.clock))
            .flatten();
        let drip_colour = threat.map_or(DRIP, |t| {
            colour_of(i32::from(
                sonido_theory::Key::C.chord_on(t.cell).root.cell(),
            ))
        });
        if let Some(t) = threat {
            let (dx, dz) = (t.at[0] - p[0], t.at[2] - p[2]);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let (ux, uz) = (dx / l, dz / l);
            let tip = [p[0] + ux * 0.75, p[1], p[2] + uz * 0.75];
            for side in [-1.0f32, 1.0] {
                let wing = [
                    p[0] + ux * 0.4 - uz * 0.25 * side,
                    p[1],
                    p[2] + uz * 0.4 + ux * 0.25 * side,
                ];
                d.line3(lay(wing), lay(tip), 0.06, with(drip_colour, 0.95));
            }
            if o.clock.index(now) + 1 >= t.land {
                let face = ux.atan2(uz);
                for k in 0..8 {
                    let a0 = face - 0.7 + 1.4 * k as f32 / 8.0;
                    let a1 = face - 0.7 + 1.4 * (k + 1) as f32 / 8.0;
                    let at = |a: f32| [bx + 1.2 * a.sin(), by + 0.03, bz + 1.2 * a.cos()];
                    d.line3(at(a0), at(a1), 0.09, with(drip_colour, 0.9));
                }
            }
        }
        let asleep = o.phase == Phase::Garden && !o.drip_awake;
        let glow = if asleep {
            0.35
        } else {
            (0.6 + 6.0 * levels.get(Source::Drip.id()) + 4.0 * levels.get(Source::Theme.id()))
                .min(1.0)
        };
        for k in 0..12 {
            let t0 = k as f32 / 12.0 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
            d.line3(
                lay([p[0] + r * t0.cos(), p[1] + r * t0.sin(), p[2]]),
                lay([p[0] + r * t1.cos(), p[1] + r * t1.sin(), p[2]]),
                0.06,
                with(drip_colour, glow),
            );
        }
        d.line3(
            lay([p[0], p[1] + r, p[2]]),
            lay([p[0], p[1] + r * 1.9, p[2]]),
            0.06,
            with(drip_colour, glow),
        );
    }
    // Hum: bone-white, his light breathing with his sound
    // a blow shakes his rings, and each point of composure lost takes a step of his light
    let shaken = if o.hit_at > 0 && now >= o.hit_at {
        let t = (now - o.hit_at) as f32 / RATE as f32;
        (0.18 * (1.0 - t / 0.45).max(0.0)) * (t * 70.0).sin()
    } else {
        0.0
    };
    let (bx, bz) = (bx + shaken, bz - shaken * 0.6);
    let composure = f32::from(o.combat.composure) / f32::from(o.combat.n.hit.composure.max(1));
    let light =
        awake * (0.55 + (8.0 * hum_level + 2.5 * call_level).min(0.45)) * (0.55 + 0.45 * composure);
    let hc = with(HUM, light);
    let lying = matches!(
        o.phase,
        Phase::Lie | Phase::River | Phase::Island | Phase::Song | Phase::Night
    );
    let lie_k = if o.phase == Phase::Lie {
        ((now - o.since) as f32 / (RATE as f32 * ev.lie)).min(1.0)
    } else if lying {
        1.0
    } else {
        0.0
    };
    // lying down: his height turns into a length along the water, as the page laid things flat
    let lay = |p: [f32; 3]| {
        let q = lay(p);
        if lie_k <= 0.0 {
            return q;
        }
        let a = lie_k * std::f32::consts::FRAC_PI_2;
        [
            q[0],
            0.25 + (q[1] - 0.25) * a.cos(),
            q[2] + (q[1] - 0.25) * a.sin(),
        ]
    };
    for (y, r) in [(0.02, 0.35), (0.5, 0.42), (1.0, 0.3)] {
        let n = 16;
        for k in 0..n {
            let t0 = k as f32 / n as f32 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
            d.line3(
                lay([bx + r * t0.cos(), y + by, bz + r * t0.sin()]),
                lay([bx + r * t1.cos(), y + by, bz + r * t1.sin()]),
                0.05,
                hc,
            );
        }
    }
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        d.line3(
            lay([bx + 0.35 * t.cos(), 0.02 + by, bz + 0.35 * t.sin()]),
            lay([bx + 0.3 * t.cos(), 1.0 + by, bz + 0.3 * t.sin()]),
            0.05,
            hc,
        );
    }
    let (fx, fz) = (o.body.face.sin(), -o.body.face.cos());
    d.line3(
        lay([bx, 0.5 + by, bz]),
        lay([bx + 0.7 * fx, 0.5 + by, bz + 0.7 * fz]),
        0.05,
        hc,
    );
    // his shadow ring on whatever is under him
    d.ground_ring(
        [bx, o.footing() + 0.02, bz],
        1.3,
        0.05,
        with(HUM, 0.12 * awake),
    );
    // a strike: a brief arc of the chord's colour before him
    if let Some((at, cell)) = o.struck {
        let t = now.saturating_sub(at) as f32 / RATE as f32;
        if now >= at && t < 0.18 {
            let c = colour_of(i32::from(sonido_theory::Key::C.chord_on(cell).root.cell()));
            let fade = 1.0 - t / 0.18;
            let r = 1.0 + 0.6 * t / 0.18;
            for k in 0..10 {
                let a0 = o.body.face - 1.1 + 2.2 * k as f32 / 10.0;
                let a1 = o.body.face - 1.1 + 2.2 * (k + 1) as f32 / 10.0;
                let at = |a: f32| [bx + r * a.sin(), by + 0.6, bz - r * a.cos()];
                d.line3(lay(at(a0)), lay(at(a1)), 0.1, with(c, 0.95 * fade));
            }
        }
    }
    // humming together: the shape of the fifth they sing, three by two, blooming on the page between
    // them over half a beat from the moment Drip comes in
    let through = o.hum_through(now);
    if through > 0.0 && o.stand < 0.5 && o.drip_shown() {
        let a = o.lay(o.drip(now));
        let c = [(a[0] + bx) * 0.5, 0.02, (a[2] + bz) * 0.5];
        let span = ((a[2] - bz).abs() * 0.3).max(0.6);
        let wide = 1.0;
        let n = 120usize;
        let shown = ((n as f32 * through) as usize).min(n);
        let turn = now as f32 / RATE as f32 * 0.5;
        let glow = (0.5 + 5.0 * (hum_level + levels.get(Source::Drip.id()))).min(1.0);
        let point = |j: usize| {
            let th = j as f32 / n as f32 * std::f32::consts::TAU;
            [
                c[0] + wide * (3.0 * th + turn).sin(),
                0.02,
                c[2] + span * (2.0 * th).sin(),
            ]
        };
        for j in 0..shown {
            d.line3(point(j), point(j + 1), 0.05, with(DRIP, glow));
        }
    }
    // the calls: a ring of light from where Hum stood, as bright as the call sounds
    let garden = o.phase == Phase::Garden;
    let reach = g.kinds.first().map_or(34.0, |k| k.1.reach);
    let speed = g.faces.sound_speed;
    let span = if garden {
        (RATE as f32 * reach / speed) as u64
    } else {
        (RATE as f32 * 2.6) as u64
    };
    let root = i32::from(g.chord().root.cell());
    for &(at, p) in &o.rings {
        if now < at || now - at > span {
            continue;
        }
        let t = (now - at) as f32 / span as f32;
        let r = if garden {
            0.6 + reach * t
        } else {
            0.6 + 14.0 * t
        };
        d.ground_ring(
            [p[0], p[1] + 0.02, p[2]],
            r,
            if garden { 0.25 } else { 0.12 },
            with(
                colour_of(if garden { root } else { 0 }),
                (0.3 + 3.0 * call_level).min(1.0) * (1.0 - t),
            ),
        );
    }
    if let Some(b) = o.song_bar(now) {
        let chords = o.song_chords();
        let bar = (b as usize).min(chords.len() - 1);
        let into = (o.clock.position(now).rem_euclid(4.0) / 4.0) as f32;
        let root = i32::from(sonido_theory::Key::C.chord_on(chords[bar]).root.cell());
        d.ground_ring(
            [island[0], 0.05, island[1]],
            ev.island_radius + 40.0 * into,
            0.6,
            with(colour_of(root), 0.9 * (1.0 - into)),
        );
    }
    if words {
        words::draw(o, d, now);
    }
}

/// Whether Drip is asking something of Hum: the bar of calls and the hum together.
fn asking(p: Phase) -> bool {
    matches!(
        p,
        Phase::AskCall
            | Phase::Called
            | Phase::What
            | Phase::Bar
            | Phase::AskHum
            | Phase::Humming
            | Phase::Inside
    )
}
