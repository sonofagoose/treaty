//! Rendering a piece of sound: every voice into the room and out through the limiter.

use super::*;

impl Voice {
    pub(super) fn render_piece(&mut self, out: &mut [f32]) {
        let n = out.len() / 2;
        for s in &mut self.streams {
            s[..n].fill(0.0);
        }
        for c in &mut self.chord {
            c[..n].fill(0.0);
        }
        for c in &mut self.band_dry {
            c[..n].fill(0.0);
        }
        self.band_send[..n].fill(0.0);
        self.band.render(
            self.now,
            n,
            &self.palette.band,
            &mut self.band_dry,
            &mut self.band_send,
        );
        let fall = libm::powf(0.5, n as f32 / (0.05 * self.rate));
        for v in self.struck.iter_mut() {
            if v.awake {
                let stream = v.stream.min(STREAMS - 1);
                v.render(&mut self.streams[stream][..n], fall);
            }
        }
        let voice = self.palette.voice;
        for i in 0..n {
            let mut b = 0.0;
            for s in &mut self.sung {
                b += s.next(&voice);
            }
            let sq = b * b;
            self.bus_dc += (sq - self.bus_dc) * voice.settle;
            self.streams[Stream::Hum as usize][i] += b + voice.difference * (sq - self.bus_dc);
        }
        let ease = self.palette.tone.ease;
        for t in &mut self.tones {
            if !t.sounding() {
                continue;
            }
            let out = &mut self.streams[Stream::Tone as usize];
            for o in out[..n].iter_mut() {
                t.level += (t.target - t.level) * ease;
                let mut y = 0.0;
                for k in 0..t.n {
                    y += libm::sinf(core::f32::consts::TAU * t.phase[k]) * t.gain[k];
                    t.phase[k] += t.step[k];
                    if t.phase[k] >= 1.0 {
                        t.phase[k] -= 1.0;
                    }
                }
                *o += y * t.level;
            }
        }
        let shape = self.palette.chord;
        // each pad's place in the stereo field, worked out once a piece: a pad's pan is set only
        // as it starts, between pieces
        let pans: [(f32, f32); PADS] = std::array::from_fn(|k| {
            let a = (self.pads[k].pan + 1.0) * core::f32::consts::FRAC_PI_4;
            (
                libm::cosf(a) * core::f32::consts::SQRT_2,
                libm::sinf(a) * core::f32::consts::SQRT_2,
            )
        });
        for i in 0..n {
            let (mut l, mut r) = (0.0, 0.0);
            for (p, &(pl, pr)) in self.pads.iter_mut().zip(&pans) {
                let y = p.next(&shape);
                if y != 0.0 {
                    l += y * pl;
                    r += y * pr;
                }
            }
            self.chord[0][i] = l;
            self.chord[1][i] = r;
        }
        let room = self.palette.room;
        let limit = self.palette.limit;
        for i in 0..n {
            let mut dry = 0.0;
            let mut send = 0.0;
            for (k, s) in self.streams.iter().enumerate() {
                dry += s[i];
                if k != Stream::Chord as usize {
                    send += s[i] * room.sends[k];
                }
            }
            let (cl, cr) = (self.chord[0][i], self.chord[1][i]);
            send += (cl + cr) * 0.5 * room.sends[Stream::Chord as usize];
            send += self.band_send[i] * room.send_band;
            // the band joins the bed: the chord's pair carries it from here on
            let (cl, cr) = (cl + self.band_dry[0][i], cr + self.band_dry[1][i]);
            let (wl, wr) = self.room.process(send);
            let (mut wl, mut wr) = (wl * room.wet, wr * room.wet);
            if let Some(gone) = self.leaving.as_mut() {
                let (gl, gr) = gone.process(0.0);
                wl += gl * self.leaving_wet;
                wr += gr * self.leaving_wet;
            }
            let (l, r) = if self.warmth.engaged() {
                // warm: the bed muffled, Drip a little, the strikes bright on top
                let pocket = self.palette.pocket;
                self.warmth.tick(&pocket, self.rate);
                let answer = self.streams[Stream::Answer as usize][i];
                let beat = self.streams[Stream::Beat as usize][i];
                let bed = dry - answer - beat;
                let (bl, br) = self.warmth.bed(bed + cl + wl, bed + cr + wr);
                let lit = self.warmth.beat(beat) + self.warmth.answer(answer, pocket.strike_bypass);
                if self.speaker {
                    let mono = self.high_pass.process((bl + br) * 0.5 + lit);
                    (mono, mono)
                } else {
                    (bl + lit, br + lit)
                }
            } else if self.speaker {
                let mono = self
                    .high_pass
                    .process(dry + (cl + cr) * 0.5 + (wl + wr) * 0.5);
                (mono, mono)
            } else {
                (dry + cl + wl, dry + cr + wr)
            };
            let (l, r) = if limit.soft {
                (knee(l, limit.knee), knee(r, limit.knee))
            } else {
                self.limiter.process(l, r)
            };
            out[2 * i] = l;
            out[2 * i + 1] = r;
        }
        if self.leaving.is_some() {
            self.leaving_left = self.leaving_left.saturating_sub(n as u32);
            if self.leaving_left == 0
                && let Some(gone) = self.leaving.take()
            {
                self.give_back(gone);
            }
        }
    }
}

/// Gameguy's soft knee: straight up to `knee`, then bending toward 1.
#[inline]
fn knee(x: f32, knee: f32) -> f32 {
    let a = x.abs();
    if a <= knee {
        return x;
    }
    let room = 1.0 - knee;
    let y = knee + room * (1.0 - 1.0 / (1.0 + (a - knee) / room));
    y.copysign(x)
}

#[cfg(test)]
mod tests {
    use super::knee;

    #[test]
    fn the_knee_is_straight_below_and_never_reaches_one() {
        assert_eq!(knee(0.5, 0.7), 0.5);
        assert_eq!(knee(-0.7, 0.7), -0.7);
        assert!(knee(5.0, 0.7) < 1.0 && knee(5.0, 0.7) > 0.9);
        assert!((knee(-5.0, 0.7) + knee(5.0, 0.7)).abs() < 1e-7);
        // Gameguy's: 0.7 + 0.3 (1 - 1 / (1 + (|s| - 0.7) 3.3333))
        let g = 0.7 + 0.3 * (1.0 - 1.0 / (1.0 + (0.9 - 0.7) * (1.0 / 0.3)));
        assert!((knee(0.9, 0.7) - g).abs() < 1e-6);
    }
}
