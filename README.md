# Treaty

An original musical game for two R36S-clone handhelds (Rockchip RK3326, 640×480), designed for this
exact hardware. The circle of fifths is the world and the main tool: you are Hum, you hum one note,
and the chord you put under it changes what you are and what the world does.

It is being rebuilt in Rust on an engine of its own, Accord, with Morgan's Sonido as its voice
(`docs/engine.md`, "Accord"; `ROADMAP.md`, "Treaty on Accord"). The Zig game in `game/`, Gameguy,
is frozen and stays playable until Treaty is ahead in his hands. Morgan decides what the game is;
what his hands and ears have said yes to is in `HELD.md`.

Start here:

| file | what |
|---|---|
| `design/the-game.md` | what the game is: the world, the hands, the rules, a day, what grows, the story, what is tested and what is still a bet, and where every piece of the older design now stands |
| `design/the-depths.md` | part two: the third, what is underneath, what moves least, rhythm and the pocket, the great instruments, wonders, endless composition |
| `design/the-wormhole.md` | part three: what the teaching of Jaron Lopez adds; outside the key is a wormhole; melody is the main character |
| `design/the-pulse.md` | part four: time tuned as pitch is (a beat is a note slowed down), Drip, the Garden's spigot, the third's two faces, and what every land is |
| `design/in-one-page.md` | the whole game on one page, as a session starts with it |
| `HELD.md` | what Morgan's hands and ears said yes to; nothing in it changes unless he asks |
| `ROADMAP.md` | the order the game gets built in: nine legs from the build as it stands to the whole game, and where every part of the design is built |
| `docs/engine.md` | the engine: an audit of what is built (why things are see-through and can be walked through, how the world reacts), what the field of data sonification adds, and the shape the engine takes |
| `PROGRESS.md` | what the build does today, what is on the handhelds, which steps of the road are in |
| `CLAUDE.md` | the standing notes for a working session: which source wins, the hardware, the commands, the rules |
| `accord/`, `treaty/`, `content/` | Accord, the engine; `treaty`, the game's program; and Treaty's world as data |
| `game/` | Gameguy, the Zig game, frozen at the tag `zig-reference` (see `game/README.md`) |
| `docs/hardware-target.md` | measured hardware numbers to design against |
| `docs/fable-handoff.md` | the platform, how to build for it, the laptop ↔ handheld deploy loop |
| `docs/other-platforms.md` | PC, other consoles and phones: what travels, what doesn't |
| `material/` | Morgan's own writing given to the project as material, verbatim |
| `SCRATCH.md` | a brainstorm with Morgan's answers written inline |
| `design/` (the rest) | earlier brainstorms, kept as history and for their detail. Each says at its top what of it the direction keeps |
| `SPEC.md`, `spec/`, `DECISIONS.md` | the specification of 2026-11-19 and its annexes and decisions, retired as a frame on 2026-11-25 and kept as history. Each says at its top what of it the direction keeps |
| `r36s-game-brainstorm.md` | the first brainstorm: Morgan's favourite games, his poem (Appendix A), noodles and wasatch, the hardware investigation |
| `docs/walkthrough-probe-and-flash.md` | how both units were set up (2026-11-11/12) |
| `probe/` | the hardware probe (a measuring instrument; `probe/results/` has every run) |
| `probe/tools/` | `r36s.sh` (talk to the handhelds over USB), `flash-emmc-usb.sh` (reflash), `set-dtb.sh` (change a unit's device tree with automatic undo), card tools |
| `toys/` | small programs that each tested one idea on the handheld. They are not the game |

Not in git (see `.gitignore`): `.tools/` holds the cross-compiler, the Rockchip loader, the SSH key
for the handhelds, the firmware download, the golden image and the full backups of both units'
original systems.

## Licence

The code is free software under the GNU Affero General Public License, version 3 or any later
version (`LICENSE`). Treaty's world (its name, characters, story, words, design and data) is all
rights reserved (`NOTICE`). Copyright 2026 Morgan Espitia.
