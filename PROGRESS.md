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
- **The band keeps no time of its own** (it played every bar's one while Drip slept); what it
  plays now is step 6's.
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
- **Step 6, the band on Sonido, is on the black** (`47c89b3`), not yet heard by him:
  - Sonido's synth renders a block at a call (its pull request 12, merged as `544dc9e`), with a
    test that it never asks for memory, and its twelve patches measured on the black
    (`results/band-cost-black-2026-12-10.txt`);
  - the engine's band: four parts, each Sonido's synth on a factory patch
    (`content/sound/band.toml`: kalimba, DX glass EP, FM pluck bass, vibraphone), part of the bed
    the pocket warms, sent to each room; on the speaker a note under G3 sounds an octave up;
  - a creature home sings its kind's tone of the chord on its kind's part (the nipper: the third,
    the octave until it is found, on the kalimba). It strums the chord a beat after its bloom,
    answers each change of chord once, plays on the two and the four while Drip ticks, and lands
    with a hum. While he sleeps it is silent.
  - Measured. Here, headless: 3.6% rough, the longest rough stretch 0.77 s (the bloom's F, as
    before), peak 0.516. On the black: a frame every 16.74 ms; at most 2.94 ms of work a frame on
    average, 6.44 ms in the worst; the slowest sound buffer 817 µs of 2,667
    (`results/step6-black-2026-12-10.txt`). The band at its fullest (four parts of four notes) took
    574 µs alone in the middle buffer, so about 1.4 ms with the rest is an estimate for step 7 to
    measure.
- **Step 7, the whole first Garden, is on the black** (`2b994bf`), not yet played by him:
  - three landmarks laid out as the wheel is drawn: the terrace (F, up to the left); the Broken
    Chasm (G, to the right), its far side holding only on home 26 m out, beyond any leap on home,
    reached from a runway that holds on G by the full close in the air, or floated on F and the
    amen; the Sunken Hollow (ahead and down), an island and its bridge holding only under, with a
    nipper in Dm, a charger in Am and a heavy in Em brought home the long way;
  - the charger's line on the ground through Hum, charged down on the three; the heavy's ring
    running out as a low wall from the one, to be jumped (asked for as B on Drip's tick, and the
    songbook's jump page shows it);
  - in the air one leap and one burst, given back on landing; a platform holds the moment its chord
    comes; a won landmark's ground holds on every chord, and the chasm's span mends;
  - the reveal passes each landmark, the farthest round first, each spring answering; walking
    brings the view in behind Hum, the right stick takes it;
  - the band keeps off the beat while a wild one is on Hum; several home at once come in a beat
    apart and share their part's loudness; a bloom rings its own root, then home's over it; the
    held chord's ground is its root between C2 and C3.
  - Measured here, headless (the bot wins all three and plays both evenings): 12.0% rough, the
    longest rough stretch 2.30 s (the hollow's round-up going home the long way, a chord a beat),
    peak 0.613. The roughness is in the fights, the round-up, and after the win in the band's
    patches' own partials: for his ears. On the black: a frame every 16.74 ms; at most 3.49 ms of
    work a frame on average, 6.16 ms in the worst after the first second; the slowest sound buffer
    1,260 µs of 2,667, as the hollow's three bloom together, the band lands with the hum and the
    spigot lights (`results/step7-black-2026-12-10.txt`). More than half is to spare, so the
    purple was not needed.
- **Step 8 is under way.** The count-in is built: R2 let go within half the shortest beat
  allowed is a tap (a short "mm" and a ring at Hum's feet); Drip lifts his head at the second; four
  whose gaps agree within 12%, at 60 to 160 a minute with nothing threatening, bring him in on the
  one where a fifth would land, at their tempo to the nearest whole number, and the band with him.
  A hum wakes him once it is held longer than a tap, so its first tick, the one, can come a beat
  later than before. The songbook has its page. The bot counts in at 108 after the reveal, and the
  rest of its run plays at 108: all three landmarks, the third, both evenings; 12.1% rough, the
  longest stretch 2.05 s, the peak 0.711 as the hollow's three come home with the hum landing.
- **The save is built.** The story is kept in `keep/save.toml` on the unit at its turns (the
  opening's end, each landmark won, the third, the night, back up from under the Garden) on a
  thread of its own, and read at the start: landmarks won, creatures home, the third, the evenings,
  the tempo, the first day's path for the pools, the day's chords for the song, `Done`. The launcher
  names it for his play only, never the bot's or a take's, and copies it beside each take, which
  `./dev.sh take` plays back from. The bench's first row begins from the dark and sets the save
  aside as `save-before.toml`. Here, headless: the bot kept a save at the chasm and a second run
  went on from it at 108 to the hollow, the third, the night and the cave; a save from the night
  began with the dawn over the island; the bench's row, driven by scripted hands, began again and
  its take played back the same way.
- **The whole run, on the black** (8c): the bot from the dark to the second evening, 180 s. A
  frame shown every 16.74 ms throughout; the worst frame's work 7.04 ms after the first five
  seconds (58% spare); the slowest sound buffer 1,317 µs of 2,667 (51% spare), as the hollow's
  three came home. The purple was not needed. Its sound here: 12.1% rough in nine stretches, each
  at a turn, the longest 2.05 s; each named in `docs/hardware-target.md`.
- **Next in step 8:** JJ's three minutes, which are hers to give; then step 8's walkthrough.

## Log

- **2026-12-10.** Step 6, the band on Sonido: Sonido's synth a block at a call, measured on the
  black; the engine's band of four parts; a creature home plays its kind's tone on its kind's part,
  in Drip's time. On the black.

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
