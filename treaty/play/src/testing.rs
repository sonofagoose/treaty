//! What the tests start from.

use super::*;

/// The play from the repository's own content, from sample 0.
pub fn play() -> Play {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
    Play::from_content(&Content::load(dir).unwrap(), 0).unwrap()
}

/// The play in the Garden with the page stood, the drops' beat at 0, Hum by the spigot's foot.
pub fn in_the_garden() -> Play {
    let mut o = play();
    o.act = Act::Free(Here::Above);
    o.scene.stand = 1.0;
    o.clock = Clock::new(o.clock.bpm(), 0);
    let f = o.foot();
    o.hum.body.x = f[0] + 3.0;
    o.hum.body.z = f[2] + 3.0;
    o
}

pub fn drip_off(out: &[Sound]) -> bool {
    out.iter()
        .any(|s| matches!(s, Sound::Drip { on: false, .. }))
}
