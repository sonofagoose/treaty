//! How a play is made from content, and renewed from it while the game runs, keeping its state:
//! every part read, or the first that does not read named (`docs/engine.md`, rule 3).

use super::*;

impl Play {
    /// The play from content, its first sample `now`: every part read, or the first that does not
    /// read named.
    pub fn from_content(c: &Content, now: u64) -> Result<Play, String> {
        let n = Numbers::from_content(c).map_err(|e| format!("the opening: {e}"))?;
        let moves = Moves::from_content(c).map_err(|e| format!("Hum's moves: {e}"))?;
        let figure = Figure::from_content(c).map_err(|e| format!("Hum's figure: {e}"))?;
        let harmony = Harmony::from_content(c).map_err(|e| format!("the Garden: {e}"))?;
        let spigot =
            Spigot::new(spigot::Numbers::from_content(c).map_err(|e| format!("the spigot: {e}"))?);
        let evening = Evening::from_content(c).map_err(|e| format!("the evening: {e}"))?;
        let cave = Cave::from_content(c).map_err(|e| format!("the cave: {e}"))?;
        let terrain = Terrain::from_content(c).map_err(|e| format!("the terrain: {e}"))?;
        let combat = Combat::from_content(c).map_err(|e| format!("the fight: {e}"))?;
        let pulse = PulseNumbers::from_content(c).map_err(|e| format!("the beat: {e}"))?;
        let day = Note::C;
        let late = n.time.begin_in_garden;
        let mut play = Play {
            n,
            moves,
            moved: Vec::new(),
            figure,
            poser: Poser::default(),
            pose: Pose::default(),
            steer: Steer::default(),
            body: Body::default(),
            phase: Phase::Dark,
            since: now,
            clock: Clock::new(pulse.default_bpm, now),
            pulse,
            now,
            drops: Vec::new(),
            next_drop: 0,
            next_theme: 0,
            stand: 0.0,
            count: 0,
            last_beat: None,
            hum_since: 0,
            hum_bar_from: None,
            drip_singing: false,
            joined_at: 0,
            said_inside: false,
            close_from: [0.0; 2],
            humming: false,
            caption: None,
            prompt: None,
            rings: Vec::new(),
            follow: Follow::default(),
            drip_awake: false,
            drip_next: 0,
            drip_ticked: 0,
            drip_fall: None,
            day,
            harmony,
            spigot,
            evening,
            dusk_since: None,
            cave,
            yesterday: Yesterday::default(),
            cave_since: 0,
            second: false,
            done: Done::default(),
            touching: false,
            descend_from: [0.0; 2],
            wheel_since: None,
            pointing: None,
            day_chords: Vec::new(),
            river_from: [0.0, 0.0],
            song_from: 0,
            terrain,
            combat,
            feel: TimeFeel::still(),
            hit_at: 0,
            dodged: None,
            struck: None,
            drip_wobble: false,
            told: Vec::new(),
            begun_late: false,
        };
        if late {
            play.begin_in_garden(now);
        }
        Ok(play)
    }

    /// The play as the opening leaves it, without the opening: the page stood, Hum before the
    /// spigot and facing it, Drip come down to his head, home under him. For trying a thing on the
    /// bench without the opening each time (`begin_in_garden` in `opening.toml`).
    fn begin_in_garden(&mut self, now: u64) {
        let m = self.mouth();
        self.body.x = m[0];
        self.body.z = m[2] + self.n.page.before_drip;
        self.body.face = 0.0;
        self.stand = 1.0;
        self.done.walked = true;
        self.done.sung_in = true;
        self.said_inside = true;
        self.drip_fall = Some(now);
        self.phase = Phase::Garden;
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
            self.moves = m;
        }
        if let Ok(f) = Figure::from_content(c) {
            self.figure = f;
        }
        self.harmony.renew(c);
        if let Ok(sn) = spigot::Numbers::from_content(c) {
            self.spigot.n = sn;
        }
        if let Ok(ev) = Evening::from_content(c) {
            self.evening = ev;
        }
        if let Ok(cv) = Cave::from_content(c) {
            self.cave = cv;
        }
        self.terrain.renew(c);
        self.combat.renew(c);
    }
}
