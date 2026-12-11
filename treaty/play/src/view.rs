//! The eye on Hum: the follow that the right stick and R3 move, the left stick's frame taken from
//! it, and the scene's eye, from the page seen from above to the view behind him.

use accord_world::body::Context;
use accord_world::eye::{Eye, Watch};

use crate::{Act, Ending, Hands, Here, Opening, Play, ease, secs};

impl Play {
    /// The eye follows (`accord_world::eye`): the right stick and R3 move it, it rides the ground
    /// Hum stands on, and rises in a fight; then the left stick's frame is taken from it, held while
    /// the stick holds its way (`accord_world::steer`). Before the fight and the walk, so that both
    /// read this step's view.
    pub(crate) fn follow(&mut self, hands: &Hands) {
        let threat = (self.act == Act::Free(Here::Above))
            .then(|| self.combat.threat(&self.garden.pack, &self.clock))
            .flatten();
        let solids = self.solids();
        let watch = Watch {
            look: hands.look,
            stick: hands.stick,
            recentre: hands.recentre,
            // R3 turns to what Drip points at: a danger, or the way on
            focus: threat.map(|t| t.at).or_else(|| self.beckons()),
            fight: threat.is_some(),
            sprint: hands.sprint,
            body: &self.hum.body,
            run_speed: self.hum.moves.run.run_speed,
            launch: self.hum.moves.launch_of(Context::Ground),
            solids: &solids,
            middle: self.hum.figure.middle,
        };
        self.hum.follow.step(&self.n.view, &watch);
        let v = &self.n.view;
        let by_hand = hands.look[0].abs().max(hands.look[1].abs()) > v.look_dead;
        self.hum.steer.step(
            hands.stick,
            self.hum.follow.look[0],
            by_hand,
            v.latch_least,
            v.latch_within,
        );
    }

    /// Where the eye is: from straight above while the page lies flat, behind Hum once it stands.
    pub fn eye(&self, now: u64) -> Eye {
        let page = self.n.page;
        let closing = match self.act {
            Act::Opening(Opening::Dark)
            | Act::Opening(Opening::Wake)
            | Act::Opening(Opening::Walk)
            | Act::Opening(Opening::Hang) => 0.0,
            Act::Opening(Opening::Close) => {
                ease(secs(now - self.since) / self.n.time.close.max(0.1))
            }
            _ => 1.0,
        };
        let frame = page.frame + (page.close - page.frame) * closing;
        let m = self.mouth();
        let lip = self.lay(m);
        let hum = [self.hum.body.x, self.hum.body.z];
        // at first Hum is low on the page, the commotion above him; closing, the frame holds both
        // closing, it centres near Drip, Hum below him: `on_drip` of the way from Drip to Hum
        let cx = hum[0] + (lip[0] + (hum[0] - lip[0]) * page.on_drip - hum[0]) * closing;
        let cz = (hum[1] - page.frame * 0.22)
            + (lip[2] + (hum[1] - lip[2]) * page.on_drip - (hum[1] - page.frame * 0.22)) * closing;
        let fov = page.fov.to_radians();
        let height = frame * 0.5 / libm::tanf(fov * 0.5);
        let above = Eye {
            eye: [cx, height, cz + 0.001],
            look: [cx, 0.0, cz],
            up: [0.0, 0.0, -1.0],
            fov_deg: page.fov,
        };
        if self.scene.stand <= 0.0 {
            return above;
        }
        if matches!(
            self.act,
            Act::Ending(Ending::Lie)
                | Act::Ending(Ending::River)
                | Act::Ending(Ending::Island)
                | Act::Ending(Ending::Song)
                | Act::Ending(Ending::Night)
                | Act::Dawn
        ) {
            let t = secs(now.saturating_sub(self.since));
            let rise = match self.act {
                Act::Ending(Ending::Lie) => ease(t / self.evening.lie.max(0.1)),
                _ => 1.0,
            };
            let h = 4.0 + (self.evening.river_height - 4.0) * rise;
            return Eye {
                eye: [self.hum.body.x, h, self.hum.body.z + 6.0 + 10.0 * rise],
                look: [self.hum.body.x, 0.0, self.hum.body.z - 4.0 * rise],
                up: [0.0, 1.0, 0.0],
                fov_deg: self.evening.river_fov,
            };
        }
        let v = &self.n.view;
        // the reveal: as the page stands the eye looks up at the asters' heads, then settles
        let gaze = match self.act {
            Act::Opening(Opening::Rise) => v.reveal_look * self.scene.stand,
            Act::Free(Here::Above) if !self.under.second => {
                v.reveal_look
                    * (1.0 - ease(secs(now.saturating_sub(self.since)) / v.reveal_settle.max(0.1)))
            }
            _ => 0.0,
        };
        // behind Hum, never inside a solid nor behind one
        let behind = self.hum.follow.behind(
            v,
            &self.hum.body,
            gaze,
            &self.solids(),
            self.hum.figure.middle,
        );
        let k = self.scene.stand;
        let mix = |a: [f32; 3], b: [f32; 3]| {
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ]
        };
        let up = mix(above.up, behind.up);
        let l = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2])
            .sqrt()
            .max(1e-6);
        Eye {
            eye: mix(above.eye, behind.eye),
            look: mix(above.look, behind.look),
            up: [up[0] / l, up[1] / l, up[2] / l],
            fov_deg: above.fov_deg + (behind.fov_deg - above.fov_deg) * k,
        }
    }
}
