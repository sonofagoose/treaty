//! Treaty, on Accord: his opening and both evenings (steps A2 and A3), the songbook and the bench,
//! the live loop, and A1's shell on `--shell`.
//! (archive/ROADMAP.md, "Treaty on Accord").
//!
//! Run on the handheld by its launcher. On a laptop, only ever headless:
//! SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy treaty --headless [--frames N] [--dump DIR]
//! [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR]

mod bench;
mod book;
mod hands;
mod opening;
mod shell;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use accord_draw::Draw;
use accord_plat::{Buttons, Config, Edge, Input, Plat};
use accord_sound::{Call, Control, Message, Palette, engine};
use accord_world::body::Legs;
use accord_world::opening::{self as scene, Opening};
use accord_world::{Content, Event, Family, RATE, STEP, What};
use sonido_theory::Note;

use bench::{Bench, Did};
use book::{Book, Turned};
use opening::KernelHands;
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
    shell: bool,
    bot: bool,
    /// Draw every page of the songbook into this folder, and stop.
    book: Option<PathBuf>,
}

const USAGE: &str = "treaty [--headless] [--windowed] [--shell] [--bot] [--frames N] [--dump DIR] [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR] [--log FILE] [--book DIR]";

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
        shell: false,
        bot: false,
        book: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| format!("{name} wants a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--headless" => a.headless = true,
            "--windowed" => a.windowed = true,
            "--shell" => a.shell = true,
            "--bot" => a.bot = true,
            "--frames" => {
                a.frames = Some(
                    value("--frames")?
                        .parse()
                        .map_err(|_| "--frames wants a number".to_string())?,
                )
            }
            "--dump" => a.dump = Some(value("--dump")?.into()),
            "--book" => a.book = Some(value("--book")?.into()),
            "--dump-every" => {
                a.dump_every = value("--dump-every")?
                    .parse()
                    .map_err(|_| "--dump-every wants a number".to_string())?
            }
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
    if let Some(beside) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("content")))
    {
        if beside.is_dir() {
            return beside;
        }
    }
    PathBuf::from("content")
}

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
        let hum = palette.hum(0, true, day, HUM_SOURCE);
        self.hum_note.store(pack(hum.note), Ordering::Relaxed);
        self.hum_gain.store(hum.gain.to_bits(), Ordering::Relaxed);
        let call = palette.call(0, root, day, CALL);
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
    /// The opening, unless the shell was asked for.
    opening: Option<Box<Opening>>,
    /// The world's step: the next sixtieth of a second it will take.
    step: u64,
    /// Presses that came between steps, for the next step to take.
    pending: scene::Hands,
    /// The room the sound is in: 0 the shell's, 1 the Garden's.
    room: usize,
    bot: bool,
    bench: Bench,
    book: Book,
    /// The top face held while the book is open: names asked for.
    names: bool,
    /// The world waits while the book or the bench is open: the samples it has waited in all, and
    /// since when it is waiting now.
    paused_total: u64,
    paused_since: Option<u64>,
    control: Control,
    stamp: u64,
    speaker: bool,
    /// Start and Select were held together: their letting go opens nothing.
    both_seen: bool,
    log: Log,
}

impl Game {
    /// Plays from new content: a new palette for the sound, new numbers for the shell.
    fn play_from(&mut self, content: &Content, why: &str) {
        match Palette::from_content(content) {
            Ok(p) => {
                let p = if self.room == 0 {
                    p
                } else {
                    p.in_room(self.room)
                };
                self.palette = p.clone();
                self.control.send(Message::Palette(Box::new(p)));
            }
            Err(e) => self.log.line(&format!(
                "{why}: the palette is not right, so the sound keeps its old one: {e}"
            )),
        }
        self.shell.numbers = bench::numbers_or(content, self.shell.numbers);
        if let Some(o) = self.opening.as_mut() {
            if let Ok(n) = scene::Numbers::from_content(content) {
                o.n = n;
            }
            if let Ok(l) = Legs::from_content(content) {
                o.legs = l;
            }
            o.garden.renew(content);
            if let Ok(sn) = accord_world::spigot::Numbers::from_content(content) {
                o.spigot.n = sn;
            }
            if let Ok(ev) = scene::Evening::from_content(content) {
                o.evening = ev;
            }
            if let Ok(cv) = scene::Cave::from_content(content) {
                o.cave = cv;
            }
        }
    }

    /// The root and the day, for the hands' own sounds.
    fn root_day(&self) -> (Note, Note) {
        match &self.opening {
            Some(o) => (o.call_root(), o.day),
            None => (self.shell.chord().root, self.shell.day()),
        }
    }

    /// The opening's steps due by `now`, each taking the hands; presses go to the first.
    /// The world's own time at the sample `now`: the sound's, less what the world has waited.
    fn world_now(&self, now: u64) -> u64 {
        self.paused_since
            .unwrap_or(now)
            .saturating_sub(self.paused_total)
    }

    /// Whether something is laid over the world, so that it waits.
    fn paused(&self) -> bool {
        self.bench.open || self.book.open
    }

    /// One of the shell's cues, for the book's pages.
    fn cue(&mut self, c: accord_sound::Cue, now: u64) {
        let day = self.shell.day();
        self.control
            .send(Message::Event(self.palette.cue(c, now, day, shell::SHELL)));
    }

    fn steps(&mut self, hands: scene::Hands, now: u64) {
        let Some(mut o) = self.opening.take() else {
            return;
        };
        // the world's own time: what it waited while a page or the bench lay over it is not its
        let now = now.saturating_sub(self.paused_total);
        // every press waits for a step to take it: a frame can come with no step due
        self.pending = self.pending.then(hands);
        let due = now / u64::from(STEP) + 1;
        let before = o.phase;
        let (rung_before, flowing_before, cell_before) =
            (o.spigot.rung, o.spigot.flowing, o.garden.cell);
        let mut asked = Vec::new();
        while self.step < due {
            // the bot plays, and hands still count: a press of a person's or a script's is taken with its
            let h = if self.bot {
                self.pending
                    .then(opening::bot(&o, self.step * u64::from(STEP), self.step))
            } else {
                self.pending
            };
            o.step(&h, self.step * u64::from(STEP), &mut asked);
            self.pending = self.pending.held();
            self.step += 1;
        }
        if o.phase != before {
            self.log.line(&format!(
                "the opening: {:?}, at {:.1} s",
                o.phase,
                now as f64 / f64::from(RATE)
            ));
        }
        if o.garden.cell != cell_before {
            self.log.line(&format!(
                "the chord: {}, at {:.1} s",
                book::chord_name(o.garden.cell),
                now as f64 / f64::from(RATE)
            ));
        }
        if o.spigot.rung != rung_before {
            self.log.line(&format!(
                "the spigot: rung {} of its ladder, at {:.1} s",
                o.spigot.rung,
                now as f64 / f64::from(RATE)
            ));
        }
        if o.spigot.flowing && !flowing_before {
            self.log.line(&format!(
                "the spigot: the third is found and the water comes, at {:.1} s",
                now as f64 / f64::from(RATE)
            ));
        }
        if let Some(which) = asked.iter().rev().find_map(|s| {
            if let scene::Sound::Room { which } = s {
                Some(*which)
            } else {
                None
            }
        }) {
            self.room = which;
        }
        // the world's times made the sound's again
        let asked: Vec<scene::Sound> = asked
            .into_iter()
            .map(|s| s.later(self.paused_total))
            .collect();
        let mut messages = Vec::new();
        opening::sounds(&o, &asked, &mut self.palette, &mut messages);
        for m in messages {
            self.control.send(m);
        }
        self.opening = Some(o);
    }

    fn frame(&mut self, input: &Input, now: u64, kernel: bool) {
        // Start and Select held together quit; let go alone, Start opens the songbook and Select
        // the bench (in the shell, which has no songbook, Start opens the bench too), and either
        // closes what is open. The world waits while either is open.
        if input.held.has(Buttons::START) && input.held.has(Buttons::SELECT) {
            self.both_seen = true;
        }
        let start = input.released.has(Buttons::START) && !self.both_seen;
        let select = input.released.has(Buttons::SELECT) && !self.both_seen;
        if !input.held.has(Buttons::START) && !input.held.has(Buttons::SELECT) {
            self.both_seen = false;
        }
        let paused_before = self.paused();
        let secs = now as f64 / f64::from(RATE);
        if start || select {
            if self.bench.open {
                self.bench.open = false;
                let content = self.content.clone();
                self.play_from(&content, "the bench closed");
            } else if self.book.open {
                self.book.open = false;
                self.cue(accord_sound::Cue::Back, now);
                if select {
                    self.bench.open();
                }
            } else if start && self.opening.is_some() {
                if let Some(o) = self.opening.as_deref() {
                    self.book.open(o, secs);
                }
                self.cue(accord_sound::Cue::Confirm, now);
            } else {
                self.bench.open();
            }
        }
        self.mark_pause(paused_before, now, input);
        let paused_before = self.paused();
        self.names = false;
        if self.bench.open {
            let day = self.shell.day();
            match self.bench.input(
                input,
                &mut self.content,
                &self.palette,
                day,
                now,
                &mut self.control,
            ) {
                Did::Changed(c) => self.play_from(&c, "the bench"),
                Did::Closed => {
                    let content = self.content.clone();
                    self.play_from(&content, "the bench closed");
                }
                Did::Nothing => {}
            }
        } else if self.book.open {
            self.names = input.held.has(Buttons::TOP);
            let turned = match self.opening.as_deref() {
                Some(o) => self.book.input(input, o, secs),
                None => Turned::Closed,
            };
            match turned {
                Turned::Page => self.cue(accord_sound::Cue::Move, now),
                Turned::Closed => {
                    self.book.open = false;
                    self.cue(accord_sound::Cue::Back, now);
                }
                Turned::Nothing => {}
            }
        } else if self.opening.is_some() {
            self.steps(opening::hands(input, false).without_kernel(kernel), now);
        } else {
            self.shell
                .input(input, now, kernel, &self.palette, &mut self.control);
        }
        self.mark_pause(paused_before, now, input);
    }

    /// The world waits while anything lies over it, from the moment it opens to the moment it
    /// closes: counted as soon as either happens, so that no step is taken in the waiting.
    fn mark_pause(&mut self, before: bool, now: u64, input: &Input) {
        let secs = now as f64 / f64::from(RATE);
        let paused_now = self.paused();
        if paused_now && !before {
            self.paused_since = Some(now);
            let what = if self.book.open {
                "the songbook"
            } else {
                "the bench"
            };
            self.log
                .line(&format!("{what} opened, at {secs:.1} s: the world waits"));
        }
        if !paused_now && before {
            if let Some(since) = self.paused_since.take() {
                self.paused_total += now.saturating_sub(since);
                self.log.line(&format!(
                    "closed, at {secs:.1} s: the world waited {:.1} s",
                    now.saturating_sub(since) as f64 / f64::from(RATE)
                ));
            }
            // what was let go while the world waited, it is told now: a hum held into the book
            // and released there ends, and so does a wheel
            if let Some(o) = self.opening.as_deref() {
                if !self.bot {
                    self.pending.hum_up |= o.humming && !input.held.has(Buttons::R2);
                    self.pending.wheel_up |=
                        o.wheel_since.is_some() && !input.held.has(Buttons::R1);
                }
            }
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
            Err(e) => self
                .log
                .line(&format!("content changed but does not read: {e}")),
        }
    }

    fn draw(&mut self, d: &mut Draw, now: u64, levels: &accord_sound::Levels) {
        d.keep = self.shell.numbers.afterglow;
        d.begin();
        d.set_camera(None);
        if self.bench.open {
            self.bench.draw(d, &self.content);
        } else if let Some(o) = &self.opening {
            // the world as it waits, dim behind the songbook's page when it is open
            let world = self.world_now(now);
            d.dim = if self.book.open { 0.06 } else { 1.0 };
            opening::draw(o, d, world, levels, !self.book.open);
            d.dim = 1.0;
            if self.book.open {
                d.set_camera(None);
                self.book
                    .draw(d, o, now as f64 / f64::from(RATE), self.names);
            }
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
    log.line(&format!(
        "Treaty, on Accord (step A3), {}",
        env!("CARGO_PKG_VERSION")
    ));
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
    log.line(&format!(
        "content: {} ({} numbers on the bench)",
        dir.display(),
        content.numbers().len()
    ));
    let opening = if a.shell {
        None
    } else {
        match (
            scene::Numbers::from_content(&content),
            Legs::from_content(&content),
        ) {
            (Ok(n), Ok(l)) => match accord_world::garden::Garden::from_content(&content) {
                Ok(g) => match accord_world::spigot::Numbers::from_content(&content) {
                    Ok(sn) => match scene::Evening::from_content(&content) {
                        Ok(ev) => match scene::Cave::from_content(&content) {
                            Ok(cv) => Some(Box::new(Opening::new(
                                n,
                                l,
                                g,
                                accord_world::spigot::Spigot::new(sn),
                                ev,
                                cv,
                                0,
                            ))),
                            Err(e) => {
                                log.line(&format!("the cave: {e}"));
                                std::process::exit(1);
                            }
                        },
                        Err(e) => {
                            log.line(&format!("the evening: {e}"));
                            std::process::exit(1);
                        }
                    },
                    Err(e) => {
                        log.line(&format!("the spigot: {e}"));
                        std::process::exit(1);
                    }
                },
                Err(e) => {
                    log.line(&format!("the Garden: {e}"));
                    std::process::exit(1);
                }
            },
            (Err(e), _) | (_, Err(e)) => {
                log.line(&format!("the opening: {e}"));
                std::process::exit(1);
            }
        }
    };
    let (control, voice) = engine(RATE, palette.clone());
    let game = Game {
        opening,
        step: 0,
        pending: scene::Hands::default(),
        room: 0,
        bot: a.bot,
        stamp: Content::stamp(&dir),
        dir,
        content,
        palette,
        shell: Shell::new(numbers),
        bench: Bench::default(),
        book: Book::default(),
        names: false,
        paused_total: 0,
        paused_since: None,
        control,
        speaker: true,
        both_seen: false,
        log,
    };
    let code = if a.headless {
        headless(&a, game, voice)
    } else {
        live(&a, game, voice)
    };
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
                            what: if e.down {
                                What::VoiceOn
                            } else {
                                What::VoiceOff
                            },
                            family: Family::Tone,
                            voice: 0,
                            source: HUM_SOURCE,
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
        Some(p) => match hands::Script::load(p) {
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
            let scripted = s.input(frame);
            input.held |= scripted.held;
            input.pressed |= scripted.pressed;
            input.released |= scripted.released;
        }
        let now = plat.samples_played();
        while let Ok(s) = edges_rx.pop() {
            if game.bench.open || game.book.open {
                continue;
            }
            if game.opening.is_some() {
                let b = Buttons(s.button);
                // the sample the press was read at, in the world's time: it is judged by that
                let at = s.sample.saturating_sub(game.paused_total);
                let p = &mut game.pending;
                if b == Buttons::R1 && s.down {
                    p.call = true;
                    p.call_at = p.call_at.or(Some(at));
                }
                if b == Buttons::R2 && s.down {
                    p.hum_down = true;
                    p.hum_at = p.hum_at.or(Some(at));
                }
                p.hum_up |= b == Buttons::R2 && !s.down;
                if b == Buttons::R2 {
                    p.hum_held = s.down;
                }
                p.sounded = true;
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
        if frame % 30 == 0 {
            game.reload();
        }
        if frame % 60 == 0 {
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

fn headless(a: &Args, mut game: Game, mut voice: accord_sound::Voice) -> i32 {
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
    if game.opening.is_none() {
        let first = game.shell.chord_message(&game.palette, 0);
        game.control.send(first);
    }
    // with --book and no --frames, the songbook is drawn as the opening starts
    let frames = a.frames.unwrap_or(if a.book.is_some() { 0 } else { 900 });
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
    if let Some(dir) = &a.book {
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
                opening::draw(o, &mut draw, frames * u64::from(STEP), &levels, false);
                draw.dim = 1.0;
                draw.set_camera(None);
                book::leaf(&mut draw, o, l, 1.3, names, Some(whole));
                draw.end();
                let path = dir.join(format!("book-{k:02}-{}-{how}.png", book::file_name(l)));
                if let Err(e) = write_png(&path, &draw) {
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
        if let Err(e) = write_wav(path, &wav) {
            game.log.line(&format!("{}: {e}", path.display()));
        } else {
            game.log.line(&format!(
                "wrote {} ({} s)",
                path.display(),
                wav.len() / 2 / RATE as usize
            ));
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
    enc.write_header()
        .map_err(|e| e.to_string())?
        .write_image_data(&pixels)
        .map_err(|e| e.to_string())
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
