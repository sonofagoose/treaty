use super::*;

/// The fight and the Garden's creatures, stepped together.
pub(super) struct Fighting {
    pub(super) c: Combat,
    pub(super) p: Pack,
}

impl Fighting {
    pub(super) fn step(&mut self, t: &Turn, out: &mut Vec<Out>) {
        self.c.step(t, &mut self.p, out);
    }
}

pub(super) fn combat() -> Fighting {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
    let content = Content::load(dir).unwrap();
    let c = Combat::from_content(&content).unwrap();
    let p = Pack::from_content(
        &content,
        "places/garden/creatures.toml",
        &c.n.kinds,
        Home::default(),
    )
    .unwrap();
    Fighting { c, p }
}

/// Hum a few metres off the nipper, on its level.
pub(super) fn turn<'a>(clock: &'a Clock, now: u64, c: &Fighting) -> Turn<'a> {
    let home = c.p.creatures[0].home;
    Turn {
        now,
        dt: 1.0 / 60.0,
        clock,
        window: 0.175,
        hum: [home[0] + 3.0, home[1], home[2]],
        face: 0.0,
        untouchable: true,
        aloft: false,
        held: false,
        sound_speed: 60.0,
        home: Home::default(),
        cell: Cell::major(0),
        third: false,
        strike: false,
        dodged: false,
        hum_held: false,
    }
}

#[test]
fn a_nipper_lands_only_on_beats_two_and_four() {
    let mut c = combat();
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    for step in 0..3_600u64 {
        c.step(&turn(&clock, step * 800, &c), &mut out);
    }
    let lands: Vec<u64> = out
        .iter()
        .filter_map(|o| match o {
            Out::Landed { at, .. } => Some(*at),
            _ => None,
        })
        .collect();
    assert!(lands.len() >= 8, "{lands:?}");
    for at in lands {
        let (k, off) = clock.nearest(at);
        assert!(off < 1e-6, "on the beat");
        assert!(
            [2, 4].contains(&clock.in_bar(k)),
            "beat {k} is {}",
            clock.in_bar(k)
        );
    }
}

#[test]
fn a_dodge_on_the_landing_tick_opens_a_four_beat_pocket_at_96() {
    let mut c = combat();
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    let mut land_at = None;
    for step in 0..1_200u64 {
        let now = step * 800;
        let mut t = turn(&clock, now, &c);
        t.untouchable = false;
        if let Some(l) = land_at
            && now <= l
            && l < now + 800
        {
            t.dodged = true;
            t.untouchable = true;
        }
        c.step(&t, &mut out);
        if land_at.is_none() {
            land_at = c.c.threat(&c.p, &clock).map(|th| th.land_at);
        }
        if out.iter().any(|o| matches!(o, Out::Pocket { .. })) {
            break;
        }
    }
    let (at, until) = out
        .iter()
        .find_map(|o| match o {
            Out::Pocket { at, until } => Some((*at, *until)),
            _ => None,
        })
        .expect("no pocket");
    let land = land_at.unwrap();
    assert!(at >= land);
    assert_eq!(
        until,
        land + 4 * 30_000,
        "four beats at 96, ending on a beat"
    );
    assert!(c.c.in_pocket(at) && !out.iter().any(|o| matches!(o, Out::Hit { .. })));
}

#[test]
fn strikes_calm_twice_as_fast_in_its_chord() {
    let calm_after = |cell: Cell| {
        let mut c = combat();
        let clock = Clock::new(96, 0);
        let mut t = turn(&clock, 15_000, &c);
        t.strike = true;
        t.cell = cell;
        c.step(&t, &mut Vec::new());
        c.p.creatures[0].calm
    };
    let own = calm_after(Cell::major(11));
    let other = calm_after(Cell::major(1));
    assert!(other > 0.0);
    assert!((own / other - 2.0).abs() < 1e-4, "{own} {other}");
}

#[test]
fn three_blows_knock_hum_down_and_lose_nothing_healed() {
    let mut c = combat();
    let mut home = c.p.creatures[0];
    home.state = State::Healed { orbit: 0.0 };
    c.c.band.push(home);
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    for step in 0..6_000u64 {
        let mut t = turn(&clock, step * 800, &c);
        t.untouchable = false;
        c.step(&t, &mut out);
        if out.iter().any(|o| matches!(o, Out::Down { .. })) {
            break;
        }
    }
    let hits = out.iter().filter(|o| matches!(o, Out::Hit { .. })).count();
    assert_eq!(hits, 3, "down on the third");
    assert!(out.iter().any(|o| matches!(o, Out::Down { .. })));
    assert!(c.c.band[0].healed(), "nothing healed is lost");
    assert_eq!(c.c.composure, c.c.n.hit.composure, "and he gets up whole");
}

/// Steps the fight with Hum by the nipper until its first landing is due, then calls `at_landing`
/// on each step's turn from `from_before` samples before that landing on.
fn around_the_first_landing(
    from_before: i64,
    adjust: impl Fn(&mut Turn, u64, u64),
) -> (Fighting, Vec<Out>) {
    let mut c = combat();
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    let mut land_at = None;
    for step in 0..1_500u64 {
        let now = step * 800;
        let mut t = turn(&clock, now, &c);
        t.untouchable = false;
        if let Some(l) = land_at
            && now as i64 >= l as i64 - from_before
        {
            adjust(&mut t, now, l);
        }
        c.step(&t, &mut out);
        if land_at.is_none() {
            land_at = c.c.threat(&c.p, &clock).map(|th| th.land_at);
        }
        if land_at.is_some_and(|l| now > l + 48_000) {
            break;
        }
    }
    (c, out)
}

#[test]
fn a_dodge_just_after_the_landing_still_meets_it() {
    // dodging on the first step past the landing, within the late grace
    let (_, out) = around_the_first_landing(0, |t, now, land| {
        if now > land && now <= land + 800 {
            t.dodged = true;
            t.untouchable = true;
        }
    });
    assert!(
        out.iter().any(|o| matches!(o, Out::Pocket { .. })),
        "a late dodge opens the pocket"
    );
    assert!(
        !out.iter().any(|o| matches!(o, Out::Hit { .. })),
        "and no blow"
    );
    // and three steps late, 50 ms or so: the blow waited for it
    let (_, out) = around_the_first_landing(0, |t, now, land| {
        if now > land + 1_600 && now <= land + 2_400 {
            t.dodged = true;
            t.untouchable = true;
        }
    });
    assert!(out.iter().any(|o| matches!(o, Out::Pocket { .. })));
    assert!(!out.iter().any(|o| matches!(o, Out::Hit { .. })));
}

#[test]
fn a_dodge_far_from_the_landing_opens_nothing() {
    // on the landing tick, but from across the terrace's edge: it saves him, it opens no pocket
    let (_, out) = around_the_first_landing(0, |t, now, land| {
        if now <= land && land < now + 800 {
            t.dodged = true;
            t.hum[0] += 30.0;
        }
        t.untouchable = true;
    });
    assert!(!out.iter().any(|o| matches!(o, Out::Pocket { .. })));
}

#[test]
fn no_dodge_and_the_blow_lands_just_after_the_beat() {
    let (_, out) = around_the_first_landing(0, |_, _, _| {});
    let landed = out
        .iter()
        .find_map(|o| match o {
            Out::Landed { at, .. } => Some(*at),
            _ => None,
        })
        .unwrap();
    let hit = out
        .iter()
        .find_map(|o| match o {
            Out::Hit { at, .. } => Some(*at),
            _ => None,
        })
        .expect("a blow");
    // the late grace, a part of the beat's window (0.175 s at 96), and no more than a step past it
    let late = (combat().c.n.pocket.late_part * 0.175 * 48_000.0) as u64;
    assert!(
        hit >= landed + late && hit <= landed + late + 800,
        "{landed} {hit} {late}"
    );
}

#[test]
fn the_grace_goes_with_the_tempo() {
    // at 60 a minute the window is at its ceiling, at 160 at its floor, and the grace follows it
    let c = combat();
    let window = |bpm: u32| {
        let n = crate::pulse::PulseNumbers {
            default_bpm: 96,
            min_bpm: 60,
            max_bpm: 160,
            window_beat_frac: 0.28,
            window_floor_s: 0.11,
            window_ceil_s: 0.20,
            count_taps: 4,
            count_even: 0.12,
        };
        Clock::new(bpm, 0).window_s(&n)
    };
    let grace = |bpm: u32| {
        let clock = Clock::new(bpm, 0);
        let mut t = turn(&clock, 0, &c);
        t.window = window(bpm);
        c.c.late(&t)
    };
    assert!(grace(60) > grace(96) && grace(96) > grace(160));
    assert_eq!(grace(96), (0.6 * 0.175 * 48_000.0f32) as u64);
}

#[test]
fn a_calm_creature_drifts_toward_hum_and_stops_short() {
    let mut c = combat();
    c.p.creatures[0].state = State::Listening { bars_left: 4 };
    let clock = Clock::new(96, 0);
    let home = c.p.creatures[0].home;
    let mut out = Vec::new();
    let far = |c: &Fighting, hum: [f32; 3]| {
        let a = c.p.creatures[0].at;
        ((a[0] - hum[0]).powi(2) + (a[2] - hum[2]).powi(2)).sqrt()
    };
    let mut t = turn(&clock, 0, &c);
    t.hum = [home[0] + 4.5, home[1], home[2]];
    let before = far(&c, t.hum);
    for step in 0..240u64 {
        let mut t = turn(&clock, step * 800, &c);
        t.hum = [home[0] + 4.5, home[1], home[2]];
        c.step(&t, &mut out);
    }
    let after = far(&c, [home[0] + 4.5, home[1], home[2]]);
    assert!(after < before, "{before} {after}");
    assert!(after >= 2.99, "it stops short: {after}");
    assert_eq!(c.p.creatures[0].at[1], home[1], "on its own height");
}

#[test]
fn a_fight_left_a_while_lets_its_missed_beats_go() {
    // a calm creature listening, the fight stepped, then left for twenty bars (Hum under the
    // Garden): coming back, it has lost one bar of its listening at most, not the twenty it missed
    let mut c = combat();
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    for step in 0..60u64 {
        c.step(&turn(&clock, step * 800, &c), &mut out);
    }
    c.p.creatures[0].state = State::Listening { bars_left: 4 };
    let back = 60 * 800 + 80 * clock.beat();
    c.step(&turn(&clock, back, &c), &mut out);
    match c.p.creatures[0].state {
        State::Listening { bars_left } => assert!(bars_left >= 3, "{bars_left} bars left"),
        other => panic!("it no longer listens: {other:?}"),
    }
}

#[test]
fn while_time_is_thick_the_pack_waits_and_nothing_lands() {
    // a nipper winding up at Hum; then the whole wheel open for two bars: its landing waits a beat
    // for each beat, and nothing lands until the wheel closes
    let mut c = combat();
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    let mut step = 0u64;
    while !matches!(c.p.creatures[0].state, State::WindUp { .. }) && step < 1_200 {
        c.step(&turn(&clock, step * 800, &c), &mut out);
        step += 1;
    }
    let State::WindUp { land, .. } = c.p.creatures[0].state else {
        panic!("it never wound up");
    };
    out.clear();
    let until = step * 800 + 8 * clock.beat();
    while step * 800 < until {
        let mut t = turn(&clock, step * 800, &c);
        t.held = true;
        c.step(&t, &mut out);
        step += 1;
    }
    assert!(
        !out.iter().any(|o| matches!(o, Out::Landed { .. })),
        "nothing lands"
    );
    match c.p.creatures[0].state {
        State::WindUp { land: now, .. } => assert!(now >= land + 7, "{land} then {now}"),
        other => panic!("{other:?}"),
    }
}

/// The nipper listening and standing still, Hum on its level `far` metres south of it facing
/// `face`, turning to the nearest within `turning` reaches; he strikes once and the fight goes on
/// for 40 steps.
fn struck_from(far: f32, face: f32, turning: f32) -> Vec<Out> {
    let mut c = combat();
    c.c.n.strike.turn = turning;
    for k in &mut c.c.n.kinds {
        k.walk_speed = 0.0;
    }
    c.p.creatures[0].state = State::Listening { bars_left: 99 };
    let at = c.p.creatures[0].at;
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    for step in 0..40u64 {
        let mut t = turn(&clock, 15_000 + step * 800, &c);
        t.hum = [at[0], at[1], at[2] + far];
        t.face = face;
        t.strike = step == 0;
        c.step(&t, &mut out);
    }
    out
}

#[test]
fn a_strike_turns_hum_to_the_nearest_and_strikes_what_is_in_front() {
    use core::f32::consts::PI;
    let struck = |out: &[Out]| {
        out.iter()
            .find_map(|o| match o {
                Out::Struck { id, face, .. } => Some((*id, *face)),
                _ => None,
            })
            .expect("a strike")
    };
    // 8 m off with his back to it, he turns to it and it is struck
    let (id, face) = struck(&struck_from(8.0, PI, 1.5));
    assert_eq!(id, Some(0));
    assert!(face.is_some_and(|f| f.abs() < 1e-3), "{face:?}");
    // never turning: behind him it is not struck, unless it is within a metre and a half
    assert_eq!(struck(&struck_from(8.0, PI, 0.0)), (None, None));
    assert_eq!(struck(&struck_from(1.0, PI, 0.0)).0, Some(0));
    // in front is within 69 degrees either side of the way he faces
    assert_eq!(struck(&struck_from(8.0, PI / 3.0, 0.0)).0, Some(0));
    assert_eq!(struck(&struck_from(8.0, -PI / 3.0, 0.0)).0, Some(0));
    assert_eq!(struck(&struck_from(8.0, 75f32.to_radians(), 0.0)).0, None);
    // past the reach it is not struck, but turned to
    let (id, face) = struck(&struck_from(12.0, PI, 1.5));
    assert_eq!(id, None);
    assert!(face.is_some());
}

#[test]
fn a_strikes_note_carries_weaker_the_farther_out_to_its_end() {
    let waved = |far: f32| {
        struck_from(far, 0.0, 1.5).iter().find_map(|o| match o {
            Out::Waved { at, strength, .. } => Some((*at, *strength)),
            _ => None,
        })
    };
    // within reach it is struck, and the wave passes it by
    assert!(waved(5.0).is_none());
    // past it, whole at the reach and 0.4 of a strike at 25 m, arriving at the speed of sound
    for (far, whole) in [(9.5, 1.0 - 0.6 * 0.5 / 16.0), (17.0, 0.7), (25.0, 0.4)] {
        let (at, strength) = waved(far).expect("reached");
        assert!((strength - whole).abs() < 1e-4, "{far} m: {strength}");
        let late = (at - 15_000) as f32 / 48_000.0;
        assert!((late - far / 60.0).abs() < 2.0 / 60.0, "{far} m: {late} s");
    }
    assert!(waved(26.0).is_none(), "the wave dies at its end");
}
