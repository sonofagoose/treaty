//! The view's dial (Gameguy's, `archive/DECISIONS.md`, "How does the view move?"): one place from
//! -1 to 1 says how the eye stands round the body, from low at its feet looking up, through the
//! walking view at 0, to high over the land looking down. Between keys each column goes on one
//! smooth curve that never overshoots a key (Fritsch and Carlson), so the view never turns back.

use serde::Deserialize;

use super::View;

/// A key of the dial: at `u`, the eye risen `rise` radians round the pivot, `far` metres from it,
/// `fov` degrees wide, its frame's middle `aim` radians over the pivot (so it looks `aim - rise`
/// over level).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub u: f32,
    pub rise: f32,
    pub far: f32,
    pub fov: f32,
    pub aim: f32,
}

impl Key {
    fn col(&self, c: usize) -> f32 {
        match c {
            0 => self.rise,
            1 => self.far,
            2 => self.fov,
            _ => self.aim,
        }
    }
}

/// Every key of `v`'s dial in order of `u`: its own, and the walking view at 0 built from the
/// walking numbers (the eye `back` behind and `up` over the ground, round the pivot).
fn keys(v: &View) -> Vec<Key> {
    let over = v.up - v.pivot;
    let rise = libm::atan2f(over, v.back);
    let walking = Key {
        u: 0.0,
        rise,
        far: (v.back * v.back + over * over).sqrt(),
        fov: v.fov,
        aim: v.aim + rise,
    };
    let mut k: Vec<Key> = v.dial.iter().copied().filter(|k| k.u != 0.0).collect();
    k.push(walking);
    k.sort_by(|a, b| a.u.total_cmp(&b.u));
    k
}

/// One column's slopes at each key, so that the curve never overshoots a key: the secants' mean
/// where they agree, flat where they turn, the ends one-sided, then each piece scaled back where
/// its slopes would overshoot (Fritsch and Carlson's limit, a² + b² ≤ 9).
fn column(k: &[Key], c: usize) -> Vec<f32> {
    let n = k.len();
    let sec: Vec<f32> = k
        .windows(2)
        .map(|w| (w[1].col(c) - w[0].col(c)) / (w[1].u - w[0].u).max(1e-6))
        .collect();
    let mut m: Vec<f32> = (0..n)
        .map(|i| match i {
            0 => sec[0],
            _ if i == n - 1 => sec[n - 2],
            _ if sec[i - 1] * sec[i] <= 0.0 => 0.0,
            _ => (sec[i - 1] + sec[i]) * 0.5,
        })
        .collect();
    for (i, &s) in sec.iter().enumerate() {
        if s == 0.0 {
            m[i] = 0.0;
            m[i + 1] = 0.0;
            continue;
        }
        let (a, b) = (m[i] / s, m[i + 1] / s);
        let r = a * a + b * b;
        if r > 9.0 {
            let tau = 3.0 / r.sqrt();
            m[i] = tau * a * s;
            m[i + 1] = tau * b * s;
        }
    }
    m
}

/// The dial's slopes at each key, column by column.
fn slopes(k: &[Key]) -> Vec<[f32; 4]> {
    let mut out = vec![[0.0f32; 4]; k.len()];
    if k.len() < 2 {
        return out;
    }
    for (c, slopes) in (0..4).map(|c| column(k, c)).enumerate() {
        for (row, m) in out.iter_mut().zip(slopes) {
            row[c] = m;
        }
    }
    out
}

/// How the eye stands at `u` on `v`'s dial (clamped to its keys).
#[must_use]
pub fn at(v: &View, u: f32) -> Key {
    let k = keys(v);
    let m = slopes(&k);
    if k.len() < 2 {
        return k.first().copied().unwrap_or(Key {
            u,
            rise: 0.0,
            far: v.back,
            fov: v.fov,
            aim: v.aim,
        });
    }
    let mut i = 0;
    while i + 2 < k.len() && u > k[i + 1].u {
        i += 1;
    }
    let h = k[i + 1].u - k[i].u;
    let s = ((u - k[i].u) / h.max(1e-6)).clamp(0.0, 1.0);
    let (s2, s3) = (s * s, s * s * s);
    let curve = |c: usize| {
        (2.0 * s3 - 3.0 * s2 + 1.0) * k[i].col(c)
            + (s3 - 2.0 * s2 + s) * h * m[i][c]
            + (3.0 * s2 - 2.0 * s3) * k[i + 1].col(c)
            + (s3 - s2) * h * m[i + 1][c]
    };
    Key {
        u,
        rise: curve(0),
        far: curve(1),
        fov: curve(2),
        aim: curve(3),
    }
}
