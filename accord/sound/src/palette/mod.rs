//! The palette: every sound's numbers, read from `content/sound/palette.toml` through
//! [`accord_world::Content`], so that the values Morgan set by hand on the bench apply.
//!
//! The file's form is mirrored here by plain structs that refuse any key they do not know, so that
//! a misspelt key is an error and never a sound quietly left at nothing. It is then made into the
//! [`Palette`] the sound thread reads: nothing the sound thread reads is a list that grows, so a
//! palette can be swapped in on the sound thread and handed back to the main thread whole. The rooms
//! by name ride along for the main thread, which picks one ([`Palette::in_room`]).

use accord_world::{Content, Event, Family, What};
use sonido_theory::{Chord, Note};

use crate::message::{Call, Droplet, Held, STREAMS, Stream};

mod band;
mod build;
mod file;
mod shape;
#[cfg(test)]
pub(crate) mod tests;

pub use band::{BAND_FILE, BandShape, PARTS, PartShape};
use build::*;
use file::*;
pub(crate) use shape::*;

/// The palette's file, under `content/`.
pub const FILE: &str = "sound/palette.toml";

/// The most partials an instrument or a held tone has, counting what the speaker's floor adds.
pub const MOST_PARTIALS: usize = 16;
/// The most voices the call strikes round in turn.
pub const MOST_CALL_VOICES: usize = 16;
/// The most voices the chord held under has.
pub const MOST_CHORD_VOICES: usize = 8;
/// The most held tones.
pub const MOST_TONES: usize = 16;
/// The most resonances in a vowel: one group of Sonido's modal bank.
pub const MOST_FORMANTS: usize = 4;
/// The most combs and allpasses on each side of a room of combs.
pub const MOST_COMBS: usize = 8;
/// See [`MOST_COMBS`].
pub const MOST_PASSES: usize = 4;

// ---------------------------------------------------------------------------------------------
// The palette, made ready

/// What of Hum's voice is open: which partials sound, and whether the chord has its third.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Open {
    /// The third is found: partials marked `opens = 5` sound, and the chord takes its third.
    pub third: bool,
    /// The seventh is found: partials marked `opens = 7` sound.
    pub seventh: bool,
}

impl Open {
    /// Open wherever either is.
    #[must_use]
    pub fn or(self, other: Open) -> Open {
        Open {
            third: self.third || other.third,
            seventh: self.seventh || other.seventh,
        }
    }
}

/// The world's strengths, Gameguy's, carried: what an event's gain is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strengths {
    /// Hum's own sounds at full strength.
    pub voice: f32,
    /// A thing rung at full strength.
    pub answer: f32,
    /// Hum's held hum, as a part of `voice`.
    pub hum: f32,
    /// The second sung voice along with the first, as a part of `voice`.
    pub second_along: f32,
    /// The call, as a part of `voice`.
    pub call: f32,
}

/// The shell's own cues: every cue has a sound and a light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// Moving in a menu.
    Move,
    /// Confirming (A).
    Confirm,
    /// Going back (B).
    Back,
    /// A value nudged up on the bench.
    Up,
    /// A value nudged down on the bench.
    Down,
}

/// Every sound's numbers, made ready for the sound thread. Read one with
/// [`Palette::from_content`], hand it to [`crate::engine`], and send each new one with
/// [`crate::Message::Palette`]. Its helpers make the messages and events of the shell's sounds with
/// the palette's own strengths.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub(crate) c4_hz: f32,
    pub(crate) minor: bool,
    pub(crate) open: Open,
    pub(crate) levels: Strengths,
    pub(crate) floor: Floor,
    pub(crate) spread: f32,
    pub(crate) chord_spread: f32,
    pub(crate) limit: Limit,
    pub(crate) pocket: PocketShape,
    pub(crate) call: CallPatch,
    pub(crate) voice: VoiceShape,
    pub(crate) chord: ChordShape,
    pub(crate) tone: ToneShape,
    /// In the order of [`Family`].
    pub(crate) families: [Instrument; 9],
    pub(crate) drop: DropPatch,
    pub(crate) room: RoomShape,
    /// Every room by its name, a room not built yet already made its stand-in: for the main thread.
    pub(crate) rooms: Vec<(String, RoomShape)>,
    /// In the order of [`Cue`].
    pub(crate) shell: [CuePatch; 5],
    /// The band's parts (`sound/band.toml`).
    pub(crate) band: BandShape,
    /// Their names, in their order: for the main thread.
    pub(crate) band_names: Vec<String>,
}

/// A family's place in [`Palette::families`].
pub(crate) fn family_index(family: Family) -> usize {
    match family {
        Family::Bell => 0,
        Family::String => 1,
        Family::OpenPipe => 2,
        Family::StoppedPipe => 3,
        Family::Bar => 4,
        Family::Skin => 5,
        Family::Fork => 6,
        Family::ForkOctave => 7,
        Family::Tone => 8,
    }
}

impl Palette {
    /// Reads `content/sound/palette.toml`, with the values set by hand applied. An error names the
    /// key that is wrong.
    pub fn from_content(content: &Content) -> Result<Palette, String> {
        let f: File = content.file(FILE)?;
        let mut p = Palette::from_file(&f).map_err(|e| format!("{FILE}: {e}"))?;
        (p.band, p.band_names) = BandShape::from_content(content)?;
        Ok(p)
    }

    fn from_file(f: &File) -> Result<Palette, String> {
        let levels = Strengths {
            voice: not_negative(f.levels.voice, "levels.voice")?,
            answer: not_negative(f.levels.answer, "levels.answer")?,
            hum: not_negative(f.levels.hum, "levels.hum")?,
            second_along: not_negative(f.levels.second_along, "levels.second_along")?,
            call: not_negative(f.levels.call, "levels.call")?,
        };
        let floor = Floor {
            floor_hz: positive(f.speaker.floor_hz, "speaker.floor_hz")?,
            to_octave: not_negative(f.speaker.to_octave, "speaker.to_octave")?,
            to_twelfth: not_negative(f.speaker.to_twelfth, "speaker.to_twelfth")?,
            cut_hz: positive(f.speaker.cut_hz, "speaker.cut_hz")?,
            pipe_lift: positive(f.speaker.pipe_lift, "speaker.pipe_lift")?,
            pipe_lift_gain: not_negative(f.speaker.pipe_lift_gain, "speaker.pipe_lift_gain")?,
        };
        let pocket = PocketShape {
            cutoff_hz: positive(f.pocket.cutoff_hz, "pocket.cutoff_hz")?,
            resonance: positive(f.pocket.resonance, "pocket.resonance")?,
            beat_warmth: number(f.pocket.beat_warmth, "pocket.beat_warmth")?.clamp(0.0, 1.0),
            strike_bypass: number(f.pocket.strike_bypass, "pocket.strike_bypass")?.clamp(0.0, 1.0),
        };
        let limit = Limit {
            soft: match f.limit.kind {
                0 => true,
                1 => false,
                n => return Err(format!("limit.kind: {n} must be 0 or 1")),
            },
            knee: number(f.limit.knee, "limit.knee")?.clamp(0.05, 0.99),
            ceiling_db: number(f.limit.ceiling_db, "limit.ceiling_db")?.min(0.0),
            release_ms: positive(f.limit.release_ms, "limit.release_ms")?,
        };
        let call = CallPatch {
            instrument: Instrument {
                exciter: Exciter::Mallet(number(f.call.hardness, "call.hardness")?.clamp(0.0, 1.0)),
                level: not_negative(f.call.level, "call.level")?,
                tilt: not_negative(f.call.tilt, "call.tilt")?,
                ring: positive(f.call.ring, "call.ring")?,
                partials: partials(&f.call.partial, "call.partial")?,
            },
            fold: note(f.call.fold, "call.fold")?,
            voices: (f.call.voices as usize).clamp(1, MOST_CALL_VOICES),
        };
        let vowel_of = |n: u8, key: &str| -> Result<usize, String> {
            if n < 4 {
                Ok(n as usize)
            } else {
                Err(format!("{key}: {n} must be 0 mm, 1 oh, 2 ah or 3 oo"))
            }
        };
        let voice = VoiceShape {
            ease: number(f.voice.ease, "voice.ease")?.clamp(0.0, 1.0),
            breath: not_negative(f.voice.breath, "voice.breath")?,
            out: not_negative(f.voice.out, "voice.out")?,
            split: switch(f.voice.pulses, "voice.pulses")?,
            difference: number(f.voice.difference, "voice.difference")?,
            settle: number(f.voice.difference_settle, "voice.difference_settle")?.clamp(0.0, 1.0),
            vowels: [
                vowel(&f.voice.mm, "voice.mm")?,
                vowel(&f.voice.oh, "voice.oh")?,
                vowel(&f.voice.ah, "voice.ah")?,
                vowel(&f.voice.oo, "voice.oo")?,
            ],
            sings: [
                vowel_of(f.hum.vowel, "hum.vowel")?,
                vowel_of(f.second.vowel, "second.vowel")?,
                2,
                3,
            ],
            hum_note: note(f.hum.note, "hum.note")?,
            second_note: note(f.second.note, "second.note")?,
        };
        let c = &f.chord;
        let chord = ChordShape {
            close: match c.voicing {
                0 => true,
                1 => false,
                n => return Err(format!("chord.voicing: {n} must be 0 or 1")),
            },
            window: note(c.window, "chord.window")?,
            ground: note(c.ground, "chord.ground")?,
            gain: not_negative(c.gain, "chord.gain")?,
            root: not_negative(c.root, "chord.root")?,
            fifth: not_negative(c.fifth, "chord.fifth")?,
            third: not_negative(c.third, "chord.third")?,
            ground_gain: not_negative(c.ground_gain, "chord.ground_gain")?,
            saw: number(c.saw, "chord.saw")?,
            triangle: number(c.triangle, "chord.triangle")?,
            track: positive(c.track, "chord.track")?,
            bloom: not_negative(c.bloom, "chord.bloom")?,
            bloom_ms: positive(c.bloom_ms, "chord.bloom_ms")?,
            cutoff_floor_hz: positive(c.cutoff_floor_hz, "chord.cutoff_floor_hz")?,
            resonance: positive(c.resonance, "chord.resonance")?,
            attack_ms: positive(c.attack_ms, "chord.attack_ms")?,
            decay_ms: positive(c.decay_ms, "chord.decay_ms")?,
            sustain: number(c.sustain, "chord.sustain")?.clamp(0.0, 1.0),
            release_ms: positive(c.release_ms, "chord.release_ms")?,
            ground_release_ms: positive(c.ground_release_ms, "chord.ground_release_ms")?,
            voices: (c.voices as usize).clamp(1, MOST_CHORD_VOICES),
        };
        let tone = ToneShape {
            slots: (f.tone.slots as usize).clamp(1, MOST_TONES),
            ease: number(f.tone.ease, "tone.ease")?.clamp(0.0, 1.0),
            plain: partials(&f.tone.plain, "tone.plain")?,
            stopped: partials(&f.tone.stopped, "tone.stopped")?,
            open: partials(&f.tone.open, "tone.open")?,
        };
        let fam = &f.family;
        let families = [
            family(&fam.bell, "family.bell")?,
            family(&fam.string, "family.string")?,
            family(&fam.open_pipe, "family.open_pipe")?,
            family(&fam.stopped_pipe, "family.stopped_pipe")?,
            family(&fam.bar, "family.bar")?,
            family(&fam.skin, "family.skin")?,
            family(&fam.fork, "family.fork")?,
            family(&fam.fork_octave, "family.fork_octave")?,
            family(&fam.tone, "family.tone")?,
        ];
        let d = &f.drop;
        let drop_partials = partials(&d.partial, "drop.partial")?;
        if drop_partials.iter().any(|p| p.ring <= 0.0) {
            return Err("drop.partial: every partial of the drop needs its own ring".into());
        }
        let drop = DropPatch {
            instrument: Instrument {
                exciter: Exciter::Mallet(number(d.hardness, "drop.hardness")?.clamp(0.0, 1.0)),
                level: not_negative(d.level, "drop.level")?,
                tilt: 0.0,
                ring: 1.0,
                partials: drop_partials,
            },
            note: note(d.note, "drop.note")?,
            one: note(d.one, "drop.one")?,
            gain: not_negative(d.gain, "drop.gain")?,
            one_gain: not_negative(d.one_gain, "drop.one_gain")?,
            rise_from: positive(d.rise_from, "drop.rise_from")?,
            rise_ms: not_negative(d.rise_ms, "drop.rise_ms")?,
        };
        // Every room is checked, not only the one in use, so that a mistake waits for no one; a
        // room not built yet (the habitat) is made the room it names to play instead
        let mut built = Vec::with_capacity(f.room.named.len());
        for (name, r) in &f.room.named {
            built.push((name.clone(), room(r, &format!("room.{name}"))?));
        }
        let mut rooms = Vec::with_capacity(built.len());
        for (name, shape) in &built {
            let r = &f.room.named[name];
            let shape = if shape.kind == RoomKind::Habitat {
                let instead = r.instead.as_deref().ok_or_else(|| {
                    format!("room.{name}: the habitat is not built yet: name a room `instead`")
                })?;
                built
                    .iter()
                    .find(|(n, s)| n == instead && s.kind != RoomKind::Habitat)
                    .map(|(_, s)| *s)
                    .ok_or_else(|| format!("room.{name}.instead: no built room {instead}"))?
            } else {
                *shape
            };
            rooms.push((name.clone(), shape));
        }
        let room = rooms
            .iter()
            .find(|(n, _)| *n == f.room.start)
            .map(|(_, s)| *s)
            .ok_or_else(|| format!("room.start: no room {}", f.room.start))?;
        let s = &f.shell;
        let shell = [
            cue(&s.moving, "shell.move")?,
            cue(&s.confirm, "shell.confirm")?,
            cue(&s.back, "shell.back")?,
            cue(&s.up, "shell.up")?,
            cue(&s.down, "shell.down")?,
        ];
        Ok(Palette {
            c4_hz: positive(f.tuning.c4_hz, "tuning.c4_hz")?,
            minor: switch(f.tuning.minor, "tuning.minor")?,
            open: Open {
                third: switch(f.open.third, "open.third")?,
                seventh: switch(f.open.seventh, "open.seventh")?,
            },
            levels,
            floor,
            spread: number(f.headphones.spread, "headphones.spread")?.clamp(0.0, 1.0),
            chord_spread: number(f.headphones.chord_spread, "headphones.chord_spread")?
                .clamp(0.0, 1.0),
            limit,
            pocket,
            call,
            voice,
            chord,
            tone,
            families,
            drop,
            room,
            rooms,
            shell,
            band: BandShape::default(),
            band_names: Vec::new(),
        })
    }

    /// The world's strengths, Gameguy's, carried.
    #[must_use]
    pub fn strengths(&self) -> Strengths {
        self.levels
    }

    /// The same palette in the room named `name`, if it has one.
    #[must_use]
    pub fn in_room(&self, name: &str) -> Option<Palette> {
        let r = self.rooms.iter().find(|(n, _)| n == name)?.1;
        let mut p = self.clone();
        p.room = r;
        Some(p)
    }

    /// The band's part of this name, as a [`crate::BandNote`] counts it.
    #[must_use]
    pub fn band_part(&self, name: &str) -> Option<u8> {
        self.band_names
            .iter()
            .position(|n| n == name)
            .and_then(|k| u8::try_from(k).ok())
    }

    /// Gives a part of the band another of Sonido's patches: what the bench does, and the tests.
    pub fn set_band_patch(&mut self, part: usize, patch: usize) {
        if let Some(p) = self.band.parts.get_mut(part) {
            p.patch = patch;
        }
    }

    /// The hertz of C, which every note is counted from.
    #[must_use]
    pub fn c4_hz(&self) -> f32 {
        self.c4_hz
    }

    /// Hum's call (R1) at full strength, struck on `root` moved into the call's window over `day`.
    #[must_use]
    pub fn call(&self, at: u64, root: Note, day: Note, source: u32) -> Call {
        Call {
            at,
            root,
            day,
            gain: self.levels.voice * self.levels.call,
            source,
        }
    }

    /// The chord held under everything (L1, L2), as it is now: `None` lets it go.
    #[must_use]
    pub fn chord(&self, at: u64, chord: Option<Chord>, day: Note, source: u32) -> Held {
        Held {
            at,
            chord,
            day,
            gain: 1.0,
            source,
        }
    }

    /// Hum's hum (R2): begun on the day's note at its held level, or let go.
    #[must_use]
    pub fn hum(&self, at: u64, on: bool, day: Note, source: u32) -> Event {
        let note = day.checked_up(self.voice.hum_note).unwrap_or(day);
        let gain = if on {
            self.levels.voice * self.levels.hum
        } else {
            0.0
        };
        sung(at, on, 0, note, gain, source)
    }

    /// The second sung voice, singing along over the first (its `note` over the day's), or
    /// letting go.
    #[must_use]
    pub fn second(&self, at: u64, on: bool, day: Note, source: u32) -> Event {
        let note = day.checked_up(self.voice.second_note).unwrap_or(day);
        let gain = if on {
            self.levels.voice * self.levels.second_along
        } else {
            0.0
        };
        sung(at, on, 1, note, gain, source)
    }

    /// One of the shell's cues, as an event on the shell's stream.
    #[must_use]
    pub fn cue(&self, cue: Cue, at: u64, day: Note, source: u32) -> Event {
        let patch = self.shell[cue as usize];
        Event {
            at,
            what: What::Strike,
            family: patch.family,
            voice: Stream::Shell as u8,
            source,
            note: day.checked_up(patch.ratio).unwrap_or(day),
            gain: patch.gain,
            ring: patch.ring,
            dull: 0.0,
        }
    }

    /// A drop landing on the day's pulse; `one` for the one of a bar.
    #[must_use]
    pub fn droplet(&self, at: u64, one: bool, day: Note, source: u32) -> Droplet {
        Droplet {
            at,
            one,
            day,
            gain: if one {
                self.drop.one_gain
            } else {
                self.drop.gain
            },
            source,
        }
    }
}

fn sung(at: u64, on: bool, voice: u8, note: Note, gain: f32, source: u32) -> Event {
    Event {
        at,
        what: if on { What::VoiceOn } else { What::VoiceOff },
        family: Family::Tone,
        voice,
        source,
        note,
        gain,
        ring: 0.0,
        dull: 0.0,
    }
}
