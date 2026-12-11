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
//! that whoever counts it in knows what is coming. Its numbers are `content/fight.toml`, the kinds of
//! creature `content/kinds/creatures.toml`, and a place's creatures a file of that place.

#[cfg(test)]
mod attack_tests;
mod clash;
pub mod creature;
mod motion;
mod numbers;
mod pack;
mod ring;
mod round_up;
#[cfg(test)]
mod tests;
mod wave;

pub use creature::{Attack, Creature, Kind, Sings, State};
pub use numbers::{Hits, Lasso, Numbers, Pocket, Strikes};
pub use pack::Pack;
pub use ring::GroundRing;
pub use wave::Wave;

use sonido_theory::{Cell, Note};

use crate::content::{Content, rows};
use crate::home::Home;
use crate::pulse::Clock;
use motion::near;
use numbers::File;

/// The fight's numbers, and the kinds of creature.
const FIGHT: &str = "fight.toml";
const KINDS: &str = "kinds/creatures.toml";

/// What the world gives the fight in a step.
#[derive(Clone, Copy, Debug)]
pub struct Turn<'a> {
    /// The step's first sample, and its seconds as the world moves now.
    pub now: u64,
    pub dt: f32,
    pub clock: &'a Clock,
    /// How near a beat a press is on it, seconds.
    pub window: f32,
    /// Hum: where his feet are, the way he faces, untouchable now, the chord under him and whether
    /// the third is found.
    pub hum: [f32; 3],
    pub face: f32,
    pub untouchable: bool,
    /// Hum off the ground: a ring passes under him.
    pub aloft: bool,
    pub home: Home,
    pub cell: Cell,
    pub third: bool,
    /// The pack waiting while time is thick: nothing winds up, and wind-ups wait.
    pub held: bool,
    /// How fast a sound travels, metres a second: a strike's wave goes at it.
    pub sound_speed: f32,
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
    /// A creature landed, on the beat at `at`.
    Landed {
        id: usize,
        at: u64,
    },
    /// A ring began to run out along the ground from where creature `id` came down.
    Ring {
        id: usize,
        at: u64,
    },
    /// Hum, in the air, cleared creature `id`'s ring.
    Cleared {
        id: usize,
        at: u64,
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
    /// A strike sounded `note`, on the nearest creature `id` if it reached one; in its chord, on
    /// the beat; Hum turned to face `face` if he turned to one.
    Struck {
        id: Option<usize>,
        at: u64,
        note: Note,
        in_chord: bool,
        on_tick: bool,
        face: Option<f32>,
    },
    /// A strike's wave reached creature `id` past the reach, this strong of a strike.
    Waved {
        id: usize,
        at: u64,
        strength: f32,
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
    /// A calmed creature heard no tether in time, and is wild again.
    Unsettled {
        id: usize,
        at: u64,
    },
    /// Every creature of a landmark is home.
    GroupHealed {
        group: u8,
        at: u64,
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
    /// The creatures brought home: Hum's band, which travels with him.
    pub band: Vec<Creature>,
    /// The pocket's last sample, if it is open; and the beat it ends on.
    pub pocket: Option<(u64, u64)>,
    /// Hum's composure, the bars since his last blow, and when he gets up, if down.
    pub composure: u8,
    calm_bars: u32,
    pub down_until: Option<u64>,
    /// When the next strike may come, and the arpeggio's next note.
    strike_ready: u64,
    arp: usize,
    /// The strikes' notes carrying outward.
    pub waves: Vec<Wave>,
    /// The rings running out along the ground.
    pub rings: Vec<GroundRing>,
    /// When the last dodge went.
    dodged_at: Option<u64>,
    /// Where Hum stood when he dodged.
    dodged_from: [f32; 3],
    /// The next beat to decide.
    next_beat: Option<u64>,
}

impl Combat {
    /// The fight: its numbers, and the kinds of creature.
    pub fn from_content(c: &Content) -> Result<Combat, String> {
        let f: File = c.file(FIGHT)?;
        let mut kinds: Vec<Kind> = Vec::new();
        for (name, mut k) in rows::<Kind>(KINDS, "kind", c.file(KINDS)?)? {
            k.name = name;
            kinds.push(k);
        }
        for k in &kinds {
            if k.lands_on.iter().any(|b| !(1..=4).contains(b)) || k.windup_beats == 0 {
                return Err(format!("{KINDS}: kind {} lands off the bar", k.name));
            }
        }
        Ok(Combat {
            n: Numbers {
                dodge: f.dodge,
                strike: f.strike,
                lasso: f.lasso,
                hit: f.hit,
                pocket: f.pocket,
                kinds,
            },
            band: Vec::new(),
            pocket: None,
            composure: f.hit.composure,
            calm_bars: 0,
            down_until: None,
            strike_ready: 0,
            arp: 0,
            waves: Vec::new(),
            rings: Vec::new(),
            dodged_at: None,
            dodged_from: [0.0; 3],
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
    pub fn engaged(&self, pack: &Pack, hum: [f32; 3]) -> bool {
        self.menaced(pack, hum)
            || pack
                .creatures
                .iter()
                .any(|c| matches!(c.state, State::Listening { .. } | State::Lassoed { .. }))
    }

    /// Whether a wild creature is on Hum: near him and wild, or winding up, coming, landing or
    /// getting up again. A calm one, listening or tethered, is not.
    #[must_use]
    pub fn menaced(&self, pack: &Pack, hum: [f32; 3]) -> bool {
        pack.creatures.iter().any(|c| match c.state {
            State::Healed { .. } | State::Listening { .. } | State::Lassoed { .. } => false,
            State::WindUp { .. }
            | State::Lunge { .. }
            | State::Landing { .. }
            | State::Recover { .. } => true,
            State::Wild => near(c.at, hum, self.n.kinds[c.kind].aggro_range),
        })
    }

    /// The danger landing soonest.
    #[must_use]
    pub fn threat(&self, pack: &Pack, clock: &Clock) -> Option<Threat> {
        pack.creatures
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
    pub fn count_at(&self, pack: &Pack, k: u64) -> Option<Count> {
        pack.creatures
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

    /// One step of the fight, with the creatures of the place Hum is in.
    pub fn step(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        for c in &mut pack.creatures {
            c.flash = (c.flash - t.dt * 3.0).max(0.0);
        }
        if t.dodged {
            self.dodged_at = Some(t.now);
            self.dodged_from = t.hum;
        }
        if self.pocket.is_some_and(|(until, _)| t.now >= until) {
            self.pocket = None;
        }
        // each beat decided half a beat before it comes; beats the fight was not stepped through
        // (Hum away under the Garden) are let go, never played late all at once
        let half = t.clock.beat() / 2;
        let mut k = *self.next_beat.get_or_insert(t.clock.next(t.now));
        if t.clock.at(k) + t.clock.beat() < t.now {
            k = t.clock.next(t.now);
        }
        while t.clock.at(k) <= t.now + half {
            self.on_beat(k, t, pack, out);
            k += 1;
        }
        self.next_beat = Some(k);
        self.move_creatures(t, pack, out);
        self.run_rings(t, pack, out);
        for c in &mut self.band {
            motion::orbit(c, t);
        }
        self.strike(t, pack, out);
        self.carry(t, pack, out);
        self.round_up(t, pack, out);
    }

    /// The creatures brought home leave their place and join the band, which travels with Hum.
    pub fn gather(&mut self, pack: &mut Pack) {
        self.band.extend(pack.take_home());
    }

    /// Beat `k`, half a beat ahead: wind-ups start, listening runs down, composure comes back.
    fn on_beat(&mut self, k: u64, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        let at = t.clock.at(k);
        let one = t.clock.is_one(k);
        if one {
            for (id, c) in pack.creatures.iter_mut().enumerate() {
                if let State::Listening { bars_left } = c.state {
                    c.state = if bars_left <= 1 {
                        c.calm = 0.0;
                        out.push(Out::Unsettled { id, at });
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
        // time thick holds the pack: wind-ups wait, a beat for each beat that passes
        if t.held {
            for c in &mut pack.creatures {
                if let State::WindUp { from, land, aim } = c.state {
                    c.state = State::WindUp {
                        from: from + 1,
                        land: land + 1,
                        aim,
                    };
                }
            }
            return;
        }
        // a pocket holds the pack: nothing winds up in it
        let pocket_end = self.pocket.map(|(_, end)| end);
        if pocket_end.is_some_and(|end| k < end) || self.down(at) {
            return;
        }
        let winding = pack
            .creatures
            .iter()
            .filter(|c| matches!(c.state, State::WindUp { .. }))
            .count();
        if winding >= 2 {
            return;
        }
        for id in 0..pack.creatures.len() {
            let c = pack.creatures[id];
            let kind = &self.n.kinds[c.kind];
            if c.state != State::Wild || !near(c.at, t.hum, kind.attack_range) {
                continue;
            }
            let land = k + kind.windup_beats;
            let slot = t.clock.in_bar(land);
            let taken = pack.creatures.iter().any(|o| o.landing() == Some(land));
            if !kind.lands_on.contains(&slot) || taken {
                continue;
            }
            pack.creatures[id].state = State::WindUp {
                from: k,
                land,
                aim: t.hum,
            };
            out.push(Out::WindUp {
                id,
                at,
                land_at: t.clock.at(land),
                note: t.home.chord_on(c.cell).root,
            });
            // one new wind-up a beat
            break;
        }
    }
}
