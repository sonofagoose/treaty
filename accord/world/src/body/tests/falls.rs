use super::*;
use crate::body::*;

#[test]
fn a_jump_forgives_a_moment_late_off_an_edge_and_a_moment_early_before_a_landing() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body {
        y: 1.0,
        ..Body::default()
    };
    // walked off the edge: in the air, and a jump still goes for a few steps
    assert_eq!(fall(&mut b, &m, &on(0.0), false, &mut out), None);
    assert!(!b.grounded);
    assert!(
        b.jump(&m, &motion([0.0; 2], false), &mut out),
        "a jump just off the edge goes"
    );
    // high in the air, a jump pressed is kept for the landing
    let mut b = Body {
        y: 5.0,
        grounded: false,
        ..Body::default()
    };
    // falling, and a few centimetres from the ground
    while b.y > 0.6 {
        fall(&mut b, &m, &on(0.0), false, &mut out);
    }
    assert!(
        !b.jump(&m, &motion([0.0; 2], false), &mut out),
        "no jump in the air"
    );
    assert!(b.jump_waiting());
    let mut landed = false;
    for _ in 0..200 {
        if let Some(Landing::Ground(_)) = fall(&mut b, &m, &on(0.0), false, &mut out) {
            landed = true;
            break;
        }
    }
    assert!(
        landed && b.jump_waiting(),
        "the press waits for a landing a tenth of a second off"
    );
}

#[test]
fn a_fall_into_a_gap_lifts_hum_back_to_where_he_last_stood() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body::default();
    fall(&mut b, &m, &on(0.0), false, &mut out);
    assert_eq!(b.safe, [0.0, 0.0, 0.0]);
    b.x = 3.0;
    let gap = Support {
        y: -12.0,
        carry: 0.0,
        platform: None,
        void: Some(0),
    };
    let mut lifted = false;
    for _ in 0..400 {
        if fall(&mut b, &m, &gap, false, &mut out) == Some(Landing::Lifted) {
            lifted = true;
        }
        if lifted && !b.rescuing() {
            break;
        }
    }
    assert!(lifted, "never lifted");
    assert!(!b.rescuing() && b.grounded);
    assert!(b.x.abs() < 1e-4 && b.y.abs() < 1e-4, "{} {}", b.x, b.y);
}

#[test]
fn a_fall_onto_a_platform_over_a_gap_lands_on_it_and_keeps_where_he_last_stood() {
    let m = moves();
    let mut out = Vec::new();
    let mut b = Body::default();
    fall(&mut b, &m, &on(0.0), false, &mut out);
    // in the air over the gap, a bridge under him at 0
    b.x = 3.0;
    b.y = 2.0;
    b.grounded = false;
    let bridge = Support {
        y: 0.0,
        carry: 0.0,
        platform: Some(1),
        void: Some(0),
    };
    let mut landing = None;
    for _ in 0..120 {
        if let Some(l) = fall(&mut b, &m, &bridge, false, &mut out) {
            landing = Some(l);
            break;
        }
    }
    assert!(b.grounded && !b.rescuing(), "{landing:?}");
    assert_ne!(landing, Some(Landing::Lifted));
    assert_eq!(
        b.safe,
        [0.0, 0.0, 0.0],
        "a bridge over a gap is not firm ground"
    );
}

#[test]
fn a_ledge_just_missed_is_caught_and_climbed_and_not_caught_again_at_once() {
    let m = moves();
    let mut out = Vec::new();
    // falling just short of a ledge 2 m up, facing it (it lies up the page, its way out down)
    let ledge = Ledge {
        platform: 3,
        top: 2.0,
        rim: [0.0, -0.5],
        out: [0.0, 1.0],
    };
    let mut b = Body {
        y: 1.2,
        vy: -1.0,
        grounded: false,
        ..Body::default()
    };
    let still = motion([0.0; 2], false);
    let step = |b: &mut Body, out: &mut Vec<Moved>| {
        b.fall(
            &Fall {
                support: on(0.0),
                gravity: m.air.gravity,
                ledge: Some(ledge),
                moves: &m,
                motion: &still,
                hands: 1.1,
            },
            out,
        )
    };
    step(&mut b, &mut out);
    assert_eq!(b.hanging(), Some(3));
    assert!(out.contains(&Moved::Caught));
    for _ in 0..20 {
        step(&mut b, &mut out);
        if out.contains(&Moved::Climbed) {
            break;
        }
    }
    assert!(out.contains(&Moved::Climbed));
    assert!(b.grounded && (b.y - 2.0).abs() < 1e-4, "{}", b.y);
    // caught again and let go: not caught again for a while
    let mut b = Body {
        y: 1.2,
        vy: -1.0,
        grounded: false,
        ..Body::default()
    };
    step(&mut b, &mut out);
    let away = Motion {
        stick: [0.0, 1.0],
        ..motion([0.0; 2], false)
    };
    b.fall(
        &Fall {
            support: on(0.0),
            gravity: m.air.gravity,
            ledge: Some(ledge),
            moves: &m,
            motion: &away,
            hands: 1.1,
        },
        &mut out,
    );
    assert!(out.contains(&Moved::Dropped) && b.hanging().is_none());
    b.vy = -1.0;
    step(&mut b, &mut out);
    assert!(b.hanging().is_none(), "caught again at once");
}
