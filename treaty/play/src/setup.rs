//! How a play is made from content, and renewed from it while the game runs, keeping its state:
//! every part read, or the first that does not read named (`docs/engine.md`, rule 3).

use super::*;

impl Play {
    /// The play from content, its first sample `now`: every part read, or the first that does not
    /// read named. It begins in the dark, or in the Garden if the bench says so
    /// (`begin_in_garden`).
    pub fn from_content(c: &Content, now: u64) -> Result<Play, String> {
        let mut play = Play::from_the_dark(c, now)?;
        if play.n.time.begin_in_garden {
            play.begin_in_garden(now);
        }
        Ok(play)
    }

    /// The play from content, begun in the dark whatever the bench says.
    pub fn from_the_dark(c: &Content, now: u64) -> Result<Play, String> {
        let n = Numbers::from_content(c).map_err(|e| format!("the opening: {e}"))?;
        let moves = Moves::from_content(c).map_err(|e| format!("Hum's moves: {e}"))?;
        let figure = Figure::from_content(c).map_err(|e| format!("Hum's figure: {e}"))?;
        let mut harmony = Harmony::from_content(c).map_err(|e| format!("the chords: {e}"))?;
        let combat = Combat::from_content(c).map_err(|e| format!("the fight: {e}"))?;
        let place = Place::from_content(c, place::GARDEN, &harmony.kinds, &combat.n.kinds)
            .map_err(|e| format!("the Garden: {e}"))?;
        let below = Place::from_content(c, place::UNDER, &harmony.kinds, &combat.n.kinds)
            .map_err(|e| format!("under the Garden: {e}"))?;
        let spigot =
            Spigot::new(spigot::Numbers::from_content(c).map_err(|e| format!("the spigot: {e}"))?);
        let water = Water::from_content(c).map_err(|e| format!("the water: {e}"))?;
        let evening = Evening::from_content(c).map_err(|e| format!("the evening: {e}"))?;
        let cave = Cave::from_content(c).map_err(|e| format!("the cave: {e}"))?;
        let pulse = PulseNumbers::from_content(c).map_err(|e| format!("the beat: {e}"))?;
        harmony.enter(place.home);
        let day = place.home.key.tonic();
        Ok(Play {
            n,
            hum: Hum::new(moves, figure),
            act: Act::Opening(Opening::Dark),
            since: now,
            clock: Clock::new(pulse.default_bpm, now),
            pulse,
            now,
            scene: Scene::default(),
            voice: Singing::default(),
            count: crate::count::Count::default(),
            swell: swell::Numbers::from_content(c).map_err(|e| format!("the swell: {e}"))?,
            band: crate::band::Numbers::from_content(c).map_err(|e| format!("the band: {e}"))?,
            drip: Drip::new(drip::Numbers::from_content(c).map_err(|e| format!("Drip: {e}"))?),
            chords: Chords::new(day),
            harmony,
            garden: place,
            below,
            spigot,
            water,
            evening,
            dusk: Dusk::default(),
            cave,
            under: Under::default(),
            done: Done::default(),
            mix: Mix::from_content(c).map_err(|e| format!("the governor: {e}"))?,
            combat,
            fight: Fight::default(),
            way: Way::default(),
            asks: Asks::from_content(c).map_err(|e| format!("the asks: {e}"))?,
            book: crate::done::Words::from_content(c)?,
            told: Vec::new(),
            begun_late: false,
            keep: false,
        })
    }

    /// The play as the opening leaves it, without the opening: the page stood, Hum before the
    /// spigot and facing it, Drip come down to his head, home under him. For trying a thing on the
    /// bench without the opening each time (`begin_in_garden` in `opening.toml`).
    pub(crate) fn begin_in_garden(&mut self, now: u64) {
        let m = self.mouth();
        self.hum.body.x = m[0];
        self.hum.body.z = m[2] + self.n.page.before_drip;
        self.hum.body.face = 0.0;
        self.scene.stand = 1.0;
        self.done.walked = true;
        self.done.sung_in = true;
        self.scene.said_inside = true;
        self.drip.fall = Some(now);
        self.act = Act::Free(Here::Above);
        self.since = now;
        self.begun_late = true;
    }

    /// New content while the game runs: every part's numbers again, its state kept. A part whose
    /// numbers do not read keeps its old ones.
    pub fn renew(&mut self, c: &Content) {
        if let Ok(p) = PulseNumbers::from_content(c) {
            // the bench changed the tempo: the beat keeps its place and goes on at the new one
            if p.default_bpm != self.pulse.default_bpm {
                self.clock.retime(self.now, p.default_bpm);
            }
            self.pulse = p;
        }
        if let Ok(n) = Numbers::from_content(c) {
            self.n = n;
        }
        if let Ok(m) = Moves::from_content(c) {
            self.hum.moves = m;
        }
        if let Ok(f) = Figure::from_content(c) {
            self.hum.figure = f;
        }
        self.harmony.renew(c);
        self.mix.renew(c);
        if let Ok(a) = Asks::from_content(c) {
            self.asks = a;
        }
        if let Ok(w) = crate::done::Words::from_content(c) {
            self.book = w;
        }
        self.combat.renew(c);
        self.garden
            .renew(c, &self.harmony.kinds, &self.combat.n.kinds);
        self.below
            .renew(c, &self.harmony.kinds, &self.combat.n.kinds);
        self.harmony.home = self.here().home;
        if let Ok(n) = spigot::Numbers::from_content(c) {
            self.spigot.n = n;
        }
        if let Ok(w) = Water::from_content(c) {
            self.water = w;
        }
        if let Ok(n) = drip::Numbers::from_content(c) {
            self.drip.n = n;
        }
        if let Ok(n) = swell::Numbers::from_content(c) {
            self.swell = n;
        }
        if let Ok(n) = crate::band::Numbers::from_content(c) {
            self.band = n;
        }
        if let Ok(ev) = Evening::from_content(c) {
            self.evening = ev;
        }
        if let Ok(cv) = Cave::from_content(c) {
            self.cave = cv;
        }
    }
}
