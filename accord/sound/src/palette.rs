//! The palette: every sound's numbers, read from `content/sound/palette.toml` through
//! [`accord_world::Content`], so that the values Morgan set by hand on the bench apply.
//!
//! The file's form is mirrored here by plain structs that refuse any key they do not know, so that
//! a misspelt key is an error and never a sound quietly left at nothing. It is then made into the
//! fixed-size [`Palette`] the sound thread reads: nothing in it is a list that grows, so a palette
//! can be swapped in on the sound thread and handed back to the main thread whole.

use accord_world::{Content, Event, Family, What};
use serde::Deserialize;
use sonido_theory::{Chord, Note};

use crate::message::{Call, Droplet, Held, STREAMS, Stream};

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
// The file, as it is written

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    tuning: TuningFile,
    open: OpenFile,
    levels: LevelsFile,
    speaker: SpeakerFile,
    headphones: HeadphonesFile,
    limit: LimitFile,
    call: CallFile,
    hum: SingerFile,
    drip: SingerFile,
    voice: VoiceFile,
    chord: ChordFile,
    tone: ToneFile,
    family: FamiliesFile,
    drop: DropFile,
    room: RoomsFile,
    shell: ShellFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TuningFile {
    c4_hz: f64,
    minor: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenFile {
    third: u8,
    seventh: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LevelsFile {
    voice: f64,
    answer: f64,
    hum: f64,
    drip_along: f64,
    call: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpeakerFile {
    floor_hz: f64,
    to_octave: f64,
    to_twelfth: f64,
    cut_hz: f64,
    pipe_lift: f64,
    pipe_lift_gain: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeadphonesFile {
    spread: f64,
    chord_spread: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitFile {
    kind: u8,
    knee: f64,
    ceiling_db: f64,
    release_ms: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialFile {
    ratio: Option<[u32; 2]>,
    mult: Option<f64>,
    gain: f64,
    opens: Option<u8>,
    minor: Option<[u32; 2]>,
    ring: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CallFile {
    fold: [u32; 2],
    level: f64,
    hardness: f64,
    ring: f64,
    tilt: f64,
    voices: u32,
    partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SingerFile {
    vowel: u8,
    note: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FormantFile {
    hz: f64,
    width: f64,
    level: f64,
    speaker: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VoiceFile {
    ease: f64,
    breath: f64,
    out: f64,
    pulses: u8,
    difference: f64,
    difference_settle: f64,
    mm: Vec<FormantFile>,
    oh: Vec<FormantFile>,
    ah: Vec<FormantFile>,
    oo: Vec<FormantFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChordFile {
    voicing: u8,
    window: [u32; 2],
    ground: [u32; 2],
    gain: f64,
    root: f64,
    fifth: f64,
    third: f64,
    ground_gain: f64,
    saw: f64,
    triangle: f64,
    track: f64,
    bloom: f64,
    bloom_ms: f64,
    cutoff_floor_hz: f64,
    resonance: f64,
    attack_ms: f64,
    decay_ms: f64,
    sustain: f64,
    release_ms: f64,
    ground_release_ms: f64,
    voices: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToneFile {
    slots: u32,
    ease: f64,
    plain: Vec<PartialFile>,
    stopped: Vec<PartialFile>,
    open: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FamilyFile {
    exciter: u8,
    hardness: Option<f64>,
    burst: Option<u32>,
    breath: Option<u32>,
    level: f64,
    tilt: f64,
    ring: f64,
    partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FamiliesFile {
    bell: FamilyFile,
    string: FamilyFile,
    open_pipe: FamilyFile,
    stopped_pipe: FamilyFile,
    bar: FamilyFile,
    skin: FamilyFile,
    fork: FamilyFile,
    fork_octave: FamilyFile,
    tone: FamilyFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DropFile {
    note: [u32; 2],
    one: [u32; 2],
    gain: f64,
    one_gain: f64,
    level: f64,
    hardness: f64,
    rise_from: f64,
    rise_ms: f64,
    partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomFile {
    kind: u8,
    combs: Option<Vec<u32>>,
    comb_spread: Option<u32>,
    size: f64,
    feedback: Option<f64>,
    damping: f64,
    passes: Option<Vec<u32>>,
    pass_spread: Option<u32>,
    pass_feedback: Option<f64>,
    decay: Option<f64>,
    predelay_ms: Option<f64>,
    width: Option<f64>,
    colour: Option<f64>,
    mode: Option<u8>,
    mode_warm: Option<u8>,
    centre: Option<[u32; 2]>,
    #[serde(rename = "return")]
    wet: f64,
    send_call: f64,
    send_hum: f64,
    send_chord: f64,
    send_answer: f64,
    send_beat: f64,
    send_drop: f64,
    send_tone: f64,
    send_shell: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomsFile {
    which: u8,
    shell: RoomFile,
    garden: RoomFile,
    garden_light: RoomFile,
    cave: RoomFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CueFile {
    family: u8,
    ratio: [u32; 2],
    gain: f64,
    ring: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShellFile {
    #[serde(rename = "move")]
    moving: CueFile,
    confirm: CueFile,
    back: CueFile,
    up: CueFile,
    down: CueFile,
}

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
    /// Drip humming along, as a part of `voice`.
    pub drip_along: f32,
    /// The call, as a part of `voice`.
    pub call: f32,
}

/// Which pitch a partial is: a ratio of 2, 3, 5 and 7 over the note, or a body's own mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pitch {
    Ratio(Note),
    Mult(f32),
}

/// One partial as the file gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Partial {
    pub pitch: Pitch,
    /// Its ratio in a minor place, if it changes there.
    pub minor: Option<Note>,
    pub gain: f32,
    /// 0 always; 5 once the third is found; 7 once the seventh is.
    pub opens: u8,
    /// Its own time to fall 60 dB, or 0 for the instrument's ring rule.
    pub ring: f32,
}

impl Partial {
    const NONE: Partial = Partial {
        pitch: Pitch::Mult(0.0),
        minor: None,
        gain: 0.0,
        opens: 0,
        ring: 0.0,
    };

    /// Its multiple of the note, as this place tunes it.
    pub fn mult(&self, minor: bool) -> f32 {
        let pitch = match (minor, self.minor, self.pitch) {
            (true, Some(m), _) => Pitch::Ratio(m),
            _ => self.pitch,
        };
        match pitch {
            Pitch::Ratio(n) => n.ratio() as f32,
            Pitch::Mult(m) => m,
        }
    }

    /// Whether it sounds, by what is open.
    pub fn sounds(&self, open: Open) -> bool {
        match self.opens {
            5 => open.third,
            7 => open.seventh,
            _ => true,
        }
    }
}

/// A fixed list of partials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Partials {
    pub list: [Partial; MOST_PARTIALS],
    pub len: usize,
}

impl Partials {
    pub fn iter(&self) -> impl Iterator<Item = &Partial> {
        self.list[..self.len].iter()
    }
}

/// What strikes a bank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Exciter {
    /// Sonido's mallet, with its hardness.
    Mallet(f32),
    /// Noise fading to nothing over so many samples.
    Burst(u32),
    /// Noise under a raised cosine so many samples long.
    Breath(u32),
}

/// A struck instrument: what strikes it, how hard, how its partials ring, and the partials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Instrument {
    pub exciter: Exciter,
    /// The strike per unit of event gain.
    pub level: f32,
    pub tilt: f32,
    /// The ring when an event gives none.
    pub ring: f32,
    pub partials: Partials,
}

/// The call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CallPatch {
    pub instrument: Instrument,
    /// The bottom of its window over the day's note.
    pub fold: Note,
    pub voices: usize,
}

/// The drop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropPatch {
    pub instrument: Instrument,
    pub note: Note,
    pub one: Note,
    pub gain: f32,
    pub one_gain: f32,
    pub rise_from: f32,
    pub rise_ms: f32,
}

/// One resonance of a vowel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Formant {
    pub hz: f32,
    pub width: f32,
    pub level: f32,
    pub speaker: f32,
}

/// A vowel: its resonances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vowel {
    pub formants: [Formant; MOST_FORMANTS],
    pub len: usize,
}

/// The sung voices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceShape {
    pub ease: f32,
    pub breath: f32,
    pub out: f32,
    /// Each pulse shared between two samples.
    pub split: bool,
    pub difference: f32,
    pub settle: f32,
    /// mm, oh, ah and oo.
    pub vowels: [Vowel; 4],
    /// The vowel each of the four voices sings.
    pub sings: [usize; 4],
    pub hum_note: Note,
    pub drip_note: Note,
}

/// The chord held under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChordShape {
    /// Close in the window over a ground; or else the root's own overtones.
    pub close: bool,
    pub window: Note,
    pub ground: Note,
    pub gain: f32,
    pub root: f32,
    pub fifth: f32,
    pub third: f32,
    pub ground_gain: f32,
    pub saw: f32,
    pub triangle: f32,
    pub track: f32,
    pub bloom: f32,
    pub bloom_ms: f32,
    pub cutoff_floor_hz: f32,
    pub resonance: f32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sustain: f32,
    pub release_ms: f32,
    pub ground_release_ms: f32,
    pub voices: usize,
}

/// The held tones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToneShape {
    pub slots: usize,
    pub ease: f32,
    pub plain: Partials,
    pub stopped: Partials,
    pub open: Partials,
}

/// The speaker's floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Floor {
    pub floor_hz: f32,
    pub to_octave: f32,
    pub to_twelfth: f32,
    pub cut_hz: f32,
    pub pipe_lift: f32,
    pub pipe_lift_gain: f32,
}

/// The limit at the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limit {
    /// Gameguy's soft knee; or else Sonido's true-peak limiter.
    pub soft: bool,
    pub knee: f32,
    pub ceiling_db: f32,
    pub release_ms: f32,
}

/// How a room is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoomKind {
    /// Damped combs into allpasses, Sonido's.
    Combs,
    /// Sonido's harmonic habitat.
    Habitat,
}

/// A room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoomShape {
    pub kind: RoomKind,
    pub combs: [u32; MOST_COMBS],
    pub n_combs: usize,
    pub comb_spread: u32,
    pub size: f32,
    pub feedback: f32,
    pub damping: f32,
    pub passes: [u32; MOST_PASSES],
    pub n_passes: usize,
    pub pass_spread: u32,
    pub pass_feedback: f32,
    pub decay: f32,
    pub predelay_ms: f32,
    pub width: f32,
    /// The habitat's six resonances on the output, 0 to 1.
    pub colour: f32,
    pub mode: u8,
    pub mode_warm: u8,
    pub centre: Note,
    pub wet: f32,
    /// By [`Stream`] number.
    pub sends: [f32; STREAMS],
}

/// How a room is built: when this changes, a new room has to be made, off the sound thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RoomFrame {
    pub kind: RoomKind,
    /// The left combs' lengths in samples; the right's are `spread` longer.
    pub combs: [usize; MOST_COMBS],
    pub n_combs: usize,
    pub comb_spread: usize,
    pub passes: [usize; MOST_PASSES],
    pub n_passes: usize,
    pub pass_spread: usize,
}

impl RoomShape {
    /// How it is built.
    pub fn frame(&self) -> RoomFrame {
        let mut frame = RoomFrame {
            kind: self.kind,
            combs: [0; MOST_COMBS],
            n_combs: 0,
            comb_spread: 0,
            passes: [0; MOST_PASSES],
            n_passes: 0,
            pass_spread: 0,
        };
        if self.kind == RoomKind::Combs {
            frame.n_combs = self.n_combs;
            for k in 0..self.n_combs {
                frame.combs[k] = ((self.combs[k] as f32 * self.size) as usize).max(1);
            }
            frame.comb_spread = self.comb_spread as usize;
            frame.n_passes = self.n_passes;
            frame.passes[..self.n_passes].copy_from_slice(&self.passes_samples()[..self.n_passes]);
            frame.pass_spread = self.pass_spread as usize;
        }
        frame
    }

    fn passes_samples(&self) -> [usize; MOST_PASSES] {
        let mut out = [0; MOST_PASSES];
        for (o, &p) in out.iter_mut().zip(&self.passes).take(self.n_passes) {
            *o = (p as usize).max(1);
        }
        out
    }
}

/// One of the shell's cues, as the palette makes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CuePatch {
    pub family: Family,
    pub ratio: Note,
    pub gain: f32,
    pub ring: f32,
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
    pub(crate) call: CallPatch,
    pub(crate) voice: VoiceShape,
    pub(crate) chord: ChordShape,
    pub(crate) tone: ToneShape,
    /// In the order of [`Family`].
    pub(crate) families: [Instrument; 9],
    pub(crate) drop: DropPatch,
    pub(crate) room: RoomShape,
    pub(crate) rooms: [RoomShape; 4],
    /// In the order of [`Cue`].
    pub(crate) shell: [CuePatch; 5],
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

fn family_of(number: u8, key: &str) -> Result<Family, String> {
    Ok(match number {
        0 => Family::Bell,
        1 => Family::String,
        2 => Family::OpenPipe,
        3 => Family::StoppedPipe,
        4 => Family::Bar,
        5 => Family::Skin,
        6 => Family::Fork,
        7 => Family::ForkOctave,
        8 => Family::Tone,
        _ => {
            return Err(format!(
                "{key}: no family numbered {number} (bell 0 to tone 8)"
            ));
        }
    })
}

fn note(ratio: [u32; 2], key: &str) -> Result<Note, String> {
    Note::from_ratio(ratio[0], ratio[1]).ok_or_else(|| {
        format!(
            "{key}: {}/{} is not a ratio of 2, 3, 5 and 7",
            ratio[0], ratio[1]
        )
    })
}

fn number(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} is not a number"))
    }
}

fn positive(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() && value > 0.0 {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} must be more than 0"))
    }
}

fn not_negative(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() && value >= 0.0 {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} must not be under 0"))
    }
}

fn switch(value: u8, key: &str) -> Result<bool, String> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(format!("{key}: {value} must be 0 or 1")),
    }
}

fn partials(list: &[PartialFile], key: &str) -> Result<Partials, String> {
    if list.is_empty() {
        return Err(format!("{key}: no partials"));
    }
    if list.len() > MOST_PARTIALS {
        return Err(format!(
            "{key}: {} partials, and {MOST_PARTIALS} at most",
            list.len()
        ));
    }
    let mut out = Partials {
        list: [Partial::NONE; MOST_PARTIALS],
        len: list.len(),
    };
    for (i, p) in list.iter().enumerate() {
        let here = format!("{key}.{i}");
        let pitch = match (p.ratio, p.mult) {
            (Some(r), None) => Pitch::Ratio(note(r, &format!("{here}.ratio"))?),
            (None, Some(m)) => Pitch::Mult(positive(m, &format!("{here}.mult"))?),
            _ => return Err(format!("{here}: give a ratio or a mult, one of them")),
        };
        let minor = match (p.minor, pitch) {
            (None, _) => None,
            (Some(r), Pitch::Ratio(_)) => Some(note(r, &format!("{here}.minor"))?),
            (Some(_), Pitch::Mult(_)) => return Err(format!("{here}: a mult has no minor")),
        };
        let opens = p.opens.unwrap_or(0);
        if !matches!(opens, 0 | 5 | 7) {
            return Err(format!(
                "{here}.opens: {opens} must be 5 (the third) or 7 (the seventh)"
            ));
        }
        let ring = match p.ring {
            Some(r) => positive(r, &format!("{here}.ring"))?,
            None => 0.0,
        };
        out.list[i] = Partial {
            pitch,
            minor,
            gain: not_negative(p.gain, &format!("{here}.gain"))?,
            opens,
            ring,
        };
    }
    Ok(out)
}

fn vowel(list: &[FormantFile], key: &str) -> Result<Vowel, String> {
    if list.is_empty() || list.len() > MOST_FORMANTS {
        return Err(format!(
            "{key}: 1 to {MOST_FORMANTS} resonances, not {}",
            list.len()
        ));
    }
    let none = Formant {
        hz: 0.0,
        width: 0.0,
        level: 0.0,
        speaker: 0.0,
    };
    let mut out = Vowel {
        formants: [none; MOST_FORMANTS],
        len: list.len(),
    };
    for (i, f) in list.iter().enumerate() {
        let here = format!("{key}.{i}");
        out.formants[i] = Formant {
            hz: positive(f.hz, &format!("{here}.hz"))?,
            width: positive(f.width, &format!("{here}.width"))?,
            level: not_negative(f.level, &format!("{here}.level"))?,
            speaker: not_negative(f.speaker, &format!("{here}.speaker"))?,
        };
    }
    Ok(out)
}

fn family(f: &FamilyFile, key: &str) -> Result<Instrument, String> {
    let exciter = match f.exciter {
        0 => Exciter::Mallet(
            f.hardness
                .ok_or_else(|| format!("{key}: a mallet (exciter 0) needs a hardness"))?
                .clamp(0.0, 1.0) as f32,
        ),
        1 => Exciter::Burst(
            f.burst
                .ok_or_else(|| format!("{key}: a burst (exciter 1) needs `burst`"))?
                .max(1),
        ),
        2 => Exciter::Breath(
            f.breath
                .ok_or_else(|| format!("{key}: a breath (exciter 2) needs `breath`"))?
                .max(2),
        ),
        n => return Err(format!("{key}.exciter: {n} must be 0, 1 or 2")),
    };
    Ok(Instrument {
        exciter,
        level: not_negative(f.level, &format!("{key}.level"))?,
        tilt: not_negative(f.tilt, &format!("{key}.tilt"))?,
        ring: positive(f.ring, &format!("{key}.ring"))?,
        partials: partials(&f.partial, &format!("{key}.partial"))?,
    })
}

fn room(r: &RoomFile, key: &str) -> Result<RoomShape, String> {
    let kind = match r.kind {
        0 => RoomKind::Combs,
        1 => RoomKind::Habitat,
        n => {
            return Err(format!(
                "{key}.kind: {n} must be 0 (combs) or 1 (the habitat)"
            ));
        }
    };
    let mut combs = [0u32; MOST_COMBS];
    let mut passes = [0u32; MOST_PASSES];
    let (mut n_combs, mut n_passes) = (0, 0);
    let mut feedback = 0.0;
    let mut pass_feedback = 0.0;
    let (mut decay, mut predelay_ms, mut width) = (0.0, 0.0, 100.0);
    match kind {
        RoomKind::Combs => {
            let list = r
                .combs
                .as_ref()
                .ok_or_else(|| format!("{key}: combs are needed"))?;
            if list.is_empty() || list.len() > MOST_COMBS {
                return Err(format!("{key}.combs: 1 to {MOST_COMBS} of them"));
            }
            n_combs = list.len();
            for (k, &c) in list.iter().enumerate() {
                combs[k] = c.max(1);
            }
            let list = r
                .passes
                .as_ref()
                .ok_or_else(|| format!("{key}: passes are needed"))?;
            if list.len() > MOST_PASSES {
                return Err(format!("{key}.passes: {MOST_PASSES} at most"));
            }
            n_passes = list.len();
            for (k, &p) in list.iter().enumerate() {
                passes[k] = p.max(1);
            }
            feedback = number(
                r.feedback
                    .ok_or_else(|| format!("{key}: feedback is needed"))?,
                &format!("{key}.feedback"),
            )?
            .clamp(0.0, 0.99);
            pass_feedback = number(
                r.pass_feedback
                    .ok_or_else(|| format!("{key}: pass_feedback is needed"))?,
                &format!("{key}.pass_feedback"),
            )?
            .clamp(-0.99, 0.99);
        }
        RoomKind::Habitat => {
            decay = number(
                r.decay.ok_or_else(|| format!("{key}: decay is needed"))?,
                &format!("{key}.decay"),
            )?
            .clamp(0.0, 100.0);
            predelay_ms = number(r.predelay_ms.unwrap_or(0.0), &format!("{key}.predelay_ms"))?
                .clamp(0.0, 100.0);
            width = number(r.width.unwrap_or(100.0), &format!("{key}.width"))?.clamp(0.0, 100.0);
        }
    }
    let mode = r.mode.unwrap_or(3);
    let mode_warm = r.mode_warm.unwrap_or(1);
    if mode > 3 || mode_warm > 3 {
        return Err(format!(
            "{key}: a mode is 0 neutral, 1 major, 2 minor or 3 open fifth"
        ));
    }
    let sends = {
        let mut s = [0.0f32; STREAMS];
        for (stream, value, name) in [
            (Stream::Call, r.send_call, "send_call"),
            (Stream::Hum, r.send_hum, "send_hum"),
            (Stream::Chord, r.send_chord, "send_chord"),
            (Stream::Answer, r.send_answer, "send_answer"),
            (Stream::Beat, r.send_beat, "send_beat"),
            (Stream::Drop, r.send_drop, "send_drop"),
            (Stream::Tone, r.send_tone, "send_tone"),
            (Stream::Shell, r.send_shell, "send_shell"),
        ] {
            s[stream as usize] = not_negative(value, &format!("{key}.{name}"))?;
        }
        s
    };
    Ok(RoomShape {
        kind,
        combs,
        n_combs,
        comb_spread: r.comb_spread.unwrap_or(0),
        size: positive(r.size, &format!("{key}.size"))?,
        feedback,
        damping: not_negative(r.damping, &format!("{key}.damping"))?,
        passes,
        n_passes,
        pass_spread: r.pass_spread.unwrap_or(0),
        pass_feedback,
        decay,
        predelay_ms,
        width,
        colour: (not_negative(r.colour.unwrap_or(0.0), &format!("{key}.colour"))? * 0.01).min(1.0),
        mode,
        mode_warm,
        centre: note(r.centre.unwrap_or([1, 1]), &format!("{key}.centre"))?,
        wet: not_negative(r.wet, &format!("{key}.return"))?,
        sends,
    })
}

fn cue(c: &CueFile, key: &str) -> Result<CuePatch, String> {
    Ok(CuePatch {
        family: family_of(c.family, &format!("{key}.family"))?,
        ratio: note(c.ratio, &format!("{key}.ratio"))?,
        gain: not_negative(c.gain, &format!("{key}.gain"))?,
        ring: positive(c.ring, &format!("{key}.ring"))?,
    })
}

impl Palette {
    /// Reads `content/sound/palette.toml`, with the values set by hand applied. An error names the
    /// key that is wrong.
    pub fn from_content(content: &Content) -> Result<Palette, String> {
        let f: File = content.file(FILE)?;
        Palette::from_file(&f).map_err(|e| format!("{FILE}: {e}"))
    }

    fn from_file(f: &File) -> Result<Palette, String> {
        let levels = Strengths {
            voice: not_negative(f.levels.voice, "levels.voice")?,
            answer: not_negative(f.levels.answer, "levels.answer")?,
            hum: not_negative(f.levels.hum, "levels.hum")?,
            drip_along: not_negative(f.levels.drip_along, "levels.drip_along")?,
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
                vowel_of(f.drip.vowel, "drip.vowel")?,
                2,
                3,
            ],
            hum_note: note(f.hum.note, "hum.note")?,
            drip_note: note(f.drip.note, "drip.note")?,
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
        // Every room is checked, not only the one in use, so that a mistake waits for no one.
        let shell_room = room(&f.room.shell, "room.shell")?;
        let garden_room = room(&f.room.garden, "room.garden")?;
        let light_room = room(&f.room.garden_light, "room.garden_light")?;
        let cave_room = room(&f.room.cave, "room.cave")?;
        let rooms = [shell_room, garden_room, light_room, cave_room];
        let room = match f.room.which {
            0 => shell_room,
            1 => garden_room,
            2 => light_room,
            3 => cave_room,
            n => {
                return Err(format!(
                    "room.which: {n} must be 0 shell, 1 garden, 2 garden_light or 3 cave"
                ));
            }
        };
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
            call,
            voice,
            chord,
            tone,
            families,
            drop,
            room,
            rooms,
            shell,
        })
    }

    /// The world's strengths, Gameguy's, carried.
    #[must_use]
    pub fn strengths(&self) -> Strengths {
        self.levels
    }

    /// The same palette in another room: 0 the shell's, 1 the Garden's, 2 the lighter Garden, 3 the
    /// cave under the Garden.
    /// The Garden's own room, the harmonic habitat, is not built yet, so it falls back to the
    /// lighter Garden.
    #[must_use]
    pub fn in_room(&self, which: usize) -> Palette {
        let mut p = self.clone();
        let r = self.rooms[which.min(3)];
        p.room = if r.kind == RoomKind::Habitat {
            self.rooms[2]
        } else {
            r
        };
        p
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

    /// Drip humming along, on the fifth over Hum, or letting go.
    #[must_use]
    pub fn drip(&self, at: u64, on: bool, day: Note, source: u32) -> Event {
        let note = day.checked_up(self.voice.drip_note).unwrap_or(day);
        let gain = if on {
            self.levels.voice * self.levels.drip_along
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// The palette as the repository holds it, in a folder of its own so that nothing else in
    /// `content/` can stand in its way.
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "accord-sound-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sound")).unwrap();
        let ours = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content")
            .join(FILE);
        std::fs::copy(ours, dir.join(FILE)).unwrap();
        dir
    }

    pub(crate) fn palette() -> Palette {
        let dir = scratch("palette");
        Palette::from_content(&Content::load(&dir).unwrap()).unwrap()
    }

    #[test]
    fn the_palette_file_parses_and_every_family_has_an_instrument() {
        let p = palette();
        for (i, f) in p.families.iter().enumerate() {
            assert!(f.partials.len > 0, "family {i} has no partials");
            assert!(f.level > 0.0, "family {i} is silent");
            assert!(f.ring > 0.0);
            // The fundamental at full strength; a bell may have its hum note an octave under it first.
            assert!(
                f.partials.iter().any(|p| p.gain == 1.0),
                "family {i} has no partial at 1.0"
            );
        }
        // The nine, each with what strikes it, as the designer's palette has them.
        let exciters: Vec<Exciter> = p.families.iter().map(|f| f.exciter).collect();
        assert_eq!(
            exciters,
            [
                Exciter::Mallet(0.55),
                Exciter::Burst(96),
                Exciter::Breath(480),
                Exciter::Breath(480),
                Exciter::Mallet(0.6),
                Exciter::Burst(96),
                Exciter::Mallet(0.65),
                Exciter::Mallet(0.65),
                Exciter::Mallet(0.3),
            ]
        );
        assert_eq!(p.call.instrument.partials.len, 8);
        assert_eq!(p.call.voices, 6);
        assert_eq!(p.levels.voice * p.levels.hum, 0.35 * 0.34);
        assert_eq!(p.room.kind, RoomKind::Combs);
        assert_eq!(p.room.n_combs, 4);
        assert_eq!(p.voice.vowels[0].len, 4);
        assert_eq!(p.voice.sings, [0, 1, 2, 3]);
        assert_eq!(p.shell[Cue::Move as usize].family, Family::Tone);
        assert_eq!(p.shell[Cue::Confirm as usize].family, Family::ForkOctave);
        assert_eq!(p.shell[Cue::Back as usize].family, Family::Fork);
    }

    #[test]
    fn every_ratio_in_the_file_is_the_note_it_says() {
        let p = palette();
        // The bell's partials, every one a chord tone, and its third pure.
        let bell: Vec<f32> = p.families[0]
            .partials
            .iter()
            .map(|q| q.mult(false))
            .collect();
        assert_eq!(bell, [0.5, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0]);
        let minor: Vec<f32> = p.families[0]
            .partials
            .iter()
            .map(|q| q.mult(true))
            .collect();
        assert_eq!(minor, [0.5, 1.0, 1.2, 1.5, 2.0, 2.4, 3.0, 4.0]);
        // The call: harmonics 1, 2, 3, 4, (5), 6, 8 and 12.
        let call: Vec<f32> = p
            .call
            .instrument
            .partials
            .iter()
            .map(|q| q.mult(false))
            .collect();
        assert_eq!(call, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 12.0]);
        assert_eq!(p.call.instrument.partials.list[4].opens, 5);
        // The chord's window and ground, the drip and drop notes.
        assert_eq!(p.chord.window, Note::of(3, 2));
        assert_eq!(p.chord.ground, Note::of(1, 2));
        assert_eq!(p.voice.drip_note, Note::FIFTH);
        assert_eq!(p.drop.note, Note::of(3, 1));
        assert_eq!(p.drop.one, Note::of(6, 1));
        // The shell's cues: C6, C5, G4, C6 and G5 over C4.
        let cues: Vec<Note> = p.shell.iter().map(|c| c.ratio).collect();
        assert_eq!(
            cues,
            [
                Note::of(4, 1),
                Note::of(2, 1),
                Note::of(3, 2),
                Note::of(4, 1),
                Note::of(3, 1)
            ]
        );
    }

    #[test]
    fn a_misspelt_key_is_an_error() {
        let dir = scratch("typo");
        let path = dir.join(FILE);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.replacen("level = 0.633", "levle = 0.633", 1)).unwrap();
        let err = Palette::from_content(&Content::load(&dir).unwrap()).unwrap_err();
        assert!(err.contains("levle"), "{err}");
    }

    #[test]
    fn a_ratio_off_the_lattice_is_refused_by_its_key() {
        let dir = scratch("lattice");
        let mut c = Content::load(&dir).unwrap();
        c.set_by_hand("sound/palette.toml:family.bell.partial.2.ratio.0", 11.0)
            .unwrap();
        let err = Palette::from_content(&c).unwrap_err();
        assert!(err.contains("family.bell.partial.2.ratio"), "{err}");
        assert!(err.contains("11/4"), "{err}");
    }

    #[test]
    fn a_value_set_by_hand_reaches_the_palette() {
        let dir = scratch("hand");
        let mut c = Content::load(&dir).unwrap();
        c.set_by_hand("sound/palette.toml:call.level", 0.5).unwrap();
        c.set_by_hand("sound/palette.toml:open.third", 1.0).unwrap();
        c.set_by_hand("sound/palette.toml:room.which", 2.0).unwrap();
        c.save_hand().unwrap();
        let again = Content::load(&dir).unwrap();
        let p = Palette::from_content(&again).unwrap();
        assert_eq!(p.call.instrument.level, 0.5);
        assert!(p.open.third);
        assert_eq!(p.room.size, 1.6);
    }

    #[test]
    fn the_helpers_carry_the_palettes_strengths() {
        let p = palette();
        let call = p.call(10, Note::FIFTH, Note::C, 7);
        assert!((call.gain - 0.35 * 0.857).abs() < 1e-6);
        let hum = p.hum(20, true, Note::C, 1);
        assert_eq!((hum.what, hum.voice, hum.note), (What::VoiceOn, 0, Note::C));
        assert!((hum.gain - 0.119).abs() < 1e-6);
        let off = p.hum(30, false, Note::C, 1);
        assert_eq!((off.what, off.gain), (What::VoiceOff, 0.0));
        let drip = p.drip(40, true, Note::C, 2);
        assert_eq!((drip.voice, drip.note), (1, Note::FIFTH));
        let back = p.cue(Cue::Back, 50, Note::C, 3);
        assert_eq!(
            (back.family, back.note, back.voice),
            (Family::Fork, Note::FIFTH, Stream::Shell as u8)
        );
        let one = p.droplet(60, true, Note::C, 4);
        assert_eq!((one.gain, one.day), (0.12, Note::C));
    }
}
