//! The shoulders and the face buttons, read straight from the kernel, for the sound's own thread
//! (Gameguy's `game/src/plat/presses.zig`). Read before every buffer, a call or a hum starts on the
//! buffer after the press, under 2.67 ms after the kernel saw it, where reading them with the rest
//! of the hands would wait for the next frame.

use std::ffi::CString;

use crate::Buttons;

const EV_KEY: u16 = 1;
/// `_IOW('E', 0xa0, int)`: which clock the kernel stamps this device's events with.
const EVIOCSCLOCKID: libc::c_ulong = 0x4004_45a0;

/// One press or let-go, as the kernel stamped it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// Which button.
    pub button: Buttons,
    /// Pressed, or let go.
    pub down: bool,
    /// When, in seconds on the monotonic clock (see [`crate::now`]).
    pub at_s: f64,
}

/// The pad's own event device, open to be read without waiting.
pub struct Presses {
    fd: libc::c_int,
    /// The number N of `/dev/input/eventN`.
    pub event: u32,
}

impl Presses {
    /// Opens the event device of the pad of this name, or None.
    pub fn open(name: &str) -> Option<Presses> {
        let text = std::fs::read_to_string("/proc/bus/input/devices").ok()?;
        let event = crate::keys::event_of(&text, name)?;
        let path = CString::new(format!("/dev/input/event{event}")).ok()?;
        // SAFETY: a valid NUL-terminated path; the flags ask only to read, without waiting.
        let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK) };
        if fd < 0 {
            return None;
        }
        let mut clock: libc::c_int = libc::CLOCK_MONOTONIC;
        // SAFETY: EVIOCSCLOCKID reads one int from the pointer, which lives across the call.
        unsafe { libc::ioctl(fd, EVIOCSCLOCKID, &raw mut clock) };
        Some(Presses { fd, event })
    }

    /// What the shoulders and face buttons did since the last look, in order. Never waits and
    /// never asks for memory, so it may run on the sound thread.
    pub fn poll(&mut self, out: &mut [Edge]) -> usize {
        let mut n = 0;
        // struct input_event on a 64-bit kernel: seconds and microseconds (8 bytes each), type and
        // code (2 each), value (4)
        let mut raw = [0u8; 24 * 16];
        while n < out.len() {
            // SAFETY: reads at most raw.len() bytes into raw, which is that long.
            let got = unsafe { libc::read(self.fd, raw.as_mut_ptr().cast(), raw.len()) };
            if got <= 0 {
                break;
            }
            for e in raw[..got as usize].as_chunks::<24>().0 {
                let kind = u16::from_le_bytes([e[16], e[17]]);
                let code = u16::from_le_bytes([e[18], e[19]]);
                let value = i32::from_le_bytes([e[20], e[21], e[22], e[23]]);
                if kind != EV_KEY || value == 2 {
                    continue;
                }
                let button = match code {
                    0x136 => Buttons::L1,
                    0x137 => Buttons::R1,
                    0x138 => Buttons::L2,
                    0x139 => Buttons::R2,
                    0x130 => Buttons::BOTTOM,
                    0x131 => Buttons::RIGHT,
                    0x133 => Buttons::TOP,
                    0x134 => Buttons::LEFT,
                    _ => continue,
                };
                let sec = i64::from_le_bytes(e[0..8].try_into().unwrap_or([0; 8]));
                let usec = i64::from_le_bytes(e[8..16].try_into().unwrap_or([0; 8]));
                if n < out.len() {
                    out[n] = Edge {
                        button,
                        down: value == 1,
                        at_s: sec as f64 + usec as f64 * 1e-6,
                    };
                    n += 1;
                }
            }
        }
        n
    }
}

impl Drop for Presses {
    fn drop(&mut self) {
        // SAFETY: closes the descriptor this owns, once.
        unsafe { libc::close(self.fd) };
    }
}
