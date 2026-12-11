//! Hum's figure in light, as his figure file makes him (`content/figure.toml`) and as he stands now
//! (`Pose`: turned over, leaning, spinning, squashed as his moves show): its level rings, the
//! struts from the first ring up to the last, and the nose the way he faces, all through `map`
//! (the page laying him flat, the evening laying him down). A ring stays one round of light, its
//! axes turned and squashed with him.

use accord_draw::{Draw, Round};
use accord_world::figure::{Figure, Pose};

/// Draws `figure` standing as `pose` says, its lines `width` wide in `colour`; its rings lit from
/// the foot up as far as `lit` of them, the rest dark.
pub(super) fn figure(
    d: &mut Draw,
    figure: &Figure,
    pose: &Pose,
    width: f32,
    colour: [f32; 4],
    lit: usize,
    map: &dyn Fn([f32; 3]) -> [f32; 3],
) {
    for (i, ring) in figure.ring.iter().enumerate() {
        let colour = if i < lit {
            colour
        } else {
            [colour[0], colour[1], colour[2], colour[3] * 0.2]
        };
        let r = ring.radius;
        let round = Round {
            centre: pose.place([0.0, ring.at, 0.0]),
            radius: 1.0,
            u: pose.turn([r, 0.0, 0.0]),
            v: pose.turn([0.0, 0.0, r]),
            from: 0.0,
            to: std::f32::consts::TAU,
        };
        d.round(&round, 16, width, colour, map);
    }
    if let (Some(foot), Some(top)) = (figure.ring.first(), figure.ring.last()) {
        let n = figure.struts.count.max(1);
        for k in 0..n {
            let t = k as f32 * std::f32::consts::TAU / n as f32 + figure.struts.turn;
            let (c, s) = (t.cos(), t.sin());
            d.line3(
                map(pose.place([foot.radius * c, foot.at, foot.radius * s])),
                map(pose.place([top.radius * c, top.at, top.radius * s])),
                width,
                colour,
            );
        }
    }
    let (at, long) = (figure.nose.at, figure.nose.length);
    d.line3(
        map(pose.place([0.0, at, 0.0])),
        map(pose.place([0.0, at, long])),
        width,
        colour,
    );
}
