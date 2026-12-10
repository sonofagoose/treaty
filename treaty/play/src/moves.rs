//! What Hum's body did, sounded: each move a note of the chord under him, so the moves are music
//! and never noise. A jump strikes its row's note (the chain climbs the chord: root, then fifth or
//! third, then octave); a wall kick strikes the fifth on a bar, the wall's voice; a skid brushes a
//! skin low; a catch and a climb answer softly. Each sounds when his body does it, never on a grid,
//! so Drip stays the only metronome. A move on Drip's tick blooms, louder and longer, never higher:
//! timing amplifies and never blocks.

use accord_world::Family;
use accord_world::body::Moved;
use accord_world::harmony::{Strike, arpeggio};
use serde::Deserialize;
use sonido_theory::Note;

use crate::{Play, Sound, Source};

/// The moves' sounds, `[moves]` in `opening.toml`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MoveSounds {
    /// A jump: how loud, how long it rings.
    pub jump_gain: f32,
    pub jump_ring: f32,
    /// A wall kick, a skid, a catch and a climb: how loud.
    pub kick_gain: f32,
    pub skid_gain: f32,
    pub catch_gain: f32,
    /// On Drip's tick: this much louder, ringing this much longer.
    pub bloom_gain: f32,
    pub bloom_ring: f32,
}

impl Play {
    /// The step's moves, as sounds.
    pub(crate) fn sound_moves(&mut self, now: u64, out: &mut Vec<Sound>) {
        let m = self.n.moves;
        let notes = arpeggio(self.harmony.chord(), self.harmony.third);
        // on Drip's tick, while he ticks
        let bloom = self.drip.awake && self.clock.nearest(now).1 <= self.window();
        let (gain, ring) = if bloom {
            (m.bloom_gain, m.bloom_ring)
        } else {
            (1.0, 1.0)
        };
        let strike = |family, note: Note, g: f32, dull: f32| {
            Sound::Strike(Strike {
                at: now,
                family,
                note,
                gain: g * gain,
                dull,
                source: Source::Move.id(),
                ring: m.jump_ring * ring,
            })
        };
        let moved = std::mem::take(&mut self.hum.moved);
        for &moved in &moved {
            let sound = match moved {
                Moved::Jumped { row } => {
                    let tone = self.hum.moves.row(row).map_or(0, |(_, j)| j.tone);
                    let note = notes[usize::from(tone).min(notes.len() - 1)];
                    Some(strike(Family::String, note, m.jump_gain, 0.0))
                }
                Moved::Kicked => Some(strike(Family::Bar, notes[1], m.kick_gain, 0.2)),
                Moved::Skidded => {
                    let low = notes[0]
                        .checked_down(Note::OCTAVE)
                        .and_then(|n| n.checked_down(Note::OCTAVE))
                        .unwrap_or(notes[0]);
                    Some(strike(Family::Skin, low, m.skid_gain, 0.6))
                }
                Moved::Caught => Some(strike(Family::Fork, notes[1], m.catch_gain, 0.0)),
                Moved::Climbed => Some(strike(Family::Fork, notes[2], m.catch_gain, 0.0)),
                Moved::Landed { .. } | Moved::Dropped => None,
            };
            if let Some(s) = sound {
                out.push(s);
            }
        }
        // kept for the pose, which reads them at the step's end
        self.hum.moved = moved;
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::in_the_garden;
    use crate::{Hands, Sound, Source};
    use accord_world::STEP;
    use accord_world::harmony::arpeggio;

    fn moves(out: &[Sound]) -> Vec<&Sound> {
        out.iter()
            .filter(|s| matches!(s, Sound::Strike(k) if k.source == Source::Move.id()))
            .collect()
    }

    #[test]
    fn running_makes_no_sound_of_its_own_and_a_jump_one_note_of_the_chord() {
        let mut o = in_the_garden();
        let mut out = Vec::new();
        let run = Hands {
            stick: [0.6, -0.8],
            ..Hands::default()
        };
        // ten seconds of running: no footsteps, nothing on a grid; Drip is the only metronome
        for k in 0..600u64 {
            o.step(&run, k * u64::from(STEP), &mut out);
        }
        assert!(moves(&out).is_empty(), "running sounded: {:?}", moves(&out));
        out.clear();
        let jump = Hands {
            jump: true,
            jump_held: true,
            ..run
        };
        o.step(&jump, 600 * u64::from(STEP), &mut out);
        let notes = arpeggio(o.harmony.chord(), o.harmony.third);
        let heard = moves(&out);
        assert_eq!(heard.len(), 1, "{heard:?}");
        let Sound::Strike(s) = heard[0] else {
            unreachable!()
        };
        assert!(notes.contains(&s.note), "{:?} is not of the chord", s.note);
    }
}
