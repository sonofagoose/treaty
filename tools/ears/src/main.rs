//! `ears FILE.wav [LOG]`: prints `fact ears.NAME VALUE` lines, then a line for every stretch of
//! roughness half a second or longer, with the two partials that made the most of it. With the
//! game's log beside it, it measures the moments the log names as well: each strike, timed by the
//! hands or placed by the game (`sound strike-timed at sample N hz F`).
//!
//! `ears FILE.wav LOG --detail FROM TO` prints every frame from FROM to TO seconds: how loud, how
//! rough, the pair that made the most of it, and the loudest partials.

use ears::{BAND_COUNT, BAND_NAMES, Ears, FRAME_LEN, HOP, RATE, note_db, read_wav, rough_above};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("ears FILE.wav [LOG] [--detail FROM TO]");
        std::process::exit(2);
    }
    let detail = (args.len() > 5 && args[3] == "--detail").then(|| {
        [
            args[4].parse().unwrap_or(0.0),
            args[5].parse().unwrap_or(0.0),
        ]
    });
    if let Err(e) = run(&args[1], args.get(2).map(String::as_str), detail) {
        println!("ears: {e}");
        std::process::exit(1);
    }
}

/// The longest list of rough stretches printed.
const MOST_STRETCHES: usize = 64;

fn run(wav: &str, log: Option<&str>, detail: Option<[f64; 2]>) -> Result<(), String> {
    let bytes = std::fs::read(wav).map_err(|e| format!("{wav}: {e}"))?;
    let sound = read_wav(&bytes)?;
    // what is left when left and right are summed: the mono sum's energy against the two
    let (mono, summed) = match &sound.right {
        Some(right) => {
            let (mut each, mut sum) = (0.0, 0.0);
            let mono: Vec<f64> = sound
                .left
                .iter()
                .zip(right)
                .map(|(&l, &r)| {
                    each += 0.5 * (l * l + r * r);
                    let m = 0.5 * (l + r);
                    sum += m * m;
                    m
                })
                .collect();
            (mono, if each > 0.0 { sum / each } else { 1.0 })
        }
        None => (sound.left.clone(), 1.0),
    };

    let mut ears = Ears::new();
    let above = rough_above();
    let peak = mono.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
    let mut loudest_db = -200.0_f64;
    let (mut low, mut mid, mut high) = (0.0, 0.0, 0.0);
    let mut bands = [0.0; BAND_COUNT];
    let (mut frames, mut rough_frames) = (0usize, 0usize);
    let (mut run_len, mut run_from, mut longest) = (0usize, 0usize, 0usize);
    let (mut run_worst, mut run_most) = ([0.0; 2], 0.0);
    let mut stretches: Vec<[f64; 4]> = Vec::new();
    let mut skipped = 0;
    let hop_s = HOP as f64 / RATE;
    let mut start = 0;
    while start + FRAME_LEN <= mono.len() {
        let f = ears.look(&mono[start..start + FRAME_LEN]);
        frames += 1;
        loudest_db = loudest_db.max(f.rms_db);
        low += f.low;
        mid += f.mid;
        high += f.high;
        for (b, e) in bands.iter_mut().zip(f.bands) {
            *b += e;
        }
        if let Some([from, to]) = detail {
            let at = start as f64 / RATE;
            if at >= from && at <= to {
                let mark = if f.rough > above { "*" } else { " " };
                let mut line = format!(
                    "{at:7.2} s  {:6.1} dB  rough {:.3}{mark}  most {:.1} Hz against {:.1} Hz  |",
                    f.rms_db,
                    f.rough / above,
                    f.worst[0],
                    f.worst[1]
                );
                let mut peaks = ears.peaks();
                peaks.sort_by(|a, b| b.amp.total_cmp(&a.amp));
                for pk in peaks.iter().take(8) {
                    line += &format!(" {:.0}:{:.0}", pk.hz, 20.0 * pk.amp.log10());
                }
                println!("{line}");
            }
        }
        let rough = f.rough > above;
        if rough {
            rough_frames += 1;
            if run_len == 0 {
                run_from = start;
                run_most = 0.0;
            }
            run_len += 1;
            if f.rough > run_most {
                run_most = f.rough;
                run_worst = f.worst;
            }
        }
        if !rough || start + HOP + FRAME_LEN > mono.len() {
            if run_len > 0 {
                longest = longest.max(run_len);
                let secs = run_len as f64 * hop_s;
                if secs >= 0.5 {
                    if stretches.len() < MOST_STRETCHES {
                        stretches.push([run_from as f64 / RATE, secs, run_worst[0], run_worst[1]]);
                    } else {
                        skipped += 1;
                    }
                }
            }
            run_len = 0;
        }
        start += HOP;
    }
    let all = low + mid + high;
    let share = |x: f64| if all > 0.0 { x / all } else { 0.0 };
    println!("fact ears.seconds {:.1}", mono.len() as f64 / RATE);
    println!("fact ears.peak {peak:.3}");
    println!("fact ears.loudest_db {loudest_db:.1}");
    let rough_share = if frames > 0 {
        rough_frames as f64 / frames as f64
    } else {
        0.0
    };
    println!("fact ears.rough_share {rough_share:.4}");
    println!("fact ears.rough_longest_s {:.2}", longest as f64 * hop_s);
    println!("fact ears.speaker_share {:.4}", share(mid));
    println!("fact ears.low_share {:.4}", share(low));
    println!("fact ears.high_share {:.4}", share(high));
    println!("fact ears.summed {summed:.4}");
    for (b, name) in bands.iter().zip(BAND_NAMES) {
        println!("fact ears.band_{name} {:.4}", share(*b));
    }
    if let Some(path) = log {
        strikes(path, &mono)?;
    }
    for [at, secs, a, b] in &stretches {
        println!(
            "rough: {at:.1} s to {:.1} s ({secs:.2} s), most from {a:.1} Hz against {b:.1} Hz",
            at + secs
        );
    }
    if skipped > 0 {
        println!("rough: and {skipped} more stretches not listed");
    }
    Ok(())
}

/// The moments the game's log names: each strike's octave against its note, timed by the hands or
/// placed by the game, a tenth of a second from just after the burst.
fn strikes(path: &str, mono: &[f64]) -> Result<(), String> {
    let log = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let (mut timed, mut placed) = (Vec::new(), Vec::new());
    for line in log.lines() {
        let is_timed = line.starts_with("sound strike-timed at sample ");
        let is_placed = line.starts_with("sound strike-placed at sample ");
        if !is_timed && !is_placed {
            continue;
        }
        let (mut sample, mut hz) = (None, None);
        let mut prev = "";
        for word in line.split_whitespace() {
            if prev == "sample" {
                sample = word.parse::<usize>().ok();
            }
            if prev == "hz" {
                hz = word.parse::<f64>().ok();
            }
            prev = word;
        }
        let (Some(s), Some(f)) = (sample, hz) else {
            continue;
        };
        let from = s + 96;
        if from + 4800 > mono.len() {
            continue;
        }
        let span = &mono[from..from + 4800];
        let octave = note_db(span, 2.0 * f) - note_db(span, f);
        if is_timed {
            timed.push(octave);
        } else {
            placed.push(octave);
        }
    }
    if !timed.is_empty() {
        println!("fact ears.strike_timed_octave_db {:.1}", median(&mut timed));
    }
    if !placed.is_empty() {
        println!(
            "fact ears.strike_placed_octave_db {:.1}",
            median(&mut placed)
        );
    }
    println!(
        "fact ears.strikes_timed {}\nfact ears.strikes_placed {}",
        timed.len(),
        placed.len()
    );
    Ok(())
}

fn median(xs: &mut [f64]) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs[xs.len() / 2]
}
