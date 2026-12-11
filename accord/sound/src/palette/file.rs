//! The palette's file, as it is written: plain structs that refuse any key they do not know.

use serde::Deserialize;

// ---------------------------------------------------------------------------------------------
// The file, as it is written

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    pub(super) tuning: TuningFile,
    pub(super) open: OpenFile,
    pub(super) levels: LevelsFile,
    pub(super) speaker: SpeakerFile,
    pub(super) headphones: HeadphonesFile,
    pub(super) limit: LimitFile,
    pub(super) pocket: PocketFile,
    pub(super) call: CallFile,
    pub(super) hum: SingerFile,
    pub(super) second: SingerFile,
    pub(super) voice: VoiceFile,
    pub(super) chord: ChordFile,
    pub(super) tone: ToneFile,
    pub(super) family: FamiliesFile,
    pub(super) drop: DropFile,
    pub(super) room: RoomsFile,
    pub(super) shell: ShellFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TuningFile {
    pub(super) c4_hz: f64,
    pub(super) minor: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OpenFile {
    pub(super) third: u8,
    pub(super) seventh: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LevelsFile {
    pub(super) voice: f64,
    pub(super) answer: f64,
    pub(super) hum: f64,
    pub(super) second_along: f64,
    pub(super) call: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SpeakerFile {
    pub(super) floor_hz: f64,
    pub(super) to_octave: f64,
    pub(super) to_twelfth: f64,
    pub(super) cut_hz: f64,
    pub(super) pipe_lift: f64,
    pub(super) pipe_lift_gain: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HeadphonesFile {
    pub(super) spread: f64,
    pub(super) chord_spread: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PocketFile {
    pub(super) cutoff_hz: f64,
    pub(super) resonance: f64,
    pub(super) beat_warmth: f64,
    pub(super) strike_bypass: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LimitFile {
    pub(super) kind: u8,
    pub(super) knee: f64,
    pub(super) ceiling_db: f64,
    pub(super) release_ms: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PartialFile {
    pub(super) ratio: Option<[u32; 2]>,
    pub(super) mult: Option<f64>,
    pub(super) gain: f64,
    pub(super) opens: Option<u8>,
    pub(super) minor: Option<[u32; 2]>,
    pub(super) ring: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CallFile {
    pub(super) fold: [u32; 2],
    pub(super) level: f64,
    pub(super) hardness: f64,
    pub(super) ring: f64,
    pub(super) tilt: f64,
    pub(super) voices: u32,
    pub(super) partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SingerFile {
    pub(super) vowel: u8,
    pub(super) note: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FormantFile {
    pub(super) hz: f64,
    pub(super) width: f64,
    pub(super) level: f64,
    pub(super) speaker: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct VoiceFile {
    pub(super) ease: f64,
    pub(super) breath: f64,
    pub(super) out: f64,
    pub(super) pulses: u8,
    pub(super) difference: f64,
    pub(super) difference_settle: f64,
    pub(super) mm: Vec<FormantFile>,
    pub(super) oh: Vec<FormantFile>,
    pub(super) ah: Vec<FormantFile>,
    pub(super) oo: Vec<FormantFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ChordFile {
    pub(super) voicing: u8,
    pub(super) window: [u32; 2],
    pub(super) ground: [u32; 2],
    pub(super) gain: f64,
    pub(super) root: f64,
    pub(super) fifth: f64,
    pub(super) third: f64,
    pub(super) ground_gain: f64,
    pub(super) saw: f64,
    pub(super) triangle: f64,
    pub(super) track: f64,
    pub(super) bloom: f64,
    pub(super) bloom_ms: f64,
    pub(super) cutoff_floor_hz: f64,
    pub(super) resonance: f64,
    pub(super) attack_ms: f64,
    pub(super) decay_ms: f64,
    pub(super) sustain: f64,
    pub(super) release_ms: f64,
    pub(super) ground_release_ms: f64,
    pub(super) voices: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ToneFile {
    pub(super) slots: u32,
    pub(super) ease: f64,
    pub(super) plain: Vec<PartialFile>,
    pub(super) stopped: Vec<PartialFile>,
    pub(super) open: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FamilyFile {
    pub(super) exciter: u8,
    pub(super) hardness: Option<f64>,
    pub(super) burst: Option<u32>,
    pub(super) breath: Option<u32>,
    pub(super) level: f64,
    pub(super) tilt: f64,
    pub(super) ring: f64,
    pub(super) partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FamiliesFile {
    pub(super) bell: FamilyFile,
    pub(super) string: FamilyFile,
    pub(super) open_pipe: FamilyFile,
    pub(super) stopped_pipe: FamilyFile,
    pub(super) bar: FamilyFile,
    pub(super) skin: FamilyFile,
    pub(super) fork: FamilyFile,
    pub(super) fork_octave: FamilyFile,
    pub(super) tone: FamilyFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DropFile {
    pub(super) note: [u32; 2],
    pub(super) one: [u32; 2],
    pub(super) gain: f64,
    pub(super) one_gain: f64,
    pub(super) level: f64,
    pub(super) hardness: f64,
    pub(super) rise_from: f64,
    pub(super) rise_ms: f64,
    pub(super) partial: Vec<PartialFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RoomFile {
    pub(super) kind: u8,
    pub(super) combs: Option<Vec<u32>>,
    pub(super) comb_spread: Option<u32>,
    pub(super) size: f64,
    pub(super) feedback: Option<f64>,
    pub(super) damping: f64,
    pub(super) passes: Option<Vec<u32>>,
    pub(super) pass_spread: Option<u32>,
    pub(super) pass_feedback: Option<f64>,
    pub(super) decay: Option<f64>,
    pub(super) predelay_ms: Option<f64>,
    pub(super) width: Option<f64>,
    pub(super) colour: Option<f64>,
    pub(super) mode: Option<u8>,
    pub(super) mode_warm: Option<u8>,
    pub(super) centre: Option<[u32; 2]>,
    #[serde(rename = "return")]
    pub(super) wet: f64,
    pub(super) send_call: f64,
    pub(super) send_hum: f64,
    pub(super) send_chord: f64,
    pub(super) send_answer: f64,
    pub(super) send_beat: f64,
    pub(super) send_drop: f64,
    pub(super) send_tone: f64,
    pub(super) send_shell: f64,
    pub(super) send_band: f64,
    /// A room not built yet (the habitat) is played as this one, by its name.
    pub(super) instead: Option<String>,
}

/// The rooms by name, and the one the sound begins in. Every key but `start` is a room, and a room
/// refuses any key it does not know.
#[derive(Deserialize)]
pub(super) struct RoomsFile {
    pub(super) start: String,
    #[serde(flatten)]
    pub(super) named: std::collections::BTreeMap<String, RoomFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CueFile {
    pub(super) family: u8,
    pub(super) ratio: [u32; 2],
    pub(super) gain: f64,
    pub(super) ring: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ShellFile {
    #[serde(rename = "move")]
    pub(super) moving: CueFile,
    pub(super) confirm: CueFile,
    pub(super) back: CueFile,
    pub(super) up: CueFile,
    pub(super) down: CueFile,
}
