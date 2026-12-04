# gate12: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 19:15, launched by `tools/swing.py runs/gate12` into `runs/gate12/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first real game of c8ee6cb (querytardation on gate11: wrecks kept
while out of the answer, idle builders mend nothing, the order watch reads past the slowest arrival, fight spacing
max(2r, blast+r)) and 848dd7d (plans tried first by building).

**Result: loss at 26:53** (`[HARNESS] decided f=48397`, `RESULT winners=1` at f=48596; swing.py: `LOSS at 26:53
(winners=1); below the players on both from 3:00`). The harness decided on losses: killed 6,518 / lost 27,060 (gate11:
6,711 / 34,310). Our commander was alive at the decision (`decided ... dead=false`, last contact 26:48-26:53 `leave=11`,
2,757 -> 169 hp, LOW) and dead at the final frame (`final f=48596 dead=true`). 1.5 minutes longer than gate11.

BARb (the situation we faced): one Cortex lab, its advanced lab at 12:00-13:00 (`lab=1/0/0` at f=21600, `lab=1/1/0` at
f=23400), no experimental lab; at the decision army 18,124 (`armyM=1004/17120/0`: almost all tier 2), static 61,479, metal
income 190.2, energy income 2,287, 30 extractors + 13 advanced, 29 builders, 9 nanos, 9 converters, 1 fusion.

The record is on disk:
- demo `runs/gate12/g00/demos/2026-12-04_18-15-23-382_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate12/results.json`, `runs/gate12/check_game.txt`, `runs/gate12/vs_winners.txt`,
  `runs/gate12.swing.txt`.

Pace: 1-5 real s per game minute (check_game); no lag minute. The whole game ran in ~95 real seconds.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`). n is 3 up
to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8, ~10 at 26) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2`, frames ran to 48,596. No crash,
  `script_errors: 0`. `[ANV-INIT] blocked by the game:` the same list as gate11 (`armwin`, the sea defs).
- Placed at (1377,3697) (`[ANV-START] placed (1377,3697) sent (1378,3698)`), the same spot as gate03-11. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: check_game `constructors`. Bank, killed / lost: `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **3.1 / 8.9** | 50 / 70 | 0 / 0 | **1 / 3** | 1 | 307 | **0** | 0 / 0 |
| 2 | **6.6 / 8.9** | 104 / 120 | 54 / 155 | **2 / 3** | 3 | **0** | 680 | 0 / 0 |
| 3 | **11.2 / 13.5** | 124 / 150 | 216 / 341 | **4 / 5** | 3 | **0** | **1,388/1,400** | 0 / 0 |
| 4 | **11.2 / 15.8** | 124 / 150 | 434 / 547 | **4 / 7** | 3 | **0** | 196 | 43 / 10 |
| 5 | 13.5 / 22.7 | **124 / 220** | 713 / 772 | 7 / 10 | 3 | 2 | **1** | 43 / 64 |
| 6 | 18.1 / 34.1 | 171 / 290 | 1,208 / 942 | 7 / 15 | 4 | 42 | **2** | 173 / 64 |
| 7 | 22.7 / 38.7 | 221 / 350 | 1,649 / 1,822 | 9 / 16 | 5 | 71 | 710 | 346 / 118 |
| 8 | 24.9 / 41.0 | 278 / 430 | 2,198 / 2,843 | 10 / 17 | 7 | 34 | **1** | 346 / 233 |
| 9 | 24.9 / 47.9 | 288 / 510 | 3,038 / 2,637 | 10 / 22 | 7 | 93 | 301 | 518 / 403 |
| 10 | 22.7 / 54.8 | 310 / 580 | 3,146 / 3,001 | 9 / 24 | 10 | **0** | 1,463 | 518 / 786 |
| 11 | 27.2 / 54.8 | 407 / 580 | 3,631 / 4,242 | 11 / 25 | 12 | **0** | 1,889 | 518 / 822 |
| 12 | 32.6 / 54.8 | 392 / 580 | 4,150 / 3,881 | 13 / 25 | 10 | **0** | 1,780 | 801 / 1,523 |
| 13 | 34.1 / 54.8 | 372 / 590 | 4,954 / 3,121 | 14 / 25 | 10 | **0** | 1,436 | 887 / 1,625 |
| 14 | 36.4 / 54.8 | 465 / 660 | 4,915 / 3,586 | 15 / 25 | 9 | 185 | 1,049 | 1,747 / 2,948 |
| 15 | 24.9 / 54.8 | 451 / 580 | 5,786 / 3,586 | 15 / 25 | 7 | **0** | **0** | 2,457 / 3,516 |
| 16 | 27.9 / 54.8 | 582 / 580 | 5,788 / 4,480 | 14 / 25 | 11 | 153 | **0** | 2,708 / 3,657 |
| 17 | 33.0 / 54.8 | 675 / 590 | **3,985 / 4,440** | 14 / 25 | 18 | 61 | 10 | 4,025 / 5,741 |
| 18 | 38.7 / 54.8 | 708 / 580 | 4,071 / 3,735 | 16 / 25 | 18 | **0** | 1,900 | 4,445 / 7,182 |
| 19 | 54.2 / 54.8 | 788 / 580 | 5,280 / 3,735 | 21 / 25 | 16 | 240 | 126 | 5,125 / 7,877 |
| 20 | **73.1 / 54.8** | 817 / 580 | 5,711 / 3,735 | 20 / 25 | 15 | 446 | 16 | 5,125 / 9,747 |
| 21 | 34.1 / 54.8 | 851 / 580 | 6,901 / 3,735 | 14 / 25 | 17 | 518 | 2,007 | 5,125 / 10,157 |
| 22 | 31.4 / 54.8 | 934 / 580 | 6,351 / 3,735 | **10 / 25** | 21 | 9 | 3,114 | 5,235 / 11,340 |
| 23 | 28.2 / 54.8 | 987 / 580 | 6,703 / 3,735 | **6 / 25** | 23 | 192 | 3,421 | 6,235 / 12,584 |
| 24 | 26.6 / 54.8 | 1,022 / 580 | 6,810 / 3,735 | 6 / 25 | 27 | 134 | 3,395 | 6,235 / 13,366 |
| 25 | 19.8 / 54.8 | 1,012 / 580 | 7,293 / 3,735 | 7 / 25 | 26 | 50 | 3,372 | 6,235 / 15,581 |
| 26 | 27.4 / 54.8 | 828 / 580 | 6,599 / 3,735 | 7 / 25 | 16 | 33 | 2,899 | 6,475 / 23,142 |
| 26:53 | 26.9 | 797 | 5,316 | 7 | - | 350 | 2,702 | 6,518 / 27,060 (decided) |

Notes on the table:
- check_game: **metal STALL at 2, 3, 4, 5, 10, 11, 12, 13, 15, 18 (10 minutes; gate11: 1)**; energy STALL at 1, 5, 6, 8,
  15, 16, 17, 20 (8; gate11 8); energy WASTE at 3 (`[ANV-CHECK] t=3m metal=STALL energy=WASTE 63.7/s`: 1,388 of 1,400
  energy with 0 metal); **metal WASTE: none** (gate11: the store 98-100% full at 17-19, 22-24). This game was metal-starved,
  not metal-wasting.
- Extractors under every winner on this map at 1-10 (4 at 3-4 against 5-7, 10 at 8-9 against 17-22), never at the median
  (most: 21 at 19:00), then 21 -> 6 at 19-23: 48 built, 7 standing at the decision (gate11: 56 built, 9 standing).
- Energy under every winner to 15:00 (124 at 3-5 against 150-220), at or above the median from 16:00 against winners whose
  games had ended. check_game's wider yardstick has it under every minute (708 vs 2,037 +-1,163 at 18:00).
- Builders 3 from 2:00 to 5:00 (winners 3 -> 4 -> 6), 7 at 8-9 (wider yardstick 10.6-12.4), 15-27 at 19-25.
- Army near or above the 3 winners' median from 6:00 (n=3 to 10:00) except 7-8, 11 and 17; check_game's wider yardstick:
  under at 1-5 and 10-26 (6,901 vs 15,070 +-5,363 at 21:00).
- Labs: Bot Lab 0:31, Vehicle Plant 3:27, Vehicle Plant 10:07, Hovercraft Platform 13:59, **Advanced Bot Lab 14:21** (the
  first advanced lab of the gate series; gate11 had none). `lab=4/1/0` from 15:00, `lab=2/0/0` at the decision.
- Composition (`[ANV] built`, whole game): 42 Pawns, 30 Tumbleweeds (`armvader`, 15:02-25:07), 27 Hammers, 18 Fleas, 15
  Stouts, 10 Janus, 8 Anacondas (`armanac`, hover on a dry map), 7 Flashes, 5 Warriors, 3 Rovers, 1 Beamer; 39 Construction
  Bots, 15 Construction Vehicles, 5 Construction Hovercraft, 4 Advanced Construction Bots (21:33-24:51), 2 Beavers; 48
  extractors, 1 Twilight, 21 Solars, 5 Advanced Solars, 10 Energy Converters, 5 LLTs, 6 radars, 1 Construction Turret.
  The advanced lab made only Tumbleweeds (crawling bombs) and builders: our tier-2 army was 65-780 metal all game
  (`armyM=.../65/0` at 17:00, `.../780/0` at 25:00) against theirs 1,760 at 15:00 -> 17,120 at the decision.

### Opening (0:00-5:00): the lab first, then a Vehicle Plant on 6.6 metal income

- **0:00**: Solar 0:12, **Bot Lab 0:31**, extractors 0:39, 1:03, 2:01, 2:30, Construction Bot 1:05, first Pawn 1:43.
  The f=1 pick weighed one lab, `lab:armlab@1488,3664 v=1578`. The 3 winners here opened a Vehicle Plant (check_game by
  3:00: `vp=0/1.0 lab=1/0.0 fav=0/10.7`).
- **2:03 (f=3676): the commander's next job was a second lab**, `lab:armvp@1360,3520` (`[ANV-PICK] f=3676 u=15646 ...
  mInc=6.6 ... left=517`), finished at 3:27. The nearest open extractor in that pick was valued `mex:armmex@616,5320
  v=-29753 ... risk=36900 raid=4.1`: far extractors read as raided. The commander built no extractor from 2:30 to 4:01.
- Metal store at 0 from 2:00 to 5:00 (STALL 2-5) while the energy store filled (1,388/1,400 at 3:00, WASTE), then emptied
  at 4-6 (energy STALL 5-6).
- Stale replans in the first three minutes: 6 (gate11: 3), all `economy`: `f=1936 ... m=305 e=1 where it foresaw (0, 1) m=0
  e=1250 at 64 s`, `f=2341 ... m=191 e=13 where it foresaw m=260 e=0`, `f=2342`, `f=3676 ... m=2 e=792 where it foresaw m=67
  e=17 at 44 s`, `f=4171`, `f=4546 ... m=0 e=1397 where it foresaw m=0 e=1350 at 73 s`.
- vs_winners on this map: `mex_before_lab 0 vs 3`, `energy_before_lab 1 vs 2`, `lab_s 31 vs 77 (gap 3.76)`,
  `first_armed_s 92 vs 96`.
- vs_winners top gaps: `2:00 m_bank 0 vs 190 (gap 11.18)`, `lab_s 31 vs 77.5 (3.76)`, `1:00 m_bank 307 vs 764 (2.26)`,
  `5:00 e_inc 124 vs 220 (1.92)`, `5:00 m_bank 2 vs 217 (1.76)`, `5:00 mex 7 vs 10 (1.50)`, `5:00 builders 3 vs 6 (1.50)`,
  `4:00 mex 4 vs 7 (1.50)`. check_game: `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`,
  `minute 1 energy 50 vs 76.1 (-1.9)`, `minute 4 constructors 3 vs 5.3 (-1.4)`, `minute 17 army 3985 vs 8844 (-1.4)`.

### Swing: below the players on both from 3:00

`Below the players on both from 3:00 (frame 5400): economy and army - metal income ours 11.20 vs the players 13.50`, the
same minute as gate11. First under the median two minutes running: metal income, energy income and extractors 1:00, army
2:00.

The decisions in the half minute before it (swing.py, 2:30-3:00):
- the army (3-4 Pawns) on `defend kept (1377,3694) n=3 ... ours=380 enemy=953 unseen=953`: at home, against an enemy army
  it only estimated (953 unseen; the truth at 3:00 was 215);
- the scout `armpw#18739` looking at (6626,2538) and (6626,2248), the box centre, then sent to (8076,72) (`t=33`), see 5;
- `[ANV-RAID] f=5400 their_home=7496,5872`: their base moved to the empty south-east corner at 3:00;
- the builders on `armmex@146`, the Vehicle Plant (`armvp@199`) and an LLT (`[ANV-WALK] f=5400`); `[ANV-SIM] f=5400
  m=0.0/1300 e=1388.1/1400 make=11.18/124.00`.

### 5:00-12:00: attack the wrong corner, then their base, then defend

- **5:31 (f=9937): `attack (7496,5872) n=10`**, the empty south-east corner (their_home since 3:00), to 6:07 with detours
  to (2732,2945)-(3339,2941). 6:34 `attack (6626,1088) n=11-13`, their real base (288 off), killed 173 -> 346 at 6-7.
  6:48-7:18 `raid` over the middle (5256,3112), (4808,3432), (5144,4136). From 7:18 `defend` at home and (2432,3744).
- check_game `army idle while stronger` at 2-5 and 8-14; `[ANV-CHECK]` `attack=0 raid=0 defend=N` at every minute 8-14.
- Extractors 9-15 at 10-14 with the metal store at 0 (STALL 10-13).

### 12:00-17:00: two attacks of 40 called off in seconds; the army split into single-unit intercepts

- **12:43 (f=22897): `attack (6626,798) n=40 ours=8975 enemy=4923`**, kept to f=22957 (2 s). From f=22987 the units
  answered raiders one at a time: `intercept (2000,3296) n=1 ... [raider=corak#26089 seen=true ... save=armmex]`.
- **15:20 (f=27607): `attack (6626,798) n=40 ours=11367 enemy=5882`**, kept to f=27937 (11 s), then `intercept
  (1624,3672) n=8 ... [raider=corthud#23414 seen=false ... save=armalab t=41]` and `defend (2224,432) n=1`.
- 12:46-17:04: the groups changed mode every 1-3 s, most of them `n=1` (`intercept (1704,3816) n=1`, `intercept (1624,3672)
  n=1`, `defend (3520,5472) n=1`, `retreat (1377,3694) n=1` ...): 393 mode changes in the game.
- 17:00: army 5,788 -> 3,985 (lost 3,657 -> 5,741, killed 2,708 -> 4,025, harness) as their tier 2 came (`corcan`,
  `corpyro` in the 15:20 `mix`; their tier-2 army 1,760 at 15:00, 3,960 at 16:00).

### 17:00-23:00: the commander out front, extractors 21 -> 6

- **The commander fought in the middle** at 18:10-22:14 (`[ANV-SAFE] f=32715 armcom #15646 fight at (3762,3558) ...
  foes=1 [cormort#16099]`, 2,400 from our start; check_game contacts `18:10-18:32 fight=8 leave=31 hp 3700 -> 2189`,
  `19:42-19:56 leave=16 hp 810 -> 666`). One D-gun in the game (`[ANV-DGUN] f=33735 at corthud#14585`).
- Metal income 54.2-73.1 at 19-20 (at/above the median), extractors 21, then 21 -> 6 at 19-23 while the army sat on
  `defend` (49 units at 23:00). Rescues: **`sent=0` every minute of the game**; refused `dies` 1-37 a minute at 11-25,
  `worth<cost` 1-36 at 7-24.

### 23:00-26:53: their tier-2 army at our base

- `[ANV-FOES] f=46800`: `cormort`, `corpyro`, `corthud`, `corcan` at (1660-2085, 3076-3516), 300-700 from our start.
  Lost 15,581 (25:00) -> 27,060 (26:53); army 7,293 -> 5,316; the Advanced Bot Lab lost (`lab=2/0/0` at the decision).
  check_game micro: `idleInRange 138` unit-seconds against `fired 128` at 26:00.

## 2. Decisions

- **The army's orders are moves, never attack-move.** `Game::fight_to` (CMD_FIGHT) has no caller in core-rs; the army
  orders units with `g.move_to` (CMD_MOVE) only (army.rs, 10 call sites); the one `g.attack` is the builders' rescue
  (econ.rs:2278). Units fire on the way by fire-at-will. No `fight` command for the army this game.
  - It did not trade much: killed 6,518 / lost 27,060. It held ground only at home; check_game `army idle while stronger`
    at 2-5 and 8-14, and `more units idle with a target in reach than firing` at 22, 24, 26.
- **Orders**: 152 `[ANV-ORDER] ... resent` (82 `armmex`, 27 `armmoho`), all with `the slowest order took 30`; **0 lost**;
  **12 never held**: 1 `armadvsol at (1424,3904)` (f=12077) and **11 `armmoho`** (Advanced Metal Extractor) at
  (1256,3704), (1176,3336), (536,4536), (1336,5272), (584,4088) from f=39110 to f=46742, by the 4 Advanced Construction
  Bots (u=29598, 29070, 10818, 28042). 2 `[ANV-DROP]`: `f=42841 u=29070 armmoho at (1176,3336) after 75 frames, builder at
  (954,3418) can_build=true`, `f=44386 u=10818 armmoho at (584,4088) after 73 frames`. Slowest order delay: **30 frames**
  (`[ANV-DELAY] f=31 u=15646 armsolar sent f=1 held after 30 frames`).
- **`[ANV-PLAN] stale`**: 341 in the game (gate11: 166): 192 `economy`, 117 `a building lost on its ground or nearest it`,
  13 `its order was dropped`, 11 `its next site can't be built`, 5 `a fighter of theirs reaches the next site`, 3 `done`.
- **Enemy start**: see Sight gaps. `their_home` (`[ANV-RAID]`) was (6626,3262) to 3:00 (2,592 off), **(7496,5872) at
  3:00-7:00, 5,222 off** (the army attacked it at 5:31), (6771,942) from 7:00 (288 off), (6626,798) from 12:00 (296 off).
- **Scouting** (check_game): 18 sent, 13 looked, 1 wedged, 4 died; first 1:44 (`armpw#18739`).
- **Labs**: a second lab at 2:03 on 6.6 metal income (see the opening); a Hovercraft Platform at 13:59 on a map with no
  water; the Advanced Bot Lab at 14:21 made 30 Tumbleweeds and 4 builders, no tier-2 fighter.

## 3. Querytardation: AI time per minute

- AI time per minute (`[ANV-TIME]`): 69-111 ms at 1-6, 163-292 at 7-9, 661-1,253 at 10-15, **1,000-1,822 ms at 17-26**
  (builders 309-1,377 ms, army 156-466). gate11: 1,066-1,910 at 15-24: the same level.
- 341 stale replans (gate11 166), 192 of them `economy`: twice gate11's count of plan searches thrown away.

## 4. Frames over 33 ms: 20 (gate11: 17)

`[ANV-TIME]` per minute: 1:00 1 (36 ms at f=1), 2:00 1 (36), 10:00 2 (41), 17:00 2 (42), 22:00 2 (40), **23:00 5 (58 ms at
f=39631)**, 25:00 4 (43), 26:00 3 (44). f=39631: `[ANV-PLAN] f=39631 u=29598 stale: a building lost on its ground or
nearest it, 4 jobs left` -> `[ANV-ORDER] f=39631 u=29598 n=18 ... order mex@536,4536 > mex@616,5320 > ...` -> `replanned
... other job armmoho@536,4536 (planned armmoho@1176,3336)`: an 18-job plan search for an Advanced Construction Bot whose
moho orders were then never held.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew" (`budget` in `[ANV-ARMY]`, buildings seen).

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 546 / 215 (2.54x) | 0 / 850 | 18.1 / 13.5 | 1 |
| 6 | 54 / 874 (0.06x) | 0 / 3,110 | 34.1 / 22.7 | 1 |
| 9 | 867 / 1,880 (0.46x) | 50 / 7,190 | 57.1 / 36.4 | 1 |
| 12 | 2,163 / 3,319 (0.65x) | 930 / 10,591 | 70.8 / 49.3 | 1 (T2 12:00-13:00) |
| 15 | 3,217 / 4,370 (0.74x) | 1,130 / 18,589 | 80.0 / 77.7 | 1/1 |
| 18 | 3,818 / 7,770 (0.49x) | 1,270 / 30,409 | 100.7 / 116.7 | 1/1 |
| 21 | 7,604 / 10,587 (0.72x) | 3,970 / 42,854 | 123.6 / 132.8 | 1/1 |
| 24 | 11,020 / 13,407 (0.82x) | 4,165 / 55,424 | 132.8 / 167.2 | 1/1 |
| 26 | 11,123 / 15,367 (0.72x) | 4,165 / 60,674 | 142.0 / 178.7 | 1/1 |

- **Their start: 4 minutes on the empty south-east corner, and the army sent there.**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262) v=6424`, `likeliest: (6626,3262)=6424
    (7496,5872)=6397 (7641,72)=6390`: the three nearly equal. Truth (6899,684), 2,592 off.
  - The scout looked at (6626,2828), (6626,2538), (6626,2248) (f=4927-5227, `seen=-0`), then at (8076,72) (f=6187,
    `seen=-0`; 1,327 from their start, outside its 429 sight), then (8076,6018). `their_home` moved at f=5400 to **(7496,5872),
    5,222 off**, and the army attacked it at 5:31 (`attack (7496,5872) n=10`).
  - At f=12067 the scout saw a `cormex` near (6626,1088); `their_home` became (6771,942) at f=12600, **288 off**, and
    (6626,798) from f=21600, 296 off. No lab of theirs was ever seen (`labs=-0` on every scout line; no `corlab`/`coralab`
    in `[ANV-FOES]`).
  - Class: **in a player's sight** (one look 1,330 closer to the north corner) and **inferable** (the start boxes' corners: the
    north one, 1,330 from the scout's (8076,72), was ruled out on a look that could not see it, and the south one taken).
- **Their army over-read 2.54x at 3:00, then undercounted 0.06-0.74x at 6-15** (0.06x at 6:00: 54 known of 874), 0.49x at
  18:00 when their tier 2 came, 0.72-0.82x at 21-26. Their income estimate 1.5x high at 6-9 (57.1 vs 36.4 at 9:00), close
  from 15:00. Class: **inferable** (their income, the clock) and in sight where the army met them.
- **Their buildings and tech**: buildings seen 4,165 of 60,674 at 26:00; their advanced lab (12:00-13:00) never seen. Their
  tier-2 units in the `mix` from 15:20 (`corcanx1.1(dps=336 hp=6000 c=560)`, `corpyrox2.1`); at the end `corsumo` x12 and
  `corcan` x11 in `[ANV-FOES]`. Class: in a player's sight if scouted; **inferable** from their income (49-190) and the clock.
- **Armada units in their army**: `[ANV-FOES]` lists `armpw#9510` (L at f=27000, seen at f=30105), `armflash#413`,
  `armjanus#31284`, and the army's enemy `mix` counts `armpwx1.1` from 15:00. The engine returned them as enemy units
  (getEnemyUnits), most likely our wrecks resurrected by them; the truth lines don't say. Not a sight gap; worth a check.
- **Radar blips guessed by speed flip every 0.5 s**: `[ANV-HEARD] f=25320 blip #9510 ... read as corck by its speed 9`,
  `f=25410 ... corlevlr by its speed 36`, `f=25425 ... cormh`, `f=25440 ... corsnap`, `f=25470 ... corhvytrans`. A player
  sees a blip as a blip; class: **hidden from players too** beyond its speed, but the guess should not change at every
  step of one unit's acceleration.

## 6. Bottom line

- **Loss at 26:53**, decided on losses (killed 6,518 / lost 27,060), the commander alive at the decision (169 hp) and dead
  at the final frame; their tier-2 army (17,120 of 18,124 at the decision) broke ours at our base at 25-26.
- Against the 1v1 winners on this map: below on both from 3:00 (gate11: 3:00); extractors under every winner at 1-10 and
  never at the median; energy under every winner to 15:00; metal income at/above the median only at 19-20.
- **What the two commits did** (c8ee6cb, 848dd7d): no metal WASTE (gate11: 17, store full 17-24); frames over 33 ms 20
  (gate11 17), AI time per minute the same; no `armwin` anywhere; but metal STALL 10 minutes (gate11 1) and 341 stale
  replans (gate11 166).
- **The three findings that matter most:**
  1. **The opening: lab at 0:31, then a second lab (Vehicle Plant) ordered at 2:03 on 6.6 metal income** (`[ANV-PICK]
     f=3676 ... lab:armvp@1360,3520`, the nearest extractor valued `v=-29753 risk=36900`): `mex_before_lab 0 vs 3`, `lab_s
     31 vs 77`, metal store 0 at 2-5 (`2:00 m_bank 0 vs 190`, gap 11.18), extractors 4 at 3-4 (winners 5-7), builders 3 at
     2-5 (winners 3-6). The winners here open a Vehicle Plant (`vp=1.0`, 10.7 Rovers by 3:00); we opened a Bot Lab and
     built the Vehicle Plant second. Below the players on both from 3:00.
  2. **The army never committed: two attacks of 40 called off within 2-11 s (12:43, 15:20), then single-unit intercepts
     flapping every 1-3 s**, `defend` at every check minute 8-14 and 16-26 (`army idle while stronger` 2-5, 8-14);
     killed 6,518 all game against lost 27,060. Its first attack (5:31, n=10) went to the empty south-east corner
     (`their_home=7496,5872`, 5,222 off). No attack-move: the army moves with CMD_MOVE only.
  3. **Tier 2 without a tier-2 army, and extractors lost without rescue**: Advanced Bot Lab at 14:21 (their advanced lab
     12:00-13:00), but it made 30 Tumbleweeds and 4 Advanced Construction Bots, whose 11 Advanced Metal Extractor orders
     were never held (f=39110-46742) and 2 dropped; our tier-2 army 65-780 against their 1,760-17,120. Extractors 21 -> 6 at
     19-23 with `rescues sent=0` all game (refused `dies`/`worth<cost`). The commander fought in the middle at 18-22
     (2,400 out, down to 666 hp), not at home.

## 7. check_game (`runs/gate12/check_game.txt`)

- `[ ok ] metal waste`; `[FAIL] metal stall: minutes 2,3,4,5,10,11,12,13,15,18`; `[FAIL] energy waste: minutes 3`;
  `[FAIL] energy stall: minutes 1,5,6,8,15,16,17,20`.
- `[FAIL] army idle while stronger: minutes 2,3,4,5,8,9,10,11,12,13,14`; `[ ok ] army did not move`; `[ ok ] builders
  idle while wasting`; `[FAIL] factory idle: minutes 9,14,17,20,22,23,25`.
- `[FAIL] micro: more units idle with a target in reach than firing: minutes 22,24,26`; `more units hit without replying
  than firing: 8`; `more outranged hits than shots fired: 8`; `units standing still under fire: 14,15,17,22`. `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors, constructors and energy every minute; army at 1-5, 10-26; factories at 3, 26.
- `NEXT JOB: extractors at minute 1 - find in the replays why the winners have 3 by then, and why we have 1`.
- Commander contacts: 21, from 3:36 to 26:53; 18:10-22:14 in the middle (3,700 -> 666 -> 1,751), 26:48-26:53 leave (2,757
  -> 169, LOW).
- Tool notes: check_game prints its checklist twice at the end of the file; its `killed/lost` columns (our `[ANV-CHECK]`
  count, 8,764 / 31,933 at 26:00) differ from the harness (6,475 / 23,142): the table above uses the harness.
