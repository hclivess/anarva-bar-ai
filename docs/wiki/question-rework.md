# The question rework (2026-12-24, in progress)

[Back to the tree](index.md) · the rules for engine questions: [engine-questions.md](engine-questions.md)

**State:** on the branch `strip-questions`, not on main and not installed. The installed version (4149e4e) and main still
ask the old way and fail the calls limit in every late game. This page says what was asked for, what was tried, what was
disproved and what is left, so nobody walks the same circle again.

## What the owner asked for

- "2 million walking questions per minute you fucker you said you reworked it!!!" / "265000 motherfucking questions per
  minute" / "you will simply not be sending 400k questions period".
- "can you just fucking completely rework the question system so it doesnt fuck everything up?"
- "The question cuts so far have not brought the totals down enough. BECAUSE YOUVE DONE NOTHING TO REWORK THE SYSTEM"
- "WHY ARE YOU APPLYING FIXES THAT YOU DONT KNOW WHAT THEY DO" / "YOU ACT AS IF THIS CODE OF YOURS IS A BLACK BOX..."
- "WHY DO YOU EVEN HAVE TO TEST THIS. JUST REMOVE ALL QUESTIONS FIRST AND THEN READD THEM ONE BY ONE" / "DO IT NOW"
- "ADD GATES AROUND QUESTIONS"

The limits are the owner's and are not raised: 390 calls a game minute for any one part, 35,000 for all together.

## What a question is

Anything a decision asks to learn how far, how soon or whether there is a way. Almost none of them reach the engine: they
are our own sums over our own map. They cost the same time, so they count the same.

- **Counted:** each place newly measured is one. A kept record fetched once is one, however many places are read off it.
  Weighing a start's legs (`start.legs`) counts one reading a weighing, though it compares many legs.
- **Not counted by anything:** a straight distance measured inside a decision (`Vec3::d2`: 203 places in `econ.rs`, 200 in
  `army.rs`, 124 in `mod.rs`), and in real games the engine's own calls.

## The first way: one question at a time (on main, not enough)

Some twenty commits on main, up to 9a3d5a8, each weigh from the best possible answer down and walk only to what can still
win. `ask.walk`, worst minute / whole game, recorded real games replayed:

| Version | v1a94 | v1a80 |
|---|---|---|
| 3e61df6 | 93,287 / 1,461,417 | 191,437 / 2,216,675 |
| builder split, labs, raider's way, tower sites cut | 91,905 / 1,441,951 | 179,670 / 2,071,939 |
| 4149e4e (it changes orders, so later minutes differ) | 86,193 / 1,547,095 | 171,312 / 2,155,969 |

It trimmed single askers and left what makes them ask: decisions run again with nothing changed.

## The second way: all out, then back one by one (the branch)

A question comes back only with two things named: the decision that goes wrong without it, and the event that makes it ask
again. Without both it stays out.

| Commit | What it does |
|---|---|
| 7ed3cd3 | every walk, arrival and reach question out: straight-line distance instead |
| a5a3500 | first question back: is there a way there at all (`ask.land`). Without it ships were sent for inland trees, and v1a84 made 19,488 metal of ground army that never left its start |
| dc05e91 | their raiders' ways are kept (`WayBook`), followed again when the raider or our buildings change |
| 3edd374 | our raids through their side are kept (`PreyBook`, `Tour`) |
| a7465c3, 4515009 | their fighters count as packs (`Pack`, `RaidWays`), not one by one; the second commit counts look-ups the first had hidden |
| 666e955 | reclaim places measured once by cell; the start's candidate places kept |
| 308a0de | the question gate, hidden sums counted, the raid going on from building to building kept (`Between`) |

The stripped version is not installed as it is: a straight line goes through cliffs.

### Results

Calls a minute as the branch counted them then; practice games in memory, Pinewood Derby, 1v1 as Legion against BARb hard
aggressive, four seeds. "Over" is the number of game minutes over 35,000.

| Version | Seed 1 | Seed 2 | Seed 3 | Seed 4 |
|---|---|---|---|---|
| before the raiders' ways | 10 of 32, worst 91,818 | 15 of 47, 261,179 | 27 of 59, 297,914 | 8 of 42, 91,832 |
| raiders' ways kept | 7 of 21, 91,653 | 15 of 47, 153,254 | 28 of 60, 167,227 | 9 of 43, 91,656 |
| raids and packs kept too | 5 of 32, 91,652 | 7 of 36, 102,223 | 3 of 56, 91,648 | 4 of 39, 91,655 |

**The table reads too low.** Doubled bounds stood in no count. Counted (308a0de), the start alone was about 1,728,000 sums
in the first minute, 1,681,085 of them under no name. Totals from 308a0de on are not to be set against the table.

How the same games ended: practice games, none a win against a real opponent.

| Version | Seed 1 | Seed 2 | Seed 3 | Seed 4 |
|---|---|---|---|---|
| all questions out (7ed3cd3) | lost 30:11 | lost 45:06 | undecided at 60:00 | won 41:00 |
| "a way there at all" back | lost 32:20 | lost 47:15 | lost 59:36 | lost 42:34 |
| ways, raids, packs kept | lost 32:46 | lost 36:50 | lost 56:24 | lost 39:52 |
| 308a0de | lost 46:29 | lost 44:23 | lost 40:45 | lost 31:54 |

It plays no better for asking less. At 10:00 we have 2-6 extractors against BARb's 8-9 and 1-6 constructors against 9-15.

### The start

Every candidate start measured every place again for each walker and each step. Now each way is measured once
(`Legs`, `lens_from`), whoever walks it. The first minute of a practice game: about 1,728,000 to 146,963, still over the
limit. The same start is chosen, at the same value, on all five recorded games replayed. On Mariposa Island and Shore to
Shore other candidates' values moved slightly; the cause was not found when this was written, so it is not committed.

## Disproved, not to be tried again

- One danger map for the side read by every asker, a walk's answer kept by the walker's kind, and the economy forecast
  shared by frame: none brought the totals down.
- Moving a count behind a cache. The number falls and the work stays: hiding, and not allowed.
- Requiring every order to stay identical after a cut. It ruled out the cuts that matter ("dont be so obsessed with equal
  results").
- Reading a cut's effect off a game instead of off the code. A cut is stated first: what asked, why again, what changes.

## The gates around it

- **`question_gate.py`** (branch): a function that says how far or how soon and counts nothing; a question not in
  `tools/questions.json`, or there without its decision or its event. A push that adds one is refused. It fails today,
  honestly, on three with no event: `ask.field`, `ask.land`, `sum.line`.
- **`calls_gate.py`**: the two limits on late games, lost ones included. On the branch it also fails work under no name.

## What is left

1. The start's first minute under 35,000.
2. The largest askers after it: hunts (up to 58,600 a minute), towers (up to 55,982), builders' picks (21-28,000), reclaim,
   the raid's defence, the posts. Each gets a record turned by events, as above.
3. An event for each of the three questions that have none, or they go.
4. A walk round a cliff, if a decision is named that goes wrong without it: distances between map areas, made once at start.
5. The dead code the strip left, and the comments above it.
6. Main, the install, then the real games on Angel Crossing, Salt Reef and Pinewood Derby. No game before that.
