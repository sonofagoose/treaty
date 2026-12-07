//! A struck thing: a Sonido modal bank and what strikes it, Sonido's mallet or a burst or breath of
//! noise. Every family, the call and the drop are made of these.

use sonido_synth::{Mallet, ModalBank};

use crate::palette::{Exciter, MOST_PARTIALS};
use crate::partials::Parts;

/// A blow on a struck voice: at `f0` hertz; with this exciter and strength (the mallet's velocity
/// or the noise's size); its noise seeded; for this source, on this stream.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    pub f0: f32,
    pub exciter: Exciter,
    pub strength: f32,
    pub seed: u32,
    pub source: u32,
    pub stream: usize,
}

/// How often a ringing thing is asked whether it has gone quiet, in samples.
const LISTEN: u32 = 128;

/// One struck thing.
pub(crate) struct Struck {
    bank: ModalBank<4>,
    mallet: Mallet,
    rate: f32,
    noise: u32,
    /// Samples of burst or breath still to come, and how long it was.
    left: u32,
    len: u32,
    breath: bool,
    /// The noise's size.
    strength: f32,
    /// Samples since it was last asked whether it is quiet.
    age: u32,
    /// Its partials in hertz, for a drop's rise.
    tuned: [(f32, f32, f32); MOST_PARTIALS],
    count: usize,
    /// While rising into its note: samples since the strike, how far under it began, its time
    /// constant in samples, and how many samples it rises for.
    risen: u32,
    rise_from: f32,
    rise_tau: f32,
    rise_for: u32,
    pub awake: bool,
    pub source: u32,
    pub stream: usize,
    /// Its present level, for the light.
    pub level: f32,
}

/// A fresh seed for a thing's noise, never 0.
pub(crate) fn seed(count: u32) -> u32 {
    (0x9e37_79b9 ^ count.wrapping_mul(2_654_435_761)).max(1)
}

/// The next of a thing's own noise, from -1 to 1 (Gameguy's `rnd`), so that what one thing sounds
/// like never depends on what else is sounding.
#[inline]
pub(crate) fn noise(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    ((x as i32) >> 8) as f32 * (1.0 / 8_388_608.0)
}

impl Struck {
    pub fn new(rate: f32) -> Struck {
        Struck {
            bank: ModalBank::new(rate),
            mallet: Mallet::new(rate),
            rate,
            noise: 1,
            left: 0,
            len: 1,
            breath: false,
            strength: 0.0,
            age: 0,
            tuned: [(0.0, 0.0, 0.0); MOST_PARTIALS],
            count: 0,
            risen: 0,
            rise_from: 1.0,
            rise_tau: 1.0,
            rise_for: 0,
            awake: false,
            source: 0,
            stream: 0,
            level: 0.0,
        }
    }

    /// Strikes it with these partials as `blow` says: a fresh bank, so a ringing one is never bent.
    pub(crate) fn strike(&mut self, parts: &Parts, blow: Blow) {
        let Blow {
            f0,
            exciter,
            strength,
            seed,
            source,
            stream,
        } = blow;
        self.count = parts.len;
        for k in 0..parts.len {
            self.tuned[k] = (f0 * parts.mult[k], parts.gain[k], parts.t60[k]);
        }
        self.bank.reset();
        self.bank.set_partials(&self.tuned[..self.count]);
        self.mallet = Mallet::new(self.rate);
        self.left = 0;
        match exciter {
            Exciter::Mallet(hardness) => self.mallet.strike(strength, hardness),
            Exciter::Burst(n) | Exciter::Breath(n) => {
                self.left = n;
                self.len = n.max(1);
                self.breath = matches!(exciter, Exciter::Breath(_));
            }
        }
        self.strength = strength;
        self.noise = seed;
        self.age = 0;
        self.rise_for = 0;
        self.awake = true;
        self.source = source;
        self.stream = stream;
    }

    /// Makes the strike just begun land at `from` of its pitch and rise into it with the time
    /// constant `tau` in samples, the bank retuned every 16 samples while it rises.
    pub fn rise(&mut self, from: f32, tau: f32) {
        if !(from > 0.0 && tau > 0.0) || from == 1.0 {
            return;
        }
        self.rise_from = from;
        self.rise_tau = tau;
        self.risen = 0;
        // Within a thousandth of its pitch, about seven time constants.
        self.rise_for = (tau * 7.0) as u32;
        self.retune(from);
    }

    fn retune(&mut self, k: f32) {
        let mut now = self.tuned;
        for p in &mut now[..self.count] {
            p.0 *= k;
        }
        self.bank.set_partials(&now[..self.count]);
    }

    /// Adds its next `out.len()` samples into `out`. `fall` is how far its level for the light
    /// falls over that many samples.
    pub fn render(&mut self, out: &mut [f32], fall: f32) {
        let mut peak = 0.0f32;
        if self.rise_for > 0 || self.left > 0 || self.mallet.is_active() {
            for o in out.iter_mut() {
                if self.rise_for > 0 && self.risen.is_multiple_of(16) {
                    if self.risen >= self.rise_for {
                        self.rise_for = 0;
                        self.retune(1.0);
                    } else {
                        let k = 1.0
                            - (1.0 - self.rise_from)
                                * libm::expf(-(self.risen as f32) / self.rise_tau);
                        self.retune(k);
                    }
                }
                self.risen = self.risen.wrapping_add(1);
                let mut x = if self.mallet.is_active() {
                    self.mallet.next_sample()
                } else {
                    0.0
                };
                if self.left > 0 {
                    let shape = if self.breath {
                        let phase = (self.len - self.left) as f32 / self.len as f32;
                        0.5 - 0.5 * libm::cosf(core::f32::consts::TAU * phase)
                    } else {
                        self.left as f32 / self.len as f32
                    };
                    x += noise(&mut self.noise) * shape * self.strength;
                    self.left -= 1;
                }
                let y = self.bank.process(x);
                *o += y;
                peak = peak.max(y.abs());
            }
        } else {
            for o in out.iter_mut() {
                let y = self.bank.process(0.0);
                *o += y;
                peak = peak.max(y.abs());
            }
        }
        self.level = peak.max(self.level * fall);
        self.age += out.len() as u32;
        if self.age >= LISTEN {
            self.age = 0;
            if self.left == 0
                && !self.mallet.is_active()
                && self.rise_for == 0
                && self.bank.is_silent()
            {
                self.awake = false;
                self.level = 0.0;
            }
        }
    }
}
