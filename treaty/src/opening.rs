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
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1]).and_then(|r| day.checked_up(r)).unwrap_or(day);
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
                let t = o.n.theme;
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1]).and_then(|r| day.checked_up(r)).unwrap_or(day);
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
            Sound::Open { third } => out.push(Message::Open(accord_sound::palette::Open { third, seventh: false })),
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

/// Draws the opening as it is at `now`.
pub fn draw(o: &Opening, d: &mut Draw, now: u64, levels: &Levels) {
    let e = o.eye(now);
    d.set_camera(Some(Camera { eye: e.eye, look: e.look, up: e.up, fov_y: e.fov_deg.to_radians(), near: 0.3, far: 600.0 }));
    let lay = |p: [f32; 3]| o.lay(p);
    let awake = o.awake(now);
    let night = o.night(now);
    let dusk = 1.0 - night;
    let hum_level = levels.get(HUM_SOURCE);
    let call_level = levels.get(CALL);
    let (bx, bz) = (o.body.x, o.body.z);
    let by = o.body.y;
    // the asters: dark on the page, as tall as cathedrals once it stands, awake when their note
    // is in the chord, flashing when a call reaches them
    let g = &o.garden;
    let t = &g.things;
    for i in 0..t.len() {
        let kind = g.kinds[t.kind[i]].1;
        let flash = if now >= t.rang[i] && t.rang[i] > 0 { (-((now - t.rang[i]) as f32 / RATE as f32) * 2.5).exp() } else { 0.0 };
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
            let tip = [t.x[i] + head * a.cos(), top_y + head * 0.25, t.z[i] + head * a.sin()];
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
    let lit = (0.08 + 0.55 * near * awake + 1.5 * call_level + 0.9 * o.stand + 10.0 * pipe_level).min(1.0);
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
            d.line3(lay([c[0] + r * t0.cos(), c[1], c[2] + r * t0.sin()]), lay([c[0] + r * t1.cos(), c[1], c[2] + r * t1.sin()]), 0.08, colour);
        }
    };
    for (h, r) in [(0.0, 0.9), (0.7, 0.9), (0.7, 1.7), (0.86, 1.7), (0.86, 0.18)] {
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
        d.line3(lay(landing), lay(end), 0.5 + 0.8 * groove, with(DRIP, 0.12 + 0.35 * groove));
    }
    // dusk's knots: two strands tangled and turning, each in its note's colour, pulsing; fallen in,
    // a still loop on the ground in its root's colour
    if o.knots.out_since.is_some() {
        let secs_now = now as f32 / RATE as f32;
        for (i, k) in o.knots.knots.iter().enumerate() {
            if let Some(at) = k.fell_in {
                let settle = ((now.saturating_sub(at)) as f32 / RATE as f32).min(1.0);
                let c = with(colour_of(i32::from(k.cell.root())), 0.5 + 0.4 * (1.0 - settle));
                d.ground_ring([k.x, 0.03, k.z], 1.2, 0.12, c);
                continue;
            }
            let beat_glow = if now >= k.pulsed { (-((now - k.pulsed) as f32 / RATE as f32) * 6.0).exp() } else { 0.0 };
            for (s_i, strand) in k.strands.iter().enumerate() {
                let c = with(colour_of(i32::from(strand.cell())), 0.45 + 0.55 * beat_glow);
                let n = 28;
                let phase = s_i as f32 * 1.9 + i as f32;
                let point = |j: usize| {
                    let a = j as f32 / n as f32 * std::f32::consts::TAU;
                    let t = secs_now * (0.8 + 0.3 * s_i as f32);
                    [
                        k.x + 0.9 * (2.0 * a + t + phase).sin(),
                        1.5 + 0.5 * (3.0 * a + phase).sin(),
                        k.z + 0.9 * (3.0 * a - t).cos(),
                    ]
                };
                for j in 0..n {
                    d.line3(point(j), point(j + 1), 0.05, c);
                }
            }
        }
    }
    // the pool where the groove ends, the dry channel down to the lake, the lake and its island
    let ev = o.evening;
    let pool = o.pool();
    let island = o.island_at();
    let flowing = o.spigot.flowing;
    if o.stand > 0.5 {
        d.ground_ring([pool[0], 0.02, pool[1]], ev.pool_radius, 0.15, with(DRIP, if flowing { 0.7 } else { 0.1 }));
        d.line3(lay([pool[0], 0.02, pool[1] + ev.pool_radius]), lay([pool[0], 0.02, landing[2] + ev.lake]), 0.4, with(DRIP, if flowing { 0.25 } else { 0.06 }));
        d.ground_ring([island[0], 0.02, island[1]], ev.island - ev.lake, 0.3, with(DRIP, 0.22));
        d.ground_ring([island[0], 0.03, island[1]], ev.island_radius, 0.15, with(HUM, 0.3));
        let post_lit = match o.song_bar(now) {
            Some(b) if b + 1 >= u64::from(ev.bars) => 1.0,
            Some(_) => 0.4,
            None => 0.15,
        };
        d.line3([island[0], 0.0, island[1]], [island[0], 6.0, island[1]], 0.2, with(colour_of(0), post_lit));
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
            d.line3(lay([landing[0] - 0.2, 0.03, landing[2] + z]), lay([landing[0] + 0.2, 0.03, landing[2] + z + 0.7]), 0.3, with(DRIP, 0.9));
            z += 1.5;
        }
        d.line3(lay([landing[0], m_ground(o)[2], landing[2]]), lay(landing), 0.25, with(DRIP, 0.9));
    }
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2;
        let (cx, cz) = (t.cos(), t.sin());
        d.line3(lay([f[0] + 0.9 * cx, 0.0, f[2] + 0.9 * cz]), lay([f[0] + 0.9 * cx, tall * 0.7, f[2] + 0.9 * cz]), 0.08, brass);
        d.line3(lay([f[0] + 1.7 * cx, tall * 0.7, f[2] + 1.7 * cz]), lay([f[0] + 1.7 * cx, tall * 0.86, f[2] + 1.7 * cz]), 0.08, brass);
    }
    for dx in [-0.35, 0.35] {
        d.line3(lay([f[0] + dx, tall * 0.78 + 0.35, f[2]]), lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]), 0.08, brass);
        d.line3(lay([f[0] + dx, tall * 0.78 - 0.35, f[2]]), lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]), 0.08, brass);
        d.line3(lay([f[0] + dx, tall * 0.78 + 0.35, spout_end[2] + 0.35]), lay([f[0] + dx, tall * 0.45, spout_end[2] + 0.35]), 0.08, brass);
        d.line3(lay([f[0] + dx, tall * 0.78 - 0.35, spout_end[2] - 0.35]), lay([f[0] + dx, tall * 0.45, spout_end[2] - 0.35]), 0.08, brass);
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
            d.line3(lay([m[0], y, m[2]]), lay([m[0], (y + 0.5).min(m[1]), m[2]]), 0.18, DRIP);
        } else {
            let s = (now - drop.lands) as f32 / (RATE as f32 * 0.5);
            let r = 0.2 + if drop.one { 2.2 } else { 1.5 } * s;
            d.ground_ring([m[0], 0.01, m[2]], r, 0.08, with(DRIP, 1.0 - s));
        }
    }
    // Drip, at the lip: pulsing with his theme while the bar is asked for
    if o.drip_shown() {
        let p = o.drip(now);
        let pulse = if matches!(o.phase, Phase::Bar | Phase::AskHum | Phase::Humming) {
            1.0 + 0.45 * (-o.beat_part(now) * 7.0).exp()
        } else if o.phase == Phase::Garden {
            if o.drip_against.is_some() && now >= o.drip_ticked {
                1.0 + 0.5 * (-((now - o.drip_ticked) as f32 / RATE as f32) * 9.0).exp()
            } else {
                0.85 + 0.05 * ((now as f32 / RATE as f32) * 1.2).sin()
            }
        } else {
            1.0
        };
        let swell = if o.phase == Phase::Hang { ((now - o.since) as f32 / (RATE as f32 * o.n.time.hang)).min(1.0) } else { 1.0 };
        let r = 0.3 * pulse * (0.6 + 0.4 * swell);
        let asleep = o.phase == Phase::Garden && o.drip_against.is_none();
        let glow = if asleep { 0.35 } else { (0.6 + 6.0 * levels.get(DRIP_SOURCE) + 4.0 * levels.get(THEME_SOURCE)).min(1.0) };
        for k in 0..12 {
            let t0 = k as f32 / 12.0 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
            d.line3(lay([p[0] + r * t0.cos(), p[1] + r * t0.sin(), p[2]]), lay([p[0] + r * t1.cos(), p[1] + r * t1.sin(), p[2]]), 0.06, with(DRIP, glow));
        }
        d.line3(lay([p[0], p[1] + r, p[2]]), lay([p[0], p[1] + r * 1.9, p[2]]), 0.06, with(DRIP, glow));
    }
    // Hum: bone-white, his light breathing with his sound
    let light = awake * (0.55 + (8.0 * hum_level + 2.5 * call_level).min(0.45));
    let hc = with(HUM, light);
    let lying = matches!(o.phase, Phase::Lie | Phase::River | Phase::Island | Phase::Song | Phase::Night);
    let lie_k = if o.phase == Phase::Lie { ((now - o.since) as f32 / (RATE as f32 * ev.lie)).min(1.0) } else if lying { 1.0 } else { 0.0 };
    // lying down: his height turns into a length along the water, as the page laid things flat
    let lay = |p: [f32; 3]| {
        let q = lay(p);
        if lie_k <= 0.0 {
            return q;
        }
        let a = lie_k * std::f32::consts::FRAC_PI_2;
        [q[0], 0.25 + (q[1] - 0.25) * a.cos(), q[2] + (q[1] - 0.25) * a.sin()]
    };
    for (y, r) in [(0.02, 0.35), (0.5, 0.42), (1.0, 0.3)] {
        let n = 16;
        for k in 0..n {
            let t0 = k as f32 / n as f32 * std::f32::consts::TAU;
            let t1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
            d.line3(lay([bx + r * t0.cos(), y + by, bz + r * t0.sin()]), lay([bx + r * t1.cos(), y + by, bz + r * t1.sin()]), 0.05, hc);
        }
    }
    for k in 0..4 {
        let t = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        d.line3(lay([bx + 0.35 * t.cos(), 0.02 + by, bz + 0.35 * t.sin()]), lay([bx + 0.3 * t.cos(), 1.0 + by, bz + 0.3 * t.sin()]), 0.05, hc);
    }
    let (fx, fz) = (o.body.face.sin(), -o.body.face.cos());
    d.line3(lay([bx, 0.5 + by, bz]), lay([bx + 0.7 * fx, 0.5 + by, bz + 0.7 * fz]), 0.05, hc);
    d.ground_ring([bx, 0.01, bz], 1.3, 0.05, with(HUM, 0.12 * awake));
    // the calls: a ring of light from where Hum stood, as bright as the call sounds
    let garden = o.phase == Phase::Garden;
    let reach = g.kinds.first().map_or(34.0, |k| k.1.reach);
    let speed = g.faces.sound_speed;
    let span = if garden { (RATE as f32 * reach / speed) as u64 } else { (RATE as f32 * 2.6) as u64 };
    let root = i32::from(g.chord().root.cell());
    for &(at, p) in &o.rings {
        if now < at || now - at > span {
            continue;
        }
        let t = (now - at) as f32 / span as f32;
        let r = if garden { 0.6 + reach * t } else { 0.6 + 14.0 * t };
        d.ground_ring([p[0], 0.02, p[1]], r, if garden { 0.25 } else { 0.12 }, with(colour_of(if garden { root } else { 0 }), (0.3 + 3.0 * call_level).min(1.0) * (1.0 - t)));
    }
    if let Some(b) = o.song_bar(now) {
        let chords = o.song_chords();
        let bar = (b as usize).min(chords.len() - 1);
        let into = ((now - o.origin) % (4 * o.beat)) as f32 / (4 * o.beat) as f32;
        let root = i32::from(sonido_theory::Key::C.chord_on(chords[bar]).root.cell());
        d.ground_ring([island[0], 0.05, island[1]], ev.island_radius + 40.0 * into, 0.6, with(colour_of(root), 0.9 * (1.0 - into)));
    }
    // the whole wheel, while R1 is held: the day's chords lit, the chord under Hum brightest, the
    // cell the right stick points at ringed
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
    // the words: Drip's captions, and the soft line asking for a button
    let (w, h) = d.size();
    let (w, h) = (w as f32, h as f32);
    if let Some((text, since)) = &o.caption {
        let s = (now.saturating_sub(*since)) as f32 / RATE as f32;
        let fade = (s / 0.3).min(1.0) * ((o.n.captions.seconds - s) / 0.4).clamp(0.0, 1.0);
        let size = 16.0;
        let tw = Draw::text_width(size, text);
        d.text([(w - tw) * 0.5, h * 0.82], size, with(DRIP, fade), text);
    }
    if let Some(p) = &o.prompt {
        let size = 12.0;
        let tw = Draw::text_width(size, p);
        let breathe = 0.35 + 0.25 * (-o.beat_part(now) * 5.0).exp();
        d.text([(w - tw) * 0.5, h * 0.92], size, with(HUM, breathe), p);
    }
}

/// Plays the opening through, as the world's test does: walks up to the pipe, answers Drip, calls
/// a bar on the beat, hums and lets go on the tick, then walks the Garden. For headless runs and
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
        Phase::AskHum if (now - o.since) > RATE as u64 / 2 => h.hum_down = true,
        Phase::Humming if (now - o.since) as f32 / RATE as f32 > o.n.time.hold_least => h.hum_up = beat_near(o),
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
                // turn the view round to the water with the right stick, then walk to the pool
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
                    h.call = step % 180 == 0;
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
                } else if cell == g {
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
        _ => {}
    }
    h
}
