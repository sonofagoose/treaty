# Treaty's world, as data

Every number the game plays by, read strictly (a misspelt key is an error, never a sound or a
thing quietly left at nothing) and reloaded while the game runs. A value Morgan sets by hand on the
bench comes home as `hand.toml` (`./dev.sh pull`) and counts as held (`HELD.md`). Everything in
this folder is all rights reserved (`NOTICE`).

| file | what | read by |
|---|---|---|
| `body.toml` | Hum's moves: the run, the skid, the air, when each jump goes, the jumps by name (each a row: how high standing and at a run, its speed, way, fall, tap, look and note), the catch | `accord_world::body::Moves` |
| `figure.toml` | Hum's figure: his sizes (the solids, Drip's perch, his middle, his hands, his shadow), what he is made of for the light (a lantern of rings), and how his moves show (`[pose]`) | `accord_world::figure::Figure` |
| `garden.toml` | the Garden's things, and what each chord makes of Hum's body (its faces) | `accord_world::harmony::Harmony` |
| `kinds.toml` | the kinds of things, as data made of the shared reactions | `accord_world::harmony::Harmony` |
| `opening.toml` | the opening: Drip's captions (his words), the asks, the page, its times, Drip's theme, the eye (`[view]`) | `treaty_play::Numbers`; `[view]` is `accord_world::eye::View` |
| `spigot.toml` | the Garden's instrument: its handle, its pipe's ladder, its window | `treaty_play::spigot::Numbers` |
| `evening.toml` | the evening's end: the pool, the river, the island, the day's song, dusk and night | `treaty_play::Evening` |
| `cave.toml` | the second evening: the well, the cave's ground, its pools and pillars | `treaty_play::Cave` |
| `shell.toml` | the shell, the wheel alone (`--shell`) | `treaty/src/shell.rs` |
| `sound/palette.toml` | every sound: tuning, levels, instruments, voices, the chord, rooms, cues | `accord_sound::Palette` |
