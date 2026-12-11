use super::*;
use crate::body::*;

#[test]
fn a_full_push_reaches_a_run_and_a_sprint_in_the_times_content_gives() {
    let m = moves();
    for (sprint, top, full) in [(false, 12.0, 0.4), (true, 20.0, 0.7)] {
        let mut b = Body::default();
        let mut out = Vec::new();
        let mut steps = 0;
        while b.speed < top * 0.999 && steps < 600 {
            b.walk(&m, &motion([0.0, -1.0], sprint), 16.0, &mut out);
            steps += 1;
        }
        let t = steps as f32 / 60.0;
        assert!(
            (t - full).abs() < 0.04,
            "sprint {sprint}: {t} s, not {full}"
        );
        // quick at first and easing near the top: at three tenths of the time, well ahead of a
        // straight climb
        let mut b = Body::default();
        for _ in 0..(full * 60.0 * 0.3) as usize {
            b.walk(&m, &motion([0.0, -1.0], sprint), 16.0, &mut out);
        }
        assert!(
            b.speed > top * 0.3 * 1.3,
            "{} at three tenths of the time",
            b.speed
        );
    }
}

#[test]
fn the_turn_has_no_step_in_it_and_stays_tight_at_a_run() {
    let r = moves().run;
    let mut v = 0.0f32;
    while v < 20.0 {
        let (a, b) = (r.turn_rate(v), r.turn_rate(v + 0.01));
        assert!((a - b).abs() < 0.1, "a step at {v}: {a} to {b}");
        v += 0.01;
    }
    assert!((r.turn_rate(0.0) - 12.0).abs() < 1e-4);
    assert!(
        (r.turn_rate(12.0) - 12.0).abs() < 1e-4,
        "{}",
        r.turn_rate(12.0)
    );
    assert!(
        (r.turn_rate(20.0) - 4.0).abs() < 1e-3,
        "{}",
        r.turn_rate(20.0)
    );
}

#[test]
fn a_reversal_at_speed_skids_then_faces_the_new_way() {
    let m = moves();
    let mut b = Body {
        speed: 12.0,
        ..Body::default()
    };
    let mut out = Vec::new();
    // running up the page, the stick thrown down
    b.walk(&m, &motion([0.0, 1.0], false), 16.0, &mut out);
    assert_eq!(out, vec![Moved::Skidded]);
    assert!(matches!(b.act, Act::Skid { .. }));
    let z0 = b.z;
    let mut steps = 1;
    while matches!(b.act, Act::Skid { .. }) && steps < 120 {
        b.walk(&m, &motion([0.0, 1.0], false), 16.0, &mut out);
        steps += 1;
    }
    let t = steps as f32 / 60.0;
    assert!((t - (12.0 - 1.5) / 40.0).abs() < 0.04, "skidded {t} s");
    assert!(b.z < z0, "it slid on along the old way");
    assert!(
        (b.face.abs() - core::f32::consts::PI).abs() < 1e-3,
        "{}",
        b.face
    );
    assert_eq!(b.speed, 3.0);
    assert_eq!(out.len(), 1, "one skid");
    // at a walk the same throw only turns
    let mut b = Body {
        speed: 3.0,
        ..Body::default()
    };
    let mut out = Vec::new();
    b.walk(&m, &motion([0.0, 1.0], false), 16.0, &mut out);
    assert!(out.is_empty() && b.act == Act::Run);
}

#[test]
fn aloft_one_burst_and_one_leap_and_landing_gives_them_back() {
    let m = moves();
    let d = Dodge {
        speed: 16.0,
        time: 0.2,
        iframes: 0.2,
        cooldown: 0.0,
        on: Face::Right,
        dash: 6.0,
        dash_s: 0.15,
    };
    let mut b = Body::default();
    // on the ground, as often as the cooldown lets
    assert!(b.dash([0.0, -1.0], &d) && b.dash([0.0, -1.0], &d));
    assert!(b.leap([0.0, -1.0], 2.0, 0.15) && b.leap([0.0, -1.0], 2.0, 0.15));
    // aloft: one dash or dodge, and one leap
    b.grounded = false;
    assert!(b.dash([0.0, -1.0], &d), "the first burst aloft");
    assert!(!b.dodge([1.0, 0.0], &d), "and no second, a dodge or a dash");
    assert!(!b.dash([0.0, -1.0], &d));
    assert!(b.leap([0.0, -1.0], 2.0, 0.15), "the first leap aloft");
    assert!(!b.leap([0.0, -1.0], 2.0, 0.15), "and no second");
    // landed, both come back
    b.grounded = true;
    let mut out = Vec::new();
    b.walk(&m, &motion([0.0; 2], false), 16.0, &mut out);
    b.grounded = false;
    assert!(b.dodge([1.0, 0.0], &d) && b.leap([0.0, -1.0], 2.0, 0.15));
}
