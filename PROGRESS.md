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
- **Step 2, the structure, is on the black** (`2721e74`). What it gives:
  - the play in parts that own their state (`Hum`, `Singing`, `Drip`, `Chords`, `Fight`, the
    opening's `Scene`, `Dusk`, `Under`), an `Act` in place of the flat list of phases, and the
    drawing asking the play rather than reading its moments (`shows.rs`);
  - a place as a folder (`content/places/garden/`, `content/places/garden-under/`): its room by
    name, its key and home, its ground, things and creatures, each row by name, every chord written
    from its key (`accord_world::Home`); what the story puts in it in its own files;
  - a creature brought home leaves its place for Hum's band, which travels with him;
  - the engine names nothing of the story: the second sung voice, the rooms, the colours;
  - the one change he can feel: under the Garden is a place like any other (the chords, the wheel,
    every move), and the well is the door both ways, so coming up means standing where the water
    falls and going over home.
  - Many rules are still methods on `Play`; each moves into its part as the road rewrites it.
  - Measured on the black (the bot through both evenings): a frame every 16.74 ms; at most
    2.41 ms of work a frame on average; the slowest sound buffer 787 µs
    (`results/step2-black-2026-12-10.txt`).
- **Step 3, rhythm everywhere, is on the black** (`8fdad57`), not yet played by him:
  - Drip wakes when Hum makes music (R2 held, the whole wheel open) or for a fight, his first
    tick the one when Hum's music woke him, and sleeps after two bars of peace; his one an octave
    over his other beats; his body a drop that squashes on each tick, slumps asleep, pops awake;
  - R2 held swells, a voice joining on each bar's one, and let go on his tick after a bar it lands,
    fullest on the one; Drip sings along with a hum come in on his beat;
  - the four ways home: the full close throws Hum forward, the amen cushions a fall, the long way
    carries on; things lean in on the lean and spring back; a change chimes and, on his tick, a
    fork strikes its root;
  - the whole wheel thickens time to a quarter, the pack waits, pointing holds steady, creatures
    sit on their wedges; a compass names the chord for three seconds after a change;
  - on his tick a call, a change and a move bloom.
  - Measured on the black (the bot through both evenings): a frame every 16.74 ms; at most 2.36 ms
    of work a frame on average; the slowest sound buffer 996 µs of 2,667
    (`results/step3-black-2026-12-10.txt`). The loudest moment of the bot's run (0.535) is the
    whole wheel let go onto G: the chord, the band, the chimes and the wedge's hum together.
- **Step 4, the feel, is on the black** (`6d02986`), not yet played by him:
  - A with nothing threatening dashes 6 m in 0.15 s; with a danger near it dodges, as before;
  - the strike turns Hum to the nearest creature within 13.5 m, strikes everything in front of
    him within 9 m, and its note carries as a wave to 25 m, 0.4 of a strike there; on Drip's tick
    a fork with its octave rings over it and Hum flashes; its arc sweeps out to its reach;
  - every cue a sound and a light: the pocket's fork; a landing's flash where it lands; a blow
    takes one of Hum's rings, knocked down all of them; calm running out sours; a landmark's water
    runs down its chord; the band's lights pulse; a knock lights what was hit;
  - Hum's body breathes with his sound: he grows while he hums, blooms on a call and a change,
    stands as each chord stands him, bobs with his stride, breathes a bar while Drip ticks;
  - the asters' stalks are solid: they stop Hum and the eye, and ring when run into;
  - at the top of the dial the place lies down as the page;
  - the jump's float and fall on the bench (1.0, as slice B2), and a governor on answers.
  - Measured on the black (the bot through both evenings): a frame every 16.74 ms; at most 2.86 ms
    of work a frame on average, 5.48 ms in the worst; the slowest sound buffer 862 µs of 2,667
    (`results/step4-black-2026-12-10.txt`).
- **Step 5, the Garden shows itself, is on the black** (`82f0475`), not yet played by him:
  - the reveal: as the Garden is first entered the eye lifts and turns until the terrace stands
    whole in the frame, its dry spring answering, then comes in behind Hum facing it;
  - a landmark reads as a goal: its spring a standing line of its chord's colour, dim and trembling
    while dry, water falling once won; its rim in that colour; its channel dashed and dry;
  - the call sounds the land: things answer across the whole place, softer with distance, and pass
    it on to their kin; a wild creature cries back low; a spring answers dry or clear;
  - Drip points the way: after 20 s with no step toward a landmark, at the next thing on the way to
    it in its colour; the well on the second evening, the way up under the Garden;
  - asks by need (`content/asks.toml`): the handheld small beside Drip, its control lit, for a
    lift, a wind-up, a strike, a tether, the way home, a landing, each gone after a few; a lift
    on another chord shows where it would stand;
  - the songbook's new pages: the strike, the dodge and the pocket, the tether and home, the swell
    and its landing, the dash; it opens on the page of what is needed now; its words are content;
  - the water's run falls through the home chord as a landmark is won.
  - Measured. Here, headless: 4.0% rough, the longest rough stretch 0.94 s (the bloom's F ringing
    into home's G for half a second after the chord comes home: the round-up he played), peak
    0.507. On the black: a frame every 16.74 ms; at most 2.86 ms of work a frame on average,
    5.46 ms in the worst; the slowest sound buffer 883 µs of 2,667
    (`results/step5-black-2026-12-10.txt`).
- **Next:** step 6, the band on Sonido, measured first.

## Log

- **2026-12-10.** Step 5, the Garden shows itself: the reveal, landmarks as goals, the call
  sounding the land, Drip pointing, asks by need, the songbook's new pages. On the black.

- **2026-12-10.** Step 4, the feel: the dash, the strike's reach and wave, every cue a sound and a
  light, the breathing body, solid stalks, the page at the top of the dial, the governor. On the
  black.
- **2026-12-10.** Step 3, rhythm everywhere: Drip's waking and his tick, the swell and its
  landing, the four ways home, the wheel's thick time and the compass, the bloom. On the black.
- **2026-12-10.** Step 2, the structure: the play in parts, places as folders written from their
  key, Hum's band, under the Garden a place like any other. On the black.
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
