//! The voice: every [`accord_world::Event`] played on Sonido. Each family is a Sonido instrument
//! made of the thing's own overtones; each place has a room tuned to the day's chord; the mix is
//! shaped for the speaker, and stereo in headphones. Voice levels are read back for the light.
//!
//! Built from step A1. It runs on the sound thread, so after it is made it never asks for memory
//! and never waits.
