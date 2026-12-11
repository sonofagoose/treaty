//! The engine: [`Control`] on the main thread, [`Voice`] on the sound thread.
//!
//! Everything the sound thread uses is made in [`engine`]. After that the sound thread never asks
//! for memory, never frees and never waits: messages and palettes cross in wait-free rings, a room
//! whose size changes is built on the main thread, and what the sound thread lets go of is handed
//! back to the main thread to drop ([`Control::tidy`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use accord_world::{Event, What};
use rtrb::{Consumer, Producer, RingBuffer};
use sonido_core::{
    AllpassFilter, Biquad, CombFilter, Effect, StateVariableFilter, SvfOutput, TruePeakLimiter,
    highpass_coefficients,
};
use sonido_synth::{AdsrEnvelope, EnvelopeState, ModalBank, Oscillator, OscillatorWaveform};
use sonido_theory::{Note, Role, Voicing};

mod band;
mod mix;
mod play;
mod voices;
mod warmth;

pub use voices::Room;
use voices::{HeldTone, Pad, Sung};

use crate::message::{BandNote, Call, Droplet, Held, Message, STREAMS, Stream};
use crate::palette::{
    ChordShape, MOST_COMBS, MOST_PASSES, Open, PARTS, Palette, RoomFrame, RoomKind, RoomShape,
    VoiceShape, family_index,
};
use crate::partials;
use crate::struck::{self, Struck};

/// Struck voices: calls, things, drops and the shell's cues share them, round robin.
/// How long a room left behind rings out, in seconds: the longest room falls 60 dB in this.
const RING_OUT_SECONDS: f32 = 5.0;
const STRUCK: usize = 48;
/// Voices of the chord held under, its ground among them.
const PADS: usize = 8;
/// Sung voices: Hum and Drip.
const SUNG: usize = 2;
/// Held tones: standing water, a pipe sounding.
const TONES: usize = 16;
/// Level slots for the light: one for every voice, and one for each of the band's parts.
const SLOTS: usize = STRUCK + PADS + SUNG + TONES + PARTS;
/// The most samples rendered in one piece.
const CHUNK: usize = 256;
/// Messages stamped with a later sample, waiting for it.
const PENDING: usize = 64;

/// `note`'s hertz in twelve-tone equal temperament over C4 at `c4_hz`.
pub(crate) fn equal_hz(c4_hz: f32, note: Note) -> f32 {
    (f64::from(c4_hz) * libm::exp2(note.equal_cents() / 1200.0)) as f32
}

/// Whether two notes sound the same in equal temperament: 5/4 and 81/64 are both E.
pub(crate) fn same_pitch(a: Note, b: Note) -> bool {
    (a.equal_cents() - b.equal_cents()).abs() < 0.5
}

fn pack(source: u32, level: f32) -> u64 {
    (u64::from(source) << 32) | u64::from(level.to_bits())
}

/// The level of every voice, as the sound thread last left it, for the light to follow.
#[derive(Clone)]
pub struct Levels {
    slots: Arc<[AtomicU64; SLOTS]>,
}

impl Levels {
    fn new() -> Levels {
        Levels {
            slots: Arc::new(std::array::from_fn(|_| AtomicU64::new(0))),
        }
    }

    /// The loudest voice of `source` now, about 0 to 1; 0 when nothing of it sounds.
    #[must_use]
    pub fn get(&self, source: u32) -> f32 {
        let mut most = 0.0f32;
        for slot in self.slots.iter() {
            let v = slot.load(Ordering::Relaxed);
            if (v >> 32) as u32 == source {
                most = most.max(f32::from_bits(v as u32));
            }
        }
        most
    }

    fn set(&self, slot: usize, source: u32, level: f32) {
        self.slots[slot].store(pack(source, level), Ordering::Relaxed);
    }
}

/// A message stamped with a sample, waiting for it.
#[derive(Clone, Copy)]
enum Timed {
    Event(Event),
    Call(Call),
    Chord(Held),
    Drop(Droplet),
    Band(BandNote),
}

impl Timed {
    fn at(&self) -> u64 {
        match self {
            Timed::Event(e) => e.at,
            Timed::Call(c) => c.at,
            Timed::Chord(h) => h.at,
            Timed::Drop(d) => d.at,
            Timed::Band(b) => b.at,
        }
    }
}

/// The main thread's side: what it tells the sound.
pub struct Control {
    tx: Producer<Message>,
    back: Consumer<Box<Palette>>,
    rooms: Producer<Box<Room>>,
    rooms_back: Consumer<Box<Room>>,
    room_frame: RoomFrame,
    levels: Levels,
}

impl Control {
    /// Tells the sound something. False if the ring is full and it was not sent.
    pub fn send(&mut self, m: Message) -> bool {
        if let Message::Palette(p) = &m {
            let frame = p.room.frame();
            if frame != self.room_frame {
                if self.rooms.push(Box::new(Room::new(&p.room))).is_err() {
                    return false;
                }
                self.room_frame = frame;
            }
        }
        self.tx.push(m).is_ok()
    }

    /// Drops what the sound thread handed back, so that it never frees memory itself.
    pub fn tidy(&mut self) {
        while self.back.pop().is_ok() {}
        while self.rooms_back.pop().is_ok() {}
    }

    /// The voices' levels, for the light.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.levels.clone()
    }
}

/// The sound thread's side: it renders.
pub struct Voice {
    rate: f32,
    rx: Consumer<Message>,
    back: Producer<Box<Palette>>,
    rooms: Consumer<Box<Room>>,
    rooms_back: Producer<Box<Room>>,
    palette: Box<Palette>,
    owed_palette: Option<Box<Palette>>,
    owed_room: Option<Box<Room>>,
    /// The room just left, ringing out with nothing more sent to it: its wet level, and how many
    /// samples it has left before it is handed back.
    leaving: Option<Box<Room>>,
    leaving_wet: f32,
    leaving_left: u32,
    speaker: bool,
    told_open: Open,
    pending: [Option<Timed>; PENDING],
    waiting: usize,
    struck: Box<[Struck; STRUCK]>,
    next_struck: usize,
    strikes: u32,
    sung: [Sung; SUNG],
    bus_dc: f32,
    pads: [Pad; PADS],
    chord_source: u32,
    tones: [HeldTone; TONES],
    room: Box<Room>,
    high_pass: Biquad,
    limiter: TruePeakLimiter<48>,
    streams: [[f32; CHUNK]; STREAMS],
    chord: [[f32; CHUNK]; 2],
    levels: Levels,
    warmth: warmth::Warmth,
    /// What is struck rings this many times as long, as time thickens.
    stretch: f32,
    band: band::Band,
    /// The band's piece, stereo, and what of it goes to the room.
    band_dry: [[f32; CHUNK]; 2],
    band_send: [f32; CHUNK],
    /// The clock at the piece being rendered.
    now: u64,
}

/// Makes the engine: its main-thread side and its sound-thread side, with every voice it will ever
/// use. Call it on the main thread; move the [`Voice`] to the sound thread.
#[must_use]
pub fn engine(rate: u32, palette: Palette) -> (Control, Voice) {
    let rate = rate as f32;
    let (tx, rx) = RingBuffer::new(256);
    let (back_tx, back) = RingBuffer::new(8);
    let (rooms_tx, rooms_rx) = RingBuffer::new(4);
    let (rooms_back_tx, rooms_back) = RingBuffer::new(4);
    let levels = Levels::new();
    let room = Box::new(Room::new(&palette.room));
    let room_frame = room.frame;
    let mut high_pass = Biquad::new();
    let c = highpass_coefficients(palette.floor.cut_hz, core::f32::consts::FRAC_1_SQRT_2, rate);
    high_pass.set_coefficients(c.0, c.1, c.2, c.3, c.4, c.5);
    let limiter = TruePeakLimiter::new(rate, palette.limit.ceiling_db, palette.limit.release_ms);
    let speaker = true;
    let mut sung = [
        Sung::new(rate, 0x1234_5678, palette.voice.sings[0]),
        Sung::new(rate, 0x8765_4321, palette.voice.sings[1]),
    ];
    for s in &mut sung {
        s.tune(&palette.voice, speaker, rate);
    }
    let voice = Voice {
        rate,
        rx,
        back: back_tx,
        rooms: rooms_rx,
        rooms_back: rooms_back_tx,
        palette: Box::new(palette.clone()),
        owed_palette: None,
        owed_room: None,
        leaving: None,
        leaving_wet: 0.0,
        leaving_left: 0,
        speaker,
        told_open: Open::default(),
        pending: [None; PENDING],
        waiting: 0,
        struck: Box::new(std::array::from_fn(|_| Struck::new(rate))),
        next_struck: 0,
        strikes: 0,
        sung,
        bus_dc: 0.0,
        pads: std::array::from_fn(|_| Pad::new(rate)),
        chord_source: 0,
        tones: [HeldTone::SILENT; TONES],
        room,
        high_pass,
        limiter,
        streams: [[0.0; CHUNK]; STREAMS],
        chord: [[0.0; CHUNK]; 2],
        levels: levels.clone(),
        warmth: warmth::Warmth::new(rate),
        stretch: 1.0,
        band: band::Band::new(rate, &palette.band),
        band_dry: [[0.0; CHUNK]; 2],
        band_send: [0.0; CHUNK],
        now: 0,
    };
    let control = Control {
        tx,
        back,
        rooms: rooms_tx,
        rooms_back,
        room_frame,
        levels,
    };
    (control, voice)
}

impl Voice {
    /// A note's hertz, in twelve-tone equal temperament: the note's own step of the twelve, in the
    /// octave it truly is in, over C4. The only place a note becomes hertz.
    pub(crate) fn hz(&self, note: Note) -> f32 {
        equal_hz(self.palette.c4_hz, note)
    }

    fn open(&self) -> Open {
        self.palette.open.or(self.told_open)
    }

    /// Fills `out`, interleaved stereo; `first_sample` is the clock at its first frame.
    pub fn render(&mut self, out: &mut [f32], first_sample: u64) {
        self.take_messages();
        let frames = out.len() / 2;
        let mut done = 0;
        while done < frames {
            let now = first_sample + done as u64;
            while self.waiting > 0 && self.pending[0].is_some_and(|t| t.at() <= now) {
                let t = self.pop();
                self.apply(t);
            }
            let mut n = (frames - done).min(CHUNK);
            if let Some(t) = self.pending[0]
                && self.waiting > 0
            {
                n = n.min(usize::try_from(t.at() - now).unwrap_or(n).max(1));
            }
            self.now = now;
            self.render_piece(&mut out[done * 2..(done + n) * 2]);
            done += n;
        }
        self.publish();
    }

    fn take_messages(&mut self) {
        if let Some(p) = self.owed_palette.take()
            && let Err(rtrb::PushError::Full(p)) = self.back.push(p)
        {
            self.owed_palette = Some(p);
        }
        if let Some(r) = self.owed_room.take()
            && let Err(rtrb::PushError::Full(r)) = self.rooms_back.push(r)
        {
            self.owed_room = Some(r);
        }
        while let Ok(m) = self.rx.pop() {
            self.handle(m);
        }
    }

    /// Tells the engine something from the sound thread itself, as if it had come through the
    /// ring: the hands' own sounds start here, at the press, before the buffer is rendered.
    pub fn tell(&mut self, m: Message) {
        self.handle(m);
    }

    fn handle(&mut self, m: Message) {
        {
            match m {
                Message::Palette(p) => self.new_palette(p),
                Message::Speaker(on) => {
                    if on != self.speaker {
                        self.speaker = on;
                        let rate = self.rate;
                        for s in &mut self.sung {
                            s.tune(&self.palette.voice, on, rate);
                        }
                    }
                }
                Message::Open(o) => self.told_open = o,
                Message::Feel(f) => {
                    self.warmth.set(f);
                    self.stretch = f.stretch.max(1.0);
                }
                Message::Event(e) => self.wait(Timed::Event(e)),
                Message::Call(c) => self.wait(Timed::Call(c)),
                Message::Chord(h) => self.wait(Timed::Chord(h)),
                Message::Drop(d) => self.wait(Timed::Drop(d)),
                Message::Band(b) => self.wait(Timed::Band(b)),
            }
        }
    }

    fn new_palette(&mut self, p: Box<Palette>) {
        let old_wet = self.palette.room.wet;
        let old = std::mem::replace(&mut self.palette, p);
        if self.owed_palette.is_none() {
            if let Err(rtrb::PushError::Full(old)) = self.back.push(old) {
                self.owed_palette = Some(old);
            }
        } else {
            // Two palettes in one buffer with the ring full: keep the newer one owed. This one is
            // kept alive inside the engine until the ring frees, never freed here.
            std::mem::forget(old);
        }
        if let Ok(room) = self.rooms.pop() {
            // the room left behind rings out on its own, so that a tail is never cut; one still
            // ringing out from before is handed back
            let old = std::mem::replace(&mut self.room, room);
            if let Some(older) = self.leaving.replace(old) {
                self.give_back(older);
            }
            self.leaving_wet = old_wet;
            self.leaving_left = (RING_OUT_SECONDS * self.rate) as u32;
        }
        self.room.tune(&self.palette.room);
        let c = highpass_coefficients(
            self.palette.floor.cut_hz,
            core::f32::consts::FRAC_1_SQRT_2,
            self.rate,
        );
        self.high_pass
            .set_coefficients(c.0, c.1, c.2, c.3, c.4, c.5);
        let rate = self.rate;
        for (k, s) in self.sung.iter_mut().enumerate() {
            s.vowel = self.palette.voice.sings[k];
            s.tune(&self.palette.voice, self.speaker, rate);
        }
        self.band.tune(&self.palette.band);
    }

    /// Hands a room back to be dropped on the main thread; owed if the way back is full.
    fn give_back(&mut self, r: Box<Room>) {
        if let Err(rtrb::PushError::Full(r)) = self.rooms_back.push(r)
            && let Some(owed) = self.owed_room.replace(r)
        {
            // Two rooms owed with the way back full: kept alive, never freed here.
            std::mem::forget(owed);
        }
    }

    fn wait(&mut self, t: Timed) {
        if self.waiting == PENDING {
            let first = self.pop();
            self.apply(first);
        }
        let mut at = self.waiting;
        while at > 0 && self.pending[at - 1].is_some_and(|p| p.at() > t.at()) {
            self.pending[at] = self.pending[at - 1];
            at -= 1;
        }
        self.pending[at] = Some(t);
        self.waiting += 1;
    }

    fn pop(&mut self) -> Timed {
        let first = self.pending[0].take();
        for k in 1..self.waiting {
            self.pending[k - 1] = self.pending[k];
        }
        self.waiting -= 1;
        self.pending[self.waiting] = None;
        first.unwrap_or(Timed::Event(Event {
            at: 0,
            what: What::Tone,
            family: accord_world::Family::Tone,
            voice: 0,
            source: 0,
            note: Note::C,
            gain: 0.0,
            ring: 0.0,
            dull: 0.0,
        }))
    }

    fn apply(&mut self, t: Timed) {
        match t {
            Timed::Event(e) => self.event(&e),
            Timed::Call(c) => self.call(&c),
            Timed::Chord(h) => self.chord(&h),
            Timed::Drop(d) => self.drop(&d),
            Timed::Band(b) => {
                self.band
                    .strike(&b, &self.palette.band, self.speaker, self.rate);
            }
        }
    }

    fn publish(&mut self) {
        for (k, v) in self.struck.iter().enumerate() {
            self.levels
                .set(k, v.source, if v.awake { v.level } else { 0.0 });
        }
        for (k, p) in self.pads.iter().enumerate() {
            self.levels
                .set(STRUCK + k, self.chord_source, p.amp.level() * p.gain);
        }
        for (k, s) in self.sung.iter().enumerate() {
            self.levels.set(STRUCK + PADS + k, s.source, s.level);
        }
        for (k, t) in self.tones.iter().enumerate() {
            self.levels.set(STRUCK + PADS + SUNG + k, t.source, t.level);
        }
        for (k, (source, level)) in self.band.levels().enumerate() {
            self.levels
                .set(STRUCK + PADS + SUNG + TONES + k, source, level);
        }
    }
}
