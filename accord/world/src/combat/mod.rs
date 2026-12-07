//! The fight: read, dodge, calm, round them in. No death.
//!
//! Creatures are wild chords. Each winds up in plain sight and lands only on the beat, on the beats
//! of the bar its kind lands on, never two on one beat. A dodge whose dash meets a landing opens
//! the pocket: the world slows for a bar while the beat goes on. Each strike plays the next note of
//! the chord under Hum's arpeggio, and calms a creature twice as fast in its own chord, a third
//! again on the beat. Calm, a creature listens; with the hum held it is tethered, and it locks as
//! the chord passes its own; home, every locked one blooms into the band. A blow knocks Hum back
//! and costs composure; at none he is knocked down and the pack scatters, and nothing healed is
//! ever lost.
//!
//! Decisions about a beat are made half a beat before it, as the beat's own tick is scheduled, so
//! that whoever counts it in knows what is coming. Its numbers are `content/combat.toml`.

pub mod creature;
mod round_up;

pub use creature::{Creature, Kind, State};

use serde::Deserialize;
use sonido_theory::{Cell, Key, Note, Role, Voicing};

use crate::body::Dodge;
use crate::content::Content;
use crate::pulse::Clock;
use creature::{CreatureFile, cell_of};

/// How strikes calm.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Strikes {
    /// How near a creature must be for a strike to reach it, in metres.
    pub reach: f32,
    /// Seconds between strikes; in the pocket a sixth of a beat, but within these.
    pub cooldown: f32,
    pub flurry_min: f32,
    pub flurry_max: f32,
    /// How much a strike calms; times this in the creature's own chord, and this on the beat.
    pub calm: f32,
    pub in_chord: f32,
    pub on_tick: f32,
}

/// The round-up.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lasso {
    /// How near a listening creature is tethered by the hum.
    pub range: f32,
    /// Bars a calmed creature listens for, and bars it listens for again when its tether drops.
    pub listening_bars: u32,
    pub dropped_bars: u32,
}

/// A blow, and Hum's composure.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hits {
    /// How hard Hum is knocked back, metres a second.
    pub knockback: f32,
    /// Blows before he is knocked down; bars without one for a point back.
    pub composure: u8,
    pub regain_bars: u32,
    /// Seconds he is down.
    pub knockdown: f32,
}

/// The pocket.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pocket {
    /// About how long it lasts, made an even number of beats so it ends on one.
    pub target_secs: f32,
    /// How fast the world goes in it.
    pub world_scale: f32,
    /// Beats at its end over which the world comes back up to speed.
    pub exit_beats: f32,
}

impl Pocket {
    /// Its beats at a beat of `beat_s` seconds: 2, 4, 6 or 8, ending on a beat.
    #[must_use]
    pub fn beats(&self, beat_s: f32) -> u64 {
        match (self.target_secs / beat_s.max(0.05)).round() as u64 {
            0..=2 => 2,
            3..=5 => 4,
            6..=7 => 6,
            _ => 8,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    dodge: Dodge,
    strike: Strikes,
    lasso: Lasso,
    hit: Hits,
    pocket: Pocket,
    kind: Vec<Kind>,
    #[serde(default)]
    creature: Vec<CreatureFile>,
}

/// The fight's numbers.
#[derive(Clone, Debug)]
pub struct Numbers {
    pub dodge: Dodge,
    pub strike: Strikes,
    pub lasso: Lasso,
    pub hit: Hits,
    pub pocket: Pocket,
    pub kinds: Vec<Kind>,
}

/// What the world gives the fight in a step.
#[derive(Clone, Copy, Debug)]
pub struct Turn<'a> {
    /// The step's first sample, and its seconds as the world moves now.
    pub now: u64,
    pub dt: f32,
    pub clock: &'a Clock,
    /// How near a beat a press is on it, seconds.
    pub window: f32,
    /// Hum: where his feet are, untouchable now, the chord under him and whether the third is
    /// found.
    pub hum: [f32; 3],
    pub untouchable: bool,
    pub cell: Cell,
    pub third: bool,
    /// The hands: a strike, a dodge that went, the hum held.
    pub strike: bool,
    pub dodged: bool,
    pub hum_held: bool,
}

/// What the fight asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// A creature began to wind up at `at`, to land `beats` beats on.
    WindUp {
        id: usize,
        at: u64,
        land_at: u64,
        note: Note,
    },
    /// A creature landed at `at`; `on_hum` if it struck him.
    Landed {
        id: usize,
        at: u64,
        on_hum: bool,
    },
    /// Hum took a blow at `at`, along `way`.
    Hit {
        at: u64,
        way: [f32; 2],
    },
    /// Hum is knocked down: the pack scatters.
    Down {
        at: u64,
    },
    /// The pocket opened, until `until`.
    Pocket {
        at: u64,
        until: u64,
    },
    /// A strike sounded `note`, on the creature `id` if it reached one; in its chord, on the beat.
    Struck {
        id: Option<usize>,
        at: u64,
        note: Note,
        in_chord: bool,
        on_tick: bool,
    },
    /// A creature calmed: it listens.
    Listening {
        id: usize,
        at: u64,
    },
    /// A creature tethered by the hum, or locked as the chord passed its own.
    Tethered {
        id: usize,
        at: u64,
    },
    Locked {
        id: usize,
        at: u64,
        note: Note,
    },
    /// Home: a creature healed, the bloom full on the one.
    Healed {
        id: usize,
        at: u64,
        note: Note,
        full: bool,
    },
    /// Every creature of a landmark is home.
    GroupHealed {
        group: u8,
        at: u64,
    },
    /// A healed creature's voice in the band, on its beat.
    Band {
        id: usize,
        at: u64,
        note: Note,
    },
}

/// A danger counted in: its chord, the beats left to its landing (0 on the landing), of how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Count {
    pub cell: Cell,
    pub left: u64,
    pub of: u64,
}

/// The danger landing soonest: what Drip turns to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threat {
    pub id: usize,
    pub cell: Cell,
    pub at: [f32; 3],
    pub land: u64,
    pub land_at: u64,
}

/// The fight as it is now.
#[derive(Clone, Debug)]
pub struct Combat {
    pub n: Numbers,
    pub creatures: Vec<Creature>,
    /// The pocket's last sample, if it is open; and the beat it ends on.
    pub pocket: Option<(u64, u64)>,
    /// Hum's composure, the bars since his last blow, and when he gets up, if down.
    pub composure: u8,
    calm_bars: u32,
    pub down_until: Option<u64>,
    /// When the next strike may come, and the arpeggio's next note.
    strike_ready: u64,
    arp: usize,
    /// When the last dodge went.
    dodged_at: Option<u64>,
    /// The next beat to decide.
    next_beat: Option<u64>,
}

impl Combat {
    pub fn from_content(c: &Content) -> Result<Combat, String> {
        let f: File = c.file("combat.toml")?;
        let mut creatures = Vec::with_capacity(f.creature.len());
        for (i, cf) in f.creature.iter().enumerate() {
            let kind = f
                .kind
                .iter()
                .position(|k| k.name == cf.kind)
                .ok_or_else(|| format!("combat.toml: creature {i} is of no kind: {}", cf.kind))?;
            creatures.push(Creature {
                kind,
                cell: cell_of(cf.cell),
                group: cf.group,
                home: cf.home,
                at: cf.home,
                face: 0.0,
                calm: 0.0,
                state: State::Wild,
                flash: 0.0,
            });
        }
        for k in &f.kind {
            if k.lands_on.iter().any(|b| !(1..=4).contains(b)) || k.windup_beats == 0 {
                return Err(format!("combat.toml: kind {} lands off the bar", k.name));
            }
        }
        Ok(Combat {
            n: Numbers {
                dodge: f.dodge,
                strike: f.strike,
                lasso: f.lasso,
                hit: f.hit,
                pocket: f.pocket,
                kinds: f.kind,
            },
            creatures,
            pocket: None,
            composure: f.hit.composure,
            calm_bars: 0,
            down_until: None,
            strike_ready: 0,
            arp: 0,
            dodged_at: None,
            next_beat: None,
        })
    }

    /// New numbers while the game runs; the creatures where and as they are.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(n) = Combat::from_content(c) {
            self.n = n.n;
        }
    }

    /// Whether the pocket is open at `now`.
    #[must_use]
    pub fn in_pocket(&self, now: u64) -> bool {
        self.pocket.is_some_and(|(until, _)| now < until)
    }

    /// Whether Hum is down at `now`.
    #[must_use]
    pub fn down(&self, now: u64) -> bool {
        self.down_until.is_some_and(|t| now < t)
    }

    /// Whether anything is going on that keeps time: a wild creature near Hum, or one calmed or
    /// tethered.
    #[must_use]
    pub fn engaged(&self, hum: [f32; 3]) -> bool {
        self.creatures.iter().any(|c| match c.state {
            State::Healed { .. } => false,
            State::Listening { .. } | State::Lassoed { .. } => true,
            State::WindUp { .. } | State::Lunge { .. } | State::Recover { .. } => true,
            State::Wild => near(c.at, hum, self.n.kinds[c.kind].aggro_range),
        })
    }

    /// The danger landing soonest.
    #[must_use]
    pub fn threat(&self, clock: &Clock) -> Option<Threat> {
        self.creatures
            .iter()
            .enumerate()
            .filter_map(|(id, c)| c.landing().map(|land| (id, c, land)))
            .min_by_key(|&(_, _, land)| land)
            .map(|(id, c, land)| Threat {
                id,
                cell: c.cell,
                at: c.at,
                land,
                land_at: clock.at(land),
            })
    }

    /// What beat `k`'s tick counts, if a creature is winding up over it: the soonest to land.
    #[must_use]
    pub fn count_at(&self, k: u64) -> Option<Count> {
        self.creatures
            .iter()
            .filter_map(|c| match c.state {
                State::WindUp { from, land, .. } if from <= k && k <= land => Some(Count {
                    cell: c.cell,
                    left: land - k,
                    of: land - from,
                }),
                State::Lunge { land, .. } if k == land => Some(Count {
                    cell: c.cell,
                    left: 0,
                    of: self.n.kinds[c.kind].windup_beats,
                }),
                _ => None,
            })
            .min_by_key(|c| c.left)
    }

    /// One step of the fight.
    pub fn step(&mut self, t: &Turn, out: &mut Vec<Out>) {
        for c in &mut self.creatures {
            c.flash = (c.flash - t.dt * 3.0).max(0.0);
        }
        if t.dodged {
            self.dodged_at = Some(t.now);
        }
        if self.pocket.is_some_and(|(until, _)| t.now >= until) {
            self.pocket = None;
        }
        // each beat decided half a beat before it comes
        let half = t.clock.beat() / 2;
        let mut k = *self.next_beat.get_or_insert(t.clock.next(t.now));
        while t.clock.at(k) <= t.now + half {
            self.on_beat(k, t, out);
            k += 1;
        }
        self.next_beat = Some(k);
        self.move_creatures(t, out);
        self.strike(t, out);
        self.round_up(t, out);
    }

    /// Beat `k`, half a beat ahead: wind-ups start, listening runs down, composure comes back,
    /// healed voices sound.
    fn on_beat(&mut self, k: u64, t: &Turn, out: &mut Vec<Out>) {
        let at = t.clock.at(k);
        let one = t.clock.is_one(k);
        if one {
            for c in &mut self.creatures {
                if let State::Listening { bars_left } = c.state {
                    c.state = if bars_left <= 1 {
                        c.calm = 0.0;
                        State::Wild
                    } else {
                        State::Listening {
                            bars_left: bars_left - 1,
                        }
                    };
                }
            }
            self.calm_bars += 1;
            if self.calm_bars >= self.n.hit.regain_bars.max(1) {
                self.calm_bars = 0;
                self.composure = (self.composure + 1).min(self.n.hit.composure);
            }
        }
        // the band plays in the chord being played: a healed creature's voice is its root, low
        let root = Key::C.chord_on(t.cell).root;
        let low = root
            .checked_down(Note::OCTAVE)
            .and_then(|n| n.checked_down(Note::OCTAVE))
            .unwrap_or(root);
        for (id, c) in self.creatures.iter().enumerate() {
            if one && c.healed() {
                out.push(Out::Band { id, at, note: low });
            }
        }
        // a pocket holds the pack: nothing winds up in it
        let pocket_end = self.pocket.map(|(_, end)| end);
        if pocket_end.is_some_and(|end| k < end) || self.down(at) {
            return;
        }
        let winding = self
            .creatures
            .iter()
            .filter(|c| matches!(c.state, State::WindUp { .. }))
            .count();
        if winding >= 2 {
            return;
        }
        for id in 0..self.creatures.len() {
            let c = self.creatures[id];
            let kind = &self.n.kinds[c.kind];
            if c.state != State::Wild || !near(c.at, t.hum, kind.attack_range) {
                continue;
            }
            let land = k + kind.windup_beats;
            let slot = t.clock.in_bar(land);
            let taken = self.creatures.iter().any(|o| o.landing() == Some(land));
            if !kind.lands_on.contains(&slot) || taken {
                continue;
            }
            self.creatures[id].state = State::WindUp {
                from: k,
                land,
                aim: t.hum,
            };
            out.push(Out::WindUp {
                id,
                at,
                land_at: t.clock.at(land),
                note: Key::C.chord_on(c.cell).root,
            });
            // one new wind-up a beat
            break;
        }
    }

    /// The creatures move: wild ones roam or come for Hum within their leash, a wind-up follows
    /// him with its aim until half a beat before it lands, a lunge flies and lands.
    fn move_creatures(&mut self, t: &Turn, out: &mut Vec<Out>) {
        let half = t.clock.beat() / 2;
        for id in 0..self.creatures.len() {
            let c = self.creatures[id];
            let kind = self.n.kinds[c.kind].clone();
            match c.state {
                State::Wild => {
                    let want = if near(c.at, t.hum, kind.aggro_range)
                        && (t.hum[1] - c.home[1]).abs() < 2.5
                    {
                        toward(t.hum, c.at, kind.attack_range * 0.7)
                    } else {
                        [c.home[0], c.home[2]]
                    };
                    let to = leashed(c.home, want, kind.leash);
                    self.creatures[id].at = walk(c.at, to, kind.walk_speed * t.dt);
                    self.creatures[id].face = facing(c.at, t.hum);
                }
                State::WindUp { from, land, aim } => {
                    let land_at = t.clock.at(land);
                    let aim = if t.now + half < land_at { t.hum } else { aim };
                    let dist = flat(aim, c.at);
                    let lead = ((dist / kind.lunge_speed.max(1.0)) * crate::RATE as f32) as u64;
                    self.creatures[id].face = facing(c.at, aim);
                    if t.now + lead.min(half) >= land_at {
                        self.creatures[id].state = State::Lunge {
                            land,
                            start: c.at,
                            aim,
                        };
                    } else {
                        self.creatures[id].state = State::WindUp { from, land, aim };
                    }
                }
                State::Lunge { land, start, aim } => {
                    let land_at = t.clock.at(land);
                    let dist = flat(aim, start);
                    let lead = dist / kind.lunge_speed.max(1.0) * crate::RATE as f32;
                    let left = land_at.saturating_sub(t.now) as f32;
                    let k = if lead > 0.0 {
                        (1.0 - left / lead).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let at = [
                        start[0] + (aim[0] - start[0]) * k,
                        c.home[1],
                        start[2] + (aim[2] - start[2]) * k,
                    ];
                    self.creatures[id].at = leashed_point(c.home, at, kind.leash + 2.0);
                    if t.now >= land_at {
                        self.land(id, land, aim, t, out);
                    }
                }
                State::Recover { until } => {
                    if t.clock.at(until) <= t.now {
                        self.creatures[id].state = State::Wild;
                    }
                }
                State::Listening { .. } => {}
                State::Lassoed { .. } => {
                    let to = toward(t.hum, c.at, 2.5);
                    self.creatures[id].at = walk(c.at, to, kind.walk_speed * 1.5 * t.dt);
                    self.creatures[id].at[1] += (t.hum[1] + 1.0 - c.at[1]) * (t.dt * 3.0).min(1.0);
                }
                State::Healed { orbit } => {
                    let orbit = orbit + t.dt * 1.2;
                    let r = 1.6;
                    self.creatures[id].state = State::Healed { orbit };
                    self.creatures[id].at = [
                        t.hum[0] + r * libm::cosf(orbit),
                        t.hum[1] + 1.6 + 0.2 * libm::sinf(orbit * 2.0),
                        t.hum[2] + r * libm::sinf(orbit),
                    ];
                }
            }
        }
    }

    /// Creature `id` lands on beat `land` at `aim`: a blow if Hum is there and touchable, the pocket
    /// if a dodge met it.
    fn land(&mut self, id: usize, land: u64, aim: [f32; 3], t: &Turn, out: &mut Vec<Out>) {
        let c = self.creatures[id];
        let kind = &self.n.kinds[c.kind];
        let land_at = t.clock.at(land);
        let window = (t.window * crate::RATE as f32) as u64;
        let met = self
            .dodged_at
            .is_some_and(|d| d + window >= land_at && d <= land_at + window);
        let there = near(aim, t.hum, kind.hit_radius + 0.6) && (t.hum[1] - aim[1]).abs() < 1.5;
        let on_hum = there && !t.untouchable && !self.in_pocket(t.now) && !met;
        self.creatures[id].state = State::Recover {
            until: land + kind.recover_beats.max(1),
        };
        out.push(Out::Landed {
            id,
            at: land_at,
            on_hum,
        });
        if met && !self.in_pocket(t.now) {
            let beats = self.n.pocket.beats(t.clock.beat_s());
            let end = land + beats;
            let until = t.clock.at(end);
            self.pocket = Some((until, end));
            out.push(Out::Pocket { at: t.now, until });
            // landings due in the pocket wait for its end
            for o in &mut self.creatures {
                if let State::WindUp { from, land, aim } = o.state
                    && land < end
                {
                    o.state = State::WindUp {
                        from,
                        land: land + beats,
                        aim,
                    };
                }
            }
        }
        if on_hum {
            self.blow(t, [t.hum[0] - aim[0], t.hum[2] - aim[2]], out);
        }
    }

    /// Hum takes a blow along `way`.
    fn blow(&mut self, t: &Turn, way: [f32; 2], out: &mut Vec<Out>) {
        self.calm_bars = 0;
        self.composure = self.composure.saturating_sub(1);
        out.push(Out::Hit { at: t.now, way });
        for c in &mut self.creatures {
            if let State::Lassoed { .. } = c.state {
                c.state = State::Listening {
                    bars_left: self.n.lasso.dropped_bars,
                };
            }
        }
        if self.composure == 0 {
            self.composure = self.n.hit.composure;
            self.down_until = Some(t.now + (self.n.hit.knockdown * crate::RATE as f32) as u64);
            out.push(Out::Down { at: t.now });
            for c in &mut self.creatures {
                if c.wild() {
                    c.calm = 0.0;
                    c.state = State::Wild;
                    c.at = c.home;
                }
            }
        }
    }

    /// A strike, if the hands ask and one may come: the arpeggio's next note, on the nearest
    /// creature within reach if there is one.
    fn strike(&mut self, t: &Turn, out: &mut Vec<Out>) {
        if !t.strike || t.now < self.strike_ready || self.down(t.now) {
            return;
        }
        let s = self.n.strike;
        let gap = if self.in_pocket(t.now) {
            (t.clock.beat_s() / 6.0).clamp(s.flurry_min, s.flurry_max)
        } else {
            s.cooldown
        };
        self.strike_ready = t.now + (gap * crate::RATE as f32) as u64;
        let note = arpeggio(t.cell, t.third)[self.arp % 4];
        self.arp += 1;
        let (_, off) = t.clock.nearest(t.now);
        let on_tick = off <= t.window;
        let target = self
            .creatures
            .iter()
            .enumerate()
            .filter(|(_, c)| c.wild() || matches!(c.state, State::Listening { .. }))
            .map(|(i, c)| (i, flat(c.at, t.hum), (c.at[1] - t.hum[1]).abs()))
            .filter(|&(_, d, dy)| d <= s.reach && dy < 2.5)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let mut id = None;
        let mut in_chord = false;
        if let Some((i, _, _)) = target {
            let c = &mut self.creatures[i];
            in_chord = c.cell == t.cell;
            let gain = s.calm
                * if in_chord { s.in_chord } else { 1.0 }
                * if on_tick { s.on_tick } else { 1.0 };
            c.flash = 1.0;
            if c.wild() {
                c.calm += gain;
                let max = self.n.kinds[c.kind].calm_max;
                if c.calm >= max {
                    c.calm = max;
                    c.state = State::Listening {
                        bars_left: self.n.lasso.listening_bars,
                    };
                    out.push(Out::Listening { id: i, at: t.now });
                }
            }
            id = Some(i);
        }
        out.push(Out::Struck {
            id,
            at: t.now,
            note,
            in_chord,
            on_tick,
        });
    }
}

/// The chord's arpeggio under `cell`: root, third, fifth, octave once the third is found; before,
/// root, fifth, octave, and the fifth over it.
#[must_use]
pub fn arpeggio(cell: Cell, third: bool) -> [Note; 4] {
    let chord = Key::C.chord_on(cell);
    let root = chord.root;
    let members = chord.plain(Voicing::TRIAD);
    let of = |role: Role| {
        members
            .iter()
            .find(|&(_, r)| r == role)
            .map_or(root, |(n, _)| n)
    };
    let fifth = of(Role::Fifth);
    if third {
        [root, of(Role::Third), fifth, root.up(Note::OCTAVE)]
    } else {
        [root, fifth, root.up(Note::OCTAVE), fifth.up(Note::OCTAVE)]
    }
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
}

fn near(a: [f32; 3], b: [f32; 3], r: f32) -> bool {
    flat(a, b) <= r
}

fn facing(from: [f32; 3], to: [f32; 3]) -> f32 {
    libm::atan2f(to[0] - from[0], -(to[2] - from[2]))
}

/// A place `gap` short of `target`, on the way from `from`.
fn toward(target: [f32; 3], from: [f32; 3], gap: f32) -> [f32; 2] {
    let (dx, dz) = (target[0] - from[0], target[2] - from[2]);
    let d = (dx * dx + dz * dz).sqrt().max(1e-4);
    let k = ((d - gap) / d).max(0.0);
    [from[0] + dx * k, from[2] + dz * k]
}

/// `want` kept within `leash` of `home`.
fn leashed(home: [f32; 3], want: [f32; 2], leash: f32) -> [f32; 2] {
    let (dx, dz) = (want[0] - home[0], want[1] - home[2]);
    let d = (dx * dx + dz * dz).sqrt();
    if d <= leash || d < 1e-4 {
        want
    } else {
        [home[0] + dx / d * leash, home[2] + dz / d * leash]
    }
}

fn leashed_point(home: [f32; 3], p: [f32; 3], leash: f32) -> [f32; 3] {
    let l = leashed(home, [p[0], p[2]], leash);
    [l[0], p[1], l[1]]
}

/// A step from `at` toward `to` of at most `most` metres.
fn walk(at: [f32; 3], to: [f32; 2], most: f32) -> [f32; 3] {
    let (dx, dz) = (to[0] - at[0], to[1] - at[2]);
    let d = (dx * dx + dz * dz).sqrt();
    if d <= most || d < 1e-5 {
        [to[0], at[1], to[1]]
    } else {
        [at[0] + dx / d * most, at[1], at[2] + dz / d * most]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combat() -> Combat {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        Combat::from_content(&Content::load(dir).unwrap()).unwrap()
    }

    /// Hum a few metres off the nipper, on its level.
    fn turn<'a>(clock: &'a Clock, now: u64, c: &Combat) -> Turn<'a> {
        let home = c.creatures[0].home;
        Turn {
            now,
            dt: 1.0 / 60.0,
            clock,
            window: 0.175,
            hum: [home[0] + 3.0, home[1], home[2]],
            untouchable: true,
            cell: Cell::major(0),
            third: false,
            strike: false,
            dodged: false,
            hum_held: false,
        }
    }

    #[test]
    fn a_nipper_lands_only_on_beats_two_and_four() {
        let mut c = combat();
        let clock = Clock::new(96, 0);
        let mut out = Vec::new();
        for step in 0..3_600u64 {
            c.step(&turn(&clock, step * 800, &c), &mut out);
        }
        let lands: Vec<u64> = out
            .iter()
            .filter_map(|o| match o {
                Out::Landed { at, .. } => Some(*at),
                _ => None,
            })
            .collect();
        assert!(lands.len() >= 8, "{lands:?}");
        for at in lands {
            let (k, off) = clock.nearest(at);
            assert!(off < 1e-6, "on the beat");
            assert!(
                [2, 4].contains(&clock.in_bar(k)),
                "beat {k} is {}",
                clock.in_bar(k)
            );
        }
    }

    #[test]
    fn a_dodge_on_the_landing_tick_opens_a_four_beat_pocket_at_96() {
        let mut c = combat();
        let clock = Clock::new(96, 0);
        let mut out = Vec::new();
        let mut land_at = None;
        for step in 0..1_200u64 {
            let now = step * 800;
            let mut t = turn(&clock, now, &c);
            t.untouchable = false;
            if let Some(l) = land_at
                && now <= l
                && l < now + 800
            {
                t.dodged = true;
                t.untouchable = true;
            }
            c.step(&t, &mut out);
            if land_at.is_none() {
                land_at = c.threat(&clock).map(|th| th.land_at);
            }
            if out.iter().any(|o| matches!(o, Out::Pocket { .. })) {
                break;
            }
        }
        let (at, until) = out
            .iter()
            .find_map(|o| match o {
                Out::Pocket { at, until } => Some((*at, *until)),
                _ => None,
            })
            .expect("no pocket");
        let land = land_at.unwrap();
        assert!(at >= land);
        assert_eq!(
            until,
            land + 4 * 30_000,
            "four beats at 96, ending on a beat"
        );
        assert!(c.in_pocket(at) && !out.iter().any(|o| matches!(o, Out::Hit { .. })));
    }

    #[test]
    fn strikes_calm_twice_as_fast_in_its_chord() {
        let calm_after = |cell: Cell| {
            let mut c = combat();
            let clock = Clock::new(96, 0);
            let mut t = turn(&clock, 15_000, &c);
            t.strike = true;
            t.cell = cell;
            c.step(&t, &mut Vec::new());
            c.creatures[0].calm
        };
        let own = calm_after(Cell::major(11));
        let other = calm_after(Cell::major(1));
        assert!(other > 0.0);
        assert!((own / other - 2.0).abs() < 1e-4, "{own} {other}");
    }

    #[test]
    fn three_blows_knock_hum_down_and_lose_nothing_healed() {
        let mut c = combat();
        let mut home = c.creatures[0];
        home.state = State::Healed { orbit: 0.0 };
        c.creatures.push(home);
        let clock = Clock::new(96, 0);
        let mut out = Vec::new();
        for step in 0..6_000u64 {
            let mut t = turn(&clock, step * 800, &c);
            t.untouchable = false;
            c.step(&t, &mut out);
            if out.iter().any(|o| matches!(o, Out::Down { .. })) {
                break;
            }
        }
        let hits = out.iter().filter(|o| matches!(o, Out::Hit { .. })).count();
        assert_eq!(hits, 3, "down on the third");
        assert!(out.iter().any(|o| matches!(o, Out::Down { .. })));
        assert!(c.creatures[1].healed(), "nothing healed is lost");
        assert_eq!(c.composure, c.n.hit.composure, "and he gets up whole");
    }
}
