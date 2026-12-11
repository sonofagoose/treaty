//! The fight in the play, tried.
use accord_world::combat::State;
use accord_world::pulse::Clock;
use sonido_theory::Cell;

use crate::testing::play;
use crate::{Act, Hands, Here, Play, Sound};

/// The play in the Garden, the page stood, Hum on the terrace a few metres off the nipper.
fn on_the_terrace() -> Play {
    let mut o = play();
    o.act = Act::Free(Here::Above);
    o.scene.stand = 1.0;
    o.clock = Clock::new(o.clock.bpm(), 0);
    let home = o.garden.pack.creatures[0].home;
    o.hum.body.x = home[0] + 3.0;
    o.hum.body.y = home[1];
    o.hum.body.z = home[2];
    o
}

#[test]
fn drip_ticks_once_a_beat_and_counts_the_danger_in_in_its_chord() {
    let mut o = on_the_terrace();
    o.harmony.cell = Cell::major(11);
    let mut out = Vec::new();
    for step in 0..600u64 {
        o.hum.body.iframes = 1.0;
        o.step(&Hands::default(), step * 800, &mut out);
    }
    let ticks: Vec<(u64, Option<sonido_theory::Note>)> = out
        .iter()
        .filter_map(|s| match s {
            Sound::DripTick { at, pitch, .. } => Some((*at, *pitch)),
            _ => None,
        })
        .collect();
    assert!(!ticks.is_empty(), "Drip wakes for the fight");
    let mut ats: Vec<u64> = ticks.iter().map(|t| t.0).collect();
    ats.dedup();
    assert_eq!(ats.len(), ticks.len(), "one tick a beat");
    // counting the nipper in: its root as it winds up, the octave as it lands
    let f = sonido_theory::Key::C.chord_on(Cell::major(11)).root;
    let pitched: Vec<sonido_theory::Note> = ticks.iter().filter_map(|t| t.1).collect();
    assert!(pitched.contains(&f), "{pitched:?}");
    assert!(pitched.contains(&f.up(sonido_theory::Note::OCTAVE)));
}

#[test]
fn the_round_up_brings_it_home_and_the_channel_runs() {
    let mut o = on_the_terrace();
    o.harmony.cell = Cell::major(11);
    o.garden.pack.creatures[0].state = State::Listening { bars_left: 4 };
    let mut out = Vec::new();
    let held = Hands {
        hum_held: true,
        ..Hands::default()
    };
    o.step(&held, 10_000, &mut out);
    assert_eq!(
        o.garden.pack.creatures[0].state,
        State::Lassoed { locked: true }
    );
    // home with the hum held
    o.step(
        &Hands {
            sharp: true,
            ..held
        },
        11_000,
        &mut out,
    );
    assert!(
        o.combat.band.first().is_some_and(|c| c.healed()),
        "home, in the band"
    );
    assert!(
        o.garden.pack.creatures.iter().all(|c| c.group != 0),
        "and gone from the place"
    );
    assert!(
        o.garden
            .terrain
            .channels
            .iter()
            .any(|c| c.group == 0 && c.flowing_since.is_some())
    );
    assert_eq!(o.done.healed, 1);
}

#[test]
fn a_with_nothing_near_dashes_six_metres_and_with_a_danger_near_dodges() {
    // in the Garden by the spigot, nothing near: A pressed, the stick up the page
    let gone = |mut o: Play| {
        let from = [o.hum.body.x, o.hum.body.z];
        let mut out = Vec::new();
        let press = Hands {
            dodge: true,
            stick: [0.0, -1.0],
            ..Hands::default()
        };
        o.step(&press, 48_000, &mut out);
        for k in 1..=12u64 {
            let held = Hands {
                stick: [0.0, -0.0001],
                ..Hands::default()
            };
            o.step(&held, 48_000 + k * 800, &mut out);
        }
        let (dx, dz) = (o.hum.body.x - from[0], o.hum.body.z - from[1]);
        ((dx * dx + dz * dz).sqrt(), o.done.dodges)
    };
    let (dash, dodges) = gone(crate::testing::in_the_garden());
    assert!((5.5..7.5).contains(&dash), "dashed {dash} m");
    assert_eq!(dodges, 0, "a dash, not a dodge");
    // on the terrace by the nipper: the dodge, 3.2 m
    let (dodge, dodges) = gone(on_the_terrace());
    assert!((2.5..4.5).contains(&dodge), "dodged {dodge} m");
    assert_eq!(dodges, 1);
}

#[test]
fn a_bloom_rings_its_own_root_then_homes_over_it_and_over_f_that_is_the_fifth() {
    use sonido_theory::{Key, Note};
    let home = Key::C.chord_on(Cell::major(0)).root;
    for at in 0..12u8 {
        for cell in [Cell::major(at), Cell::minor(at)] {
            let first = Key::C.chord_on(cell).root.up(Note::OCTAVE);
            let over = super::up_to(home, first);
            assert!(first.up(over).same_cell(home), "{cell:?}: home's root");
            assert!(
                over.cents() > 1.0 && over.cents() <= 1200.0 + 1e-6,
                "{cell:?}: above"
            );
        }
    }
    let f = Key::C.chord_on(Cell::major(11)).root.up(Note::OCTAVE);
    assert_eq!(
        super::up_to(home, f),
        Note::FIFTH,
        "the terrace's F, then C, as he played it"
    );
}
