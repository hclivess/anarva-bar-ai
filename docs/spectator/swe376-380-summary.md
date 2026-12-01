# Summary swe376-380 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: (1) the shared "waiting" order queue is removed (an order no builder gains by is not given); (2) BARb core tasks are
aborted unread (`core tasks aborted N` in the `[ANV-ORD]` summary); (3) builders value their own second lab (kind 5),
a nano (kind 6) and finishing our half-built frames (kind 4); (4) MexPorc towers at raided extractors removed; (5) the
army aims at the intercept point of a moving target and spreads in an arc of slots.

Start (1284,3720) vs (6899,684) and the opener (armmex 0:09, armmex 0:23, armsolar 0:34, vehicle plant 0:55-0:56) the
same in every game; lab first unit a constructor in all five. BARb opened a **vehicle plant** in swe376, 378-380 and a
**bot lab** in swe377. No `ERR  :` line from the AI.
Notes: [swe376](swe376.md), [swe377](swe377.md), [swe378](swe378.md), [swe379](swe379.md), [swe380](swe380.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe376 | vehicles | 3:00 | energy short | 11.2 / 11.2 | 4 / 4 | 2 / 3 | 141 / 266 | 0 / 0 | partly: energy 0 from 2:00 with 480-650 metal banked |
| swe377 | bots | 5:00 | damage share 0.24 | 14.6 / 20.4 | 7 / 8 | 5 / 5 | **727 / 605** | 86 / 215 | partly: totals +36%, but 5 extractors lost to lone Grunts and both resources stalling |
| swe378 | vehicles | 4:00 | army+buildings | 13.5 / 18.1 | 5 / 7 | 4 / 4 | 361 / 360 | 0 / 0 | real: out-expanded with no fight |
| swe379 | vehicles | 5:00 | damage share 0.43 | **19.2 / 18.1** | **8 / 7** | 4 / 4 | 533 / 720 | **146 / 100** | not real: ahead on income, extractors, totals and kills |
| swe380 | vehicles | 3:00 | energy short | 8.9 / 13.5 | 3 / 5 | 3 / 3 | 110 / 240 | 0 / 31 | real: commander at base on solars, 3 extractors |

## The common failure: the first two minutes are the same, and wrong, in every game
- **One solar before the lab** -> energy income 50 at 1:00 against the winners' 78 (all five; `energy_before_lab` 1 vs
  winners 2-4).
- **The first constructor (out 1:46) takes an Advanced Solar, "in 93 s"** (actual 133-135 s in swe378/379) in swe376,
  378, 379, 380 - **at the site the commander was already given for a solar** (1351,3909); the commander's order fails
  "nothing stands there" at 1:52-1:54 every time. The value/s ranks one long job above several short ones.
- **Energy 0 at 2:00 with 639-650 metal banked** (swe376, 378-380); in swe377 the reverse (energy 1024, metal 0).
- Builders 2 at 2:00 and 2-3 at 3:00 (winners 3 and 5). Rover 0 by 3:00 in the opener count (winners 10.7), LLT 0 (1.7).
- `check_game` NEXT JOB in all five: **energy at minute 1** (50 vs 77.3).

## Top vs_winners gap (runs/vs_winners_376-380.txt)
1. **2:00 metal bank 643 vs 245 (gap 2.08 spreads)** - the unspent metal of the energy stall above.
2. 4:00 m_inc 28.3 vs 19.1 (1.80) - **an artefact**: the harness m_inc at f=7200 is 43.5 (swe377) and 28.3 (swe379,
   with 2 extractors standing) while our own check lines give 19.2 and 10.9. Ignore it until the harness line is
   checked.
3. 1:00 e_inc 50 vs 78 (1.65), 2:00 e_inc 60 vs 164 (1.62), 3:00 metal bank 396 vs 96, 3:00 e_inc 100 vs 190, 3:00 army
   141 vs 364.

The top three real gaps are one gap: energy in minutes 1-3, and the metal left in the bank because of it.

## Measures
| measure | 376 | 377 | 378 | 379 | 380 |
|---|---|---|---|---|---|
| extractors 3:00 / 4:00 / 5:00 | 4 / - / - | 7 / 5 / 7 | 4 / 5 / - | 4 / 2 / 8 | 3 / - / - |
| builders 3:00 / 4:00 / 5:00 | 2 | 3 / 4 / 5 | 3 / 4 | 2 / 3 / 4 | 3 |
| orders failed by the stop | 2 | 5 | 3 | 6 | 4 |
| same site given to two builders | 2 | 1 | 1 | 1 | 1 |
| core tasks aborted at the stop | 232 | 650 | 396 | 553 | 233 |
| radar: valued / built | yes / no | 2:25 / 4:16 | queued x3, expired x3 / no | expired 4:35 / 5:08 | queued x2 / no |
| second lab / nano / frame finished | - / - / - | 2:57 (3:42) / 2:45 (4:24) / - | - / - / - | - / 4:46 / - | - / - / - |
| commander lab-assist order | - | - | 4:08 | - | 2:38 |
| extractors lost to lone raiders | 0 | 5 | 0 | 2 | 0 |
| ops on lone raiders ended with 0 killed | - | 1 of 3 | - | 1 of 3 | - |

## Mechanism: did the changes act?
- **(1) Waiting queue: partly.** No order without a builder; but a per-builder "queued" order survives:
  `queued build armrad (radar), 1 queued` then `failed ... expired` (swe378 x3, swe379, swe380 re-queued twice). The
  radar valued above its cost from 2:25 is built in 2 of 5 games, at 4:16 and 5:08.
- **(2) Core tasks aborted:** ~40 / 80 / 230 / 400 / 550-650 at 1:00-5:00, growing with the units; the core keeps making
  tasks we drop. CPU max ~220 ms at 1:00 (`Orders::Poll`), 12-46 ms later.
- **(3) Lab / nano / frames:** **kind 5 acted** in swe377 (bot lab ordered 2:57, built 3:42, made two construction
  bots then stood idle) and as the commander's lab-assist in swe378 (4:08) and swe380 (2:38, 11 s, replacing the radar
  order). **Kind 6 acted** in swe377 (2:45, built 4:24 by one builder in 99 s) and swe379 (4:46). After the nano stood,
  the factory code asked it for units every 2 s (`armnanotc: no unit adds value now` x23): the nano is handled as a
  producer. **Kind 4 never acted**: no finish order in any game; frames lost at 0-65% with the builder at them.
- **(4) MexPorc removed:** no tower order in any game. Extractors lost to lone raiders: 7 in 5 games (12 in
  swe364-368), 5 of them in swe377 against bots.
- **(5) Intercept / arc:** ops on lone raiders ended with a kill in 4 of 6 (swe364-368: 1 of 13), but "killed
  meanwhile" is not necessarily the target. Route waypoints stop short of the target ((613,4334) -> (940,4111) in
  swe377), and no line logs the intercept point or the slots, so the change is read only from the waypoints.
- **New defects seen:** commander `hold/defend at (-1,-1)` (swe379, x3, a defend order with no position); every lab unit
  preceded by `cancel <unit>: removes 1 queued builds` (swe379, 380); a raid op on (6880,2384) recalled and re-issued
  every second at 3:13-3:18 (swe377).

## Sight gaps to expose
- **Memory of enemy units seen earlier** (SCRIPT_SIGHT still-blind list, "per-unit last-seen record"): in four games the
  known army fell when units left sight - swe376 Incisor forgotten after 30 s (known 0 vs 266), swe377 known 0 at 4:00
  vs 398 and ratio **10.3** at 5:00 vs a true ~1.2, swe378 ratio 3.0 vs parity, swe379 the 2:33 base count not kept. A
  player keeps all of these. `AiGetKnownEnemyIds` feeds only the raid forecast; it should feed `enemyArmyKnown` / the
  ratio with a last-seen time.
- Enemy extractor count: never scouted after the first Rover died (swe378, 380) - in a player's reach with a second
  scout, not a blindness.
- Tool: the harness m_inc at f=7200 disagrees with our check line (swe377 43.5 vs 19.2, swe379 28.3 vs 10.9); check it
  before trusting the 4:00 row in vs_winners.
