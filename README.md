# Treaty

An original musical game for two R36S-clone handhelds (Rockchip RK3326, 640×480), designed for this
exact hardware. The circle of fifths is the world and the main tool: you are Hum, you hum one note,
and the chord you put under it changes what you are and what the world does.

It is written in Rust on an engine of its own, Accord, with Morgan's Sonido as its voice. Morgan
decides what the game is; what his hands and ears have said yes to is in `HELD.md`.

## What's where

| path | what |
|---|---|
| `DESIGN.md` | the game, on one page |
| `HELD.md` | what Morgan's hands and ears said yes to; nothing in it changes unless he asks |
| `ROADMAP.md` | the order the game gets built in |
| `PROGRESS.md` | what the build does today ("Now"), and a short log |
| `CLAUDE.md` | the standing notes for a working session |
| `docs/engine.md` | the engine, Accord: how the code is laid out and kept |
| `accord/` | the engine's crates: `plat` (screen, buttons, sound thread), `draw` (lines of light), `sound` (voices on Sonido), `world` (the clock's parts, bodies, solids, the eye, the harmony) |
| `treaty/play/` | the game's rules and story (`treaty-play`): the play, Drip, the call and the hum, each place, the bot |
| `treaty/` | the game's program: the loops, the drawing, the voice, the songbook, the bench |
| `content/` | Treaty's world as data, read by the game and reloaded while it runs (`content/README.md`) |
| `dev.sh` | check, run headless, measure a sound, push to a handheld, pull its results |
| `tools/` | the ears (roughness of a sound), the handhelds' linker, the markdown wrapper |
| `results/` | what the black measured |
| `material/` | Morgan's own words, given to the project, verbatim |
| `docs/hardware-target.md` | measured hardware numbers to design against |
| `docs/other-platforms.md` | PC, other consoles and phones: what travels, what doesn't |
| `docs/walkthrough-probe-and-flash.md` | how both units were set up (2026-11-11/12) |
| `archive/` | history: the direction before 2026-12-07, the old road and log, the specification, the brainstorms (`archive/README.md`) |

Frozen, kept as they are:

| path | what |
|---|---|
| `game/` | Gameguy, the Zig game, frozen at the tag `zig-reference`, still on the black beside Treaty (`game/README.md`) |
| `probe/` | the hardware probe and its card tools (`probe/tools/`), used by the walkthrough above |
| `toys/` | small programs that each tested one idea on the handheld, among them Fable's wheel toy (`toys/wheel/`), which the fight grows from |
| `keep/` | a recorded take of the evening and a frame of the ground, kept for reference |

Not in git (see `.gitignore`): `.tools/` holds the cross-compiler, the Rockchip loader, the SSH key
for the handhelds, the firmware download, the golden image and the full backups of both units'
original systems.

## Licence

The code is free software under the GNU Affero General Public License, version 3 or any later
version (`LICENSE`). Treaty's world (its name, characters, story, words, design and data) is all
rights reserved (`NOTICE`). Copyright 2026 Morgan Espitia.
