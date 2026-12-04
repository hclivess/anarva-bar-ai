# gate14: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 19:56, launched by `tools/swing.py runs/gate14` into `runs/gate14/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first real game of 39e92e1 and 5e3bcfa: the opening plan search with
an energy copy where the energy first runs out (39e92e1), and the builder going on as its building stands (5e3bcfa).

**Result: loss at 31:44** (`[HARNESS] decided f=57139 dead=true team=0 units=1`, `RESULT winners=1`; swing.py: `LOSS at
31:44 (winners=1); below the players on both from 5:00`). Killed 4,414 / lost 21,737 (gate13: 1,151 / 10,164).
At the decision we had the commander alone, no army, no static.

BARb (the situation we faced): one Cortex lab to ~13:00, its advanced lab by 14:00 (`lab=1/1/0` at f=25200); at the
decision army 37,720, static 109,419, metal income 268.2.

The record is on disk:
- demo `runs/gate14/g00/demos/2026-12-04_18-56-40-816_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt` (25 MB), `runs/gate14/results.json`, `runs/gate14/check_game.txt`,
  `runs/gate14/vs_winners.txt`, `runs/gate14.swing.txt`.

Pace: 1-4 real s per game minute (check_game); no lag minute. `script_errors: 0`.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2`. Frame 0 at ~25 real s.
- Placed at (1377,3697) (`[ANV-START] placed (1377,3697) sent (1378,3698)`), the same spot as gate03-13. BARb at
  (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Bank, static, killed / lost: `[HARNESS] stats` team 0. Builders: check_game.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | static | killed / lost |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 6.6 / 8.9 | 70 / 70 | 0 / 0 | **2 / 3** | 1 | 835/1,100 | 1,098 (full) | 410 | 0 / 0 |
| 2 | 11.2 / 8.9 | **70 / 120** | **0 / 155** | 4 / 3 | **1** | **1,188/1,200** | 1,095 (full) | 570 | 0 / 0 |
| 3 | 13.5 / 13.5 | **70 / 150** | **0 / 341** | 5 / 5 | **1** | **1,102** | 1,002 | 620 | 0 / 50 |
| 4 | 14.6 / 15.8 | **70 / 150** | **162 / 547** | **5 / 7** | **1** | **1,288/1,350** | **7** | 715 | 130 / 160 |
| 5 | **15.8 / 22.7** | 144 / 220 | **216 / 772** | **6 / 10** | 3 | **1,284/1,400** | 479 | 1,330 | 180 / 214 |
| 6 | 11.2 / 34.1 | 151 / 290 | 291 / 942 | 6 / 15 | 4 | 940 | **0** | 1,886 | 180 / 214 |
| 7 | 15.8 / 38.7 | 191 / 350 | 814 / 1,822 | 6 / 16 | 4 | 598 | **1** | 2,246 | 333 / 315 |
| 8 | 18.1 / 41.0 | 271 / 430 | 1,309 / 2,843 | 7 / 17 | 4 | 454 | 467 | 2,536 | 333 / 315 |
| 9 | 25.3 / 47.9 | 281 / 510 | 1,532 / 2,637 | 10 / 22 | 5 | 495 | 1,398 | 2,666 | 602 / 1,042 |
| 10 | 20.4 / 54.8 | 254 / 580 | 2,106 / 3,001 | 13 / 24 | 4 | 405 | **0** | 3,441 | 731 / 1,462 |
| 11 | 24.9 / 54.8 | 291 / 580 | 2,871 / 4,242 | 12 / 25 | 6 | 810 | **2** | 3,356 | 860 / 1,676 |
| 12 | 36.4 / 54.8 | 331 / 580 | 3,851 / 3,881 | 15 / 25 | 6 | 1,480 | 1,332 | 3,761 | 914 / 1,707 |
| 13 | 38.7 / 54.8 | 237 / 590 | 4,397 / 3,121 | 15 / 25 | 4 | **2,048/2,050** | **1** | 3,941 | 1,000 / 2,703 |
| 14-18 | 14.6-32.9 | 175-218 | 3,965 -> 5,533 | 12-13 | 4-9 | 1,906-2,146 (full) | **0-1** | 2,561-3,121 | 1,280-1,409 / 4,359-7,046 |
| 19 | 10.7 | 75 | 6,129 | 9 | 4 | 1,849 (full) | 0 | 1,530 | 1,495 / 9,095 |
| 20 | 5.4 | 30 | 6,183 | 7 | 1 | 1,650 (full) | 0 | 1,005 | 1,545 / 10,520 |
| 21 | 6.6 | 30 | 4,367 | 2 | 1 | 1,300 (full) | 1 | 100 | 1,735 / 13,687 |
| 22 | 4.3 | 30 | **758** | 1 | 1 | 1,050 | 653 | 50 | 2,775 / 18,112 |
| 23-31 | 2.0-4.3 | 30 | 704 -> 0 (25:00) | 0-1 | 1 | full | full | 0-50 | 2,818-4,557 / 18,166-21,655 |
| 31:44 | 2.0 | 30 | 0 | 0 | 1 | 1,000 | 837 | 0 | 4,414 / 21,737 (decided) |

Notes on the table:
- **Energy, not metal, was short this game.** Energy income 70 (the commander's 2 Solars + its own) at 1:00-4:00, under
  every winner from 2:00; the metal bank full or nearly so at 2-5 (1,102-1,288) and 13-21. check_game: `[FAIL] energy
  stall: minutes 4,6,7,10,11,13-21`; `metal waste 13, 19-31`; `energy waste 1, 2, 23-31`; `[ ok ] metal stall`.
- Builders: 1 (the commander) until the first Construction Bot at **4:10** (`built armck t=250s`); winners 2 at 2:00, 3 at
  3:00, 4 at 4:00 (vs_winners).
- Labs: Bot Lab **3:04** (`built armlab t=184s`) at (944,2448), 1,370 from the start; Vehicle Plant 5:48, a second Bot Lab
  9:09, Hovercraft Platform 14:21. No advanced lab.
- Composition (`[ANV] built`, whole game): 55 Pawns, 16 Flashes, 6 `armanac`, 5 `armwar`, 5 `armstump`, 3 Fleas; 9 Construction Bots, 4 Construction Vehicles, 2 Construction Hovercraft, 1 Beaver; 29
  extractors, 14 Solars, 1 Advanced Solar, 1 Energy Converter, 15 LLTs, 3 radars.
- The base fell at 19:00-21:00: static 2,706 (18:00) -> 1,530 -> 1,005 -> 100, while our army (6,183 at 20:00) was in
  the south-east (see §2, army). The army died at 21-22 (4,367 -> 758; lost 13,687 -> 18,112).

### Opening (0:00-5:00): the plan weighed was extractor > lab > 4 Solars; the lab was dropped twice

**Change 1 acted in the plan.** f=1: `[ANV-ORDER] f=1 u=8903 n=81 best=317309696 order mex@1256,3704(v=4593 b=6 w=3) >
lab@1488,3664(v=1578 b=17 w=0) > energy@1384,3624 x4 > mex@1176,3336 > mex@1368,2728 > ...`, the same order as in memory
(extractor > Bot Lab > 4 Solars > extractors). The f=1 search's own line: `mex@1256,3704:got=252140[e+14 lab1 ...]` against
`energy@1384,3624:got=169785[e+4 lab5 ...]`.

**But the plan was not carried out: change 2 makes every planned building skip the job after it.**
- f=286 extractor done (0:09). f=301 `next as planned: lab:armlab@1488,3664` and `[ANV-ORDER] f=301 u=8903 build armlab at
  (1488,3664) idle after 0 frames`: the engine's idle for the **finished** extractor's build order arrived in the same frame,
  after the new lab order, and `Brain::on_idle` cleared the lab job. f=316 (15 frames later): `next as planned:
  energy:armsolar@1384,3624`. The lab was skipped.
- Same at f=901: `replanned (economy): other job armlab@1488,3664`, `build armlab at (1488,3664) idle after 0 frames`, f=916
  `next as planned: mex:armmex@1992,3288`. **The lab was ordered and dropped a second time.**
- Same at f=1606 (`energy:armsolar@1864,3448` ordered, idle after 0 frames, f=1621 `next as planned: mex@2424,3736`: the
  Solar was skipped), at f=2236 (`mex@2104` skipped for the radar at f=2251) and at f=601/616 (a Solar copy on the same
  site, so harmless). From f=2395 the steps came singly (21-31 frames).
- Cause, in code: 5e3bcfa sets the builder's job to `Job::None` in `on_finished` (core-rs/src/brain/mod.rs:2293), the next
  look gives it the next planned job, and then the engine's own `UnitIdle` for the old build order arrives (Recoil ends the
  order at the builder's next command update) and `on_idle` (mod.rs:2362-2392) clears the **new** job. The idle needs to be
  matched to the order it ends (the job's `job_frame`, or the job's def/site), not to whatever job the builder holds now.
- The frame gaps change 2 was meant to cut: built -> next ordered **10-15 frames** (f=286->301, 591->601, 891->901,
  1591->1606, 2221->2236) against 25 in gate13. The gap shrank; the job it gave was then lost.
- So the commander built: extractor 0:09, Solar 0:19, Solar 0:29, extractors 0:53, 1:14, radar 1:19, extractors 1:55, 2:17,
  2:45. **2 Solars, not 4; 6 extractors before the lab; no lab until a third pick at f=4981 (2:46): `replanned (a fighter
  of theirs reaches the next site in 15 s): other job armlab@944,2448`**, standing at 3:04 (f=5526), 1,370 from the start.
- vs_winners: `mex_before_lab 6 vs 3`, `energy_before_lab 2 vs 2`, `lab_s 184 vs 77` (gap 8.61), `first_armed_s 184.5 vs
  96` (gap 3.47).

**Metal income and army at 1:00-5:00**, ours / the players' median / gate13 / the in-memory forecast for this change:

| | 1:00 | 2:00 | 3:00 | 4:00 | 5:00 |
|---|---|---|---|---|---|
| metal income, gate14 | 6.6 | 11.2 | 13.5 | 14.6 | **15.8** |
| winners' median | 8.9 | 8.9 | 13.5 | 15.8 | 22.7 |
| gate13 | 2.0 | 2.0 | 2.0 | 3.0 | 3.0 |
| in memory (39e92e1) | 4.3 | 8.9 | 18.1 | 20.4 | 27.2 |
| extractors, gate14 / winners | 2 / 3 | 4 / 3 | 5 / 5 | 5 / 7 | 6 / 10 |
| army, gate14 | 0 | 0 | 0 | 162 | 216 |
| winners' median | 0 | 155 | 341 | 547 | 772 |

Metal income is at the winners' median to 3:00 (the extractors the skips moved forward), then flat at 13.5-15.8: one
builder to 4:10 and energy at 70. **The in-memory game did not see the skips**: the world model in `play.rs` has no engine
idle that arrives a command update after a building stands, so in memory each planned job was carried out. A model gap to
close (the engine's idle order), not a tuning target.

**Metal bank 1,102-1,288 at 2:00-5:00** (winners 120-275; `2:00 m_bank 1188 vs 190`, gap 58.71, the largest gap): metal
that the missing lab and the skipped Solars should have spent. Energy store empty at 4:00 (7).

### Second lab on low metal income

**Yes, again: a Vehicle Plant picked at 5:18 on 8.9 metal income** (`[ANV-PICK] f=9526 u=8903 ... mInc=8.9 ... |
lab:armvp@832,3904 v=3129`; `[ANV-PLAN] f=9526 stale: economy (0, 0) m=1375 e=51 ... replanned (economy): other job
armvp@832,3904 (planned armmex@536,4536)`), standing at 5:48. Unlike gate12/13, the metal bank was full (1,375/1,400), so
metal was not what it took; energy was (e=51, income 144 vs demand 222). The commander left an extractor for it. Then a
second Bot Lab at 9:09 and a Hovercraft Platform at 14:21 (a hover lab on a map with no water, the third game running).

### Swing: below the players on both from 5:00

`Below the players on both from 5:00 (frame 9000): economy and army - metal income ours 15.80 vs the players 22.70 (played
on)`, two minutes later than gate11-13 (3:00). First under the median two minutes running: energy income and army 2:00,
metal income and extractors 4:00.

The decisions in the half minute before it (swing.py, 4:30-5:00): the army (3 Pawns) `defend kept (1377,3694)` while one
`corak` (#2563) walked at (688-1108, 2012-2256) (`[ANV-SKIP] ... save=163-381 loss=0`); the commander on `next as planned:
tower:armllt@784,4000`; `[ANV-SIM] f=8850 m=1293.2/1400 e=703.7/1450`; `[ANV-CHECK] t=5m metal=ok energy=ok banked=1285/1400
army=216`.

### 5:00-13:00: the army walks between two attack targets

- **50 `attack` orders from 6:30 to 12:36, the target changing 44 times** between (2432,3744) (our side, 1,055 from the
  start, where `gs_min=` the cheapest ground was) and (6259,2852) (their side). Each switch follows `com=0`/`com=1`: whether
  the commander is counted with the group flips the choice (e.g. `f=21847 attack (2432,3744) ... com=0 ... case=out` then
  `f=21907 attack (6259,2852) ... com=1 search=1951 ... approach=1143 t=130`, 60 frames later). The army grew to 37 units,
  8,772 (`f=21727`) against 3,019 known (3,507 true at 12:00) and killed 1,000 by 13:00. A decision that flips each look
  is querytardation by the decision itself: it should keep its target until something it did not expect happens.
- `[FAIL] army idle while stronger: minute 13` (4,397 vs their 4,107); `[FAIL] army did not move: minute 6`.

### 13:00-22:00: defend, the base falls, the army dies

- From 12:40 the army went `defend`/`intercept` (625 `defend`, 160 `intercept`, 54 `retreat` lines in the game). At
  19:00-21:00 the intercepts were at (3,700-4,400, 5,300-5,900), in the south-east, n=21-58 (`f=35227 intercept
  (4180,5791) n=57 ours=12179 enemy=14370`), while their army took our base: static 2,706 -> 100 at 18-21.
- At 21-22 the army (4,367) met theirs (13,835 true, tier 2 since 14:00: `armyM=3096/11110/0` at f=41400) and died: lost
  13,687 -> 18,112. check_game micro at 21: `idleInRange 70` vs `fired 26`, `noReply 42`, `outranged 28`; at 22
  `contact 200 fired 143 idleInRange 66`.

### 22:00-31:44: a commander

- Extractors 0-1, metal and energy stores full, one builder. The commander lived to 31:43 (`31:02-31:43 hold=1 leave=26 hp
  3712 -> 159 LOW`).

## 2. Decisions

- **The f=1 plan was the one weighed in memory** (extractor > lab > 4 Solars > extractors). It was not carried out: the
  engine's late idle cleared every job issued as a building stood, so the lab was dropped twice (f=301, f=901), a Solar
  (f=1606) and an extractor (f=2236) too. The lab came third time, at 3:04, 1,370 out.
- **A second lab (Vehicle Plant) at 5:18 on 8.9 metal income**, energy-short, the commander taken off an extractor.
  Then a second Bot Lab 9:09 and a Hovercraft Platform 14:21.
- **The lab's first outputs were Pawns** (3:16, 3:28, 3:44) before the first Construction Bot at 4:10.
- **`[ANV-PLAN] stale`**: 59 in the game (gate13: 34): 37 `a building lost on its ground or nearest it`, 7 `a fighter of
  theirs reaches the next site`, 6 `its next site can't be built` (one a Solar at (0,0): `f=7876 ... energy:armsolar at
  0,...`, the same (0,0) site as solo12b in memory), 5 `economy`, 3 `done`, 1 `a lab done it did not foresee`.
- **Army**: 50 attack orders flipping between two targets (6:30-12:36), then defend/intercept away from the base while it
  fell (19-21), then lost in one fight at 21-22. Killed 4,414 all game, lost 21,737.
- **Enemy start**: `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)` (2,592 off), `their_home`
  (6626,3118) at 4:30, (6771,2972) at 8:30, (6626,2102) at 9:30 (1,444 off), back to (6771,2972) at 20:30. Never their
  real corner (6899,684).
- **Scouting** (check_game): 5 sent, 3 looked, 0 wedged, 2 died; first 3:16 (`armpw#13771`).
- D-gun: 6 `[ANV-DGUN]`.
- The enemy list holds `armflash`/`armpw` (`[ANV-FOES] f=21600 ... armflash#13213 ... armpw#28553`): Armada units on
  BARb's side, likely our wrecks resurrected; counted in `mix=` as theirs.

## 3. Querytardation: AI time per minute

- `[ANV-TIME]` total per minute: 146 at 1 (the f=1 search), 31-59 at 2-4, 165-303 at 5-9, 202-790 at 10-13, 1,409-1,846
  at 14-19, 694-1,475 later. Larger than gate13 (a larger army): 1,846 at 15:00 against gate13's 1,008.
- The army's target flip (§1, 44 switches in 50 orders) is the one querytardation visible in the decisions.

## 4. Frames over 33 ms: 5 (gate13: 2)

- **f=1: 89 ms** (gate13: 36 ms), `worst_parts=0/0/89/0/0`, the f=1 plan search, which now also tries the energy copies
  (81 jobs, `x=3166`/`x=35911` in the candidates' line). The first frame is 2.5x gate13's.
- f=29296 (16:16) 41 ms: `[ANV-PLAN] f=29296 u=17415 stale: a building lost on its ground`, a replan.
- f=37411 (20:47) 68 ms and f=37816 (21:00) 42 ms (2 over in that minute): the commander's reclaim search, `[ANV-RECLAIM]
  f=37411 u=8903 feature 18643 ... 52 more queued, 635 s busy` (59 features), as the base fell.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew".

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 346 / 172 (2.01x) | 0 / 1,380 | 25.0 / - | 1 |
| 5 | 48 / 592 (0.08x) | 60 / 2,700 | 34.1 / - | 1 |
| 8 | 3 / 1,210 (0.00x) | 110 / 6,525 | 52.5 / - | 1 |
| 10 | 1,058 / 2,269 (0.47x) | 838 / 10,201 | 57.1 / 115.4 | 1 |
| 13 | 2,531 / 4,107 (0.62x) | 838 / 17,204 | 80.0 / - | 1 |
| 15 | 3,757 / 5,084 (0.74x) | 838 / 24,434 | 91.5 / 89.2 | 1/1 |
| 20 | 8,379 / 13,775 (0.61x) | 1,038 / 45,344 | 119.0 / 139.7 | 1/1 |

- **Their army undercounted 0.00-0.08x at 5-8** (3 known of 1,210 at 8:00), then 0.35-0.74x: the minutes our army was
  choosing where to attack. Class: **in a player's sight** (one scout; first sent at 3:16) and **inferable** (their income
  and the clock).
- **Their income under-read 2x at 10:00** (57.1 vs 115.4), close at 15-20. Class **inferable**.
- **Their start**: never their real corner (6899,684); closest (6626,2102), 1,444 off, at 9:30-20:30. Class **in a
  player's sight** and **inferable** (the north corner of their box, where the first raider came from).
- **Their advanced lab** (14:00) and tier-2 army (11,110 at 23:00) never seen before they arrived. Class in sight if scouted.
- **The first raider**: `[ANV-HEARD] f=3495 blip #2563 ... read as corak by its speed 81`, then `corgator` (82) and
  `corah` (85) as its speed changed; truth `corak#2563` (`[ANV-FOES] f=9000`). Read right first, then wrong on the same
  blip. A blind spot in reading a blip from its speed alone.

## 6. Bottom line

- **Loss at 31:44**: the opening better than gate13 (metal income at the winners' median to 3:00), but energy 70 to 4:00,
  one builder to 4:10, the lab at 3:04; below the players on both from 5:00; the army split between two targets for 6
  minutes and away from the base when it fell (19-21), then lost at 21-22 to a tier-2 army 3x ours.
- **Change 1 (energy copy in the plan search)**: acted in the plan (f=1: extractor > lab > 4 Solars). Its forecast could
  not be checked: the plan was not carried out.
- **Change 2 (builder goes on as its building stands)**: the gap fell from 25 to 10-15 frames, **but it skips the next
  planned job**: the engine's idle for the finished order clears the job just issued (`idle after 0 frames`, then `next as
  planned` 15 frames later). The lab was dropped twice. To fix before anything else: `on_idle` must only clear the job
  whose order ended.
- **The three gaps that matter most** (vs_winners on this map, check_game):
  1. **The lab at 184 s vs 77 s** (`lab_s` gap 8.61; check_game's first minute wrong: `factories 0 vs 0.9 (-3.7
     spreads)` at 1:00), from the two dropped lab orders.
  2. **Metal bank full at 2-5 (1,102-1,288 vs 120-275; `2:00 m_bank` gap 58.71) with energy income 70 vs 120-150**
     (`3:00 e_inc` gap 4.00): two of the four Solars skipped, nothing to spend the metal on.
  3. **Builders 1 vs 2-4 at 2:00-4:00** (`4:00 builders 1 vs 4`, gap 3.00), first Construction Bot at 4:10 after 3
     Pawns; army 0 vs 155-341 at 2-3.
- **The army**: never stronger before 12:00; then 50 attack orders flipping target 44 times (6:30-12:36), killed 1,000 by
  13:00; idle while stronger at 13; defending in the south-east while the base fell at 19-21; destroyed at 21-22 in one
  fight with 70 unit-seconds idle in range against 26 firing.

## 7. check_game (`runs/gate14/check_game.txt`)

- `[ ok ] metal stall`; `[FAIL] metal waste: minutes 13,19-28,30,31`; `[FAIL] energy waste: minutes 1,2,23,24,26-28,30,31`;
  `[FAIL] energy stall: minutes 4,6,7,10,11,13-21`.
- `[FAIL] army idle while stronger: 13`; `[FAIL] army did not move: 6`; `[FAIL] builders idle while wasting:
  19,24,26,28,30`; `[FAIL] factory idle: 16`.
- Micro `[FAIL]` at 21 (idle in reach, hit without replying, outranged) and standing still under fire 20-22. `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors (1, 3-31), constructors, energy, army every minute; factories 1-5, 19-31.
- `where it started going wrong: minute 1 factories 0 vs 0.9 (-3.7 spreads)`, `minute 1 extractors 2 vs 2.8 (-1.4)`,
  `minute 2 constructors 1 vs 3.1 (-2.6)`, `minute 2 energy 70 vs 153.8 (-2.1)`, `minute 2 army 0 vs 110.8 (-1.4)`.
- `NEXT JOB: factories at minute 1`.
- `win chance skipped: No module named 'numpy'` (run under `python -I`).
