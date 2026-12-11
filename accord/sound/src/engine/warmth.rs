//! The pocket's warmth: the world's sound muffled under Hum's strikes, eased in and out. The bed
//! (everything but Drip and the strikes, the chord and the room with it) goes through a lowpass
//! whose cutoff falls from 18 kHz toward the palette's as the depth rises; Drip's ticks go through
//! one that falls only part of the way; the strikes stay mostly dry, bright on top. Nothing here
//! asks for memory.

use accord_world::pulse::AudioFeel;
use sonido_core::{Effect, StateVariableFilter, SvfOutput};

use crate::palette::PocketShape;

/// The top of the cutoff's travel: as good as no filter.
const OPEN_HZ: f32 = 18_000.0;

pub(super) struct Warmth {
    target: f32,
    slew_s: f32,
    depth: f32,
    /// Once warmed, the filters stay in the path, so that leaving it never clicks.
    engaged: bool,
    count: u32,
    bed: [StateVariableFilter; 2],
    beat: StateVariableFilter,
    answer: StateVariableFilter,
}

fn lowpass(rate: f32) -> StateVariableFilter {
    let mut f = StateVariableFilter::new(rate);
    f.set_output_type(SvfOutput::Lowpass);
    f.set_cutoff(OPEN_HZ);
    f
}

impl Warmth {
    pub(super) fn new(rate: f32) -> Warmth {
        Warmth {
            target: 0.0,
            slew_s: 0.1,
            depth: 0.0,
            engaged: false,
            count: 0,
            bed: [lowpass(rate), lowpass(rate)],
            beat: lowpass(rate),
            answer: lowpass(rate),
        }
    }

    /// The warmth wanted now.
    pub(super) fn set(&mut self, f: AudioFeel) {
        self.target = f.depth.clamp(0.0, 1.0);
        self.slew_s = f.slew_s.max(0.002);
        if self.target > 0.0 {
            self.engaged = true;
        }
    }

    /// Whether the filters are in the path.
    pub(super) fn engaged(&self) -> bool {
        self.engaged
    }

    /// One sample: the depth eased toward the wanted, and every 16 samples the cutoffs set.
    pub(super) fn tick(&mut self, shape: &PocketShape, rate: f32) {
        let a = 1.0 - libm::expf(-1.0 / (self.slew_s * rate));
        self.depth += (self.target - self.depth) * a;
        if self.count.is_multiple_of(16) {
            let floor = shape.cutoff_hz.clamp(40.0, OPEN_HZ) / OPEN_HZ;
            let cut = OPEN_HZ * libm::powf(floor, self.depth);
            let warm = OPEN_HZ * libm::powf(floor, self.depth * shape.beat_warmth);
            for f in &mut self.bed {
                f.set_cutoff(cut);
                f.set_resonance(shape.resonance);
            }
            self.answer.set_cutoff(cut);
            self.beat.set_cutoff(warm);
        }
        self.count = self.count.wrapping_add(1);
    }

    /// The bed, left and right, muffled.
    pub(super) fn bed(&mut self, l: f32, r: f32) -> (f32, f32) {
        (self.bed[0].process(l), self.bed[1].process(r))
    }

    /// Drip's ticks, warmed a little.
    pub(super) fn beat(&mut self, x: f32) -> f32 {
        self.beat.process(x)
    }

    /// The strikes, `bypass` of them dry.
    pub(super) fn answer(&mut self, x: f32, bypass: f32) -> f32 {
        let wet = self.answer.process(x);
        x * bypass + wet * (1.0 - bypass)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(xs: &[f32]) -> f32 {
        (xs.iter().map(|x| x * x).sum::<f32>() / xs.len() as f32).sqrt()
    }

    #[test]
    fn in_the_pocket_the_bed_loses_its_highs_and_the_strikes_keep_theirs() {
        let rate = 48_000.0;
        let shape = PocketShape {
            cutoff_hz: 1100.0,
            resonance: 0.65,
            beat_warmth: 0.35,
            strike_bypass: 0.85,
        };
        let mut w = Warmth::new(rate);
        w.set(AudioFeel {
            depth: 1.0,
            slew_s: 0.01,
            stretch: 1.0,
        });
        let (mut bed, mut answer, mut dry) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..24_000 {
            w.tick(&shape, rate);
            let x = 0.5 * (core::f32::consts::TAU * 6_000.0 * i as f32 / rate).sin();
            let (l, _) = w.bed(x, x);
            let a = w.answer(x, shape.strike_bypass);
            if i > 12_000 {
                bed.push(l);
                answer.push(a);
                dry.push(x);
            }
        }
        assert!(rms(&bed) < 0.1 * rms(&dry), "{} {}", rms(&bed), rms(&dry));
        assert!(
            rms(&answer) > 0.8 * rms(&dry),
            "{} {}",
            rms(&answer),
            rms(&dry)
        );
    }
}
