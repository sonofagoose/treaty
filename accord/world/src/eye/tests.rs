use super::*;
use crate::body::stick_to_world;

/// Gameguy's view (`game/src/world/world.zig`, at its tag), as content gives it.
pub(super) fn view() -> View {
    let key = |u, rise, far, fov, aim| Key {
        u,
        rise,
        far,
        fov,
        aim,
    };
    View {
        back: 6.5,
        up: 1.95,
        aim: 0.02,
        fov: 55.0,
        shoulder: 0.42,
        pivot: 0.5,
        shoulder_fold: 0.5,
        page_from: 0.85,
        reveal_look: 0.62,
        reveal_dial: 0.5,
        reveal_gaze: 0.3,
        reveal_turn: 2.2,
        reveal_pass: 1.5,
        reveal_hold: 1.2,
        reveal_in: 1.4,
        follow_rate: 0.0,
        follow_sprint: 0.0,
        follow_after: 45,
        follow_within: 2.2,
        follow_ease_in: 30,
        drag: 0.12,
        trail_most: 0.5,
        run_back: 3.0,
        run_up: 0.4,
        run_wider: 3.0,
        view_run_ease: 0.08,
        wheel_after: 0.33,
        clear: 0.5,
        look_dead: 0.15,
        look_power: 1.8,
        turn_most: 2.4,
        dial_most: 1.67,
        look_ease: 0.24,
        dial_soft: 0.15,
        invert_turn: false,
        invert_tilt: false,
        band_up: 6.0,
        band_down: 1.0,
        anchor_ease: 0.25,
        anchor_snap: 20.0,
        return_rate: 3.0,
        return_idle: 0.0,
        recentre_s: 0.3,
        focus_dial: 0.3,
        fight_floor: 0.4,
        fight_linger: 120,
        fall_floor: 0.5,
        fall_past: 1.05,
        floors_after: 120,
        floors_ease_s: 0.6,
        latch_least: 0.5,
        latch_within: 0.26,
        dial: vec![
            key(-1.0, -0.014, 5.4, 58.0, 0.34),
            key(0.4, 0.4712, 16.0, 53.0, 0.16),
            key(0.7, 1.1868, 33.0, 50.0, 0.05),
            key(1.0, core::f32::consts::FRAC_PI_2, 52.0, 45.0, 0.0),
        ],
    }
}

fn watch(body: &Body) -> Watch<'_> {
    Watch {
        look: [0.0; 2],
        stick: [0.0; 2],
        recentre: false,
        focus: None,
        fight: false,
        sprint: false,
        body,
        run_speed: 12.0,
        launch: 17.6,
        solids: &[],
        middle: 0.6,
    }
}

/// The eye's way into the screen on the ground, and the screen's right there.
fn ways(f: &Follow) -> ([f32; 2], [f32; 2]) {
    let e = f.behind(&view(), &Body::default(), 0.0, &[], 0.6);
    let (dx, dz) = (e.look[0] - e.eye[0], e.look[2] - e.eye[2]);
    let l = (dx * dx + dz * dz).sqrt();
    let into = [dx / l, dz / l];
    // looking along `into` with up +y, the screen's right is into × up
    (into, [-into[1], into[0]])
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

#[test]
fn the_left_stick_walks_the_way_the_eye_looks_at_any_turn() {
    for yaw in [0.0, 0.7, 1.571, 2.6, -1.2, 3.1] {
        let f = Follow {
            look: [yaw, 0.0],
            ..Follow::default()
        };
        let (into, right) = ways(&f);
        let up = stick_to_world([0.0, -1.0], yaw);
        let r = stick_to_world([1.0, 0.0], yaw);
        assert!(
            dot(up, into) > 0.999,
            "pushed up at {yaw}: {up:?}, the eye looks {into:?}"
        );
        assert!(
            dot(r, right) > 0.999,
            "pushed right at {yaw}: {r:?}, the right {right:?}"
        );
    }
}

#[test]
fn the_right_stick_turns_the_view_and_moves_the_dial_the_way_it_is_pushed() {
    let (v, body) = (view(), Body::default());
    let mut f = Follow::default();
    let (into, _) = ways(&f);
    for _ in 0..20 {
        f.step(
            &v,
            &Watch {
                look: [-1.0, 0.0],
                ..watch(&body)
            },
        );
    }
    let (turned, _) = ways(&f);
    let left = [into[1], -into[0]];
    assert!(
        dot(turned, left) > 0.2,
        "pushed left it looks left: {turned:?} from {into:?}"
    );
    let slope =
        |e: &Eye| (e.look[1] - e.eye[1]) / (e.look[0] - e.eye[0]).hypot(e.look[2] - e.eye[2]);
    let before = f.behind(&v, &body, 0.0, &[], 0.6);
    for _ in 0..20 {
        f.step(
            &v,
            &Watch {
                look: [0.0, -1.0],
                ..watch(&body)
            },
        );
    }
    let after = f.behind(&v, &body, 0.0, &[], 0.6);
    assert!(
        f.look[1] < 0.0,
        "pushed up the dial goes down: {}",
        f.look[1]
    );
    assert!(
        slope(&after) > slope(&before) + 0.05 && after.eye[1] < before.eye[1],
        "pushed up the eye comes down and looks up: {} from {}",
        slope(&after),
        slope(&before)
    );
    // reversed, pushed left it looks right
    let v = View {
        invert_turn: true,
        ..view()
    };
    let mut f = Follow::default();
    for _ in 0..20 {
        f.step(
            &v,
            &Watch {
                look: [-1.0, 0.0],
                ..watch(&body)
            },
        );
    }
    let (turned, _) = ways(&f);
    assert!(
        dot(turned, left) < -0.2,
        "inverted, pushed left it looks right"
    );
}

#[test]
fn the_dial_never_overshoots_its_keys() {
    let v = view();
    let mut keys: Vec<Key> = v.dial.clone();
    keys.push(dial_at(&v, 0.0));
    keys.sort_by(|a, b| a.u.total_cmp(&b.u));
    for pair in keys.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for i in 0..=50 {
            let u = a.u + (b.u - a.u) * i as f32 / 50.0;
            let k = dial_at(&v, u);
            for (x, lo, hi) in [
                (k.rise, a.rise, b.rise),
                (k.far, a.far, b.far),
                (k.fov, a.fov, b.fov),
                (k.aim, a.aim, b.aim),
            ] {
                let (lo, hi) = (lo.min(hi), lo.max(hi));
                assert!(
                    x >= lo - 1e-3 && x <= hi + 1e-3,
                    "at {u}: {x} past {lo}..{hi}"
                );
            }
        }
    }
    // and the walking view is Gameguy's: 6.5 m back, 1.95 m up
    let k = dial_at(&v, 0.0);
    assert!((k.far * k.rise.cos() - 6.5).abs() < 1e-3);
    assert!((k.far * k.rise.sin() + v.pivot - 1.95).abs() < 1e-3);
}

#[test]
fn left_to_itself_the_eye_never_turns() {
    let v = View {
        drag: 0.0,
        ..view()
    };
    let mut f = Follow::default();
    let mut body = Body::default();
    body.speed = 12.0;
    // ten seconds of running round in a circle, the right stick at rest
    for k in 0..600 {
        body.face = k as f32 * 0.02;
        body.x += libm::sinf(body.face) * 0.2;
        body.z -= libm::cosf(body.face) * 0.2;
        f.step(&v, &watch(&body));
    }
    assert_eq!(f.look[0], 0.0, "it turned by itself");
}

#[test]
fn a_jump_leaves_the_eye_where_it_was_and_a_climb_moves_it() {
    let v = view();
    let mut f = Follow::default();
    let mut body = Body::default();
    f.step(&v, &watch(&body));
    let low = f.behind(&v, &body, 0.0, &[], 0.6).eye[1];
    // a jump 3 m up: the eye stays
    body.y = 3.0;
    body.grounded = false;
    for _ in 0..20 {
        f.step(&v, &watch(&body));
    }
    let jumping = f.behind(&v, &body, 0.0, &[], 0.6).eye[1];
    assert!((jumping - low).abs() < 1e-4, "{jumping} from {low}");
    // standing on a platform 4 m up: it comes up with him
    body.y = 4.0;
    body.grounded = true;
    for _ in 0..40 {
        f.step(&v, &watch(&body));
    }
    let up = f.behind(&v, &body, 0.0, &[], 0.6).eye[1];
    assert!((up - low - 4.0).abs() < 0.01, "{up} from {low}");
    // hopping on from there over a gap, the ground far below him: it stays with the platform
    body.grounded = false;
    body.y = 5.5;
    for _ in 0..20 {
        f.step(&v, &watch(&body));
    }
    let hop = f.behind(&v, &body, 0.0, &[], 0.6).eye[1];
    assert!((hop - up).abs() < 1e-4, "{hop} from {up}");
    // falling well below it: it follows him down
    body.y = 1.0;
    for _ in 0..40 {
        f.step(&v, &watch(&body));
    }
    let down = f.behind(&v, &body, 0.0, &[], 0.6).eye[1];
    assert!((down - low - 1.0).abs() < 0.01, "{down} from {low}");
}

#[test]
fn a_solid_pulls_the_eye_in_at_once_and_only_a_stick_lets_it_back_out() {
    let v = view();
    let body = Body::default();
    let mut f = Follow::default();
    // a pillar 3 m behind him, between him and the eye
    let pillar = [Solid {
        x: 0.0,
        z: 3.0,
        r: 0.6,
        y0: 0.0,
        y1: 10.0,
    }];
    f.step(
        &v,
        &Watch {
            solids: &pillar,
            ..watch(&body)
        },
    );
    let pulled = f.pull;
    assert!(pulled < 0.5, "pulled in at once: {pulled}");
    // the pillar gone: with nothing moving, the eye stays in
    for _ in 0..60 {
        f.step(&v, &watch(&body));
    }
    assert!((f.pull - pulled).abs() < 1e-6, "{} from {pulled}", f.pull);
    // a stick moves: it goes back out
    for _ in 0..60 {
        f.step(
            &v,
            &Watch {
                stick: [0.0, -0.6],
                ..watch(&body)
            },
        );
    }
    assert!(f.pull > pulled + 0.2, "{} from {pulled}", f.pull);
}

#[test]
fn r3_puts_the_eye_behind_him_or_facing_a_danger() {
    let v = view();
    let mut body = Body::default();
    body.face = 1.2;
    let mut f = Follow::default();
    f.step(
        &v,
        &Watch {
            recentre: true,
            ..watch(&body)
        },
    );
    for _ in 0..30 {
        f.step(&v, &watch(&body));
    }
    assert!((f.look[0] - 1.2).abs() < 1e-3, "behind him: {}", f.look[0]);
    // a danger to his left and ahead: the view turns to face it, a little higher
    f.step(
        &v,
        &Watch {
            recentre: true,
            focus: Some([-10.0, 0.0, -10.0]),
            ..watch(&body)
        },
    );
    for _ in 0..30 {
        f.step(&v, &watch(&body));
    }
    let to = libm::atan2f(-10.0, 10.0);
    assert!((f.look[0] - to).abs() < 1e-3, "{} not {to}", f.look[0]);
    assert!((f.look[1] - v.focus_dial).abs() < 1e-3);
}

#[test]
fn the_floors_wait_for_the_hand_to_rest() {
    let v = view();
    let body = Body::default();
    let mut f = Follow::default();
    // the hand on the stick a moment, then a fight
    f.step(
        &v,
        &Watch {
            look: [0.5, 0.0],
            ..watch(&body)
        },
    );
    let fight = |f: &mut Follow, n: usize| {
        for _ in 0..n {
            f.step(
                &v,
                &Watch {
                    fight: true,
                    ..watch(&body)
                },
            );
        }
    };
    fight(&mut f, 100);
    assert!(
        f.dial(&v) < 0.01,
        "not while the hand is near: {}",
        f.dial(&v)
    );
    fight(&mut f, 120);
    assert!(f.dial(&v) > v.fight_floor - 0.01, "risen: {}", f.dial(&v));
    // taking the stick starts the dial from where the view is
    let was = f.dial(&v);
    f.step(
        &v,
        &Watch {
            look: [0.5, 0.0],
            fight: true,
            ..watch(&body)
        },
    );
    assert!((f.look[1] - was).abs() < 1e-3, "{} from {was}", f.look[1]);
}
