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

use crate::message::{Call, Droplet, Held, Message, STREAMS, Stream};
use crate::palette::{
    ChordShape, MOST_COMBS, MOST_PASSES, Open, Palette, RoomFrame, RoomKind, RoomShape, VoiceShape,
    family_index,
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
/// Level slots for the light: one for every voice.
const SLOTS: usize = STRUCK + PADS + SUNG + TONES;
/// The most samples rendered in one piece.
const CHUNK: usize = 256;
/// Messages stamped with a later sample, waiting for it.
const PENDING: usize = 64;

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

/// A room: damped feedback combs into allpasses, a channel each (the page toy's room, on Sonido's
/// comb and allpass). Built on the main thread, because its delay lines take memory.
pub struct Room {
    combs: [[CombFilter; MOST_COMBS]; 2],
    passes: [[AllpassFilter; MOST_PASSES]; 2],
    frame: RoomFrame,
}

impl Room {
    fn new(shape: &RoomShape) -> Room {
        let frame = shape.frame();
        let comb = |k: usize, extra: usize| {
            let len = if k < frame.n_combs {
                frame.combs[k] + extra
            } else {
                1
            };
            CombFilter::new(len)
        };
        let pass = |k: usize, extra: usize| {
            let len = if k < frame.n_passes {
                frame.passes[k] + extra
            } else {
                1
            };
            AllpassFilter::new(len)
        };
        let mut room = Room {
            combs: [
                std::array::from_fn(|k| comb(k, 0)),
                std::array::from_fn(|k| comb(k, frame.comb_spread)),
            ],
            passes: [
                std::array::from_fn(|k| pass(k, 0)),
                std::array::from_fn(|k| pass(k, frame.pass_spread)),
            ],
            frame,
        };
        room.tune(shape);
        room
    }

    /// New feedback and damping, in place.
    fn tune(&mut self, shape: &RoomShape) {
        for ch in &mut self.combs {
            for c in ch.iter_mut() {
                c.set_feedback(shape.feedback);
                c.set_damp(shape.damping);
            }
        }
        for ch in &mut self.passes {
            for a in ch.iter_mut() {
                a.set_feedback(shape.pass_feedback);
            }
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> (f32, f32) {
        if self.frame.kind != RoomKind::Combs || self.frame.n_combs == 0 {
            return (0.0, 0.0);
        }
        let mut out = [0.0f32; 2];
        let scale = 1.0 / self.frame.n_combs as f32;
        for (ch, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            for c in &mut self.combs[ch][..self.frame.n_combs] {
                y += c.process(x);
            }
            y *= scale;
            for a in &mut self.passes[ch][..self.frame.n_passes] {
                y = a.process(y);
            }
            *o = y;
        }
        (out[0], out[1])
    }
}

/// A sung voice: pulses at its note through a few resonances on Sonido's modal bank (Gameguy's
/// voice, carried as the designer measured it, equal to four digits).
struct Sung {
    bank: ModalBank<1>,
    phase: f32,
    step: f32,
    level: f32,
    target: f32,
    noise: u32,
    carry: f32,
    source: u32,
    vowel: usize,
}

impl Sung {
    fn new(rate: f32, seed: u32, vowel: usize) -> Sung {
        Sung {
            bank: ModalBank::new(rate),
            phase: 0.0,
            step: 0.0,
            level: 0.0,
            target: 0.0,
            noise: seed,
            carry: 0.0,
            source: 0,
            vowel,
        }
    }

    /// The resonances of its vowel, for the speaker or for headphones: r = exp(-pi width / rate),
    /// and Gameguy's input gain level (1 - r) as the bank's gain sin(w).
    fn tune(&mut self, shape: &VoiceShape, speaker: bool, rate: f32) {
        let vowel = &shape.vowels[self.vowel.min(3)];
        let mut modes = [(0.0f32, 0.0f32, 0.0f32); 4];
        for (k, f) in vowel.formants[..vowel.len].iter().enumerate() {
            let level = if speaker { f.speaker } else { f.level };
            let r = libm::expf(-core::f32::consts::PI * f.width / rate);
            let w = core::f32::consts::TAU * f.hz / rate;
            modes[k] = (
                f.hz,
                level * (1.0 - r) / libm::sinf(w),
                6.907_755 / (core::f32::consts::PI * f.width),
            );
        }
        self.bank.set_partials(&modes[..vowel.len]);
    }

    #[inline]
    fn next(&mut self, shape: &VoiceShape) -> f32 {
        self.level += (self.target - self.level) * shape.ease;
        if self.level < 1e-6 && self.target == 0.0 {
            return self.bank.process(0.0) * shape.out;
        }
        let mut x = self.carry;
        self.carry = 0.0;
        if self.step > 0.0 {
            self.phase += self.step;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                if shape.split {
                    let d = self.phase / self.step;
                    x += d;
                    self.carry = 1.0 - d;
                } else {
                    x += 1.0;
                }
            }
        }
        let n = struck::noise(&mut self.noise);
        self.bank.process((x + n * shape.breath) * self.level) * shape.out
    }
}

/// A voice of the chord held under: a PolyBLEP saw and a triangle at the same exact pitch, through
/// a lowpass that opens bright when the note begins and settles (Sonido's JUNO WARM, made exact).
struct Pad {
    saw: Oscillator,
    tri: Oscillator,
    svf: StateVariableFilter,
    amp: AdsrEnvelope,
    bloom: AdsrEnvelope,
    note: Option<Note>,
    f0: f32,
    gain: f32,
    pan: f32,
    count: u32,
}

impl Pad {
    fn new(rate: f32) -> Pad {
        let mut saw = Oscillator::new(rate);
        saw.set_waveform(OscillatorWaveform::Saw);
        let mut tri = Oscillator::new(rate);
        tri.set_waveform(OscillatorWaveform::Triangle);
        let mut svf = StateVariableFilter::new(rate);
        svf.set_output_type(SvfOutput::Lowpass);
        Pad {
            saw,
            tri,
            svf,
            amp: AdsrEnvelope::new(rate),
            bloom: AdsrEnvelope::new(rate),
            note: None,
            f0: 0.0,
            gain: 0.0,
            pan: 0.0,
            count: 0,
        }
    }

    fn start(
        &mut self,
        note: Note,
        f0: f32,
        gain: f32,
        pan: f32,
        release_ms: f32,
        shape: &ChordShape,
    ) {
        self.note = Some(note);
        self.f0 = f0;
        self.gain = gain;
        self.pan = pan;
        self.saw.reset();
        self.tri.reset();
        self.saw.set_frequency(f0);
        self.tri.set_frequency(f0);
        self.svf.set_resonance(shape.resonance);
        self.amp.reset();
        self.amp.set_attack_ms(shape.attack_ms);
        self.amp.set_decay_ms(shape.decay_ms);
        self.amp.set_sustain(shape.sustain);
        self.amp.set_release_ms(release_ms);
        self.amp.gate_on();
        self.bloom.reset();
        self.bloom.set_attack_ms(2.0);
        self.bloom.set_decay_ms(shape.bloom_ms);
        self.bloom.set_sustain(0.0);
        self.bloom.set_release_ms(shape.bloom_ms);
        self.bloom.gate_on();
        self.count = 0;
    }

    fn held(&self) -> bool {
        self.amp.is_active() && self.amp.state() != EnvelopeState::Release
    }

    #[inline]
    fn next(&mut self, shape: &ChordShape) -> f32 {
        if !self.amp.is_active() {
            return 0.0;
        }
        let bloom = self.bloom.advance();
        if self.count % 16 == 0 {
            let cut = (self.f0 * (shape.track + shape.bloom * bloom))
                .max(shape.cutoff_floor_hz)
                .min(16_000.0);
            self.svf.set_cutoff(cut);
        }
        self.count = self.count.wrapping_add(1);
        let x = self.saw.advance() * shape.saw + self.tri.advance() * shape.triangle;
        self.svf.process(x) * self.amp.advance() * self.gain
    }
}

/// A held tone: its partials as phases turning at their own steps, its level easing to its target
/// (Gameguy's held tones, carried), so that it can change note without a click.
#[derive(Clone, Copy)]
struct HeldTone {
    phase: [f32; crate::palette::MOST_PARTIALS],
    step: [f32; crate::palette::MOST_PARTIALS],
    gain: [f32; crate::palette::MOST_PARTIALS],
    n: usize,
    level: f32,
    target: f32,
    source: u32,
}

impl HeldTone {
    const SILENT: HeldTone = HeldTone {
        phase: [0.0; crate::palette::MOST_PARTIALS],
        step: [0.0; crate::palette::MOST_PARTIALS],
        gain: [0.0; crate::palette::MOST_PARTIALS],
        n: 0,
        level: 0.0,
        target: 0.0,
        source: 0,
    };

    fn sounding(&self) -> bool {
        self.target > 0.0 || self.level > 1e-5
    }
}

/// A message stamped with a sample, waiting for it.
#[derive(Clone, Copy)]
enum Timed {
    Event(Event),
    Call(Call),
    Chord(Held),
    Drop(Droplet),
}

impl Timed {
    fn at(&self) -> u64 {
        match self {
            Timed::Event(e) => e.at,
            Timed::Call(c) => c.at,
            Timed::Chord(h) => h.at,
            Timed::Drop(d) => d.at,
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
        palette: Box::new(palette),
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
    fn hz(&self, note: Note) -> f32 {
        self.palette.c4_hz * note.ratio() as f32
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
            if let Some(t) = self.pending[0] {
                if self.waiting > 0 {
                    n = n.min(usize::try_from(t.at() - now).unwrap_or(n).max(1));
                }
            }
            self.render_piece(&mut out[done * 2..(done + n) * 2]);
            done += n;
        }
        self.publish();
    }

    fn take_messages(&mut self) {
        if let Some(p) = self.owed_palette.take() {
            if let Err(rtrb::PushError::Full(p)) = self.back.push(p) {
                self.owed_palette = Some(p);
            }
        }
        if let Some(r) = self.owed_room.take() {
            if let Err(rtrb::PushError::Full(r)) = self.rooms_back.push(r) {
                self.owed_room = Some(r);
            }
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
                Message::Event(e) => self.wait(Timed::Event(e)),
                Message::Call(c) => self.wait(Timed::Call(c)),
                Message::Chord(h) => self.wait(Timed::Chord(h)),
                Message::Drop(d) => self.wait(Timed::Drop(d)),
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
    }

    /// Hands a room back to be dropped on the main thread; owed if the way back is full.
    fn give_back(&mut self, r: Box<Room>) {
        if let Err(rtrb::PushError::Full(r)) = self.rooms_back.push(r) {
            if let Some(owed) = self.owed_room.replace(r) {
                // Two rooms owed with the way back full: kept alive, never freed here.
                std::mem::forget(owed);
            }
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
        }
    }

    fn strike_with(
        &mut self,
        f0: f32,
        parts: &partials::Parts,
        exciter: crate::palette::Exciter,
        strength: f32,
        source: u32,
        stream: Stream,
    ) -> usize {
        let free = (0..STRUCK)
            .map(|k| (self.next_struck + k) % STRUCK)
            .find(|&i| !self.struck[i].awake);
        let i = free.unwrap_or(self.next_struck);
        self.next_struck = (i + 1) % STRUCK;
        self.strikes = self.strikes.wrapping_add(1);
        let seed = struck::seed(self.strikes);
        self.struck[i].strike(f0, parts, exciter, strength, seed, source, stream as usize);
        i
    }

    fn event(&mut self, e: &Event) {
        match e.what {
            What::Strike => {
                let open = self.open();
                let inst = self.palette.families[family_index(e.family)];
                let ring = if e.ring > 0.0 { e.ring } else { inst.ring };
                let mut parts = partials::struck(&inst, ring, e.dull, open, self.palette.minor);
                let f0 = self.hz(e.note);
                if self.speaker {
                    partials::floor_rule(&mut parts, f0, &self.palette.floor);
                }
                self.strike_with(
                    f0,
                    &parts,
                    inst.exciter,
                    e.gain * inst.level,
                    e.source,
                    Stream::of_strike(e.voice),
                );
            }
            What::VoiceOn | What::VoiceOff => {
                let k = usize::from(e.voice).min(SUNG - 1);
                let step = self.hz(e.note) / self.rate;
                let s = &mut self.sung[k];
                if e.what == What::VoiceOn {
                    s.step = step;
                    s.target = e.gain;
                    s.source = e.source;
                } else {
                    s.target = 0.0;
                }
            }
            What::Tone => self.tone(e),
        }
    }

    /// A held tone began, changed or (at no gain) ends. `voice` is its slot; its family says
    /// what it is: a stopped pipe, an open pipe, or a plain tone.
    fn tone(&mut self, e: &Event) {
        // a tone let go fades on its own note: it is never retuned on its way out
        if e.gain <= 0.0 {
            self.tones[usize::from(e.voice) % TONES].target = 0.0;
            return;
        }
        let shape = self.palette.tone;
        let pipe = match e.family {
            accord_world::Family::StoppedPipe => partials::Pipe::Stopped,
            accord_world::Family::OpenPipe => partials::Pipe::Open,
            _ => partials::Pipe::Plain,
        };
        let list = match pipe {
            partials::Pipe::Stopped => shape.stopped,
            partials::Pipe::Open => shape.open,
            partials::Pipe::Plain => shape.plain,
        };
        let f0 = self.hz(e.note);
        let parts = partials::held(
            &list,
            pipe,
            f0,
            &self.palette.floor,
            self.speaker,
            self.open(),
        );
        let t = &mut self.tones[usize::from(e.voice) % TONES];
        t.n = parts.len;
        for k in 0..parts.len {
            t.step[k] = f0 * parts.mult[k] / self.rate;
            t.gain[k] = parts.gain[k];
        }
        t.target = e.gain;
        t.source = e.source;
    }

    fn call(&mut self, c: &Call) {
        let p = self.palette.call;
        let open = self.open();
        let note = partials::fold(c.root, c.day, p.fold).unwrap_or(c.root);
        let f0 = self.hz(note);
        let mut parts = partials::struck(
            &p.instrument,
            p.instrument.ring,
            0.0,
            open,
            self.palette.minor,
        );
        if self.speaker {
            partials::floor_rule(&mut parts, f0, &self.palette.floor);
        }
        self.strike_with(
            f0,
            &parts,
            p.instrument.exciter,
            c.gain * p.instrument.level,
            c.source,
            Stream::Call,
        );
    }

    fn drop(&mut self, d: &Droplet) {
        let p = self.palette.drop;
        let open = self.open();
        let note = d
            .day
            .checked_up(if d.one { p.one } else { p.note })
            .unwrap_or(d.day);
        let f0 = self.hz(note);
        let mut parts = partials::struck(&p.instrument, 1.0, 0.0, open, false);
        if self.speaker {
            partials::floor_rule(&mut parts, f0, &self.palette.floor);
        }
        let i = self.strike_with(
            f0,
            &parts,
            p.instrument.exciter,
            d.gain * p.instrument.level,
            d.source,
            Stream::Drop,
        );
        self.struck[i].rise(p.rise_from, p.rise_ms * self.rate / 1000.0);
    }

    fn chord(&mut self, h: &Held) {
        let shape = self.palette.chord;
        let open = self.open();
        let mut want: [(Note, f32, f32, f32); 5] = [(Note::C, 0.0, 0.0, 0.0); 5];
        let mut n = 0;
        if let Some(chord) = h.chord {
            let voicing = if open.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            };
            let members = chord.plain(voicing);
            let ground = partials::fold(chord.root, h.day, shape.ground).unwrap_or(chord.root);
            if shape.close {
                let mut tones: [(Note, f32); 3] = [(Note::C, 0.0); 3];
                let mut m = 0;
                for (note, role) in members.iter() {
                    let gain = match role {
                        Role::Root => shape.root,
                        Role::Fifth => shape.fifth,
                        Role::Third => shape.third,
                        _ => 0.0,
                    };
                    if gain > 0.0 && m < 3 {
                        tones[m] = (
                            partials::fold(note, h.day, shape.window).unwrap_or(note),
                            gain,
                        );
                        m += 1;
                    }
                }
                tones[..m].sort_by(|a, b| a.0.ratio().total_cmp(&b.0.ratio()));
                for (i, &(note, gain)) in tones[..m].iter().enumerate() {
                    let pan = match m {
                        1 => 0.0,
                        2 => [-0.2, 0.2][i],
                        _ => [-0.25, 0.0, 0.25][i],
                    } * self.palette.chord_spread
                        / 0.25;
                    want[n] = (note, shape.gain * gain * h.gain, pan, shape.release_ms);
                    n += 1;
                }
            } else {
                // the root's own overtones: the ground, three times it and five times it
                want[n] = (
                    ground.up(Note::FIFTH).up(Note::OCTAVE),
                    shape.gain * shape.fifth * h.gain,
                    -0.2,
                    shape.release_ms,
                );
                n += 1;
                let third = if open.third {
                    ground
                        .up(Note::MAJOR_THIRD)
                        .up(Note::OCTAVE)
                        .up(Note::OCTAVE)
                } else {
                    ground.up(Note::OCTAVE)
                };
                want[n] = (
                    third,
                    shape.gain * if open.third { shape.third } else { shape.root } * h.gain,
                    0.2,
                    shape.release_ms,
                );
                n += 1;
            }
            want[n] = (
                ground,
                shape.ground_gain * h.gain,
                0.0,
                shape.ground_release_ms,
            );
            n += 1;
            self.chord_source = h.source;
        }
        for pad in &mut self.pads {
            if pad.held() && !want[..n].iter().any(|w| Some(w.0) == pad.note) {
                pad.amp.gate_off();
            }
        }
        for &(note, gain, pan, release) in &want[..n] {
            if self.pads.iter().any(|p| p.held() && p.note == Some(note)) {
                continue;
            }
            let i = self
                .pads
                .iter()
                .position(|p| !p.amp.is_active())
                .unwrap_or_else(|| {
                    let mut best = 0;
                    let mut quiet = f32::MAX;
                    for (k, p) in self.pads.iter().enumerate() {
                        if !p.held() && p.amp.level() < quiet {
                            quiet = p.amp.level();
                            best = k;
                        }
                    }
                    best
                });
            let f0 = self.hz(note);
            self.pads[i].start(note, f0, gain, pan, release, &shape);
        }
    }

    fn render_piece(&mut self, out: &mut [f32]) {
        let n = out.len() / 2;
        for s in &mut self.streams {
            s[..n].fill(0.0);
        }
        for c in &mut self.chord {
            c[..n].fill(0.0);
        }
        let fall = libm::powf(0.5, n as f32 / (0.05 * self.rate));
        for v in self.struck.iter_mut() {
            if v.awake {
                let stream = v.stream.min(STREAMS - 1);
                v.render(&mut self.streams[stream][..n], fall);
            }
        }
        let voice = self.palette.voice;
        for i in 0..n {
            let mut b = 0.0;
            for s in &mut self.sung {
                b += s.next(&voice);
            }
            let sq = b * b;
            self.bus_dc += (sq - self.bus_dc) * voice.settle;
            self.streams[Stream::Hum as usize][i] += b + voice.difference * (sq - self.bus_dc);
        }
        let ease = self.palette.tone.ease;
        for t in &mut self.tones {
            if !t.sounding() {
                continue;
            }
            let out = &mut self.streams[Stream::Tone as usize];
            for o in out[..n].iter_mut() {
                t.level += (t.target - t.level) * ease;
                let mut y = 0.0;
                for k in 0..t.n {
                    y += libm::sinf(core::f32::consts::TAU * t.phase[k]) * t.gain[k];
                    t.phase[k] += t.step[k];
                    if t.phase[k] >= 1.0 {
                        t.phase[k] -= 1.0;
                    }
                }
                *o += y * t.level;
            }
        }
        let shape = self.palette.chord;
        for i in 0..n {
            let (mut l, mut r) = (0.0, 0.0);
            for p in &mut self.pads {
                let y = p.next(&shape);
                if y != 0.0 {
                    let a = (p.pan + 1.0) * core::f32::consts::FRAC_PI_4;
                    l += y * libm::cosf(a) * core::f32::consts::SQRT_2;
                    r += y * libm::sinf(a) * core::f32::consts::SQRT_2;
                }
            }
            self.chord[0][i] = l;
            self.chord[1][i] = r;
        }
        let room = self.palette.room;
        let limit = self.palette.limit;
        for i in 0..n {
            let mut dry = 0.0;
            let mut send = 0.0;
            for (k, s) in self.streams.iter().enumerate() {
                dry += s[i];
                if k != Stream::Chord as usize {
                    send += s[i] * room.sends[k];
                }
            }
            let (cl, cr) = (self.chord[0][i], self.chord[1][i]);
            send += (cl + cr) * 0.5 * room.sends[Stream::Chord as usize];
            let (wl, wr) = self.room.process(send);
            let (mut wl, mut wr) = (wl * room.wet, wr * room.wet);
            if let Some(gone) = self.leaving.as_mut() {
                let (gl, gr) = gone.process(0.0);
                wl += gl * self.leaving_wet;
                wr += gr * self.leaving_wet;
            }
            let (l, r) = if self.speaker {
                let mono = self
                    .high_pass
                    .process(dry + (cl + cr) * 0.5 + (wl + wr) * 0.5);
                (mono, mono)
            } else {
                (dry + cl + wl, dry + cr + wr)
            };
            let (l, r) = if limit.soft {
                (knee(l, limit.knee), knee(r, limit.knee))
            } else {
                self.limiter.process(l, r)
            };
            out[2 * i] = l;
            out[2 * i + 1] = r;
        }
        if self.leaving.is_some() {
            self.leaving_left = self.leaving_left.saturating_sub(n as u32);
            if self.leaving_left == 0 {
                if let Some(gone) = self.leaving.take() {
                    self.give_back(gone);
                }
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
    }
}

/// Gameguy's soft knee: straight up to `knee`, then bending toward 1.
#[inline]
fn knee(x: f32, knee: f32) -> f32 {
    let a = x.abs();
    if a <= knee {
        return x;
    }
    let room = 1.0 - knee;
    let y = knee + room * (1.0 - 1.0 / (1.0 + (a - knee) / room));
    y.copysign(x)
}

#[cfg(test)]
mod tests {
    use super::knee;

    #[test]
    fn the_knee_is_straight_below_and_never_reaches_one() {
        assert_eq!(knee(0.5, 0.7), 0.5);
        assert_eq!(knee(-0.7, 0.7), -0.7);
        assert!(knee(5.0, 0.7) < 1.0 && knee(5.0, 0.7) > 0.9);
        assert!((knee(-5.0, 0.7) + knee(5.0, 0.7)).abs() < 1e-7);
        // Gameguy's: 0.7 + 0.3 (1 - 1 / (1 + (|s| - 0.7) 3.3333))
        let g = 0.7 + 0.3 * (1.0 - 1.0 / (1.0 + (0.9 - 0.7) * (1.0 / 0.3)));
        assert!((knee(0.9, 0.7) - g).abs() < 1e-6);
    }
}
