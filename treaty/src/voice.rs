//! The play's sounds as Sonido's messages: what each sound the play asks for becomes in the
//! palette.

use accord_sound::{Message, Palette, Stream};
use accord_world::{Event, Family, What};
use treaty_play::{Play, Sound};

use crate::shell::{CALL, CHORD, HUM_SOURCE};

pub const DRIP_SOURCE: u32 = 5;
pub const DROP_SOURCE: u32 = 6;
pub const THEME_SOURCE: u32 = 7;
pub const PIPE_SOURCE: u32 = 8;
pub const GROUND_SOURCE: u32 = 94;
/// A knock: a stroke of the handle, or Hum coming against a solid.
pub const KNOCK_SOURCE: u32 = 91;

/// What the opening asked for, as Sonido's messages. A room changes the palette itself.
pub fn sounds(o: &Play, asked: &[Sound], palette: &mut Palette, out: &mut Vec<Message>) {
    let day = o.day;
    for s in asked {
        match *s {
            Sound::Call { at, root } => out.push(palette.call(at, root, day, CALL).into()),
            Sound::Hum { at, on } => out.push(palette.hum(at, on, day, HUM_SOURCE).into()),
            Sound::Drip { at, on } => out.push(palette.drip(at, on, day, DRIP_SOURCE).into()),
            Sound::Drop { at, one } => out.push(palette.droplet(at, one, day, DROP_SOURCE).into()),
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
                    source: THEME_SOURCE,
                    note,
                    gain: if one { t.one_gain } else { t.gain },
                    ring: t.ring,
                    dull: 0.0,
                }));
            }
            Sound::Chord { at, chord } => out.push(palette.chord(at, chord, day, CHORD).into()),
            Sound::DripTick { at, one } => {
                // Drip ticks his theme over the ground he is on: the day's note above, the cave's A
                // under the Garden, where everything stands a minor third lower, his fifth too
                let t = o.n.theme;
                let ground = o.place_root();
                let note = sonido_theory::Note::from_ratio(t.ratio[0], t.ratio[1])
                    .and_then(|r| ground.checked_up(r))
                    .unwrap_or(ground);
                out.push(Message::Event(Event {
                    at,
                    what: What::Strike,
                    family: Family::Tone,
                    voice: Stream::Beat as u8,
                    source: THEME_SOURCE,
                    note,
                    gain: if one { t.one_gain } else { t.gain },
                    ring: t.ring,
                    dull: 0.0,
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
                source: PIPE_SOURCE,
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Ground {
                at,
                slot,
                note,
                gain,
            } => out.push(Message::Event(Event {
                at,
                what: What::Tone,
                family: Family::OpenPipe,
                voice: slot,
                source: GROUND_SOURCE,
                note,
                gain,
                ring: 0.0,
                dull: 0.0,
            })),
            Sound::Open { third } => out.push(Message::Open(accord_sound::palette::Open {
                third,
                seventh: false,
            })),
            Sound::Room { which } => {
                *palette = palette.in_room(which);
                out.push(Message::Palette(Box::new(palette.clone())));
            }
        }
    }
}
