//! Treaty, on Accord. Step A1: the shell, Sonido, the live loop and the bench
//! (ROADMAP.md, "Treaty on Accord").
//!
//! Run on the handheld by its launcher. On a laptop, only ever headless:
//! SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy treaty --headless [--frames N] [--dump DIR]
//! [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR]

mod bench;
mod hands;
mod shell;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use accord_draw::Draw;
use accord_plat::{Buttons, Config, Edge, Input, Plat};
use accord_sound::{Call, Control, Message, Palette, engine};
use accord_world::{Content, Event, Family, RATE, STEP, What};
use sonido_theory::Note;

use bench::{Bench, Did};
use shell::{CALL, HUM_SOURCE, Numbers, Shell};

struct Args {
    headless: bool,
    windowed: bool,
    frames: Option<u64>,
    dump: Option<PathBuf>,
    dump_every: u64,
    wav: Option<PathBuf>,
    hands: Option<PathBuf>,
    content: Option<PathBuf>,
    log: Option<PathBuf>,
}

const USAGE: &str = "treaty [--headless] [--windowed] [--frames N] [--dump DIR] [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR] [--log FILE]";

fn args() -> Result<Args, String> {
    let mut a = Args {
        headless: false,
        windowed: false,
        frames: None,
        dump: None,
        dump_every: 60,
        wav: None,
        hands: None,
        content: None,
        log: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} wants a value\n{USAGE}"));
        match arg.as_str() {
            "--headless" => a.headless = true,
            "--windowed" => a.windowed = true,
            "--frames" => a.frames = Some(value("--frames")?.parse().map_err(|_| "--frames wants a number".to_string())?),
            "--dump" => a.dump = Some(value("--dump")?.into()),
            "--dump-every" => a.dump_every = value("--dump-every")?.parse().map_err(|_| "--dump-every wants a number".to_string())?,
            "--wav" => a.wav = Some(value("--wav")?.into()),
            "--hands" => a.hands = Some(value("--hands")?.into()),
            "--content" => a.content = Some(value("--content")?.into()),
            "--log" => a.log = Some(value("--log")?.into()),
            _ => return Err(format!("not a flag: {arg}\n{USAGE}")),
        }
    }
    Ok(a)
}

/// Lines to standard error and to the session's log.
struct Log(Option<std::fs::File>);

impl Log {
    fn line(&mut self, s: &str) {
        eprintln!("{s}");
        if let Some(f) = &mut self.0 {
            let _ = writeln!(f, "{s}");
        }
    }
}

fn content_dir(a: &Args) -> PathBuf {
    if let Some(d) = &a.content {
        return d.clone();
    }
    if let Some(beside) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("content"))) {
        if beside.is_dir() {
            return beside;
        }
    }
    PathBuf::from("content")
}

fn pack(n: Note) -> u32 {
    u32::from_le_bytes([n.fifths as u8, n.thirds as u8, n.sevenths as u8, n.octaves as u8])
}

fn unpack(u: u32) -> Note {
    let b = u.to_le_bytes();
    Note { fifths: b[0] as i8, thirds: b[1] as i8, sevenths: b[2] as i8, octaves: b[3] as i8 }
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
    fn update(&self, shell: &Shell, palette: &Palette) {
        let day = shell.day();
        self.root.store(pack(shell.chord().root), Ordering::Relaxed);
        self.day.store(pack(day), Ordering::Relaxed);
        let hum = palette.hum(0, true, day, HUM_SOURCE);
        self.hum_note.store(pack(hum.note), Ordering::Relaxed);
        self.hum_gain.store(hum.gain.to_bits(), Ordering::Relaxed);
        let call = palette.call(0, shell.chord().root, day, CALL);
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

/// Everything a frame works on, live or headless.
struct Game {
    dir: PathBuf,
    content: Content,
    palette: Palette,
    shell: Shell,
    bench: Bench,
    control: Control,
    stamp: u64,
    speaker: bool,
    select_seen: bool,
    log: Log,
}

impl Game {
    /// Plays from new content: a new palette for the sound, new numbers for the shell.
    fn play_from(&mut self, content: &Content, why: &str) {
        match Palette::from_content(content) {
            Ok(p) => {
                self.palette = p.clone();
                self.control.send(Message::Palette(Box::new(p)));
            }
            Err(e) => self.log.line(&format!("{why}: the palette is not right, so the sound keeps its old one: {e}")),
        }
        self.shell.numbers = bench::numbers_or(content, self.shell.numbers);
    }

    fn frame(&mut self, input: &Input, now: u64, kernel: bool) {
        // Start let go, Select not pressed with it: the bench opens or closes (Gameguy's rule)
        if input.held.has(Buttons::START) && input.held.has(Buttons::SELECT) {
            self.select_seen = true;
        }
        if input.released.has(Buttons::START) {
            if !self.select_seen {
                if self.bench.open {
                    self.bench.open = false;
                    let content = self.content.clone();
                    self.play_from(&content, "the bench closed");
                } else {
                    self.bench.open();
                }
            }
            self.select_seen = false;
        }
        if self.bench.open {
            let day = self.shell.day();
            match self.bench.input(input, &mut self.content, &self.palette, day, now, &mut self.control) {
                Did::Changed(c) => self.play_from(&c, "the bench"),
                Did::Closed => {
                    let content = self.content.clone();
                    self.play_from(&content, "the bench closed");
                }
                Did::Nothing => {}
            }
        } else {
            self.shell.input(input, now, kernel, &self.palette, &mut self.control);
        }
    }

    /// Every half second: has content/ changed? Then play from it, without a restart.
    fn reload(&mut self) {
        let stamp = Content::stamp(&self.dir);
        if stamp == self.stamp {
            return;
        }
        self.stamp = stamp;
        match Content::load(&self.dir) {
            Ok(c) => {
                self.content = c.clone();
                self.play_from(&c, "content changed");
                self.log.line("content changed: playing from it now");
            }
            Err(e) => self.log.line(&format!("content changed but does not read: {e}")),
        }
    }

    fn draw(&mut self, d: &mut Draw, now: u64, levels: &accord_sound::Levels) {
        d.keep = self.shell.numbers.afterglow;
        d.begin();
        if self.bench.open {
            self.bench.draw(d, &self.content);
        } else {
            self.shell.draw(d, now, levels);
        }
        d.end();
    }
}

fn main() {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let mut log = Log(a.log.as_ref().and_then(|p| std::fs::File::create(p).ok()));
    log.line(&format!("Treaty, on Accord (step A1), {}", env!("CARGO_PKG_VERSION")));
    let dir = content_dir(&a);
    let content = match Content::load(&dir) {
        Ok(c) => c,
        Err(e) => {
            log.line(&format!("content: {e}"));
            std::process::exit(1);
        }
    };
    let palette = match Palette::from_content(&content) {
        Ok(p) => p,
        Err(e) => {
            log.line(&format!("the palette: {e}"));
            std::process::exit(1);
        }
    };
    let numbers = match Numbers::from_content(&content) {
        Ok(n) => n,
        Err(e) => {
            log.line(&format!("the shell: {e}"));
            std::process::exit(1);
        }
    };
    log.line(&format!("content: {} ({} numbers on the bench)", dir.display(), content.numbers().len()));
    let (control, voice) = engine(RATE, palette.clone());
    let game = Game {
        stamp: Content::stamp(&dir),
        dir,
        content,
        palette,
        shell: Shell::new(numbers),
        bench: Bench::default(),
        control,
        speaker: true,
        select_seen: false,
        log,
    };
    let code = if a.headless { headless(&a, game, voice) } else { live(&a, game, voice) };
    std::process::exit(code);
}

fn live(a: &Args, mut game: Game, mut voice: accord_sound::Voice) -> i32 {
    let ready = Arc::new(Ready {
        root: AtomicU32::new(0),
        day: AtomicU32::new(0),
        hum_note: AtomicU32::new(0),
        call_gain: AtomicU32::new(0),
        hum_gain: AtomicU32::new(0),
        paused: AtomicBool::new(false),
    });
    ready.update(&game.shell, &game.palette);
    let (mut presses_tx, mut presses_rx) = rtrb::RingBuffer::<accord_plat::Presses>::new(1);
    let (mut edges_tx, mut edges_rx) = rtrb::RingBuffer::<Started>::new(256);
    let r = Arc::clone(&ready);
    let mut presses: Option<accord_plat::Presses> = None;
    let mut edges = [Edge { button: Buttons::NONE, down: false, at_s: 0.0 }; 32];
    let fill: accord_plat::Fill = Box::new(move |out: &mut [f32], first: u64| {
        if presses.is_none() {
            if let Ok(p) = presses_rx.pop() {
                presses = Some(p);
            }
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
                            source: CALL,
                        }));
                    }
                    if e.button == Buttons::R2 {
                        voice.tell(Message::Event(Event {
                            at: first,
                            what: if e.down { What::VoiceOn } else { What::VoiceOff },
                            family: Family::Tone,
                            voice: 0,
                            source: HUM_SOURCE,
                            note: unpack(r.hum_note.load(Ordering::Relaxed)),
                            gain: if e.down { f32::from_bits(r.hum_gain.load(Ordering::Relaxed)) } else { 0.0 },
                            ring: 0.0,
                            dull: 0.0,
                        }));
                    }
                }
                let _ = edges_tx.push(Started { button: e.button.0, down: e.down, sample: first });
            }
        }
        voice.render(out, first);
    });
    let config = Config { headless: false, windowed: a.windowed, ..Config::default() };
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
        Some(p) => match hands::Script::load(p) {
            Ok(s) => Some(s),
            Err(e) => {
                game.log.line(&e);
                return 1;
            }
        },
        None => None,
    };
    let kernel = match plat.presses().filter(|_| script.is_none()) {
        Some(p) => {
            game.log.line(&format!("hands: R1 and R2 read from the kernel on the sound's own thread (/dev/input/event{}), so a call or a hum starts on the buffer after the press", p.event));
            let _ = presses_tx.push(p);
            true
        }
        None => {
            game.log.line("hands: R1 and R2 read with the rest, a frame at a time");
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
    let first = game.shell.chord_message(&game.palette, now);
    game.control.send(first);
    let mut frame: u64 = 0;
    loop {
        let mut input = plat.poll();
        if input.quit || a.frames.is_some_and(|n| frame >= n) {
            break;
        }
        if let Some(s) = script.as_mut() {
            let scripted = s.input(frame);
            input.held |= scripted.held;
            input.pressed |= scripted.pressed;
            input.released |= scripted.released;
        }
        let now = plat.samples_played();
        while let Ok(s) = edges_rx.pop() {
            if !game.bench.open {
                game.shell.edge(Buttons(s.button), s.down, s.sample);
            }
        }
        game.frame(&input, now, kernel);
        ready.paused.store(game.bench.open, Ordering::Relaxed);
        ready.update(&game.shell, &game.palette);
        if frame % 30 == 0 {
            game.reload();
        }
        if frame % 60 == 0 {
            let speaker = !plat.jack();
            if speaker != game.speaker {
                game.speaker = speaker;
                game.control.send(Message::Speaker(speaker));
                game.log.line(if speaker { "the jack: the speaker, so the sound is shaped for it" } else { "the jack: headphones, so the sound has its full range, in stereo" });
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

fn headless(a: &Args, mut game: Game, mut voice: accord_sound::Voice) -> i32 {
    let config = Config { headless: true, ..Config::default() };
    let plat = match Plat::open(&config, Box::new(|_, _| {})) {
        Ok(p) => p,
        Err(e) => {
            game.log.line(&format!("could not open the machine headless: {e}"));
            return 1;
        }
    };
    for line in plat.said.clone() {
        game.log.line(&line);
    }
    let mut draw = match Draw::new(plat.gl(), plat.size()) {
        Ok(d) => d,
        Err(e) => {
            game.log.line(&format!("the light: {e}"));
            return 1;
        }
    };
    let mut script = match &a.hands {
        Some(p) => match hands::Script::load(p) {
            Ok(s) => s,
            Err(e) => {
                game.log.line(&e);
                return 1;
            }
        },
        None => hands::Script::empty(),
    };
    if let Some(d) = &a.dump {
        let _ = std::fs::create_dir_all(d);
    }
    let levels = game.control.levels();
    let mut wav: Vec<f32> = Vec::new();
    let mut buffer = [0.0f32; 256];
    let first = game.shell.chord_message(&game.palette, 0);
    game.control.send(first);
    let frames = a.frames.unwrap_or(900);
    for step in 0..frames {
        let now = step * u64::from(STEP);
        let input = script.input(step);
        game.frame(&input, now, false);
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
        game.draw(&mut draw, now + u64::from(STEP), &levels);
        game.control.tidy();
        if let Some(dir) = &a.dump {
            if step % a.dump_every.max(1) == 0 {
                let path = dir.join(format!("frame-{step:05}.png"));
                if let Err(e) = write_png(&path, &draw) {
                    game.log.line(&format!("{}: {e}", path.display()));
                }
            }
        }
    }
    if let Some(path) = &a.wav {
        if let Err(e) = write_wav(path, &wav) {
            game.log.line(&format!("{}: {e}", path.display()));
        } else {
            game.log.line(&format!("wrote {} ({} s)", path.display(), wav.len() / 2 / RATE as usize));
        }
    }
    game.log.line(&format!("ran {frames} steps headless"));
    0
}

fn write_png(path: &Path, draw: &Draw) -> Result<(), String> {
    let (w, h) = draw.size();
    let pixels = draw.read_pixels();
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().map_err(|e| e.to_string())?.write_image_data(&pixels).map_err(|e| e.to_string())
}

fn write_wav(path: &Path, stereo: &[f32]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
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
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for x in stereo {
        b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, b).map_err(|e| e.to_string())
}
