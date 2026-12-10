# Treaty

An original musical game for two R36S-clone handhelds, on an engine of its own, Accord, with
Morgan's Sonido as its voice. What the game is: `DESIGN.md`. What his hands and ears said yes to:
`HELD.md`. The order it gets built in: `ROADMAP.md`. The engine, and how the code is kept:
`docs/engine.md`. What the build does today: `PROGRESS.md`. The consoles: `../handy/`. The sound:
`../sonido/`, Sonido on `main`. The older direction and notes are history,
in `archive/`.

A session starts already holding the game: `.claude/settings.json` runs `.claude/ground.sh` when a
session starts and after a conversation is compacted, and it prints `DESIGN.md`. When the game
changes, change it too.

## How we work (Morgan, 2026-12-06)

> "the current state of pretty much everything in the game feels to me like a playground, not a
> definite yes or invariant... I'd like to ... position the project development protocols so for a
> more rapid development/iteration cycle... all these 'byte for byte' matches and determinism
> checks are blowing my token budget and wasting time... if I say something feels good then just
> don't change that code without being asked to... no need to create a whole overkill testing
> system"

- **The game is a playground.** Nothing in it is an invariant. The direction says what it is, and
  the build tries it.
- **What he said feels good is not changed unless he asks.** It is listed in `HELD.md`, with his
  words and where it lives. When he says a thing feels good, add it there the same day. A value he
  sets by hand on the bench counts too. Sessions forget, and that list is how his word outlasts
  them.
- **A change is checked by:**
  - building it;
  - a headless run with scripted hands that does not panic, and a look at its frame dumps;
  - on the black, the frame time in its log.

  Then his hands and ears.
- **Unit tests only where a mistake would be silent:** tables of music theory, and Sonido's own
  tests in what we change there. Nothing is compared byte for byte, across machines or builds.
- **Measure when it is in doubt.** A frame with less than 15% to spare on the black is tried on the
  purple too, which runs about 15% slower under long load.
- **Few records.** A step updates `PROGRESS.md`'s "Now" in a few lines. The direction and the road
  change when the design does.

## The direction

On 2026-11-26 Morgan said of the first three documents: "this is absolutely 100% the direction". On
2026-12-05 he said: "whatever is best for the game and player, holistically... and I mean that, I
grant you creative and architectural decision making - be ambitious." Part four was written under
that grant. On 2026-12-06: "BE AMBITIOUS AND HAVE FUN".

- **The four parts are history from 2026-12-07** (`archive/design/`). The game now is `DESIGN.md`,
  which wins wherever they differ. Read them for their detail.
- **The creative and architectural calls are Claude's to make,** by that grant. Make them, say why,
  mark them as Claude's where they land, and keep them his to change. Do not hand him a list of
  questions in place of a decision.
- **Morgan decides what the game is.** His word in a session outranks every file, including one
  Claude wrote under the grant.
- **The game's name is his: Treaty** (2026-12-06).
- **His own layer is never decided for him:**
  - who the vine is, and who sat on the pool's edge and in the chair;
  - who first sings the third with Hum;
  - the odd and even passage;
  - every word Drip says.

  JJ's idea, a secret in each place, is JJ's.
- **The opening is his, and it was nearly lost.** He told it to another model on 2026-11-27, and no
  file here held it until 2026-12-05. His words are in `material/the-opening.md`, and the direction
  follows them beat by beat in `archive/design/the-pulse.md`, "The opening, as Morgan told it".
  Never retell it from memory or shorter than he did: read the file.
- `archive/design/the-game.md`, "What the older notes had, and where each stands", gives the status
  of every piece of the design before it: kept, changed, dropped, or open.

## Which source wins

1. Morgan, in the session.
2. `HELD.md`, and `DESIGN.md`.
3. Measured facts: `docs/hardware-target.md`, the units' logs, and
   `../handy/library/hardware-facts.md`.
4. Morgan's own words, as material: `material/`, his answers inline in `archive/SCRATCH.md`, the
   poem (Appendix A of `archive/r36s-game-brainstorm.md`).
5. History:
   - everything in `archive/`, listed in `archive/README.md`;
   - the Zig game in `game/`, Gameguy, frozen at the tag `zig-reference`. Read it for the numbers
     his hands liked, and never cite it as a decision.

## The build

- **Treaty is a redesign on Accord, not a copy of Gameguy.** What is in `HELD.md` is carried across
  by reading its numbers in the Zig. The rest is built to `docs/engine.md`.
- **Gameguy stays playable** on the black, frozen, beside Treaty, until Treaty is ahead in his
  hands.
  No new work goes into it.
- **Each step goes in alone and reaches the black playable.** What his hands and ears say can change
  anything after it.
- **The whole world small before any of it large** (the road's rule 11, his). The systems are never
  built small; ground and count start small.
- **Before saying what the game does, run it and read the path in the code.** `PROGRESS.md` is not
  evidence that a thing can be reached by playing.

## The hardware, measured (`docs/hardware-target.md`)

- RK3326: four Cortex-A35 cores, 918 MiB of memory, 640×480, one mono speaker.
- The screen starts at 58.5 Hz, and the game switches it to a mode near 60, because the world steps
  60 times a second. On the black's system that mode is 59.73 Hz. A run's log says what the screen
  really did ("a frame shown every ... ms"): read it before trusting any feel.
- Three cores for the game; the fourth takes the storage interrupts.
- Two units: the black (134, Morgan's) and the purple (164, JJ's). Both are development units. The
  black is on the cable day to day.
- Never switch a port's 5 V on with a computer on that port.

## Commands

```
./dev.sh check                    # formatted, no lint warnings, every test passes
./dev.sh bot                      # both evenings headless with the bot: log, frames, WAV, ears
./dev.sh ears FILE.wav            # roughness of a sound (48 kHz input)
./dev.sh take                     # his newest take from the black, played back headless here
./dev.sh read [TAKE]              # what a take holds, in a few lines
./dev.sh push                     # cross-build and send Treaty with content/ to the black (UNIT=134)
./dev.sh live | pull              # send content/ to the running game | bring home his bench values
game/build.sh push                # Gameguy, the frozen Zig game, onto the black
../handy/tools/cradle-host list
../handy/tools/cradle-host ssh 134 'COMMAND'
../handy/tools/cradle-host pull 134 /roms/ports/treaty/results/ results/
python3 tools/wrapmd.py FILE FILE    # wrap a document to 100 columns
```

- The workspace needs `../sonido` beside it.
- Zig is at `.tools/zig/zig`. It is also the linker for the handhelds' Rust
  (`tools/zig-cc-aarch64.sh`, named in `.cargo/config.toml`). `.tools/` is never committed: it
  holds the handhelds' key and images.

## Rules that are easy to break

- **Solid things hide and stop.** Morgan, 2026-11-26: "objects in the world shouldn't be
  see-through/clippy right?" A thing is a strand of light or a solid. A solid hides what is behind
  it and is never passed through, by Hum or by the eye.
- **One way of reacting.** Morgan, the same day: the way the world's parts react must be
  "canon/shared/modular" and "established and solid". A kind of thing is data made from the shared
  reactions. No kind gets code of its own, and a thing answers the chord under it now, never a
  timer.
- **Never start a game with a window by accident.** Every run from a session on the laptop takes
  `SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy` and `--headless`. Gameguy's `--help` starts the
  game.
- **Never call a thing done, written, checked or played that isn't.** Say what was run and what was
  only read.
- **Nothing rests on rumble, a microphone, or two unlinked speakers.** There is no motor.
- **Thumbs.** Nothing may need the right stick and a face button at once. Before calling a control
  done, name the digit that performs each of any two things done together.
- **It must sound good.** Consonant by default; roughness brief and going somewhere. Claude can't
  hear: the ears tool is at hand, and his ears decide.
- **Every cue has a sound and a light.**
- **Music theory must be right,** with ratios or cents shown when it matters, and stated at exactly
  the size it is true. A table of theory in the code gets a test that checks every case.
- **Never estimate how long work will take, and never trim scope to save effort.** The game stays as
  big as ever. What is lean is the machinery round it.
- **Don't stop while work is still owed.** Ordinary obstacles are yours to work through.
- **Needs his word first, each time:** switching a port's 5 V on; anything that would erase a card
  or a unit's storage. A general go-ahead is not that word.

## Working

- **Steps and commits:**
  - one step at a time;
  - commit and push each finished step, with a plain message and no attribution lines;
  - keep `PROGRESS.md`'s "Now" true, in a few lines.
- Every few tool calls, one line on where things stand.
- **Documents** are in plain words, wrapped at 100 columns. A number is either measured, with its
  source, or marked as an estimate.
- **A decision of Claude's** is marked as Claude's where it lands, and Morgan's words are quoted
  where they land.
- **The licence:** the code is AGPL-3.0-or-later, and Treaty's world is all rights reserved
  (`NOTICE`). The repository is public.
- **Sonido** lives in `../sonido`, on `main`. The synth, `../sonido-r36s`, is his: change it only
  on his word.
- **Agents:**
  - at most 10 at once (his rule);
  - implementers on Opus, each owning its own part;
  - only the session that orchestrates commits or touches a handheld.
