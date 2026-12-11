//! What each message the engine is told becomes: a strike, a held tone, a call, a drop, a chord.

use super::*;

impl Voice {
    pub(super) fn strike_with(
        &mut self,
        f0: f32,
        parts: &partials::Parts,
        exciter: crate::palette::Exciter,
        strength: f32,
        source: u32,
        stream: Stream,
    ) -> usize {
        let free = (0..STRUCK)
            .map(|k| (self.next_struck + k) % STRUCK)
            .find(|&i| !self.struck[i].awake);
        let i = free.unwrap_or(self.next_struck);
        self.next_struck = (i + 1) % STRUCK;
        self.strikes = self.strikes.wrapping_add(1);
        let seed = struck::seed(self.strikes);
        self.struck[i].strike(
            parts,
            struck::Blow {
                f0,
                exciter,
                strength,
                seed,
                source,
                stream: stream as usize,
            },
        );
        i
    }

    pub(super) fn event(&mut self, e: &Event) {
        match e.what {
            What::Strike => {
                let open = self.open();
                let inst = self.palette.families[family_index(e.family)];
                let ring = if e.ring > 0.0 { e.ring } else { inst.ring } * self.stretch;
                let mut parts = partials::struck(&inst, ring, e.dull, open, self.palette.minor);
                let f0 = self.hz(e.note);
                if self.speaker {
                    partials::floor_rule(&mut parts, f0, &self.palette.floor);
                }
                self.strike_with(
                    f0,
                    &parts,
                    inst.exciter,
                    e.gain * inst.level,
                    e.source,
                    Stream::of_strike(e.voice),
                );
            }
            What::VoiceOn | What::VoiceOff => {
                let k = usize::from(e.voice).min(SUNG - 1);
                let step = self.hz(e.note) / self.rate;
                let s = &mut self.sung[k];
                if e.what == What::VoiceOn {
                    s.step = step;
                    s.target = e.gain;
                    s.source = e.source;
                } else {
                    s.target = 0.0;
                }
            }
            What::Tone => self.tone(e),
        }
    }

    /// A held tone began, changed or (at no gain) ends. `voice` is its slot; its family says
    /// what it is: a stopped pipe, an open pipe, or a plain tone.
    pub(super) fn tone(&mut self, e: &Event) {
        // a tone let go fades on its own note: it is never retuned on its way out
        if e.gain <= 0.0 {
            self.tones[usize::from(e.voice) % TONES].target = 0.0;
            return;
        }
        let shape = self.palette.tone;
        let pipe = match e.family {
            accord_world::Family::StoppedPipe => partials::Pipe::Stopped,
            accord_world::Family::OpenPipe => partials::Pipe::Open,
            _ => partials::Pipe::Plain,
        };
        let list = match pipe {
            partials::Pipe::Stopped => shape.stopped,
            partials::Pipe::Open => shape.open,
            partials::Pipe::Plain => shape.plain,
        };
        let f0 = self.hz(e.note);
        let parts = partials::held(
            &list,
            pipe,
            f0,
            &self.palette.floor,
            self.speaker,
            self.open(),
        );
        let t = &mut self.tones[usize::from(e.voice) % TONES];
        t.n = parts.len;
        for k in 0..parts.len {
            t.step[k] = f0 * parts.mult[k] / self.rate;
            t.gain[k] = parts.gain[k];
        }
        t.target = e.gain;
        t.source = e.source;
    }

    pub(super) fn call(&mut self, c: &Call) {
        let p = self.palette.call;
        let open = self.open();
        let note = partials::fold(c.root, c.day, p.fold).unwrap_or(c.root);
        let f0 = self.hz(note);
        let mut parts = partials::struck(
            &p.instrument,
            p.instrument.ring,
            0.0,
            open,
            self.palette.minor,
        );
        if self.speaker {
            partials::floor_rule(&mut parts, f0, &self.palette.floor);
        }
        self.strike_with(
            f0,
            &parts,
            p.instrument.exciter,
            c.gain * p.instrument.level,
            c.source,
            Stream::Call,
        );
    }

    pub(super) fn drop(&mut self, d: &Droplet) {
        let p = self.palette.drop;
        let open = self.open();
        let note = d
            .day
            .checked_up(if d.one { p.one } else { p.note })
            .unwrap_or(d.day);
        let f0 = self.hz(note);
        let mut parts = partials::struck(&p.instrument, 1.0, 0.0, open, false);
        if self.speaker {
            partials::floor_rule(&mut parts, f0, &self.palette.floor);
        }
        let i = self.strike_with(
            f0,
            &parts,
            p.instrument.exciter,
            d.gain * p.instrument.level,
            d.source,
            Stream::Drop,
        );
        self.struck[i].rise(p.rise_from, p.rise_ms * self.rate / 1000.0);
    }

    pub(super) fn chord(&mut self, h: &Held) {
        let shape = self.palette.chord;
        let open = self.open();
        let mut want: [(Note, f32, f32, f32); 5] = [(Note::C, 0.0, 0.0, 0.0); 5];
        let mut n = 0;
        if let Some(chord) = h.chord {
            let voicing = if open.third {
                Voicing::TRIAD
            } else {
                Voicing::OPEN_FIFTH
            };
            let members = chord.plain(voicing);
            let ground = partials::fold(chord.root, h.day, shape.ground).unwrap_or(chord.root);
            if shape.close {
                let mut tones: [(Note, f32); 3] = [(Note::C, 0.0); 3];
                let mut m = 0;
                for (note, role) in members.iter() {
                    let gain = match role {
                        Role::Root => shape.root,
                        Role::Fifth => shape.fifth,
                        Role::Third => shape.third,
                        _ => 0.0,
                    };
                    if gain > 0.0 && m < 3 {
                        tones[m] = (
                            partials::fold(note, h.day, shape.window).unwrap_or(note),
                            gain,
                        );
                        m += 1;
                    }
                }
                tones[..m].sort_by(|a, b| a.0.ratio().total_cmp(&b.0.ratio()));
                for (i, &(note, gain)) in tones[..m].iter().enumerate() {
                    let pan = match m {
                        1 => 0.0,
                        2 => [-0.2, 0.2][i],
                        _ => [-0.25, 0.0, 0.25][i],
                    } * self.palette.chord_spread
                        / 0.25;
                    want[n] = (note, shape.gain * gain * h.gain, pan, shape.release_ms);
                    n += 1;
                }
            } else {
                // the root's own overtones: the ground, three times it and five times it
                want[n] = (
                    ground.up(Note::FIFTH).up(Note::OCTAVE),
                    shape.gain * shape.fifth * h.gain,
                    -0.2,
                    shape.release_ms,
                );
                n += 1;
                let third = if open.third {
                    ground
                        .up(Note::MAJOR_THIRD)
                        .up(Note::OCTAVE)
                        .up(Note::OCTAVE)
                } else {
                    ground.up(Note::OCTAVE)
                };
                want[n] = (
                    third,
                    shape.gain * if open.third { shape.third } else { shape.root } * h.gain,
                    0.2,
                    shape.release_ms,
                );
                n += 1;
            }
            want[n] = (
                ground,
                shape.ground_gain * h.gain,
                0.0,
                shape.ground_release_ms,
            );
            n += 1;
            self.chord_source = h.source;
        }
        for pad in &mut self.pads {
            if pad.held()
                && !want[..n]
                    .iter()
                    .any(|w| pad.note.is_some_and(|p| same_pitch(p, w.0)))
            {
                pad.amp.gate_off();
            }
        }
        for &(note, gain, pan, release) in &want[..n] {
            if self
                .pads
                .iter()
                .any(|p| p.held() && p.note.is_some_and(|q| same_pitch(q, note)))
            {
                continue;
            }
            let i = self
                .pads
                .iter()
                .position(|p| !p.amp.is_active())
                .unwrap_or_else(|| {
                    let mut best = 0;
                    let mut quiet = f32::MAX;
                    for (k, p) in self.pads.iter().enumerate() {
                        if !p.held() && p.amp.level() < quiet {
                            quiet = p.amp.level();
                            best = k;
                        }
                    }
                    best
                });
            let f0 = self.hz(note);
            self.pads[i].start(note, f0, gain, pan, release, &shape);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::engine;
    use crate::palette::tests::palette;
    use sonido_theory::{Cell, Key};

    #[test]
    fn twelve_equal_fifths_come_home_seven_octaves_up() {
        let c4 = 261.6256;
        let mut n = Note::C;
        for _ in 0..12 {
            n = n.up(Note::FIFTH);
        }
        let home = equal_hz(c4, n) / 128.0;
        assert!((home - c4).abs() < 1e-4 * c4, "{home}");
        // a fifth is 700 cents, a major third 400: equal, not pure
        assert!((equal_hz(c4, Note::FIFTH) / c4 - 2f32.powf(7.0 / 12.0)).abs() < 1e-5);
        assert!((equal_hz(c4, Note::MAJOR_THIRD) / c4 - 2f32.powf(4.0 / 12.0)).abs() < 1e-5);
        // and A4 is 440
        assert!((equal_hz(c4, Note::of(5, 3)) - 440.0).abs() < 0.01);
    }

    #[test]
    fn c_am_f_g_c_keeps_the_tones_they_share_on_the_same_pads() {
        let p = palette();
        let (_control, mut voice) = engine(48_000, p.clone());
        // which pad holds which pitch (in equal cents) once `cell` is held
        let held = |voice: &mut Voice, cell: Cell| {
            voice.chord(&p.chord(0, Some(Key::C.chord_on(cell)), Note::C, 1));
            let mut pads: Vec<(i64, usize)> = voice
                .pads
                .iter()
                .enumerate()
                .filter(|(_, pad)| pad.held())
                .filter_map(|(i, pad)| pad.note.map(|n| (n.equal_cents().round() as i64, i)))
                .collect();
            pads.sort_unstable();
            pads
        };
        let mut before = held(&mut voice, Cell::major(0));
        assert!(!before.is_empty());
        for cell in [
            Cell::minor(0),
            Cell::major(11),
            Cell::major(1),
            Cell::major(0),
        ] {
            let after = held(&mut voice, cell);
            for (cents, pad) in &after {
                if let Some((_, was)) = before.iter().find(|(c, _)| c == cents) {
                    assert_eq!(
                        pad, was,
                        "{cents} cents moved to another pad going to {cell:?}"
                    );
                }
            }
            before = after;
        }
    }
}
