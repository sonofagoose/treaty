use super::*;

const HUM: solid::Body = solid::Body {
    reach: 0.42,
    tall: 1.0,
};

fn lift_and_bridge() -> Terrain {
    Terrain {
        file: String::new(),
        basin: None,
        names: vec!["lift".into(), "bridge".into()],
        platforms: vec![
            Platform {
                shape: Shape::Disc {
                    x: 0.0,
                    z: 0.0,
                    r: 2.0,
                },
                base_top: 1.0,
                thickness: 0.5,
                lift: Some((Cell::major(11), 3.0)),
                under: false,
                solid_on: None,
                broken: false,
                group: Some(0),
                top: 1.0,
                was_top: 1.0,
                solid: 1.0,
            },
            Platform {
                shape: Shape::Box {
                    x: 10.0,
                    z: 0.0,
                    hx: 1.0,
                    hz: 4.0,
                    yaw: 0.0,
                },
                base_top: 0.0,
                thickness: 0.3,
                lift: None,
                under: true,
                solid_on: None,
                broken: false,
                group: Some(1),
                top: 0.0,
                was_top: 0.0,
                solid: 0.15,
            },
        ],
        voids: vec![Void {
            at: [10.0, 0.0],
            half: [3.0, 3.0],
            floor: -12.0,
        }],
        channels: Vec::new(),
        landmarks: Vec::new(),
        landmark_names: Vec::new(),
        lift_ease_s: 0.35,
        under_ease_s: 0.25,
        ghost: 0.15,
        step_up: 0.45,
    }
}

#[test]
fn a_lift_rises_on_its_chord_and_carries_what_stands_on_it() {
    let mut t = lift_and_bridge();
    let s = t.support(0.5, 0.0, 1.0, HUM.reach);
    assert_eq!((s.y, s.platform), (1.0, Some(0)));
    // under F it rises, and what stands on it rises with it, step by step
    let mut feet = 1.0;
    for _ in 0..120 {
        t.step(Cell::major(11), 1.0 / 60.0);
        let s = t.support(0.5, 0.0, feet, HUM.reach);
        assert_eq!(s.platform, Some(0));
        feet = s.y;
    }
    assert!((feet - 4.0).abs() < 0.01, "{feet}");
    // home again it comes down
    for _ in 0..120 {
        t.step(Cell::major(0), 1.0 / 60.0);
    }
    assert!((t.platforms[0].top - 1.0).abs() < 0.01);
}

#[test]
fn a_body_steps_up_a_little_and_no_more() {
    let t = lift_and_bridge();
    // feet on the ground: a top 1 m up is too high to step onto, so it is a wall
    assert_eq!(t.support(0.5, 0.0, 0.0, HUM.reach).y, 0.0);
    assert_eq!(t.solids(0.0).len(), 1);
    // from 0.6 m up it is a step
    assert_eq!(t.support(0.5, 0.0, 0.6, HUM.reach).y, 1.0);
    assert!(t.solids(0.6).is_empty());
}

#[test]
fn under_makes_the_bridge_solid_and_over_lets_it_go() {
    let mut t = lift_and_bridge();
    // a ghost holds nothing: over the gap, the floor
    let s = t.support(10.0, 0.0, 0.0, HUM.reach);
    assert_eq!((s.y, s.void), (-12.0, Some(0)));
    // it holds the step the chord comes, its look easing after
    t.step(Cell::minor(0), 1.0 / 60.0);
    assert_eq!(t.support(10.0, 0.0, 0.0, HUM.reach).y, 0.0, "at once");
    for _ in 0..60 {
        t.step(Cell::minor(0), 1.0 / 60.0);
    }
    assert_eq!(t.support(10.0, 0.0, 0.0, HUM.reach).y, 0.0, "solid under");
    // going, it holds a moment as it fades
    t.step(Cell::major(0), 1.0 / 60.0);
    assert_eq!(t.support(10.0, 0.0, 0.0, HUM.reach).y, 0.0, "a moment");
    for _ in 0..60 {
        t.step(Cell::major(0), 1.0 / 60.0);
    }
    assert_eq!(
        t.support(10.0, 0.0, 0.0, HUM.reach).y,
        -12.0,
        "a ghost again"
    );
}

#[test]
fn a_ledge_holds_on_its_chord_alone_and_on_every_chord_once_its_landmark_is_won() {
    let mut t = lift_and_bridge();
    // the bridge made a ledge solid on G, in landmark 1, which has a channel
    t.platforms[1].under = false;
    t.platforms[1].solid_on = Some(Cell::major(1));
    t.channels.push(water::Channel {
        from: [0.0, 0.0],
        to: [1.0, 1.0],
        group: 1,
        flowing_since: None,
    });
    let settle = |t: &mut Terrain, cell| {
        for _ in 0..60 {
            t.step(cell, 1.0 / 60.0);
        }
    };
    for (cell, holds) in [
        (Cell::major(0), false),
        (Cell::major(1), true),
        (Cell::minor(1), false),
    ] {
        settle(&mut t, cell);
        assert_eq!(t.holds_on(1, cell), holds, "{}", cell.name());
        let y = t.support(10.0, 0.0, 0.0, HUM.reach).y;
        assert_eq!(y, if holds { 0.0 } else { -12.0 }, "{}", cell.name());
    }
    // won: it holds on every chord
    t.channels[0].flowing_since = Some(1);
    settle(&mut t, Cell::major(0));
    assert!(t.holds_on(1, Cell::major(0)));
    assert_eq!(t.support(10.0, 0.0, 0.0, HUM.reach).y, 0.0);
}

#[test]
fn a_broken_span_holds_on_no_chord_and_a_bridge_under_alone_until_their_landmark_is_won() {
    let mut t = lift_and_bridge();
    t.channels.push(water::Channel {
        from: [0.0, 0.0],
        to: [1.0, 1.0],
        group: 1,
        flowing_since: None,
    });
    let mut span = t.platforms[1];
    span.under = false;
    span.broken = true;
    t.platforms.push(span);
    let chords = [
        Cell::major(0),
        Cell::minor(0),
        Cell::major(1),
        Cell::minor(5),
    ];
    for cell in chords {
        let under = cell.ring == sonido_theory::Ring::Minor;
        assert_eq!(t.holds_on(1, cell), under, "the bridge, {}", cell.name());
        assert!(!t.holds_on(2, cell), "the span, {}", cell.name());
    }
    // won: the ground made whole
    t.channels[0].flowing_since = Some(1);
    for cell in chords {
        assert!(
            t.holds_on(1, cell) && t.holds_on(2, cell),
            "won, {}",
            cell.name()
        );
    }
}

#[test]
fn a_box_side_stops_a_body_below_its_top() {
    let mut t = lift_and_bridge();
    t.platforms[1].solid = 1.0;
    t.platforms[1].top = 2.0;
    t.platforms[1].thickness = 3.0;
    // walking at the box's long side from the left: stopped at its skin, and the side says its
    // way out (back to the left) and how tall it stands
    let (go, side) = t.walls([8.0, 0.0], [1.0, 0.0], 0.0, HUM);
    assert!((8.0 + go[0] - (9.0 - HUM.reach)).abs() < 1e-4, "{go:?}");
    let (out, tall) = side.unwrap();
    assert!(
        (out[0] + 1.0).abs() < 1e-4 && out[1].abs() < 1e-4,
        "{out:?}"
    );
    assert_eq!(tall, 3.0);
    // from above its top it walks on
    let (go, side) = t.walls([8.0, 0.0], [1.0, 0.0], 2.0, HUM);
    assert_eq!((go, side), ([1.0, 0.0], None));
}

#[test]
fn a_shapes_edge_is_its_nearest_rim_and_the_way_out_there() {
    let disc = Shape::Disc {
        x: 0.0,
        z: 0.0,
        r: 2.0,
    };
    let (rim, out, gap) = disc.edge(3.0, 0.0);
    assert_eq!((rim, out), ([2.0, 0.0], [1.0, 0.0]));
    assert!((gap - 1.0).abs() < 1e-5);
    // a box turned a quarter: its long side faces up and down the page
    let wall = Shape::Box {
        x: 0.0,
        z: 0.0,
        hx: 3.0,
        hz: 1.0,
        yaw: core::f32::consts::FRAC_PI_2,
    };
    let (rim, out, gap) = wall.edge(0.0, 4.0);
    assert!(
        (rim[1] - 3.0).abs() < 1e-4 && rim[0].abs() < 1e-4,
        "{rim:?}"
    );
    assert!((out[1] - 1.0).abs() < 1e-4, "{out:?}");
    assert!((gap - 1.0).abs() < 1e-4, "{gap}");
}

#[test]
fn the_gardens_terrain_reads() {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
    let t = Terrain::from_content(
        &Content::load(dir).unwrap(),
        "places/garden/terrain.toml",
        Home::default(),
    )
    .unwrap();
    assert!(!t.platforms.is_empty());
    assert!(t.channels.iter().any(|c| c.group == 0));
}
