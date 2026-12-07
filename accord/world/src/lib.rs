//! Accord's world: the clock, the harmony, the things, and what happens to them.
//!
//! It steps 60 times a second on the count of samples played, and never reads a clock. Whatever
//! happens in it is an [`Event`], which the sound plays and the light draws. It is built to
//! `docs/engine.md`, "Accord" and "The shape": a kind is data made from shared reactions, and solid
//! things hide and stop.

pub mod body;
pub mod book;
pub mod content;
pub mod event;
pub mod garden;
pub mod knots;
pub mod opening;
pub mod solid;
pub mod spigot;

pub use content::Content;
pub use event::{Event, Family, What};
pub use sonido_theory::Note;

/// Samples a second.
pub const RATE: u32 = 48_000;

/// Samples in one step of the world: 800, so that it steps 60 times a second.
pub const STEP: u32 = RATE / 60;
