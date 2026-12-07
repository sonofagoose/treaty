//! The jack, by the playback path the system sets (Gameguy's `game/src/plat/jack.zig`). The
//! kernel's own headphone switch reads backwards on these handhelds, but the system turns the
//! codec's "Playback Path" to HP within a second of a plug going in and back to SPK when it comes
//! out (measured on the purple, 2026-11-20). It is read straight from the sound card's control
//! device, with no library.

/// Where the codec sends the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// It could not be read: shape for the speaker.
    Unknown,
    Off,
    Speaker,
    Headphones,
    Both,
}

/// struct snd_ctl_elem_value on a 64-bit kernel: the element's id (64 bytes), a word, then the
/// value's union (1,024 bytes, from byte 72) and 128 bytes kept back.
const VALUE_SIZE: usize = 1224;
const VALUE_AT: usize = 72;
/// `_IOWR('U', 0x12, struct snd_ctl_elem_value)`.
const CTL_ELEM_READ: libc::c_ulong = 0xC4C8_5512;
const IFACE_MIXER: i32 = 2;

#[repr(C, align(8))]
struct Value([u8; VALUE_SIZE]);

/// The sound card's control device.
pub struct Jack {
    fd: libc::c_int,
}

impl Jack {
    /// Opens the first sound card's controls; a jack that cannot be opened reads as unknown.
    pub fn open() -> Jack {
        // SAFETY: a NUL-terminated path, opened to read without waiting.
        let fd = unsafe {
            libc::open(
                c"/dev/snd/controlC0".as_ptr(),
                libc::O_RDONLY | libc::O_NONBLOCK,
            )
        };
        Jack { fd }
    }

    /// Where the codec is sending the sound now.
    pub fn path(&self) -> Path {
        if self.fd < 0 {
            return Path::Unknown;
        }
        let mut v = Value([0; VALUE_SIZE]);
        v.0[4..8].copy_from_slice(&IFACE_MIXER.to_le_bytes());
        let name = b"Playback Path";
        v.0[16..16 + name.len()].copy_from_slice(name);
        // SAFETY: the ioctl reads and writes one snd_ctl_elem_value, which `v` is, in full.
        if unsafe { libc::ioctl(self.fd, CTL_ELEM_READ, v.0.as_mut_ptr()) } < 0 {
            return Path::Unknown;
        }
        match u32::from_le_bytes(v.0[VALUE_AT..VALUE_AT + 4].try_into().unwrap_or([9; 4])) {
            0 => Path::Off,
            1 => Path::Speaker,
            2 => Path::Headphones,
            3 => Path::Both,
            _ => Path::Unknown,
        }
    }
}

impl Drop for Jack {
    fn drop(&mut self) {
        if self.fd >= 0 {
            // SAFETY: closes the descriptor this owns, once.
            unsafe { libc::close(self.fd) };
        }
    }
}
