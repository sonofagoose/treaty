# Progress

Where the build stands, so a new session can pick it up. "Now" is kept true in a few lines; the log
under it is short and newest first. The log before 2026-12-07 is in `archive/PROGRESS.md`.

## Now (2026-12-10)

**Step 1 of the road, the gate, is on the black** (`3313630`), for his hands. The road is
`ROADMAP.md`, "The road from 2026-12-09".

- **The audit of 2026-12-09** read the build against `DESIGN.md`, `HELD.md`, Gameguy and his one
  take. Nothing was broken on disk. His take (2026-12-08, `c803107`) showed 84 s in the Garden
  before his first chord change, no press of A in the fight, no pocket, and four minutes lost after
  Landmark 1. Three of his rules were broken, rhythm lived only in fights, and two rows of
  `HELD.md` were not in the build. `HELD.md` now says where each row lives in Treaty.
- **The band keeps no time of its own.** A creature home sounds once when the chord changes, and
  on the bar's one only while Drip ticks (it played every bar's one while he slept).
- **The opening's bar of calls lets everyone through.** Asked for two bars, the beat's window
  widens, to half a beat by six; from then any four calls earn the hum, and Drip's ripples grow
  plainer with the help. A test holds it: half a beat off every beat is through by eight bars.
- **A dodge sounds** (the chord's root an octave up, breathed) **and so does a knock-down** (the
  fifth, then the root, low).
- **`begin_in_garden`** on the bench starts a play with the page already stood.
- **`./dev.sh read`** says what a take holds in a few lines: the opening's beats, the first chord,
  each fight and the presses in it, what was won, every long stretch with nothing happening.
  `./dev.sh take` brings the session's log home with the take and runs it.
- **Sonido** is on `main` (`d02504e`, 2026-12-08) and Treaty builds against it, for the handheld
  too.
- **Measured** (the bot through both evenings). Here, headless: 4.2% rough, the longest rough
  stretch 0.60 s, peak 0.486. On the black: a frame every 16.74 ms; at most 2.26 ms of work a frame
  on average, 3.67 ms at most after the first second; the slowest sound buffer 804 µs of 2,667
  (`results/step1-black-2026-12-10.txt`).
- **Still his, at the gate, from slice B2:** the lit spigot's ending, which he has not played; a
  dodge on A inside a fight, on Drip's tick; the camera, the legs, the terrace at 12 m.
- **Step 2, the structure, is under way here** (the black still holds step 1; nothing in step 2 so
  far changes what is played). The plan's order is in
  `~/.claude/plans/all-right-i-plan-sharded-papert-of-8c552447-97e3-4022-a7e2-80bd407dc601.md`,
  "Step 2".
  - Done, each a pure move: the play in parts (`Hum`, `Singing`, `Drip`, `Chords`, `Fight`, the
    opening's `Scene`, `Dusk`, `Under`); `Act` in place of the flat list of phases; the drawing asks
    the play (`shows.rs`); the Garden as a folder of named rows (`content/places/garden/`), read as
    a `Place`.
  - Done too: the key and home from the place (`accord_world::Home`), and every chord in a place's
    files written from its key, so a layout can stand in any key.
  - Left: rooms by name, and the palette's "drip" as a second voice; the fight's numbers and a
    place's creatures apart; then the one change he can feel, the cave as a place like any other
    with the well as the door both ways; then the map in `docs/engine.md`.
  - How a pure move is looked at: the bot's log, WAV and frames before and after
    (`./dev.sh bot`, `target/bot/`) are the same bytes.
- **Next:** the rest of step 2, then step 3, rhythm everywhere.

## Log

- **2026-12-10.** Step 1, the gate: the band, the bar of calls, the dodge's sound, the take
  reader, `HELD.md` with Treaty's column, the road from 2026-12-09. On the black.
- **2026-12-08.** After his first take: the spigot lights once every landmark's water is in the
  basin, Drip points to it, R3 turns to it; takes keep the sticks exactly; the band no longer plays
  missed bars at once. On the black (`e0ef521`): a frame every 16.74 ms, at most 2.34 ms of work a
  frame on average, the slowest sound buffer 865 µs (`results/b2-black-spigot-2026-12-08.txt`).
  Sonido consolidated onto `main` and Treaty pointed at it (`a4c17ae`).
- **2026-12-07.** Slice B2: TotK's camera and hands, Sunshine's legs, the figure, takes. On the
  black.
- **2026-12-07.** Slice B: terrain, Hum's body in the air, the fight's core, the pocket's warmth,
  Landmark 1, the bot through it. On the black.
- **2026-12-07.** Slice A: the records (`DESIGN.md`, `archive/`), the purge, the restructure, the
  clock at 96, Drip the only metronome, 12-TET. On the black.
- **2026-12-06.** A3 on the black: the first evening and the second (`archive/PROGRESS.md`).
