//! Hum's figure in light, as his figure file makes him (`content/figure.toml`): its level rings,
//! the struts from the first ring up to the last, and the nose the way he faces, all through `map`
//! (the page laying him flat, the evening laying him down).

use accord_draw::{Draw, Round};
use accord_world::figure::{Figure, Pose};

/// Draws `figure` standing as `pose` says, its lines `width` wide in `colour`.
pub(super) fn figure(
    d: &mut Draw,
    figure: &Figure,
    pose: &Pose,
    width: f32,
    colour: [f32; 4],
    map: &dyn Fn([f32; 3]) -> [f32; 3],
) {
    let [x, y, z] = pose.feet;
    for ring in &figure.ring {
        d.round(
            &Round::level([x, ring.at + y, z], ring.radius),
            16,
            width,
            colour,
            map,
        );
    }
    if let (Some(foot), Some(top)) = (figure.ring.first(), figure.ring.last()) {
        let n = figure.struts.count.max(1);
        for k in 0..n {
            let t = k as f32 * std::f32::consts::TAU / n as f32 + figure.struts.turn;
            d.line3(
                map([
                    x + foot.radius * t.cos(),
                    foot.at + y,
                    z + foot.radius * t.sin(),
                ]),
                map([
                    x + top.radius * t.cos(),
                    top.at + y,
                    z + top.radius * t.sin(),
                ]),
                width,
                colour,
            );
        }
    }
    let (fx, fz) = (pose.face.sin(), -pose.face.cos());
    let (at, long) = (figure.nose.at, figure.nose.length);
    d.line3(
        map([x, at + y, z]),
        map([x + long * fx, at + y, z + long * fz]),
        width,
        colour,
    );
}
