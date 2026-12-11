//! How each kind attacks: a line strikes along its whole way and a step aside clears it; a ring
//! strikes Hum standing and is cleared in the air, opening the pocket; the conductor keeps every
//! two kinds off one beat; and among several, the strike turns to a wild one before a calm one.

use super::tests::{Fighting, combat, turn};
use super::*;

/// The fight with one creature, of kind `name`, where the terrace's nipper lives.
fn one(name: &str) -> Fighting {
    let mut f = combat();
    let k = f.c.n.kinds.iter().position(|k| k.name == name).unwrap();
    f.p.creatures.truncate(1);
    f.p.creatures[0].kind = k;
    f
}

/// Steps `f` at 96 until a second after its first landing, Hum touchable and `adjust` moving him
/// from the moment the landing is known (its sample given); what was said.
fn first_landing(f: &mut Fighting, adjust: impl Fn(&mut Turn, u64, u64)) -> Vec<Out> {
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    let mut land_at = None;
    for step in 0..2_000u64 {
        let now = step * 800;
        let mut t = turn(&clock, now, f);
        t.untouchable = false;
        if let Some(l) = land_at {
            adjust(&mut t, now, l);
        }
        f.step(&t, &mut out);
        if land_at.is_none() {
            land_at = f.c.threat(&f.p, &clock).map(|th| th.land_at);
        }
        if land_at.is_some_and(|l| now > l + 48_000) {
            break;
        }
    }
    out
}

fn hit(out: &[Out]) -> bool {
    out.iter().any(|o| matches!(o, Out::Hit { .. }))
}

#[test]
fn a_line_strikes_along_its_whole_way_and_a_step_aside_clears_it() {
    // standing where it aims: struck
    assert!(hit(&first_landing(&mut one("charger"), |_, _, _| {})));
    // stepping on along its line, past where it aimed, once it is drawn: struck as it runs on
    let on = first_landing(&mut one("charger"), |t, now, land| {
        if now + 6_000 >= land {
            t.hum[0] += 2.5;
        }
    });
    assert!(hit(&on), "a line runs on past where it aimed");
    // stepping aside from it once it is drawn: clear
    let aside = first_landing(&mut one("charger"), |t, now, land| {
        if now + 6_000 >= land {
            t.hum[2] += 3.0;
        }
    });
    assert!(!hit(&aside), "a step aside clears a line");
    // a lunge, the same step on along its way, misses: it comes down where he was
    let lunge = first_landing(&mut one("nipper"), |t, now, land| {
        if now + 6_000 >= land {
            t.hum[0] += 2.5;
        }
    });
    assert!(!hit(&lunge), "a lunge comes down where he was");
}

#[test]
fn a_ring_strikes_hum_standing_and_in_the_air_he_clears_it_and_the_pocket_opens() {
    // six metres off, standing: the ring reaches him and strikes
    let standing = first_landing(&mut one("heavy"), |t, _, _| t.hum[0] += 3.0);
    assert!(standing.iter().any(|o| matches!(o, Out::Ring { .. })));
    assert!(hit(&standing), "a ring strikes him standing");
    // in the air from the landing on, a second: cleared, and the pocket opens
    let jumped = first_landing(&mut one("heavy"), |t, now, land| {
        t.hum[0] += 3.0;
        if now >= land && now < land + 48_000 {
            t.aloft = true;
            t.hum[1] += 1.0;
        }
    });
    assert!(!hit(&jumped), "cleared in the air");
    assert!(jumped.iter().any(|o| matches!(o, Out::Cleared { .. })));
    assert!(jumped.iter().any(|o| matches!(o, Out::Pocket { .. })));
    // on a level well under it, it runs over him
    let under = first_landing(&mut one("heavy"), |t, _, _| {
        t.hum[0] += 3.0;
        t.hum[1] -= 3.0;
    });
    assert!(!hit(&under), "a ring runs along its own level");
}

#[test]
fn never_two_landings_on_one_beat_for_every_two_kinds_in_the_file() {
    let kinds = combat().c.n.kinds.len();
    for a in 0..kinds {
        for b in 0..kinds {
            let mut f = combat();
            f.p.creatures.truncate(1);
            f.p.creatures[0].kind = a;
            let mut other = f.p.creatures[0];
            other.kind = b;
            other.at[2] += 1.5;
            other.home[2] += 1.5;
            f.p.creatures.push(other);
            let clock = Clock::new(96, 0);
            let mut out = Vec::new();
            for step in 0..3_600u64 {
                // untouchable, so the pack never scatters
                f.step(&turn(&clock, step * 800, &f), &mut out);
            }
            let mut beats: Vec<u64> = out
                .iter()
                .filter_map(|o| match o {
                    Out::Landed { at, .. } => Some(clock.nearest(*at).0),
                    _ => None,
                })
                .collect();
            let n = beats.len();
            assert!(n >= 4, "{a} and {b}: only {n} landings");
            beats.sort_unstable();
            beats.dedup();
            assert_eq!(beats.len(), n, "kinds {a} and {b} landed together");
        }
    }
}

#[test]
fn a_strike_turns_to_the_nearest_wild_one_before_a_nearer_calm_one() {
    use core::f32::consts::{FRAC_PI_2, PI};
    let mut f = combat();
    for k in &mut f.c.n.kinds {
        k.walk_speed = 0.0;
    }
    let hum = f.p.creatures[0].at;
    let mut calm = f.p.creatures[0];
    calm.state = State::Listening { bars_left: 99 };
    calm.at = [hum[0], hum[1], hum[2] - 3.0];
    let mut wild = f.p.creatures[0];
    wild.state = State::Wild;
    wild.at = [hum[0] + 8.0, hum[1], hum[2]];
    f.p.creatures = vec![calm, wild];
    let clock = Clock::new(96, 0);
    let mut out = Vec::new();
    let mut t = turn(&clock, 15_000, &f);
    t.hum = hum;
    t.face = PI;
    t.strike = true;
    f.step(&t, &mut out);
    let (id, face) = out
        .iter()
        .find_map(|o| match o {
            Out::Struck { id, face, .. } => Some((*id, *face)),
            _ => None,
        })
        .expect("a strike");
    assert_eq!(id, Some(1), "the wild one is struck");
    assert!(
        face.is_some_and(|f| (f - FRAC_PI_2).abs() < 1e-3),
        "{face:?}"
    );
}
