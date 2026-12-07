//! Partial lists: which overtones sound, how loud, and for how long, worked out when a thing is
//! struck or a tone is held. Here are the ring rule, distance, what is open, the speaker's floor,
//! and how a note is moved by octaves into a window. Nothing here asks for memory.

use sonido_theory::Note;

use crate::palette::{Floor, Instrument, MOST_PARTIALS, Open, Partials};

/// Partials as multiples of a note, kept in order from low to high, each with its gain and its
/// time to fall 60 dB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Parts {
    pub mult: [f32; MOST_PARTIALS],
    pub gain: [f32; MOST_PARTIALS],
    pub t60: [f32; MOST_PARTIALS],
    pub len: usize,
}

impl Parts {
    pub const EMPTY: Parts = Parts {
        mult: [0.0; MOST_PARTIALS],
        gain: [0.0; MOST_PARTIALS],
        t60: [0.0; MOST_PARTIALS],
        len: 0,
    };

    /// Puts a partial in its place from low to high, and says where; `None` if the list is full.
    pub fn insert(&mut self, mult: f32, gain: f32, t60: f32) -> Option<usize> {
        if self.len >= MOST_PARTIALS {
            return None;
        }
        let mut at = self.len;
        while at > 0 && self.mult[at - 1] > mult {
            at -= 1;
        }
        let mut k = self.len;
        while k > at {
            self.mult[k] = self.mult[k - 1];
            self.gain[k] = self.gain[k - 1];
            self.t60[k] = self.t60[k - 1];
            k -= 1;
        }
        self.mult[at] = mult;
        self.gain[at] = gain;
        self.t60[at] = t60;
        self.len += 1;
        Some(at)
    }

    /// The partial within 1% of `mult`, as Gameguy finds it.
    pub fn find(&self, mult: f32) -> Option<usize> {
        (0..self.len).find(|&k| (self.mult[k] - mult).abs() < 0.01 * mult)
    }

    /// The sum of the gains squared.
    #[cfg(test)]
    pub fn energy(&self) -> f32 {
        self.gain[..self.len].iter().map(|g| g * g).sum()
    }
}

/// How much of a partial at `hz` the speaker is given: all of it from the floor up, and
/// (hz / floor)^2 under it, twelve decibels an octave (Gameguy's `underFloor`).
pub(crate) fn under_floor(hz: f32, floor: f32) -> f32 {
    if hz >= floor {
        1.0
    } else {
        let r = hz / floor;
        r * r
    }
}

/// Gameguy's rule for the speaker (`game/src/sound/sound.zig`, `forSpeaker`): a partial under the
/// floor is played softer, and what it loses goes up an octave, which keeps the note's name; from
/// the note itself `to_octave` of it goes to the octave and `to_twelfth` to the twelfth, its fifth.
/// A higher partial gives all of it to its octave, since its twelfth would be a new note. A partial
/// given more than it had rings as long as the one it stands for. The energy is kept wherever there
/// is room in the list, and it passes on upward through a partial that is itself under the floor.
/// `f0` is the note's hertz.
pub(crate) fn floor_rule(p: &mut Parts, f0: f32, floor: &Floor) {
    let mut i = 0;
    while i < p.len {
        let (m, g, t) = (p.mult[i], p.gain[i], p.t60[i]);
        let w = under_floor(f0 * m, floor.floor_hz);
        if g == 0.0 || w >= 1.0 {
            i += 1;
            continue;
        }
        let lost = g * g * (1.0 - w * w);
        p.gain[i] = g * w;
        let shares = if m <= 1.01 {
            [(2.0, floor.to_octave), (3.0, floor.to_twelfth)]
        } else {
            [(2.0, 1.0), (3.0, 0.0)]
        };
        for (up, share) in shares {
            if share == 0.0 {
                continue;
            }
            let want = m * up;
            let j = match p.find(want) {
                Some(j) => j,
                None => match p.insert(want, 0.0, t) {
                    Some(j) => j,
                    None => continue,
                },
            };
            let given = share * lost;
            if given > p.gain[j] * p.gain[j] {
                p.t60[j] = t;
            }
            p.gain[j] = libm::sqrtf(p.gain[j] * p.gain[j] + given);
        }
        i += 1;
    }
}

/// The partials of a strike: those open, at the place's tuning, each ringing by the ring rule (or
/// its own ring) and duller by distance. `ring` is the note's ring in seconds.
pub(crate) fn struck(inst: &Instrument, ring: f32, dull: f32, open: Open, minor: bool) -> Parts {
    let mut out = Parts::EMPTY;
    for partial in inst.partials.iter() {
        if !partial.sounds(open) || partial.gain == 0.0 {
            continue;
        }
        let m = partial.mult(minor);
        let t60 = if partial.ring > 0.0 {
            partial.ring
        } else {
            (ring * libm::powf(2.0 * m.max(0.5), -inst.tilt)).max(0.05)
        };
        let duller = 1.0 / (1.0 + dull.max(0.0) * (m.max(1.0) - 1.0));
        out.insert(m, partial.gain * duller, t60);
    }
    out
}

/// What kind of held tone it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pipe {
    /// A plain tone.
    Plain,
    /// A pipe stopped at one end: its odd partials.
    Stopped,
    /// A pipe open at both ends: all of them.
    Open,
}

/// The partials of a held tone at `hz`, for the speaker or for headphones (Gameguy's `heldParts`).
/// On the speaker a pipe too low to be heard at all is heard two octaves up, whole and softer; a
/// stopped pipe stays hollow, and hands what the floor takes to its fifth partial, or to its third
/// while the third is closed; a plain tone and an open pipe take the floor rule.
pub(crate) fn held(
    list: &Partials,
    pipe: Pipe,
    hz: f32,
    floor: &Floor,
    speaker: bool,
    open: Open,
) -> Parts {
    let mut p = Parts::EMPTY;
    for partial in list.iter() {
        if partial.sounds(open) && partial.gain > 0.0 {
            p.insert(partial.mult(false), partial.gain, 0.0);
        }
    }
    if !speaker {
        return p;
    }
    if pipe != Pipe::Plain && hz < floor.floor_hz * 0.5 {
        for k in 0..p.len {
            p.mult[k] *= floor.pipe_lift;
            p.gain[k] *= under_floor(hz * p.mult[k], floor.floor_hz) * floor.pipe_lift_gain;
        }
        return p;
    }
    if pipe == Pipe::Stopped {
        let mut given = 0.0;
        for k in 0..p.len {
            let w = under_floor(hz * p.mult[k], floor.floor_hz);
            if w >= 1.0 {
                continue;
            }
            given += p.gain[k] * p.gain[k] * (1.0 - w * w) * w;
            p.gain[k] *= w;
        }
        let to = if open.third { 5.0 } else { 3.0 };
        if let Some(j) = p.find(to) {
            p.gain[j] = libm::sqrtf(p.gain[j] * p.gain[j] + given);
        }
        return p;
    }
    floor_rule(&mut p, hz, floor);
    p
}

/// `note` moved by octaves into [low, 2 low) over `day`: exact, since every step is a whole number
/// of octaves. `None` only if a power would leave the range of an `i8`.
pub(crate) fn fold(note: Note, day: Note, low: Note) -> Option<Note> {
    let base = day.checked_up(low)?;
    let over = note.checked_down(base)?.checked_in_octave()?;
    base.checked_up(over)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::tests::palette;
    use crate::palette::{Partial, Pitch};

    fn floor() -> Floor {
        palette().floor
    }

    fn gameguy_string() -> Instrument {
        // Gameguy's string: harmonics 1 to 8.
        let gains = [1.0, 0.50, 0.33, 0.25, 0.20, 0.16, 0.14, 0.12];
        let mut list = [Partial {
            pitch: Pitch::Mult(0.0),
            minor: None,
            gain: 0.0,
            opens: 0,
            ring: 0.0,
        }; MOST_PARTIALS];
        for (k, g) in gains.iter().enumerate() {
            list[k].pitch = Pitch::Ratio(Note::from_ratio(k as u32 + 1, 1).unwrap());
            list[k].gain = *g;
        }
        Instrument {
            exciter: crate::palette::Exciter::Burst(96),
            level: 0.5,
            tilt: 0.5,
            ring: 1.0,
            partials: Partials { list, len: 8 },
        }
    }

    const ALL_OPEN: Open = Open {
        third: true,
        seventh: true,
    };

    #[test]
    fn for_the_speaker_a_low_note_gives_what_it_loses_up_and_keeps_its_energy() {
        // Hum's call at the Garden's note: a string's first partial is under the floor.
        let plain = struck(&gameguy_string(), 1.0, 0.0, ALL_OPEN, false);
        let mut low = plain;
        floor_rule(&mut low, 261.63, &floor());
        assert!(
            (low.energy() - plain.energy()).abs() < 1e-4,
            "{} {}",
            low.energy(),
            plain.energy()
        );
        assert!(low.gain[0] < 0.5 * plain.gain[0]);
        assert!(low.gain[1] > plain.gain[1]);
        // The octave, given more than it had, rings as long as the note it stands for.
        assert!(low.t60[1] == plain.t60[0] && plain.t60[1] < plain.t60[0]);
        // From the floor up nothing changes.
        let mut high = plain;
        floor_rule(&mut high, 523.25, &floor());
        assert_eq!(high, plain);
    }

    #[test]
    fn a_pure_tone_under_the_floor_grows_an_octave_and_a_twelfth_of_its_own() {
        let p = palette();
        let fork = &p.families[8];
        let mut tone = struck(fork, 1.0, 0.0, Open::default(), false);
        assert_eq!(tone.len, 1);
        floor_rule(&mut tone, 261.63, &p.floor);
        assert_eq!(tone.len, 3);
        assert_eq!(&tone.mult[..3], &[1.0, 2.0, 3.0]);
        assert!(
            tone.gain[1] > 0.6 && tone.gain[2] > 0.5,
            "{:?}",
            &tone.gain[..3]
        );
        assert!((tone.energy() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn energy_passes_on_upward_through_a_partial_itself_under_the_floor() {
        // A tone at 60 Hz: its octave (120 Hz) and twelfth (180 Hz) are under the floor too, so
        // what they are given goes on up, and the whole is kept.
        let p = palette();
        let mut tone = struck(&p.families[8], 1.0, 0.0, Open::default(), false);
        floor_rule(&mut tone, 60.0, &p.floor);
        assert!((tone.energy() - 1.0).abs() < 1e-4, "{}", tone.energy());
        assert!(
            tone.mult[..tone.len].windows(2).all(|w| w[0] < w[1]),
            "kept in order"
        );
        let top = (0..tone.len).map(|k| tone.mult[k]).fold(0.0f32, f32::max);
        assert!(
            60.0 * top >= 400.0,
            "the energy reaches the speaker's floor"
        );
    }

    #[test]
    fn the_ring_rule_and_distance_are_gameguys() {
        let s = struck(&gameguy_string(), 2.0, 0.5, ALL_OPEN, false);
        // ring / sqrt(2 max(m, 1/2)): the note 2/sqrt(2), its octave 1.
        assert!((s.t60[0] - 2.0 / 2f32.sqrt()).abs() < 1e-6);
        assert!((s.t60[1] - 1.0).abs() < 1e-6);
        // duller by 1 / (1 + dull (m - 1)): the octave by 1/1.5.
        assert!((s.gain[1] - 0.5 / 1.5).abs() < 1e-6);
        assert_eq!(s.gain[0], 1.0);
    }

    #[test]
    fn a_partial_waits_for_what_opens_it() {
        let s = gameguy_string();
        let mut string = s;
        string.partials.list[4].opens = 5;
        string.partials.list[6].opens = 7;
        let closed = struck(&string, 1.0, 0.0, Open::default(), false);
        assert_eq!(&closed.mult[..closed.len], &[1.0, 2.0, 3.0, 4.0, 6.0, 8.0]);
        let third = struck(
            &string,
            1.0,
            0.0,
            Open {
                third: true,
                seventh: false,
            },
            false,
        );
        assert_eq!(
            &third.mult[..third.len],
            &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0]
        );
        let both = struck(&string, 1.0, 0.0, ALL_OPEN, false);
        assert_eq!(both.len, 8);
    }

    #[test]
    fn on_the_speaker_a_stopped_pipe_stays_hollow_and_in_its_key() {
        let p = palette();
        // A under the Garden's C, third open: odd partials only; what the floor took goes to the
        // fifth partial, and nothing above it rises.
        let open = Open {
            third: true,
            seventh: true,
        };
        let plain = held(&p.tone.stopped, Pipe::Stopped, 220.0, &p.floor, false, open);
        let h = held(&p.tone.stopped, Pipe::Stopped, 220.0, &p.floor, true, open);
        assert!(h.energy() <= plain.energy());
        assert_eq!(&h.mult[..h.len], &[1.0, 3.0, 5.0, 7.0, 9.0]);
        assert!(h.gain[2] > plain.gain[2]);
        assert_eq!(&h.gain[3..h.len], &plain.gain[3..plain.len]);
        // With the third closed it goes to the third partial instead.
        let closed = held(
            &p.tone.stopped,
            Pipe::Stopped,
            220.0,
            &p.floor,
            true,
            Open::default(),
        );
        assert_eq!(&closed.mult[..closed.len], &[1.0, 3.0, 9.0]);
        let plain_closed = held(
            &p.tone.stopped,
            Pipe::Stopped,
            220.0,
            &p.floor,
            false,
            Open::default(),
        );
        assert!(closed.gain[1] > plain_closed.gain[1]);
    }

    #[test]
    fn on_the_speaker_a_pipe_too_low_sounds_two_octaves_up_whole_and_softer() {
        let p = palette();
        let open = Open {
            third: true,
            seventh: true,
        };
        let hz = 261.63 / 4.0;
        let lifted = held(&p.tone.stopped, Pipe::Stopped, hz, &p.floor, true, open);
        assert_eq!(&lifted.mult[..lifted.len], &[4.0, 12.0, 20.0, 28.0, 36.0]);
        let plain = held(&p.tone.stopped, Pipe::Stopped, hz, &p.floor, false, open);
        for k in 0..plain.len {
            assert!(lifted.gain[k] <= plain.gain[k]);
        }
    }

    #[test]
    fn folding_puts_every_note_in_its_window_exactly() {
        let day = Note::C;
        let window = Note::of(3, 2);
        // Every note of a wide box of the lattice lands in [3/2, 3), and stays its own cell.
        for fifths in -8i8..=8 {
            for thirds in -3i8..=3 {
                for octaves in -4i8..=4 {
                    let n = Note {
                        fifths,
                        thirds,
                        sevenths: 0,
                        octaves,
                    };
                    let f = fold(n, day, window).unwrap();
                    let r = f.ratio();
                    assert!((1.5..3.0).contains(&r), "{n:?} folded to {r}");
                    assert_eq!((f.fifths, f.thirds, f.sevenths), (fifths, thirds, 0));
                }
            }
        }
        // Over another day the window moves with it: G's window starts at D5.
        let g = Note::FIFTH;
        let d5 = fold(Note::of(9, 8), g, window).unwrap();
        assert_eq!(d5, Note::of(9, 4));
        // The ground: C3 to B3 under C4.
        assert_eq!(fold(Note::C, day, Note::of(1, 2)).unwrap(), Note::of(1, 2));
        assert_eq!(
            fold(Note::of(15, 8), day, Note::of(1, 2)).unwrap(),
            Note::of(15, 16)
        );
    }
}
