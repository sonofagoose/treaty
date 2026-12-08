//! Solids stop (CLAUDE.md, "Solid things hide and stop": Morgan, 2026-11-26, "objects in the world
//! shouldn't be see-through/clippy right?"). A solid is never passed through, by Hum or by the eye.
//! Hiding is the drawing's: a solid is drawn black and hides the light behind it. Stopping is this:
//! Hum's step is pushed out of every solid it would end inside, and the eye is pulled in along its
//! line to Hum rather than stand inside one or behind one. Gameguy's `world/footing.zig` and
//! `body/eye.zig`, carried for the solids the evenings have so far, which are all upright rounds.

/// An upright round: a post, a stalk, a pillar, from `y0` up to `y1`, of radius `r`, at `x`, `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub y0: f32,
    pub y1: f32,
}

/// Hum's body, for meeting solids: a round of `reach` from his feet to `tall` above them.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub reach: f32,
    pub tall: f32,
}

/// What a step met: the step Hum can take, and the solid he came against, if one, with the way out
/// of it and how tall it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    pub go: [f32; 2],
    pub against: Option<usize>,
    pub out: Option<([f32; 2], f32)>,
}

/// Pushes the step `go` from `at` (Hum's feet at height `feet`) out of every solid it would end
/// inside, three passes at most; a step that would still end inside one is not taken, unless Hum
/// began inside it, when he may walk out.
#[must_use]
pub fn against(solids: &[Solid], at: [f32; 2], go: [f32; 2], feet: f32, body: Body) -> Met {
    let mut go = go;
    let mut met = None;
    let mut out = None;
    for _ in 0..3 {
        let mut pushed = false;
        for (i, s) in solids.iter().enumerate() {
            if feet >= s.y1 || feet + body.tall <= s.y0 {
                continue;
            }
            let (dx, dz) = (at[0] + go[0] - s.x, at[1] + go[1] - s.z);
            let d = (dx * dx + dz * dz).sqrt();
            let skin = s.r + body.reach;
            if d >= skin {
                continue;
            }
            // out along the line from its middle; from its very middle, back the way he came
            let (nx, nz) = if d > 1e-4 {
                (dx / d, dz / d)
            } else {
                let l = (go[0] * go[0] + go[1] * go[1]).sqrt().max(1e-6);
                (-go[0] / l, -go[1] / l)
            };
            let by = skin - d;
            go = [go[0] + nx * by, go[1] + nz * by];
            met = Some(i);
            out = Some(([nx, nz], s.y1 - s.y0));
            pushed = true;
        }
        if !pushed {
            break;
        }
    }
    let inside = |p: [f32; 2]| {
        solids.iter().any(|s| {
            let (dx, dz) = (p[0] - s.x, p[1] - s.z);
            feet < s.y1
                && feet + body.tall > s.y0
                && (dx * dx + dz * dz).sqrt() < s.r + body.reach - 0.005
        })
    };
    if inside([at[0] + go[0], at[1] + go[1]]) && !inside(at) {
        go = [0.0, 0.0];
    }
    Met {
        go,
        against: met,
        out,
    }
}

/// The eye kept out of solids: on the line from `from` (Hum's middle) toward the eye's wish `to`,
/// the first solid the line meets pulls the eye in to just before it, `clear` off its skin so the
/// screen's near edge never slices it. Standing so close to a solid that its clearance takes Hum in
/// too, the eye comes in to that clearance short of the solid itself, however near Hum that is.
#[must_use]
pub fn sight(solids: &[Solid], from: [f32; 3], to: [f32; 3], clear: f32) -> [f32; 3] {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
    // where the line goes into a round of radius `r` about the solid, from outside it, if it does
    let enter = |s: &Solid, r: f32| -> Option<f32> {
        let (ox, oz) = (from[0] - s.x, from[2] - s.z);
        let a = d[0] * d[0] + d[2] * d[2];
        let c = ox * ox + oz * oz - r * r;
        if a < 1e-9 || c <= 0.0 {
            return None;
        }
        let b = 2.0 * (ox * d[0] + oz * d[2]);
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }
        let t = (-b - disc.sqrt()) / (2.0 * a);
        let y = from[1] + d[1] * t;
        ((0.0..1.0).contains(&t) && y >= s.y0 - clear && y <= s.y1 + clear).then_some(t)
    };
    let mut first = 1.0f32;
    for s in solids {
        let t = match (enter(s, s.r + clear), enter(s, s.r)) {
            (Some(grown), _) => grown,
            (None, Some(skin)) => (skin - clear / len).max(0.0),
            (None, None) => continue,
        };
        first = first.min(t);
    }
    let t = first.max(0.15 / len);
    [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t]
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: Solid = Solid {
        x: 0.0,
        z: 0.0,
        r: 1.0,
        y0: 0.0,
        y1: 10.0,
    };
    const HUM: Body = Body {
        reach: 0.4,
        tall: 1.0,
    };

    #[test]
    fn a_step_into_a_post_ends_at_its_skin() {
        let m = against(&[POST], [-3.0, 0.0], [2.0, 0.0], 0.0, HUM);
        assert!((m.go[0] - 1.6).abs() < 1e-4, "{:?}", m.go);
        assert_eq!(m.against, Some(0));
        // a step that passes by it is untouched
        let m = against(&[POST], [-3.0, 2.0], [2.0, 0.0], 0.0, HUM);
        assert_eq!(m.go, [2.0, 0.0]);
        assert_eq!(m.against, None);
        // over the top of it, he is not stopped
        let m = against(&[POST], [-3.0, 0.0], [2.0, 0.0], 10.5, HUM);
        assert_eq!(m.go, [2.0, 0.0]);
    }

    #[test]
    fn the_eye_comes_in_front_of_a_post_rather_than_lose_hum_behind_it() {
        let from = [0.0, 1.0, 5.0];
        let to = [0.0, 1.0, -5.0];
        let e = sight(&[POST], from, to, 0.5);
        // the post's skin, grown by the clearance, is at z = 1.5
        assert!((e[2] - 1.5).abs() < 1e-3, "{e:?}");
        // with nothing in the way the eye stays where it wished
        let e = sight(&[POST], [5.0, 1.0, 5.0], [5.0, 1.0, -5.0], 0.5);
        assert_eq!(e, [5.0, 1.0, -5.0]);
        // Hum against the post, the eye wished behind it: it stays on Hum's side, short of the skin
        let e = sight(&[POST], [0.0, 1.0, 1.4], [0.0, 1.0, -5.0], 0.5);
        assert!(e[2] > 1.0 && e[2] <= 1.4, "{e:?}");
    }
}
