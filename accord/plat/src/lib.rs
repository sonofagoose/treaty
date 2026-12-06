//! The machine, as Accord meets it: SDL2 loaded at run time (as Gameguy does), the screen and its
//! switch to the mode near 60 Hz, the GL ES context, the buttons and sticks, the jack, and the
//! sound thread.
//!
//! Built in step A1 from Gameguy's `game/src/plat/` and `game/src/dark.zig`. Later it moves into
//! the console repository, `../handy`, as the crate the synth shares, and SDL goes.
