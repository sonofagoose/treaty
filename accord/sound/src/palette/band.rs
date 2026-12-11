//! The band's voices (`content/sound/band.toml`): each part one of Sonido's twelve factory patches
//! on a synth of its own, how loud, in what register, and how much of it goes to the room.

use accord_world::Content;
use accord_world::content::{Table, rows};
use serde::Deserialize;
use sonido_synth::FACTORY_PATCHES;

/// The band's file, under `content/`.
pub const BAND_FILE: &str = "sound/band.toml";
/// The most parts a band has.
pub const PARTS: usize = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BandFile {
    speaker_lowest: u8,
    part: Table,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartFile {
    patch: usize,
    gain: f64,
    octave: i8,
    send: f64,
}

/// One part of the band, ready for the sound thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartShape {
    /// Its patch: a place in Sonido's `FACTORY_PATCHES`.
    pub patch: usize,
    pub gain: f32,
    /// Octaves its notes are moved by.
    pub octave: i8,
    /// How much of it goes to the room, before the room's own `send_band`.
    pub send: f32,
}

impl PartShape {
    const SILENT: PartShape = PartShape {
        patch: 0,
        gain: 0.0,
        octave: 0,
        send: 0.0,
    };
}

/// The band's parts, in the file's order, which is the order a [`crate::BandNote`] counts them in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandShape {
    /// On the speaker, a note under this (MIDI) sounds an octave up: it says little that low.
    pub speaker_lowest: u8,
    pub parts: [PartShape; PARTS],
    pub n: usize,
}

impl Default for BandShape {
    fn default() -> BandShape {
        BandShape {
            speaker_lowest: 0,
            parts: [PartShape::SILENT; PARTS],
            n: 0,
        }
    }
}

impl BandShape {
    /// Reads `content/sound/band.toml`, and its parts' names in their order. An error names the
    /// key that is wrong.
    pub fn from_content(content: &Content) -> Result<(BandShape, Vec<String>), String> {
        let f: BandFile = content.file(BAND_FILE)?;
        let named: Vec<(String, PartFile)> = rows(BAND_FILE, "part", f.part)?;
        if named.len() > PARTS {
            return Err(format!(
                "{BAND_FILE}: {} parts, and a band has at most {PARTS}",
                named.len()
            ));
        }
        let mut band = BandShape {
            speaker_lowest: f.speaker_lowest.min(127),
            ..BandShape::default()
        };
        for (k, (name, p)) in named.iter().enumerate() {
            if p.patch >= FACTORY_PATCHES.len() {
                return Err(format!(
                    "{BAND_FILE}: part.{name}.patch: {} is not one of Sonido's {} patches (0 to {})",
                    p.patch,
                    FACTORY_PATCHES.len(),
                    FACTORY_PATCHES.len() - 1
                ));
            }
            if !(-3..=3).contains(&p.octave) {
                return Err(format!(
                    "{BAND_FILE}: part.{name}.octave: {} is past three octaves",
                    p.octave
                ));
            }
            let not_negative = |v: f64, key: &str| {
                if v.is_finite() && v >= 0.0 {
                    Ok(v as f32)
                } else {
                    Err(format!(
                        "{BAND_FILE}: part.{name}.{key}: {v} must be 0 or more"
                    ))
                }
            };
            band.parts[k] = PartShape {
                patch: p.patch,
                gain: not_negative(p.gain, "gain")?,
                octave: p.octave,
                send: not_negative(p.send, "send")?,
            };
        }
        band.n = named.len();
        Ok((band, named.into_iter().map(|(name, _)| name).collect()))
    }
}
