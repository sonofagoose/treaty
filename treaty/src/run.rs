//! The two loops: live on the handheld, with R1 and R2 read on the sound's own thread; and
//! headless on a laptop, frame by frame, with frames, a WAV and the songbook's pages written out.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use accord_draw::Draw;
use accord_plat::{Buttons, Config, Edge, Plat};
use accord_sound::{Call, Message, Palette};
use accord_world::{Event, Family, RATE, STEP, What};
use sonido_theory::Note;

use crate::app::Game;
use crate::{Args, book, draw, files, script};
use treaty_play::Source;

fn pack(n: Note) -> u32 {
    u32::from_le_bytes([
        n.fifths as u8,
        n.thirds as u8,
        n.sevenths as u8,
        n.octaves as u8,
    ])
}

fn unpack(u: u32) -> Note {
    let b = u.to_le_bytes();
    Note {
        fifths: b[0] as i8,
        thirds: b[1] as i8,
        sevenths: b[2] as i8,
        octaves: b[3] as i8,
    }
}

/// What the sound thread needs to start the hands' own sounds at the press, as the main thread
/// last left it.
struct Ready {
    root: AtomicU32,
    day: AtomicU32,
    hum_note: AtomicU32,
    call_gain: AtomicU32,
    hum_gain: AtomicU32,
    paused: AtomicBool,
}

impl Ready {
    fn update(&self, root: Note, day: Note, palette: &Palette) {
        self.root.store(pack(root), Ordering::Relaxed);
        self.day.store(pack(day), Ordering::Relaxed);
        let hum = palette.hum(0, true, day, Source::Hum.id());
        self.hum_note.store(pack(hum.note), Ordering::Relaxed);
        self.hum_gain.store(hum.gain.to_bits(), Ordering::Relaxed);
        let call = palette.call(0, root, day, Source::Call.id());
        self.call_gain.store(call.gain.to_bits(), Ordering::Relaxed);
    }
}

/// A press the sound thread acted on, told to the main thread for the light.
#[derive(Clone, Copy)]
struct Started {
    button: u32,
    down: bool,
    sample: u64,
}

pub fn live(a: &Args, mut game: Game, mut voice: accord_sound::Voice) -> i32 {
    let ready = Arc::new(Ready {
        root: AtomicU32::new(0),
        day: AtomicU32::new(0),
        hum_note: AtomicU32::new(0),
        call_gain: AtomicU32::new(0),
        hum_gain: AtomicU32::new(0),
        paused: AtomicBool::new(false),
    });
    let (root, day) = game.root_day();
    ready.update(root, day, &game.palette);
    let (mut presses_tx, mut presses_rx) = rtrb::RingBuffer::<accord_plat::Presses>::new(1);
    let (mut edges_tx, mut edges_rx) = rtrb::RingBuffer::<Started>::new(256);
    let r = Arc::clone(&ready);
    let mut presses: Option<accord_plat::Presses> = None;
    let mut edges = [Edge {
        button: Buttons::NONE,
        down: false,
        at_s: 0.0,
    }; 32];
    let fill: accord_plat::Fill = Box::new(move |out: &mut [f32], first: u64| {
        if presses.is_none()
            && let Ok(p) = presses_rx.pop()
        {
            presses = Some(p);
        }
        if let Some(p) = presses.as_mut() {
            let n = p.poll(&mut edges);
            for e in &edges[..n] {
                if !r.paused.load(Ordering::Relaxed) {
                    if e.button == Buttons::R1 && e.down {
                        voice.tell(Message::Call(Call {
                            at: first,
                            root: unpack(r.root.load(Ordering::Relaxed)),
                            day: unpack(r.day.load(Ordering::Relaxed)),
                            gain: f32::from_bits(r.call_gain.load(Ordering::Relaxed)),
                            source: Source::Call.id(),
                        }));
                    }
                    if e.button == Buttons::R2 {
                        voice.tell(Message::Event(Event {
                            at: first,
                            what: if e.down {
                                What::VoiceOn
                            } else {
                                What::VoiceOff
                            },
                            family: Family::Tone,
                            voice: 0,
                            source: Source::Hum.id(),
                            note: unpack(r.hum_note.load(Ordering::Relaxed)),
                            gain: if e.down {
                                f32::from_bits(r.hum_gain.load(Ordering::Relaxed))
                            } else {
                                0.0
                            },
                            ring: 0.0,
                            dull: 0.0,
                        }));
                    }
                }
                let _ = edges_tx.push(Started {
                    button: e.button.0,
                    down: e.down,
                    sample: first,
                });
            }
        }
        voice.render(out, first);
    });
    let config = Config {
        headless: false,
        windowed: a.windowed,
        ..Config::default()
    };
    let mut plat = match Plat::open(&config, fill) {
        Ok(p) => p,
        Err(e) => {
            game.log.line(&format!("could not open the machine: {e}"));
            return 1;
        }
    };
    for line in plat.said.clone() {
        game.log.line(&line);
    }
    // Scripted hands on a live run, for measuring the busiest moments with no one at the buttons:
    // then R1 and R2 come from the script, a frame at a time.
    let mut script = match &a.hands {
        Some(p) => match script::Script::load(p) {
            Ok(s) => Some(s),
            Err(e) => {
                game.log.line(&e);
                return 1;
            }
        },
        None => None,
    };
    let kernel = match plat.presses().filter(|_| script.is_none() && !a.bot) {
        Some(p) => {
            game.log.line(&format!("hands: R1 and R2 read from the kernel on the sound's own thread (/dev/input/event{}), so a call or a hum starts on the buffer after the press", p.event));
            let _ = presses_tx.push(p);
            if let Some(r) = game.record.as_mut() {
                r.kernel();
            }
            true
        }
        None => {
            game.log
                .line("hands: R1 and R2 read with the rest, a frame at a time");
            false
        }
    };
    let mut draw = match Draw::new(plat.gl(), plat.size()) {
        Ok(d) => d,
        Err(e) => {
            game.log.line(&format!("the light: {e}"));
            return 1;
        }
    };
    let levels = game.control.levels();
    let now = plat.samples_played();
    if game.opening.is_none() {
        let first = game.shell.chord_message(&game.palette, now);
        game.control.send(first);
    }
    let mut frame: u64 = 0;
    loop {
        let mut input = plat.poll();
        if input.quit || a.frames.is_some_and(|n| frame >= n) {
            break;
        }
        if let Some(s) = script.as_mut() {
            let due = s.due(frame);
            if due.dark {
                game.begin_again();
            }
            input.held |= due.input.held;
            input.pressed |= due.input.pressed;
            input.released |= due.input.released;
            for (b, down, at) in due.stamped {
                game.kernel_edge(b, down, at);
            }
        }
        let now = plat.samples_played();
        while let Ok(s) = edges_rx.pop() {
            if game.bench.open || game.book.open {
                continue;
            }
            if game.opening.is_some() {
                // the sample the press was read at, in the world's time: it is judged by that
                let at = s.sample.saturating_sub(game.paused_total);
                game.kernel_edge(Buttons(s.button), s.down, at);
            } else {
                game.shell.edge(Buttons(s.button), s.down, s.sample);
            }
        }
        game.frame(&input, now, kernel);
        ready
            .paused
            .store(game.bench.open || game.book.open, Ordering::Relaxed);
        let (root, day) = game.root_day();
        ready.update(root, day, &game.palette);
        if frame.is_multiple_of(30) {
            game.reload();
        }
        if frame.is_multiple_of(60) {
            let speaker = !plat.jack();
            if speaker != game.speaker {
                game.speaker = speaker;
                game.control.send(Message::Speaker(speaker));
                game.log.line(if speaker {
                    "the jack: the speaker, so the sound is shaped for it"
                } else {
                    "the jack: headphones, so the sound has its full range, in stereo"
                });
            }
        }
        game.draw(&mut draw, now, &levels);
        plat.present();
        game.control.tidy();
        if let Some(line) = plat.frame_report() {
            game.log.line(&line);
            let (us, realtime) = plat.sound_health();
            game.log.line(&format!(
                "the sound: the slowest buffer so far took {us} us of its {:.0}; real-time priority {}",
                128.0 / f64::from(RATE) * 1e6,
                if realtime { "granted" } else { "refused" }
            ));
        }
        frame += 1;
    }
    game.log.line(&format!("quit after {frame} frames"));
    0
}

pub fn headless(a: &Args, mut game: Game, mut voice: accord_sound::Voice) -> i32 {
    // the light only when something is drawn: a run for its log and its sound needs no window, so
    // it runs anywhere, the handheld too (whose drivers open none offscreen)
    let mut light = None;
    if a.dump.is_some() || a.book.is_some() {
        let config = Config {
            headless: true,
            ..Config::default()
        };
        let plat = match Plat::open(&config, Box::new(|_, _| {})) {
            Ok(p) => p,
            Err(e) => {
                game.log
                    .line(&format!("could not open the machine headless: {e}"));
                return 1;
            }
        };
        for line in plat.said.clone() {
            game.log.line(&line);
        }
        let draw = match Draw::new(plat.gl(), plat.size()) {
            Ok(d) => d,
            Err(e) => {
                game.log.line(&format!("the light: {e}"));
                return 1;
            }
        };
        light = Some((plat, draw));
    }
    let mut script = match &a.hands {
        Some(p) => match script::Script::load(p) {
            Ok(s) => s,
            Err(e) => {
                game.log.line(&e);
                return 1;
            }
        },
        None => script::Script::empty(),
    };
    if let Some(d) = &a.dump {
        let _ = std::fs::create_dir_all(d);
    }
    let levels = game.control.levels();
    let mut wav: Vec<f32> = Vec::new();
    let mut buffer = [0.0f32; 256];
    if game.opening.is_none() {
        let first = game.shell.chord_message(&game.palette, 0);
        game.control.send(first);
    }
    // with --book and no --frames, the songbook is drawn as the opening starts; a take plays to its
    // end and two seconds on
    let frames = a.frames.unwrap_or(if a.book.is_some() {
        0
    } else {
        script.last_step().map_or(900, |s| s + 120)
    });
    for step in 0..frames {
        let now = step * u64::from(STEP);
        let due = script.due(step);
        if !due.sets.is_empty() {
            let mut content = game.content.clone();
            for (key, value) in &due.sets {
                if let Err(e) = content.set_by_hand(key, *value) {
                    game.log.line(&format!("the take, at step {step}: {e}"));
                }
            }
            game.content = content.clone();
            game.play_from(&content, "the take");
        }
        if due.dark {
            game.begin_again();
        }
        if game.opening.is_some() {
            for (b, down, at) in due.stamped {
                game.kernel_edge(b, down, at);
            }
        }
        game.frame(&due.input, now, script.kernel());
        if step % 30 == 0 {
            game.reload();
        }
        let mut done = 0u64;
        while done < u64::from(STEP) {
            let n = (u64::from(STEP) - done).min(128) as usize;
            voice.render(&mut buffer[..n * 2], now + done);
            if a.wav.is_some() {
                wav.extend_from_slice(&buffer[..n * 2]);
            }
            done += n as u64;
        }
        if let Some((_, draw)) = light.as_mut() {
            game.draw(draw, now + u64::from(STEP), &levels);
        }
        game.control.tidy();
        if let (Some(dir), Some((_, draw))) = (&a.dump, light.as_ref())
            && step % a.dump_every.max(1) == 0
        {
            let path = dir.join(format!("frame-{step:05}.png"));
            if let Err(e) = files::write_png(&path, draw) {
                game.log.line(&format!("{}: {e}", path.display()));
            }
        }
    }
    if let (Some(dir), Some((_, draw))) = (&a.book, light.as_mut()) {
        // every page of the songbook, learned, asked and named, over the world as the run left it
        let _ = std::fs::create_dir_all(dir);
        let Some(o) = game.opening.as_deref() else {
            game.log.line("the songbook needs the opening");
            return 1;
        };
        for (k, l) in book::every().into_iter().enumerate() {
            for (how, whole, names) in [
                ("learned", 1.0, false),
                ("asked", 0.55, false),
                ("named", 1.0, true),
            ] {
                draw.keep = 0.0;
                draw.begin();
                draw.dim = 0.06;
                draw::scene(o, draw, frames * u64::from(STEP), &levels, false);
                draw.dim = 1.0;
                draw.set_camera(None);
                draw::leaf(draw, o, l, 1.3, names, Some(whole));
                draw.end();
                let path = dir.join(format!("book-{k:02}-{}-{how}.png", book::file_name(l)));
                if let Err(e) = files::write_png(&path, draw) {
                    game.log.line(&format!("{}: {e}", path.display()));
                }
            }
        }
        game.log.line(&format!(
            "drew every page of the songbook into {}",
            dir.display()
        ));
        return 0;
    }
    if let Some(path) = &a.wav {
        if let Err(e) = files::write_wav(path, &wav) {
            game.log.line(&format!("{}: {e}", path.display()));
        } else {
            game.log.line(&format!(
                "wrote {} ({} s)",
                path.display(),
                wav.len() / 2 / RATE as usize
            ));
        }
    }
    // where Hum ended, exactly: two runs of one take, here and on the handheld, agree or do not
    let ended = game.opening.as_deref().map_or(String::new(), |o| {
        format!(
            "; Hum ended at {} {} {}",
            o.hum.body.x, o.hum.body.y, o.hum.body.z
        )
    });
    game.log
        .line(&format!("ran {frames} steps headless{ended}"));
    0
}
