# Accord, and how the code is kept

Treaty runs on an engine of its own, Accord, with Morgan's Sonido as its voice. This page is the map
of the code and the rules that keep it in shape. What the game is: `DESIGN.md`. The engine's design
history (the audit of 2026-11-26, what the art of sonifying data adds, "The shape", the move to
Rust) is `archive/engine.md`. Not chosen: Bevy (2026-12-06: it opens its window through winit,
which needs X11 or Wayland, and the black's system has neither).

## What holds

1. **One clock: the sound card's count of samples.** The world steps every 800 samples, 60 times
   a second, and every sound it asks for is stamped with the sample it sounds on. The world waits,
   its own time standing still, while the songbook or the bench lies over it.
2. **Pitch is exact until it sounds.** A note is a ratio of powers of 2, 3, 5 and 7
   (`sonido-theory`). Hertz is made in one place, the sound engine's `Voice::hz`.
3. **One event, two senses.** What sounds is also drawn, and the light follows each source's level
   as the sound thread last left it (`accord_sound::Levels`, read by `treaty_play::Source`).
4. **A thing is a note with a body.** A kind is data made of the shared reactions, and no kind has
   code of its own; a thing answers the chord under Hum now, never a timer. Solid things hide what
   is behind them and stop Hum and the eye.
5. **Live data.** Every number is in `content/`, read strictly, reloaded while the game runs, and
   kept as held when Morgan sets it by hand on the bench.
6. **The sound thread never asks for memory, never frees and never waits.** Messages and palettes
   cross in wait-free rings; what it lets go of is handed back to be dropped
   (`accord/sound/tests/no_alloc.rs` checks it).

## The map

```
accord/                the engine: systems and data; it knows nothing of Treaty's story
  plat/   lib.rs (Plat: the screen, the frame clock), buttons.rs, audio.rs (the sound thread's
          callback), window.rs, presses.rs (R1 and R2 from the kernel), keys.rs, jack.rs, sdl.rs
  draw/   lib.rs (Draw: lines of light, the afterglow, the frame; the colours, BONE and TEAL among
          them), space.rs (the camera, drawing in 3D, Round: every ring and arc of light), solid.rs
          (black solids), shaders.rs, font.rs, hud.rs (the wheel, the handheld)
  sound/  engine/ (mod.rs: Control and Voice; voices.rs; play.rs: what each message plays; mix.rs;
          warmth.rs; band.rs: the band, four of Sonido's own synths, `MultiSynth`, each on a
          factory patch, rendered a block at a call and not at all while silent), palette/
          (mod.rs: Palette, its rooms by name; file.rs: the file's form; shape.rs; build.rs;
          band.rs: the band's parts), message.rs (a band note is a `BandNote`), partials.rs,
          struck.rs, examples/band_cost.rs (what each patch costs, run on the black)
  world/  lib.rs (RATE, STEP, ease), content.rs (strict TOML, the bench's numbers, true and false
          too; rows: a table of named rows), event.rs, home.rs (Home: a place's key and the chord it
          comes home to; a chord written from the key), body/ (Hum's body after Super Mario
          Sunshine: mod.rs the body, its Act and Moved, the stick's way in the world; run.rs the run
          and skid; jump.rs the jumps as rows of data, picked by what the body does, and the air;
          fall.rs the exact fall, the tap, the wall slide, the ledge caught; reach.rs how high each
          jump goes; tests/), steer.rs (the stick's frame, held while it holds its way), figure.rs
          (Hum's sizes and what he is made of for the light; Pose and Poser, the moves shown),
          solid.rs (upright rounds: against, sight), eye/ (the eye as Tears of the Kingdom's and
          Gameguy's: mod.rs the follow, hand.rs the right stick, dial.rs the dial, tests.rs),
          harmony.rs (Harmony: the chord under Hum and what each chord makes of his body, heard
          from a home; Things: a place's things and the one way they answer the chord; Call; the
          arpeggio), pulse.rs (the beat, its window, the time feel), terrain/ (a place's ground:
          platforms, some holding only on one chord or under, some broken until their landmark
          is won, and all of a won landmark's holding on every chord; gaps, channels, the basin;
          edges.rs the ledges), combat/ (the fight: numbers, creatures and their kinds and how
          each attacks, pack.rs a place's creatures, motion, clash, ring.rs the rings that run out
          along the ground, wave.rs the strike's wave, round-up; the band, the creatures brought
          home, which travel with Hum)
treaty/                the game
  play/   crate treaty-play: the rules and the story. It depends on accord-world and
          sonido-theory only, so the compiler keeps drawing, sound and the platform out of it.
          lib.rs (Play, its parts and its step; Act: in a scene, or free in a place), setup.rs (from
          content, renewed), numbers.rs (the story's numbers: the opening, the evening, the
          Garden's water, the still pools under it), place.rs (Place: a place's room, home, ground,
          things and creatures), hum.rs (Hum: his body among the solids), view.rs (the eye on him),
          singing.rs (Singing: the call and the hum), drip.rs (Drip, the only metronome), chords.rs
          (Chords: the day's note, the wheel, the chords played), ways.rs (the four ways home, and
          what each does), swell.rs (R2 held: the swell and its landing), count.rs (R2 tapped: the
          count-in), call.rs (the call
          sounding the land), mix.rs (the governor heard in the play), asks.rs (what Drip asks of
          the hands, by need), way.rs (the way on, as Drip points it), reveal.rs (the reveal as the
          Garden is first entered), fight/ (Fight: Hum's side of the fight, and what it sounds
          like), band.rs (the band: what each creature home plays, and when, in Drip's time),
          opening.rs (Opening, Scene),
          garden.rs (a step free in a place; the Garden's beats), evening.rs (Ending, Dusk),
          cave.rs (Under: the second evening, the well), spigot.rs (the Garden's instrument),
          moves.rs (the moves sounded), shows.rs (what the play says of itself to the drawing),
          done.rs (what Hum has done, the songbook's pages), save.rs (the story kept at its turns,
          and put back), hands.rs, sound.rs (Sound, Source),
          bot/ (the scripted player: mod.rs by act, way.rs the beat and the way, fight.rs,
          landmark.rs how it wins each landmark), landmarks.rs (the tests that each landmark needs
          what it is built to need), testing.rs (what the tests start from)
  src/    crate treaty: the program. main.rs, app.rs (the Game a frame works on), run.rs (the live
          and headless loops), files.rs, input.rs, script.rs (hands as lines, scripted or taken),
          record.rs (a take of his hands on the handheld), keep.rs (the save on the card: read at
          the start, written on a thread of its own, set aside from the dark), voice.rs (the
          play's sounds as Sonido's messages), draw/ (the scene, Hum's figure, the Garden, the
          cave, the words, the songbook's leaves and pages), book.rs, bench.rs, shell.rs
tools/    ears/ (roughness, loudness and balance of a sound), read_take.py (what a take holds),
          zig-cc-aarch64.sh (the handhelds' linker), wrapmd.py
content/  every number (content/README.md); a place is a folder, places/<name>/
results/  what the black measured
```

## One frame, in order

1. `run.rs` reads the buttons; on the handheld R1 and R2 come from the kernel on the sound thread,
   which starts the call and the hum at the press and stamps it with its sample.
2. `app.rs` takes the frame: the bench or the songbook if one is open, else the steps due.
3. Each step: `input.rs` has made the `Hands`; `Play::step` runs the play's parts in one order
   (the hands, Hum's body, the place, the eye, the drops and Drip's theme, the scene's beats) and
   returns the `Sound`s it asks for.
4. `voice.rs` turns each `Sound` into Sonido's messages; `Control` sends them to the sound thread.
5. `draw::scene` draws the play as it is, from `&Play`; the words and the asks go over it.

## How the code is kept

1. Nothing in `accord/` names Drip, Hum's story, a phase, a place, a landmark, a land or a page.
   Story lives in `treaty/play/`.
2. `treaty-play` never draws, sounds or reads the platform. It takes `Hands` and returns `Sound`s;
   the program draws from `&Play` and voices the sounds. The crate's dependencies enforce this.
3. Every part is built by `from_content(&Content) -> Result<Self, String>`, renewed by
   `renew(&Content)` on a live reload keeping its state, and stepped by `step(...)`, which returns
   what it asks for. Parts never hold references to each other: `Play::step` orders them and
   passes each what it needs. `Play::from_content` and `Play::renew` are the only setup and reload,
   so a new part is one line in each. In the play each part owns its state (`Hum`, `Singing`,
   `Drip`, `Chords`, `Fight`, `Scene`, `Dusk`, `Under`, each `Place`); many of its rules are still
   methods on `Play`, and each moves into its part as the road rewrites it (Claude's call,
   2026-12-10).
4. No `#[allow(clippy::too_many_arguments)]`: values that travel together become a struct (`Motion`,
   `Blow`, `Fall`, `Lights`).
5. Every number is in `content/`, read by a strict struct (`deny_unknown_fields`), and each file has
   a line in `content/README.md`. Sound sources come from `treaty_play::Source`; the rate is
   `accord_world::RATE`, once.
6. No file passes 500 lines. When one would, it is split by concern the same day. `./dev.sh check`
   fails on one that does.
7. `./dev.sh check` (rustfmt at 100 columns, clippy with warnings as errors, every test, the length
   of every file, no branching on a name) is clean at every commit. Nothing sits unused waiting for
   a later slice: a field or a call arrives with the first thing that reads it.
8. Tests where a mistake would be silent: the clock's arithmetic, terrain, the conductor's slots,
   tap tempo, music theory's tables; a playthrough of `Play`; and the headless bot run as the
   end-to-end look. Nothing is compared byte for byte as a kept check (Morgan, 2026-12-06). A pure
   move is looked at once against the build before it: the same log, the same WAV, the same frames.
9. **The rule of two.** The second time a helper would be written (a chord's colour, an ease, a
   round of light, the stick's way in the world), it is made once in the lowest place that owns it
   and called everywhere: Sonido for music theory (a cell's name, index, root and distance round
   the wheel), `accord-world` for the world's (`ease`, `body::stick_to_world`), `accord-draw` for
   the light's (`Round`), `treaty/src/draw/mod.rs` for the program's (`chord_colour`). Never copied.
10. **One concept, one owner.** A type that several systems use (a platform's shape, the time
    feel, a creature's kind) carries all of its own geometry, data and questions, so that a new
    variant (a box, a fourth kind of creature) works everywhere at once.
11. **Data over names.** No code branches on a name ("nipper", "aster"). What differs between kinds
    (size, points, wind-up, the beats they land on, slews) is a field in content, and new kinds are
    authored, not coded. `./dev.sh check` fails on `name.as_str()` or `name == "`.
12. **Name the primitives first.** Before any file changes, a slice, or a change of size, names in a
    few lines the primitives it reuses and the reusable ones it adds; and asks of each feature
    whether it can be data on an existing primitive (terrain, a kind, the time feel) rather than a
    special case.
13. **A short audit at each gate.** At each slice's gate its code is read once against these rules,
    and what is found is fixed before his hands and before the next slice.
14. **A place is a folder, and everything in it is written from its key.** `places/<name>/` has
    `place.toml` (its room by name, its key, its home), `terrain.toml`, and `things.toml` and
    `creatures.toml` if it has any; what the story puts in a place has its own file there. A chord
    a place names (a lift's, a creature's) is written as fifths from its key and a ring
    (`accord_world::Home::written`), so a layout can stand in any key; no key or home chord is
    written in the code. A row that a hand may set has a name, not a number (`[platform.terrace]`),
    so that a value set by hand stays with its row when rows are added.

## Checking a change

```
./dev.sh check                    # formatted, no warnings, every test
./dev.sh bot                      # both evenings headless: log, frames, WAV, roughness
./dev.sh ears FILE.wav            # roughness of a sound
./dev.sh push                     # onto the black (check first that the synth is not running)
./dev.sh take                     # his newest take from the black, played back with its frames
./dev.sh read                     # what a take holds, in a few lines: read it before his summary
../handy/tools/cradle-host run 134 /opt/cradle/apps/Treaty.sh --bot --frames N
```

On the black, read the frame (16.74 ms, the screen's 59.73 Hz), the work a frame takes, and the
slowest sound buffer of its 2,667 µs. Last measured 2026-12-10, with the band: at most 2.94 ms of
work a frame on average, the slowest buffer 817 µs (`results/step6-black-2026-12-10.txt`).
