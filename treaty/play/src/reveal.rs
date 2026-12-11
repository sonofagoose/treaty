//! The reveal (Claude's call, after Morgan's "cinematic 3D reveal moment"). As the page stands the
//! eye looks up at the asters' heads. Then, the first time Hum is free in the Garden, the eye (still
//! the scene's) turns and lifts until the nearest landmark not yet won stands whole in the frame,
//! with Hum before it and its dry channel running down to the basin, and its spring answers as it
//! comes into view. It holds a moment, then comes in behind Hum, facing it, and the right stick is
//! his. Taking the stick ends it at once. Its numbers are `[view]` in `opening.toml`.

use crate::call::spring_answer;
use crate::place::Heard;
use crate::{Act, Hands, Here, Play, Sound, ease, secs};

/// How far the reveal has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reveal {
    /// 0 not begun, 1 turning to the landmark, 2 holding, 3 coming in, 4 done.
    stage: u8,
    /// The bearing to the landmark.
    bearing: f32,
    /// When the hand took the view, if it ended it.
    ended: Option<u64>,
}

impl Play {
    /// The reveal's step, before the eye's.
    pub(crate) fn reveal(&mut self, hands: &Hands, now: u64, out: &mut Vec<Sound>) {
        if self.act != Act::Free(Here::Above) || self.under.second || self.scene.reveal.stage >= 4 {
            return;
        }
        let v = &self.n.view;
        if hands.look[0].abs().max(hands.look[1].abs()) > v.look_dead {
            self.scene.reveal.stage = 4;
            self.scene.reveal.ended = Some(now);
            return;
        }
        let t = secs(now.saturating_sub(self.since));
        let (turn, hold, come) = (v.reveal_turn, v.reveal_hold, v.reveal_in);
        let b = &self.hum.body;
        let terrain = &self.garden.terrain;
        let nearest = terrain
            .landmarks
            .iter()
            .filter(|l| !terrain.won(l.group))
            .min_by(|x, y| {
                let far = |s: [f32; 3]| (s[0] - b.x).powi(2) + (s[2] - b.z).powi(2);
                far(x.spring).total_cmp(&far(y.spring))
            })
            .copied();
        let Some(l) = nearest else {
            self.scene.reveal.stage = 4;
            return;
        };
        match self.scene.reveal.stage {
            0 => {
                let s = l.spring;
                let bearing = libm::atan2f(s[0] - b.x, -(s[2] - b.z));
                self.hum.follow.swing_to([bearing, v.reveal_dial], turn);
                self.scene.reveal.bearing = bearing;
                self.scene.reveal.stage = 1;
            }
            1 if t >= turn => {
                // its spring answers as it comes into view
                let won = terrain.won(l.group);
                out.push(Sound::Strike(spring_answer(
                    &self.n.call,
                    self.harmony.home,
                    &l,
                    won,
                    now,
                    1.0,
                )));
                self.garden.heard.push((Heard::Spring(l.group), now));
                self.scene.reveal.stage = 2;
            }
            2 if t >= turn + hold => {
                self.hum
                    .follow
                    .swing_to([self.scene.reveal.bearing, 0.0], come);
                self.scene.reveal.stage = 3;
            }
            3 if t >= turn + hold + come => self.scene.reveal.stage = 4,
            _ => {}
        }
    }

    /// How much higher than the dial says the eye looks in the reveal at `now`: from the asters'
    /// heads to the landmark as it turns, holding there, and back as it comes in; eased away in a
    /// moment once the hand has taken the view.
    #[must_use]
    pub fn reveal_gaze(&self, now: u64) -> f32 {
        let v = &self.n.view;
        let (turn, hold, come) = (v.reveal_turn, v.reveal_hold, v.reveal_in);
        let at = |t: f32| {
            if t < turn {
                v.reveal_look + (v.reveal_gaze - v.reveal_look) * ease(t / turn.max(0.01))
            } else if t < turn + hold {
                v.reveal_gaze
            } else {
                v.reveal_gaze * (1.0 - ease((t - turn - hold) / come.max(0.01)))
            }
        };
        match self.scene.reveal.ended {
            Some(e) => {
                at(secs(e.saturating_sub(self.since)))
                    * (1.0 - ease(secs(now.saturating_sub(e)) / 0.4))
            }
            None => at(secs(now.saturating_sub(self.since))),
        }
    }
}
