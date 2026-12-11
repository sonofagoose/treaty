# Held

What Morgan's hands or ears said yes to. Morgan, 2026-12-06: "if I say something feels good then
just don't change that code without being asked to". So nothing here changes unless he asks.

- When he says a thing feels good, it is added here, in his words, the same day. A value he sets by
  hand on the bench counts too.
- Each row says where the thing lived in Gameguy (`game/`, frozen at the tag `zig-reference`) and
  where it lives in Treaty. A row that is not in Treaty's build yet says so, with the step of
  `ROADMAP.md` that brings it back: it is carried across by reading the behaviour in Gameguy's
  code, not only its number, and then he plays it again.
- Everything not here is a playground.

| what | his words, and when | in Gameguy | in Treaty |
|---|---|---|---|
| lines of light on black, colour by fifths | 2026-11-17, after the page toy: "the style and feel of the gameguypage so far is VASTLY cooler than tha meadow... scrap the meadow style" | `game/src/draw/`; `archive/design/drawn-in-light.md` | `accord/draw/` (the hues in `accord/draw/src/lib.rs`) |
| the music and the beat at the centre, and the little "oh" | 2026-11-14, the page toy on the black: "the moments in the music and everything ... and the beat ... it was all feeling really good"; "really liked the little 'oh' moment" | `toys/page/` | the opening's "Oh, you're in." (`content/opening.toml`, `treaty/play/src/opening.rs`) |
| rhythm as the first thing taught, through Drip | 2026-11-25: "the first meeting with drip being the exposure to rhythm as the first musical concept.. love it.." | `archive/design/the-pulse.md` | the opening's drops and its bar of calls (`treaty/play/src/opening.rs`, `singing.rs`) |
| Drip rides on Hum, the game's companion | 2026-11-25: "drip as the "Tael" of this game - love it" | `archive/design/the-pulse.md` | `content/figure.toml` `perch`; `treaty/play/src/drip.rs` |
| Drip asleep while things are simple, awake to tick | 2026-11-22 (`archive/SCRATCH.md`): "absolutely perfect" | `game/src/world/drip.zig`: awake for a held R2, the open wheel or a threat; asleep after 8 peaceful beats | awake for a held R2, the whole wheel open, or a fight; asleep after 8 peaceful beats (`content/drip.toml`, `treaty/play/src/drip.rs`) |
| the older opening: the dark, the call, Drip, humming together, "Oh. You're in.", the page standing up | his hands, in the room; recorded as tested in `archive/design/the-pulse.md`, its table of bets | `game/src/world/drip.zig`, `game/src/world/world.zig` | the opening as he told it later (`material/the-opening.md`), every beat of it: `treaty/play/src/opening.rs` |
| letting go on the tick | his hands, in the room: it "felt like landing" | `game/src/world/world.zig`, `landCadenceSub` (about line 2875) | in the build, not yet played by him: R2 held free in a place swells, and let go on Drip's tick after a bar it lands, fullest on the one (`content/swell.toml`, `treaty/play/src/swell.rs`). On 2026-12-06 he also asked whether the press should be what is rewarded: both are kept, the press to come in and the let-go to land |
| one note meaning different things over different chords | his ears: yes to clips 4 and 26 | `archive/design/the-game.md` | the hum stays on the day's note while the chord steps (`treaty/src/voice.rs`) |
| the four ways home, as four landings | his ears: yes to clips 17, 18, 19 and 36 (`archive/design/listen/`) | `game/src/music/change.zig`, `game/src/law/react.zig` | in the build, not yet played by him: the full close throws Hum forward, the amen cushions a fall, the turn and the long way carry on toward the next close, and the things lean in and spring back (`content/chords.toml` `[ways]`, `treaty/play/src/ways.rs`, by `sonido_theory::change::cadence`) |
| open fifths | his ears: "ANCIENT AND STRONG YES" | `game/src/music/`, `game/src/world/harmony.zig` | `accord/world/src/harmony.rs`; `content/sound/palette.toml` `[open]`; the third is found at the spigot |
| Hum's level, 0.34 against 0.70 | said to another model between 2026-11-27 and 12-05: "the new 'voice' setting was better for sure" | `hum_volume` = 0.34, `game/src/feel.zig` | `content/sound/palette.toml` `[levels]` `hum = 0.34` |
| the camera close, a little to the right of Hum | the same days: "I like the way the camera moves for the most part right now but hey tears of the Kingdom did it best" | `cam_zoom` = 1.0 and `cam_shoulder` = 0.42 m, `game/src/feel.zig` | `content/opening.toml` `[view]` `back = 6.5`, `shoulder = 0.42` |
| both tempos tried, 72 and 90 | the same days: "both tempo's felt good" (and he asked for tempo designed "dynamically and musically") | `bpm` = 72, `game/src/feel.zig` | answered by the next row |
| 96 a minute, the default tempo | 2026-12-07: "96 is good default tempo." | | `default_bpm` = 96, `content/pulse.toml` |
| the right stick free to look while R2 sings; pause confirms on A and cancels on B | after playing them: "#2 - All good." | Gameguy's input handling (`game/src/dark.zig`) | `treaty/play/src/lib.rs` (the eye follows while he hums); `treaty/src/bench.rs`, `treaty/src/book.rs` |
| B jumps, A sprints | 2026-12-04: the layout "is NOT to be changed to match any other game's defaults, and no dual-layout toggle is to be built" | Gameguy's input handling (`game/src/dark.zig`) | `treaty/src/input.rs` |
| the jump's heights: 3.0 m, and 1.55 m on a tap | 2026-11-23, after playing them: "heights are perfect... maybe the amount of time before button release that dictates the shortest hop could be extended just a TINY bit" | `jump_height` 3.0 and `jump_tap_height` 1.55, `game/src/world/world.zig`, with a float near the top (the pull times 0.75) and a faster fall (times 1.25) | `content/body.toml`: the single at a run, which the chain builds on, and `tap = 0.52`. The arc is a plain one since slice B2: `[air]` `float` and `fall` are 1.0; Gameguy's 0.75 and 1.25 are there to try on the bench |
| Drip speaks in captions, and every word Drip says is his | "drip speaks with captions." | `material/the-opening.md` | `content/opening.toml` `[captions]`; an empty line shows nothing |
| slice B2 as he first played it: the camera, the legs and the jumps, the strike and the round-up | 2026-12-08, after his first take on the black (build `c803107`): "feeling pretty good! i did get confused on what to do after i 'rounded in' the first 'enemy' though... check out my latest run." | | `content/opening.toml` `[view]`; `content/body.toml`; `content/fight.toml` `[strike]`, `[lasso]`. Not covered by it: the dodge and the pocket, which his take shows he did not use (A was not pressed in the fight). Step 4 answered his ask for range below and changed the strike; the strike he played is `reach = 4.6`, `turn = 0`, `front = -1`, `wave = 0` on the bench |

Asked for by him and answered in Gameguy. These are his asks, not yet his yes to how Treaty does
them:

| what | his words | in Gameguy | in Treaty |
|---|---|---|---|
| a dash that covers ground | "dashes should actually cover some ground" (quoted in Gameguy's code, undated) | `dash_far` = 6.0 m in 9 steps, `game/src/world/world.zig` | A pressed with nothing threatening dashes 6 m in 0.15 s; with a danger near it dodges, 3.2 m (`content/fight.toml` `[dodge]`). Not yet played by him |
| a strike with range | "is there supposed to be an attack with some range?" (quoted in Gameguy's code, undated) | a reach of 9 m, and the note carrying as a wave to 25 m (`game/src/world/knots.zig`, `world.zig`) | a reach of 9 m in front of him (69 degrees either side), Hum turning to the nearest within 13.5 m, and the note carrying as a wave to 25 m, 0.4 of a strike there (`content/fight.toml` `[strike]`). Not yet played by him |
| Drip's tick: the one higher, the rest lower | "Ableton does their metronome like the 1 is a higher note and the rest are lower and a bit out of the way"; 2026-11-21: "the metronome could be a bit more mellow and maybe slightly easier to differentiate the 1 from the rest of beats" | the one two octaves over his note, the others one (`game/src/world/world.zig`, about lines 327 and 4591) | the one an octave over his other beats, the three and the two and four softer (`content/drip.toml` `[tick]`, `treaty/src/voice.rs`); not yet played by him |
| the wheel never opening on a call | his calls held R1 for up to 19 steps (measured from his takes, in Gameguy's code) | `wheel_after` = 24 steps, 0.40 s | 0.40 s (`content/opening.toml` `[view]` `wheel_after`). Not yet played by him |

Also his, and not a feel: the opening as he told it (`material/the-opening.md`), never retold
shorter than he did.
