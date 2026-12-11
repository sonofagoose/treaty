use super::*;
use crate::body::*;

#[test]
fn each_jump_rises_as_its_row_says_standing_and_at_a_run() {
    let m = moves();
    let mut out = Vec::new();
    for (speed, want) in [(0.0, 2.1), (12.0, 3.0)] {
        let mut b = Body {
            speed,
            ..Body::default()
        };
        assert!(b.jump(&m, &motion([0.0; 2], false), &mut out));
        let top = peak(&mut b, &m, 1000);
        assert!(
            (top - want).abs() < 0.03,
            "at {speed} m/s: {top}, not {want}"
        );
    }
}

#[test]
fn a_tap_peaks_at_its_part_of_the_jump_and_holding_longer_goes_higher() {
    let m = moves();
    let mut out = Vec::new();
    let mut last = 0.0;
    for held in [0, 3, 6, 10, 16, 1000] {
        let mut b = Body {
            speed: 12.0,
            ..Body::default()
        };
        b.jump(
            &m,
            &Motion {
                jump_held: true,
                ..motion([0.0; 2], false)
            },
            &mut out,
        );
        let top = peak(&mut b, &m, held);
        if held == 0 {
            assert!((top - 0.52 * 3.0).abs() < 0.05, "a tap: {top}");
        }
        // early taps all aim at the tap's height, a step's timing apart
        assert!(top >= last - 0.01, "held {held} steps: {top} under {last}");
        last = top;
    }
    assert!((last - 3.0).abs() < 0.03, "held: {last}");
}

#[test]
fn landing_at_speed_chains_a_second_jump_and_a_triple_and_then_starts_again() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body {
        speed: 12.0,
        ..Body::default()
    };
    let mut kinds = Vec::new();
    for _ in 0..4 {
        out.clear();
        b.speed = 12.0;
        b.jump(&m, &motion([0.0; 2], false), &mut out);
        if let Some(Moved::Jumped { row }) = out.last() {
            kinds.push(m.row(*row).unwrap().0.to_string());
        }
        while fall(&mut b, &m, &on(0.0), true, &mut out).is_none() {}
    }
    assert_eq!(kinds, ["single", "second", "triple", "single"]);
    // landing slow, no chain
    let mut b = Body {
        speed: 12.0,
        ..Body::default()
    };
    b.jump(&m, &motion([0.0; 2], false), &mut out);
    while fall(&mut b, &m, &on(0.0), true, &mut out).is_none() {}
    b.speed = 3.0;
    out.clear();
    b.jump(&m, &motion([0.0; 2], false), &mut out);
    assert_eq!(
        out,
        vec![Moved::Jumped {
            row: index(&m, "single")
        }]
    );
}

#[test]
fn b_in_a_skid_is_the_side_somersault_facing_the_stick() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body {
        speed: 12.0,
        ..Body::default()
    };
    b.walk(&m, &motion([0.0, 1.0], false), 16.0, &mut out);
    assert!(matches!(b.act, Act::Skid { .. }));
    out.clear();
    assert!(b.jump(&m, &motion([0.0, 1.0], false), &mut out));
    assert_eq!(
        out,
        vec![Moved::Jumped {
            row: index(&m, "side")
        }]
    );
    assert!(
        (b.face.abs() - core::f32::consts::PI).abs() < 1e-3,
        "{}",
        b.face
    );
    assert!((b.speed - 3.0).abs() < 1e-4, "{}", b.speed);
}

#[test]
fn a_spun_stick_makes_a_spin_and_a_skids_throw_does_not() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body::default();
    // the stick round once in a third of a second
    for k in 0..20 {
        let a = k as f32 / 20.0 * core::f32::consts::TAU;
        b.walk(
            &m,
            &motion([libm::sinf(a), -libm::cosf(a)], false),
            16.0,
            &mut out,
        );
    }
    out.clear();
    b.speed = 0.0;
    b.jump(&m, &motion([0.0, -1.0], false), &mut out);
    assert_eq!(
        out,
        vec![Moved::Jumped {
            row: index(&m, "spin")
        }]
    );
    // thrown from up to down through the middle: no spin
    let mut b = Body::default();
    for k in 0..20 {
        let y = -1.0 + 2.0 * k as f32 / 19.0;
        b.walk(&m, &motion([0.0, y], false), 16.0, &mut out);
    }
    out.clear();
    b.speed = 0.0;
    b.pulled = None;
    b.jump(&m, &motion([0.0, 1.0], false), &mut out);
    assert_ne!(
        out,
        vec![Moved::Jumped {
            row: index(&m, "spin")
        }]
    );
}

#[test]
fn a_wall_kick_goes_only_off_a_tall_wall() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body {
        y: 2.0,
        grounded: false,
        speed: 8.0,
        ..Body::default()
    };
    // a wall ahead of him, up the page: its way out is down the page
    b.touched([0.0, 1.0], 3.0);
    assert!(b.jump(&m, &motion([0.0; 2], false), &mut out));
    assert!(out.contains(&Moved::Kicked));
    assert!(
        (b.face.abs() - core::f32::consts::PI).abs() < 1e-3,
        "{}",
        b.face
    );
    assert!((b.speed - 0.6 * 12.0).abs() < 1e-3);
    // a disc's thin rim: no kick, the press kept for the landing
    let mut b = Body {
        y: 2.0,
        grounded: false,
        ..Body::default()
    };
    b.touched([0.0, 1.0], 0.6);
    assert!(!b.jump(&m, &motion([0.0; 2], false), &mut out));
    assert!(b.jump_waiting());
}

#[test]
fn the_reach_table_follows_the_arc_with_its_float_and_its_fall() {
    // Gameguy's arc, and a plain one: the table's height and time aloft are the body's own
    for (float, falls) in [(0.75, 1.25), (1.0, 1.0)] {
        let mut m = moves();
        m.air.float = float;
        m.air.fall = falls;
        let mut b = Body {
            speed: 12.0,
            ..Body::default()
        };
        let mut out = Vec::new();
        assert!(b.jump(&m, &motion([0.0; 2], false), &mut out));
        let (mut top, mut steps) = (0.0f32, 0u32);
        for _ in 0..600 {
            steps += 1;
            if fall(&mut b, &m, &on(0.0), true, &mut Vec::new()).is_some() {
                break;
            }
            top = top.max(b.y);
        }
        let r = m.reach(1.0);
        let single = &r[index(&m, "single")];
        assert!(
            (single.run - top).abs() < 0.05,
            "{float} {falls}: the table says {} m, the body rose {top} m",
            single.run
        );
        let aloft = steps as f32 / 60.0;
        assert!(
            (single.aloft - aloft).abs() < 2.5 / 60.0,
            "{float} {falls}: the table says {} s, the body was aloft {aloft} s",
            single.aloft
        );
    }
}
