//! A ring running out along the ground from where a ring kind came down. It passes Hum once: in
//! the air on its level, he clears it and the pocket opens; on the ground and touchable, it is a
//! blow. It runs at the world's speed, so it slows in the pocket and in thick time.

use sonido_theory::Cell;

use super::motion::flat;
use super::{Combat, Out, Pack, Turn};

/// A ring on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundRing {
    /// The creature it came from, and its chord.
    pub id: usize,
    pub cell: Cell,
    /// Where it came down, and the beat it came down on.
    pub from: [f32; 3],
    pub land: u64,
    /// How far it has run, how fast it runs and how far it goes, metres.
    pub radius: f32,
    pub speed: f32,
    pub reach: f32,
    /// Whether it has passed Hum.
    pub passed: bool,
}

impl Combat {
    /// The rings run out; each that reaches Hum is cleared or strikes, once.
    pub(super) fn run_rings(&mut self, t: &Turn, pack: &mut Pack, out: &mut Vec<Out>) {
        let mut rings = std::mem::take(&mut self.rings);
        for r in &mut rings {
            r.radius += r.speed * t.dt;
            let d = flat(r.from, t.hum);
            if r.passed || r.radius < d {
                continue;
            }
            r.passed = true;
            // on a level under it, it runs over him; in the air above its own, he clears it
            // however high; standing on its level, it strikes
            let h = self.n.hit.height;
            if d > r.reach || t.hum[1] < r.from[1] - h {
                continue;
            }
            if t.aloft {
                out.push(Out::Cleared {
                    id: r.id,
                    at: t.now,
                });
                self.open_pocket(pack, r.land, t, out);
            } else if t.hum[1] <= r.from[1] + h && !t.untouchable && !self.in_pocket(t.now) {
                let way = [t.hum[0] - r.from[0], t.hum[2] - r.from[2]];
                self.blow(pack, t, way, out);
            }
        }
        rings.retain(|r| r.radius <= r.reach);
        self.rings = rings;
    }
}
