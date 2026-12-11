//! Hum's part in the play, tried.
use super::*;
use crate::testing::*;

#[test]
fn under_the_garden_a_pillar_stops_hum_and_the_eye() {
    let mut o = play();
    o.act = Act::Free(Here::Below);
    o.scene.stand = 1.0;
    o.hum.follow.look = [0.0, 0.0];
    let p = o.below.terrain.platforms[0].shape.middle();
    o.hum.body.x = p[0] + 5.0;
    o.hum.body.z = p[1];
    // walking at it for five seconds, the stick turned by the view as the eye follows him
    let mut out = Vec::new();
    for k in 0..300u64 {
        let (dx, dz) = (p[0] - o.hum.body.x, p[1] - o.hum.body.z);
        let l = (dx * dx + dz * dz).sqrt().max(1e-3);
        let walk = Hands {
            stick: accord_world::body::world_to_stick([dx / l, dz / l], o.hum.steer.yaw()),
            ..Hands::default()
        };
        o.step(&walk, 1_000_000 + k * 800, &mut out);
        let (dx, dz) = (o.hum.body.x - p[0], o.hum.body.z - p[1]);
        assert!(
            (dx * dx + dz * dz).sqrt() >= 1.4 + 0.42 - 0.01,
            "inside the pillar at step {k}"
        );
    }
    // and he did come against it, and it sounded as he did
    let (dx, dz) = (o.hum.body.x - p[0], o.hum.body.z - p[1]);
    assert!((dx * dx + dz * dz).sqrt() < 1.4 + 0.42 + 0.3);
    assert!(
        out.iter()
            .any(|s| matches!(s, Sound::Strike(st) if st.source == Source::Knock.id()))
    );
    // the eye wishes to be behind him, which is inside the pillar: it is not
    o.hum.body.x = p[0];
    o.hum.body.z = p[1] - 2.3;
    let e = o.eye(2_000_000).eye;
    let (dx, dz) = (e[0] - p[0], e[2] - p[1]);
    assert!(
        (dx * dx + dz * dz).sqrt() >= 1.4 + 0.45,
        "the eye is in the pillar: {e:?}"
    );
    assert!(e[2] < p[1], "the eye went behind the pillar: {e:?}");
}

#[test]
fn hum_rides_a_lift_up_on_f_and_the_eye_keeps_out_of_the_terrace() {
    let mut o = play();
    o.act = Act::Free(Here::Above);
    o.scene.stand = 1.0;
    // on the second disc, a lift on F
    let lift = o
        .garden
        .terrain
        .platforms
        .iter()
        .position(|p| p.lift.is_some())
        .unwrap();
    let m = o.garden.terrain.platforms[lift].shape.middle();
    let rest = o.garden.terrain.platforms[lift].top;
    o.hum.body.x = m[0];
    o.hum.body.z = m[1];
    o.hum.body.y = rest;
    o.harmony.cell = sonido_theory::Cell::major(11);
    let mut out = Vec::new();
    for k in 0..180u64 {
        o.step(&Hands::default(), 1_000_000 + k * 800, &mut out);
    }
    let (h, top) = (
        o.garden.terrain.platforms[lift].lift.unwrap().1,
        o.garden.terrain.platforms[lift].top,
    );
    assert!((top - (rest + h)).abs() < 0.05, "{top}");
    assert!(
        (o.hum.body.y - top).abs() < 0.01,
        "he rode it up: {} {top}",
        o.hum.body.y
    );
    // by the terrace's foot, the view looking away from it (east, a bearing of a quarter turn),
    // the eye would stand inside it: it does not
    let terrace = o
        .garden
        .terrain
        .platforms
        .iter()
        .max_by(|a, b| a.top.total_cmp(&b.top))
        .unwrap()
        .shape;
    let accord_world::terrain::Shape::Disc { x, z, r } = terrace else {
        panic!("the terrace is a disc")
    };
    o.hum.body.x = x + r + 1.0;
    o.hum.body.z = z;
    o.hum.body.y = 0.0;
    o.harmony.cell = sonido_theory::Cell::major(0);
    o.hum.follow.look = [core::f32::consts::FRAC_PI_2, 0.0];
    let e = o.eye(2_000_000).eye;
    let (dx, dz) = (e[0] - x, e[2] - z);
    assert!(
        (dx * dx + dz * dz).sqrt() >= r,
        "the eye is in the terrace: {e:?}"
    );
}

#[test]
fn an_asters_stalk_stops_hum_and_the_eye_and_rings_when_he_runs_into_it() {
    let mut o = in_the_garden();
    o.hum.follow.look = [0.0, 0.0];
    let i = 0;
    let (x, z) = (o.garden.things.x[i], o.garden.things.z[i]);
    let foot = o.harmony.kinds[o.garden.things.kind[i]].1.foot;
    o.hum.body.x = x;
    o.hum.body.z = z + 8.0;
    // running at it for three seconds
    let mut out = Vec::new();
    for k in 0..180u64 {
        let (dx, dz) = (x - o.hum.body.x, z - o.hum.body.z);
        let l = (dx * dx + dz * dz).sqrt().max(1e-3);
        let run = Hands {
            stick: accord_world::body::world_to_stick([dx / l, dz / l], o.hum.steer.yaw()),
            ..Hands::default()
        };
        o.step(&run, 1_000_000 + k * 800, &mut out);
        let (dx, dz) = (o.hum.body.x - x, o.hum.body.z - z);
        assert!(
            (dx * dx + dz * dz).sqrt() >= foot + 0.42 - 0.01,
            "inside the stalk at step {k}"
        );
    }
    // it rang: a knock where he met it, and its head as the shake reached it
    assert_eq!(o.done.brushes, 1, "one brush rings once");
    assert!(o.garden.things.brushed[i] > 0);
    assert!(
        o.garden.things.rang[i] > o.garden.things.brushed[i],
        "the head rings after"
    );
    assert!(
        out.iter()
            .any(|s| matches!(s, Sound::Strike(st) if st.source == ANSWERS + i as u32))
    );
    // the eye wishes to be behind him, which is inside the stalk: it is not
    o.hum.body.x = x;
    o.hum.body.z = z - 1.5;
    let e = o.eye(2_000_000).eye;
    let (dx, dz) = (e[0] - x, e[2] - z);
    assert!(
        (dx * dx + dz * dz).sqrt() >= foot,
        "the eye is in the stalk: {e:?}"
    );
}
