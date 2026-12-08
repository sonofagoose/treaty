//! How high and how far each jump goes, from the numbers alone: for the log on every reload, so a
//! change on the bench says at once what it did, and for the test that each landmark still needs
//! its chord. Under a chord's pull `p` a jump that rises `h` at home rises `h / p`: the same leap,
//! a lighter or heavier pull.

use super::Moves;

/// One jump's reach under a pull: how high standing and at a run, how high a tap at a run, how
/// long it is aloft at a run, and how far it carries on the level at a run.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub name: String,
    pub stand: f32,
    pub run: f32,
    pub tap: Option<f32>,
    pub aloft: f32,
    pub carry: f32,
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
                let v = (2.0 * self.air.gravity * j.run_rise).sqrt();
                let up = v / g;
                let down = (2.0 * (j.run_rise / p) / (g * j.fall.max(0.05))).sqrt();
                let speed = j.forward.map_or(self.run.run_speed * j.keep, |f| {
                    f.abs() * self.run.run_speed
                });
                Reach {
                    name: name.clone(),
                    stand: j.rise / p,
                    run: j.run_rise / p,
                    tap: j.cut.then_some(self.air.tap * j.run_rise / p),
                    aloft: up + down,
                    carry: speed * (up + down),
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
                    "{} {:.1}/{:.1} m{tap} ({:.2} s, {:.1} m on)",
                    r.name, r.stand, r.run, r.aloft, r.carry
                )
            })
            .collect();
        format!("the reach under a pull of {pull:.2}: {}", parts.join("; "))
    }
}
