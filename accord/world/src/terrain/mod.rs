//! The ground's height: platforms to stand on, whose sides stop a body; gaps a body falls into and
//! floats back out of; and channels water runs down. Some platforms answer the chord under Hum: a
//! lift rises while its chord is under him, and a bridge is solid only under, on a minor chord, and
//! a ghost of light otherwise. A place's terrain is a file of its content, each platform, gap and
//! channel a table with a name, so that a value set by hand stays with its row when rows are added.

use serde::Deserialize;
use sonido_theory::{Cell, Ring};

use crate::content::Content;
use crate::solid::{self, Solid};

mod edges;

/// A platform's shape seen from above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A round of radius `r` about `x`, `z`.
    Disc { x: f32, z: f32, r: f32 },
    /// A box of half sizes `hx`, `hz` about `x`, `z`, turned `yaw` radians.
    Box {
        x: f32,
        z: f32,
        hx: f32,
        hz: f32,
        yaw: f32,
    },
}

impl Shape {
    /// The point `x`, `z` in the shape's own frame: for a box, along its sides.
    fn local(&self, x: f32, z: f32) -> [f32; 2] {
        match *self {
            Shape::Disc { x: cx, z: cz, .. } => [x - cx, z - cz],
            Shape::Box {
                x: cx, z: cz, yaw, ..
            } => {
                let (dx, dz) = (x - cx, z - cz);
                let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
                [c * dx + s * dz, -s * dx + c * dz]
            }
        }
    }

    /// Whether `x`, `z` is on the shape grown by `grow` metres.
    #[must_use]
    pub fn holds(&self, x: f32, z: f32, grow: f32) -> bool {
        let p = self.local(x, z);
        match *self {
            Shape::Disc { r, .. } => p[0] * p[0] + p[1] * p[1] <= (r + grow) * (r + grow),
            Shape::Box { hx, hz, .. } => p[0].abs() <= hx + grow && p[1].abs() <= hz + grow,
        }
    }

    /// Its middle.
    #[must_use]
    pub fn middle(&self) -> [f32; 2] {
        match *self {
            Shape::Disc { x, z, .. } | Shape::Box { x, z, .. } => [x, z],
        }
    }
}

/// A platform: a slab or a mesa, `thickness` deep under its top.
#[derive(Clone, Copy, Debug)]
pub struct Platform {
    pub shape: Shape,
    /// Its top's height at rest, and how deep its sides go.
    pub base_top: f32,
    pub thickness: f32,
    /// The chord it rises on and how far, if it is a lift.
    pub lift: Option<(Cell, f32)>,
    /// Solid only under (on a minor chord): a bridge.
    pub under: bool,
    /// The landmark it belongs to, if one.
    pub group: Option<u8>,
    /// Its top's height now, and a step ago.
    pub top: f32,
    pub was_top: f32,
    /// How solid it is now, 0 to 1: under 0.5 it holds nothing.
    pub solid: f32,
}

impl Platform {
    /// Whether it holds a body now.
    #[must_use]
    pub fn holds_now(&self) -> bool {
        self.solid >= 0.5
    }
}

/// A gap: inside it the ground is `floor` (under 0), and a body that falls far into it is lifted
/// back to where it last stood.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Void {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub floor: f32,
}

impl Void {
    /// Whether `x`, `z` is over it.
    #[must_use]
    pub fn holds(&self, x: f32, z: f32) -> bool {
        (x - self.at[0]).abs() <= self.half[0] && (z - self.at[1]).abs() <= self.half[1]
    }
}

/// A channel water runs down, from a landmark to the basin, once the landmark is won.
#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub group: u8,
    /// When the water began to run, if it does.
    pub flowing_since: Option<u64>,
}

/// What holds a body up where it stands: the height under its feet, how far that rose this step
/// (a lift carrying it), and on what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Support {
    pub y: f32,
    pub carry: f32,
    pub platform: Option<usize>,
    pub void: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlatformFile {
    at: [f32; 2],
    radius: Option<f32>,
    half: Option<[f32; 2]>,
    #[serde(default)]
    yaw: f32,
    top: f32,
    thickness: f32,
    /// The chord it lifts on, as the wheel numbers it (fifths from C), and the ring: 0 major.
    lift: Option<[u8; 2]>,
    #[serde(default)]
    lift_height: f32,
    #[serde(default)]
    under: bool,
    group: Option<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChannelFile {
    from: [f32; 2],
    to: [f32; 2],
    group: u8,
}

/// Where the channels run: a round about `at`, the water of a channel reaching it `fill_s` after
/// its landmark is won.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Basin {
    pub at: [f32; 2],
    pub radius: f32,
    pub fill_s: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TerrainFile {
    basin: Option<Basin>,
    lift_ease_s: f32,
    under_ease_s: f32,
    ghost: f32,
    step_up: f32,
    /// The platforms, the gaps and the channels, each by its name.
    #[serde(default)]
    platform: toml::Table,
    #[serde(default, rename = "void")]
    voids: toml::Table,
    #[serde(default)]
    channel: toml::Table,
}

/// The rows of a table of named rows, in the order the file writes them.
fn rows<T: serde::de::DeserializeOwned>(
    file: &str,
    what: &str,
    table: toml::Table,
) -> Result<Vec<(String, T)>, String> {
    table
        .into_iter()
        .map(|(name, v)| {
            v.try_into()
                .map(|row| (name.clone(), row))
                .map_err(|e| format!("{file}: {what} {name}: {e}"))
        })
        .collect()
}

/// A place's ground.
#[derive(Clone, Debug)]
pub struct Terrain {
    /// The file it was read from, to be read again while the game runs.
    file: String,
    pub basin: Option<Basin>,
    /// The platforms, and each one's name.
    pub platforms: Vec<Platform>,
    names: Vec<String>,
    pub voids: Vec<Void>,
    pub channels: Vec<Channel>,
    /// Seconds a lift and a bridge take to come most of the way.
    pub lift_ease_s: f32,
    pub under_ease_s: f32,
    /// How solid a bridge looks when it is a ghost.
    pub ghost: f32,
    /// How high a body steps up without a jump.
    pub step_up: f32,
}

impl Terrain {
    /// A place's ground from the content file `file`.
    pub fn from_content(c: &Content, file: &str) -> Result<Terrain, String> {
        let f: TerrainFile = c.file(file)?;
        let rows_p: Vec<(String, PlatformFile)> = rows(file, "platform", f.platform)?;
        let voids: Vec<(String, Void)> = rows(file, "void", f.voids)?;
        let channels: Vec<(String, ChannelFile)> = rows(file, "channel", f.channel)?;
        let mut platforms = Vec::with_capacity(rows_p.len());
        let mut names = Vec::with_capacity(rows_p.len());
        for (name, p) in &rows_p {
            names.push(name.clone());
            let shape = match (p.radius, p.half) {
                (Some(r), None) => Shape::Disc {
                    x: p.at[0],
                    z: p.at[1],
                    r,
                },
                (None, Some(h)) => Shape::Box {
                    x: p.at[0],
                    z: p.at[1],
                    hx: h[0],
                    hz: h[1],
                    yaw: p.yaw,
                },
                _ => {
                    return Err(format!("{file}: platform {name} wants a radius or a half"));
                }
            };
            let lift = match p.lift {
                Some([at, 0]) => Some((Cell::major(at % 12), p.lift_height)),
                Some([at, _]) => Some((Cell::minor(at % 12), p.lift_height)),
                None => None,
            };
            platforms.push(Platform {
                shape,
                base_top: p.top,
                thickness: p.thickness.max(0.05),
                lift,
                under: p.under,
                group: p.group,
                top: p.top,
                was_top: p.top,
                solid: if p.under { f.ghost } else { 1.0 },
            });
        }
        Ok(Terrain {
            file: file.to_string(),
            basin: f.basin,
            platforms,
            names,
            voids: voids.into_iter().map(|(_, v)| v).collect(),
            channels: channels
                .iter()
                .map(|(_, c)| Channel {
                    from: c.from,
                    to: c.to,
                    group: c.group,
                    flowing_since: None,
                })
                .collect(),
            lift_ease_s: f.lift_ease_s,
            under_ease_s: f.under_ease_s,
            ghost: f.ghost,
            step_up: f.step_up,
        })
    }

    /// New numbers while the game runs: the shapes and heights again, what moves kept where it
    /// is, each platform by its name, and every channel's water kept.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(mut t) = Terrain::from_content(c, &self.file) {
            for (n, name) in t.platforms.iter_mut().zip(&t.names) {
                if let Some(i) = self.names.iter().position(|o| o == name) {
                    let o = &self.platforms[i];
                    n.top = o.top;
                    n.was_top = o.was_top;
                    n.solid = o.solid;
                }
            }
            for n in &mut t.channels {
                n.flowing_since = self
                    .channels
                    .iter()
                    .find(|o| o.group == n.group)
                    .and_then(|o| o.flowing_since);
            }
            *self = t;
        }
    }

    /// One step of `dt` seconds under the chord `cell`: lifts ease toward their height, bridges
    /// toward solid or ghost.
    pub fn step(&mut self, cell: Cell, dt: f32) {
        let lift_k = 1.0 - libm::expf(-dt / self.lift_ease_s.max(0.01));
        let under_k = 1.0 - libm::expf(-dt / self.under_ease_s.max(0.01));
        let minor = cell.ring == Ring::Minor;
        for p in &mut self.platforms {
            p.was_top = p.top;
            let want = match p.lift {
                Some((c, h)) if c == cell => p.base_top + h,
                _ => p.base_top,
            };
            p.top += (want - p.top) * lift_k;
            if (want - p.top).abs() < 1e-4 {
                p.top = want;
            }
            if p.under {
                let want = if minor { 1.0 } else { self.ghost };
                p.solid += (want - p.solid) * under_k;
            }
        }
    }

    /// What holds up a body of reach `reach` whose feet are at `feet` at `x`, `z`: the highest
    /// solid top under it that it can stand on (at most a step above its feet), else the ground,
    /// which is a gap's floor over a gap.
    #[must_use]
    pub fn support(&self, x: f32, z: f32, feet: f32, reach: f32) -> Support {
        let void = self.voids.iter().position(|v| v.holds(x, z));
        let mut best = Support {
            y: void.map_or(0.0, |i| self.voids[i].floor),
            carry: 0.0,
            platform: None,
            void,
        };
        for (i, p) in self.platforms.iter().enumerate() {
            if !p.holds_now() || !p.shape.holds(x, z, reach * 0.75) {
                continue;
            }
            if p.top <= feet + self.step_up + (p.top - p.was_top).max(0.0) && p.top > best.y {
                best = Support {
                    y: p.top,
                    carry: p.top - p.was_top,
                    platform: Some(i),
                    void,
                };
            }
        }
        best
    }

    /// The platforms' discs as upright solids for a body whose feet are at `feet`: those it could
    /// not step onto, so that their sides stop it and the eye. A box's sides are kept by
    /// [`Terrain::walls`].
    #[must_use]
    pub fn solids(&self, feet: f32) -> Vec<Solid> {
        self.platforms
            .iter()
            .filter(|p| p.holds_now() && p.top > feet + self.step_up)
            .filter_map(|p| match p.shape {
                Shape::Disc { x, z, r } => Some(Solid {
                    x,
                    z,
                    r,
                    y0: p.top - p.thickness,
                    y1: p.top,
                }),
                Shape::Box { .. } => None,
            })
            .collect()
    }

    /// A step `go` from `at` for a body of `body`'s size whose feet are at `feet`, kept out of the
    /// boxes' sides it could not step onto: pushed back to the box's skin along the side it met.
    #[must_use]
    pub fn walls(
        &self,
        at: [f32; 2],
        go: [f32; 2],
        feet: f32,
        body: solid::Body,
    ) -> ([f32; 2], Option<([f32; 2], f32)>) {
        let mut to = [at[0] + go[0], at[1] + go[1]];
        let mut met = None;
        for p in &self.platforms {
            let Shape::Box { x, z, hx, hz, yaw } = p.shape else {
                continue;
            };
            let blocks = p.holds_now()
                && p.top > feet + self.step_up
                && feet + body.tall > p.top - p.thickness;
            if !blocks {
                continue;
            }
            let l = p.shape.local(to[0], to[1]);
            let (gx, gz) = (hx + body.reach, hz + body.reach);
            if l[0].abs() >= gx || l[1].abs() >= gz {
                continue;
            }
            // out by the nearer side
            let (out, side) = if gx - l[0].abs() < gz - l[1].abs() {
                ([gx.copysign(l[0]), l[1]], [1.0f32.copysign(l[0]), 0.0])
            } else {
                ([l[0], gz.copysign(l[1])], [0.0, 1.0f32.copysign(l[1])])
            };
            let (s, c) = (libm::sinf(yaw), libm::cosf(yaw));
            to = [x + c * out[0] - s * out[1], z + s * out[0] + c * out[1]];
            met = Some((
                [c * side[0] - s * side[1], s * side[0] + c * side[1]],
                p.thickness,
            ));
        }
        ([to[0] - at[0], to[1] - at[1]], met)
    }

    /// When a channel's water, running since `since`, reaches the basin.
    fn reaches(&self, since: u64) -> u64 {
        let fill = self.basin.map_or(0.0, |b| b.fill_s.max(0.0));
        since + (fill * crate::RATE as f32) as u64
    }

    /// How many channels' water is in the basin at `now`.
    #[must_use]
    pub fn in_basin(&self, now: u64) -> usize {
        self.channels
            .iter()
            .filter(|c| c.flowing_since.is_some_and(|t| self.reaches(t) <= now))
            .count()
    }

    /// When the basin filled: the moment the last channel's water reached it, once every channel
    /// runs and its water is in at `now`. None while any is dry or on its way, or with no channel.
    #[must_use]
    pub fn filled(&self, now: u64) -> Option<u64> {
        let mut last: Option<u64> = None;
        for c in &self.channels {
            let reached = self.reaches(c.flowing_since?);
            last = Some(last.map_or(reached, |l| l.max(reached)));
        }
        last.filter(|&t| t <= now)
    }

    /// Sets the channels of landmark `group` running, from `now`.
    pub fn flow(&mut self, group: u8, now: u64) {
        for c in &mut self.channels {
            if c.group == group && c.flowing_since.is_none() {
                c.flowing_since = Some(now);
            }
        }
    }
}

#[cfg(test)]
mod tests;
