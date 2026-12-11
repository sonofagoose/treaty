//! The landmarks against Hum's reach (`accord_world::body::reach`): each landmark's top is out of
//! reach of every jump and catch under every chord but its own, and on its own chord plain jumps
//! climb it hop by hop. A change of a jump's height or of a landmark on the bench that breaks this
//! fails here, and the log says the reach on every reload.

use accord_world::body::Context;
use sonido_theory::{Cell, Ring};

use crate::Play;
use crate::testing::play;

/// The tops of landmark `group`'s platforms as they stand under `cell`: lifts risen on their
/// chord, bridges only under a minor one.
fn tops(o: &Play, group: u8, cell: Cell) -> Vec<f32> {
    o.garden
        .terrain
        .platforms
        .iter()
        .filter(|p| p.group == Some(group) && (!p.under || cell.ring == Ring::Minor))
        .map(|p| match p.lift {
            Some((c, h)) if c == cell => p.base_top + h,
            _ => p.base_top,
        })
        .collect()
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
