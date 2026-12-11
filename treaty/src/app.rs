//! The game a frame works on, live or headless: the play, the shell, the songbook and the bench
//! over it, the waiting world, the reload, and the log.

use std::io::Write;
use std::path::PathBuf;

use accord_draw::Draw;
use accord_plat::{Buttons, Input};
use accord_sound::{Control, Message, Palette};
use accord_world::body::Face;
use accord_world::{Content, RATE, STEP};
use sonido_theory::Note;
use treaty_play::{Hands, Play, Sound};

use crate::bench::{self, Bench, Did};
use crate::book::{Book, Turned};
use crate::input::{self, KernelHands};
use crate::shell::Shell;
use crate::{draw, voice};
use treaty_play::Source;

/// How high and how far each of Hum's jumps goes, at home and on the lift's chord, for the log.
fn reach_lines(o: &Play) -> [String; 2] {
    [
        o.hum.moves.reach_line(1.0),
        o.hum.moves.reach_line(o.harmony.faces.lift_pull),
    ]
}

/// Lines to standard error and to the session's log.
pub struct Log(pub Option<std::fs::File>);

impl Log {
    pub fn line(&mut self, s: &str) {
        eprintln!("{s}");
        if let Some(f) = &mut self.0 {
            let _ = writeln!(f, "{s}");
        }
    }
}

/// Everything a frame works on, live or headless.
pub struct Game {
    pub dir: PathBuf,
    pub content: Content,
    pub palette: Palette,
    pub shell: Shell,
    /// The opening, unless the shell was asked for.
    pub opening: Option<Box<Play>>,
    /// The world's step: the next sixtieth of a second it will take.
    pub step: u64,
    /// Presses that came between steps, for the next step to take.
    pub pending: Hands,
    /// The room the sound is in, by its name; none: the palette's own start.
    pub room: Option<String>,
    pub bot: bool,
    pub bench: Bench,
    pub book: Book,
    /// The top face held while the book is open: names asked for.
    pub names: bool,
    /// The world waits while the book or the bench is open: the samples it has waited in all, and
    /// since when it is waiting now.
    pub paused_total: u64,
    pub paused_since: Option<u64>,
    pub control: Control,
    pub stamp: u64,
    pub speaker: bool,
    /// Start and Select were held together: their letting go opens nothing.
    pub both_seen: bool,
    pub log: Log,
    /// The take of this session's hands, if one is being kept.
    pub record: Option<crate::record::Recorder>,
    /// Where the save is kept, if anywhere (`keep.rs`).
    pub keep: crate::keep::Keep,
}

impl Game {
    /// A game from the content in `dir`: the opening, or the shell alone; and the sound engine's
    /// voice for the loop to render. What does not read comes back with the log, to say so.
    pub fn start(
        dir: PathBuf,
        shell: bool,
        bot: bool,
        mut log: Log,
    ) -> Result<(Game, accord_sound::Voice), (Log, String)> {
        let content = match Content::load(&dir) {
            Ok(c) => c,
            Err(e) => return Err((log, format!("content: {e}"))),
        };
        let palette = match Palette::from_content(&content) {
            Ok(p) => p,
            Err(e) => return Err((log, format!("the palette: {e}"))),
        };
        let numbers = match crate::shell::Numbers::from_content(&content) {
            Ok(n) => n,
            Err(e) => return Err((log, format!("the shell: {e}"))),
        };
        log.line(&format!(
            "content: {} ({} numbers on the bench)",
            dir.display(),
            content.numbers().len()
        ));
        for key in content.orphans() {
            log.line(&format!(
                "hand.toml: {key} names no number now: kept, and skipped"
            ));
        }
        let opening = if shell {
            None
        } else {
            match Play::from_content(&content, 0) {
                Ok(p) => {
                    log.line(&format!("the clock: {} a minute", p.clock.bpm()));
                    for line in reach_lines(&p) {
                        log.line(&line);
                    }
                    Some(Box::new(p))
                }
                Err(e) => return Err((log, e)),
            }
        };
        let (control, voice) = accord_sound::engine(RATE, palette.clone());
        let game = Game {
            opening,
            step: 0,
            pending: Hands::default(),
            room: None,
            bot,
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
            record: None,
            keep: crate::keep::Keep::at(None),
        };
        Ok((game, voice))
    }

    /// Plays from new content: a new palette for the sound, new numbers for the shell.
    pub fn play_from(&mut self, content: &Content, why: &str) {
        match Palette::from_content(content) {
            Ok(p) => {
                let p = match &self.room {
                    Some(name) => p.in_room(name).unwrap_or(p),
                    None => p,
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
            let was = o.hum.moves.clone();
            o.renew(content);
            if o.hum.moves != was {
                for line in reach_lines(o) {
                    self.log.line(&line);
                }
            }
        }
        if let Some(r) = self.record.as_mut() {
            r.content(self.step, content);
        }
    }

    /// R1 or R2 as the sound thread read it, `at` in the world's samples: the play judges it by that
    /// sample, not by the step that takes it.
    pub fn kernel_edge(&mut self, b: Buttons, down: bool, at: u64) {
        if let Some(r) = self.record.as_mut() {
            r.stamped(self.step, b, down, at);
        }
        let p = &mut self.pending;
        if b == Buttons::R1 && down {
            p.call = true;
            p.call_at = p.call_at.or(Some(at));
        }
        if b == Buttons::R2 && down {
            p.hum_down = true;
            p.hum_at = p.hum_at.or(Some(at));
        }
        p.hum_up |= b == Buttons::R2 && !down;
        if b == Buttons::R2 && !down {
            p.hum_up_at = p.hum_up_at.or(Some(at));
        }
        if b == Buttons::R2 {
            p.hum_held = down;
        }
        p.sounded = true;
    }

    /// The root and the day, for the hands' own sounds.
    pub fn root_day(&self) -> (Note, Note) {
        match &self.opening {
            Some(o) => (o.call_root(), o.chords.day),
            None => (self.shell.chord().root, self.shell.day()),
        }
    }

    /// The opening's steps due by `now`, each taking the hands; presses go to the first.
    /// The world's own time at the sample `now`: the sound's, less what the world has waited.
    pub fn world_now(&self, now: u64) -> u64 {
        self.paused_since
            .unwrap_or(now)
            .saturating_sub(self.paused_total)
    }

    /// Whether something is laid over the world, so that it waits.
    pub fn paused(&self) -> bool {
        self.bench.open || self.book.open
    }

    /// One of the shell's cues, for the book's pages.
    pub fn cue(&mut self, c: accord_sound::Cue, now: u64) {
        let day = self.shell.day();
        self.control.send(Message::Event(self.palette.cue(
            c,
            now,
            day,
            Source::Shell.id(),
        )));
    }

    pub fn steps(&mut self, hands: Hands, now: u64) {
        let Some(mut o) = self.opening.take() else {
            return;
        };
        // the world's own time: what it waited while a page or the bench lay over it is not its
        let now = now.saturating_sub(self.paused_total);
        // every press waits for a step to take it: a frame can come with no step due
        self.pending = self.pending.then(hands);
        let due = now / u64::from(STEP) + 1;
        let before = o.act;
        let (flowing_before, cell_before) = (o.spigot.flowing, o.harmony.cell);
        let mut asked = Vec::new();
        while self.step < due {
            // the bot plays, and hands still count: a press of a person's or a script's is taken with its
            let h = if self.bot {
                self.pending.then(treaty_play::bot::hands(
                    &o,
                    self.step * u64::from(STEP),
                    self.step,
                ))
            } else {
                self.pending
            };
            o.step(&h, self.step * u64::from(STEP), &mut asked);
            self.pending = self.pending.held();
            self.step += 1;
        }
        if o.act != before {
            self.log.line(&format!(
                "the opening: {}, at {:.1} s",
                o.act.name(),
                now as f64 / f64::from(RATE)
            ));
        }
        if o.harmony.cell != cell_before {
            self.log.line(&format!(
                "the chord: {}, at {:.1} s",
                o.harmony.cell.name(),
                now as f64 / f64::from(RATE)
            ));
        }
        if o.spigot.flowing && !flowing_before {
            self.log.line(&format!(
                "the spigot: the third is found and the water comes, at {:.1} s",
                now as f64 / f64::from(RATE)
            ));
        }
        for line in o.told.drain(..) {
            self.log.line(&line);
        }
        if let Some(which) = asked.iter().rev().find_map(|s| {
            if let Sound::Room(name) = s {
                Some(name.clone())
            } else {
                None
            }
        }) {
            self.room = Some(which);
        }
        // the world's times made the sound's again
        let asked: Vec<Sound> = asked
            .into_iter()
            .map(|s| s.later(self.paused_total))
            .collect();
        let mut messages = Vec::new();
        voice::sounds(&o, &asked, &mut self.palette, &mut messages);
        for m in messages {
            self.control.send(m);
        }
        self.opening = Some(o);
        self.keep_save();
    }

    pub fn frame(&mut self, input: &Input, now: u64, kernel: bool) {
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
                Did::FromTheDark => self.begin_again(),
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
            if let Some(r) = self.record.as_mut() {
                r.input(self.step, input);
            }
            if input.pressed.has(Buttons::L3) {
                // a moment he asked to be looked at: in the log, and in the take
                if let Some(r) = self.record.as_mut() {
                    r.mark(self.step);
                }
                self.log.line(&format!(
                    "a mark, at step {} ({:.1} s)",
                    self.step,
                    self.step as f64 * f64::from(STEP) / f64::from(RATE)
                ));
            }
            let dodge_on = self
                .opening
                .as_deref()
                .map_or(Face::Right, |o| o.combat.n.dodge.on);
            self.steps(
                input::hands(input, false, dodge_on).without_kernel(kernel),
                now,
            );
        } else {
            self.shell
                .input(input, now, kernel, &self.palette, &mut self.control);
        }
        self.mark_pause(paused_before, now, input);
    }

    /// The world waits while anything lies over it, from the moment it opens to the moment it
    /// closes: counted as soon as either happens, so that no step is taken in the waiting.
    pub fn mark_pause(&mut self, before: bool, now: u64, input: &Input) {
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
            if let Some(o) = self.opening.as_deref()
                && !self.bot
            {
                self.pending.hum_up |= o.voice.humming && !input.held.has(Buttons::R2);
                self.pending.wheel_up |=
                    o.chords.wheel_since.is_some() && !input.held.has(Buttons::R1);
            }
        }
    }

    /// Every half second: has content/ changed? Then play from it, without a restart.
    pub fn reload(&mut self) {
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

    pub fn draw(&mut self, d: &mut Draw, now: u64, levels: &accord_sound::Levels) {
        d.keep = self.shell.numbers.afterglow;
        d.begin();
        d.set_camera(None);
        if self.bench.open {
            self.bench.draw(d, &self.content);
        } else if let Some(o) = &self.opening {
            // the world as it waits, dim behind the songbook's page when it is open
            let world = self.world_now(now);
            d.dim = if self.book.open { 0.06 } else { 1.0 };
            draw::scene(o, d, world, levels, !self.book.open);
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
