//! A body that breathes with its sound (Morgan, 2026-11-27: "his visual behaviour should always
//! breath with his sonic behavior cause they should be the same thing!"): humming it grows, a bar
//! at a time; a call blooms it, and a change of chord a little; each chord stands it its own way;
//! running it bobs with its stride; while the beat is kept it breathes once a bar, fullest on the
//! one. Gameguy's numbers (`game/src/world/world.zig`, `game/src/draw/hum_figure.zig`), in
//! `[breath]` of the figure's file.

use serde::Deserialize;

/// How its sound shows on it, `[breath]` in the figure's file.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Breath {
    /// Humming it grows to `hum` of its size and `hum_bar` more for each bar held, to `hum_most`,
    /// eased `grow` of the way each step growing and `shrink` shrinking.
    pub hum: f32,
    pub hum_bar: f32,
    pub hum_most: f32,
    pub grow: f32,
    pub shrink: f32,
    /// A call blooms it, wider by `call_wide` of itself and taller by `call_high` at the bloom's
    /// fullest, the bloom falling to `call_fall` of itself each step; a change of chord the same,
    /// by its own numbers.
    pub call_wide: f32,
    pub call_high: f32,
    pub call_fall: f32,
    pub change_wide: f32,
    pub change_high: f32,
    pub change_fall: f32,
    /// How a chord stands it, wider and taller by these parts of itself: the lift, the lean, and
    /// under (a minor chord).
    pub lift: [f32; 2],
    pub lean: [f32; 2],
    pub under: [f32; 2],
    /// Running it bobs up to `stride` metres at full run, once for every `stride_every` metres.
    pub stride: f32,
    pub stride_every: f32,
    /// While the beat is kept it breathes once a bar, wider and taller by these at the one.
    pub bar_wide: f32,
    pub bar_high: f32,
}

/// What it sounds now, for its body to breathe with it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Voiced {
    /// Humming, and the bars the hum has swelled.
    pub humming: bool,
    pub bars: u32,
    /// A call, and a change of chord, this step.
    pub called: bool,
    pub changed: bool,
    /// How the chord under it stands it: wider and taller by these parts of itself.
    pub stance: [f32; 2],
    /// While the beat is kept, how far into the bar it is: 0 at the one, to 1.
    pub bar: Option<f32>,
}

/// How its body has its sound so far: eased from step to step.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Breathing {
    size: f32,
    call: f32,
    change: f32,
    stride: f32,
}

/// What the breath makes of the body this step: its size, its width and its height as parts of
/// itself, and how high its stride lifts it.
pub(super) struct Breathed {
    pub size: f32,
    pub wide: f32,
    pub high: f32,
    pub bob: f32,
}

impl Breathing {
    /// One step, the body going `speed` metres a second of its `run_speed`, on the ground or not.
    pub(super) fn step(
        &mut self,
        b: &Breath,
        v: &Voiced,
        speed: f32,
        run_speed: f32,
        grounded: bool,
    ) -> Breathed {
        const DT: f32 = 1.0 / 60.0;
        if self.size == 0.0 {
            self.size = 1.0;
        }
        let to = if v.humming {
            (b.hum + b.hum_bar * v.bars as f32).min(b.hum_most)
        } else {
            1.0
        };
        let ease = if to > self.size { b.grow } else { b.shrink };
        self.size += (to - self.size) * ease;
        self.call = if v.called {
            1.0
        } else {
            self.call * b.call_fall
        };
        self.change = if v.changed {
            1.0
        } else {
            self.change * b.change_fall
        };
        let breath = v
            .bar
            .map_or(0.0, |p| libm::cosf(p * core::f32::consts::TAU));
        let wide = (1.0 + b.call_wide * self.call + b.change_wide * self.change)
            * (1.0 + b.bar_wide * breath)
            * (1.0 + v.stance[0]);
        let high = (1.0 + b.call_high * self.call + b.change_high * self.change)
            * (1.0 + b.bar_high * breath)
            * (1.0 + v.stance[1]);
        let bob = if grounded {
            self.stride = (self.stride + speed * DT) % (2.0 * b.stride_every.max(0.01));
            let going = (speed / run_speed.max(0.1)).clamp(0.0, 1.0);
            let step = libm::sinf(self.stride * core::f32::consts::PI / b.stride_every.max(0.01));
            b.stride * going * step.abs()
        } else {
            0.0
        };
        Breathed {
            size: self.size,
            wide,
            high,
            bob,
        }
    }
}
