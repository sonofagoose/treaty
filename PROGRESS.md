# Progress

Where the build stands, so a new session can pick it up. "Now" is kept true in a few lines; the log
under it is short and newest first. The log before 2026-12-07 is in `archive/PROGRESS.md`.

## Now (2026-12-07)

**Slice B is on the black, waiting for his hands at the gate** (`ROADMAP.md`): Landmark 1, the High
Terrace, and the fight's core, in front of the evening as it was.

- **The ground has height** (`content/terrain.toml`): up and to the left of the spigot, three discs
  step to an 8 m terrace; on F (L1) two of them rise as lifts, and jumps float. Hum stands on what
  holds him, a jump forgives a tenth of a second off an edge or before a landing, and a fall into
  a gap lifts him back (no gap in the Garden yet).
- **The fight** (`content/combat.toml`): a nipper in F on the terrace winds up in sight and lands
  only on 2 or 4. Drip wakes, takes its colour, points at it and counts it in in its chord; an arc
  opens at Hum's feet on its last beat. A dodge (A pressed; A held still sprints) that meets the
  landing opens the pocket: four beats at 96, the world at 0.4, the sound warm and muffled with the
  strikes bright on top. The left face strikes the chord's arpeggio, twice as calming in the
  creature's own chord. Calm, it listens; R2 held tethers it; home on C it blooms into a light
  about Hum, the channel runs to the basin, and its voice joins on the one. Three blows knock Hum
  down; nothing healed is lost.
- **Measured:** the bot wins the landmark and plays both evenings. On the black, through the
  fight and the pocket, a frame every 16.74 ms, 1.75 ms of work on average, the slowest sound
  buffer 922 µs of 2,667 (`results/b-black-landmark-one-2026-12-07.txt`). On the laptop the ears
  call 4.8% of it rough: the landing in the pocket (0.60 s), the warm G (0.51 s), the song's A
  against C (0.51 s).
- **Fixed after Gemini's audit:** a dodge counts from just before a landing to 0.1 s after it,
  and only near its mark; Hum's shadow ring lies on the terrace or the disc under him; the
  creatures' rings read from any side; a calm creature drifts toward Hum; a strike flashes the
  chord's colour; Drip's tick wobbles the beat after a blow. On the black again: a frame every
  16.74 ms, at most 2.07 ms of work on average, the slowest sound buffer 958 µs
  (`results/b-black-fixes-2026-12-07.txt`).
- **The grace goes with the tempo** (0.6 of the beat's window: 0.105 s at 96), and the code keeps
  Gemini's laws of no redundancy (`docs/engine.md`, rules 9 to 13), with `./dev.sh check` failing
  on a file past 500 lines or a branch on a name. On the black: at most 2.23 ms of work a frame on
  average, the slowest sound buffer 973 µs (`results/b-black-grace-2026-12-07.txt`).
- **His, at the gate:** the dodge on A beside the sprint (the top face is one line away in
  `combat.toml`); F's lift; the pocket; and the hum on the beat (then `HELD.md`).
- **Next:** slice C, the whole first Garden, once he has played it.

## Log

- **2026-12-07.** Slice B: terrain, Hum's body in the air, the fight's core, the pocket's warmth,
  Landmark 1, the bot through it. On the black.
- **2026-12-07.** Slice A: the records (`DESIGN.md`, `archive/`), the purge, the restructure, the
  clock at 96, Drip the only metronome, 12-TET. On the black.
- **2026-12-06.** A3 on the black: the first evening and the second (`archive/PROGRESS.md`).
