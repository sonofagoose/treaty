//! Treaty, on Accord: his opening and both evenings (steps A2 and A3), the songbook and the bench,
//! the live loop, and A1's shell on `--shell`.
//! (archive/ROADMAP.md, "Treaty on Accord").
//!
//! Run on the handheld by its launcher. On a laptop, only ever headless:
//! SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy treaty --headless [--frames N] [--dump DIR]
//! [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR]

mod app;
mod bench;
mod book;
mod draw;
mod files;
mod input;
mod keep;
mod record;
mod run;
mod script;
mod shell;
mod voice;

use std::path::PathBuf;

use app::Game;

pub struct Args {
    pub headless: bool,
    pub windowed: bool,
    pub frames: Option<u64>,
    pub dump: Option<PathBuf>,
    pub dump_every: u64,
    pub wav: Option<PathBuf>,
    pub hands: Option<PathBuf>,
    pub content: Option<PathBuf>,
    pub log: Option<PathBuf>,
    /// Keep a take of the hands in this file (`record.rs`), to play back with `--hands`.
    pub record: Option<PathBuf>,
    pub shell: bool,
    pub bot: bool,
    /// Draw every page of the songbook into this folder, and stop.
    pub book: Option<PathBuf>,
    /// The save: read as the game starts and written at the story's turns (`keep.rs`); or read
    /// only, for a take begun from one.
    pub save: Option<PathBuf>,
    pub from: Option<PathBuf>,
}

const USAGE: &str = "treaty [--headless] [--windowed] [--shell] [--bot] [--frames N] [--dump DIR] [--dump-every K] [--wav FILE] [--hands FILE] [--content DIR] [--log FILE] [--record FILE] [--book DIR] [--save FILE] [--from FILE]";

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
        record: None,
        shell: false,
        bot: false,
        book: None,
        save: None,
        from: None,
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
            "--record" => a.record = Some(value("--record")?.into()),
            "--save" => a.save = Some(value("--save")?.into()),
            "--from" => a.from = Some(value("--from")?.into()),
            _ => return Err(format!("not a flag: {arg}\n{USAGE}")),
        }
    }
    Ok(a)
}

fn content_dir(a: &Args) -> PathBuf {
    if let Some(d) = &a.content {
        return d.clone();
    }
    if let Some(beside) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("content")))
        && beside.is_dir()
    {
        return beside;
    }
    PathBuf::from("content")
}

fn main() {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let mut log = app::Log(a.log.as_ref().and_then(|p| std::fs::File::create(p).ok()));
    log.line(&format!("Treaty {}, on Accord", env!("CARGO_PKG_VERSION")));
    let dir = content_dir(&a);
    let (mut game, voice) = match Game::start(dir, a.shell, a.bot, log) {
        Ok(started) => started,
        Err((mut log, e)) => {
            log.line(&e);
            std::process::exit(1);
        }
    };
    game.keep = keep::Keep::at(a.save.clone());
    if let Some(path) = a.from.as_ref().or(a.save.as_ref()) {
        game.read_save(path, a.from.is_none());
    }
    if let Some(path) = &a.record {
        let build = std::fs::read_to_string("build.txt").unwrap_or_else(|_| "unknown".into());
        let bpm = game.opening.as_ref().map_or(0, |o| o.clock.bpm());
        let header = [
            "a take of Treaty's hands, by the world's step: play it back with --hands".to_string(),
            format!("build {}, {bpm} a minute", build.trim()),
        ];
        match record::Recorder::create(path, &header) {
            Ok(mut r) => {
                r.content(0, &game.content);
                game.record = Some(r);
                game.log.line(&format!("the take: {}", path.display()));
            }
            Err(e) => game.log.line(&format!("no take kept: {e}")),
        }
    }
    let code = if a.headless {
        run::headless(&a, game, voice)
    } else {
        run::live(&a, game, voice)
    };
    std::process::exit(code);
}
