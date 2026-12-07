//! What the kernel says a device has: its key codes and its event device, read from
//! `/proc/bus/input/devices` (Gameguy's `game/src/plat/keys.zig`).

/// The key codes a device reports, a bit to a code.
#[derive(Clone, Copy, Default, Debug)]
pub struct Keys {
    words: [u64; 16],
}

impl Keys {
    /// Whether the device has a code.
    pub fn has(self, code: u32) -> bool {
        let w = (code / 64) as usize;
        w < self.words.len() && (self.words[w] >> (code % 64)) & 1 != 0
    }
}

/// The block of `/proc/bus/input/devices` for the device of this name.
fn block_of<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.split("\n\n").find(|block| {
        block.lines().any(|line| {
            line.strip_prefix("N: Name=\"")
                .map(|rest| rest.rsplit_once('"').map_or(rest, |(n, _)| n) == name)
                .unwrap_or(false)
        })
    })
}

/// The key codes of the device of this name.
pub fn keys_of(text: &str, name: &str) -> Option<Keys> {
    let block = block_of(text, name)?;
    let line = block.lines().find_map(|l| l.strip_prefix("B: KEY="))?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() > 16 {
        return None;
    }
    let mut keys = Keys::default();
    let n = parts.len();
    for (i, part) in parts.iter().enumerate() {
        keys.words[n - 1 - i] = u64::from_str_radix(part, 16).ok()?;
    }
    Some(keys)
}

/// The number of the event device (`/dev/input/eventN`) of the device of this name.
pub fn event_of(text: &str, name: &str) -> Option<u32> {
    let block = block_of(text, name)?;
    let handlers = block.lines().find_map(|l| l.strip_prefix("H: Handlers="))?;
    handlers
        .split_whitespace()
        .find_map(|h| h.strip_prefix("event")?.parse().ok())
}

/// Which of SDL's joystick buttons a kernel code is: SDL counts the codes a joystick has from
/// 0x120 up.
pub fn sdl_index(keys: Keys, code: u32) -> Option<i32> {
    if !keys.has(code) {
        return None;
    }
    Some((0x120..code).filter(|&k| keys.has(k)).count() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PURPLE: &str = "I: Bus=0019 Vendor=484b Product=1100 Version=0100\nN: Name=\"GO-Super Gamepad\"\nH: Handlers=js0 event2 dmcfreq\nB: KEY=1f 0 0 f00000000 0 0 0 3db000000000000 0 0 0 0\n\nI: Bus=0019\nN: Name=\"other\"\nB: KEY=1\n";

    #[test]
    fn the_face_buttons_are_found_by_the_kernels_codes_as_the_purple_has_them() {
        let keys = keys_of(PURPLE, "GO-Super Gamepad").unwrap();
        for code in [
            0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x138, 0x139, 0x220, 0x223, 0x2c0, 0x2c4,
        ] {
            assert!(keys.has(code), "{code:#x}");
        }
        assert!(!keys.has(0x132));
        // measured on the purple, 2026-11-20: bottom 0, right 1, top 2, left 3
        assert_eq!(sdl_index(keys, 0x130), Some(0));
        assert_eq!(sdl_index(keys, 0x131), Some(1));
        assert_eq!(sdl_index(keys, 0x133), Some(2));
        assert_eq!(sdl_index(keys, 0x134), Some(3));
        assert!(keys_of(PURPLE, "nobody").is_none());
        assert_eq!(event_of(PURPLE, "GO-Super Gamepad"), Some(2));
    }
}
