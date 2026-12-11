//! The band: the creatures brought home, each a voice of Sonido's on its kind's part of the band
//! (`kinds/creatures.toml`, `part`), singing its kind's tone of the chord under Hum (`sings`). It
//! keeps no time of its own, since Drip is the only metronome: it answers a change of chord once,
//! plays on the beats each kind lands on only while Drip ticks, and lands with a hum. Its numbers
//! are `content/band.toml`.

use accord_world::Content;
use accord_world::combat::Sings;
use accord_world::harmony::arpeggio;
use serde::Deserialize;
use sonido_theory::{Chord, Note};

use crate::{Play, RATE, Sound};

/// How hard the band plays something, and how long it holds it.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Played {
    pub velocity: f32,
    pub hold_beats: f32,
}

/// A change of chord: each member once, one after another.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub velocity: f32,
    pub apart_s: f32,
    pub hold_beats: f32,
}

/// On Drip's beats: how hard, and harder on the one.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OnBeat {
    pub velocity: f32,
    pub one: f32,
    pub hold_beats: f32,
}

/// A creature come home: its new voice strums the chord, after its bloom.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Welcome {
    pub after_beats: f32,
    pub apart_s: f32,
    pub velocity: f32,
    pub hold_beats: f32,
}

/// The band's numbers.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub change: Change,
    pub beat: OnBeat,
    pub welcome: Welcome,
    pub landing: Played,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        c.file("band.toml")
    }
}

/// The tone `sings` of `chord`, for the `nth` member of a kind before this one: the chord's
/// members are root, third and fifth once the third is found, root and fifth before, and past the
/// last they come round again an octave up. The third not yet found is the octave.
pub(crate) fn tone(chord: Chord, third: bool, sings: Sings, nth: usize) -> Note {
    let a = arpeggio(chord, third);
    let members: &[Note] = if third { &a[..3] } else { &a[..2] };
    let start = match (sings, third) {
        (Sings::Root, _) => 0,
        (Sings::Third, true) => 1,
        (Sings::Fifth, true) => 2,
        (Sings::Fifth, false) => 1,
        (Sings::Third | Sings::Octave, _) => members.len(),
    };
    let k = start + nth.min(8);
    let mut note = members[k % members.len()];
    for _ in 0..k / members.len() {
        note = note.checked_up(Note::OCTAVE).unwrap_or(note);
    }
    note
}

impl Play {
    /// How many creatures are home.
    #[must_use]
    pub fn band_size(&self) -> usize {
        self.combat.band.len()
    }

    /// Each member's kind, its tone of the chord under Hum, and its share of its part's strength,
    /// in the order they came home. Several of one kind spread up the chord's tones; several on one
    /// part share it, each at one over the root of how many there are (Claude's), so a part grows
    /// in body more than in loudness as the band does.
    fn members(&self) -> impl Iterator<Item = (usize, Note, f32)> + '_ {
        let chord = self.harmony.chord();
        let third = self.harmony.third;
        let kinds = &self.combat.n.kinds;
        self.combat.band.iter().enumerate().map(move |(i, c)| {
            let kind = &kinds[c.kind];
            let before = self.combat.band[..i]
                .iter()
                .filter(|o| o.kind == c.kind)
                .count();
            let part = self
                .combat
                .band
                .iter()
                .filter(|o| kinds[o.kind].part == kind.part)
                .count();
            let share = 1.0 / (part.max(1) as f32).sqrt();
            (c.kind, tone(chord, third, kind.sings, before), share)
        })
    }

    fn beats(&self, beats: f32) -> f32 {
        beats * self.clock.beat() as f32 / RATE as f32
    }

    /// The chord has changed: each member once, on its tone of the new chord, a little apart.
    pub(crate) fn band_answers_change(&self, at: u64, out: &mut Vec<Sound>) {
        let n = self.band.change;
        let apart = (n.apart_s.max(0.0) * RATE as f32) as u64;
        let hold = self.beats(n.hold_beats);
        for (i, (kind, note, share)) in self.members().enumerate() {
            out.push(Sound::Band {
                at: at + i as u64 * apart,
                kind,
                note,
                velocity: n.velocity * share,
                hold,
            });
        }
    }

    /// Drip ticks `beat` of the bar (1 to 4) at `at`: the members whose kind lands on it play;
    /// but while a wild one is on Hum the beat is the pack's, so that a sound on it is a landing
    /// (Claude's). The band still answers a change and lands with him.
    pub(crate) fn band_on_beat(&self, at: u64, beat: u8, out: &mut Vec<Sound>) {
        if self.combat.menaced(&self.here().pack, self.hum_at()) {
            return;
        }
        let n = self.band.beat;
        let hold = self.beats(n.hold_beats);
        let velocity = if beat == 1 { n.one } else { n.velocity };
        for (kind, note, share) in self.members() {
            if self.combat.n.kinds[kind]
                .lands_on
                .contains(&u64::from(beat))
            {
                out.push(Sound::Band {
                    at,
                    kind,
                    note,
                    velocity: velocity * share,
                    hold,
                });
            }
        }
    }

    /// Member `m` has just come home: after its bloom it strums the chord under Hum on its part,
    /// from the root up through the octave, or to its own tone if that is higher.
    pub(crate) fn band_welcomes(&self, m: usize, now: u64, out: &mut Vec<Sound>) {
        let Some(c) = self.combat.band.get(m) else {
            return;
        };
        let n = self.band.welcome;
        let kind = &self.combat.n.kinds[c.kind];
        let chord = self.harmony.chord();
        let third = self.harmony.third;
        let own = tone(chord, third, kind.sings, 0);
        let octave = tone(chord, third, Sings::Octave, 0);
        let top = if own.cents() > octave.cents() {
            own
        } else {
            octave
        };
        let at = now + (self.beats(n.after_beats) * RATE as f32) as u64;
        let apart = (n.apart_s.max(0.0) * RATE as f32) as u64;
        let hold = self.beats(n.hold_beats);
        for k in 0..8 {
            let note = tone(chord, third, Sings::Root, k);
            out.push(Sound::Band {
                at: at + k as u64 * apart,
                kind: c.kind,
                note,
                velocity: n.velocity,
                hold,
            });
            if note.cents() >= top.cents() {
                break;
            }
        }
    }

    /// A hum lands, `full` of the fullest: every member at once.
    pub(crate) fn band_lands(&self, at: u64, full: f32, out: &mut Vec<Sound>) {
        let n = self.band.landing;
        let hold = self.beats(n.hold_beats);
        for (kind, note, share) in self.members() {
            out.push(Sound::Band {
                at,
                kind,
                note,
                velocity: n.velocity * full.clamp(0.0, 1.0) * share,
                hold,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use accord_world::combat::{Sings, State};
    use sonido_theory::{Cell, Key, Note};

    use super::tone;
    use crate::testing::in_the_garden;
    use crate::{Hands, Play, Sound};

    fn band(out: &[Sound]) -> Vec<(u64, usize)> {
        out.iter()
            .filter_map(|s| match s {
                Sound::Band { at, kind, .. } => Some((*at, *kind)),
                _ => None,
            })
            .collect()
    }

    fn home(o: &mut Play, kind: usize) {
        let mut c = o.garden.pack.creatures[0];
        c.kind = kind;
        c.state = State::Healed { orbit: 0.0 };
        o.combat.band.push(c);
    }

    #[test]
    fn each_tone_is_the_chords_and_the_third_unfound_is_the_octave() {
        let c = Key::C.chord_on(Cell::major(0));
        let (root, third, fifth) = (c.root, c.root.up(Note::of(5, 4)), c.root.up(Note::FIFTH));
        let octave = root.up(Note::OCTAVE);
        assert_eq!(tone(c, true, Sings::Root, 0), root);
        assert_eq!(tone(c, true, Sings::Third, 0), third);
        assert_eq!(tone(c, true, Sings::Fifth, 0), fifth);
        assert_eq!(tone(c, true, Sings::Octave, 0), octave);
        assert_eq!(
            tone(c, false, Sings::Third, 0),
            octave,
            "unfound, the third is the octave"
        );
        assert_eq!(tone(c, false, Sings::Fifth, 0), fifth);
        // a second and a third of a kind take the chord's next tones up
        assert_eq!(tone(c, true, Sings::Third, 1), fifth);
        assert_eq!(tone(c, true, Sings::Third, 2), octave);
        assert_eq!(tone(c, true, Sings::Third, 3), third.up(Note::OCTAVE));
        assert_eq!(tone(c, false, Sings::Root, 1), fifth);
        assert_eq!(tone(c, false, Sings::Root, 2), octave);
        // a minor chord's third is its own
        let am = Key::C.chord_on(Cell::minor(0));
        assert_eq!(tone(am, true, Sings::Third, 0), am.root.up(Note::of(6, 5)));
    }

    #[test]
    fn the_band_keeps_no_time_while_drip_sleeps_and_answers_a_change_of_chord_once() {
        let mut o = in_the_garden();
        home(&mut o, 0);
        let mut out = Vec::new();
        // eight bars with nothing to wake Drip: not a sound from the band
        let bars = 8 * 4 * o.clock.beat();
        let mut now = 0;
        while now < bars {
            o.step(&Hands::default(), now, &mut out);
            now += 800;
        }
        assert!(!o.drip.awake);
        assert!(band(&out).is_empty(), "asleep, the band is silent");
        // the chord steps: one answer, and no more after it
        out.clear();
        o.step(
            &Hands {
                flat: true,
                ..Hands::default()
            },
            now,
            &mut out,
        );
        assert_eq!(o.harmony.cell, Cell::major(11));
        assert_eq!(band(&out).len(), 1, "one creature home, one answer");
        out.clear();
        for _ in 0..600 {
            now += 800;
            o.step(&Hands::default(), now, &mut out);
        }
        assert!(band(&out).is_empty());
    }

    #[test]
    fn a_creature_come_home_strums_the_chord_root_to_octave_after_its_bloom() {
        let mut o = in_the_garden();
        home(&mut o, 0);
        let mut out = Vec::new();
        o.band_welcomes(0, 1000, &mut out);
        let notes: Vec<Note> = out
            .iter()
            .filter_map(|s| match s {
                Sound::Band { note, .. } => Some(*note),
                _ => None,
            })
            .collect();
        let c = o.harmony.chord();
        assert_eq!(
            notes,
            [c.root, c.root.up(Note::FIFTH), c.root.up(Note::OCTAVE)],
            "open fifths until the third is found"
        );
        assert!(
            band(&out).iter().all(|&(at, _)| at > 1000),
            "after the bloom"
        );
    }

    #[test]
    fn while_a_wild_one_is_on_hum_the_beat_is_the_packs() {
        let mut o = in_the_garden();
        home(&mut o, 0);
        let lands_on = o.combat.n.kinds[0].lands_on[0] as u8;
        let mut out = Vec::new();
        o.band_on_beat(1000, lands_on, &mut out);
        assert!(!band(&out).is_empty(), "nothing wild near: it plays");
        let wild = o.garden.pack.creatures[0].at;
        [o.hum.body.x, o.hum.body.y, o.hum.body.z] = wild;
        let mut out = Vec::new();
        o.band_on_beat(1000, lands_on, &mut out);
        assert!(band(&out).is_empty(), "a wild one on Hum: the beat is its");
        let mut out = Vec::new();
        o.band_answers_change(1000, &mut out);
        assert!(!band(&out).is_empty(), "a change is still answered");
    }

    #[test]
    fn while_drip_ticks_each_kind_plays_on_the_beats_it_lands_on() {
        let o = in_the_garden();
        for (k, kind) in o.combat.n.kinds.iter().enumerate() {
            let mut o = in_the_garden();
            home(&mut o, k);
            for beat in 1..=4u8 {
                let mut out = Vec::new();
                o.band_on_beat(1000, beat, &mut out);
                let plays = !band(&out).is_empty();
                assert_eq!(
                    plays,
                    kind.lands_on.contains(&u64::from(beat)),
                    "{} on beat {beat}",
                    kind.name
                );
            }
        }
    }
}
