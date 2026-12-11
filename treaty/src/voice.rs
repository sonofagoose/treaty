//! The play's sounds as Sonido's messages: what each sound the play asks for becomes in the
//! palette.

use accord_sound::{Message, Palette, Stream};
use accord_world::{Event, Family, What};
use treaty_play::{BAND, Source};
use treaty_play::{Play, Sound};

/// What the opening asked for, as Sonido's messages. A room changes the palette itself.
pub fn sounds(o: &Play, asked: &[Sound], palette: &mut Palette, out: &mut Vec<Message>) {
    let day = o.chords.day;
    for s in asked {
        match s.clone() {
            Sound::Call { at, root } => {
                out.push(palette.call(at, root, day, Source::Call.id()).into())
            }
            Sound::Hum { at, on } => out.push(palette.hum(at, on, day, Source::Hum.id()).into()),
            Sound::Drip { at, on } => {
                out.push(palette.second(at, on, day, Source::Drip.id()).into())
            }
            Sound::Drop { at, one } => {
                out.push(palette.droplet(at, one, day, Source::Drop.id()).into())
            }
            Sound::Theme { at, one } => {
                let t = o.n.theme;
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1])
                    .and_then(|r| day.checked_up(r))
                    .unwrap_or(day);
                out.push(Message::Event(Event {
                    at,
                    what: What::Strike,
                    family: Family::Tone,
                    voice: Stream::Beat as u8,
                    source: Source::Theme.id(),
                    note,
                    gain: if one { t.one_gain } else { t.gain },
                    ring: t.ring,
                    dull: 0.0,
                }));
            }
            Sound::Chord { at, chord } => {
                out.push(palette.chord(at, chord, day, Source::Chord.id()).into())
            }
            Sound::DripTick {
                at,
                beat,
                pitch,
                wobble,
            } => {
                // Drip ticks his note over the ground he is on: the day's note above, the cave's A
                // under the Garden, where everything stands a minor third lower, his fifth too; the
                // one an octave over it, the rest lower and out of the way; counting a danger in,
                // he ticks its chord
                let t = o.drip.n.tick;
                let ground = o.place_root();
                let ratio = |r: [u32; 2]| sonido_theory::Note::from_ratio(r[0], r[1]);
                let own = ratio(t.ratio)
                    .and_then(|r| ground.checked_up(r))
                    .unwrap_or(ground);
                let note = pitch.unwrap_or_else(|| match beat {
                    1 => ratio(t.one_up)
                        .and_then(|r| own.checked_up(r))
                        .unwrap_or(own),
                    _ => own,
                });
                let part = match beat {
                    1 => 1.0,
                    3 => t.three,
                    _ => t.two_four,
                };
                out.push(Message::Event(Event {
                    at,
                    what: What::Strike,
                    family: Family::Tone,
                    voice: Stream::Beat as u8,
                    source: Source::Theme.id(),
                    note,
                    // the beat after a blow his tick wobbles: softer, duller, shorter
                    gain: t.gain * part * if wobble { 0.55 } else { 1.0 },
                    ring: t.ring * if wobble { 0.5 } else { 1.0 },
                    dull: if wobble { 0.5 } else { 0.0 },
                }));
            }
            Sound::Strike(st) => out.push(Message::Event(Event {
                at: st.at,
                what: What::Strike,
                family: st.family,
                voice: Stream::Answer as u8,
                source: st.source,
                note: st.note,
                gain: st.gain,
                ring: st.ring,
                dull: st.dull,
            })),
            Sound::Pipe { at, note, gain } => out.push(Message::Event(Event {
                at,
                what: What::Tone,
                family: Family::StoppedPipe,
                voice: 0,
                source: Source::Pipe.id(),
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Held {
                at,
                slot,
                note,
                gain,
                source,
            } => out.push(Message::Event(Event {
                at,
                what: What::Tone,
                family: Family::OpenPipe,
                voice: slot,
                source: source.id(),
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Open { third } => out.push(Message::Open(accord_sound::palette::Open {
                third,
                seventh: false,
            })),
            Sound::Feel(f) => out.push(Message::Feel(f)),
            Sound::Band {
                at,
                kind,
                note,
                velocity,
                hold,
            } => {
                // the kind's part, by its name; every kind's is checked against the band's file
                // (the test below)
                let part = o
                    .combat
                    .n
                    .kinds
                    .get(kind)
                    .and_then(|k| palette.band_part(&k.part));
                if let Some(part) = part {
                    out.push(
                        accord_sound::BandNote {
                            at,
                            part,
                            note,
                            velocity,
                            hold,
                            source: BAND + kind as u32,
                        }
                        .into(),
                    );
                }
            }
            Sound::Room(name) => {
                if let Some(p) = palette.in_room(&name) {
                    *palette = p;
                }
                out.push(Message::Palette(Box::new(palette.clone())));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_kind_of_creature_plays_a_part_of_the_band() {
        let content = accord_world::Content::load(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content"
        )))
        .unwrap();
        let palette = accord_sound::Palette::from_content(&content).unwrap();
        let combat = accord_world::combat::Combat::from_content(&content).unwrap();
        for kind in &combat.n.kinds {
            assert!(
                palette.band_part(&kind.part).is_some(),
                "the {} plays part {}, which sound/band.toml does not have",
                kind.name,
                kind.part
            );
        }
    }
}
