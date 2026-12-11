//! What Sonido's synth costs, measured where it will run (the road's step 6a, before the band is
//! built on it): each of its twelve factory patches in a four-voice `MultiSynth`, silent and with
//! one, two and four of a chord's tones struck on every beat at 96 a minute, rendered in blocks of
//! 128 frames at 48 kHz as the sound thread renders them (a block split where a beat falls in it).
//! For each it prints the middle buffer, the 99th in a hundred and the slowest, in microseconds,
//! against the buffer's own 2,667.
//!
//! `band_cost [SECONDS]` (ten by default). On a handheld, run it with the clocks pinned as the
//! game's launcher pins them, and on one of the game's cores.

use std::time::Instant;

use sonido_synth::{FACTORY_PATCHES, MultiSynth};

const RATE: f32 = 48_000.0;
const FRAMES: usize = 128;

fn main() {
    let seconds: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10.0);
    let buffers = (seconds * RATE / FRAMES as f32) as usize;
    let beat = (RATE * 60.0 / 96.0) as usize;
    println!(
        "band_cost: {buffers} buffers of {FRAMES} frames, {:.0} us each; notes struck every beat at 96",
        FRAMES as f32 / RATE * 1e6
    );
    // a chord's tones from C3, as the band's parts would take them: root, fifth, octave, the fifth
    // over it
    let tones: [u8; 4] = [48, 55, 60, 67];
    let mut sink = 0.0_f32;
    let (mut left, mut right) = ([0.0_f32; FRAMES], [0.0_f32; FRAMES]);
    for (i, patch) in FACTORY_PATCHES.iter().enumerate() {
        for notes in [0_usize, 1, 2, 4] {
            let mut synth: Box<MultiSynth<4>> = Box::new(MultiSynth::new(RATE));
            synth.load_patch(*patch);
            let mut took = Vec::with_capacity(buffers);
            let mut frame = 0_usize;
            for _ in 0..buffers {
                let t0 = Instant::now();
                // the next beat inside this block, if one falls in it
                let next = (beat - frame % beat) % beat;
                let split = if next < FRAMES { next } else { FRAMES };
                synth.process_block(&mut left[..split], &mut right[..split]);
                if split < FRAMES {
                    for &n in &tones[..notes] {
                        synth.note_off(n);
                        synth.note_on(n, 100);
                    }
                    synth.process_block(&mut left[split..], &mut right[split..]);
                }
                frame += FRAMES;
                sink += left[FRAMES - 1] + right[FRAMES - 1];
                took.push(t0.elapsed().as_secs_f64() * 1e6);
            }
            took.sort_by(f64::total_cmp);
            let at = |k: usize| took[(took.len() * k / 100).min(took.len() - 1)];
            println!(
                "{i:2} {:<14} {notes} notes: middle {:5.0} us, 99th {:5.0}, slowest {:5.0}",
                patch.name,
                at(50),
                at(99),
                took[took.len() - 1]
            );
        }
    }
    // so that nothing rendered is optimised away
    println!("(the sum of every sample: {sink:.3})");
}
