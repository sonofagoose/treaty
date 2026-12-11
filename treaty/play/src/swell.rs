//! R2 held, free in a place: Hum's swell, and its landing. Each bar held, on its one, a voice joins
//! him: the next note of the chord's arpeggio. Let go on Drip's tick, after a bar held at least,
//! and the chord under him lands: it rings out from him, fullest on the one, less on another beat,
//! lighter on the half beat between; its ring of light goes out over the place and the things in
//! the chord answer as it reaches them; the band answers. Off the tick the hum only stops: timing
//! amplifies and never blocks. Drip, if nothing threatens, sings along with a hum come in on his
//! beat, and with one held a bar if not, over home and the lean (a fifth over Hum, he would rub
//! anywhere else). Gameguy's (`game/src/world/world.zig`, `landCadenceSub`), carried by its
//! numbers; they are `content/swell.toml`.

use accord_world::Content;
use accord_world::Family;
use accord_world::harmony::{Call, Strike, arpeggio};
use serde::Deserialize;
use sonido_theory::{Degree, Note, Voicing};

use crate::{ANSWERS, Play, RATE, Sound, Source};

/// A voice that joins the swell.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    pub gain: f32,
    pub more: f32,
    pub ring: f32,
    pub voices: u32,
}

/// How full a landing is where it lands, and how long its chord rings.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Where {
    pub full: f32,
    pub more: f32,
    pub ring: f32,
}

/// A landing's numbers.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Land {
    pub near: f32,
    pub gain: f32,
    pub bell: f32,
    pub reach: f32,
    pub one: Where,
    pub beat: Where,
    pub half: Where,
}

/// The swell's numbers.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub most_bars: u32,
    pub voice: Voice,
    pub land: Land,
}

impl Numbers {
    pub fn from_content(c: &Content) -> Result<Numbers, String> {
        c.file("swell.toml")
    }
}

/// A hum held, swelling: when it came in, and the bars it has been held through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swell {
    pub since: u64,
    pub bars: u32,
}

/// Where a let-go landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landed {
    One,
    Beat,
    Half,
}

impl Play {
    /// A hum came in, free in a place: the swell begins, and Drip sings along if it came in on his
    /// beat with nothing to count in; else he will after a bar held.
    pub(crate) fn swell_begins(&mut self, press: u64, out: &mut Vec<Sound>) {
        self.voice.swell = Some(Swell {
            since: press,
            bars: 0,
        });
        let (_, off) = self.clock.nearest(press);
        let calm = !self.combat.engaged(&self.here().pack, self.hum_at());
        if calm && self.drip.awake && self.clock.started(press) && off <= self.window() {
            self.drip_sings_along(press, out);
        } else {
            self.voice.bar_from = Some(self.clock.at_or_after(press));
        }
    }

    /// Drip comes in a fifth over Hum, if nothing threatens and the chord is home or the lean.
    fn drip_sings_along(&mut self, at: u64, out: &mut Vec<Sound>) {
        let fits = matches!(
            self.harmony.home.degree(self.harmony.cell),
            Some(Degree::Tonic | Degree::Dominant)
        );
        if fits && !self.drip.singing {
            out.push(Sound::Drip { at, on: true });
            self.drip.singing = true;
            self.drip.joined_at = at;
        }
        self.voice.bar_from = None;
    }

    /// Free in a place, each step: Drip comes to a hum held a bar off his beat.
    pub(crate) fn swell_step(&mut self, now: u64, out: &mut Vec<Sound>) {
        let bar = u64::from(self.n.time.hum_bar.max(1));
        if let Some(k0) = self.voice.bar_from
            && self.voice.humming
            && now >= self.clock.at(k0 + bar)
        {
            let calm = !self.combat.engaged(&self.here().pack, self.hum_at());
            if calm {
                self.drip_sings_along(self.clock.at(k0 + bar), out);
            } else {
                self.voice.bar_from = None;
            }
        }
    }

    /// A bar's one, sent half a beat ahead as Drip ticks it: if Hum is swelling, a bar more, and a
    /// voice joins him with the arpeggio's next note.
    pub(crate) fn swell_bar(&mut self, at: u64, out: &mut Vec<Sound>) {
        let n = self.swell;
        let Some(s) = self.voice.swell.as_mut() else {
            return;
        };
        if s.bars >= n.most_bars {
            return;
        }
        s.bars += 1;
        let bars = s.bars;
        if bars > n.voice.voices {
            return;
        }
        let notes = arpeggio(self.harmony.chord(), self.harmony.third);
        let note = notes[(bars as usize - 1) % notes.len()];
        out.push(Sound::Strike(Strike {
            at,
            family: Family::String,
            note,
            gain: n.voice.gain + n.voice.more * (bars - 1) as f32,
            dull: 0.1,
            source: Source::Hum.id(),
            ring: n.voice.ring,
        }));
    }

    /// The hum let go at `at`, free in a place: on Drip's tick after a bar held, it lands.
    pub(crate) fn swell_ends(&mut self, at: u64, out: &mut Vec<Sound>) {
        let Some(s) = self.voice.swell.take() else {
            return;
        };
        let n = self.swell.land;
        let beat = self.clock.beat();
        if !self.clock.started(at) || at < s.since + 4 * beat || s.bars == 0 {
            return;
        }
        let w = self.window();
        let (k, off) = self.clock.nearest(at);
        let pos = self.clock.position(at);
        let half_off = (pos.fract() - 0.5).abs() as f32 * self.clock.beat_s();
        let (landed, err, within) = if off <= w {
            let landed = if self.clock.is_one(k) {
                Landed::One
            } else {
                Landed::Beat
            };
            (landed, off, w)
        } else if half_off <= w * 0.5 {
            (Landed::Half, half_off, w * 0.5)
        } else {
            return;
        };
        let place = match landed {
            Landed::One => n.one,
            Landed::Beat => n.beat,
            Landed::Half => n.half,
        };
        let bars = s.bars.min(self.swell.most_bars) as f32;
        let near = 1.0 - err / within.max(1e-4);
        let full = (place.full + place.more * bars) * (1.0 - n.near + n.near * near);
        // the chord under Hum, as his voice has opened it, ringing out from him
        let chord = self.harmony.chord();
        let voicing = if self.harmony.third {
            Voicing::TRIAD
        } else {
            Voicing::OPEN_FIFTH
        };
        for (note, _) in chord.plain(voicing).iter() {
            out.push(Sound::Strike(Strike {
                at,
                family: Family::String,
                note,
                gain: n.gain * full,
                dull: 0.0,
                source: Source::Hum.id(),
                ring: place.ring,
            }));
        }
        if landed == Landed::Half {
            out.push(Sound::Strike(Strike {
                at,
                family: Family::Bell,
                note: chord.root.up(Note::OCTAVE),
                gain: n.gain * full * n.bell,
                dull: 0.0,
                source: Source::Hum.id(),
                ring: place.ring * 0.55,
            }));
        }
        // its ring goes out over the place, and what is in the chord answers as it reaches it
        let from = [self.hum.body.x, self.hum.body.z];
        self.voice.rings.push((
            at,
            [self.hum.body.x, self.hum.body.y, self.hum.body.z],
            full,
        ));
        let call = Call {
            at,
            from,
            source: ANSWERS,
            strength: full * n.reach,
        };
        let mut answers = Vec::new();
        let things = if self.in_cave() {
            &mut self.below.things
        } else {
            &mut self.garden.things
        };
        things.answer(&self.harmony, call, &mut answers);
        out.extend(answers.into_iter().map(Sound::Strike));
        // and the band with it
        self.band_sounds(at, out);
        self.done.landings += 1;
        self.tell(format!(
            "the hum lands, {} ({:.2} full), at {:.1} s",
            match landed {
                Landed::One => "on the one",
                Landed::Beat => "on a beat",
                Landed::Half => "on the half beat",
            },
            full,
            at as f32 / RATE as f32
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::in_the_garden;
    use crate::{Hands, Sound, Source};

    /// Hum in the Garden, nothing near, presses R2 on beat 1 and lets go `at` beats in. What the
    /// log says of the landing, if it landed, and the voices that joined before the let-go.
    fn hum(at: f64) -> (Option<String>, usize) {
        let mut o = in_the_garden();
        let beat = o.clock.beat();
        let press = beat;
        let release = (at * beat as f64) as u64;
        let mut out = Vec::new();
        let mut now = 0;
        while now + 800 <= press {
            o.step(&Hands::default(), now, &mut out);
            now += 800;
        }
        let pressed = Hands {
            hum_down: true,
            hum_held: true,
            hum_at: Some(press),
            ..Hands::default()
        };
        o.step(&pressed, now, &mut out);
        now += 800;
        let held = Hands {
            hum_held: true,
            ..Hands::default()
        };
        while now + 800 <= release {
            o.step(&held, now, &mut out);
            now += 800;
        }
        let joined = out
            .iter()
            .filter(|s| matches!(s, Sound::Strike(k) if k.source == Source::Hum.id()))
            .count();
        o.told.clear();
        let let_go = Hands {
            hum_up: true,
            hum_up_at: Some(release),
            ..Hands::default()
        };
        o.step(&let_go, now, &mut out);
        let landed = o
            .told
            .iter()
            .find(|l| l.starts_with("the hum lands"))
            .cloned();
        (landed, joined)
    }

    fn full(line: &str) -> f32 {
        let a = line.find('(').unwrap() + 1;
        line[a..a + 4].parse().unwrap()
    }

    #[test]
    fn a_hum_let_go_on_drips_tick_lands_fullest_on_the_one_and_never_off_it() {
        // Drip wakes with the hum on beat 1, which he makes the one: the ones are 1, 5 and 9
        let (one, joined) = hum(5.0);
        let one = one.expect("on the one, it lands");
        assert!(one.contains("on the one"), "{one}");
        assert_eq!(joined, 2, "a voice joined on each one held through");
        let beat = hum(6.0).0.expect("on a beat");
        assert!(beat.contains("on a beat"), "{beat}");
        let half = hum(5.5).0.expect("on the half beat");
        assert!(half.contains("on the half beat"), "{half}");
        assert!(full(&one) > full(&beat) && full(&beat) > full(&half));
        // off the tick it only stops: nothing is lost, and nothing lands
        assert_eq!(hum(5.3).0, None);
        // a tap never lands
        assert_eq!(hum(1.9).0, None);
    }
}
