//! The ears. Claude cannot hear: this is what it measures instead, before Morgan's ears decide.
//! It reads a sound and reports its roughness, its loudness, the balance across its bands, what is
//! left between 400 Hz and 8 kHz (where the handheld's one small speaker speaks), and what is left
//! when left and right are summed. Ported from the frozen Zig game's `game/tools/ears.zig`, figure
//! for figure.
//!
//! Roughness is Sethares's sum over every pair of partials in a frame: the two amplitudes, the
//! frame's loudest partial as one, times his curve of how two partials that far apart beat. A pair
//! well under the loudest counts as little as it sounds. A frame is rough when it is rougher than
//! two equal pure tones halfway between a whole tone and a half step apart at 440 Hz: a whole tone
//! is not rough, a half step is.

use std::f64::consts::PI;

pub const RATE: f64 = 48_000.0;
pub const FRAME_LEN: usize = 8192;
pub const HOP: usize = 4096;
/// Partials quieter than this under the frame's loudest take no part in its roughness.
const PEAK_RANGE_DB: f64 = 40.0;
const MOST_PEAKS: usize = 48;
/// A frame quieter than this is a tail, or silence: never rough.
const QUIET_DB: f64 = -50.0;
/// Where the handheld's one small speaker speaks.
pub const SPEAKER_LOW: f64 = 400.0;
pub const SPEAKER_HIGH: f64 = 8000.0;

/// Octave bands by their middles, 31.5 Hz to 16 kHz: the balance across them.
pub const BAND_COUNT: usize = 10;
pub const BAND_NAMES: [&str; BAND_COUNT] = [
    "31", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];

/// How rough two partials are together (Sethares 1993): their amplitudes times his curve, which is
/// greatest about a quarter of a critical band apart and nothing for a unison.
#[must_use]
pub fn pair_roughness(f1: f64, a1: f64, f2: f64, a2: f64) -> f64 {
    if a1 <= 0.0 || a2 <= 0.0 {
        return 0.0;
    }
    let lo = f1.min(f2);
    let df = (f2 - f1).abs();
    let s = 0.24 / (0.0207 * lo + 18.96);
    a1 * a2 * ((-3.5 * s * df).exp() - (-5.75 * s * df).exp())
}

/// Rough: rougher than two equal pure tones halfway between a whole tone and a half step apart.
#[must_use]
pub fn rough_above() -> f64 {
    let whole = pair_roughness(440.0, 1.0, 440.0 * 9.0 / 8.0, 1.0);
    let half = pair_roughness(440.0, 1.0, 440.0 * 16.0 / 15.0, 1.0);
    0.5 * (whole + half)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Peak {
    pub hz: f64,
    pub amp: f64,
}

/// One frame of sound, looked at: how loud, how rough and which two partials made most of it, and
/// how its energy falls across the bands.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub rms_db: f64,
    pub rough: f64,
    pub worst: [f64; 2],
    pub low: f64,
    pub mid: f64,
    pub high: f64,
    pub bands: [f64; BAND_COUNT],
}

impl Default for Frame {
    fn default() -> Frame {
        Frame {
            rms_db: -200.0,
            rough: 0.0,
            worst: [0.0; 2],
            low: 0.0,
            mid: 0.0,
            high: 0.0,
            bands: [0.0; BAND_COUNT],
        }
    }
}

fn band_of(hz: f64) -> usize {
    let mut edge = 44.2;
    let mut b = 0;
    while b + 1 < BAND_COUNT && hz >= edge {
        edge *= 2.0;
        b += 1;
    }
    b
}

/// A frame's window and its spectrum, kept between frames so that looking allocates nothing.
pub struct Ears {
    window: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    mag: Vec<f64>,
}

impl Default for Ears {
    fn default() -> Ears {
        Ears::new()
    }
}

impl Ears {
    #[must_use]
    pub fn new() -> Ears {
        let window = (0..FRAME_LEN)
            .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / FRAME_LEN as f64).cos())
            .collect();
        Ears {
            window,
            re: vec![0.0; FRAME_LEN],
            im: vec![0.0; FRAME_LEN],
            mag: vec![0.0; FRAME_LEN / 2],
        }
    }

    /// Look at a frame of samples, `FRAME_LEN` long.
    pub fn look(&mut self, samples: &[f64]) -> Frame {
        let mut out = Frame::default();
        let mut sq = 0.0;
        for (i, &x) in samples.iter().enumerate().take(FRAME_LEN) {
            sq += x * x;
            self.re[i] = x * self.window[i];
            self.im[i] = 0.0;
        }
        out.rms_db = 10.0 * (sq / FRAME_LEN as f64).max(1e-20).log10();
        fft(&mut self.re, &mut self.im);
        let bin = RATE / FRAME_LEN as f64;
        for k in 0..self.mag.len() {
            let m = (self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt();
            self.mag[k] = m;
            let e = m * m;
            let hz = k as f64 * bin;
            if hz < SPEAKER_LOW {
                out.low += e;
            } else if hz <= SPEAKER_HIGH {
                out.mid += e;
            } else {
                out.high += e;
            }
            if k > 0 {
                out.bands[band_of(hz)] += e;
            }
        }
        if out.rms_db < QUIET_DB {
            return out;
        }
        let r = roughness_of(&self.peaks());
        out.rough = r.rough;
        out.worst = r.worst;
        out
    }

    /// The last frame's partials: its local maxima within the range of the loudest, each placed
    /// between bins by a parabola through the three around it, as hertz and amplitude (a full-scale
    /// sine is one), at most `MOST_PEAKS`, the loudest kept.
    #[must_use]
    pub fn peaks(&self) -> Vec<Peak> {
        let mag = &self.mag;
        let loudest = mag[1..mag.len() - 1].iter().fold(0.0_f64, |a, &m| a.max(m));
        let mut out: Vec<Peak> = Vec::with_capacity(MOST_PEAKS);
        if loudest <= 0.0 {
            return out;
        }
        let least = loudest * 10f64.powf(-PEAK_RANGE_DB / 20.0);
        let floor = 3e-5 * FRAME_LEN as f64 / 4.0;
        let mut k = 2;
        while k + 2 < mag.len() {
            let b = mag[k];
            if b < least || b < floor || b <= mag[k - 1] || b < mag[k + 1] {
                k += 1;
                continue;
            }
            let a = 20.0 * (mag[k - 1] + 1e-30).log10();
            let bb = 20.0 * (b + 1e-30).log10();
            let c = 20.0 * (mag[k + 1] + 1e-30).log10();
            let den = a - 2.0 * bb + c;
            let p = if den != 0.0 { 0.5 * (a - c) / den } else { 0.0 };
            let db = bb - 0.25 * (a - c) * p;
            let peak = Peak {
                hz: (k as f64 + p) * RATE / FRAME_LEN as f64,
                amp: 10f64.powf(db / 20.0) * 4.0 / FRAME_LEN as f64,
            };
            if out.len() < MOST_PEAKS {
                out.push(peak);
            } else {
                // keep the loudest: put it in place of the quietest kept
                let mut q = 0;
                for (i, o) in out.iter().enumerate() {
                    if o.amp < out[q].amp {
                        q = i;
                    }
                }
                if peak.amp > out[q].amp {
                    out[q] = peak;
                }
            }
            k += 1;
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rough {
    pub rough: f64,
    pub worst: [f64; 2],
}

/// The roughness of a frame's partials, the loudest as one, and the pair that made most of it.
#[must_use]
pub fn roughness_of(peaks: &[Peak]) -> Rough {
    let loudest = peaks.iter().fold(0.0_f64, |a, p| a.max(p.amp));
    let mut out = Rough::default();
    if loudest <= 0.0 {
        return out;
    }
    let mut most = 0.0;
    for (i, p) in peaks.iter().enumerate() {
        for q in &peaks[i + 1..] {
            let r = pair_roughness(p.hz, p.amp / loudest, q.hz, q.amp / loudest);
            out.rough += r;
            if r > most {
                most = r;
                out.worst = [p.hz.min(q.hz), p.hz.max(q.hz)];
            }
        }
    }
    out
}

/// An iterative radix-2 Fourier transform, in place.
pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let mut start = 0;
        while start < n {
            for k in 0..half {
                let ang = -2.0 * PI * k as f64 / len as f64;
                let (wr, wi) = (ang.cos(), ang.sin());
                let a = start + k;
                let b = a + half;
                let vr = re[b] * wr - im[b] * wi;
                let vi = re[b] * wi + im[b] * wr;
                re[b] = re[a] - vr;
                im[b] = im[a] - vi;
                re[a] += vr;
                im[a] += vi;
            }
            start += len;
        }
        len <<= 1;
    }
}

/// How loud one note is in a stretch of sound, in decibels: a Hann-windowed sum at that note alone.
#[must_use]
pub fn note_db(samples: &[f64], hz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    let n = samples.len() as f64;
    for (i, &x) in samples.iter().enumerate() {
        let t = i as f64;
        let w = 0.5 - 0.5 * (2.0 * PI * t / n).cos();
        let a = 2.0 * PI * hz * t / RATE;
        re += x * w * a.cos();
        im -= x * w * a.sin();
    }
    20.0 * ((re * re + im * im).sqrt() * 4.0 / n).max(1e-12).log10()
}

/// A sound file's samples: the left channel, and the right if there is one.
pub struct Sound {
    pub left: Vec<f64>,
    pub right: Option<Vec<f64>>,
}

/// Reads a WAV file's bytes: 16-bit integer or 32-bit float, one channel or more (the first two
/// are kept).
pub fn read_wav(bytes: &[u8]) -> Result<Sound, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let u16_at = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32_at = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (mut channels, mut bits, mut format) = (1u16, 16u16, 1u16);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(bytes, at + 4) as usize;
        let body = &bytes[at + 8..bytes.len().min(at + 8 + size)];
        if id == b"fmt " && body.len() >= 16 {
            format = u16_at(body, 0);
            channels = u16_at(body, 2).max(1);
            bits = u16_at(body, 14);
        } else if id == b"data" {
            let width = usize::from(bits / 8).max(1);
            let ch = usize::from(channels);
            let frames = body.len() / (width * ch);
            let mut left = vec![0.0; frames];
            let mut right = (ch > 1).then(|| vec![0.0; frames]);
            for f in 0..frames {
                for c in 0..ch.min(2) {
                    let off = (f * ch + c) * width;
                    let v = if format == 3 && bits == 32 {
                        f64::from(f32::from_bits(u32_at(body, off)))
                    } else {
                        f64::from(u16_at(body, off) as i16) / 32768.0
                    };
                    match (c, right.as_mut()) {
                        (0, _) => left[f] = v,
                        (_, Some(r)) => r[f] = v,
                        _ => {}
                    }
                }
            }
            return Ok(Sound { left, right });
        }
        at += 8 + size + (size & 1);
    }
    Err("no data in the WAV file".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(out: &mut [f64], hz: f64, amp: f64, partials: usize) {
        for (i, x) in out.iter_mut().enumerate() {
            let t = i as f64 / RATE;
            for p in 1..=partials {
                let n = p as f64;
                *x += amp / n * (2.0 * PI * hz * n * t).sin();
            }
        }
    }

    #[test]
    fn a_sine_is_found_at_its_note_and_its_size() {
        let mut e = Ears::new();
        let mut x = vec![0.0; FRAME_LEN];
        tone(&mut x, 440.0, 0.25, 1);
        let _ = e.look(&x);
        let peaks = e.peaks();
        assert!(!peaks.is_empty());
        assert!((peaks[0].hz - 440.0).abs() < 0.5, "{:?}", peaks[0]);
        assert!(
            (20.0 * (peaks[0].amp / 0.25).log10()).abs() < 0.5,
            "{:?}",
            peaks[0]
        );
    }

    #[test]
    fn a_half_step_is_rough_a_whole_tone_and_a_pure_fifth_are_not_one_note_alone_is_nothing() {
        let mut e = Ears::new();
        let above = rough_above();
        let mut x = vec![0.0; FRAME_LEN];
        tone(&mut x, 440.0, 0.2, 1);
        tone(&mut x, 440.0 * 16.0 / 15.0, 0.2, 1);
        assert!(e.look(&x).rough > above);
        x.fill(0.0);
        tone(&mut x, 440.0, 0.2, 1);
        tone(&mut x, 440.0 * 9.0 / 8.0, 0.2, 1);
        assert!(e.look(&x).rough < above);
        x.fill(0.0);
        tone(&mut x, 261.63, 0.15, 6);
        tone(&mut x, 261.63 * 1.5, 0.15, 6);
        assert!(e.look(&x).rough < above);
        x.fill(0.0);
        tone(&mut x, 261.63, 0.3, 6);
        assert!(e.look(&x).rough < 0.25 * above);
    }

    #[test]
    fn a_notes_octave_is_measured_against_the_note() {
        let mut x = vec![0.0; 4800];
        tone(&mut x, 698.46, 0.3, 1);
        for (i, v) in x.iter_mut().enumerate() {
            *v += 0.15 * (2.0 * PI * 1396.9 * i as f64 / RATE).sin();
        }
        let d = note_db(&x, 1396.9) - note_db(&x, 698.46);
        assert!((d - (-6.02)).abs() < 0.3, "{d}");
    }

    #[test]
    fn a_wav_of_sixteen_bit_stereo_reads_back() {
        let samples: [i16; 4] = [16384, -16384, 0, 32767];
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36u32 + 8).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&48_000u32.to_le_bytes());
        b.extend_from_slice(&(48_000u32 * 4).to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&8u32.to_le_bytes());
        for s in samples {
            b.extend_from_slice(&s.to_le_bytes());
        }
        let s = read_wav(&b).unwrap();
        assert_eq!(s.left, vec![0.5, 0.0]);
        assert_eq!(s.right.unwrap(), vec![-0.5, 32767.0 / 32768.0]);
    }
}
