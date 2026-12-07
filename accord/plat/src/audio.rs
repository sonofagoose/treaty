//! The sound thread: SDL's callback, which fills each buffer through the game's fill and counts the
//! samples played, the game's only clock.

use std::ffi::{c_int, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::now;

/// What fills each sound buffer, on the sound thread: an interleaved stereo buffer and the sample
/// count at its first frame.
pub type Fill = Box<dyn FnMut(&mut [f32], u64) + Send + 'static>;

pub(crate) struct AudioState {
    pub(crate) fill: Fill,
    pub(crate) played: Arc<AtomicU64>,
    pub(crate) slowest_us: Arc<AtomicU32>,
    pub(crate) realtime: i32,
}

pub(crate) unsafe extern "C" fn audio_callback(user: *mut c_void, stream: *mut u8, len: c_int) {
    // SAFETY: `user` is the AudioState that Plat keeps boxed until it has closed the device, and SDL
    // calls this from one thread at a time.
    let state = unsafe { &mut *user.cast::<AudioState>() };
    if state.realtime < 0 {
        // SAFETY: sched_param is plain data; zero is a valid value of every field.
        let mut param: libc::sched_param = unsafe { std::mem::zeroed() };
        param.sched_priority = 30;
        // SAFETY: asks for real-time priority for this thread (0); the parameter outlives the call.
        state.realtime = i32::from(
            unsafe { libc::sched_setscheduler(0, libc::SCHED_FIFO, &raw const param) } == 0,
        );
    }
    let began = now();
    let floats = usize::try_from(len).unwrap_or(0) / 4;
    // SAFETY: SDL hands `len` bytes of 32-bit float samples, aligned for f32, for this call only.
    let out = unsafe { std::slice::from_raw_parts_mut(stream.cast::<f32>(), floats) };
    let first = state.played.load(Ordering::Relaxed);
    (state.fill)(out, first);
    state
        .played
        .store(first + (floats / 2) as u64, Ordering::Release);
    let us = ((now() - began) * 1e6) as u32;
    if us > state.slowest_us.load(Ordering::Relaxed) {
        state.slowest_us.store(us, Ordering::Relaxed);
    }
}
