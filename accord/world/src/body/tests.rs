use super::*;

fn on(y: f32) -> Support {
    Support {
        y,
        carry: 0.0,
        platform: None,
        void: None,
    }
}

#[test]
fn a_jump_forgives_a_moment_late_off_an_edge_and_a_moment_early_before_a_landing() {
    let mut b = Body {
        y: 1.0,
        ..Body::default()
    };
    // walked off the edge: in the air, and a jump still goes for a few steps
    assert_eq!(b.fall(&on(0.0), 30.0), None);
    assert!(!b.grounded);
    assert!(b.jump(3.0, 0.68), "a jump just off the edge goes");
    // high in the air, a jump pressed is kept for the landing
    let mut b = Body {
        y: 5.0,
        grounded: false,
        ..Body::default()
    };
    // falling, and a few centimetres from the ground
    while b.y > 0.6 {
        b.fall(&on(0.0), 30.0);
    }
    assert!(!b.jump(3.0, 0.68), "no jump in the air");
    assert!(b.jump_waiting());
    let mut landed = false;
    for _ in 0..200 {
        if let Some(Landing::Ground(_)) = b.fall(&on(0.0), 30.0) {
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
    let mut b = Body::default();
    b.fall(&on(0.0), 30.0);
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
        if b.fall(&gap, 30.0) == Some(Landing::Lifted) {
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

fn moves() -> Moves {
    Moves {
        run: Run {
            run_speed: 12.0,
            sprint_speed: 20.0,
            full_s: 0.4,
            full_sprint_s: 0.7,
            reach: 1.48,
            brake: 36.0,
            stop_ease: 0.28,
            turn_slow: 12.0,
            pivot_below: 2.0,
            turn_walk: 6.0,
            turn_run: 12.0,
            turn_radius_sprint: 5.0,
            stick_dead: 0.12,
            stick_full: 0.85,
            stick_power: 1.2,
        },
        skid: Skid {
            angle: 1.92,
            speed: 5.0,
            brake: 40.0,
            turn_below: 1.5,
            leave: 3.0,
        },
    }
}

fn motion(stick: [f32; 2], sprint: bool) -> Motion {
    Motion {
        stick,
        sprint,
        yaw: 0.0,
        feel: Feel::default(),
    }
}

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
