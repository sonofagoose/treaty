//! From the file to the shapes: each number checked, each part built, a misspelt or impossible
//! value an error naming its key.

use super::*;

pub(super) fn family_of(number: u8, key: &str) -> Result<Family, String> {
    Ok(match number {
        0 => Family::Bell,
        1 => Family::String,
        2 => Family::OpenPipe,
        3 => Family::StoppedPipe,
        4 => Family::Bar,
        5 => Family::Skin,
        6 => Family::Fork,
        7 => Family::ForkOctave,
        8 => Family::Tone,
        _ => {
            return Err(format!(
                "{key}: no family numbered {number} (bell 0 to tone 8)"
            ));
        }
    })
}

pub(super) fn note(ratio: [u32; 2], key: &str) -> Result<Note, String> {
    Note::from_ratio(ratio[0], ratio[1]).ok_or_else(|| {
        format!(
            "{key}: {}/{} is not a ratio of 2, 3, 5 and 7",
            ratio[0], ratio[1]
        )
    })
}

pub(super) fn number(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} is not a number"))
    }
}

pub(super) fn positive(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() && value > 0.0 {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} must be more than 0"))
    }
}

pub(super) fn not_negative(value: f64, key: &str) -> Result<f32, String> {
    if value.is_finite() && value >= 0.0 {
        Ok(value as f32)
    } else {
        Err(format!("{key}: {value} must not be under 0"))
    }
}

pub(super) fn switch(value: u8, key: &str) -> Result<bool, String> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(format!("{key}: {value} must be 0 or 1")),
    }
}

pub(super) fn partials(list: &[PartialFile], key: &str) -> Result<Partials, String> {
    if list.is_empty() {
        return Err(format!("{key}: no partials"));
    }
    if list.len() > MOST_PARTIALS {
        return Err(format!(
            "{key}: {} partials, and {MOST_PARTIALS} at most",
            list.len()
        ));
    }
    let mut out = Partials {
        list: [Partial::NONE; MOST_PARTIALS],
        len: list.len(),
    };
    for (i, p) in list.iter().enumerate() {
        let here = format!("{key}.{i}");
        let pitch = match (p.ratio, p.mult) {
            (Some(r), None) => Pitch::Ratio(note(r, &format!("{here}.ratio"))?),
            (None, Some(m)) => Pitch::Mult(positive(m, &format!("{here}.mult"))?),
            _ => return Err(format!("{here}: give a ratio or a mult, one of them")),
        };
        let minor = match (p.minor, pitch) {
            (None, _) => None,
            (Some(r), Pitch::Ratio(_)) => Some(note(r, &format!("{here}.minor"))?),
            (Some(_), Pitch::Mult(_)) => return Err(format!("{here}: a mult has no minor")),
        };
        let opens = p.opens.unwrap_or(0);
        if !matches!(opens, 0 | 5 | 7) {
            return Err(format!(
                "{here}.opens: {opens} must be 5 (the third) or 7 (the seventh)"
            ));
        }
        let ring = match p.ring {
            Some(r) => positive(r, &format!("{here}.ring"))?,
            None => 0.0,
        };
        out.list[i] = Partial {
            pitch,
            minor,
            gain: not_negative(p.gain, &format!("{here}.gain"))?,
            opens,
            ring,
        };
    }
    Ok(out)
}

pub(super) fn vowel(list: &[FormantFile], key: &str) -> Result<Vowel, String> {
    if list.is_empty() || list.len() > MOST_FORMANTS {
        return Err(format!(
            "{key}: 1 to {MOST_FORMANTS} resonances, not {}",
            list.len()
        ));
    }
    let none = Formant {
        hz: 0.0,
        width: 0.0,
        level: 0.0,
        speaker: 0.0,
    };
    let mut out = Vowel {
        formants: [none; MOST_FORMANTS],
        len: list.len(),
    };
    for (i, f) in list.iter().enumerate() {
        let here = format!("{key}.{i}");
        out.formants[i] = Formant {
            hz: positive(f.hz, &format!("{here}.hz"))?,
            width: positive(f.width, &format!("{here}.width"))?,
            level: not_negative(f.level, &format!("{here}.level"))?,
            speaker: not_negative(f.speaker, &format!("{here}.speaker"))?,
        };
    }
    Ok(out)
}

pub(super) fn family(f: &FamilyFile, key: &str) -> Result<Instrument, String> {
    let exciter = match f.exciter {
        0 => Exciter::Mallet(
            f.hardness
                .ok_or_else(|| format!("{key}: a mallet (exciter 0) needs a hardness"))?
                .clamp(0.0, 1.0) as f32,
        ),
        1 => Exciter::Burst(
            f.burst
                .ok_or_else(|| format!("{key}: a burst (exciter 1) needs `burst`"))?
                .max(1),
        ),
        2 => Exciter::Breath(
            f.breath
                .ok_or_else(|| format!("{key}: a breath (exciter 2) needs `breath`"))?
                .max(2),
        ),
        n => return Err(format!("{key}.exciter: {n} must be 0, 1 or 2")),
    };
    Ok(Instrument {
        exciter,
        level: not_negative(f.level, &format!("{key}.level"))?,
        tilt: not_negative(f.tilt, &format!("{key}.tilt"))?,
        ring: positive(f.ring, &format!("{key}.ring"))?,
        partials: partials(&f.partial, &format!("{key}.partial"))?,
    })
}

pub(super) fn room(r: &RoomFile, key: &str) -> Result<RoomShape, String> {
    let kind = match r.kind {
        0 => RoomKind::Combs,
        1 => RoomKind::Habitat,
        n => {
            return Err(format!(
                "{key}.kind: {n} must be 0 (combs) or 1 (the habitat)"
            ));
        }
    };
    let mut combs = [0u32; MOST_COMBS];
    let mut passes = [0u32; MOST_PASSES];
    let (mut n_combs, mut n_passes) = (0, 0);
    let mut feedback = 0.0;
    let mut pass_feedback = 0.0;
    let (mut decay, mut predelay_ms, mut width) = (0.0, 0.0, 100.0);
    match kind {
        RoomKind::Combs => {
            let list = r
                .combs
                .as_ref()
                .ok_or_else(|| format!("{key}: combs are needed"))?;
            if list.is_empty() || list.len() > MOST_COMBS {
                return Err(format!("{key}.combs: 1 to {MOST_COMBS} of them"));
            }
            n_combs = list.len();
            for (k, &c) in list.iter().enumerate() {
                combs[k] = c.max(1);
            }
            let list = r
                .passes
                .as_ref()
                .ok_or_else(|| format!("{key}: passes are needed"))?;
            if list.len() > MOST_PASSES {
                return Err(format!("{key}.passes: {MOST_PASSES} at most"));
            }
            n_passes = list.len();
            for (k, &p) in list.iter().enumerate() {
                passes[k] = p.max(1);
            }
            feedback = number(
                r.feedback
                    .ok_or_else(|| format!("{key}: feedback is needed"))?,
                &format!("{key}.feedback"),
            )?
            .clamp(0.0, 0.99);
            pass_feedback = number(
                r.pass_feedback
                    .ok_or_else(|| format!("{key}: pass_feedback is needed"))?,
                &format!("{key}.pass_feedback"),
            )?
            .clamp(-0.99, 0.99);
        }
        RoomKind::Habitat => {
            decay = number(
                r.decay.ok_or_else(|| format!("{key}: decay is needed"))?,
                &format!("{key}.decay"),
            )?
            .clamp(0.0, 100.0);
            predelay_ms = number(r.predelay_ms.unwrap_or(0.0), &format!("{key}.predelay_ms"))?
                .clamp(0.0, 100.0);
            width = number(r.width.unwrap_or(100.0), &format!("{key}.width"))?.clamp(0.0, 100.0);
        }
    }
    let mode = r.mode.unwrap_or(3);
    let mode_warm = r.mode_warm.unwrap_or(1);
    if mode > 3 || mode_warm > 3 {
        return Err(format!(
            "{key}: a mode is 0 neutral, 1 major, 2 minor or 3 open fifth"
        ));
    }
    let send_band = not_negative(r.send_band, &format!("{key}.send_band"))?;
    let sends = {
        let mut s = [0.0f32; STREAMS];
        for (stream, value, name) in [
            (Stream::Call, r.send_call, "send_call"),
            (Stream::Hum, r.send_hum, "send_hum"),
            (Stream::Chord, r.send_chord, "send_chord"),
            (Stream::Answer, r.send_answer, "send_answer"),
            (Stream::Beat, r.send_beat, "send_beat"),
            (Stream::Drop, r.send_drop, "send_drop"),
            (Stream::Tone, r.send_tone, "send_tone"),
            (Stream::Shell, r.send_shell, "send_shell"),
        ] {
            s[stream as usize] = not_negative(value, &format!("{key}.{name}"))?;
        }
        s
    };
    Ok(RoomShape {
        kind,
        combs,
        n_combs,
        comb_spread: r.comb_spread.unwrap_or(0),
        size: positive(r.size, &format!("{key}.size"))?,
        feedback,
        damping: not_negative(r.damping, &format!("{key}.damping"))?,
        passes,
        n_passes,
        pass_spread: r.pass_spread.unwrap_or(0),
        pass_feedback,
        decay,
        predelay_ms,
        width,
        colour: (not_negative(r.colour.unwrap_or(0.0), &format!("{key}.colour"))? * 0.01).min(1.0),
        mode,
        mode_warm,
        centre: note(r.centre.unwrap_or([1, 1]), &format!("{key}.centre"))?,
        wet: not_negative(r.wet, &format!("{key}.return"))?,
        sends,
        send_band,
    })
}

pub(super) fn cue(c: &CueFile, key: &str) -> Result<CuePatch, String> {
    Ok(CuePatch {
        family: family_of(c.family, &format!("{key}.family"))?,
        ratio: note(c.ratio, &format!("{key}.ratio"))?,
        gain: not_negative(c.gain, &format!("{key}.gain"))?,
        ring: positive(c.ring, &format!("{key}.ring"))?,
    })
}
