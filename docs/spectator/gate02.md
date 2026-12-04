# gate02: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots), started
2026-12-04 09:28 by `tools/swing.py runs/gate02` into `runs/gate02/g00`. Start rule: choose in game. Played to its end (no
early stop). This run also records the new `perf_check` gate tape (`tape_0.txt`, 28.6 MB). It retries gate01, which
crashed at load in `UnitDef_MoveData_getDepthMod`.

**Result: loss at 37:40** (`[HARNESS] RESULT winners=1`, f=67792; swing.py: `LOSS at 37:33`, the `decided` line at
f=67599). We were below the 1v1 winners on this map on both economy and army from 3:00 (swing.py).

At the end we had:
- killed 6,010 metal, lost 24,178 (`results.json`);
- from 31:00 to 37:40, only the commander, with full stores (1000/1000 metal, 1000/1000 energy) and `build_m=0`.

BARb (the situation we faced) ended with army 108,310, static 228,051 and metal income 470. It had an advanced lab at
14:00 and an experimental lab at 24:00 (`[HARNESS] tech lab=1/1/1`).

The record is on disk:
- demo `runs/gate02/g00/demos/2026-12-04_08-28-56-098_Comet Catcher Remake 1.8_2026.09.03.sdfz` (683 KB);
- `infolog.txt` (9.4 MB) and `tape_0.txt` (28.6 MB);
- `runs/gate02/check_game.txt`.

The yardstick: the 3 players who won 1v1 on this map (`runs/replays.db`; `python -I tools/vs_winners.py --map "Comet
Catcher Remake 1.8" --minutes 18 runs/gate02`). After a winner's game ended, its last state stands in, so n falls from
3 to 0 between 10:00 and 19:00. Past 13:00 the comparison rests on one or two games.

## 1. Load: the gate01 crash is fixed

- `[ANV-INIT]` at t=0:35.4: defs=594, spots=80, `start=2`.
- `[ANV-START] ground pieces for 25 move types in 1029 ms`. This is the depth/slope ground that crashed gate01, and it
  now completes.
- `fields to 80 spots for 11 builder move types: 560 in 586 ms`.
- Frame 0 came at t=0:40.2, and the 37:40 of game took about 2:25 of wall time.
- `[ANV-START] best=(1378,3698) v=5704` from 476 candidates; placed at (1377,3697) (`[HARNESS] start team=0`).
- `[ANV-THEIRSTART]` assumed (6626,3262). BARb placed at (6899,684), **2,590 away** (see Sight gaps).

## 2. The game, minute by minute

Ours / the players' median (swing.py, vs_winners `--map`). Builders include the commander.

| min | metal inc | energy inc | army | extractors | builders | metal bank |
|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | 30 / 70 | 0 / 0 | **1 / 3** | 1 / 1 | 569 / 764 |
| 2 | 6.6 / 8.9 | **50 / 120** | 117 / 155 | 2 / 3 | **1 / 2** | **387 / 190** |
| 3 | 8.9 / 13.5 | 110 / 150 | 279 / 341 | 3 / 5 | **1 / 3** | 91 / 120 |
| 4 | 11.2 / 15.8 | 117 / 150 | 399 / 547 | 4 / 7 | 2 / 4 | 35 / 275 |
| 5 | 13.0 / 22.7 | 137 / 220 | 561 / 772 | **4 / 10** | 2 / 6 | 449 / 217 |
| 6 | **13.5 / 34.1** | 144 / 290 | 648 / 942 | **5 / 15** | **3 / 8** | 580 / 296 |
| 7 | 13.5 / 38.7 | 144 / 350 | 906 / 1822 | 8 / 16 | 3 / 9 | 381 / 366 |
| 8 | 24.9 / 41.0 | 184 / 430 | 1556 / 2843 | 10 / 17 | 3 / 9 | 416 / 62 |
| 9 | 26.1 / 47.9 | 214 / 510 | 2204 / 2637 | 11 / 22 | 3 / 10 | 479 / 205 |
| 10 | 29.5 / 54.8 | 231 / 580 | 2453 / 3001 | 12 / 24 | 4 / 9 | 994 / 223 |
| 11 | 34.1 / 47.9 | 325 / 560 | 2855 / 3190 | 14 / 21 | 6 / 13.5 | **1363 / 165** |
| 12 | 28.4 / 51.3 | 338 / 640 | 3827 / 3130 | 16 / 22 | 5 / 14.5 | **1886 / 730** |
| 13 | 34.1 / 55.5 | 338 / 705 | 4199 / 3016 | 14 / 21 | **5 / 15.5** | 2045 / 1122 |
| 14 | 27.2 / 49.0 | 405 / 820 | 4403 / 3243 | 11 / 21 | **6 / 19** | 1818 / 1264 |
| 15 | 10.0 / 18.1 | **58 / 550** | 4133 / 3431 | 7 / 8 | 5 / 16 | 1528 / 0 |
| 18 | 43.1 / 13.5 | 220 / 530 | 1947 / 3735 | 1 / 5 | 11 / 10 | 519 / 788 |
| 23 | 11.2 | 52 | **0** | 4 | 4 | 1200 (full) |
| 31-37 | 2.0 | 30 | 0 | 0 | 1 (commander) | 1000 (full) |

`check_game.py` reports:
- energy stalls at minutes 2, 7, 8, 9, 12, 13, 15 and 16;
- metal WASTE at 16 and from 23 on, and energy WASTE at 19, 24-27 and 31-37.

`vs_winners` ranks these as the largest gaps:
- metal bank at 2:00 (387 vs 190, 11.6 spreads);
- builders at 13:00 (5 vs 15.5) and 14:00 (6 vs 19);
- army at 13:00 (4,199 vs 3,016, above).

### Opening (0:00-3:00)

- **0:01: the plan opens with an extractor, then the lab** (`[ANV-ORDER] f=43 order mex@1368,2728 > lab@1520,3680 >
  mex@1176,3336`, `mex@1368,2728 first`).
  - The first extractor was done at 0:32 and the Bot Lab at 0:55, after 1 extractor and 0 energy buildings.
  - The players open with 3 extractors and 2 energy buildings before the lab (`mex_before_lab` 3, `energy_before_lab`
    2), and finish the lab at 77 s.
  - The commander's Solars came only after the lab, at 1:45, 1:59, 2:14 and 2:25. Energy hit 7/1200 at 2:00 (STALL).
- **Lab type was not a decision.** The first pick offered only `lab:armlab` (`[ANV-PICK] f=43`: candidates `mex x2,
  lab:armlab, energy:armsolar, convert:armmakr`). No `lab:armvp` was weighed, although our own `[ANV-SLOPE]` line gives
  the Vehicle Plant the least climb (`armlab=0.412 armvp=0.109`).
  - The 3 winners on this map opened a Vehicle Plant: by 3:00 they had `vp=1.0, cv=2.0, fav=10.7` (`check_game`,
    `replays.db`). They made about 11 Rovers and 2 vehicle constructors.
  - The first pick that weighed `lab:armvp` came at 3:52 (f=6987). The Vehicle Plant was finally built at 17:57.
  - This is a PRIORITY 1 gap: a decision every player makes, which we did not make.
- **The lab made fighters before any constructor.**
  - Ticks came out at 1:01, 1:09 and 1:33 (`[ANV-FAC] execute armflea fighter`), then Pawns from 1:58.
  - The first Construction Bot came at 3:00 (`f=4710 execute armck constructor`).
  - Builders were 1 (the commander alone) until 3:00. The players had 2 at 2:00 and 3 at 3:00.
  - First armed unit at 56 s; the players' first is at 96 s. The army was ahead of their curve at 2:00 (117 vs 155
    is close to their median) while the economy was under every winner.
- **3:04: the first constructor's first job was a second Bot Lab** (`[ANV-ORDER] f=5528 u=20598 order lab@1520,2864
  first`). Metal bank was 91 at the time.
  - It was finished at 6:37. Our 1 constructor spent 3:04-6:37 on it.
  - At 6:00 we had 5 extractors; the players had 15.

### Mid game (3:00-13:00)

- **Builders stayed at 3 from 6:00 to 9:00 and 5-6 at 11-14** (players 8-10, then 13.5-19). We were under every winner on
  extractors (11 vs 22 at 9:00) and energy (214 vs 510) all the way.
- **Small attacks into their base, 3:28-6:02.** The army went to `attack (7200,848)` and similar points with n=4-11, on
  `enemy=310-900` (the estimate). Lost 500 to 6:00, killed 278. These were their extractors and Guards (`corllt`, heard by
  `[ANV-HEARD]` from 5:30).
- **Scouts sent one at a time into the seen base.**
  - The Tick `#15060` found the base at 3:05 and died there.
  - Then a Tick at 3:06 and Pawns at 5:30 and 5:39 were each sent alone to (7200,848). Each died on the way at about
    (6500,1000), to Guards (`[ANV-SCOUT] end ... dead`).
  - The e2e001-002 lone-Pawn pattern is back.
- **Metal banked while energy stalled, 10:00-14:00.** The metal bank grew to 994, 1363, 1886 and 2045 (the store nearly
  full at 13:00: 2045/2100). Energy read 1, 0 and STALL at 12:00-13:00.
  - Energy income was 338 against the players' 640-705.
  - That is about 2,000 metal unspent while builders were 5 (players 15).
- The army grew to 4,199 at 13:00. That is above the players' 3,016, but it was nearly all Pawns: 75 Pawns built
  (`[ANV] built armpw`) against 9 Hammers, 7 Rocketeers, 5 Warriors and 8 Blitzes. We stayed tier 1 all game
  (`lab=x/0/0`). BARb's advanced lab came at 14:00.

### The swing: 12:23-15:30, attack north while the base falls

- **12:23: `attack (7200,848) n=44 ours=7882 enemy=4831`.** At 12:29 the target became (3872,880), a forward point in
  the north. The army stayed on (3872,880) and (3864,152) (`raid`) until 14:03.
  - At 13:38 `[ANV-ARMY]` read `enemy=13692` (from 6,927), with 31 units still on the raid.
- **13:45-14:03: their army walked into our main base.**
  - `[ANV-FOES]` at 14:00 shows 7 Levelers, 4 Raiders and a Mist at (1400-2400, 2900-3600).
  - At f=25305 `[ANV-SAFE]` constructors at (1444,3586) were leaving from `corlevlr` #5627, #6573, #18822, #23227, #27530,
    #28235 and #31807, `dps_in=893 t_die=0.6`.
- **14:03 (f=25310): the army chose `defend (2960,144)`, 3,600 from the base under attack**, and held it (`defend kept
  (2960,144)`) until 15:32.
  - The same line's front estimate put `1377,3694:831` at our home, the lowest on the list, while the 7 Levelers stood
    there.
  - Its held value for home was `w=1463 (armadvsol=436)`. For (2960,144) it was `w=13313 (armlab=5910)`, the forward Bot
    Lab.
  - **The defence weighed a forward lab over the main base, and measured the threat at home far below what our own
    `[ANV-SAFE]` saw in the same frame.**
- Result: static went from 3,750 (14:00) to 990 (15:00), extractors from 11 to 7 and energy income from 405 to 58.
  Losses ran from 2,481 (13:00) to 9,311 (15:00), against 1,596 to 3,281 killed in the same span.
- After that the army defended in pieces (n=1-10, `retreat` and `defend` swaps every few seconds, 16:00-17:45). Army fell
  to 1,947 at 18:00 and 985 at 19:00, and was 0 from 23:00.

### Late game (18:00-37:40): the commander idle with full stores

- 17:57 Vehicle Plant, Blitzes at 18:09-20:34, a Bot Lab at 21:54. Nothing was finished after 25:16.
- From 23:00, metal was full (WASTE). From 31:00 only the commander was left, at the map corner (4,70), with 1000/1000
  metal and energy.
- **It re-searched its job every 15 frames for 7 minutes and never built** (`[ANV-PICK] f=60013` and `f=60028`, the same
  list). Every option was negative:
  - `mex@1160,216 v=-116`;
  - `lab:armlab@144,432 v=-269`;
  - `convert v=-2409`;
  - `energy:armwin v=-2433`.
- That is 120 picks a minute, `jobs=2154 ms/1495 calls` a minute, and builders=2,222 ms of AI time a game minute **for one
  unit** (`[ANV-TIME] f=59400`). This is *querytardation*: the same question, the same answer, nothing changed.
- A player with 1000 metal and a commander builds the lab (or Guards) and fights on. Ours waited for the end.

## 3. Fights and targeting

Our army fires through fight orders, so the engine picks the targets. What the logs show:

- **The wrong place, not the wrong target.** The main loss (13:45-15:30) came with the army 3,600 away, on raid/attack
  points in the north (extractors at (3864,152), the forward point (3872,880)), while 7 Levelers razed the base and its
  constructors. That is buildings shot while their units killed ours.
- **Units in reach not firing** (`check_game` micro, unit-seconds): `idleInRange` was 55 at 13:00, 32 at 15:00, 66 at
  16:00 and 64 at 17:00. Contact was 140/136/154/218 in those minutes. About a third of the contact time at 16-17 was
  idle with an enemy in reach.
- **A composition the enemy's units are built to beat.** Our army was massed Pawns (cheap, light, short-ranged). The
  enemy's mix line at 14:03 lists `corlevlr x8.5 (dps=623 hp=1400 c=220)`, a high-damage riot unit, and `corraid x5.3
  (hp=2000)`.
  - Facts the army line already holds: one Leveler's damage per second over a clump of 370-hp Pawns.
  - Trade 13:00-15:00: killed 1,685, lost 6,830.
  - Not a counter table: the unit-facts mismatch is visible in our own log, and the decision did not use it.
- No overkill pattern was readable from the logs; the deep capture (`game_view`) is the place to check.

## 4. Perf

- **One frame over 33 ms: 45 ms at f=33371 (18:32)**, all in the builders (`worst_jobs=jobs=45/1, mex=44/2,
  mex.note=43/98`). `perf_check` on this tape should flag it.
- Before 9:00, AI time was 62-481 ms a game minute. It was 1.5-2.9 s a game minute from 13:00 on, and stayed 2.1-2.3 s
  with one unit (29:00-37:00). That growth is not bounded by the units in use (see the idle commander above). It is the
  first thing `perf_check --cost` on this tape will show.

## 5. Sight gaps

Truth: `[HARNESS] stats` army_m/static_m for team 1. Known: `enemyArmyKnown` in `[ANV-CHECK]`, and `enemy=` (with the
unseen estimate) in `[ANV-ARMY]`.

| min | enemy army known / true | `[ANV-ARMY]` enemy (incl. unseen) | their static true |
|---|---|---|---|
| 3 | 0 / 240 | 1,155 | 1,140 |
| 6 | 360 / 970 | 880 | 2,730 |
| 9 | 700 / 2,260 | 2,309-3,498 | 5,815 |
| 10 | 1,700 / 3,280 | 4,418 | 7,080 |
| 12 | 1,486 / 5,086 | 4,831 (12:23) | 11,273 |
| 13 | 1,841 / 4,976 | 5,044 | 12,141 |
| 14 | 3,531 / 5,696 | 13,906 | 15,716 |
| 18 | 4,690 / 6,460 | - | 29,701 |
| 22 | 7,505 / 11,910 | - | 49,661 |

- **Their start: assumed (6626,3262), truth (6899,684), 2,590 off.**
  - The scout Tick searched (6626,2682), (6626,3262), (6626,2102), (6626,3552) and (8076,6018) from 1:02 to 2:18.
  - It found extractors at (8076,72) at 2:58 and died near (7744,1023) at 3:05.
  - The army's belief moved to (7200,848) by 3:30 (`[ANV-RAID] their_home`).
  - Class: **inferable by a player**: start boxes and spot layout; a player scouts the likely corners first. Whether
    BAR's pregame shows the enemy's chosen start in "choose in game" was not checked here. If it does, this is **in a
    player's sight**.
- **Seen enemy army ran at 30-70% of the truth all game.** The unseen estimate in `[ANV-ARMY]` (`enemy=`) was close to
  or above the truth from 9:00 (4,831 vs 5,086 at 12:23), so the attack choice did not rest on the seen count alone.
  - Class: **in a player's sight if scouted**. Not script blindness.
- **The base raid at 14:03 was in our sight.**
  - `[ANV-SAFE]` listed the 7 Levelers by id at (1400,3600) in the same frame that `[ANV-ARMY]` put the home threat at
    831.
  - Class: **in a player's sight, and in ours**. The fault is the defence choice reading a different (stale or
    radius-limited) threat than the builders' safety, not a missing fact. Worth checking which threat map
    `[ANV-ARMY] front` reads.
- Their tier 2 (advanced lab 14:00, `armyM` tier-2 1,380 at 16:00, 15,090 at 24:00) and experimental lab (24:00): our
  `mix=` list showed `corah` (an advanced-lab unit) at 14:28.
  - Class: **in a player's sight when met**. No decision on our side changed tier in response (we stayed tier 1).
- No new script blindness in the logs this game.

## 6. Bottom line

- **Load fixed.** The gate01 crash (`getDepthMod`) is gone, and the full game and the gate tape (28.6 MB) are recorded.
- **Loss at 37:40.** We were below the 1v1 winners on this map on economy and army from 3:00, and on economy all game.
  The army reached the players' level at 12:00-14:00 on nearly all Pawns, then was thrown at the north while the base
  fell.
- **Top causes, in the order they cost:**
  1. Builders: 1 to 3:00, 3 to 9:00, 5-6 at 11-14 (players 3, 9, 15-19). The lab made Ticks and Pawns first, and the
     first constructor built a second Bot Lab (3:04-6:37). Extractors 5 vs 15 at 6:00.
  2. 14:03 defence at (2960,144) while 7 Levelers razed the main base. The home cluster's threat read 831 and its held
     value 1,463, against the forward lab's 13,313.
  3. Lab type never weighed at the start (only `armlab`). The winners here open a Vehicle Plant.
  4. Metal banked to 2,000 while energy stalled at 10-14 (energy 338 vs 640-705).
  5. The commander idle for 7 minutes with full stores: every option negative, re-searched 120 times a minute
     (querytardation; 2.2 s AI time a game minute for one unit). One frame over 33 ms (45 ms at 18:32).
