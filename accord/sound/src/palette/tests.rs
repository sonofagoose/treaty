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
    let band = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../content")
        .join(BAND_FILE);
    std::fs::copy(band, dir.join(BAND_FILE)).unwrap();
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
    assert_eq!(p.voice.second_note, Note::FIFTH);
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
    c.set_by_hand("sound/palette.toml:room.shell.size", 1.25)
        .unwrap();
    c.save_hand().unwrap();
    let again = Content::load(&dir).unwrap();
    let p = Palette::from_content(&again).unwrap();
    assert_eq!(p.call.instrument.level, 0.5);
    assert!(p.open.third);
    assert_eq!(
        p.room.size, 1.25,
        "the start room, the shell's, as set by hand"
    );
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
    let second = p.second(40, true, Note::C, 2);
    assert_eq!((second.voice, second.note), (1, Note::FIFTH));
    let back = p.cue(Cue::Back, 50, Note::C, 3);
    assert_eq!(
        (back.family, back.note, back.voice),
        (Family::Fork, Note::FIFTH, Stream::Shell as u8)
    );
    let one = p.droplet(60, true, Note::C, 4);
    assert_eq!((one.gain, one.day), (0.12, Note::C));
}
