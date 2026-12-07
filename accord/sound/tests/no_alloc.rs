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
        if step % 50 == 0 {
            control.send(Message::Palette(Box::new(palette.clone())));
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
