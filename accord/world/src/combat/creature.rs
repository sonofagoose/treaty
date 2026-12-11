//! A creature: a wild chord with a body. Its kind is data; what it is doing is its state.

use serde::Deserialize;
use sonido_theory::Cell;

/// A kind of creature, as content gives it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    /// Its name: its table's name in the file.
    #[serde(default)]
    pub name: String,
    /// Beats from its wind-up's first tick to its landing.
    pub windup_beats: u64,
    /// The beats of the bar it may land on, 1 to 4.
    pub lands_on: Vec<u64>,
    /// Beats it rests after a landing.
    pub recover_beats: u64,
    /// How much calming makes it listen.
    pub calm_max: f32,
    /// How near Hum must be for it to come for him, and to wind up at him, in metres; and how far
    /// above or below its home he may be.
    pub aggro_range: f32,
    pub aggro_height: f32,
    pub attack_range: f32,
    /// How fast it walks and lunges, metres a second; how far from home it strays.
    pub walk_speed: f32,
    pub lunge_speed: f32,
    pub leash: f32,
    /// How near its landing must be to Hum to strike him, in metres.
    pub hit_radius: f32,
    /// How it looks: how far its points reach from its middle, in metres, and how many it has.
    pub size: f32,
    pub points: u32,
    /// How it attacks; a line runs `through` metres past where it aims, and a ring runs out
    /// `ring_speed` metres a second as far as `ring_reach`.
    #[serde(default)]
    pub attack: Attack,
    #[serde(default)]
    pub through: f32,
    #[serde(default)]
    pub ring_speed: f32,
    #[serde(default)]
    pub ring_reach: f32,
    /// Its voice once home: a part of the band, by its name in the sound's band file.
    pub part: String,
    /// The tone of the chord under Hum it sings there.
    pub sings: Sings,
}

/// How a kind attacks.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Attack {
    /// It flies at Hum and comes down where he stood half a beat before: dodge it.
    #[default]
    Lunge,
    /// It draws a line on the ground through Hum as it winds up and charges down it, past him,
    /// coming to its end on the beat: anywhere on the line then is a blow. Step aside.
    Line,
    /// It gathers where it stands and comes down there, and a ring runs out from it along the
    /// ground: in the air as it passes, Hum clears it and the pocket opens. Jump it.
    Ring,
}

/// A tone of a chord, as a creature home sings it. The third, until it is found, is the octave.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Sings {
    Root,
    Third,
    Fifth,
    Octave,
}

/// What a creature is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Roaming about home, or coming for Hum.
    Wild,
    /// Winding up from beat `from` to land on beat `land`, at `aim`.
    WindUp { from: u64, land: u64, aim: [f32; 3] },
    /// In the air from `start` toward `aim`, landing on beat `land`.
    Lunge {
        land: u64,
        start: [f32; 3],
        aim: [f32; 3],
    },
    /// Landed on beat `land` at `aim`, having come from `from` (a line's start; for anything else
    /// `aim` itself), Hum there: the blow waits a moment for a dodge just late.
    Landing {
        land: u64,
        from: [f32; 3],
        aim: [f32; 3],
    },
    /// Resting after a landing until beat `until`.
    Recover { until: u64 },
    /// Calm: it listens for so many more bars before it is wild again.
    Listening { bars_left: u32 },
    /// Tethered to Hum's hum; locked once the chord has passed its own.
    Lassoed { locked: bool },
    /// Home in Hum's band: a light about him, at this angle.
    Healed { orbit: f32 },
}

/// A creature in the world.
#[derive(Clone, Copy, Debug)]
pub struct Creature {
    /// Its kind, by its place in the kinds.
    pub kind: usize,
    /// Its own chord.
    pub cell: Cell,
    /// The landmark it belongs to.
    pub group: u8,
    pub home: [f32; 3],
    pub at: [f32; 3],
    pub face: f32,
    /// How calm it is, from 0 to its kind's most.
    pub calm: f32,
    pub state: State,
    /// How bright a strike just left it, 1 at the strike, fading.
    pub flash: f32,
}

impl Creature {
    /// Whether it is wild: not listening, tethered nor home.
    #[must_use]
    pub fn wild(&self) -> bool {
        matches!(
            self.state,
            State::Wild
                | State::WindUp { .. }
                | State::Lunge { .. }
                | State::Landing { .. }
                | State::Recover { .. }
        )
    }

    /// Whether it is home in the band.
    #[must_use]
    pub fn healed(&self) -> bool {
        matches!(self.state, State::Healed { .. })
    }

    /// The beat it lands on, if it is winding up or lunging.
    #[must_use]
    pub fn landing(&self) -> Option<u64> {
        match self.state {
            State::WindUp { land, .. } | State::Lunge { land, .. } => Some(land),
            _ => None,
        }
    }
}

/// A creature as content places it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureFile {
    pub kind: String,
    /// Its chord, written from the place's key (`Home::written`).
    pub chord: [i8; 2],
    pub group: u8,
    pub home: [f32; 3],
}
