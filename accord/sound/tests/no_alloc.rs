//! The sound thread never asks for memory: every allocation is counted while the engine renders.
#![allow(unsafe_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Counting;
static ARMED: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicUsize = AtomicUsize::new(0);

// SAFETY: hands every call to the system allocator; only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ARMED.load(Ordering::Relaxed) {
            COUNT.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: the layout is the caller's, passed on unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ARMED.load(Ordering::Relaxed) {
            COUNT.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static A: Counting = Counting;

#[test]
fn rendering_never_asks_for_memory_or_frees_it() {
    use accord_sound::{Message, engine};
    use sonido_theory::{Cell, Key, Note};
    let content = accord_world::Content::load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content"
    )))
    .unwrap();
    let palette = accord_sound::Palette::from_content(&content).unwrap();
    let (mut control, mut voice) = engine(48_000, palette.clone());
    let day = Note::C;
    let mut out = [0.0f32; 256];
    let mut sample = 0u64;
    for step in 0..400u64 {
        // messages and new palettes are made on "the main thread", unarmed
        let cell = if step % 2 == 0 {
            Cell::major((step % 12) as u8)
        } else {
            Cell::minor((step % 12) as u8)
        };
        control.send(
            palette
                .chord(sample, Some(Key::C.chord_on(cell)), day, 1)
                .into(),
        );
        control.send(
            palette
                .call(sample + 64, Key::C.chord_on(cell).root, day, 2)
                .into(),
        );
        control.send(palette.hum(sample, step % 3 == 0, day, 3).into());
        control.send(Message::Event(accord_world::Event {
            at: sample,
            what: accord_world::What::Tone,
            family: accord_world::Family::StoppedPipe,
            voice: (step % 4) as u8,
            source: 8,
            note: Note::C,
            gain: if step % 5 == 0 { 0.0 } else { 0.05 },
            ring: 0.0,
            dull: 0.0,
        }));
        // the band: notes struck and let go on every part, a few at once, the same note again
        for part in 0..4u8 {
            if step % u64::from(part + 2) == 0 {
                control.send(
                    accord_sound::BandNote {
                        at: sample + u64::from(part) * 16,
                        part,
                        note: Key::C.chord_on(cell).root,
                        velocity: 0.7,
                        hold: 0.05 + 0.02 * f32::from(part),
                        source: 97,
                    }
                    .into(),
                );
            }
        }
        // a struck family, a drop, the warmth
        control.send(Message::Event(accord_world::Event {
            at: sample + 32,
            what: accord_world::What::Strike,
            family: if step % 2 == 0 {
                accord_world::Family::Bell
            } else {
                accord_world::Family::ForkOctave
            },
            voice: 0,
            source: 96,
            note: Note::C,
            gain: 0.05,
            ring: 0.5,
            dull: 0.0,
        }));
        if step % 7 == 0 {
            control.send(palette.droplet(sample, step % 14 == 0, day, 6).into());
        }
        control.send(Message::Feel(accord_world::pulse::AudioFeel {
            depth: if step % 20 < 10 { 1.0 } else { 0.0 },
            slew_s: 0.05,
            stretch: if step % 40 < 20 { 1.0 } else { 4.0 },
        }));
        if step % 50 == 0 {
            // a new palette, a room changed with it, and a band part given another patch
            let mut p = if step % 100 == 0 {
                palette.in_room("cave").unwrap()
            } else {
                palette.clone()
            };
            p.set_band_patch(0, (step / 50) as usize % 12);
            control.send(Message::Palette(Box::new(p)));
            control.send(Message::Speaker(step % 100 == 0));
        }
        ARMED.store(true, Ordering::SeqCst);
        voice.render(&mut out, sample);
        ARMED.store(false, Ordering::SeqCst);
        control.tidy();
        sample += 128;
    }
    assert_eq!(
        COUNT.load(Ordering::SeqCst),
        0,
        "the sound thread asked for or freed memory"
    );
}
