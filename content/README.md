# Treaty's world, as data

Every number the game plays by, read strictly (a misspelt key is an error, never a sound or a
thing quietly left at nothing) and reloaded while the game runs. What belongs to one place is in
that place's folder (`places/<name>/`): every place has `place.toml` and `terrain.toml`, and
`things.toml` and `creatures.toml` if it has any; what the story puts in a place has its own file
there. A row that a hand may set has a name, not a number, so that its value stays with it when
rows are added. A value Morgan sets by hand on the bench comes home as `hand.toml` (`./dev.sh
pull`) and counts as held (`HELD.md`). Everything in this folder is all rights reserved (`NOTICE`).

| file | what | read by |
|---|---|---|
| `body.toml` | Hum's moves: the run, the skid, the air, when each jump goes, the jumps by name (each a row: how high standing and at a run, its speed, way, fall, tap, look and note), the catch | `accord_world::body::Moves` |
| `figure.toml` | Hum's figure: his sizes (the solids, Drip's perch, his middle, his hands, his shadow), what he is made of for the light (a lantern of rings), how his moves show (`[pose]`), and how his body breathes with his sound (`[breath]`) | `accord_world::figure::Figure` |
| `drip.toml` | Drip: when he sleeps, his tick (the one an octave over his other beats, the three and the two and four softer), how his body shows the beat, how everything blooms on his tick, and how long Hum goes without progress before Drip points the way to a landmark, with its note (`[point]`) | `treaty_play::drip::Numbers` |
| `asks.toml` | what Drip asks of the hands, by need: each ask a table by its name (its need, the control shown lit on the handheld beside him, flashing on his tick or glowing to be held, its words, how many times its thing is done before it goes for good) | `treaty_play::Asks` |
| `book.toml` | the songbook's words: one plain line naming each page, shown while the top face is held | `treaty_play::done::Words` |
| `swell.toml` | R2 held free in a place: the swell (a voice joining on each bar's one) and its landing when let go on Drip's tick (how full on the one, on a beat, on the half beat) | `treaty_play::swell::Numbers` |
| `band.toml` | what the band plays: how hard and how long each member sounds when the chord changes, on Drip's beats its kind lands on, as it comes home (`[welcome]`, a strum of the chord after its bloom), and when a hum lands | `treaty_play::band::Numbers` |
| `pulse.toml` | the beat: the default tempo (96), its bounds, how near a beat counts as on it, and the count-in (how many taps, how evenly) | `accord_world::pulse` |
| `chords.toml` | what each chord makes of Hum's body (its faces), the four ways home and what each does (`[ways]`), the whole wheel (`[wheel]`), and how an answer passes on to a thing's kin (`[kin]`: to how many, how near, how much weaker, how far each carries, when it stops) | `accord_world::harmony::Harmony` |
| `fight.toml` | the fight: the dodge and the pocket, strikes and calm, the tether and the round-up, the blows | `accord_world::combat::Combat` |
| `kinds/things.toml` | the kinds of thing, as data made of the shared reactions (a solid stalk that rings when brushed among them), each a table by its name, with how far a call reaches it (`reach`) and how its answer falls off with distance (`carry`) | `accord_world::harmony::Harmony` |
| `mix.toml` | the governor on answers: how many may sound at once, and how much roughness each may add against what rings | `accord_world::mix::Mix` |
| `kinds/creatures.toml` | the kinds of creature, each a table by its name: its wind-up, the beats it lands on, how much calm it takes (`calm_max`), how it moves and looks, how it attacks (`attack`: a lunge; a line on the ground through Hum, charged down `through` metres past him; or a ring that runs out from where it comes down, `ring_speed` and `ring_reach`, to be jumped), and once home its part of the band (`part`, a voice of `sound/band.toml`) and the tone of the chord it sings (`sings`) | `accord_world::combat::Combat` |
| `places/garden/place.toml` | the Garden: the room it rings in, its key, and its home | `treaty_play::Place` |
| `places/garden/spigot.toml` | the Garden's instrument, the spigot: where it stands, how near Hum comes to it, its pipe, the overtones it calls once every landmark's water is in | `treaty_play::spigot::Numbers` |
| `places/garden/water.toml` | the Garden's pool, where the water runs once the third is found, and the well in it | `treaty_play::Water` |
| `places/garden/terrain.toml` | the Garden's height, each row by its name: its gaps (`[void]`), its platforms (the High Terrace and the discs that rise on F; the chasm's runway and far side, each holding only on its own chord, `solid_on`; the hollow's island and bridge, holding only under, `under`; the chasm's span, `broken` until its landmark is won; all of a landmark's holding on every chord once it is won), the channels from each landmark, the basin they run into (how long the water takes), and each landmark's spring (`[landmark]`: where it stands, its chord, its group) | `accord_world::terrain::Terrain` |
| `places/garden/things.toml` | the Garden's things, each by its name | `accord_world::harmony::Harmony` |
| `places/garden/creatures.toml` | the Garden's creatures, each by its name: its kind, its chord, its landmark, its home | `accord_world::combat::Combat` |
| `places/garden-under/place.toml` | under the Garden: its room, the Garden's key, and its home, the relative minor | `treaty_play::Place` |
| `places/garden-under/terrain.toml` | under the Garden: its ground and its pillars, each by its name | `accord_world::terrain::Terrain` |
| `places/garden-under/pools.toml` | under the Garden: the ground's tones, and the still pools that keep the first evening | `treaty_play::Cave` |
| `opening.toml` | the opening: Drip's captions (his words), the page, its times (and how the bar of calls lets everyone through; `begin_in_garden`, for the bench), Drip's theme, the moves' sounds, the fight's sounds that are the play's (`[fight]`), how the land answers a call (`[call]`: a wild creature's cry, a spring dry or won), the eye (`[view]`, with the reveal as the Garden is first entered: how high it looks, how long it turns to the first landmark, passes each of the others, holds on the nearest and comes in) | `treaty_play::Numbers`; `[view]` is `accord_world::eye::View` |
| `evening.toml` | the evening's end: the river, the island, the day's song, dusk, night and dawn | `treaty_play::Evening` |
| `shell.toml` | the shell, the wheel alone (`--shell`) | `treaty/src/shell.rs` |
| `sound/palette.toml` | every sound: tuning, levels, instruments, voices, the chord, rooms (each with how much of the band it takes, `send_band`), cues | `accord_sound::Palette` |
| `sound/band.toml` | the band's voices: each part one of Sonido's twelve factory patches on a synth of its own, how loud, its register in octaves, how much goes to the room; what each patch measured on the black; under which note the speaker plays the band an octave up | `accord_sound::palette::BandShape` |
