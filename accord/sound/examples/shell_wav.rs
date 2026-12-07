//! The A1 shell's sounds, played offline in 128-frame buffers as the handheld plays them, into a
//! 48 kHz WAV: the designer's scene (C; a call; G; a call; the hum; C, F, A minor, C; the hum let
//! go; four calls on the day's pulse). Prints its levels and the cost of a buffer on this machine.
//! Run: cargo run --release -p accord-sound --example shell_wav [speaker|phones] [OUT.wav]
use std::time::Instant;

use accord_sound::{Message, engine};
use accord_world::Content;
use sonido_theory::{Cell, Key, Note};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let speaker = args.get(1).is_none_or(|a| a != "phones");
    let out_path = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| "target/a1-sound/shell.wav".into());
    let content = Content::load(std::path::Path::new("content")).expect("content/");
    let palette = accord_sound::Palette::from_content(&content).expect("the palette");
    let (mut control, mut voice) = engine(48_000, palette.clone());
    control.send(Message::Speaker(speaker));
    let day = Note::C;
    let s = |t: f64| (t * 48_000.0) as u64;
    let chord = |cell: Cell| Key::C.chord_on(cell);
    let mut script: Vec<Message> = vec![
        palette
            .chord(s(0.0), Some(chord(Cell::major(0))), day, 1)
            .into(),
        palette
            .call(s(0.5), chord(Cell::major(0)).root, day, 2)
            .into(),
        palette
            .chord(s(2.0), Some(chord(Cell::major(1))), day, 1)
            .into(),
        palette
            .call(s(2.5), chord(Cell::major(1)).root, day, 2)
            .into(),
        palette.hum(s(3.5), true, day, 3).into(),
        palette
            .chord(s(5.0), Some(chord(Cell::major(0))), day, 1)
            .into(),
        palette
            .chord(s(6.5), Some(chord(Cell::major(11))), day, 1)
            .into(),
        palette
            .chord(s(8.0), Some(chord(Cell::minor(0))), day, 1)
            .into(),
        palette
            .chord(s(9.5), Some(chord(Cell::major(0))), day, 1)
            .into(),
        palette.hum(s(11.0), false, day, 3).into(),
    ];
    let beat = 60.0 / 61.32;
    for k in 0..4 {
        script.push(
            palette
                .call(
                    s(12.0 + beat * f64::from(k)),
                    chord(Cell::major(0)).root,
                    day,
                    2,
                )
                .into(),
        );
    }
    for m in script {
        control.send(m);
    }
    let seconds = 17.0;
    let frames = s(seconds) as usize;
    let mut out = vec![0.0f32; frames * 2];
    let mut buffer = [0.0f32; 256];
    let mut slowest = 0.0f64;
    let mut total = 0.0f64;
    let mut buffers = 0u32;
    let mut at = 0usize;
    while at < frames {
        let n = (frames - at).min(128);
        let began = Instant::now();
        voice.render(&mut buffer[..n * 2], at as u64);
        let took = began.elapsed().as_secs_f64();
        slowest = slowest.max(took);
        total += took;
        buffers += 1;
        out[at * 2..(at + n) * 2].copy_from_slice(&buffer[..n * 2]);
        at += n;
        control.tidy();
    }
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    let rms = (out
        .iter()
        .map(|x| f64::from(*x) * f64::from(*x))
        .sum::<f64>()
        / out.len() as f64)
        .sqrt();
    let db = |x: f64| 20.0 * x.max(1e-12).log10();
    println!(
        "{}: peak {:.3} ({:.1} dBFS), RMS {:.1} dB over {seconds} s",
        if speaker { "speaker" } else { "headphones" },
        peak,
        db(f64::from(peak)),
        db(rms)
    );
    println!(
        "a 128-frame buffer (2.67 ms) took {:.1} us on average and {:.1} us at most on this machine, over {buffers}",
        total / f64::from(buffers) * 1e6,
        slowest * 1e6
    );
    write_wav(&out_path, &out);
    println!("wrote {out_path}");
}

fn write_wav(path: &str, stereo: &[f32]) {
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let data_len = (stereo.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + stereo.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&48_000u32.to_le_bytes());
    b.extend_from_slice(&(48_000u32 * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for x in stereo {
        b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, b).expect("write the WAV");
}
