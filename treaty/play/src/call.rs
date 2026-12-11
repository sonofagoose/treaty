//! The call sounds the land (Morgan's R1: "observation/passive but beautiful and 'breathes' with
//! the world"). It goes out over the whole place at the speed of sound, and what it comes to
//! answers as it comes to it:
//! - the things ring in their own sounds and pass it on to their kin (`accord_world::things`);
//! - a wild creature cries back in its chord's root, low and rough;
//! - a landmark's spring answers in its own chord's root, stopped and dull while it is dry, and
//!   clear once it is won.
//!
//! So a call says what is left, and where. Every answer is judged by the governor (`mix.rs`).

use accord_world::event::Family;
use accord_world::harmony::{Call, Strike};
use accord_world::terrain::Landmark;
use accord_world::{Home, STEP};
use sonido_theory::Note;

use crate::numbers::CallSounds;
use crate::place::Heard;
use crate::{ANSWERS, CRIES, Play, RATE, SPRINGS, Sound};

/// A landmark's spring answering at `at`, `k` as loud as it can: in its own chord's root, stopped
/// and dull while it is dry; a bell an octave over it, clear, once it is won.
pub(crate) fn spring_answer(
    n: &CallSounds,
    home: Home,
    l: &Landmark,
    won: bool,
    at: u64,
    k: f32,
) -> Strike {
    let root = home.chord_on(l.cell).root;
    let source = SPRINGS + u32::from(l.group);
    if won {
        Strike {
            at,
            family: Family::Bell,
            note: root.up(Note::OCTAVE),
            gain: n.won * k,
            dull: 0.0,
            source,
            ring: n.won_ring,
        }
    } else {
        Strike {
            at,
            family: Family::StoppedPipe,
            note: root,
            gain: n.dry * k,
            dull: n.dry_dull,
            source,
            ring: n.dry_ring,
        }
    }
}

/// The flat distance from `a` (x, y, z) to `b` (x and z).
fn flat(a: [f32; 3], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[1]).powi(2)).sqrt()
}

impl Play {
    /// A call goes out over the place Hum is in.
    pub(crate) fn sound_the_land(&mut self, call: Call, out: &mut Vec<Sound>) {
        let speed = self.harmony.faces.sound_speed.max(1.0);
        let n = self.n.call;
        let home = self.harmony.home;
        let heard = |d: f32| 1.0 / (1.0 + (d / n.carry.max(0.1)).powi(2));
        let when = |d: f32| call.at + (d / speed * RATE as f32) as u64;
        let strength = call.strength.min(1.0);
        let place = if self.in_cave() {
            &mut self.below
        } else {
            &mut self.garden
        };
        place.things.answer(&self.harmony, call);
        place
            .heard
            .retain(|(_, at)| *at + 3 * u64::from(RATE) > call.at);
        for (i, c) in place.pack.creatures.iter().enumerate() {
            if !c.wild() {
                continue;
            }
            let d = flat(c.at, call.from);
            let at = when(d);
            out.push(Sound::Strike(Strike {
                at,
                family: Family::Bar,
                note: home.chord_on(c.cell).root.down(Note::OCTAVE),
                gain: n.cry * strength * heard(d),
                dull: n.cry_dull,
                source: CRIES + i as u32,
                ring: n.cry_ring,
            }));
            place.heard.push((Heard::Creature(i), at));
        }
        for l in &place.terrain.landmarks {
            let d = flat(l.spring, call.from);
            let at = when(d);
            let won = place.terrain.won(l.group);
            out.push(Sound::Strike(spring_answer(
                &n,
                home,
                l,
                won,
                at,
                strength * heard(d),
            )));
            place.heard.push((Heard::Spring(l.group), at));
        }
    }

    /// Each step, the things struck by a call or by their kin ring, heard where Hum is.
    pub(crate) fn ring_out(&mut self, now: u64, out: &mut Vec<Sound>) {
        let listener = [self.hum.body.x, self.hum.body.z];
        let mut strikes = Vec::new();
        let place = if self.in_cave() {
            &mut self.below
        } else {
            &mut self.garden
        };
        place.things.echo(
            &self.harmony,
            now + u64::from(STEP),
            listener,
            ANSWERS,
            &mut strikes,
        );
        out.extend(strikes.into_iter().map(Sound::Strike));
    }
}
