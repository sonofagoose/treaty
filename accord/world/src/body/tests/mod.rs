//! The body's tests: the fixtures here, the run, the jumps and the falls each in a file.

mod falls;
mod jumps;
mod run;

use super::*;
use crate::terrain::Support;

pub(super) fn on(y: f32) -> Support {
    Support {
        y,
        carry: 0.0,
        platform: None,
        void: None,
    }
}

/// A row of the jumps, as content gives it.
pub(super) fn row(
    when: Context,
    after: Option<&str>,
    priority: u32,
    rise: f32,
    run_rise: f32,
) -> Jump {
    Jump {
        when,
        after: after.map(str::to_string),
        priority,
        rise,
        run_rise,
        keep: 0.8,
        forward: None,
        face: Facing::Keep,
        fall: 1.0,
        steer_after_top: false,
        cut: true,
        flip: Flip::None,
        spin: false,
        tone: 0,
    }
}

/// The index of the row named `name`.
pub(super) fn index(m: &Moves, name: &str) -> usize {
    m.jumps.keys().position(|k| k.as_str().eq(name)).unwrap()
}

/// One step of falling over `s` with the hands of a one-metre body.
pub(super) fn fall(
    b: &mut Body,
    m: &Moves,
    s: &Support,
    held: bool,
    out: &mut Vec<Moved>,
) -> Option<Landing> {
    let motion = Motion {
        jump_held: held,
        ..motion([0.0; 2], false)
    };
    b.fall(
        &Fall {
            support: *s,
            gravity: m.air.gravity,
            ledge: None,
            moves: m,
            motion: &motion,
            hands: 1.1,
        },
        out,
    )
}

/// The highest a jump `jumped` rises, falling over the ground at 0, B held `held` steps.
pub(super) fn peak(b: &mut Body, m: &Moves, held: usize) -> f32 {
    let mut out = Vec::new();
    let (y0, mut top) = (b.y, b.y);
    for k in 0..400 {
        if fall(b, m, &on(-100.0), k < held, &mut out).is_some() || b.vy < 0.0 {
            break;
        }
        top = top.max(b.y);
    }
    top - y0
}

pub(super) fn moves() -> Moves {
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
        air: Air {
            gravity: 51.9,
            float: 1.0,
            float_below: 2.5,
            fall: 1.0,
            tap: 0.52,
            keep: 0.998,
            push: 8.0,
            brake: 16.0,
            most: 1.0,
            turn: 3.0,
            fall_most: 25.0,
        },
        when: When {
            chain_s: 0.14,
            chain_speed: 0.62,
            skid_s: 0.15,
            spun_push: 0.55,
            spun_sweep: 4.71,
            spun_s: 0.4,
            turned_angle: 2.36,
            turned_s: 0.15,
            still: 1.0,
            wall_s: 0.12,
            kick_wall: 1.5,
            slide_fall: 4.0,
        },
        jumps: [
            ("single", row(Context::Ground, None, 0, 2.1, 3.0)),
            ("second", row(Context::Chain, Some("single"), 10, 3.2, 3.2)),
            ("triple", row(Context::Chain, Some("second"), 11, 5.8, 7.25)),
            (
                "side",
                Jump {
                    forward: Some(0.25),
                    face: Facing::Stick,
                    cut: false,
                    ..row(Context::Skid, None, 30, 4.6, 4.6)
                },
            ),
            (
                "spin",
                Jump {
                    fall: 0.75,
                    spin: true,
                    ..row(Context::Spun, None, 35, 4.6, 5.8)
                },
            ),
            (
                "back",
                Jump {
                    forward: Some(-0.5),
                    steer_after_top: true,
                    cut: false,
                    ..row(Context::Turned, None, 25, 4.6, 4.6)
                },
            ),
            (
                "kick",
                Jump {
                    forward: Some(0.6),
                    face: Facing::Away,
                    steer_after_top: true,
                    cut: false,
                    ..row(Context::Wall, None, 40, 4.6, 4.6)
                },
            ),
        ]
        .into_iter()
        .map(|(k, j)| (k.to_string(), j))
        .collect(),
        catch: Catch {
            reach: 0.5,
            hold_s: 0.15,
            rest_s: 0.3,
            drop: 2.0,
        },
    }
}

pub(super) fn motion(stick: [f32; 2], sprint: bool) -> Motion {
    Motion {
        stick,
        sprint,
        yaw: 0.0,
        feel: Feel::default(),
        jump_held: false,
    }
}
