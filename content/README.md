# Treaty's world, as data

Every number the game plays by, read strictly (a misspelt key is an error, never a sound or a
thing quietly left at nothing) and reloaded while the game runs. What belongs to one place is in
that place's folder (`places/<name>/`), and a row that a hand may set has a name, not a number, so
that its value stays with it when rows are added. A value Morgan sets by hand on the
bench comes home as `hand.toml` (`./dev.sh pull`) and counts as held (`HELD.md`). Everything in
this folder is all rights reserved (`NOTICE`).

| file | what | read by |
|---|---|---|
| `body.toml` | Hum's moves: the run, the skid, the air, when each jump goes, the jumps by name (each a row: how high standing and at a run, its speed, way, fall, tap, look and note), the catch | `accord_world::body::Moves` |
| `figure.toml` | Hum's figure: his sizes (the solids, Drip's perch, his middle, his hands, his shadow), what he is made of for the light (a lantern of rings), and how his moves show (`[pose]`) | `accord_world::figure::Figure` |
| `pulse.toml` | the beat: the default tempo (96), its bounds, and how near a beat counts as on it | `accord_world::pulse` |
| `chords.toml` | what each chord makes of Hum's body (its faces) | `accord_world::harmony::Harmony` |
| `fight.toml` | the fight: the dodge and the pocket, strikes and calm, the tether and the round-up, the blows | `accord_world::combat::Combat` |
| `kinds/things.toml` | the kinds of thing, as data made of the shared reactions, each a table by its name | `accord_world::harmony::Harmony` |
| `kinds/creatures.toml` | the kinds of creature, each a table by its name: its wind-up, the beats it lands on, how it moves and looks | `accord_world::combat::Combat` |
| `places/garden/place.toml` | the Garden's instrument, the spigot (where it stands, how near Hum comes to it, its pipe, the overtones it calls once every landmark's water is in), the pool its water runs to, and the well in the pool | `treaty_play::Place` |
| `places/garden/terrain.toml` | the Garden's height, each row by its name: its platforms (the High Terrace and the discs that rise on F), its gaps, the channels from each landmark, and the basin they run into (how long the water takes) | `accord_world::terrain::Terrain` |
| `places/garden/things.toml` | the Garden's things, each by its name | `accord_world::harmony::Harmony` |
| `places/garden/creatures.toml` | the Garden's creatures, each by its name: its kind, its chord, its landmark, its home | `accord_world::combat::Combat` |
| `opening.toml` | the opening: Drip's captions (his words), the asks, the page, its times (and how the bar of calls lets everyone through; `begin_in_garden`, for the bench), Drip's theme, the moves' sounds, the fight's sounds that are the play's (`[fight]`), the eye (`[view]`) | `treaty_play::Numbers`; `[view]` is `accord_world::eye::View` |
| `evening.toml` | the evening's end: the river, the island, the day's song, dusk and night | `treaty_play::Evening` |
| `cave.toml` | the second evening: dawn, the cave's ground, its pools and pillars | `treaty_play::Cave` |
| `shell.toml` | the shell, the wheel alone (`--shell`) | `treaty/src/shell.rs` |
| `sound/palette.toml` | every sound: tuning, levels, instruments, voices, the chord, rooms, cues | `accord_sound::Palette` |
