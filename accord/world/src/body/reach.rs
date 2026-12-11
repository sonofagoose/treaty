//! How high and how far each jump goes, from the numbers alone: for the log on every reload, so a
//! change on the bench says at once what it did, and for the test that each landmark still needs
//! its chord. Under a chord's pull `p` a jump that rises `h` at home rises `h / p`: the same leap,
//! a lighter or heavier pull.

use super::Moves;
use super::jump::Context;

/// One jump's reach under a pull: when it is taken, how high standing and at a run, how high a tap
/// at a run, how long it is aloft at a run, and how far it carries on the level at a run and from
/// a sprint (the air's slowing left out, so a little farther than it goes).
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub name: String,
    pub when: Context,
    pub stand: f32,
    pub run: f32,
    pub tap: Option<f32>,
    pub aloft: f32,
    pub carry: f32,
    pub sprint: f32,
}

impl Moves {
    /// Each jump's reach under `pull`, in the order of their names.
    #[must_use]
    pub fn reach(&self, pull: f32) -> Vec<Reach> {
        let p = pull.max(0.05);
        let g = self.air.gravity * p;
        self.jumps
            .iter()
            .map(|(name, j)| {
                let a = &self.air;
                let launch = |rise: f32| (2.0 * a.gravity * rise).sqrt();
                let (run, up) = arc_up(launch(j.run_rise), g, a);
                let (stand, _) = arc_up(launch(j.rise), g, a);
                let down = arc_down(run, g * j.fall.max(0.05), a);
                let fixed = j.forward.map(|f| f.abs() * self.run.run_speed);
                let speed = fixed.unwrap_or(self.run.run_speed * j.keep);
                let sprint = fixed.unwrap_or(self.run.sprint_speed * j.keep);
                Reach {
                    name: name.clone(),
                    when: j.when,
                    stand,
                    run,
                    tap: j.cut.then_some(a.tap * run),
                    aloft: up + down,
                    carry: speed * (up + down),
                    sprint: sprint * (up + down),
                }
            })
            .collect()
    }

    /// The highest any jump rises under `pull`.
    #[must_use]
    pub fn highest(&self, pull: f32) -> f32 {
        self.reach(pull)
            .iter()
            .map(|r| r.run.max(r.stand))
            .fold(0.0, f32::max)
    }

    /// How fast the jumps that go in `when` leave the ground at a run, the fastest of them,
    /// metres a second.
    #[must_use]
    pub fn launch_of(&self, when: super::Context) -> f32 {
        let most = self
            .jumps
            .values()
            .filter(|j| j.when == when)
            .map(|j| j.run_rise)
            .fold(0.0, f32::max);
        (2.0 * self.air.gravity * most).sqrt()
    }

    /// The reach under `pull` as one line for the log.
    #[must_use]
    pub fn reach_line(&self, pull: f32) -> String {
        let parts: Vec<String> = self
            .reach(pull)
            .iter()
            .map(|r| {
                let tap = r.tap.map_or(String::new(), |t| format!(", a tap {t:.1}"));
                format!(
                    "{} {:.1}/{:.1} m{tap} ({:.2} s, {:.1} m on, {:.1} from a sprint)",
                    r.name, r.stand, r.run, r.aloft, r.carry, r.sprint
                )
            })
            .collect();
        format!("the reach under a pull of {pull:.2}: {}", parts.join("; "))
    }
}

/// A jump leaving the ground at `v` metres a second under a pull of `g`, the air's float near its
/// top: how high it rises, and how long it takes.
fn arc_up(v: f32, g: f32, a: &super::Air) -> (f32, f32) {
    let below = a.float_below.clamp(0.0, v);
    let floated = g * a.float.max(0.05);
    let high = (v * v - below * below) / (2.0 * g) + below * below / (2.0 * floated);
    (high, (v - below) / g + below / floated)
}

/// How long a fall of `high` metres takes from a jump's top under a pull of `g`: the float until
/// it falls `float_below` metres a second, the fall's pull after.
fn arc_down(high: f32, g: f32, a: &super::Air) -> f32 {
    let floated = g * a.float.max(0.05);
    let below = a.float_below.max(0.0);
    let first = below * below / (2.0 * floated);
    if high <= first {
        return (2.0 * high / floated).sqrt();
    }
    let fall = g * a.fall.max(0.05);
    let rest = high - first;
    below / floated + ((below * below + 2.0 * fall * rest).sqrt() - below) / fall
}
