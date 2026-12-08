//! What the tests start from.

use super::*;

/// The play from the repository's own content, from sample 0.
pub fn play() -> Play {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
    Play::from_content(&Content::load(dir).unwrap(), 0).unwrap()
}

/// An opening in the Garden at the pipe's last rung, Hum at its foot, the drops' beat at 0.
pub fn at_the_last_stroke() -> Play {
    let mut o = play();
    o.phase = Phase::Garden;
    o.stand = 1.0;
    o.clock = Clock::new(o.clock.bpm(), 0);
    o.spigot.rung = o.spigot.n.ladder.len() - 1;
    let f = o.foot();
    o.body.x = f[0] + 3.0;
    o.body.z = f[2] + 3.0;
    o
}

pub fn drip_off(out: &[Sound]) -> bool {
    out.iter()
        .any(|s| matches!(s, Sound::Drip { on: false, .. }))
}
