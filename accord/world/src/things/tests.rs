//! The things: what wakes, how a call is answered and passed on, and their notes.
use super::*;
use sonido_theory::Cell;

/// The chord's law and the Garden's things, from the repository's own content.
fn harmony() -> (Harmony, Things) {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
    let c = Content::load(dir).unwrap();
    let g = Harmony::from_content(&c).unwrap();
    let t = Things::from_content(&c, "places/garden/things.toml", &g.kinds, g.home).unwrap();
    (g, t)
}

#[test]
fn what_is_in_the_chord_wakes() {
    let (mut g, mut t) = harmony();
    g.cell = Cell::major(0);
    for _ in 0..200 {
        t.react(&g);
    }
    for i in 0..t.len() {
        let in_c = matches!(t.cell[i], 0 | 1);
        assert_eq!(t.light[i] > 0.5, in_c, "thing {i} at cell {}", t.cell[i]);
    }
}

#[test]
fn a_call_reaches_across_the_place_and_far_answers_are_softer() {
    let (g, mut t) = harmony();
    let mut out = Vec::new();
    let call = Call {
        at: 0,
        from: [0.0, -4.0],
        source: 100,
        strength: 1.0,
    };
    t.answer(&g, call);
    t.echo(&g, u64::MAX, [0.0, -4.0], 100, &mut out);
    // every aster in the Garden is struck, the farthest (48 m off) too
    for i in 0..t.len() {
        assert!(out.iter().any(|s| s.source == 100 + i as u32), "aster {i}");
    }
    // the near first, and of two in the chord the nearer louder
    let first = out.iter().min_by_key(|s| s.at).unwrap();
    let last = out.iter().max_by_key(|s| s.at).unwrap();
    assert!(first.at < last.at);
    let of = |i: usize| out.iter().find(|s| s.source == 100 + i as u32).unwrap();
    // aster-9 (C, 15.6 m off) and aster-5 (C, 36.5 m off)
    assert!(of(8).gain > of(4).gain, "{} {}", of(8).gain, of(4).gain);
}

#[test]
fn a_ring_passes_on_to_its_kin_and_no_thing_rings_twice_at_once() {
    let (g, mut t) = harmony();
    // only aster-9 is struck, hard: its kin (the same note or a fifth away, near) ring after it
    let mut out = Vec::new();
    t.strike(8, 0, 1.0);
    t.echo(&g, u64::MAX, [0.0, -4.0], 100, &mut out);
    assert_eq!(out[0].source, 108);
    assert!(out.len() > 1, "its kin answer");
    for s in &out[1..] {
        let i = (s.source - 100) as usize;
        let apart = sonido_theory::wheel::apart(t.note[8].cell(), t.note[i].cell());
        assert!(apart <= 1, "kin are the same note or a fifth away");
        assert!(s.at > 0, "after it, as its sound comes to them");
    }
    let mut sources: Vec<u32> = out.iter().map(|s| s.source).collect();
    sources.sort_unstable();
    sources.dedup();
    assert_eq!(sources.len(), out.len(), "each rings once");
}

#[test]
fn cells_are_their_fifths() {
    assert_eq!(note_of_cell(1), Note::FIFTH);
    assert_eq!(note_of_cell(11), Note::FOURTH);
    assert_eq!(note_of_cell(0), Note::C);
    assert_eq!(note_of_cell(2), Note::MAJOR_TONE);
}
