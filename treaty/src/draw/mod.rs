//! The play on the screen, in lines of light: the place Hum is in, Drip and Hum, the calls' rings,
//! the day's song over the island, and the words and asks over it all.

mod book;
mod cave;
mod creatures;
mod deeds;
mod drip;
mod garden;
mod hum;
mod pages;
mod swell;
mod terrain;
mod words;

pub use book::{Sheet, alpha, leaf};

use accord_draw::{BONE, Camera, Draw, Round, TEAL, colour_of};
use accord_sound::Levels;
use accord_world::RATE;
use accord_world::figure::Pose;
use sonido_theory::Cell;
use treaty_play::Play;
use treaty_play::Source;

/// A chord's colour: its root's place on the wheel of fifths.
pub(crate) fn chord_colour(cell: Cell) -> [f32; 4] {
    colour_of(i32::from(cell.root()))
}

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
    let (bx, bz) = (o.hum.body.x, o.hum.body.z);
    let by = o.hum.body.y;
    if o.in_cave() {
        cave::draw(o, d, now, levels);
    } else {
        garden::draw(o, d, now, levels);
        terrain::draw(o, d, now);
        creatures::draw(o, d, now, levels);
    }
    let g = &o.harmony;
    let ev = o.evening;
    let island = o.island_at();
    // Drip: on the lip, then on Hum's head
    if o.drip_shown() {
        drip::draw(o, d, now, levels, &e);
    }
    // Hum: bone-white, his light breathing with his sound
    // a blow shakes his rings, and each point of composure lost takes a step of his light
    let shaken = if o.fight.hit_at > 0 && now >= o.fight.hit_at {
        let t = (now - o.fight.hit_at) as f32 / RATE as f32;
        (0.18 * (1.0 - t / 0.45).max(0.0)) * (t * 70.0).sin()
    } else {
        0.0
    };
    let (bx, bz) = (bx + shaken, bz - shaken * 0.6);
    // each blow takes one of his rings, from the top down; knocked down, all of them; and a knock
    // against anything flashes him
    let composure = f32::from(o.combat.composure) / f32::from(o.combat.n.hit.composure.max(1));
    let rings = o.hum.figure.ring.len();
    let lit = if o.combat.down(now) {
        0
    } else {
        (composure * rings as f32).round() as usize
    };
    let knock = levels.get(Source::Knock.id());
    // a strike on Drip's tick flashes him for a fifth of a second
    let flash = o
        .fight
        .struck
        .filter(|s| s.on_tick && now >= s.at)
        .map_or(0.0, |s| {
            (1.0 - (now - s.at) as f32 / (RATE as f32 * 0.2)).max(0.0)
        });
    let light =
        awake * (0.55 + (8.0 * hum_level + 2.5 * call_level + 6.0 * knock + flash).min(0.45));
    let hc = with(BONE, light);
    let lie_k = o.lying(now);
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
    // as his moves show, shaken by a blow
    let pose = Pose {
        feet: [bx, by, bz],
        ..o.hum.pose
    };
    hum::figure(d, &o.hum.figure, &pose, 0.05, hc, lit, &lay);
    // his shadow ring on whatever is under him
    d.ground_ring(
        [bx, o.footing() + 0.02, bz],
        o.hum.figure.shadow,
        0.05,
        with(BONE, 0.12 * awake),
    );
    // a strike: an arc on the ground before him, sweeping out to its reach in a fifth of a second,
    // in the chord's colour edged with bone; and its note carrying, a ring going out to the wave's
    // end
    let reach = o.combat.n.strike.reach;
    if let Some(s) = o.fight.struck {
        let t = now.saturating_sub(s.at) as f32 / RATE as f32;
        if now >= s.at && t < 0.2 {
            let k = t / 0.2;
            let fade = 1.0 - k;
            let ground = o.footing() + 0.05;
            for (r, colour, width) in [
                (reach * (0.55 + 0.45 * k), chord_colour(s.cell), 0.16),
                (reach * (0.55 + 0.45 * k) - 0.25, BONE, 0.06),
            ] {
                let before = Round {
                    u: [0.0, 0.0, -1.0],
                    v: [1.0, 0.0, 0.0],
                    ..Round::level([bx, ground, bz], r)
                };
                let arc = before.arc(s.face - 1.1, s.face + 1.1);
                d.round(&arc, 24, width, with(colour, 0.95 * fade), &lay);
            }
        }
    }
    // a knock: the thing hit lights where he met it, a round of light on its face going out
    if let Some((at, p, hard)) = o.hum.knocked {
        let t = now.saturating_sub(at) as f32 / RATE as f32;
        if now >= at && t < 0.3 {
            let k = t / 0.3;
            let (dx, dz) = (p[0] - bx, p[2] - bz);
            let n = (dx * dx + dz * dz).sqrt().max(1e-4);
            let face = Round {
                centre: p,
                radius: 0.2 + 0.7 * k,
                u: [0.0, 1.0, 0.0],
                v: [-dz / n, 0.0, dx / n],
                from: 0.0,
                to: std::f32::consts::TAU,
            };
            d.round(&face, 12, 0.05, with(BONE, hard * (1.0 - k)), &lay);
        }
    }
    let wave = o.combat.n.strike.wave;
    for w in &o.combat.waves {
        if w.reach > reach {
            let fade = 1.0 - (w.reach - reach) / (wave - reach).max(0.01);
            d.ground_ring(
                [w.from[0], w.from[1] + 0.03, w.from[2]],
                w.reach,
                0.08,
                with(chord_colour(w.cell), 0.5 * fade),
            );
        }
    }
    // humming together: the shape of the fifth they sing, three by two, blooming on the page between
    // them over half a beat from the moment Drip comes in
    let through = o.hum_through(now);
    if through > 0.0 && o.scene.stand < 0.5 && o.drip_shown() {
        let a = o.lay(o.drip_at(now));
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
            d.line3(point(j), point(j + 1), 0.05, with(TEAL, glow));
        }
    }
    // the calls: a ring of light from where Hum stood, as bright as the call sounds
    let garden = o.in_garden();
    let reach = g.kinds.first().map_or(34.0, |k| k.1.reach);
    let speed = g.faces.sound_speed;
    let span = if garden {
        (RATE as f32 * reach / speed) as u64
    } else {
        (RATE as f32 * 2.6) as u64
    };
    let colour = if garden {
        chord_colour(g.cell)
    } else {
        colour_of(0)
    };
    for &(at, p, strength) in &o.voice.rings {
        if now < at || now - at > span {
            continue;
        }
        let t = (now - at) as f32 / span as f32;
        let r = if garden {
            0.6 + reach * strength * t
        } else {
            0.6 + 14.0 * t
        };
        d.ground_ring(
            [p[0], p[1] + 0.02, p[2]],
            r,
            if garden { 0.25 } else { 0.12 },
            with(
                colour,
                (0.3 + 3.0 * call_level).min(1.0) * strength.min(1.0) * (1.0 - t),
            ),
        );
    }
    if let Some(b) = o.song_bar(now) {
        let chords = o.song_chords();
        let bar = (b as usize).min(chords.len() - 1);
        let into = (o.clock.position(now).rem_euclid(4.0) / 4.0) as f32;
        let colour = chord_colour(chords[bar]);
        d.ground_ring(
            [island[0], 0.05, island[1]],
            ev.island_radius + 40.0 * into,
            0.6,
            with(colour, 0.9 * (1.0 - into)),
        );
    }
    if words {
        words::draw(o, d, now);
    }
}
