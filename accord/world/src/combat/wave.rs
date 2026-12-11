//! A strike's note carrying: a ring going out from where Hum struck at the speed of sound, which
//! strikes each creature past the strike's reach once as it arrives, the weaker the farther, until
//! it dies at the wave's reach (Gameguy's, after Morgan: "is there supposed to be an attack with
//! some range?").

use sonido_theory::Cell;

use super::clash::Blow;
use super::motion::flat;
use super::{Combat, Out, Pack, State, Turn};

/// A strike's note carrying outward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    /// Where Hum stood when he struck, and how far the note has gone.
    pub from: [f32; 3],
    pub reach: f32,
    /// The chord he struck in, and whether it was on the tick.
    pub cell: Cell,
    pub on_tick: bool,
}

impl Combat {
    /// Each wave a step farther, at the speed of sound as the world goes now; a creature it passes
    /// past the strike's reach is struck, `wave_least` of a strike at the wave's end.
    pub(super) fn carry(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        let s = self.n.strike;
        let mut waves = core::mem::take(&mut self.waves);
        for w in &mut waves {
            let (was, now) = (w.reach, w.reach + t.sound_speed * t.dt);
            w.reach = now;
            for id in 0..pack.creatures.len() {
                let c = &pack.creatures[id];
                let d = flat(c.at, w.from);
                let strikeable = c.wild() || matches!(c.state, State::Listening { .. });
                if !strikeable
                    || (c.at[1] - w.from[1]).abs() >= s.height
                    || d <= s.reach
                    || d > s.wave
                    || d <= was
                    || d > now
                {
                    continue;
                }
                let far = ((d - s.reach) / (s.wave - s.reach).max(0.01)).clamp(0.0, 1.0);
                let strength = 1.0 - (1.0 - s.wave_least) * far;
                let blow = Blow {
                    cell: w.cell,
                    on_tick: w.on_tick,
                    strength,
                    at: t.now,
                };
                self.calm(pack, id, blow, out);
                out.push(Out::Waved {
                    id,
                    at: t.now,
                    strength,
                });
            }
        }
        waves.retain(|w| w.reach <= s.wave);
        self.waves = waves;
    }
}
