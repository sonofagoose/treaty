//! The opening on the screen and in the speaker: the scene of `accord_world::opening`, drawn in
//! lines of light, its sounds played on Sonido, and a bot that plays it through for headless runs
//! and measurements.

use accord_draw::{Camera, DRIP, Draw, HUM, colour_of, solid};
use accord_plat::{Buttons, Input};
use accord_sound::{Levels, Message, Palette, Stream};
use accord_world::opening::{Hands, Opening, Phase, Sound};
use accord_world::{Event, Family, RATE, What};

use crate::shell::{CALL, CHORD, HUM_SOURCE};

pub const DRIP_SOURCE: u32 = 5;
pub const DROP_SOURCE: u32 = 6;
pub const THEME_SOURCE: u32 = 7;
pub const PIPE_SOURCE: u32 = 8;
pub const GROUND_SOURCE: u32 = 94;
/// A knock: a stroke of the handle, or Hum coming against a solid.
pub const KNOCK_SOURCE: u32 = 91;

/// The hands as the opening takes them.
pub fn hands(input: &Input, sounded: bool) -> Hands {
    Hands {
        stick: input.left,
        look: input.right,
        call: input.pressed.has(Buttons::R1),
        hum_down: input.pressed.has(Buttons::R2),
        hum_up: input.released.has(Buttons::R2),
        sprint: input.held.has(Buttons::RIGHT),
        flat: input.pressed.has(Buttons::L1),
        sharp: input.pressed.has(Buttons::L2),
        under: input.pressed.has(Buttons::DPAD_DOWN),
        over: input.pressed.has(Buttons::DPAD_UP),
        jump: input.pressed.has(Buttons::BOTTOM),
        wheel: input.held.has(Buttons::R1),
        wheel_up: input.released.has(Buttons::R1),
        sounded,
        call_at: None,
        hum_at: None,
        hum_held: input.held.has(Buttons::R2),
    }
}

/// Leaves out R1 and R2 when the sound thread reads them from the kernel: they come as edges.
pub trait KernelHands {
    fn without_kernel(self, kernel: bool) -> Hands;
}

impl KernelHands for Hands {
    fn without_kernel(mut self, kernel: bool) -> Hands {
        if kernel {
            self.call = false;
            self.hum_down = false;
            self.hum_up = false;
        }
        self
    }
}

/// What the opening asked for, as Sonido's messages. A room changes the palette itself.
pub fn sounds(o: &Opening, asked: &[Sound], palette: &mut Palette, out: &mut Vec<Message>) {
    let day = o.day;
    for s in asked {
        match *s {
            Sound::Call { at, root } => out.push(palette.call(at, root, day, CALL).into()),
            Sound::Hum { at, on } => out.push(palette.hum(at, on, day, HUM_SOURCE).into()),
            Sound::Drip { at, on } => out.push(palette.drip(at, on, day, DRIP_SOURCE).into()),
            Sound::Drop { at, one } => out.push(palette.droplet(at, one, day, DROP_SOURCE).into()),
            Sound::Theme { at, one } => {
                let t = o.n.theme;
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1])
                    .and_then(|r| day.checked_up(r))
                    .unwrap_or(day);
                out.push(Message::Event(Event {
                    at,
                    what: What::Strike,
                    family: Family::Tone,
                    voice: Stream::Beat as u8,
                    source: THEME_SOURCE,
                    note,
                    gain: if one { t.one_gain } else { t.gain },
                    ring: t.ring,
                    dull: 0.0,
                }));
            }
            Sound::Chord { at, chord } => out.push(palette.chord(at, chord, day, CHORD).into()),
            Sound::DripTick { at, one } => {
                // Drip ticks his theme over the ground he is on: the day's note above, the cave's A
                // under the Garden, where everything stands a minor third lower, his fifth too
                let t = o.n.theme;
                let ground = o.place_root();
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1])
                    .and_then(|r| ground.checked_up(r))
                    .unwrap_or(ground);
                out.push(Message::Event(Event {
                    at,
                    what: What::Strike,
                    family: Family::Tone,
                    voice: Stream::Beat as u8,
                    source: THEME_SOURCE,
                    note,
                    gain: if one { t.one_gain } else { t.gain },
                    ring: t.ring,
                    dull: 0.0,
                }));
            }
            Sound::Strike(st) => out.push(Message::Event(Event {
                at: st.at,
                what: What::Strike,
                family: st.family,
                voice: Stream::Answer as u8,
                source: st.source,
                note: st.note,
                gain: st.gain,
                ring: st.ring,
                dull: st.dull,
            })),
            Sound::Pipe { at, note, gain } => out.push(Message::Event(Event {
                at,
                what: What::Tone,
                family: Family::StoppedPipe,
                voice: 0,
                source: PIPE_SOURCE,
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Ground {
                at,
                slot,
                note,
                gain,
            } => out.push(Message::Event(Event {
                at,
                what: What::Tone,
                family: Family::OpenPipe,
                voice: slot,
                source: GROUND_SOURCE,
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Open { third } => out.push(Message::Open(accord_sound::palette::Open {
                third,
                seventh: false,
            })),
            Sound::Room { which } => {
                *palette = palette.in_room(which);
                out.push(Message::Palette(Box::new(palette.clone())));
            }
        }
    }
}

fn with(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], (c[3] * a).clamp(0.0, 1.0)]
}

/// Where the spout's water meets the ground (x, z), and the mouth's height.
fn m_ground(o: &Opening) -> [f32; 3] {
    let m = o.mouth();
    [m[0], m[2], m[1]]
}

/// Under the Garden: the water falling from the well, pillars of stone, the ground's A and E round
/// Hum's feet with his own note between them, and the still pools, each showing the first evening
/// as it was played. It comes up out of the dark.
fn draw_cave(o: &Opening, d: &mut Draw, now: u64, levels: &Levels) {
    let c = &o.cave;
    let since = now.saturating_sub(o.cave_since) as f32 / RATE as f32;
    let fade = (since / 1.5).min(1.0);
    let fade = fade * fade * (3.0 - 2.0 * fade);
    let tt = now as f32 / RATE as f32;
    // the water, falling out of the dark where the well comes down, and ringing where it lands
    let top = c.pillar_height + 6.0;
    for k in 0..14 {
        let f = (tt * 0.9 + k as f32 / 14.0) % 1.0;
        let y = top * (1.0 - f * f);
        let a = k as f32 * 2.4;
        let (x, z) = (0.25 * a.cos(), 0.25 * a.sin());
        d.line3(
            [x, y, z],
            [x, (y + 1.4).min(top), z],
            0.1,
            with(DRIP, 0.75 * fade),
        );
    }
    for k in 0..3 {
        let f = (tt * 0.8 + k as f32 / 3.0) % 1.0;
        d.ground_ring(
            [0.0, 0.02, 0.0],
            0.4 + 1.8 * f,
            0.06,
            with(DRIP, 0.6 * (1.0 - f) * fade),
        );
    }
    // the pillars: black stone, edged in the cave's A and E, which wake on them as the room rings
    // with what Hum sings and calls into it
    let ground = levels.get(GROUND_SOURCE);
    let hum = levels.get(HUM_SOURCE);
    let call = levels.get(CALL);
    let (bx, bz) = (o.body.x, o.body.z);
    let ring_of = |n: Option<sonido_theory::Note>| n.map_or(0, |n| i32::from(n.cell()));
    let (a_colour, e_colour) = (
        colour_of(ring_of(o.cave_note(0))),
        colour_of(ring_of(o.cave_note(1))),
    );
    let stone_light =
        (0.1 + 4.0 * hum + 3.0 * call + 12.0 * levels.get(KNOCK_SOURCE)).min(0.8) * fade;
    for p in &c.pillars {
        let (x, z) = (p[0], p[1]);
        solid::stalk(d, [x, 0.0, z], [x, c.pillar_height, z], 1.4, 10, &|p| p);
        for k in 0..4 {
            let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.3;
            let edge = if k % 2 == 0 { a_colour } else { e_colour };
            d.line3(
                [x + 1.4 * a.cos(), 0.0, z + 1.4 * a.sin()],
                [x + 1.4 * a.cos(), c.pillar_height, z + 1.4 * a.sin()],
                0.06,
                with(edge, stone_light),
            );
        }
    }
    // the ground sings A and E round Hum's feet, each ring in its note's colour and as far out as
    // it is low; his own note, when he hums it, lights the ring between them
    d.ground_ring(
        [bx, 0.02, bz],
        3.3,
        0.07,
        with(
            colour_of(ring_of(o.cave_note(0))),
            (0.2 + 5.0 * ground).min(0.9) * fade,
        ),
    );
    d.ground_ring(
        [bx, 0.02, bz],
        2.5,
        0.07,
        with(
            colour_of(ring_of(o.cave_note(1))),
            (0.2 + 5.0 * ground).min(0.9) * fade,
        ),
    );
    if o.humming || hum > 0.002 {
        d.ground_ring(
            [bx, 0.02, bz],
            2.9,
            0.09,
            with(colour_of(ring_of(Some(o.day))), (8.0 * hum).min(1.0) * fade),
        );
    }
    // the pools: still water keeping yesterday, played as it was, each from a third of the way
    // further on; the last few seconds of Hum's path behind him bright, the rest faint
    let y = &o.yesterday;
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for (_, p, _) in &y.path {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1.0);
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
    let root_of =
        |cell: sonido_theory::Cell| i32::from(sonido_theory::Key::C.chord_on(cell).root.cell());
    let rate = u64::from(RATE);
    for (i, pool) in c.pools.iter().enumerate() {
        d.ground_ring(
            [pool[0], 0.02, pool[1]],
            c.pool_radius,
            0.12,
            with(DRIP, 0.6 * fade),
        );
        if y.path.len() < 2 {
            continue;
        }
        let r = c.pool_radius * 0.85;
        let at = |p: [f32; 2]| {
            [
                pool[0] + (p[0] - mid[0]) / extent * 2.0 * r,
                0.04,
                pool[1] + (p[1] - mid[1]) / extent * 2.0 * r,
            ]
        };
        let (first, last) = (y.path[0].0, y.path[y.path.len() - 1].0);
        let span = (last - first).max(1);
        let ghost = first
            + (now.saturating_sub(o.cave_since) + i as u64 * span / c.pools.len().max(1) as u64)
                % span;
        let stride = (y.path.len() / 150).max(1);
        let mut j = 0;
        while j + 1 < y.path.len() {
            let k = (j + stride).min(y.path.len() - 1);
            let (a_at, a, cell) = y.path[j];
            let fresh = a_at <= ghost && ghost - a_at < 4 * rate;
            let light = if fresh { 0.95 } else { 0.35 };
            d.line3(
                at(a),
                at(y.path[k].1),
                if fresh { 0.09 } else { 0.06 },
                with(colour_of(root_of(cell)), light * fade),
            );
            j = k;
        }
        let g = y.path.partition_point(|p| p.0 <= ghost).saturating_sub(1);
        d.ground_ring(at(y.path[g].1), 0.3, 0.1, with(HUM, 0.95 * fade));
        for &(call, p) in &y.calls {
            if call <= ghost && ghost - call < 2 * rate {
                let s = (ghost - call) as f32 / (2 * rate) as f32;
                d.ground_ring(
                    at(p),
                    0.2 + 1.4 * s,
                    0.05,
                    with(colour_of(root_of(y.path[g].2)), 0.8 * (1.0 - s) * fade),
                );
            }
        }
    }
}

/// Above ground: the asters, the spigot and its handle, the groove and the water, the pool and its
/// well, the lake and the island, the stars, and the drops.
fn draw_garden(o: &Opening, d: &mut Draw, now: u64, levels: &Levels) {
    let lay = |p: [f32; 3]| o.lay(p);
    let awake = o.awake(now);
    let night = o.night(now);
    let dusk = 1.0 - night;
    let call_level = levels.get(CALL);
    let (bx, bz) = (o.body.x, o.body.z);
    // the asters: dark on the page, as tall as cathedrals once it stands, awake when their note
    // is in the chord, flashing when a call reaches them
    let g = &o.garden;
    let t = &g.things;
    for i in 0..t.len() {
        let kind = g.kinds[t.kind[i]].1;
        let flash = if now >= t.rang[i] && t.rang[i] > 0 {
            (-((now - t.rang[i]) as f32 / RATE as f32) * 2.5).exp()
        } else {
            0.0
        };
        let light = (t.light[i] + 1.2 * flash).min(1.6) * (0.06 + 0.94 * o.stand) * dusk;
        let c = with(colour_of(i32::from(t.cell[i])), light);
        let top_y = t.tall[i] + t.rise[i];
        let foot = [t.x[i], 0.0, t.z[i]];
        let top = [t.x[i], top_y, t.z[i]];
        d.line3(lay(foot), lay(top), 0.35, c);
        let petals = kind.petals.max(3);
        let head = t.head[i] * (1.0 + 0.15 * flash);
        for k in 0..petals {
            let a = k as f32 / petals as f32 * std::f32::consts::TAU;
            let tip = [
                t.x[i] + head * a.cos(),
                top_y + head * 0.25,
                t.z[i] + head * a.sin(),
            ];
            d.line3(lay(top), lay(tip), 0.25, c);
        }
    }
    // the spigot: a solid, outlined where Hum's light, his call or the drops reach it
    let page = o.n.page;
    let f = o.foot();
    let tall = page.tall;
    let near = {
        let m = o.mouth();
        let (dx, dz) = (bx - m[0], bz - m[2]);
        (1.0 - (dx * dx + dz * dz).sqrt() / 14.0).clamp(0.0, 1.0)
    };
    let pipe_level = levels.get(PIPE_SOURCE);
    // its knock, a stroke's or Hum's coming against it, lights it as it sounds
    let knock_level = levels.get(KNOCK_SOURCE);
    let lit = (0.08
        + 0.55 * near * awake
        + 1.5 * call_level
        + 0.9 * o.stand
        + 10.0 * pipe_level
        + 12.0 * knock_level)
        .min(1.0);
    let brass = with(colour_of(0), lit * dusk.max(0.3));
    let at = |h: f32| [f[0], tall * h, f[2]];
    let spout_end = [f[0], tall * 0.78, f[2] + page.spout_out];
    let spout_low = [f[0], tall * 0.45, f[2] + page.spout_out];
    if o.stand > 0.02 {
        solid::stalk(d, at(0.0), at(0.7), 0.9, 12, &lay);
        solid::stalk(d, at(0.7), at(0.86), 1.7, 14, &lay);
        solid::stalk(d, at(0.86), at(1.0), 0.18, 8, &lay);
        solid::disc(d, at(1.0), 1.6, 16, &lay);
        solid::beam(d, at(0.78), spout_end, 0.35, &lay);
        solid::stalk(d, spout_low, spout_end, 0.35, 8, &lay);
    }
    let ring = |d: &mut Draw, c: [f32; 3], r: f32, colour: [f32; 4]| {
        let n = 24;
        for k in 0..n {
            let t0 = k as f32 / n as f32 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
            d.line3(
                lay([c[0] + r * t0.cos(), c[1], c[2] + r * t0.sin()]),
                lay([c[0] + r * t1.cos(), c[1], c[2] + r * t1.sin()]),
                0.08,
                colour,
            );
        }
    };
    for (h, r) in [
        (0.0, 0.9),
        (0.7, 0.9),
        (0.7, 1.7),
        (0.86, 1.7),
        (0.86, 0.18),
    ] {
        ring(d, at(h), r, brass);
    }
    // the handle: a wheel on its stem, raised by the lift and brought down by home
    let lift = 1.5 * o.spigot.handle;
    let wheel = [f[0], tall + lift, f[2]];
    ring(d, wheel, 1.6, brass);
    d.line3(lay(at(0.86)), lay(wheel), 0.1, brass);
    // the groove the strokes cut, and the water once it runs
    let landing = [m_ground(o)[0], 0.02, m_ground(o)[1]];
    let groove = o.spigot.groove;
    if groove > 0.0 {
        let end = [landing[0], 0.02, landing[2] + 26.0];
        d.line3(
            lay(landing),
            lay(end),
            0.5 + 0.8 * groove,
            with(DRIP, 0.12 + 0.35 * groove),
        );
    }
    // the pool where the groove ends, the dry channel down to the lake, the lake and its island
    let ev = o.evening;
    let pool = o.pool();
    let island = o.island_at();
    let flowing = o.spigot.flowing;
    if o.second {
        // the water now runs down the well in the pool: rings drawing in and falling down the
        // shaft, and the shaft's stone going down into the dark
        let tt = now as f32 / RATE as f32;
        let depth = o.cave.well_depth;
        for k in 0..12 {
            let f = (tt * 0.35 + k as f32 / 12.0) % 1.0;
            d.ground_ring(
                [pool[0], -0.2 - depth * f, pool[1]],
                o.cave.well_radius * (1.0 - 0.45 * f.sqrt()),
                0.08,
                with(DRIP, 0.8 * (1.0 - f) * dusk.max(0.3)),
            );
        }
        for k in 0..10 {
            let a = k as f32 / 10.0 * std::f32::consts::TAU;
            let (x, z) = (
                pool[0] + 1.08 * o.cave.well_radius * a.cos(),
                pool[1] + 1.08 * o.cave.well_radius * a.sin(),
            );
            d.line3([x, 0.0, z], [x, -depth - 2.0, z], 0.05, with(HUM, 0.1));
        }
    }
    if o.stand > 0.5 {
        d.ground_ring(
            [pool[0], 0.02, pool[1]],
            ev.pool_radius,
            0.15,
            with(DRIP, if flowing { 0.7 } else { 0.1 }),
        );
        d.line3(
            lay([pool[0], 0.02, pool[1] + ev.pool_radius]),
            lay([pool[0], 0.02, landing[2] + ev.lake]),
            0.4,
            with(DRIP, if flowing { 0.25 } else { 0.06 }),
        );
        d.ground_ring(
            [island[0], 0.02, island[1]],
            ev.island - ev.lake,
            0.3,
            with(DRIP, 0.22),
        );
        d.ground_ring(
            [island[0], 0.03, island[1]],
            ev.island_radius,
            0.15,
            with(HUM, 0.3),
        );
        let post_lit = match o.song_bar(now) {
            Some(b) if b + 1 >= u64::from(ev.bars) => 1.0,
            Some(_) => 0.4,
            None => 0.15,
        };
        d.line3(
            [island[0], 0.0, island[1]],
            [island[0], 6.0, island[1]],
            0.2,
            with(colour_of(0), post_lit),
        );
    }
    if night > 0.0 {
        let mut seed = 0x2545_f491_u32;
        for _ in 0..90 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let x = (seed % 600) as f32 - 300.0;
            let z = ((seed >> 10) % 600) as f32 - 300.0 + island[1];
            let y = 90.0 + ((seed >> 20) % 60) as f32;
            d.line3([x, y, z], [x, y + 0.6, z], 0.5, with(HUM, 0.6 * night));
        }
    }
    if flowing {
        let t = now.saturating_sub(o.spigot.flowing_since) as f32 / RATE as f32;
        let reach = (t * 4.0).min(ev.lake);
        let mut z = (t * 3.0) % 1.5;
        while z < reach {
            d.line3(
                lay([landing[0] - 0.2, 0.03, landing[2] + z]),
                lay([landing[0] + 0.2, 0.03, landing[2] + z + 0.7]),
                0.3,
                with(DRIP, 0.9),
            );
            z += 1.5;
        }
        d.line3(
            lay([landing[0], m_ground(o)[2], landing[2]]),
            lay(landing),
            0.25,
            with(DRIP, 0.9),
        );
    }
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2;
        let (cx, cz) = (t.cos(), t.sin());
        d.line3(
            lay([f[0] + 0.9 * cx, 0.0, f[2] + 0.9 * cz]),
            lay([f[0] + 0.9 * cx, tall * 0.7, f[2] + 0.9 * cz]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + 1.7 * cx, tall * 0.7, f[2] + 1.7 * cz]),
            lay([f[0] + 1.7 * cx, tall * 0.86, f[2] + 1.7 * cz]),
            0.08,
            brass,
        );
    }
    for dx in [-0.35, 0.35] {
        d.line3(
            lay([f[0] + dx, tall * 0.78 + 0.35, f[2]]),
            lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 - 0.35, f[2]]),
            lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]),
            lay([f[0] + dx, tall * 0.45, spout_end[2] + 0.35]),
            0.08,
            brass,
        );
        d.line3(
            lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]),
            lay([f[0] + dx, tall * 0.45, spout_end[2] - 0.35]),
            0.08,
            brass,
        );
    }
    ring(d, spout_low, 0.35, brass);
    // the drops: a spark falling from the mouth, landing on the beat with a ring
    let m = o.mouth();
    for drop in &o.drops {
        if now < drop.born {
            continue;
        }
        if now < drop.lands {
            let t = (now - drop.born) as f32 / (drop.lands - drop.born).max(1) as f32;
            let y = m[1] * (1.0 - t * t);
            d.line3(
                lay([m[0], y, m[2]]),
                lay([m[0], (y + 0.5).min(m[1]), m[2]]),
                0.18,
                DRIP,
            );
        } else {
            let s = (now - drop.lands) as f32 / (RATE as f32 * 0.5);
            let r = 0.2 + if drop.one { 2.2 } else { 1.5 } * s;
            d.ground_ring([m[0], 0.01, m[2]], r, 0.08, with(DRIP, 1.0 - s));
        }
    }
}

/// Draws the opening as it is at `now`; with `words`, Drip's captions, the prompt and the wheel
/// over it (not while a page is laid over the world).
pub fn draw(o: &Opening, d: &mut Draw, now: u64, levels: &Levels, words: bool) {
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
    let hum_level = levels.get(HUM_SOURCE);
    let call_level = levels.get(CALL);
    let (bx, bz) = (o.body.x, o.body.z);
    let by = o.body.y;
    if o.phase == Phase::Cave {
        draw_cave(o, d, now, levels);
    } else {
        draw_garden(o, d, now, levels);
    }
    let g = &o.garden;
    let ev = o.evening;
    let island = o.island_at();
    // Drip, at the lip: pulsing with his theme while the bar is asked for
    if o.drip_shown() {
        let p = o.drip(now);
        let pulse = if matches!(o.phase, Phase::Bar | Phase::AskHum | Phase::Humming) {
            1.0 + 0.45 * (-o.beat_part(now) * 7.0).exp()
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
        if asking && now >= o.origin {
            let bp = o.beat_part(now);
            let k = (now - o.origin) / o.beat.max(1);
            let one = o.is_one(k);
            let at = lay(p);
            let grow = if one { 3.2 } else { 2.2 };
            d.ground_ring(
                [at[0], 0.01, at[2]],
                0.5 + grow * bp,
                if one { 0.09 } else { 0.06 },
                with(DRIP, (if one { 0.9 } else { 0.6 }) * (1.0 - bp)),
            );
        }
        let asleep = o.phase == Phase::Garden && !o.drip_awake;
        let glow = if asleep {
            0.35
        } else {
            (0.6 + 6.0 * levels.get(DRIP_SOURCE) + 4.0 * levels.get(THEME_SOURCE)).min(1.0)
        };
        for k in 0..12 {
            let t0 = k as f32 / 12.0 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
            d.line3(
                lay([p[0] + r * t0.cos(), p[1] + r * t0.sin(), p[2]]),
                lay([p[0] + r * t1.cos(), p[1] + r * t1.sin(), p[2]]),
                0.06,
                with(DRIP, glow),
            );
        }
        d.line3(
            lay([p[0], p[1] + r, p[2]]),
            lay([p[0], p[1] + r * 1.9, p[2]]),
            0.06,
            with(DRIP, glow),
        );
    }
    // Hum: bone-white, his light breathing with his sound
    let light = awake * (0.55 + (8.0 * hum_level + 2.5 * call_level).min(0.45));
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
    d.ground_ring(
        [bx, 0.01 + by.min(0.0), bz],
        1.3,
        0.05,
        with(HUM, 0.12 * awake),
    );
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
        let glow = (0.5 + 5.0 * (hum_level + levels.get(DRIP_SOURCE))).min(1.0);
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
            [p[0], 0.02, p[1]],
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
        let into = ((now - o.origin) % (4 * o.beat)) as f32 / (4 * o.beat) as f32;
        let root = i32::from(sonido_theory::Key::C.chord_on(chords[bar]).root.cell());
        d.ground_ring(
            [island[0], 0.05, island[1]],
            ev.island_radius + 40.0 * into,
            0.6,
            with(colour_of(root), 0.9 * (1.0 - into)),
        );
    }
    // the whole wheel, while R1 is held: the day's chords lit, the chord under Hum brightest, the
    // cell the right stick points at ringed
    if !words {
        return;
    }
    if o.wheel_open(now) {
        d.set_camera(None);
        let (w, h) = d.size();
        let centre = [w as f32 * 0.5, h as f32 * 0.5];
        let radius = h as f32 * 0.36;
        let cell_of = |c: sonido_theory::Cell| match c.ring {
            sonido_theory::Ring::Major => usize::from(c.at),
            sonido_theory::Ring::Minor => 12 + usize::from(c.at),
        };
        let mut lit: Vec<(usize, f32)> = [0u8, 1, 11].iter().map(|&a| (a as usize, 0.45)).collect();
        lit.extend([0u8, 1, 11].iter().map(|&a| (12 + a as usize, 0.3)));
        lit.push((cell_of(g.cell), 1.0));
        accord_draw::hud::wheel(d, centre, radius, &lit);
        if let Some(p) = o.pointing {
            let at = accord_draw::hud::cell_centre(centre, radius, cell_of(p));
            d.ring(at, radius * 0.2, 2.5, HUM);
        }
    }
    // the words and the asks sit by Drip, the one who speaks and keeps the beat: his line above
    // him, the handheld beside him with the shoulder he asks for lit (R1 flashing on his beat, R2
    // glowing to be held), and under him the marks of the bar being made
    let (w, h) = d.size();
    let (w, h) = (w as f32, h as f32);
    let by_drip = if o.drip_shown() && o.stand < 0.01 {
        d.project(o.lay(o.drip(now)))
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
    if let Some((text, since)) = &o.caption {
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
    let shoulder = match o.phase {
        Phase::AskCall | Phase::Bar => Some(accord_draw::hud::Control::R1),
        Phase::AskHum | Phase::Humming => Some(accord_draw::hud::Control::R2),
        _ => None,
    };
    // the handheld and the marks stand to the right of the spigot, clear of its outline
    let side = [(anchor[0] + w * 0.25).min(w - 70.0), anchor[1]];
    if let Some(c) = shoulder {
        let bp = if now >= o.origin {
            o.beat_part(now)
        } else {
            1.0
        };
        // both flash on Drip's beat: a call and a hum are each judged where they come in
        let glow = (-bp * 5.0).exp();
        let scale = 0.55;
        let at = [side[0] - 50.0 * scale, side[1] - 120.0 * scale];
        accord_draw::hud::handheld(d, at, scale, &[c], glow, 0.95);
        let label = match o.phase {
            Phase::AskCall => o.n.prompt.call.as_str(),
            Phase::Bar => o.n.prompt.bar.as_str(),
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

/// Plays the opening through, as the world's test does: walks up to the pipe, answers Drip, calls
/// a bar on the beat, hums a bar with Drip, then walks the Garden. For headless runs and
/// measurements on the handheld with no one at the buttons.
pub fn bot(o: &Opening, now: u64, step: u64) -> Hands {
    let mut h = Hands::default();
    let beat_near = |o: &Opening| {
        let (_, off) = o.nearest_beat(now);
        off < 0.5 * 800.0 / RATE as f32
    };
    match o.phase {
        Phase::Walk => {
            let m = o.mouth();
            let dz = m[2] - o.body.z;
            if dz.abs() > 3.0 {
                h.stick = [0.0, dz.signum() * 0.55];
            }
        }
        Phase::AskCall if (now - o.since) > RATE as u64 => h.call = true,
        Phase::Bar => h.call = beat_near(o) && (now - o.since) > RATE as u64 / 2,
        Phase::AskHum if (now - o.since) > RATE as u64 / 2 => h.hum_down = beat_near(o),
        Phase::Inside if (now - o.since) as f32 / RATE as f32 > 1.0 && o.humming => h.hum_up = true,
        Phase::Garden if o.second => {
            // the second evening: walk into the well and go under; once back up, walk out of the pool
            let p = o.pool();
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            let (c, sn) = (o.look[0].cos(), o.look[0].sin());
            let toward = [(c * dx + sn * dz) / l, (-sn * dx + c * dz) / l];
            let since = now.saturating_sub(o.since) as f32 / RATE as f32;
            if o.cave_since == 0 {
                if since < 2.5 {
                } else if l > o.cave.well_radius * 0.5 {
                    h.stick = [toward[0] * 0.45, toward[1] * 0.45];
                } else {
                    h.under = true;
                }
            } else if l < o.evening.pool_radius + 4.0 && since > 1.5 {
                h.stick = [-toward[0] * 0.5, -toward[1] * 0.5];
            }
        }
        Phase::Garden => {
            // work the pipe on the beat: amens (lift, then home on a beat) up its ladder, then the
            // last stroke: lean, hum, step home, let go on the one; then follow the water
            let (k, _) = o.nearest_beat(now);
            let on = beat_near(o);
            let s = &o.spigot;
            let cell = o.garden.cell;
            let c = sonido_theory::Cell::major(0);
            let fsub = sonido_theory::Cell::major(11);
            let g = sonido_theory::Cell::major(1);
            if s.flowing {
                // let the hum go once the water comes; turn the view round to the water with the
                // right stick, then walk to the pool
                h.hum_up = o.humming;
                let since = now.saturating_sub(s.flowing_since) as f32 / RATE as f32;
                if (1.0..2.25).contains(&since) {
                    h.look = [1.0, 0.0];
                } else if (2.3..3.4).contains(&since) {
                    // hold R1 for the whole wheel, point at G, and let go
                    h.wheel = true;
                    h.look = [0.5, -0.85];
                } else if (3.4..3.42).contains(&since) {
                    h.wheel_up = true;
                } else if since >= 3.42 {
                    let p = o.pool();
                    let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
                    let l = (dx * dx + dz * dz).sqrt().max(0.001);
                    let (c, sn) = (o.look[0].cos(), o.look[0].sin());
                    h.stick = [(c * dx + sn * dz) / l * 0.6, (-sn * dx + c * dz) / l * 0.6];
                    h.call = step.is_multiple_of(180);
                }
            } else if s.rung + 1 < s.n.ladder.len() {
                if on && cell == c && k % 2 == 0 {
                    h.flat = true;
                } else if on && cell == fsub && k % 2 == 1 {
                    h.sharp = true;
                }
            } else if !o.humming {
                if on && cell == c && k % 4 == 1 {
                    h.sharp = true;
                } else if cell == g && on {
                    // come in on a drop, and Drip sings with him
                    h.hum_down = true;
                } else if cell == fsub && on {
                    h.sharp = true;
                }
            } else if cell == g {
                if on && k % 4 == 3 {
                    h.flat = true;
                }
            } else if cell == c && on && k % 4 == 0 {
                h.hum_up = true;
            }
        }
        Phase::Cave => {
            // walk to the first pool and watch yesterday in it, hum the third, call, then go back up
            let since = now.saturating_sub(o.cave_since) as f32 / RATE as f32;
            let p = o.cave.pools.first().copied().unwrap_or([0.0, -8.0]);
            let (dx, dz) = (p[0] - o.body.x, p[1] - o.body.z);
            let l = (dx * dx + dz * dz).sqrt().max(0.001);
            let (c, sn) = (o.look[0].cos(), o.look[0].sin());
            if since > 17.0 {
                h.over = true;
            } else if since > 1.5 && l > o.cave.pool_radius + 1.0 {
                h.stick = [(c * dx + sn * dz) / l * 0.4, (-sn * dx + c * dz) / l * 0.4];
            } else if !o.humming && (6.0..11.0).contains(&since) {
                h.hum_down = true;
            } else if o.humming && since >= 11.0 {
                h.hum_up = true;
            } else if (12.0..12.02).contains(&since) {
                h.call = true;
            }
        }
        _ => {}
    }
    h
}
