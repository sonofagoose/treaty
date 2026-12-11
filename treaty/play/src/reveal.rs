//! The reveal (Claude's call, after Morgan's "cinematic 3D reveal moment"). As the page stands the
//! eye looks up at the asters' heads. Then, the first time Hum is free in the Garden, the eye (still
//! the scene's) turns and lifts until a landmark not yet won stands whole in the frame, and passes
//! each of them in turn, every spring answering as the eye comes to it, so that the Garden shows
//! what there is to do in it: those farthest round from the nearest first, so that it sweeps once,
//! and the nearest last. It holds there a moment, with Hum before it and its dry channel running
//! down to the basin, then comes in behind Hum, facing it, and the right stick is his. Taking the
//! stick ends it at once. Its numbers are `[view]` in `opening.toml`.

use crate::call::spring_answer;
use crate::place::Heard;
use core::f32::consts::{PI, TAU};

use crate::{Act, Hands, Here, Play, Sound, ease, secs};

/// The most landmarks the reveal passes.
const PASSES: usize = 8;

/// How far the reveal has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reveal {
    /// 0 not begun, 1 passing the landmarks, 2 holding on the last, 3 coming in, 4 done.
    stage: u8,
    /// The landmarks it passes, in order, the nearest last: their groups and their bearings.
    groups: [u8; PASSES],
    bearings: [f32; PASSES],
    count: u8,
    /// The one it is passing, and when the eye comes to it, in seconds from the act's start.
    pass: u8,
    reach: f32,
    /// When it begins to come in behind Hum, in seconds from the act's start.
    out: f32,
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
            self.tell(format!(
                "the reveal: the hand takes the view, at {:.1} s",
                secs(now)
            ));
            return;
        }
        let t = secs(now.saturating_sub(self.since));
        let (turn, pass, hold, come) = (v.reveal_turn, v.reveal_pass, v.reveal_hold, v.reveal_in);
        let dial = v.reveal_dial;
        // walking, he wants to go: the view comes in behind him now, the way he faces, and stays
        // his (Claude's: the camera is moved by the hand, never by itself while he moves)
        let walking = hands.stick[0].hypot(hands.stick[1]) > self.hum.moves.run.stick_dead;
        if walking && matches!(self.scene.reveal.stage, 1 | 2) {
            let face = self.hum.body.face;
            let r = &mut self.scene.reveal;
            r.out = t;
            r.stage = 3;
            self.hum.follow.swing_to([face, 0.0], come);
            self.tell(format!(
                "the reveal: he walks, and the view comes in behind him, at {:.1} s",
                secs(now)
            ));
            return;
        }
        match self.scene.reveal.stage {
            0 => {
                let b = &self.hum.body;
                let terrain = &self.garden.terrain;
                let bearing = |s: [f32; 3]| libm::atan2f(s[0] - b.x, -(s[2] - b.z));
                let far = |s: [f32; 3]| (s[0] - b.x).powi(2) + (s[2] - b.z).powi(2);
                let unwon = || terrain.landmarks.iter().filter(|l| !terrain.won(l.group));
                let Some(near) = unwon().min_by(|x, y| far(x.spring).total_cmp(&far(y.spring)))
                else {
                    self.scene.reveal.stage = 4;
                    return;
                };
                // farthest round from the nearest first, so that the eye sweeps once
                let b0 = bearing(near.spring);
                let round = |a: f32| (a - b0 + PI).rem_euclid(TAU) - PI;
                let mut order: Vec<(f32, u8, f32)> = unwon()
                    .map(|l| {
                        let a = bearing(l.spring);
                        (round(a).abs(), l.group, a)
                    })
                    .collect();
                order.sort_by(|x, y| y.0.total_cmp(&x.0));
                let r = &mut self.scene.reveal;
                r.count = order.len().min(PASSES) as u8;
                for (k, &(_, g, a)) in order.iter().take(PASSES).enumerate() {
                    r.groups[k] = g;
                    r.bearings[k] = a;
                }
                r.pass = 0;
                r.reach = turn;
                r.out = turn + f32::from(r.count - 1) * pass + hold;
                r.stage = 1;
                self.hum.follow.swing_to([r.bearings[0], dial], turn);
            }
            1 if t >= self.scene.reveal.reach => {
                // the landmark it has come to: its spring answers
                let r = self.scene.reveal;
                let g = r.groups[usize::from(r.pass)];
                let terrain = &self.garden.terrain;
                if let Some(&l) = terrain.landmarks.iter().find(|l| l.group == g) {
                    let won = terrain.won(g);
                    out.push(Sound::Strike(spring_answer(
                        &self.n.call,
                        self.harmony.home,
                        &l,
                        won,
                        now,
                        1.0,
                    )));
                    self.garden.heard.push((Heard::Spring(g), now));
                    self.tell(format!(
                        "the reveal: landmark {} answers, at {:.1} s",
                        g + 1,
                        secs(now)
                    ));
                }
                let r = &mut self.scene.reveal;
                if r.pass + 1 < r.count {
                    r.pass += 1;
                    r.reach += pass;
                    let to = r.bearings[usize::from(r.pass)];
                    self.hum.follow.swing_to([to, dial], pass);
                } else {
                    r.stage = 2;
                }
            }
            2 if t >= self.scene.reveal.out => {
                let r = &mut self.scene.reveal;
                let last = r.bearings[usize::from(r.count.max(1) - 1)];
                r.stage = 3;
                self.hum.follow.swing_to([last, 0.0], come);
            }
            3 if t >= self.scene.reveal.out + come => self.scene.reveal.stage = 4,
            _ => {}
        }
    }

    /// Whether the reveal has the view: turning to the landmarks, passing them, or holding on the
    /// last, before it comes in behind Hum.
    #[must_use]
    pub fn revealing(&self) -> bool {
        self.act == Act::Free(Here::Above)
            && !self.under.second
            && matches!(self.scene.reveal.stage, 0..=2)
    }

    /// How much higher than the dial says the eye looks in the reveal at `now`: from the asters'
    /// heads to the first landmark as it turns, holding there as it passes the rest and rests on
    /// the last, and back as it comes in, from wherever it was when it began to come in; eased
    /// away in a moment once the hand has taken the view.
    #[must_use]
    pub fn reveal_gaze(&self, now: u64) -> f32 {
        let v = &self.n.view;
        let (turn, come) = (v.reveal_turn, v.reveal_in);
        let r = &self.scene.reveal;
        let out = if r.stage >= 1 { r.out } else { f32::MAX };
        let held = |t: f32| {
            if t < turn {
                v.reveal_look + (v.reveal_gaze - v.reveal_look) * ease(t / turn.max(0.01))
            } else {
                v.reveal_gaze
            }
        };
        let at = |t: f32| {
            if t < out {
                held(t)
            } else {
                held(out) * (1.0 - ease((t - out) / come.max(0.01)))
            }
        };
        match r.ended {
            Some(e) => {
                at(secs(e.saturating_sub(self.since)))
                    * (1.0 - ease(secs(now.saturating_sub(e)) / 0.4))
            }
            None => at(secs(now.saturating_sub(self.since))),
        }
    }
}
