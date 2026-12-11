//! The landmarks against Hum's reach (`accord_world::body::reach`) and the chords their ground holds
//! on. The High Terrace's top is out of reach of every jump and catch under every chord but its own,
//! and on its own chord plain jumps climb it hop by hop. The Broken Chasm's far side holds on home
//! alone and stands beyond home's farthest leap from every rim, and its runway holds on the lean
//! alone and ends within a running jump and the full close's least throw of it: home must come in
//! the air. The Sunken Hollow's ground holds under alone, and its bridge meets the rim. A change on
//! the bench that breaks this fails here, and the log says the reach on every reload.

use accord_world::body::Context;
use accord_world::terrain::Shape;
use sonido_theory::{Cell, Ring};

use crate::Play;
use crate::testing::play;

/// The tops of landmark `group`'s platforms as they stand under `cell`: lifts risen on their
/// chord, bridges only under a minor one, ledges only on their own.
fn tops(o: &Play, group: u8, cell: Cell) -> Vec<f32> {
    let t = &o.garden.terrain;
    (0..t.platforms.len())
        .filter(|&p| t.platforms[p].group == Some(group))
        .filter_map(|p| t.top_on(p, cell))
        .collect()
}

/// The box round a shape: its least and its most x and z.
fn bounds(s: Shape) -> ([f32; 2], [f32; 2]) {
    match s {
        Shape::Disc { x, z, r } => ([x - r, z - r], [x + r, z + r]),
        Shape::Box { x, z, hx, hz, yaw } => {
            let (c, n) = (libm::cosf(yaw).abs(), libm::sinf(yaw).abs());
            let (ex, ez) = (hx * c + hz * n, hx * n + hz * c);
            ([x - ex, z - ez], [x + ex, z + ez])
        }
    }
}

/// How far the point `p` is from shape `s`, along the level: 0 on it.
fn off(s: Shape, p: [f32; 2]) -> f32 {
    match s {
        Shape::Disc { x, z, r } => ((p[0] - x).hypot(p[1] - z) - r).max(0.0),
        Shape::Box { x, z, hx, hz, yaw } => {
            let (dx, dz) = (p[0] - x, p[1] - z);
            let (n, c) = (libm::sinf(yaw), libm::cosf(yaw));
            let l = [c * dx + n * dz, -n * dx + c * dz];
            ((l[0].abs() - hx).max(0.0)).hypot((l[1].abs() - hz).max(0.0))
        }
    }
}

/// How far apart platforms `a` and `b` are, edge to edge, along the level (two boxes by the boxes
/// round them).
fn apart(o: &Play, a: usize, b: usize) -> f32 {
    let t = &o.garden.terrain;
    match (t.platforms[a].shape, t.platforms[b].shape) {
        (Shape::Disc { x, z, r }, other) | (other, Shape::Disc { x, z, r }) => {
            (off(other, [x, z]) - r).max(0.0)
        }
        (sa, sb) => {
            let ((la, ha), (lb, hb)) = (bounds(sa), bounds(sb));
            let gap = |i: usize| (lb[i] - ha[i]).max(la[i] - hb[i]).max(0.0);
            gap(0).hypot(gap(1))
        }
    }
}

/// How far platform `p` stands in from the rim of the gap it is in, at its nearest, by the box
/// round it (so a disc is said to be nearer than it is): 0 where it meets the rim.
fn from_rim(o: &Play, p: usize) -> f32 {
    let t = &o.garden.terrain;
    let m = t.platforms[p].shape.middle();
    let v = t
        .voids
        .iter()
        .find(|v| v.holds(m[0], m[1]))
        .expect("it stands in a gap");
    let (lo, hi) = bounds(t.platforms[p].shape);
    let edge = |i: usize| (lo[i] - (v.at[i] - v.half[i])).min(v.at[i] + v.half[i] - hi[i]);
    edge(0).min(edge(1)).max(0.0)
}

/// The farthest a body leaps on the level under `cell` without stepping the chord: its farthest
/// jump from a sprint, and the one dash the air allows.
fn farthest(o: &Play, cell: Cell) -> f32 {
    let feel = o.harmony.feel_of(cell);
    let leap = o
        .hum
        .moves
        .reach(feel.pull)
        .iter()
        .map(|r| r.sprint * feel.speed)
        .fold(0.0, f32::max);
    leap + o.combat.n.dodge.dash
}

/// Every chord there is.
fn every_chord() -> impl Iterator<Item = Cell> {
    (0..12u8).flat_map(|at| [Cell::major(at), Cell::minor(at)])
}

/// The chords platform `p` holds on while its landmark is not yet won.
fn holds(o: &Play, p: usize) -> Vec<Cell> {
    every_chord()
        .filter(|&c| o.garden.terrain.holds_on(p, c))
        .collect()
}

/// The platforms of the landmark whose chord is `cell`.
fn landmark(o: &Play, cell: Cell) -> Vec<usize> {
    let t = &o.garden.terrain;
    let g = t.landmarks.iter().find(|l| l.cell == cell).unwrap().group;
    (0..t.platforms.len())
        .filter(|&p| t.platforms[p].group == Some(g))
        .collect()
}

/// A catch at the hands, and the body's own reach, beyond a jump's carry: what a gap must keep
/// clear of it.
const SPARE: f32 = 1.5;

#[test]
fn the_chasm_needs_home_in_the_air() {
    let o = play();
    let home = o.harmony.home.cell();
    let lean = o.harmony.home.written([1, 0]);
    let ps = landmark(&o, lean);
    let find = |on: &[Cell]| ps.iter().copied().find(|&p| holds(&o, p) == on);
    let far = find(&[home]).expect("a far side that holds on home alone");
    let runway = find(&[lean]).expect("a runway that holds on the lean alone");
    assert!(find(&[]).is_some(), "and a broken span");
    // home alone never lands there: from every rim it stands beyond home's farthest leap
    let (out, best) = (from_rim(&o, far), farthest(&o, home));
    assert!(
        out > best + SPARE,
        "home alone leaps {best:.1} m and the far side is {out:.1} m out"
    );
    // from the runway's end, on the lean, a running jump off the ground and the full close's least
    // throw reach
    let feel = o.harmony.feel_of(lean);
    let single = o
        .hum
        .moves
        .reach(feel.pull)
        .iter()
        .filter(|r| r.when == Context::Ground)
        .map(|r| r.carry * feel.speed)
        .fold(0.0f32, f32::max);
    let (short, least) = (apart(&o, runway, far), o.harmony.ways.least);
    assert!(
        single + least >= short + SPARE,
        "{short:.1} m from the runway's end, and a single on the lean carries {single:.1}"
    );
    eprintln!(
        "the chasm: the far side {out:.1} m out, beyond home's {best:.1}; {short:.1} m from the \
         runway, a single on the lean {single:.1} and the least throw {least:.1}"
    );
}

#[test]
fn the_hollow_needs_under() {
    let o = play();
    let under = o.harmony.home.written([0, 1]);
    let minors: Vec<Cell> = every_chord().filter(|c| c.ring == Ring::Minor).collect();
    let ps = landmark(&o, under);
    for &p in &ps {
        assert_eq!(holds(&o, p), minors, "platform {p} holds under alone");
    }
    assert!(
        ps.iter().any(|&p| from_rim(&o, p) == 0.0),
        "and a bridge meets the rim"
    );
}

/// The highest top reached from the ground, a hop at most `hop` up at a time.
fn reached(tops: &[f32], hop: f32) -> f32 {
    let mut have = 0.0f32;
    loop {
        let next = tops
            .iter()
            .copied()
            .filter(|t| *t > have && *t <= have + hop)
            .fold(have, f32::max);
        if next == have {
            return have;
        }
        have = next;
    }
}

#[test]
fn the_terrace_needs_f_under_every_other_chord_and_on_f_plain_jumps_climb_it() {
    let o = play();
    let home = o.harmony.home.cell();
    let terrace = tops(&o, 0, home).into_iter().fold(0.0, f32::max);
    let lifts: Vec<Cell> = o
        .garden
        .terrain
        .platforms
        .iter()
        .filter(|p| p.group == Some(0))
        .filter_map(|p| p.lift.map(|l| l.0))
        .collect();
    assert!(!lifts.is_empty(), "the landmark has lifts");
    let hands = o.hum.figure.hands;
    let mut closest = (f32::MAX, home);
    for at in 0..12u8 {
        for cell in [Cell::major(at), Cell::minor(at)] {
            let pull = o.harmony.feel_of(cell).pull;
            let tops = tops(&o, 0, cell);
            if lifts.contains(&cell) {
                // on its chord, plain jumps from standing climb it, hop by hop
                let plain = o
                    .hum
                    .moves
                    .jumps
                    .values()
                    .filter(|j| j.when == Context::Ground)
                    .map(|j| j.rise)
                    .fold(0.0, f32::max)
                    / pull;
                assert!(
                    reached(&tops, plain) >= terrace,
                    "under {} plain jumps of {plain} m reach only {}",
                    cell.name(),
                    reached(&tops, plain)
                );
            } else {
                // every jump, caught at the hands, from the ground and every top
                let most = reached(&tops, o.hum.moves.highest(pull) + hands);
                let best = tops
                    .iter()
                    .copied()
                    .filter(|t| *t <= most)
                    .fold(0.0, f32::max)
                    + o.hum.moves.highest(pull)
                    + hands;
                assert!(
                    most < terrace,
                    "under {} the terrace ({terrace} m) is in reach",
                    cell.name()
                );
                if terrace - best < closest.0 {
                    closest = (terrace - best, cell);
                }
            }
        }
    }
    eprintln!(
        "the terrace needs F: closest under {}, {:.2} m to spare",
        closest.1.name(),
        closest.0
    );
}
