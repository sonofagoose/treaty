//! Accord's world: the parts a game's world is made of. The harmony and the things that answer it,
//! bodies, solids, the eye that follows a body, the events the sound plays and the light draws,
//! and content read strictly. It steps 60 times a second on the count of samples played, and never
//! reads a clock. A kind is data made from shared reactions, and solid things hide and stop
//! (`docs/engine.md`). It knows nothing of any game's story.

pub mod body;
pub mod combat;
pub mod content;
pub mod event;
pub mod eye;
pub mod figure;
pub mod harmony;
pub mod home;
pub mod mix;
pub mod pulse;
pub mod solid;
pub mod steer;
pub mod terrain;
pub mod things;

pub use content::Content;
pub use event::{Event, Family, What};
pub use home::Home;
pub use sonido_theory::Note;

/// Samples a second.
pub const RATE: u32 = 48_000;

/// Eased 0 to 1: slow out of 0, slow into 1 (smoothstep). The world's one ease.
#[must_use]
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Samples in one step of the world: 800, so that it steps 60 times a second.
pub const STEP: u32 = RATE / 60;
