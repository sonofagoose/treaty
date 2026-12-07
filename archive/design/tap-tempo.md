# A count on R2: the tap tempo, explored

Morgan, 2026-12-06: "little mechanic Idea that just came to me: R2 is also a tap tempo... after 4
taps it sets Drip's tempo. what all would this impact? creatively explore the possibility space ;)"

Material, not direction. Six explorers read the game and the direction, each from one side (tempo as
pitch; the hands and the pocket; Drip; the world and its puzzles; the engine and the sound; play
beyond one player), and a seventh wove their work. This page is the weave, as it came back, with its
arithmetic checked by Claude where it is used (the bench tempos, the tritone line, the steadiness of
four presses). The explorers' own work, unchecked, is in
`material/explorations/2026-12-07-tap-tempo-explorers.json`. Nothing here is built. Two of its
shapes touch what Morgan has held (Drip asleep while things are simple), so none is built without
his word.

The same evening Morgan asked: "Is the goal to discover and implement equal temperament in order to
unite the lands/keys of the world?" That question and this page meet at the Seam's Metronome and at
the gap (see "Wild", first and last).

## What a count would touch

What a count on R2 would reach. I read this today in the code and the direction. I ran the
arithmetic but not the game or cargo.

- Hands. R2 gets the shape R1 already has. R1 tapped calls and R1 held is the wheel. R2 held sings,
  and R2 tapped four times counts. Only the right index finger counts, so the left thumb can walk,
  the left index step chords and the right thumb jump while you count. Every tap still hums at once,
  because the sound thread starts the hum at the press, so a count is sung. No count is read where
  R2 already asks for something: Morgan's opening until the page stands, and the pipe's last stroke.
- Drip. He gets one more reason to wake: you asked. His tempo becomes your count, heard against the
  day. His register becomes yours: halves, thirds, or quarters, which is the "1-ee-and-uh". He puts
  himself away. His note, his voice and his words stay as they are.
- The law of time. The day's pulse is the day's note eight octaves down. It stays put in four of the
  five shapes. In the fifth it moves a fifth at a time, together with the key, so the law still
  holds. A count can also set where the one falls. The direction gives that job to the clap, and the
  clap itself is still undecided.
- The first evening. The spigot's drops are Drip's kind, so they can follow his register, and
  strokes judged on them end the wait for a slow downbeat. Dusk's knots get a second way to fall in:
  keep their time. The Garden's things can answer a pulse the way they answer a chord, through the
  engine's "fall in step" reaction. Hum's body stays counted in the day's beat.
- Night, the island, the cave. The register of the eight bars sung back. A post on the island woken
  by its own pulse. Counts made against the cave's five for three.
- What grows. What a count can settle on opens with Hum's voice. In the first evening that is
  octaves and threes. The water brings fives. The seventh brings sevens, and with them carrying the
  day.
- The pocket. Four presses at the tempo Drip already has tell him where you sit. This gives the
  centre and width that engine.md part 14 asks for, the band sitting with you, swing, and turning
  the beat around.
- Later lands. The Seam's Metronome (the treaty in time), the Cistern's echo, the Looper's bar, the
  Belfry's swing, and the Chrome Nave's relay.
- Two consoles. Whoever counts sets the tempo, as whoever claps sets the one. Over the cable's one
  clock, two counts make one ratio. Drip's seat gets an instrument. Alone, an echo or a thing left
  ticking stands in for the second player.
- Sound and light. Every tap is a short "mm" and a ring at Hum's feet. Drip lifts his head, tries a
  tick, predicts your next ticks, then hops and splashes on the one. The day's beat breathes in the
  ring at Hum's feet while Drip's runs over it. Two pulses meeting are drawn as figures of light.
- The build:
  - a count reader on R2's press stamps (Hands::hum_at, with a 2.67 ms grain);
  - a chooser in sonido-theory's pulse module that finds the nearest pulse within reach, tested on
    every border;
  - tick_drip with a register, a counted source, a free period, and a start on the count's own one.
    Today a new ratio waits for its next meeting with the day, which for D minor can be nine beats,
    8.8 s;
  - one is_one for the drops, the theme, the knots and the song (today there are three different
    ones);
  - for the carry, the day's grid as state, and a way to take back what Sonido's queue already holds
    (64 slots, and nothing can be forgotten today);
  - a tap table on the bench, a songbook page, and a log line for every count.
  At run time this is a few sums per press. I have not measured it; the frame log will say.
- Morgan's layer stays untouched: his opening as he told it, every word Drip says (including what he
  says when counted in, or when he can't hear a count), who the Metronome is to Drip, and JJ's
  secrets.

Where the explorers split, and what I chose:

1. Who follows the count. Most explorers moved only Drip. Three moved the world's beat: pocket's
   "Count him in", drip's "Call the pulse home" and engine's "The day goes where you tap". I chose
   Drip alone, for three reasons. "It never moves under you" is what lets a pocket exist. The drops
   in the opening keep the day's pulse. And Morgan's sentence says Drip's tempo. The world follows
   in only two ways the law allows. One is the register: double time is the same pulse, so the
   pipe's drops can follow it. The other is the carry: a fifth at a time, key and pulse together.
   The literal reading, where the whole world takes your count, stays a bench switch. It is the
   anchor the pulse already keeps for 72.
2. Exact, or heard as a ratio. Explorers proposed four answers: exact (pocket, drip), snapped to the
   nearest ratio (pitch, world, engine), octaves only (engine, pocket, drip), and drawn in (pitch,
   drip, together). I chose drawn in. Each ratio has a reach, and the simpler the ratio, the wider
   its reach. A count inside a reach settles onto that ratio. A count outside every reach is kept
   exactly. You hear your own count first, a near count meets the day, and nothing ever settles by
   more than 3%, so it never sounds like correction. A plain snap would move 72 to 68.98, which is
   4.4%, and 77 to 81.76, which is 6.2%. Octaves only would hear his 90 as 122.64, 36% off. The
   reach rule matches how the ear works (simple ratios are heard from farther away) and how coupled
   clocks work (the widest locking bands sit on the simplest ratios). So one rule serves Drip, the
   knots and two consoles.
3. Where the one falls. Explorers put it on the fifth tap (drip, pocket), on the day's nearest
   meeting (world, pocket) or on the first tap (engine). In a count-off the first tap and the fifth
   both fall on a one, so these agree. Drip's first tick comes where your fifth tap would be. If
   that is a hair off the day's meeting point, the hair is kept as your pocket. If it is half a beat
   off, the beat is turned around.
4. How long a count lasts. Explorers proposed one phrase (pocket, engine), until the next count or
   the river (drip), or as long as you keep landing (world). I chose: as long as you play with him,
   plus one phrase of grace, thinning to the strong ticks before he sleeps. The river forgets it.
   Both Morgan's "after five minutes of non-stop metronome" and his "absolutely perfect" for sleep
   and wake point there.
5. Why Drip fades. Either when you stop playing with him (my choice) or when you get good at it
   (drip's "Ee-and-uh", engine's "Wake him with four"). I chose by use, not by skill: a coach who
   fades as you improve reads as grading you, which the engine explorer warned about too. Fading as
   you land stays a switch. It is the wormhole's "When the player is busy, Drip and the friends thin
   out".
6. Drip's tick. Three options: his own G as built (the knots' rule, "pull at the time and never at
   the harmony"), the counted pulse's note (pitch, drip), or a sung interval (pitch). I chose his
   own G. The pulse's note is a switch. The sung interval goes in the notebook.
7. What a tap sounds like. This is not really open. The press starts the hum before anything knows
   it is a tap, and silencing taps would delay every hum. So a count is sung, the way a singer
   counts a band in.

## The shapes it could take

### 1. Count him in: a metronome you call, heard on the day's own pulses

**As a player.**

The first evening, just after “Oh, you're in.”. You stand at home in the Garden, with C under you
and nothing leaning. Drip rides on Hum's head, his light low and breathing slowly. Nothing ticks.

1. You press R2 and let go at once. Hum sings one short “mm” on his C, as long as your press, and a
   thin green ring, smaller than a call's, leaves his feet. Drip lifts his head. One press is not a
   time yet, so nothing else answers.
2. About two thirds of a second later you press again. You are counting about 90. Another “mm”,
   another ring. Drip has a gap to go on now. He bobs and answers with one soft tick just after
   yours, trying the gap out.
3. Third press. Drip no longer waits for you: he ticks where he expects you, one gap after your
   second press. If your thumb comes with him, your “mm” and his tick land as one sound, fuller than
   either. If you are a hair late, you hear his tick and then your hum, a small flam, with his
   ripple leaving first. If you were steady, the rings on the ground lie evenly spaced; if not, they
   bunch.
4. Fourth press, the same. Drip squats down into Hum's head, gathering.
5. The one. Where your fifth press would have fallen, Drip hops up off Hum's head and comes down
   with a splash. You see a wide ring on the ground like the drops' rings in the dark at the start,
   and you hear his first tick, the heavy one of a bar. He ticks on at your 90, three of his ticks
   to every two of the day's beats. Over the next bar he eases 2.2% quicker, onto 91.98. That is the
   lean's pulse, and it is his own speed: his note is the fifth over Hum's, and so is his pulse. You
   won't hear the ease. He keeps your one where you put it. In the ring at Hum's feet the day's
   slower beat breathes, in light only, and every third tick of his meets every second beat of the
   day's.
6. Play to him. A chord step or a call on his tick rings fuller, as the direction's rule 5 has it,
   and anything of yours that lands near his ticks keeps him going. Step to the lift with L1 and he
   ticks the lift's four for three, as he always has. Step home and he picks your count up again on
   its next strong tick.
7. Leave him. If four of the day's bars pass (about 16 s) with nothing of yours near his ticks, he
   thins to the strong ticks only, then curls down and sleeps. Or hold R2, coming in on his tick: he
   sings his fifth over you, as he did when you met, lets go when you do, and sleeps. The river
   forgets the count.

Other counts, at home:
- The drops' own tempo, a press every 0.98 s. He ticks the day's own beat, with the one heavier: the
  plainest help there is, there when you call it.
- About 120. He ticks the day's halves, 122.64, every other tick heavier and on the day's beat.
  Something to land on is never more than 0.49 s away. About 184, a press every third of a second,
  is the speed of Hum's feet at a run: he ticks the day's thirds, which are the lean's pulse
  doubled. About 245 gives the quarters, your “1-ee-and-uh”.
- About 46, presses 1.3 s apart. The lean in half time: three slow ticks to four of the day's beats.
- Your 72. On the first evening nothing simple is near enough. E-flat by fifths, 72.68, is 0.93%
  away, beyond its reach, so he keeps exactly 72. At home, with nothing else ticking, it is just
  your 72, and the ring at your feet shows it never quite meeting the day's beat. After the water it
  is still yours: it is 2.15% under the pure minor third, beyond the reach of the fives. When Hum's
  voice gains the seventh, 72 is 0.64% over seven for six (71.54), and he settles there. The tempo
  your hands liked finds its place in the world.
- About 100, where many people's hands go when nobody asks. Nothing in the first evening is near
  enough, so he keeps your 100.

At the pipe, at dusk. The handle is up, and a drop lands on every beat of the day, nearly a second
apart. You have been hanging on each one.
8. You let a breath pass, then count four at about 120. Drip comes in on the halves, and the drops
   come with his ticks, twice as often, the way a tap opened wider drips faster. Lift, and come home
   on any drop. A stroke now has to land within 0.11 s of a drop, which is the same share of a tick
   that 0.22 s is of a whole beat. You no longer wait a second for each landing. The pipe climbs its
   ladder as before. Count the drops' own tempo again and they slow back down.
9. Count 90 there instead, and the drops keep the day's beat: only the day's own pulse, in any
   register, moves them. You hear Drip's three walk against their two, meeting on every second drop.
   The last stroke is as built: lean, hum in on a drop, step home.

When it goes wrong:
- Uneven gaps (0.62, 0.62, then 0.85 s). You hear four hums and see four rings, the last ring late.
  Drip's predicted tick comes before your thumb, and you hear the flam open. He shivers and keeps
  listening. Nothing is lost and nothing says you missed: the late press becomes the first of a new
  four.
- Speeding up (0.8, 0.7, 0.6 s). The gaps differ by more than 15%, so there is no count yet. Keep
  going at 0.6, and once your last four are even he comes in.
- Too fast: a drum roll on R2, with gaps under 0.2 s. A flutter of hums; Drip shivers like rain on a
  puddle. No count.
- Too slow: gaps over 2 s. Four lone hums; Drip lifts his head at each one and sinks back.
- A press held longer than 0.4 s is a hum, not a tap, and the count starts again after it.
- Four short hums at the tempo he is already ticking don't change his tempo. They tell him where you
  sit (shape 4).
- In Morgan's opening, and at the pipe's last stroke, R2 does what it does now, and no count is
  read.

**Why it is strong here.**

It is his sentence, built as he said it: four taps set Drip's tempo. It also answers what he has
said about the metronome, in his own words:
- “a really important design decision is how we decide to **balance** the usefulness of
  ‘metronome’... in such a way that it isn't just always playing by default cause after five minutes
  of non-stop metronome it becomes a chore and not an asset/ability/tool”. Here it is a tool you
  call, and it puts itself away.
- “the static speed and dynamic and volume and presence of the metronome is numbing”. The speed is
  yours, it lasts a phrase, and it leaves.
- “I oftern find myself impatiently waiting to let go of R2 right on a slow-tempo downbeat”. Count
  double time and the pipe's drops come every half beat.
- “R2 should be able to ring even on the 1-ee-and-uh-2 notes even though Drip only indicates the 4/4
  of whatever tempo is going on”. Count the subdivision you want and Drip ticks it.
- Of 72 and 90: “both tempo's felt good.... we need to figure out a way to meaningfully design
  Drip/the the game's tempo dynamically and musically”. Dynamically, because the hands choose.
  Musically, because a count near one of the world's pulses settles onto it, and 90 is Drip's own.

The hands gain a symmetry: R1 tapped calls and held is the wheel; R2 held sings and tapped counts.
It is the tap tempo on FS2 of Morgan's own Sonido pedal (sonido-daisy): a tap is let go within 400
ms, the beat starts at the press rather than the release, and up to four taps are averaged. The game
adds a check that the taps are even, because R2 is pressed all the time in play.

The direction keeps its spine. The day's pulse “never moves under you”. “Drip sleeps while things
are simple” still holds, with one more reason to wake: you asked. In November Morgan was offered a
manual metronome on the D-pad and kept sleep and wake instead, calling it “absolutely perfect”. A
count is not a toggle, and Drip still sleeps by himself. The direction says “A pulse has octaves, as
a note does... Which register a thing ticks in is feel, and goes on the bench”; the count puts the
register in his hands. The settling is the engine's own “fall in step” reaction, and it prefers what
the ear prefers: simple ratios pull from farther away.

**What it touches.**

- R2 gains a second reading. Every press still hums at once, and four short, even presses are also a
  count. Nothing waits for the count.
- Drip: his tempo and register become yours, heard on the day's pulses. He gets one more reason to
  wake, lasts a phrase, and sleeps by himself.
- The spigot: its drops follow Drip when he keeps the day's own pulse in another register, and
  strokes are judged on them with the window as a share of a tick (0.22 s is 22.5% of the day's
  beat).
- What grows: what a count can settle on opens with Hum's voice.
- Light: a ring from Hum's feet for each tap; Drip listening; a splash ring on the one; the day's
  beat in the ring at Hum's feet while his runs over it. Every cue has a sound and a light.
- The build:
  - a count reader over R2's press stamps (Hands::hum_at, read from the kernel before every 2.67 ms
    buffer) and the step that takes each let-go;
  - in sonido-theory's pulse module, a chooser that finds the nearest pulse within reach, tested on
    every border and on 61, 72, 90, 120 and 184;
  - tick_drip with a register, which is (num, den) times a power of two, as the engine explorer
    showed: the lean doubled is (6, 2), accented every sixth tick. It also needs a counted source, a
    free period for an exact count, and a start on the count's own one. Today a new ratio waits for
    its next meeting with the day, which is up to nine beats, 8.8 s, for D minor's ten for nine;
  - a tap table on the bench: tap length, evenness, gap range, reaches, phrase length, and whether
    the drops follow;
  - a songbook page: R2 lit four times in its rhythm, then Drip falling to a ring;
  - a line in the log for each count.
- Takes and the bot: a count comes from stamped presses, so a take replays it. The bot taps on its
  800-sample steps, giving 61.02 for the day's 61.32, well inside the reach.
- Nothing changes in Morgan's opening, his captions, or the last stroke.

**Where it pulls against the direction.**

- HELD.md has “Drip asleep while things are simple, awake to tick” as “absolutely perfect”. A count
  wakes him at home. He still sleeps by himself, but this touches a held thing, so it is Morgan's
  call.
- The direction says “learning to hear Drip is learning to hear harmony as time”. At home his ticks
  would now say what you told him, not what the world is.
- The build of 2026-12-06 changed the opening's ask to “hold R2 on his beat” because “R2 on his
  beat” invited a tap. Taps would now mean something, but only after the page stands, so the opening
  is safe.
- Settling: 90 easing to 91.98 is 2.2% over a bar, close to what most people can notice (a few per
  cent; general knowledge, not measured here). If he hears Drip correcting him, exact wins. It is a
  switch.
- A count kept exactly (72, 100) drifts against the day's drops at the pipe: roughness in time that
  does not stay brief. That is why only the day's own pulse moves the drops, and away from home the
  world's pull takes Drip as it always has.
- In double time a stroke's window is 0.11 s, and he found 0.15 s hard at the day's beat. The same
  share of a shorter tick should feel about as hard as 0.22 s does now, because timing errors grow
  roughly with the interval (general knowledge). Only his hands can say.
- Accidents: someone humming short, even notes on purpose could count without meaning to. Requiring
  short presses, four of them, with gaps within 15% of each other keeps that rare, and the log will
  show every count, meant or not.
- Morgan said Drip awake against Drip asleep “is not that big of a difference” to the eye. The hop
  and the splash have to be readable at Hum's size.

**The smallest first experiment.**

At home and at the pipe only. A count is four R2 taps: each let go within 0.4 s, gaps of 0.2 to 2 s,
each gap within 15% of their middle one. It wakes Drip on the one after the fourth tap, with a ring
per tap and his listening. He ticks the count for a phrase and then sleeps.

Two bench switches:
- how a count is heard: exactly, drawn onto the day's nearest pulse within reach (in the register
  counted), or the day's octaves only;
- whether the pipe's drops follow Drip when he keeps the day's pulse in another register.

The log writes each count's four stamps, gaps, tempo, spread and what it became, and every stroke's
offset. Morgan counts 61, 90, 72, 120 and 184, plus one uneven on purpose, then works the pipe in
double time until the water comes.

Grew from: pitch: Four presses are a note, heard as the simplest ratio; pitch: Drawn in, not
snapped: the remainder is your pocket; pocket: Count him in; pocket: Double time, half time; drip:
Count him in; drip: He tunes it; drip: Ee-and-uh; engine: Twice as fast is the same pulse (the taps
choose Drip's octave); engine: Wake him with four (a metronome you call, that lets go); world: Four
taps are a note; world: The spigot keeps your pace; together: The treaty in time (how far each ratio
reaches).

### 2. A count is a note: rhythm names harmony

**As a player.**

Dusk on the first evening, at the spigot. The pipe has sounded its root, the light has dropped by a
quarter, and the three knots are out: tangled strands with nothing under them. Each ticks the same
short high C, so their pitch tells you nothing; only their rhythms differ. Each knot near you
narrows the window your strokes must land in. Drip wakes and ticks the nearest one's time.

1. The knot nearest you is orange and green: A and C, with no F under them. It ticks four times
   while the day beats three, a tick every 0.73 s. You don't need to know that this is F's time.
2. You tap along with it: four short hums on its ticks, each landing with its tick and Drip's. With
   each one its strands brighten and thrash less.
3. On your fourth tap, your pulse is its pulse. Its strands stop crossing and sway together on your
   ticks. At its next meeting with the day's beat, never more than three beats (2.94 s) away, it
   falls in. A and C ring together in bells, its share of the narrowing lifts, and the groove
   deepens. You never left the chord you were on.
4. The built way still works beside this: step to the lift near it, and it falls in on the next one,
   with F's chord. Do both, keep its time and put F under it, and it falls in on the one with F
   sounding under its strands. That is fuller, and the groove deepens twice.
5. The knot under home is green and red, C and E, and ticks five for three (102.20). Before the
   water, no count made into silence can be heard as a five. But a pulse sounding beside you can
   always be met: tap along with it and it falls in.
6. By F's knot you tap 92 instead, which is G's time. F's knot keeps pulling. Across the clearing
   G's knot glints once, and Drip flies to it for a breath and back. You named that one, not this
   one.
7. Tap F's time twice as fast, 0.37 s apart, and it falls in: the same pulse an octave up. Half as
   fast works too.

When it goes wrong:
- Uneven taps change nothing. The knot keeps pulling; start again on any press.
- Its tempo, but half a tick off its ticks. Your pulse is right but you are not with it. It sways
  toward you and waits until your presses land near its ticks, inside the stroke window.
- The day's beat out of habit, about 61. Drip ticks home's time for a phrase and all three knots
  keep pulling: you met the day, not them.

Later, in daylight. At home you count the lean's pulse. Drip ticks three for two, and the
yellow-green asters near you, the G things, nod on his strong ticks, the way a cell's things light
up when you rest on it in the wheel. While you count, the ring at Hum's feet draws your pulse
against the day's: three loops by two, turning while you are near and still once Drip settles. The
chord under you is still C, and your body is still home's. Step to the lean with L2 and Drip doesn't
change at all: the lean arrived in time before it arrived in harmony. Count the lift's pulse and the
teal things nod instead. You can find what is G without calling it.

Mornings on the island. Standing by a lit post you hear its land's pulse, faintly. You can put a
finger down as always, with the top face, or tap four along with it, and the post wakes. Count a
pulse that isn't this post's, and the post whose pulse it is glints across the water: the island
tells you what you counted. The Seam's one post answers to both 87.31 and 86.13. Those are a comma
apart, 1.36%, and four presses can't tell them apart. A long, even count of sixteen can, with each
press within about 43 ms of where it should be.

**Why it is strong here.**

It runs the direction's own law backwards. The pulse says: “The same numbers run all three... A
player who learns one of these by feel has learned something true about the other two.” Today, time
only follows harmony: Drip ticks the chord's pulse. Here, harmony can be found from time. The depths
say: “Reading a thing's time is reading what it is.” A knot's pulse is its root slowed eight
octaves, so tapping four against three is meeting F before you know its name. The game's arithmetic
already says this of the first knot: “Three against five is the same thing slowed down.”

Morgan: “I love theory”, and in capitals, “RHYTHM & NUANCE OF THE POCKET?”. This makes rhythm a key
to the world, not a timing test laid on top of it. The Tael gains a second way to point. Drip
already “flies to whatever you are facing and ticks its time”; now he also flies to whatever your
count names.

Nothing here is a new kind of thing. The engine already has the touch (“A pulse (Drip, a creature, a
knot) asks again and again, and draws others into step”) and the reaction (“fall in step | a steady
pulse is near | its own pulse is drawn to it”). Trouble already varies by “how its pulse sits
against yours”; “yours” becomes the pulse you keep.

**What it touches.**

- Knots (accord/world/src/knots.rs) get a second way to fall in: when Drip keeps a counted pulse
  equal to the knot's `against`, and your presses land near its ticks.
  - Time alone: it falls in at its next meeting with the day.
  - Its chord alone: on the one, as built.
  - Both: on the one, with its root sounding under the strands.
- Drip: nearest_pulling becomes “the pulling knot whose time you keep, else the nearest”. That is a
  lock-on by tempo, with no button.
- The spigot's narrowing counts only knots not yet met.
- Things: the “fall in step” reaction applies to whatever is in the kept pulse's note, in a patch
  round Hum.
- Light: the figure of your count against the day's pulse in the ring at Hum's feet, which is the
  engine's “two figures meeting”.
- The island: a post ticks while you stand by it, and a count wakes it; the finger stays the main
  way.
- sonido-theory: the same chooser as shape 1, matched first against pulses sounding near you, then
  against the open lattice.
- The songbook's knot page shows both ways in.
- Later: trouble anywhere can be met in pitch, in time, or both. Past the lake a count is the
  one-note song, and the river can read it.

**Where it pulls against the direction.**

- content/knots.toml says knots “are what makes keeping time hard enough to be worth doing”. Tapping
  four against three is keeping time, and it is hard, but the chord path could go unused, or the
  count could make knots trivial. The two ways differ in fullness, not speed, and both together is
  best.
- The direction says: “A thing in this world answers the chord that is under it now. It does not
  answer a timer.” A pulse Drip keeps is a state like the chord, and it stops when he lets go. It
  must never become a clock of its own.
- “put a finger down, call it home” is the poem's own line. The count stays beside it and never
  replaces it.
- Twelve posts ticking would be twelve metronomes (“after five minutes of non-stop metronome it
  becomes a chore”), so a post ticks only while you stand by it.
- After his first play Morgan said: “let's make it intuitive and not hard”. Every count here has
  another way round it, and none is required.
- Things nodding across the whole Garden could crowd the picture and the one speaker, so only a
  patch round Hum answers.

**The smallest first experiment.**

F's knot alone, at dusk. When Drip keeps a counted pulse equal to its four for three, and Morgan's
presses land near its ticks, it falls in at its next meeting with the day. The chord way stays as
built. Morgan plays dusk twice, once only tapping and once only with chords. He says which felt like
meeting something, and whether the count taught him which knot was which.

Grew from: pitch: A thing's time is its name; world: Four taps are a note; world: Meet it in time;
engine: Tap an interval (time calls harmony); pocket: Hum along; pocket: Your count is an interval.

### 3. The count carries the day (and the literal reading, on the bench)

**As a player.**

A later day in C, in the Garden. Hum's voice has the seventh, and with it the wheel can carry the
day. You have learned that a count of about 92 wakes Drip on the lean's pulse.

1. You count 92 at home. Drip comes in on the one, three to every two of the day's beats.
2. You keep going: four more presses, each on one of his ticks. With each one, the six lit cells of
   the wheel round your feet lean a little sharpward, the way they slide when the wheel carries the
   day. You can see it coming.
3. At the next meeting, every second beat of the day, the world turns. The day's pulse is now 91.98:
   what were triplets are now the beat, and the groove feels like itself, only quicker. The day is
   G's. The lit cells slide one step sharpward, the rooms ring in G, and the Garden, home a moment
   ago, floats under the new day at two for its three. Drip sleeps: the new day is what he was
   ticking, and nothing pulls.
4. Count the lift's pulse, about 82, and carry it: the dotted eighth becomes the beat, and the day
   moves a fifth flatward, to F at 81.76.
5. Count the lean in double time, 184, and carry it: it is the same carry, because octaves are one
   pulse.

When it goes wrong:
- You stop after the first four. You have only counted, as in shape 1: Drip ticks a phrase and
  sleeps, and nothing is carried.
- A press off his ticks during the carrying bar breaks the carry. The cells lean back, nothing
  moves, and you begin again.
- A far pulse, such as E-flat's 72.68, pressed on: nothing carries. A day moves one cell at a time,
  as the wheel's carry does.
- A carry you didn't mean: carry back with the other pulse, or wait for the island.

Twelve carries. Go sharpward round the whole lake in one long day and you come back to C's cell with
the day at 62.16, not 61.32. That is 1.36% fast, each beat 13 ms shorter. At the spigot the Garden's
own drops, still on 61.32, and your carried pulse slide through each other once every 72 s. You are
home, and in another garden: the comma heard as time, with no sour note in it.

With JJ on the cable it becomes a game on the island at night. You trade fours, and each of you
counts the next four bars in at three over the last one's two. Your tempos walk round the lake:
91.98, 68.98, 103.48, 77.61, and on. After twelve trades you are home, 13 ms a beat fast. Then there
are three things you can do: one of you claps and both snap back (the click); you each keep your own
(everyone in their own time); or you hold one tempo between you, with one of you sitting 13 ms
behind the other (a pocket). Which of those are endings stays Morgan's. Here it is a game.

The literal reading, as a bench switch. In Gameguy, Drip's tempo was the game's tempo. If “Drip's
tempo” meant the world's beat, this switch makes a count at home call the day's pulse home. From the
one after your four, the drops, the judging of strokes, the knots and the night's song all run on
your count, snapped to the day's six pulses or kept exact. The chords stay C's, and the morning's
post brings back the day's own pulse. Count 72 and the whole Garden runs on 72: the lean ticks 108,
the lift 96, and E minor exactly 90. Both tempos your hands liked live in one day, a pure third
apart.

**Why it is strong here.**

It is the one way the world's beat can follow a count without breaking the law, because the law
moves with it. The pulse is the day's note, so carrying the pulse a fifth carries the key a fifth.
The lean's beat, 0.6523 s, is exactly two thirds of the day's, 0.9785 s. So, here and only because a
beat is a note, a triplet becoming the beat is a modulation to the dominant, and a dotted eighth
becoming the beat is a modulation to the subdominant. Changing the beat and changing the key become
one act.

The game already plans this. It says: “Held on the lift or the lean for a whole bar, it carries the
day there... This comes later, and it is how someone who knows music travels”, and “What grows”
gives carrying the day to the seventh. The count is a road there through time, beside the wheel's
road through harmony. The pulse names the ending's question: “The lake is where the pulses meet...
they never come round together, by the comma.” Twelve carries let a player hear that question as
time, long before the twelfth river.

It also gives a fair test to what Morgan probably pictured first. In Gameguy, Drip's tempo was the
game's (72 or 90 on the bench), and he asked for tempo designed “dynamically and musically”. The
bench switch is the pulse's own “other anchor” (“the day's pulse at 72 with everything else in the
same ratios”) moved into his thumb. It is the only reading that ends the slow-downbeat wait at the
pipe at any tempo.

**What it touches.**

- The engine: the day's origin and beat become the day's state, changed only on a meeting sample. A
  Grid { origin, beat, k0 } lets beat numbers carry on across a change, so next_drop, next_theme,
  bar_one and the song's bars stay right. Drip's and the knots' meeting points are kept as beat
  numbers.
- Every read of the grid goes through it: nearest_beat, beat_part, is_one, the bar's window, the
  drops, the theme, tick_drip, Knots::come_out and step, the spigot's beat_off, song_from and
  hum_through, and in the program the ripples, the songbook's beat and the bot.
- Nothing already sent can be called back. Sonido's queue has 64 waiting slots and no way to forget,
  and drops are sent a beat early. A change lands on the first beat not yet sent, or Sonido gains a
  forget message.
- The key: opening.rs, knots.rs and garden.rs assume Key::C, and a carried day needs the day's key
  there. Every Sonido message already carries the day's note.
- Hum's body is counted in the day's beat, so on a carried day his jump changes with it, as the
  pulse already implies for every land.
- The pocket's record starts again on a new beat.
- Two consoles: the day's grid is shared world state, carried by whoever carries it, as whoever
  claps sets the one.
- Saves: the day's grid belongs in the dawn save.
- The bench: a switch for the literal reading, and whether it snaps to the day's six pulses.

**Where it pulls against the direction.**

- The pulse says: “It never moves under you. That is what lets a pocket exist.” Here it moves, but
  only when you carry it, on a meeting, one lattice step at a time. The literal switch moves it
  anywhere.
- “The island is where you call the day home.” Carrying mid-day weakens the morning's choice, as the
  wheel's carry already does.
- The literal switch costs “the tick is the note”: 72 a minute is 307.2 Hz, which is no note of the
  day. And in his opening the drops fall at the day's pulse before any press (“then another, and
  another”), so a count can never retune them.
- A small press gives a very large answer: the whole land changes. The carrying bar must be
  deliberate, and must show itself (the cells leaning) before it lands.
- The pulse says: “Seventy-two has no place among the Garden's own numbers”. The carry by the law
  never reaches 72; only the switch does.
- It belongs late in the game, with the seventh. The first evening meets only the switch, on the
  bench.

**The smallest first experiment.**

On the bench, in the Garden: count the lean, press on Drip's ticks for one bar, and at the next
meeting the day's pulse becomes 91.98. Only the pulse changes: the drops at the pipe, the judging of
strokes and Drip all take it, and the chords stay C's for the test. Morgan works the pipe once at
61.32 and once carried to 91.98. He says whether the moment the triplets become the beat lands, and
whether a Garden at 91.98 is the 90 his hands liked.

Grew from: pitch: The count carries the day; drip: Call the pulse home; engine: The day goes where
you tap (the literal one, and the deep one); pocket: Count him in (the world following the count);
world: Tempos are places; together: Trading counts round the lake.

### 4. Where you sit: a count at his tempo sets your pocket

**As a player.**

On the lean. Drip is awake, ticking three against the day's two.

1. You hum four short notes along with him. Without thinking about it, each comes a hair after his
   tick, about 40 ms behind. You lay back.
2. In the ring at Hum's feet his ticks show as marks and your hums as beads, each bead just after
   its mark.
3. On your fourth hum, his next tick slides 20 ms toward you, halfway. The flam between you narrows.
4. Four more, still behind, and he slides another 10 ms. By the third count his tick and your hum
   land together and fuse into one solid, louder sound. His ring stops flickering and goes thin and
   bright.
5. In the ring at Hum's feet the day's own beat now comes a hair before his tick. That small, steady
   gap is your pocket, and you can see it.
6. Nothing else has moved. At the pipe the drops fall on the day's beat and you sit 40 ms behind
   them. Strokes that sit there with you ring heavier and sweeter (the depths: “Behind it sinks
   in”). Count ahead of him instead and he slides earlier, and everything gets a little more forward
   (“Ahead of the beat pushes”).
7. Turn it around. Count four on his off-beats, half a gap away (0.33 s at the lean's pulse). That
   isn't a pocket, it's the beat turned around: the one moves to your presses, and what was lifting
   now lands.
8. Swing. Press on his ticks and on the “ands” between them, long then short. After two pairs he
   places his own “ands” late by the same amount and swings with you.
9. At night the river sings your day back with each chord coming in where you sat that day. The next
   morning Drip starts where you left him and eases back toward the grid over the day, unless you
   keep him there.

When it goes wrong:
- Exactly on the grid: nothing moves. He nods.
- Uneven, scattered 50 ms either side: his ring widens and softens, and he stays near the grid until
  you steady.
- Way off: more than a quarter of his gap from his tick, and not near the half. Those presses are
  not with him and don't pull him.
- Early out of habit, as most people land against a click: he moves only part of the way, and never
  more than an eighth of a beat from the grid, so the two of you can't chase each other off it.
- A count at a new tempo is a new count (shape 1), not a sitting.

**Why it is strong here.**

Morgan put the pocket in capitals: “RHYTHM & NUANCE OF THE POCKET?”. He also held back on his own
opening, “not even sure i like it until we fully explore how cool the ‘pocket’ and rhythm can be in
this game”. The depths wrote what the pocket should be, and nobody has built it: “A pocket has a
centre and a width... Where you sit changes what you are. Ahead of the beat pushes... Behind it
sinks in... the band moves to sit with you. Swing is one more thing your hands set... Keep them late
by the same amount and Drip starts to swing with you.” The engine's part 14 says: “The pocket is
kept there: where the player's presses keep falling, and how steadily.” And the clap's old line:
“clap on the off-beat, and everything that was lifting is now landing.”

It falls out of the count. A count at the tempo Drip already has is not a new tempo, so it says the
only other thing four presses can say: where. It is also a calibration with no menu. Each player's
own lead or lag, and the delays of the speaker and the screen, are taken up in the world, as long as
the windows sit with him. The size is right: the comma at the day's pulse is 13.35 ms of a beat, and
Morgan's own breaths on the page toy landed 8 and 9 ms from the tick.

**What it touches.**

- Drip gains a place: an offset from the day's beat, and a spread, read from R2's and R1's press
  stamps. He moves half the way toward your place each count and eases back over a day.
- The windows that judge presses (0.2 s in the opening's bar, 0.22 s at the pipe, narrowed by knots)
  can centre on the grid or on Drip's place: a bench switch. At his place the world rewards your
  feel (the depths: “Neither is wrong”).
- The rut (the depths: “a rut wears in round Drip's tick where your marks fall”) gets its centre
  from presses.
- The one becomes one number. Today it is counted three ways: the drops' next_drop % 4 from the
  origin, Drip's bar_one (set by the bar of calls or by his joining), and the knots' and the song's
  div_ceil(4) from the origin. A count that turns the beat around needs one is_one that all of them
  read.
- Turning it around moves the grid half a beat. It lands after the last beat already sent, or Sonido
  gains a forget message.
- Yesterday keeps the day's mean offset and swing, for the night's eight bars and the cave's pools.
- Light: two rings, the grid's at Hum's feet and Drip's on his head, with the gap between them
  drawn. The width of his ring is your spread.

**Where it pulls against the direction.**

- “It never moves under you”: Drip's tick moves, by an eighth of a beat at most and only when you
  count; the day's beat doesn't.
- The depths: “A pocket is the small steady difference from the grid.” If Drip and the windows sit
  where you sit, the grid must stay visible somewhere (the ring at Hum's feet, the drops, a knot),
  or the difference can't be seen or heard.
- The depths' rut is the slow, worn-in form of the same thing. This may make it redundant, or be how
  it is first felt.
- “Nobody is told they missed.” A drawn gap can read as a score. It has to look like a place, not a
  grade.
- The delay of the black's speaker is not measured. If a tick sounds a few ms after it is scheduled,
  everyone seems to sit behind by that much, so measure it before trusting any pocket.
- Swing read from presses is easy to get wrong: a player who drags every other press is not
  swinging.

**The smallest first experiment.**

First, nothing is built: read the takes Morgan already makes. A take is only the hands, and every R1
and R2 press is stamped. So each press's offset from the nearest beat or tick gives his own pocket's
centre and width on the black, measured.

Then, on the lean only: four presses at Drip's tempo slide his tick halfway to their mean offset, by
an eighth of a beat at most. Drip's marks and Morgan's beads show in the ring at Hum's feet. He lays
back on purpose, then pushes, then plays loose, and says whether the slide feels like Drip sitting
with him or like a wobbly metronome.

Grew from: pocket: Sit with me; drip: Where you sit; pitch: Drawn in, not snapped: the remainder is
your pocket; engine: Count him in (the one is yours); engine: Wake him with four (the pocket kept
from presses).

### 5. Two counts make a treaty

**As a player.**

A dusk after the water has come, so the third is open. The black and the purple are on the cable,
with the black hosting. JJ has come through into your lake: one world, two Hums. In this version the
knot under home ticks two pulses, one for each strand: its C ticks four while its E ticks five,
61.32 against 76.65.

1. You count four on R2, about a second apart. On the one after your fourth tap your Drip opens his
   eyes and ticks your count, drawn onto the day's 61.32.
2. JJ counts four, quicker: 77. A figure of light draws itself between your two Hums, its loops
   counting five one way and four the other. It turns slowly, because 77 isn't quite five to your
   four. Over a bar his pulse settles onto 76.65. The figure stops turning and stands still: the
   treaty is struck. Once a bar your fourth tick and his fifth land together, and you hear one
   double tick.
3. You both walk to the knot. Near it, its C strand takes up your pulse and its E strand his. Each
   stops tripping and lights up in its player's colour.
4. On the next tick where your pulses meet, the knot falls in: its strands ring as one chord and the
   groove deepens.
5. If either of you claps first, the clap is the one, wherever it lands, and both pulses start again
   from it. The count sets how fast; the clap sets where.
6. Two counts that are neither of them the day's can still strike a treaty with each other. You
   count 101 and he counts 75, a hair from four to three, and each of you gives half the difference
   until the figure stands still.

When it goes wrong:
- Uneven taps are four short hums, and they rang. Nothing else happens, and nobody is told they
  missed.
- JJ counts 84, near no simple ratio with yours. His stays exactly 84. The figure keeps turning,
  your ticks and his blur into flams, drift apart and come back, and the knot stays tangled. Either
  of you can count again at any time.
- He counts exactly your tempo. The figure is a still ring: the unison, the grid. The knot doesn't
  move for a unison; it wants its own ratio.
- The cable comes out. His Hum turns blue in your lake, finishes its phrase and waits, humming. His
  pulse goes on ticking from your console, so you can still finish the knot.

Drip's seat. The purple plays Drip instead of a second Hum, and R2 is nearly the whole instrument.
Four taps count Drip in. After that, each tap is one of Drip's ticks. Between taps the game keeps
the time of the last four, and each new tap pulls the next tick halfway to it, so a missed tap never
stops him dead. How long a tap is held is how loud it is: a long press on the one is an accent, a
flick is a ghost note. While someone sits in the seat, your strokes at the pipe are judged on their
ticks. When they push, the Garden quickens. When they lay back, it settles. When they stop, Drip
carries the last count for two bars and dozes, and the world goes back to the day's pulse. If a
child taps fast and wild, the first four even taps become the count, and nothing breaks.

Alone, an echo stands in, by together.md's rule. Stand by the knot, count its C strand's time and
leave it ticking there; then walk round to its E strand and take that one yourself. Or hand the
console to whoever is beside you for four taps, and play the evening in their time. The game doesn't
know it was someone else, and doesn't need to.

**Why it is strong here.**

The game is called Treaty, and here two pulses meet the way the name means. The rule already exists
for the one: experience-fixes 10 says “The clap is the one, wherever it lands. Whoever claps sets
the downbeat.” The count does the same for speed: whoever counts sets the tempo. The game says “Each
of you is the third the other can't make”, which in time is five against four. together.md says:
“One strand each. A knot is two strands that stumble. Each takes one, and you strike together on the
beat they share.” It also offers “Two seats: a second Hum, or Drip”, the second for “a parent with a
child, for someone who has never held a controller”, where “Drip's player keeps the time”. Morgan's
complaint about the metronome, “the static speed and dynamic and volume and presence”, is answered
most fully by a metronome that is a person: it breathes, pushes, lays back and stops.

It keeps Morgan's rule: “we can't count on two unconnected console's speakers or two untrained
people's ears to carry the weight of the multiplayer experience”. It rests on the cable's one clock,
so a ratio is exact. By ear without the cable it is a curiosity, and nothing depends on it. It is
JJ's way in, and he is the second person the game is for.

**What it touches.**

- Engine part 16 says: “Hum is a record, and there can be two.” Each Hum record gains a count: a
  ratio and a meeting sample once settled, and samples per beat and a start before that. In lockstep
  the hands already cross the cable (24 bytes a step, together.md), so both consoles work out the
  same ratio with nothing more sent. The host's one sound clock keeps it exact; two crystals 50
  parts per million apart would drift about 60 ms in twenty minutes.
- Knots need a pulse per strand (today one per knot, all on C6) and a way to be held by a count: a
  second way to fall in, beside the chord.
- Light: the figure is a Lissajous curve in lines of light, a few hundred segments; the black's line
  bench drew 29,996 lines in 13.68 ms. It is the engine's own row: “how its pulse falls against
  Hum's | two rhythms meeting | two figures meeting”.
- Drip's seat makes Drip a record with hands. While someone sits in it, nearest_beat and beat_part
  ask his running grid.
- The pull between two counts is the same reach rule as shape 1, applied between players instead of
  against the day.
- Accord has no link yet. Only the black can host, and hosting needs its 5 V switched on, which
  needs Morgan's word each time and must never happen with a computer on that port.

**Where it pulls against the direction.**

- “It never moves under you”: the day's pulse doesn't. Each count is a pulse over it, and a settling
  count moves for a bar by up to its reach.
- “Drip (the last of his kind now)”: on two consoles there are two Drips, or a person in the seat
  inside the one Drip. What that means is Morgan's.
- together.md left “Is a visit what you meant?” and “Drip's seat: in or out?” open for him.
- The person in the seat can make the Hum player's timing trivial by tapping along with the strokes.
  In a calm game that is a gift, but it can also empty the pipe of what the first evening is about.
- Two counts, the day, three knots and Drip all at once may crowd one small speaker; the mix will
  have to thin them.
- People tapping along with a sound land a little ahead of it (general knowledge), so a count that
  follows a strand starts early. The settling has to move where the ticks fall as well as their
  speed.
- How finely the shoulder buttons are timed is still unmeasured (road step 1.22).

**The smallest first experiment.**

On the black alone, no cable. The knot under home with two strands ticking their own pulses (C four,
E five), and the figure of light between Hum and the knot. Morgan's count takes one strand. A count
of his from a minute earlier, played back as an echo, takes the other. The figure turns until the
two settle and stands still when they do, and the knot falls in at their next meeting. Then the
cable, for an evening with JJ.

Grew from: together: The treaty in time; together: Drip's seat, with a person in it; together: Hand
the count over; together: Leave it ticking; pitch: The Seam's Metronome: the treaty in time (each
gives half); drip: Drip and the Metronome (two counts on two consoles).

## The numbers

I recomputed every figure here today with exact arithmetic, run inline. I did not run the game or
cargo. The law: a pulse a minute = hertz × 60 / 256.

THE DAY (C4 = 261.63 Hz): 61.3195 a minute; a beat of 0.97848 s, which is 46,967.09 samples at 48
kHz (the build keeps 46,967).

chord | ratio | a minute | one tick | meets the day every
home, C | 1/1 | 61.32 | 0.978 s | beat
the lift, F | 4/3 | 81.76 | 0.734 s | 3 beats, 2.94 s
the lean, G (Drip's own) | 3/2 | 91.98 | 0.652 s | 2 beats, 1.96 s
E minor | 5/4 | 76.65 | 0.783 s | 4 beats, 3.91 s
A minor (the cave) | 5/3 | 102.20 | 0.587 s | 3 beats, 2.94 s
D minor | 10/9 | 68.13 | 0.881 s | 9 beats, 8.81 s
the low seventh | 7/4 | 107.31 | 0.559 s | 4 beats, 3.91 s

REGISTERS of the day's pulse (one pulse in other octaves):
- ×1/2 = 30.66
- ×3/4 = 45.99 (the lean in half time)
- ×1 = 61.32
- ×2 = 122.64 (halves; Hum's walk)
- ×3 = 183.96 (thirds; the lean doubled; Hum's run)
- ×4 = 245.28 (quarters: the 1-ee-and-uh)
The line between a pulse and its double is √2 times it. For the day's pulse that is 86.72, the
equal-tempered tritone, which lies 11.73 cents from each of the Seam's two pulses.

THE LANDS (pulse a minute; for land B, “meets the Garden every N beats” is the ratio's denominator):
C 61.32 | G 91.98 | D 68.98 (9/8, every 8 beats) | A 103.48 (27/16, 16) | E 77.61 (81/64, 64 beats,
1.04 min) | B 116.41 (243/128, 128) | F♯ 87.31 (729/512, 512 beats, 8.35 min) | F 81.76 | B♭ 109.01
(16/9, 9) | E♭ 72.68 (32/27, 27) | A♭ 96.90 (128/81, 81) | D♭ 64.60 (256/243, 243) | G♭ 86.13
(1024/729, 729 beats, 11.89 min).

HIS BENCH TEMPOS:
- 72 → 307.20 Hz, 277.98 cents over the day. Nearest ratios: 7/6 at 71.54 (+0.64%), 32/27 at 72.68
  (−0.93%), 6/5 at 73.58 (−2.15%), 9/8 at 68.98 (+4.37%), 10/9 at 68.13 (+5.68%).
- 90 → 384.00 Hz, 664.29 cents. Nearest ratio: 3/2 at 91.98 (−2.15%).
- 90/72 = 5/4 exactly. Both sit 37.66 cents (2.15%) under 6/5 and 3/2 because they are exactly 6/5
  and 3/2 of 60, and 60 a minute is C at 256 Hz. With C at 256 Hz, 60 : 72 : 90 = 10 : 12 : 15.

REACHES. These are my first guesses, for the bench. Where two overlap, the simpler ratio wins.
- the day and its octaves ±3% (59.48 to 63.16)
- 3/2 ±2.5% (89.68 to 94.28)
- 4/3 ±2% (80.12 to 83.39)
- the fives, once the third is found, ±1.6% (5/4 75.42 to 77.88; 6/5 72.41 to 74.76; 5/3 100.56 to
  103.84)
- 9/8 and 16/9 ±1%
- the sevens, once the seventh is found, ±1% (7/6 70.82 to 72.25)
- far ratios of fifths ±0.5% (32/27 72.31 to 73.04)
So 90 settles on 91.98; 120 on 122.64; 77 on 76.65 once the third is found; 72 only on 7/6, once the
seventh is found; 100 is kept as counted.

HOW STEADY FOUR PRESSES ARE. The tempo is the least-squares fit of the four press times. Its error =
s ÷ (gap × √5), where s is how far each press strays.
tempo | s = 10 ms | 20 ms | 30 ms | 40 ms
61.32 | 0.46% | 0.91% | 1.37% | 1.83%
91.98 | 0.69% | 1.37% | 2.06% | 2.74%
122.64 | 0.91% | 1.83% | 2.74% | 3.66%
Sixteen presses at 20 ms: 0.11%. The machine's grain: 2.67 ms, 0.27% of a beat.
For scale:
- an equal-tempered semitone of tempo is 5.95%;
- the Pythagorean comma is 1.364% (13.35 ms of the day's beat);
- the syntonic comma is 1.25%;
- the closest pair of the day's six pulses, E minor and the lift, are 6.67% apart. A count right
  between them is heard as the wrong one 0.5% of the time at s = 20 ms, and 6.4% of the time at 30
  ms.

DRIFT. A count of f against p ticks to q of the day's beats comes round every 1/|q·f − p·f0| s (f
and f0 in beats a second):
- 90 against 3/2: every 15.2 s (and it slips a whole tick against 91.98 every 30.3 s);
- 80 against 4/3: 11.4 s;
- 64 against 1/1: 22.4 s;
- 72 against 7/6: 21.7 s; against 6/5: 7.6 s.

THE PIPE. Its window, 0.22 s, is 22.5% of the day's beat each side. The same share is 0.110 s in
double time and 0.147 s at the lean's pulse. Morgan found 0.15 s hard at the day's beat, which is
15%.

THE COMMA IN TIME. 87.31 against 86.13 is 531441/524288 = 1.013643 (23.460 cents). They meet every
73.3 beats, 51.06 s. 86.72 meets 87.31 every 101.8 s. Twelve carries sharpward go 61.32, 91.98,
68.98, 103.48, 77.61, 116.41, 87.31, 65.48, 98.22, 73.67, 110.50, 82.87, 62.16. That ends home
1.3643% fast, each beat 13.17 ms shorter, meeting the day's pulse every 71.7 s. An equal-tempered
fifth against a pure one: 1.96 cents, so 885 beats to slip a whole beat.

LENGTHS. A bar of four lasts 240/T s: 3.914 s at 61.32, 2.609 s at 91.98, 1.957 s at 122.64. The
night's song, 34 beats, lasts 33.27 s at the day's pulse and 16.63 s in double time.

CORRECTIONS I MADE TO THE EXPLORERS. I checked their arithmetic and theory; these needed fixing.
1. World, “Instruments that take a tap”, the relay. Clicks fuse into a buzz between the fourth
   doubling (16.35 a second) and the fifth (32.70), not between the fifth and sixth. Middle C takes
   eight doublings, so if the first relay clicks the pulse itself, the eighth relay sings C3 (130.81
   Hz) and the ninth sings C4.
2. World, “The spigot keeps your pace”. The lift's pace only knocks, but not because F is “a note
   below”: F4 is 8/3 of the pipe's C3, so it is above it. The real reason is that no F in any octave
   is a whole multiple of C3. A stopped pipe has odd multiples only; 1, 3, 5, 7 and 9 fold to the
   paces 1, 3/2, 5/4, 7/4 and 9/8. Their table was right; the reason given was not.
3. Pitch, “Four presses are a note”, its risks. An E tick made of fifths does not beat 4 or 8 times
   a second against Hum's fifth overtone. Drip's tick is a pure struck sine (family tone, one
   partial), and Hum's fifth overtone is E6, 1,308.15 Hz. A sine at E4 (331.13 Hz) or E5 (662.25 Hz)
   has nothing near that. 4.09 and 8.18 Hz are only the gaps between the two E4s and between the two
   E5s. With an octave partial, an E5 of fifths would beat 16.35 times a second against E6 (1,324.50
   against 1,308.15 Hz). That the two Es disagree still stands.
4. Drip, “He tunes it”. It says “Count 72 now and he falls, by a hair, to D minor's 68.13”. The hair
   is how far 72 sits under the midpoint (72.27) between D minor's and E minor's pulses; the fall
   itself is 5.7%. And that idea's own lock set opens 6/5 with the third, which is nearer to 72
   (2.15%).
5. Engine, “Twice as fast” and “The day goes where you tap”. The build's beat is 46,967 samples
   (46,967.09 truncated), not 46,966. And “short press only cannot be judged until a release stamp
   is added” is too strong. The kernel already stamps every let-go (accord/plat/src/presses.rs), and
   the step that takes it is within 16.7 ms, which is plenty to tell a tap from a 0.4 s line. Only
   Hands does not carry the stamp yet.
6. Engine, “Tap an interval”. An 800-sample step at each end of three beats moves a reading by up to
   1.1% at the day's pulse, but by up to 1.9% at A minor's 102.20. Live presses carry the kernel's
   stamps, so this affects only scripted takes and the bot.
7. Pocket, “Double time, half time”. Seven registers have six edges between them; the missing one,
   between 30.66 and 45.99, is 37.55. The worst rounding is at 75.10: 22.5% over 61.32 or 18.4%
   under 91.98, which is the same ratio, √1.5, either way.
8. Together, “Trading counts round the lake”. After twelve trades each beat is 13.17 ms shorter;
   13.35 ms is the same comma measured in the day's beat. And in “The treaty in time”, 70 against
   61.32 is not near no simple ratio once the sevens are open: it is 0.11% under 8/7 (70.08).
9. Pitch, “A thing's time is its name”. The island has twelve posts, one per land, so the Seam is
   one post answering to both its pulses, not two posts.

## His to decide

- What you meant by “Drip's tempo”. I built the shapes on Drip alone, over a day whose pulse never
  moves, because that keeps your pocket and the drops in your opening. The world follows only in
  register (double time at the pipe) and, later in the game, by carrying the day a fifth. If you
  pictured the whole Garden at your count, the way Drip's tempo was the game's tempo in Gameguy,
  that is shape 3's bench switch, and one evening will tell your hands.
- Whether Drip takes your count exactly or settles onto the world's nearest pulse. I chose settling,
  within a reach that is never more than 3%: 90 becomes his own 91.98 within a bar, and 72 stays
  yours until Hum has the seventh. Only your ear can say whether settling sounds like being listened
  to or being corrected. It is a switch.
- Whether the Garden's C moves from 261.63 Hz to 256 Hz. The day's pulse would be exactly 60, one
  beat a second, and your 72 and 90 would be exactly its minor third and its lean (10 : 12 : 15).
  Every interval stays the same. Every pitch is 37.66 cents lower, a little further under the
  speaker's 400 Hz floor.
- Every word Drip says when he is counted in, or when he can't hear a count, and whether he says
  anything at all. How he takes being counted (glad to be led, teasing, put out) is his character,
  and yours.
- Whether your opening ever teaches the count. I left it exactly as you told it: nothing is read as
  a count before the page stands, and Drip first hears one in the Garden, riding on your head.
- Whether a count may set the one. The direction gives that job to the clap, and the clap (L1 and R1
  together) has been undecided since L1 began stepping the chord.
- Drip's seat: may another person play Drip? And on two consoles, is the other world's Drip a second
  “last of his kind”? What happens when two last drops hear each other is story, and yours.
- For you and JJ: may a land's unfinished phrase contain a count, a pulse to keep rather than notes
  to sound?
- Whether two players may meet the three things at the gap (the click, everyone in their own time, a
  pocket held with someone) by trading counts on the island before the ending, or whether the ending
  should be the first time anyone meets them.

## The first experiment, as the weave would build it

Build shape 1, “Count him in”, at home and at the pipe, with a log, before anything else rests on a
count. It is your sentence in its plainest form, and every other shape stands on what it measures in
your hands.

What goes in:
- A count reader in accord-world. It is fed by R2's press stamps (Hands::hum_at, read from the
  kernel before every 2.67 ms buffer) and by the step that takes each let-go. A tap is let go within
  0.4 s, the same line as your pedal's HOLD_MS. Four taps make a count when the gaps are 0.2 to 2 s
  and each is within 15% of their middle one. The tempo is the least-squares fit of the four press
  times. Counts are read in the Garden only: never before the page stands, never at the pipe's last
  stroke.
- In sonido-theory's pulse module, a chooser. It takes a tempo and what Hum's voice has opened, and
  gives the pulse of the day the count settles on (ratio and octave), or none. It is tested on every
  border and on 61, 72, 90, 120 and 184.
- Drip. He listens (a lift of the head, a trying tick, predicted ticks, a squat, a hop), comes in on
  the one after the fourth tap with a splash ring, ticks the count for a phrase, then thins and
  sleeps. tick_drip takes the counted ratio times a power of two, starts it on its own one instead
  of waiting for a meeting with the day, and has a free period for a count Drip keeps exactly.
- Light: a ring from Hum's feet for every tap, and the day's beat breathing in the ring at Hum's
  feet while Drip holds a count.
- Two switches on the bench. First, how a count is heard: exactly; drawn onto the day's nearest
  pulse within reach, in the register counted; or the day's octaves only. Second, whether the pipe's
  drops follow Drip when he keeps the day's pulse in another register, with strokes judged on them
  at the same share of a tick.
- The log: every R2 press; each count's four stamps, gaps, tempo, spread and what it became; every
  stroke's offset from what judged it; and the frame time, as for every change on the black.

What Morgan does. At home he counts the drops' own tempo, then 90, then 72, then about 120, then
184, plus one uneven on purpose. At dusk he works the pipe to the water twice: once on the day's
beat, and once after counting double time. Then he plays an evening with no counting at all.

What to listen and look for in his hands:
1. The one. Does Drip's first tick land where his thumb expected the fifth tap, fused with the count
   in his head, or as a flam? That is the whole gesture.
2. The settling. On “drawn in”, does he notice 90 easing to 91.98? If not, the world's pulses cost
   nothing. If he hears Drip correcting him, exact wins.
3. 72 kept exactly. Does it feel like his 72, or like a Drip who has lost the day?
4. The pipe in double time. Does his thumb stop waiting? The log's stroke offsets, compared with the
   evening on the day's beat, say whether more strokes land. He says whether 0.11 s felt like 0.22 s
   does now.
5. The fade. Does Drip putting himself away feel like a tool set down, or like help taken away?
6. Accidents. Every count the log shows that he didn't mean, and how many tries each meant count
   took.
7. His spread. The gaps in the log give his real steadiness on the black's shoulder button. That
   sets the 15% and the reaches before anything else rests on them. The log also shows the first
   tempo his hands go to when nobody asks.
8. The eye. He said Drip awake against asleep is “not that big of a difference”. Can he see the
   rings and Drip's hop at Hum's size?

If he says the whole Garden should run at his count, shape 3's bench switch is the next build.

## Wild, for the notebook

- The Seam's Metronome: the treaty in time. Under the Seam's Piano hangs the one thing in the world
  that takes a count exactly and holds it, with no settling, no drift and no delight. Afterwards,
  the Shelf's clocks could lend that to the rest of the world: “a tick that can be moved”. Left
  alone, the Metronome ticks 86.72, which is √2 times the day's pulse, the equal-tempered tritone.
  That lies between the Seam's two pure pulses, 87.31 and 86.13, which slide through each other
  every 51 s, and each time they meet the Metronome is on the “and” between them. Drawn together,
  each giving half, the two pure pulses lock on its 86.72. The treaty is where two equals meet when
  each gives up half the comma. Freeze it, keep everything pure, or hold it with someone: the
  depths' three things at the gap, heard as tempo. (pitch, world, drip)
- Hear a tempo become a note. At the Chrome Nave's relay, or at the Metronome, your count is played
  back doubled again and again. Between the fourth doubling (16.35 a second) and the fifth (32.70),
  the ticks fuse into a buzz. At the eighth doubling a count of the day's pulse is middle C, 261.63
  Hz. A count of 72 ends on 307.2 Hz, in tune with nothing of the day, and you hear why the world
  reads a count as the nearest note. On the speaker the low steps are carried by the clicks' upper
  partials. (world, pocket)
- Drip sings what he ticks. Count him in and hum, and he sings Hum's note times your count over the
  day's pulse. Count the lean and he sings the fifth. Count 41 and he sings the F a fifth under you.
  The low note made by the difference between the two voices (Sonido already adds it) is the beat
  where the two pulses meet, 256 times faster: for three against two that is C3, 130.81 Hz, exactly
  392.44 − 261.63. An interval is two speeds. His fifth stays his home note whenever he sleeps.
  (pitch)
- The pipe's ladder in time. The spigot is a stopped pipe. Its overtones 1, 3, 5, 7 and 9, slowed
  eight octaves and folded, are the paces 1, 3/2, 5/4, 7/4 and 9/8. So each rung of its ladder could
  be worked at its own pace: the root on the day's beat, the twelfth on the lean's. Inside the pipe,
  the pace you keep would choose the standing wave. Its still points, at 2k/n of the length from the
  closed end, are the floor: the twelfth's at 0 and 2/3, the third's at 0, 2/5 and 4/5. You change
  pace to climb out. (world)
- Echoes, loops and bells that take a count. The Cistern's echo can be set by a count. Three
  quarters of a beat late, it repeats four for three, the lift in time: the guitarist's
  dotted-eighth delay is the lift. Two thirds of a beat late, it is the lean. The Looper's bar is
  set by four taps, with long-short taps heard as a shuffle. The Belfry's bell-flowers are pushed on
  their swing until they go right round; a bell a fifth faster hangs 4/9 as long. (world, pocket)
- Your verse at a post's pulse is your verse on that post's day. Played r times as fast, every pitch
  and every pulse is multiplied by r, and a day's pulse is its note. So a verse in C at 61.32,
  played at 91.98, is exactly that verse on a day in G (and C major at 5/3 is A major, not A minor).
  Tap a post's pulse on the island and hear tomorrow before you choose it. At night the river can
  sing the day in double time with every note the same, 16.6 s instead of 33.3 s. The songbook
  writes a verse's tempo over its line, and walking the island joins verses at different tempos by
  changing the beat. (world, together)
- Leave it ticking. Counts left on things make a band of pulses. Three stones at 4, 5 and 6 to a bar
  are the home chord in time (61.32, 76.65, 91.98), meeting once a bar. A minor in time (10 : 12 :
  15) comes round only every ten of A's ticks, which is one way to hear why minor sounds longer and
  more crowded. Machines can walk on three against two. (together; memory-in-rhythm 7 and 9)
- The first count sets the Garden's note. A new game asks for nothing and lets the first count a
  player ever makes choose the day's pulse, and the Garden's note with it: 72 a minute would make
  the note 307.20 Hz. It would be a world tuned to the hands that play it. It cuts against the drops
  that fall before any press, so it would have to come first or not at all. The real, smaller form
  is C at 256 Hz: the day one beat a second. (pitch, engine)
- A count leaves the handheld. As a few bytes on the card, a count is a letter: JJ's tempo as a
  light on your island that ticks when you walk near it. Through the black's USB host (its kernel
  has USB MIDI built in) a count could go out as MIDI clock to a drum machine in the room, the way
  your pedal's FS2 sets its delay. This has never been tried, and the port's 5 V needs your word
  each time. (together)
- “And who are you?”, answered in time. Drip's question gets a bar's rest. The puddle the drops made
  answers the first call four times at their old tempo, which is Hum's own note slowed down. A
  player who answers with a steady count of their own hears Drip's theme come back at their time. It
  changes a scene you told and held, so it is yours alone to want. (pocket)
