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

### After the gate: rounds, the asking frame, records laid out by place

Still the branch, not installed. "Told" is what the owner was told at the time.

| Step (commit) | What it does |
|---|---|
| 70cc4b4 | builders are decided in rounds, the start is measured once, the gate on asking frames |
| 925c30c | all asking in one shared frame of 30 (`cause::ASK_FRAMES`); events that come between are held until it |
| 4376fd8 near1 | clumps and packs are looked up by place (`Near`), not gone through |
| 9d7da93 | tracing (below), and the advanced lab as a held aim (`[ANV-LABAIM]`) |
| 3aa7a83 near2, near3, crew3 | more lists by place. near2 alone made the total go **up**; crew3, who can help with a job, brought it down |
| 097e57c near4 | hunts and towers search outward from the nearest and stop when nothing further can win |
| be2b8f6 near5, near6 | one record per place (`est/place.rs`): who defends it, what threatens it, how far. Every distance is counted from here on |
| 40a2219 near7 | a raid finds its next building from the nearest (`Left`), instead of measuring all that are left at each step |
| 40a2219 sight1 | what ours see is kept as a grid of 64-elmo squares (`sight.rs`), changed only where a unit crosses a square, instead of every unit against every place |
| ef1a539 near8 | metal spots, extractors, sight, defenders at a post, jammer hits and parked enemies are looked up in squares, the search ending once nothing further can change the answer |
| e9df05f near10 | each fact measured once: a building's edges against its neighbours, lost extractors, starts that are one, an attack's cover, tour guards |
| 52fb614 near11 | a raid's distances kept per pair of places (`Around`, est/prey.rs), shared by every kind and count of ours |
| 4f6c34c near12 | a walk measured once in raids, hunts and scouting; a planned job's walk kept with its plan; a tower kind's sites kept until a building changes |
| 786b3b8 cov1 | the nearest cover kept by the point that asks: only who came or left is measured |
| e6f4756 towmus1 | one list of tower points for every tower kind; the muster measures only ground a fighter came to |
| 6e32fe5 tfight | a tower site's fight kept until the raid, our fighters in time or the towers beside it are others |
| eff42d2 sites3 | where a radar goes, which spots are open and how far our base reaches worked out once for the side; the nearest site first |
| 0a9ffd5 undone2 | a job's danger weighed only while the job is still worth something |
| 2ff97cc walks1 | a walk length kept with the thing it belongs to |
| 39c2755 turn1 | each stop of a raid measured once |
| a17013b keep2 | four repeated measurings kept: extractor spots, walks to work, raid rows, the split's trips |
| 7a3eae1 any1 | a hunt's "is anything of ours nearer" stops at the first found; its two askers named apart |
| cfeedf2 arm1 | who answers a raid is looked for from the raid outwards |
| 028f566 lens1 | each length measured once and handed to all who need it |

**The totals told before near6 were wrong by over 99%.** They counted the named questions only. The plain distances
measured inside our own code stood in no count. The owner: "39.9 million???? hidden???". They are sums in our own code,
not requests to the engine, and they are work all the same.

Two recorded real games replayed to the end of what is given: v1a80 (Comet Catcher Remake, to 31:11) and v1a94 (Pinewood
Derby, to 41:55). "Again" is a question whose answer was asked for before.

| Version | v1a80: distances | its worst minute | v1a94: distances | its worst minute |
|---|---|---|---|---|
| near6 | 327,550,875 | 39,895,840 | 150,808,516 | 7,728,570 |
| near7 | 231,381,378 | 25,518,362 | 114,020,599 | 5,546,933 |
| sight1 | 155,930,246 | 17,388,547 | 51,575,685 | 2,805,161 |
| near8 | 108,384,556 | 13,300,984 | 46,234,537 | 2,456,835 |
| near10 | 92,990,439 | 10,741,047 | 37,448,017 | 2,288,279 |
| near11 | 80,824,871 | 8,485,027 | 36,524,354 | 2,254,525 |
| near12 | 81,654,260 | 8,396,410 | 35,843,574 | 2,274,461 |
| cov1 | 85,922,757 | 8,652,516 | 36,237,549 | 2,021,525 |
| towmus1 | 81,097,690 | 10,000,950 | 35,067,723 | 2,068,593 |
| tfight | 80,913,788 | 8,965,774 | 35,090,607 | 2,113,872 |
| sites3 | 75,279,250 | 7,412,787 | 33,901,868 | 2,090,022 |
| undone2 | 73,578,920 | 6,757,561 | 30,356,829 | 1,982,896 |
| walks1 | 73,166,584 | 6,731,909 | 30,113,248 | 1,968,600 |
| turn1 | 67,761,062 | 6,352,912 | 29,153,764 | 1,915,704 |
| keep2 | 67,623,632 | 6,341,388 | 29,112,140 | 1,914,354 |
| any1 | 66,736,067 | 6,133,490 | 28,996,318 | 1,909,879 |
| arm1 | 66,676,089 | 6,131,159 | 28,971,045 | 1,909,434 |
| lens1 | 66,444,438 | 6,117,185 | 28,869,238 | 1,907,275 |

| Version | v1a80: named questions | again | v1a94: named questions | again |
|---|---|---|---|---|
| first trace | 5,099,568 | 3,398,198 | 4,099,079 | 2,638,938 |
| near2 | 5,483,802 | | 3,016,066 | |
| near3, crew3 | 4,183,210 | | 2,532,854 | |
| near4 | 2,613,549 | | 2,024,125 | |
| near6 | 2,324,637 | | 1,881,843 | |
| near7 | 2,322,714 | | 1,924,494 | |
| sight1 | 2,302,417 | 998,784 | 1,895,161 | 808,218 |
| near8 | 2,302,417 | 998,784 | 1,895,161 | 808,218 |
| near10 | 2,302,417 | 998,784 | 1,895,161 | 808,218 |
| near11 | 2,302,419 | 998,784 | 1,895,163 | 808,220 |
| near12 | 2,086,286 | 884,113 | 1,603,191 | 649,764 |
| cov1 | 2,108,642 | 845,602 | 1,416,496 | 471,007 |
| towmus1 | 1,769,847 | 676,233 | 1,320,148 | 413,244 |
| tfight | 1,750,638 | 672,637 | 1,288,393 | 397,560 |
| sites3 | 1,758,401 | 673,840 | 1,286,869 | 396,036 |
| undone2 | 1,689,592 | 651,962 | 1,156,656 | 356,100 |
| walks1 | 1,478,365 | 491,159 | 1,075,617 | 282,590 |
| turn1 | 1,458,946 | 472,176 | 1,065,228 | 272,636 |
| keep2 | 1,385,909 | 386,191 | 1,043,834 | 246,885 |
| any1 | 1,382,809 | 383,330 | 1,031,080 | 235,825 |
| arm1 | 1,357,549 | 372,111 | 1,024,815 | 234,958 |
| lens1 | 1,218,060 | 249,395 | 978,221 | 186,810 |

The limit is 35,000 a minute. After lens1 the distances break it in 31 of 31 minutes of
v1a80 and 39 of 41 of v1a94 (near11: 31 and 40); the named questions alone in 17 and 2 (near11: 22 and 26).
The live page shows all of this under *Churn* (`tools/question_counts.py`), with lens1's askers by line and by decision.

**lens1: each length measured once and handed to all who need it** (`trip_row`, `line_in`, `rows_turn` in `est/walk.rs`).

- **Decision changed: none.** Counted by line, the repeats were spread thin, but many were one length asked again a few lines
  further on. The rows of lengths kept with a place (keep2) were also let go too early: their clock was the units' updates,
  which move on many times between two rounds. Now a row lasts as long as the army's decision (`REDECIDE_FRAMES`).
- **Who reads a kept row now:** the first guard out of a lab (one length a lab, not one a kind), the scouts' two looks at the
  same places, the raids' and attacks' unseen extractors (from their homes), and the towers (from where the builder stands).
  Two places in `army.rs` measured one length twice in the same step and measure it once.
- Named questions 1,357,549 to 1,218,060 in v1a80 (10.3% fewer) and 1,024,815 to 978,221 in v1a94 (4.5%); repeats 372,111 to
  249,395 and 234,958 to 186,810. All distances only 0.3% and 0.4% fewer. The plan had said 6% and 5%.
- The orders are identical to arm1's in both replays (9,330 and 9,204).
- **When real ways are back** a kept length has to be one per move type, and go when a building closes or opens the way.
- 346 tests pass, two of them new; each was seen failing without its part. 95 lines in and 26 out, tests included. Not
  played, not installed.

**grain1: coarser pieces for far fighters. Tried and taken out** (2026-12-25). The muster measures a length to each 256-elmo
piece of ground our fighters stand on. Counted first, pieces of 256, 512, 768 and 1,024 elmos would need 145,183, 69,431,
42,869 and 31,395 lengths in v1a80, and 22,542, 12,583, 8,319 and 6,571 in v1a94.

- Built with coarser pieces for the far ones: v1a80 fell 1.2% (1,341,311), v1a94 **rose** 4.6% (1,072,402). The muster's own
  line fell 12.6% in v1a80 and rose 12% in v1a94.
- The lengths were a little different, so decisions changed (first at 11:12 and 2:40), and other decisions ask other
  questions. A cut can only be judged cleanly when the answers stay the same.

**arm1: who answers a raid is looked for from the raid outwards** (`Armed` in `brain/mod.rs`; `rescue_target` and `safety`
in `brain/econ.rs`).

- **Decision changed: none.** Two askers measured every armed unit of ours: who already answers the raiders at a building,
  and whether one of ours kills the raiders before a builder dies. Our armed units that move, aircraft and commander too,
  are laid out in squares once a world update, and both askers read outwards from the raid.
- **Showing case:** raiders at several buildings while the army stands elsewhere. **Opposite cases:** a unit hunting one of
  the raiders from far away still counts (read off the hunts), and so does a long-ranged one that has them in range.
- Named questions 1,382,809 to 1,357,549 in v1a80 (1.8% fewer) and 1,031,080 to 1,024,815 in v1a94 (0.6%). The two askers fell
  from 63,554 to 36,794 and from 36,357 to 28,376.
- **Why more is left than hoped:** how far to look is set by our longest range and our fastest unit, so one artillery piece or
  one aircraft widens it for all. And a "no" still measures everyone inside that distance.
- The orders are identical to any1's in both replays (9,330 and 9,204).
- 344 tests pass, one of them new. It was seen failing with a long range left out and with the first in time not taken.
- 113 lines in and 40 out, tests included. Not played, not installed.

**any1: whether anything is nearer, not which is nearest** (`Near::any` in `brain/est/walk.rs`, `hunt` in `brain/army.rs`).

- **Decision changed: none.** A hunt asks whether anything of ours a raider can shoot is nearer to it than its own home.
  The search stops at the first place that qualifies. Before, it measured a whole ring more to put them in order.
- **Showing case:** a raider beside our extractors. **Opposite case:** a raider with nothing of ours nearer than its home:
  the answer is no only after everything in range is measured.
- **The saving is small:** 1,385,909 to 1,382,809 named questions in v1a80 (0.2%), 1,043,834 to 1,031,080 in v1a94 (1.2%).
  Distances 1.3% and 0.4% fewer.
- **The forecast missed.** I put the ceiling at 6% and 4%, all of `hunt.raider`'s share. In v1a80 most raiders are the
  opposite case, which I had not counted first. Count the share of yes answers before building a search that stops at yes.
- The orders are identical to keep2's in both replays (9,330 and 9,204).
- 343 tests pass. The search's test was seen failing with the stop taken out and with it a ring too soon.
- 89 lines in and 42 out, tests included. Not played, not installed.

Named questions a game minute after any1. Over 35,000: 17 of 31 minutes in v1a80, 3 of 41 in v1a94.

- v1a80: 1:101 2:4 3:6 4:14 5:12 6:7 7:10 8:5 9:8 10:10 11:19 12:29 13:44 14:57 15:33 16:28 17:48 18:46 19:27 20:54 21:85 22:67 23:63 24:60 25:82 26:60 27:68 28:65 29:67 30:80 31:88
- v1a94: 1:142 2:7 3:6 4:10 5:26 6:13 7:25 8:11 9:14 10:23 11:21 12:22 13:37 14:25 15:21 16:13 17:12 18:9 19:16 20:12 21:21 22:14 23:27 24:17 25:19 26:11 27:30 28:13 29:23 30:16 31:10 32:20 33:22 34:25 35:28 36:27 37:29 38:24 39:21 40:30 41:68

**keep2: four lengths measured again and again are kept** (`brain/est/walk.rs`, `est/place.rs`, `command.rs`, `econ.rs`).

- **Decision changed: none.** Each length is kept with the thing it belongs to and fetched as one question:
  - `spots.of`: which metal spots an extractor stands on. Only a new extractor is looked up.
  - `work.row`: a builder's walk to its work, for the economy forecast. Measured again when the builder or its work moved.
  - `raid_row`: a raider's ground to our buildings. Kept while raiders stand there, no longer laid anew each round.
  - `trip.row`: a crew member's trips when command splits the jobs. Fetched only once it has a job left to go to.
- **Showing case:** v1a80, 1,458,946 to 1,385,909 named questions (5% fewer). **Opposite case:** a builder that has moved, or a
  new extractor, is measured again at once.
- v1a94: 1,065,228 to 1,043,834 (2% fewer). Distances hardly move (0.2% and 0.1% fewer).
- **The forecast was too high:** about 105,000 fewer in v1a80, against 43,000 in the first build (keep1) and 73,000 now. The
  split fetched 25,434 rows, 11,807 of them for crew with no job left open, and the raid rows were let go every round though
  neither end of a length moves. keep2 cures both. The other 32,000 are the fetches themselves, now counted, and lengths
  that were new and not repeats.
- **The orders are identical** to turn1's in both replays (9,330 and 9,204).
- 343 tests pass. `spots.of` and `work.row` have a test each, seen failing without the fix and with an answer kept too long. The
  raid rows and the split's trips have none; the identical orders are their only check.
- 209 lines in and 29 out in `core-rs`, tests included. Not played, not installed.
- **When real ways are asked again**, a building that lands or goes must let go of the raid rows it changes. Straight lines
  don't need it.

**What a shared job list could save (2026-12-25), counted before building it** with a temporary counter in undone2's code. A
builder's options are priced afresh for each builder. The repeats with unchanged inputs are what a list would save by itself:

| | v1a80 | v1a94 |
|---|---|---|
| options priced (times / questions) | 9,111 / 313,525 | 9,967 / 143,931 |
| of these, again with unchanged inputs | 5,699 / 107,860 | 5,358 / 36,882 |
| danger checks (times / questions) | 4,234 / 83,508 | 2,130 / 70,539 |
| of these, again with unchanged inputs | 1,675 / 25,922 | 820 / 18,093 |

- **Together 134,000 and 55,000: 9% and 5% of all named questions.** The list alone does not get under the limit. The first
  pricing costs more than the repeats: towers alone take 145,967 and 73,045 questions.

**Who asks, by the outermost part (turn1, whole game):**

| part | v1a80 | v1a94 |
|---|---|---|
| no part named (`-`) | 507,000 | 390,000 |
| builders' jobs | 393,000 | 209,000 |
| metal spots (`cv.spot`) | 235,000 | 38,000 |
| hunts (`hunt.raider`) | 145,000 | 122,000 |
| plans | 40,000 | |
| wrecks (`reclaim.best`) | 14,000 | 106,000 |
| start search (`start.walks`) | 29,000 | 95,000 |
| scouts (`scout.spot`) | | 53,000 |

- The largest group has no part named, which is a tracing gap. By function in v1a80 it is mostly `safety` 51,776, `split` 47,607,
  `sim_state_ix` 47,183, `threat` 47,105, `opening` 43,707, `army_loop` 38,254 and `rescue_target` 30,079.
- An empty cell was not among the parts read out, so it is not a zero.

Named questions a game minute after keep2 (minute:thousands). Over 35,000: 17 of 31 minutes in v1a80, 3 of 41 in v1a94.

- v1a80: 1:101 2:4 3:6 4:14 5:12 6:7 7:10 8:5 9:8 10:10 11:19 12:29 13:45 14:58 15:33 16:28 17:48 18:46 19:27 20:54 21:86 22:67 23:63 24:60 25:83 26:60 27:68 28:65 29:67 30:80 31:88
- v1a94: 1:142 2:7 3:6 4:10 5:26 6:13 7:25 8:11 9:14 10:24 11:22 12:22 13:37 14:25 15:21 16:13 17:12 18:9 19:16 20:12 21:21 22:14 23:28 24:17 25:19 26:11 27:30 28:13 29:24 30:17 31:11 32:20 33:22 34:25 35:29 36:28 37:30 38:26 39:23 40:31 41:69

**turn1: each stop of a raid is measured once** (`brain/econ.rs` `turn_in`, `may_yet_be_first`, `pass_in`).

- **Decision changed: none.** To say when a raid gets to a place, every known way of theirs is followed stop by stop, and the
  distance from a stop to the place was measured up to four times: for the bound, for the reach, and at both ends of the
  pass. It is now measured once and handed on to the next stop.
- **Who reads it:** every price that asks when a raid gets there: extractor spots, towers, held places, builders' jobs.
- **Showing case:** v1a80, 73.05 to 67.76 million distances (7% fewer). **Opposite case:** a raider part way to its next stop
  stands nowhere we measured, so there it is measured again.
- v1a94: 30.08 to 29.15 million (3% fewer). Named questions hardly move, 1.3% and 1.0% fewer than walks1, from two small cuts
  (how far ours is from a place is measured once for all their units that ask; a helper's reach is not measured twice).
- **The orders are identical** to walks1's in both replays (9,330 and 9,204).
- 341 tests pass. The hand-over from stop to stop has no test of its own; the identical orders are its only check.
- 37 lines in and 34 out in `core-rs`. Not played, not installed.
- **Still far over the limit:** the distances break 35,000 in the same 31 of 31 and 40 of 41 minutes.

**Two ideas that turned out wrong (2026-12-25), not to be tried again:**

- **Price a metal spot as if it were safe first, and skip its danger when even that doesn't pay** (ceil1, never committed). It
  skipped almost none, because nearly every spot pays when it is safe: the holds read for spots went from 68,306 to 68,285 in
  v1a80, and the runs from 27,380 to 27,385. It was built before counting how many spots it could skip; a counter would have
  shown it in one replay.
- **Forget only the places near the news instead of every hold.** Read from the code, not measured: every hold reads all our
  fighters and their whole raid, so news anywhere touches nearly every hold.

Named questions a game minute after turn1 (minute:thousands). Over 35,000: 18 of 31 minutes in v1a80, 3 of 41 in v1a94.

- v1a80: 1:101 2:4 3:6 4:14 5:12 6:7 7:10 8:5 9:9 10:11 11:20 12:30 13:46 14:60 15:36 16:33 17:52 18:50 19:31 20:59 21:90 22:70 23:66 24:62 25:86 26:63 27:71 28:68 29:71 30:85 31:93
- v1a94: 1:142 2:7 3:6 4:10 5:26 6:13 7:26 8:11 9:15 10:24 11:22 12:23 13:37 14:25 15:22 16:13 17:12 18:9 19:16 20:13 21:22 22:15 23:28 24:18 25:20 26:12 27:30 28:14 29:25 30:17 31:11 32:21 33:23 34:26 35:29 36:29 37:31 38:27 39:24 40:32 41:70

**walks1: a walk length is kept with the thing it belongs to** (`est/walk.rs` `over_line`, `spot_row`, `trip_to`).

- **Decision changed: none.** The same length was measured as a line and then asked again as a walk, which on this branch is
  the same line. It is now measured once, in the decision it belongs to, and timed from there.
- **Who reads it:** the metal spot a lab's next constructor would take (one row of trips a lab and constructor kind, read as
  one question and measured again only when a builder is shut in or let out, `pen_gen`); builders shared out as helpers
  (two jobs at one place are one trip); a raid turning to a place and going on to its next stop; a radar's warning time.
- **Showing case:** v1a80, where all 30,027 walks from a lab to a spot were repeats, and 22,581 of the 23,595 walks of a raid
  turning to a place. **Opposite case:** a raid of no known kind still does not come from out of its reach, and pens that
  change have every trip measured again.
- Named questions: v1a80 1,689,592 to 1,478,365 (12.5% fewer), v1a94 1,156,656 to 1,075,617 (7% fewer). Repeats 651,962 to
  491,159 and 356,100 to 282,590. Distances 0.6% and 0.8% fewer. Over 35,000 in 19 of 31 and 3 of 41 minutes (21 and 4).
- **The orders are identical** to undone2's in both replays (9,330 and 9,204).
- 341 tests pass; two breaks (a raid of no known kind that comes all the same, a raid's way followed one stop too far) each
  seen to fail one. The row and its renewal on `pen_gen` have no test of their own.
- 139 lines in and 74 out in `core-rs`. Not played, not installed.
- **To mind when real ways are back:** the exact length has to be asked at `over_line`, `trip_to` and the helpers' choice.
- **Left:** the start of a working builder's next job (`econ.rs:2986`, 44,577, of them 36,660 repeats) stays for the kept job
  record: a map keyed by places would only compare places instead of measuring them.

Named questions a game minute after walks1 (minute:thousands). Over 35,000: 19 of 31 minutes in v1a80, 3 of 41 in v1a94.

- v1a80: 1:101 2:4 3:6 4:14 5:12 6:7 7:10 8:5 9:9 10:11 11:20 12:30 13:46 14:60 15:36 16:34 17:56 18:53 19:35 20:61 21:91 22:70 23:67 24:62 25:86 26:63 27:71 28:68 29:71 30:85 31:94
- v1a94: 1:142 2:7 3:6 4:10 5:26 6:13 7:26 8:11 9:15 10:24 11:22 12:23 13:37 14:25 15:22 16:13 17:12 18:9 19:16 20:13 21:22 22:15 23:28 24:18 25:20 26:12 27:30 28:14 29:25 30:18 31:11 32:21 33:23 34:26 35:30 36:29 37:31 38:28 39:26 40:34 41:72

**undone2: a job's danger only while the job is worth something** (`econ.rs` `to_weigh`, `undone`, `Undoing`).

- **Decision changed:** which of a builder's jobs have their danger worked out (will the frame be finished, the building
  held, the builder come through, the way there). Danger only takes from a job, so one worth nothing before it is worth
  nothing after. The jobs still worth something are weighed; where none is left, the best is weighed first, until none
  unweighed can beat the least bad one weighed.
- **Who reads it:** `jobs` (the pick, the energy case, the towers' filters), the lab aim, the order search. A job under way
  is asked with its foes and is always weighed; so is the Commander's radar, the one job that gains after its danger.
- **Measured first** (on sites3): v1a80, 871 weighings with 6,102 jobs through the danger, 3,053 already worth nothing;
  v1a94, 1,088 with 5,360, 4,139 already worth nothing. Of those left, the ones whose value before danger could still beat
  the third best after it: 1,586 and 978. That is the room the next step has.
- **Showing case:** v1a94, where 77% of the danger was worked out for jobs already at nothing. **Opposite case:** a decided
  job is carried out even below nothing, so the least bad one still has to be found (test in `weigh_tests`).
- Named questions: v1a80 1,758,401 to 1,689,592 (4% fewer), v1a94 1,286,869 to 1,156,656 (10% fewer). Distances 2% and 10%
  fewer. Inside the builders' job weighing: 18,209,493 to 15,338,006 and 7,702,571 to 5,045,404. Over 35,000 still in 21
  of 31 minutes of v1a80, and in 4 of 41 of v1a94 (10 before).
- **The orders differ**, from 11:12 in v1a80 and 9:12 in v1a94, so part of the fall can be another course of the game. In
  v1a80 the cause is found: when a lost place is won back (`retake_memo`) is kept until news of what we hold, but the
  fighters and foes it counts are read when somebody first asks. Fewer askers, another first moment: for the Solar
  Collector at (2312,584), in the same second and with the same news, one version counted a defender and answered 42 s,
  the other none and 0 s, and the job was worth 156 or 52. The danger skipped is not what changed the price. In v1a94 a
  tower at (2016,2448) is offered at 6:56 in one version only; probably the same, not proven.
- **An old fault this showed, open:** a kept answer whose inputs are read at the first ask depends on who asks. They are to
  be read at the event. That comes with the next step, each site's danger kept once for all builders.
- **A log gap it made, closed:** jobs left unweighed vanished from `[ANV-BELOW] below nothing`, which the decision gate
  reads. They are told there again, marked `[unweighed]`, in a line of their own; the gate now joins a builder's lines
  (`ADroppedDecisionNamesEveryKind`, seen failing without it).
- 323 lines in and 189 out in `econ.rs`: more code, not less. Not played, not installed.

Named questions a game minute after undone2 (minute:thousands). Over 35,000: 21 of 31 minutes in v1a80, 4 of 41 in v1a94.

- v1a80: 1:108 2:6 3:10 4:15 5:13 6:8 7:13 8:7 9:12 10:14 11:26 12:37 13:57 14:71 15:40 16:44 17:64 18:58 19:37 20:70 21:103 22:80 23:76 24:71 25:98 26:70 27:80 28:77 29:82 30:97 31:105
- v1a94: 1:145 2:9 3:7 4:11 5:28 6:14 7:32 8:12 9:16 10:26 11:23 12:24 13:41 14:26 15:23 16:15 17:13 18:10 19:18 20:15 21:24 22:16 23:30 24:19 25:21 26:13 27:34 28:16 29:27 30:19 31:12 32:23 33:24 34:27 35:32 36:31 37:33 38:30 39:27 40:35 41:76

**sites3: where things can stand, once for the side** (`jobs/radar.rs` `RadarLook`, `jobs/mex.rs` `spots_open`,
`jobs/lab.rs` `farthest_building`, `site.rs` `Edges`). Every builder asked again where a radar would go, which metal spots
are open and how far our base reaches, though none of it depends on who asks. Each is now worked out once and kept until
what it came from changes: a building begun, finished or lost, a claim, an unseen hit, a radar planned, their base found.
A site beside an edge is searched nearest first and the search ends at the first that fits.

- Distances: v1a80 80,913,788 to 75,279,250 (7% fewer), v1a94 35,090,607 to 33,901,868 (3% fewer). Inside the builders'
  job weighing: 23,366,769 to 18,209,493 and 8,873,263 to 7,702,571.
- **The named questions didn't fall**: v1a80 up by 0.4%, v1a94 down by 0.1%.
- v1a94's 9,420 orders are the same as tfight's. In v1a80 they part at the first pick (another site for the first Solar
  Collector), so its totals compare two courses of one game, not the cut alone.
- **Disproved: one lab search centre at the farthest-reaching builder's distance.** v1a94's first Bot Lab went from
  (400,2304) to (672,2176), done at 23 s and not 17. The centre is now as far out as every builder of that lab reaches.
- Not played, not installed.

What fills the minutes over 35,000 (named questions, first minute apart), by the part that asked:

- v1a80, 1,492,802 in 20 minutes: no part named 468,000; what holds a place (`held.def`) 166,000; each raider weighed by
  the hunt 145,000; the constructor vehicles' spots (`cv.spot`) 141,000; towers 97,000; the job list itself 76,000.
- v1a94, 404,267 in 9 minutes: no part named 147,000; the hunt's raiders 51,000; the job list 51,000; towers 18,000;
  scouting spots 18,000; `cv.spot` 15,000.
- No one line decides it: the largest named part is a ninth of the whole. The third that no part names is a gap in the
  tracing.

Named questions a game minute after sites3 (minute:thousands). Over 35,000: 21 of 31 minutes in v1a80, 10 of 41 in v1a94.

- v1a80: 1:108 2:6 3:10 4:15 5:14 6:9 7:13 8:7 9:12 10:14 11:26 12:38 13:53 14:76 15:58 16:51 17:70 18:79 19:39 20:70 21:94 22:75 23:83 24:71 25:107 26:71 27:77 28:69 29:83 30:96 31:124
- v1a94: 1:145 2:9 3:7 4:11 5:31 6:15 7:33 8:13 9:17 10:29 11:38 12:25 13:41 14:28 15:24 16:18 17:10 18:11 19:20 20:18 21:24 22:20 23:30 24:17 25:27 26:12 27:48 28:21 29:31 30:22 31:27 32:43 33:29 34:35 35:39 36:31 37:36 38:26 39:27 40:38 41:81

**tfight: a tower site's fight kept with the site** (`jobs/tower.rs` `TowerFight`). How the raid ends there with the tower
and without it is worked out again only when the raid behind our front, the fighters of ours in time or the towers going
up beside it are others. Sites are weighed by the most they can be worth, and one that can't beat the best is asked no
more.

- Tower fights worked out: v1a80 46,497 to 35,685, v1a94 23,801 to 17,431.
- **It brought little**: the named questions fell by 1.1% and 2.4%, the distances not at all (v1a94: up by 0.1%). Keeping
  one more answer is not what the count needs; the list of jobs a builder weighs is.
- The strengths in a kept fight are those of the moment it was worked out: `dps_vs_g` moves with our energy to spare at
  every update, and read again for that alone no fight would be kept.
- Orders differ from towmus1's from 15:26 in v1a80 (another tower site) and 32:04 in v1a94. Not played.

Named questions a game minute after tfight (minute:thousands). Over 35,000: 22 of 31 minutes in v1a80, 10 of 41
in v1a94.

- v1a80: 1:112 2:4 3:10 4:14 5:10 6:12 7:18 8:6 9:5 10:21 11:35 12:37 13:55 14:71 15:54 16:57 17:57 18:71 19:42 20:50 21:105 22:86 23:87 24:67 25:109 26:74 27:82 28:73 29:77 30:98 31:116
- v1a94: 1:145 2:9 3:7 4:11 5:31 6:15 7:33 8:13 9:17 10:29 11:38 12:25 13:41 14:28 15:24 16:18 17:10 18:11 19:20 20:18 21:24 22:20 23:30 24:17 25:27 26:12 27:48 28:21 29:31 30:22 31:27 32:43 33:29 34:35 35:39 36:31 37:36 38:26 39:27 40:38 41:81

**towmus1: one list of tower points, and a muster that measures only who moved** (`jobs/tower.rs` `TowerGround`,
`est/hold.rs` `Musters`). Each tower kind laid its own sites and measured every fighter's ground to them. The points are
now one list for all kinds; a fighter's ground asks it once (`est/nearest.rs`) and each kind reads its own site off that
point (`Laid::holds`). The muster (who reaches a place in time) measured every fighter's ground anew each round. Now each
place keeps those lengths; a round measures only ground newly stood on and drops ground left.

- Asked by the tower job: v1a80 246,435 to 89,253, v1a94 103,278 to 48,122 (`sum.line`).
- A builder weighed once asks 1,044 questions before and 799 after in v1a80, 546 and 467 in v1a94. Builders were
  also weighed less often (757 to 665 times, 868 to 820), so part of the fall in the totals is not this change's.
- Orders differ from cov1's, from 5:10 in v1a80 and 2:04 in v1a94: a length now runs from the middle of the 256-elmo
  square stood on, and the tower site a fighter or a lab's fighter guards is the nearest one. Whether play is better or
  worse is not known; it was not played.
- Known to be inexact: a fighter beside a lone tower frame far from every shared point is read off the nearest one.
- The minutes over 35,000 in v1a80 went from 21 to 22: the total fell, not every minute did.

Named questions a game minute after towmus1 (minute:thousands). Over 35,000: 22 of 31 minutes in v1a80, 10 of 41
in v1a94.

- v1a80: 1:112 2:4 3:10 4:14 5:10 6:12 7:18 8:6 9:5 10:21 11:36 12:38 13:57 14:73 15:58 16:60 17:60 18:69 19:40 20:58 21:101 22:63 23:73 24:78 25:104 26:77 27:83 28:72 29:81 30:96 31:139
- v1a94: 1:145 2:9 3:7 4:11 5:31 6:15 7:33 8:13 9:17 10:30 11:38 12:26 13:42 14:28 15:24 16:18 17:10 18:11 19:20 20:18 21:24 22:20 23:30 24:18 25:31 26:15 27:50 28:22 29:32 30:25 31:30 32:46 33:29 34:39 35:40 36:32 37:35 38:26 39:27 40:39 41:80

**cov1: one kept answer in place of a layout per look** (`est/nearest.rs`). The Commander and the builders ask how far
the nearest cover is (the army, home, our labs, our towers). The cover was laid out anew at each look at the world and
every answer forgotten. Now each asking point keeps its nearest, and only cover that came or left is measured against it.
Cover questions: v1a80 157,818 to 54,282, v1a94 237,961 to 45,503. Repeats among them: 104,684 to 7,729 and 190,964 to
10,469.

It changes decisions a little: a 256-elmo square is stood for by the first unit met there for as long as any stands
there, where before each look took another of them. Orders differ from 14:10 in v1a80 and 10:46 in v1a94. In v1a80 the
builders' jobs are then weighed 757 times, not 689, which eats the whole cut: the total rose from 2,086,286 to
2,108,642. What a weighing costs is still the fault; a cheaper cover does not mend it.

Named questions a game minute after cov1 (minute:thousands). Over 35,000: 21 of 31 minutes in v1a80, 14 of 41 in
v1a94.

- v1a80: 1:112 2:4 3:10 4:14 5:10 6:12 7:16 8:6 9:9 10:24 11:34 12:44 13:65 14:76 15:58 16:54 17:87 18:80 19:56 20:78 21:117 22:76 23:86 24:87 25:127 26:95 27:115 28:107 29:109 30:139 31:157
- v1a94: 1:145 2:9 3:7 4:12 5:31 6:15 7:35 8:10 9:10 10:27 11:28 12:31 13:44 14:28 15:20 16:17 17:14 18:12 19:29 20:32 21:38 22:32 23:34 24:20 25:34 26:29 27:55 28:27 29:43 30:32 31:35 32:49 33:31 34:37 35:44 36:50 37:35 38:29 39:21 40:35 41:69

**near12 changed decisions.** It was meant to save counting only. Fighters are now timed to a tower site from the middle of
their 256-elmo square, not from the first fighter of each kind there, so some count at a different site. Found by
replaying v1a80 to 5:12 without and with that step: without it every logged decision is near11's. The first order to
differ is at 5:10 in v1a80 (a builder keeps its planned extractor, where near11 threw the plan away over 24 energy) and at
6:11 in v1a94. Neither way of timing is truer. After that they are two different games, so part of the change in the
totals is the game and not the code; distances rose by 1% in v1a80.

Named questions after near12 by the outermost part that asked (thousands):

| Part | v1a80 | v1a94 |
|---|---|---|
| a builder's jobs weighed | 705 | 534 |
| no part named (a tracing gap) | 649 | 550 |
| a constructor's spot (`cv.spot`) | 396 | 74 |
| a raider hunted | 152 | 117 |
| what to reclaim | 16 | 119 |
| the start search | 29 | 95 |
| a scout's spot | 0 | 57 |

The largest lines (n, of them asked before; lines of 4f6c34c):

| Line | What | v1a80 | v1a94 |
|---|---|---|---|
| hold.rs:269 | who of ours reaches a place in time | 246,007 / 13,572 | 48,102 / 2,775 |
| tower.rs:436 | which site a fighter holds | 161,627 / 133,842 | 63,901 / 53,872 |
| army.rs:3850 | a raider hunted | 150,040 / 19,344 | 113,870 / 21,390 |
| econ.rs:7675 | how far safe ground is | 86,214 / 38,923 | 49,129 / 20,883 |
| econ.rs:3709 | whether the Commander is caught on a road | 71,553 / 65,761 | 188,771 / 170,079 |

tower.rs:436 still repeats because every tower kind lays its own sites and measures the same ground to them.

The largest askers of distances after near8, in millions (lines of ef1a539):

- v1a80: a building touching others (site.rs:639) 9.3, posts guarding (army.rs:2762) 7.0, raids' prey (est/prey.rs:60) 5.0,
  raid ground (army.rs:2987) 4.9, who may yet be first (econ.rs:1453) 3.3, a pass on the way (econ.rs:5157) 3.1.
- v1a94: scouts' spots against every start (army.rs:5946) 5.2, touching 3.4, raid ground 2.9.

No line holds a tenth of v1a80 any more, so cutting single scans can't reach the limit. What is left is decisions made too
often: each needs its runs counted (`[PART]`, below) and an event that lets it run again.

What a count is: going through a record that was fetched once is one question; each entry measured anew is one more.

**Not measured:** how these versions play. No game has been played on near1 or anything after it. The last practice games
were on 70cc4b4 (Pinewood Derby, 1v1 as Legion), all four lost: 40:46, 24:55, 21:41, 39:19. Three of the four ended sooner
than 308a0de on the same seeds. Why isn't known; builders and labs waiting for a round is the first thing to check.

### Tracing (9d7da93)

`core-rs/src/trace.rs`, on in replays (`examples/decide`):

- `[TRACE] n= again= worst=<n>@<minute> <question> <file>:<line> in=<part>part> for=<event>`: each named question by the line
  that asked, the parts it was asked in and the event it was for. `[TRACE] all` is the total.
- `[DISTANCE] n= worst=<n>@<minute> <file>:<line> in=<part>`: every distance, named or not.
- `[PART] n= runs= in=<part>part>` (from the step after near8): each chain of parts, how often it ran and all that was
  measured in it, its inner parts with it. It names the decision, where `[DISTANCE]` names the line.
- A helper is never named in place of its caller (`#[track_caller]`; test `no_helper_stands_for_its_callers`).

Gaps: 786,552 questions of v1a80 had no part named (near5). Distances worked out by hand, not through `Vec3::d2`, aren't
counted: places in ground.rs, army.rs, econ.rs, mod.rs, site.rs, eyes.rs and start.rs. The installed version has none of it.

### What the big deciders do again

- A builder's weighing goes through every job for every builder: 1,548 weighings in 31 minutes of v1a80, 25 builders about
  5 times a minute each. The job's site, value and danger are the side's; only the walk is the builder's. Next: one job
  list for the side, each job renewed when something happens there, and each builder measuring its way to the best few.
- Tower sites depend on the builder only by the walk too, and are laid out again for each.

## Disproved, not to be tried again

- Why their army was reckoned too large (v1a171, 173, 174), three wrong causes and one wrong cure, all on 13 real 1v1s
  against the recording. Their dead are not undercounted (1,140 of 1,140, 1,046 of 1,046, 240 of 240). Splitting the metal
  we can't place by what they are known to spend it on: better on Hooked (38 to 59% within half to twice), worse on the
  other maps (66 to 56%) and far too low on Acidic Quarry. Our own spending share on that metal alone, or the two blended:
  no help in v1a173. The cause was that each crossing's meetings were forgotten.
- One danger map for the side read by every asker, a walk's answer kept by the walker's kind, and the economy forecast
  shared by frame: none brought the totals down.
- Simulating only the builder in question when no builder is without a plan: other builders' help changes with it.
- Lists by place with a fixed small square: one far point leaves thousands of empty squares to look in. The square is sized
  by how thickly the points lie.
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

1. The distances: spots, extractors, guards, jammers, parked enemies and raid warnings from lists by place (near8, written,
   not applied), then `touching`, raids' prey, raid ground, scouts' spots.
2. One job list for the side; tower sites, cover distances and planned walks kept until something changes them.
3. The start's first minute (145,433 named questions in v1a94).
4. An event for `ask.field`, `ask.land` and `sum.line`, or they go.
5. The gaps in the tracing; a gate on every distance, not only on the named questions.
6. A walk round a cliff, if a decision is named that goes wrong without it.
7. Main, the install, then real games on Angel Crossing, Salt Reef and Pinewood Derby. No game before that.
