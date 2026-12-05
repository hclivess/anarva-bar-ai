# gate17: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-05 02:05, launched by `tools/swing.py runs/gate17` into `runs/gate17/g00`, on 02c3587 (the plan's lab:
its own pick and the army's turn from the forecast raid; `follow_plan` keeps a plan within one forecast step). Start rule:
choose in game (`startpostype=2`). Played to its end.

**Result: WIN at 23:20** (`[HARNESS] decided f=42014`, `RESULT winners=0`; swing.py: `WIN at 23:20 (winners=0); below the
players on both from 6:00`). Their commander fell to our army in their base (`[ANV-LAND] f=41989 armpw_emg on corcom`,
`f=42089 armham_arm_ham on corcom`; army `attack kept (6324,1316) n=142 ours=33558 enemy=4231`). Killed 21,256 / lost
36,935 at the decision: the win came by the commander kill, not by trades. First win on this map in the gate series
(gate16: loss at 30:29).

BARb (the situation we faced): one Cortex lab all game, its advanced lab at 16:00-19:00 (`lab=1/1/0`, tier-2 army 1,380-2,380
at 17-19), towers from 2:00 (`defM=90`), 3,405 by 15:00, 8,285 by 23:00; at the decision army 3,925, static 25,583, metal
income 82.5.

The record is on disk: demo in `runs/gate17/g00/demos/`, `infolog.txt`, `tape_0.txt` (39 MB), `runs/gate17/results.json`,
`runs/gate17.swing.txt`. The spectator ran check_game, vs_winners `--map`, `sim_check` and `decide --check` (outputs quoted
below; `overview.py` and `game_view.py` were not run by the spectator).

Pace: 1-5 real s per game minute; no lag minute. The game took ~1:45 real. **Frames over 33 ms: 56** (gate16: 0), the
worst 204 ms at f=32956 (18:18, builders); see §4.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2 ourLabs=armlab,armvp,armap,armhp`.
- Placed at (1377,3697) (`[ANV-START] ... best=(1378,3698) v=5704`), the same spot as gate03-16. BARb at (6899,684)
  (`[HARNESS] start team=1`), as in gate16.
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Banks, static, killed / lost: `[HARNESS] stats` team 0. Builders and labs:
`[HARNESS] tech` team 0. BARb: `[HARNESS] stats/tech` team 1 (the situation we faced).

| min | metal inc | energy inc | army | extractors | builders / labs | metal bank | energy bank | static | killed / lost | BARb army / towers / metal inc |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | 90 / 70 | 0 / 0 | **1 / 3** | 1 / 1 | **60** (winners 764) | 909 | 515 | 0 / 0 | 0 / 0 / 6.6 |
| 2 | 8.9 / 8.9 | **97 / 120** | 162 / 155 | 3 / 3 | 2 / 1 | **13** (winners 190) | 748 | 675 | 0 / 0 | 146 / 90 / 8.9 |
| 3 | 13.5 / 13.5 | **124 / 150** | **216 / 341** | 5 / 5 | 3 / 1 | 32 | **0** | 1,280 | 146 / 54 | 240 / 90 / 8.9 |
| 4 | 15.8 / 15.8 | 171 / 150 | **237 / 547** | **6 / 7** | 4 / 1 | **9** | 1,069 | 1,995 | 146 / 108 | 480 / 180 / 20.4 |
| 5 | **21.4 / 22.7** | 271 / 220 | **378 / 772** | **8 / 10** | 4 / 1 | 374 | 1,649 (full) | 2,436 | 266 / 183 | 770 / 360 / 22.7 |
| 6 | **27.7 / 34.1** | 278 / 290 | **648 / 942** | **11 / 15** | 5 / 2 | 411 | 1,438 | 3,013 | 386 / 237 | 1,090 / 450 / 22.7 |
| 7 | **27.2 / 38.7** | **305 / 350** | **1,158 / 1,822** | **11 / 16** | 6 / 3 | 124 | **0** | 3,642 | 386 / 237 | 1,450 / 540 / 27.2 |
| 8 | **24.9 / 41.0** | **305 / 430** | **1,989 / 2,843** | **12 / 17** | 6 / 3 | 76 | **0** | 3,947 | 386 / 451 | 2,075 / 915 / 27.2 |
| 9 | 41.0 / 47.9 | 413 / 510 | 2,662 / 2,637 | **17 / 22** | 12 / 3 | **0** | 71 | 5,177 | 386 / 451 | 2,515 / 1,095 / 27.2 |
| 10 | 47.9 / 54.8 | 521 / 580 | 3,283 / 3,001 | 23 / 24 | 18 / 3 | 189 | **23** | 6,582 | 386 / 697 | 3,610 / 1,370 / 27.2 |
| 11 | 61.7 / 54.8 | 554 / 580 | 4,295 / 4,242 | 28 / 25 | 17 / 3 | 500 | **0** | 7,817 | 506 / 1,050 | 4,150 / 1,370 / 29.5 |
| 12 | 67.4 / 54.8 | 754 / 580 | 5,706 / 3,881 | 29 / 25 | 17 / 3 | 300 | **0** | 10,427 | 891 / 1,686 | 5,070 / 1,460 / 34.8 |
| 13 | 82.7 / 54.8 | 887 / 590 | 5,822 / 3,121 | 33 / 25 | 16 / 3 | 1,288 | 2,804 | 11,795 | 1,239 / 3,958 | 5,730 / 1,460 / 39.4 |
| 14 | 79.1 / 54.8 | 1,074 / 660 | 6,423 / 3,586 | 31 / 25 | 17 / 3 | **2,754/2,900** | 3,100 | 12,468 | 1,579 / 5,392 | 6,595 / 3,030 / 44.0 |
| 15 | 96.2 / 54.8 | 961 / 580 | 8,648 / 3,586 | 30 / 25 | 18 / 5 | **3,038/3,050** | 3,006 | 12,345 | 2,939 / 6,353 | 6,390 / 3,405 / 44.0 |
| 16 | 77.1 / 54.8 | 988 / 580 | 11,622 / 4,480 | 32 / 25 | 19 / 6 | 2,518 | 1,147 | 12,596 | 4,170 / 7,435 | 5,360 (T2 lab up) / 4,065 / 47.9 |
| 17 | 70.8 / 54.8 | 1,176 / 590 | 8,040 / 4,440 | 30 / 25 | 20 / 7 | 2,227 | 3,339 | 13,147 | 6,448 / 13,812 | 4,280 (1,380 T2) / 4,085 / 51.3 |
| 18 | 67.5 / 54.8 | 1,234 / 580 | 10,094 / 3,735 | 26 / 25 | 20 / 8 | 1,037 | 3,798 | 12,675 | 7,303 / 17,321 | 4,720 (2,380 T2) / 3,980 / 57.8 |
| 19 | 72.2 / 54.8 | 1,137 / 580 | 12,326 / 3,735 | 28 / 25 | 18 / 8 | 153 | 3,469 | 12,475 | 10,783 / 20,783 | 3,480 / 2,680 / 48.6 |
| 20 | 74.4 / 54.8 | 1,120 / 580 | 14,345 / 3,735 | 31 / 25 | 16 / 8 | **0** | 3,535 | 12,702 | 14,973 / 23,267 | 2,220 / 5,370 / 62.4 |
| 21 | 74.8 / 54.8 | 1,124 / 580 | 13,603 / 3,735 | 30 / 25 | 16 / 9 | **1** | 3,748 | 12,776 | 15,670 / 28,238 | 2,700 / 6,045 / 64.7 |
| 22 | 82.8 / 54.8 | 1,104 / 580 | 16,316 / 3,735 | 32 / 25 | 10 / 9 | 881 | 3,299 | 13,051 | 15,670 / 31,183 | 2,820 / 7,805 / 111.2 |
| 23 | 71.6 / 54.8 | 1,087 / 580 | 17,262 / 3,735 | 27 / 25 | 11 / 9 | 370 | 2,981 | 13,127 | 18,505 / 34,577 | 3,685 / 8,285 / 83.0 |
| 23:20 | 62.7 | 1,187 | 16,005 | | | 0 | 3,842 | 12,881 | 21,256 / 36,935 (decided) | 3,925 / static 25,583 / 82.5 |

Notes on the table:
- **The opening's energy held** (the reverse of gate16): energy bank 748-909 at 1-2 (gate16: 0-1), 0 only at the 3:00
  sample. **Metal is now the short one**: bank 60 at 1:00 (winners 764), 13 at 2:00 (winners 190), 9 at 4:00. check_game:
  `[FAIL] metal stall: 4,9,20,21`, `[FAIL] energy stall: 3,7,8,9,10,11,12`, `[FAIL] energy waste: 5` (store full at 5:00).
- **Lab at 0:50** (`built armlab t=50s`; winners 70-82 s, `lab_s 50 vs 77.5`), after **three Solars (0:12, 0:22, 0:32) and no
  extractor** (`mex_before_lab 0 vs 3`, `energy_before_lab 3 vs 2`). First extractor 0:58; extractors 1 at 1:00 (winners 3),
  at the median at 2-3 (3, 5), under every winner at 4-8.
- **First armed unit ordered at 74.5 s** (`[ANV-FAC] f=2235 execute armpw fighter`), done at 86 s (`built armpw t=86s`);
  winners' first armed 85-110 s (`first_armed_s 74.5 vs 96`; vs_winners reads ours as ordered, the winners' from the
  `built` table). Builders: Construction Bot 1:14, 2:19, 3:24; 2 at 2:00 and 3 at 3:00 (winners 2, 3).
- **Below the players on both from 6:00 to 8:00** (metal income 27.7/27.2/24.9 against 34.1/38.7/41.0, under every winner;
  army 648-1,989 against 942-2,843, under every winner), then at the median by 9-10 and above it on everything from 11:00
  to the end.
- **Expansion 9-13**: extractors 12 -> 33 and constructors 6 -> 18 in four minutes (9:00 `con=12`, 10:00 `con=18`), metal
  income 24.9 -> 82.7.
- Labs: Bot Lab 0:50, Vehicle Plant 6:31, then 5 Bot Labs and 3 Vehicle Plants in all and a Hovercraft Platform at 20:14
  (`lab=9/0/0` at 21:00). No advanced lab all game. Converters from 4:54 (22 built, 15-16 standing from 20:00).
- Composition (`[ANV] built`, whole game): 166 Pawns, 122 Blitzes, 119 Maces, 15 Stouts, 14 Ticks (from 3:32), 7
  Centurions, 6 Rocketeers, 6 Rovers, 4 Anacondas; 22 Construction Bots, 6 Construction Vehicles, 4 Beavers, 2
  Construction Hovercraft, 3 Construction Turrets; 66 extractors (+4 Twilights), 45 Solars, 7 Advanced Solars, 22
  converters, 29 Sentries (LLT), 6 Beamers, 1 Claw, 1 Chainsaw, 4 radars.

### Opening (0:00-5:00): the plan was kept

- The commander's plan at f=1: `order energy@1384,3624 > energy > energy > lab@1488,3664 > mex@1256,3704 > mex@1176,3336 >
  ...` (81 jobs; `[ANV-ORDER] f=1 ... sim h=1641 army_from=inf/42`). It ran as planned to the 5th job:
  `next as planned: energy ... (f=391), energy (f=691), lab:armlab@1488,3664 (f=991), mex@1256,3704 (f=1531), mex@1176,3336
  (f=1756)`. **No stale line before 79 s** (gate16: stale and replanned to the Vehicle Plant at f=391, 13 s).
- First stale at f=2371 (79 s): `stale: economy (0, 0) m=8 e=781 where it foresaw (2, 0) m=0 e=1250 at 79 s`, replanned to a
  radar (`other job armrad@1584,3760 (planned armmex@1368,2728)`). So the commander's 3rd extractor at (1368,2728) gave way to
  a radar at 1:41; the extractors after that went south (`mex@584,4088`, `536,4536`, `616,5320`) as in gate16.
- The plan's lab ordered the army from the forecast raid: the first lab orders were a Construction Bot (f=1530) then Pawns
  from f=2235 (`army_from=34/42` at f=2236-2371: raid forecast at 34 s ahead, the army after 42). Most frequent values over
  the game: `army_from=44/52` (25), `39/47` (19), `22/47` (16).
- The lab's 3rd-5th orders: `armck` at f=3480 and f=5205 (useM 26.5 / 2.3), Pawns between, a Tick at 3:32 (14 in the game:
  the self-play fault noted in a9f5e23, the lab making Fleas/Ticks, still acts).
- BARb's first raid reached the lab area by 3:00 (lost 54, killed 146 at 3:00): `[ANV-PLAN] f=3541 stale: a fighter of theirs
  reaches the next site in 13 s` and `f=4261 ... in 37 s`.

### Swing: below the players on both from 6:00

`Below the players on both from 6:00 (frame 10800): economy and army - metal income ours 27.70 vs the players 34.10 (played
on)` (gate16: 4:00). First under the median two minutes running: energy income 2:00, army 3:00, extractors 4:00, metal
income 5:00. At 6:00 the army (11-12 Pawns, 1,785-1,963) was raiding (5144,4136)-(5640,3224) and turning back to
(4632,2488); `[ANV-CHECK] t=6m ... army=648 enemyArmyKnown=240 ratio=3.15 moving=12/12 raid=12 killed=448 lost=304`.

### 6:00-11:00: defend at home, expand

- `defend` 36-51 looks a minute at 6-10, with attacks of 6-7 units on (7568,1536) and (7680,1808) at 4:30-5:00 (the first
  look into their real base area, 900-1,300 from it).
- Extractors 11 -> 28, constructors 5 -> 17; the army reached the median at 9:00 (2,662 vs 2,637) and stayed above it.
- Energy stalled at 7-12 (bank 0-71) while metal was spent (bank 0-500).

### 11:00-15:00: fights near home, then the army holds together

- Big fights at 12-14 (`contact 90/132/114` unit-seconds, killed 891 -> 1,579, lost 1,686 -> 5,392), `defend` 54-59 a minute
  at 12-14. Static kept growing (10,427 -> 12,468): no base loss.
- Metal and energy stores full at 14-15 (2,754/2,900, 3,038/3,050): the spending lagged the income (95 at 15:00) for two
  minutes; then 2 more labs at 15:00.

### 15:00-23:20: one army attacks and wins

- From 15:00 `attack` 40-60 looks a minute (60 every minute 16-22), **one group** (n=43-157). **51 mode switches in the
  whole game** (gate16: 15-25 a minute at 14-17).
- BARb's advanced lab came up at 16:00 and its tier-2 units (1,380-2,380) met our army at 17-18 (lost 7,435 -> 17,321;
  `contact 246 fired 213 noReply 101 outranged 116` at 17). Our army dipped 11,622 -> 8,040 and rebuilt to 17,262.
- BARb's army fell 6,595 (14:00) -> 2,220 (20:00) while its towers rose to 8,285. Our army pushed (5088,1635) -> (6421,1448)
  -> (6626,1668) and killed the commander at (6324,1316) at 23:20.

## 2. Decisions

- **The opening plan held**: three Solars, then the Bot Lab at 0:50, then the extractors, the first Pawn ordered 74.5 s (the
  self-play forecast: lab 50 s, first armed 74 s; the game matched both to the second for the lab, 0.5 s for the order).
  The first stale came at 79 s. Energy never stalled in the first 2 minutes (gate16: 0:40-4:00).
- **But the plan puts no extractor before the lab**, which the 3 winners all do (3 extractors, 2 energy, lab at 70-82 s):
  extractors 1 at 1:00 vs 3, check_game's first minute wrong is still `minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, and the
  metal bank 60 / 13 at 1-2 (winners 764 / 190).
- **Watch: attack-move.** **None.** No FIGHT order was issued: `fight_to` (`core-rs/src/game.rs:1401`) has no caller in
  `core-rs/src` or `core-rs/examples`; `CMD_FIGHT` appears only in `game.rs:73` and the world model's order table
  (`play.rs:37,324,1647`). The 1,021 `fight` hits in `[ANV-ARMY]` are all the `t_fight=N` field (the time-to-kill estimate in
  `army.rs:2596`), not an order. The army's orders were `attack/defend/intercept/raid/retreat` moves.
- **Watch: `[ANV-PLAN]`.** **187 `stale`, 167 `replanned`** (gate16: 46 / 44, with ~6 builders; here 16-20 builders from
  10:00 and a base that stood all game). Per minute (stale): 1:2, 2:1, 4:5, 5:4, 6:2, 7:5, 8:2, 9:7, 10:16, 11:7, 12:5,
  13:7, 14:17, 15:11, 16:16, 17:17, 18:10, 19:10, 20:14, 21:22, 22:4, 23:3. Reasons: 64 `economy`, 53 `a building lost on
  its ground or nearest it`, **36 `a lab done it did not foresee`** (gate16: 3; 8 labs built after 6:00), 16 `its order was
  dropped`, 10 `a fighter of theirs reaches the next site`, 6 `done`, 2 `its next site can't be built`. Spread over builders
  (top: #6187 15, #131 14, #12253 13, #3459 12, #8533 11). Per builder-minute about the same as gate16; the `lab done it did
  not foresee` reason is new in size: a builder's plan does not hold the labs other builders are making.
- **Enemy start**: `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)` (2,590 off their real (6899,684));
  `their_home` (7931,1958) 4:00-9:00 (1,640 off), (7641,2248) 10:00-13:00 (1,730 off), (6771,1088) 14:00-19:00 (424 off),
  (6626,1522) 20:00-23:00 (880 off). Never our own base this time (gate16: 18:00-29:00).
- **Scouting** (check_game): 39 sent, 13 looked, 1 wedged, 24 died; first 1:26 (`armpw#30836`).
- check_game: `[FAIL] army idle while stronger: 2,11,13,15`; `[FAIL] factory idle: 9,10,16,18,19,20,21`; `[FAIL] standing
  still under fire: 12,16-23`. `commander contacts: 0`; rescues sent 0 (refused: `dies` 5-57 a minute at 12-22, `worth<cost`).

## 3. Querytardation

`decide runs/gate17/g00 --check` (built at 02c3587): `check: the replay matches the game, 13042 lines (game 13042, replay
13042)`, `every question was answered from the tape`. `[ANV-ASK]` per minute (asked / asked again / units in use):

| min | asked | again | units | asked per unit | again share | top repeat |
|---|---|---|---|---|---|---|
| 0 | 62,118 | 1,281 | 4 | (defs read once) | 2% | `Economy_getUsage@safety` 194/215 |
| 1 | 2,996 | 1,318 | 11 | 272 | 44% | `Unit_getPos@w.refresh` 230/443 |
| 2 | 4,604 | 1,512 | 19 | 242 | 33% | `Unit_getPos@w.refresh` 360/942 |
| 4 | 5,760 | 2,086 | 36 | 160 | 36% | `Unit_getPos@w.refresh` 611/1,464 |
| 6 | 8,064 | 4,230 | 62 | 130 | 52% | **`path waypoint@raid_paths.miss` 1,781/2,314** |
| 8 | 15,064 | 6,063 | 93 | 162 | 40% | `raid_paths.miss` 2,836/5,857 |
| 10 | 29,416 | 13,514 | 156 | 189 | 46% | `raid_paths.miss` 8,995/13,788 |
| 12 | 38,798 | 10,080 | 203 | 191 | 26% | `raid_paths.miss` 5,265/20,721 |
| 13 | 42,043 | 16,750 | 223 | 189 | 40% | `raid_paths.miss` 12,973/24,323 |
| 14 | 44,943 | 15,124 | 254 | 177 | 34% | `raid_paths.miss` 10,666/22,366 |
| 16 | 59,733 | 18,445 | 289 | 207 | 31% | `raid_paths.miss` 13,271/32,225 |
| 18 | 58,953 | 8,975 | 288 | 205 | 15% | `raid_paths.miss` 3,672/32,834 |
| 19 | 32,068 | 6,572 | 312 | 103 | 20% | `Unit_getPos@w.refresh` 2,503/17,536 |
| 21 | 33,675 | 6,844 | 341 | 99 | 20% | `Unit_getPos@w.refresh` 3,378/19,230 |
| 23 | 29,494 | 3,219 | 352 | 84 | 11% | `Unit_getPos@w.refresh` 1,386/10,380 |

- **`path waypoint@raid_paths.miss` is the new top repeat**, 6:00-18:00: up to 32,834 questions a minute, 13,271 of them asked
  again for the answer they had (16:00), and the main reason asked-per-unit stays ~190-207 at 10-18 (gate16: 79-97 at
  12-17). It was not in gate16's top lists. Querytardation by the owner's definition: the raid paths miss their cache and
  ask the same waypoints again. It falls away at 19:00 when the army stops raiding (`attack` only).
- `Unit_getCurrentCommands@army.rejoin` 165/265 (15:00) -> 641/751 (19:00) -> 620/777 (22:00): the rejoin order read again
  every look, as in gate16 (131-147).
- `Unit_getResourceMake@update` 224-643 again of 248-687 at 7-11 (converters' output read each update).
- `Feature_getReclaimLeft/getPosition@reclaim.weigh` 149/149, 159/162 at 21-23 (every wreck re-weighed: fixed for a wreck
  until reclaimed).
- Decisions that repeat: the plans' 36 `a lab done it did not foresee` (§2). The army did not flip (51 mode switches).

## 4. AI time and frames

- `[ANV-TIME]` total per minute: 54-128 at 1-7, 307-489 at 8-10, 711-1,532 at 11-23 (worst 1,532 at 15:00).
- **56 frames over 33 ms** (gate16: 0): 1 at 11, 3 at 12, 5 at 13, 3 at 14, 3 at 15, 8 at 16, 4 at 17, 7 at 18, 3 at 19, 11
  at 20, 5 at 21, 3 at 22. **Worst 204 ms at f=32956 (18:18), builders** (`worst_parts=0/0/204/0/0`); 82 ms at f=29521
  (builders), 93 ms at f=32371 (builders); from 19:00 the worst is the army (45-58 ms). gate16's base died at 15-18, so its
  builders never reached 16-20 constructors with 9 labs: this game is the first gate tape where the builders run long in
  the late game. `perf_check` on this tape would fail the 33 ms rule.

## 5. Parity ([ANV-SIM], sim_check)

`sim_check ../runs/gate17/g00` (02c3587): `275 states, 30 s ahead: metal |err| 234 (bias -104), energy |err| 412 (bias
-146)` (gate16: 68 / 142). By 3-minute band (|err| / bias, from the per-state table):

| min | metal | energy |
|---|---|---|
| 0-3 | 122 / +99 | 145 / +0 |
| 3-6 | 117 / +98 | **315** / +25 |
| 6-9 | 106 / -40 | 130 / +82 |
| 9-12 | 248 / -194 | 160 / +71 |
| 12-15 | 263 / -182 | **523 / -309** |
| 15-18 | **492 / -328** | **1,111 / -464** |
| 18-21 | 135 / -31 | 121 / -34 |
| 21-24 | **470 / -340** | **998 / -756** |

- **The first 30 s: the model spends the starting metal too slowly**: `0:05 m_sim 901 m_true 569`, `0:15 767 / 289`, `0:25
  632 / 95`; it catches up at 0:35 (47 / 58). The three Solars and the lab draw faster in the engine than in the state.
- From 9:00 the bias turns negative (the model under the truth) and grows with the economy: at 15-18 and 21-24 the forecast
  sits 330-760 under the truth, with converters (10-16) and 8-9 labs running. The gate16 note's open question (energy under
  by 319 at 12-15) is the same sign and larger here: something the state holds as a draw is not drawn, or income is missing.
- Overall |err| is 3x gate16's because this game had a large late economy (gate16's ended at 15:00); the early bands (0-9)
  are close to gate16's (86-124 metal, 74-341 energy).

## 6. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew".

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 193 / 240 (0.80x) | 100 / 930 | 18.1 / 8.9 | 1 |
| 5 | 319 / 770 (0.41x) | 280 / 1,770 | 31.8 / 22.7 | 1 |
| 7 | 309 / 1,450 (0.21x) | 280 / 2,820 | 43.3 / 27.2 | 1 |
| 9 | 1,361 / 2,515 (0.54x) | 280 / 4,695 | 50.2 / 27.2 | 1 |
| 11 | 3,495 / 4,150 (0.84x) | 710 / 7,245 | 66.3 / 29.5 | 1 |
| 13 | 4,786 / 5,730 (0.84x) | 2,210 / 9,018 | 80.0 / 39.4 | 1 |
| 15 | 4,768 / 6,390 (0.75x) | 2,210 / 10,353 | 82.3 / 44.0 | 1 |
| 17 | 4,714 / 4,280 (1.10x) | 4,360 / 14,413 | 80.0 / 51.3 | 1/1 |
| 19 | 5,130 / 3,480 (1.47x) | 5,935 / 17,178 | 91.5 / 48.6 | 1/1 |
| 21 | 2,518 / 2,700 (0.93x) | 4,820 / 25,353 | 80.0 / 64.7 | 1 |
| 23 | 2,639 / 3,685 (0.72x) | 4,075 / 25,463 | 98.4 / 83.0 | 1 |

- **Their army undercounted 0.21-0.54x at 5-9**, better than gate16's 0.06-0.30x at 3-8. Class **in a player's sight** (24 of
  39 scouts died) and **inferable** (their income and the clock).
- **Their income over-read 50-125% at 5-15** (82.3 vs 44.0 at 15:00; 50.2 vs 27.2 at 9:00): BARb's metal income stood at
  27.2 for 7-10 while we read 43-55. Class **inferable** (a player counts the extractors seen). Same as gate15-16, larger.
- **Their buildings seen 280 from 4:00 to 9:00** against 1,420-4,695 true; 4,075-5,935 of 17,178-25,463 at 19-23. Class **in
  a player's sight** (the army stood 400-900 from their base from 14:00).
- **Their start**: assumed 2,590 off at 0-3, `their_home` 1,640-1,730 off at 4-13, then 424-880 off. Class **inferable**:
  the start box and the map's spots put their base in the north-east corner.
- **Their advanced lab** (16:00) and tier-2 army (1,380-2,380 at 17-18): not reported before contact. Class in sight if
  scouted.
- **Their army over-read 1.10-1.47x at 17-19** (dead units kept in the count after the 17-18 fight). Class **inferable** (a
  player saw them die).
- Blips still read by speed (`[ANV-HEARD] f=4260 blip #13667 at (3168,2448) read as corgator by its speed 85`); not
  counted for flips this game.

## 7. Bottom line

- **WIN at 23:20** by the commander kill, below the players on both at **6:00-8:00** (gate16: from 4:00, loss at 30:29); at
  the median by 9-10 and above it on metal, energy, extractors and army from 11:00 to the end.
- **The change acted**: the commander's opening plan was kept (no stale line before 79 s; gate16: 13 s), the lab came at
  0:50 and the first Pawn was ordered at 74.5 s, as the self-play forecast (50 s, 74 s). Energy did not stall in the opening
  (bank 748-909 at 1-2; gate16: 0-1).
- **The gaps that matter most** (vs_winners on this map):
  1. **Metal bank spent to nothing in the opening**: `2:00 m_bank ours 13 winners 190 gap 10.41`, `1:00 m_bank 60 vs 764 gap
     3.49`; metal stall at 4:00. The lab and three Solars take the starting metal before any extractor.
  2. **Lab first, no extractor before it**: `lab_s 50 vs 77.5 gap 2.22`, `mex_before_lab 0 vs 3`; extractors 1 vs 3 at 1:00
     (check_game `-3.1 spreads`, `NEXT JOB: extractors at minute 1`), and under every winner again at 4-8.
  3. **Energy and army at 3-5**: `3:00 e_inc 124 vs 150 gap 1.30`, `4:00 army 237 vs 547 gap 1.14`, `5:00 army 378 vs 772 gap
     1.14`; then metal income under every winner at 5-8 (the swing at 6:00).
- **Attack-move**: none issued (§2).
- **Querytardation**: `[ANV-PLAN]` stale 187 / replanned 167 (36 for a lab the plan did not foresee); the new top repeat is
  `path waypoint@raid_paths.miss` (up to 13,271 again of 32,225 a minute at 16:00), which doubles questions per unit at 10-18
  against gate16.
- **Frames**: 56 over 33 ms, worst 204 ms (builders, 18:18). **Parity**: metal |err| 234, energy 412 (late economy under-read).

## 8. check_game (spectator's run; `python -I tools/check_game.py runs/gate17/g00`)

- `[ok] metal waste`; `[FAIL] metal stall: 4,9,20,21`; `[FAIL] energy waste: 5`; `[FAIL] energy stall: 3,7,8,9,10,11,12`.
- `[FAIL] army idle while stronger: 2,11,13,15`; `[ok] army did not move`; `[FAIL] below top players' army: 1,3-8,17,21-23`;
  `[ok] builders idle while wasting`; `[FAIL] factory idle: 9,10,16,18-21`.
- Micro: `[ok] more units idle with a target in reach than firing`; `[FAIL] more units hit without replying than firing:
  22`; `[ok] more outranged hits than shots fired`; `[FAIL] units standing still under fire: 12,16-23`.
- `[FAIL] behind the winners` (109 winner games weighted by likeness): extractors 1-10, 15, 17-23; constructors 1-8, 13-23;
  factories 3-5; energy 2-4, 6-23; army 1, 3-8, 17, 21-23.
- `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 2 energy 97 vs 153.8 (-1.4)`, `minute
  2 constructors 2 vs 3.1 (-1.4)`, `minute 4 army 237 vs 633.8 (-1.7)`.
- `NEXT JOB: extractors at minute 1`. `opening by 3:00 ... mex=5/5.7 solar=4/4.7 pw=5/0.0 ck=2/0.0 llt=0/1.7 lab=1/0.0`.
  `win chance skipped: No module named 'numpy'` (run under `python -I`).

## 9. vs_winners (`python -I tools/vs_winners.py runs/gate17 --map "Comet Catcher Remake 1.8"`, 3 player-games)

```
mex_before_lab   0          winners 3/3/3
energy_before_lab 3         winners 2/2/2
lab_s            50         winners 70/77/82
first_armed_s    74.5       winners 85/96/110
largest gaps (|ours - winners| / winners spread):
  2:00 m_bank   ours 13    winners 190.0  gap 10.41
  1:00 m_bank   ours 60    winners 764.0  gap 3.49
  lab_s         ours 50    winners 77.5   gap 2.22
  3:00 e_inc    ours 124   winners 150.0  gap 1.30
  5:00 m_bank   ours 374   winners 217.0  gap 1.29
  4:00 army     ours 237   winners 547.0  gap 1.14
  5:00 army     ours 378   winners 772.0  gap 1.14
  5:00 e_inc    ours 271   winners 220.0  gap 1.02
```
