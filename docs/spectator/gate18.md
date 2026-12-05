# gate18: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-05 02:30, launched by `tools/swing.py runs/gate18` into `runs/gate18/g00`, on 889dd64 (raid paths
bounded by what changed: one trunk walk plus kept paths; the scout's look worked out once per sight). Start rule: choose
in game (`startpostype=2`). Played to its end.

**Result: LOSS at 23:08** (`[HARNESS] decided f=41652`, `final f=41833 dead=true team=0`, `RESULT winners=1`; swing.py:
`LOSS at 23:08 (winners=1); below the players on both from 11:00`). Our commander died at home to their towers and army
(`[ANV-LAND] ... corhllt_hllt_top on armcom` 5 times from f=39756, also Raider, Reaper, Punisher and Leveler hits; hp 3,700
at 14:00 -> 704 at 23:08). Killed 6,750 / lost 25,826 at the decision (gate17: 21,256 / 36,935 and a win at 23:20).

BARb (the situation we faced): one Cortex lab all game, its advanced lab at 15:00 (`lab=1/1/0`, tier-2 army 690 at 16:00,
4,030 at 21-23), towers from 2:00 (`defM=90`), 5,460 by 15:00, 14,550 by 23:00; army 6,035-7,005 at 12-13; at the decision
army 5,715, static 42,329, metal income 208.7.

The record is on disk: demo `runs/gate18/g00/demos/2026-12-05_01-30-43-111_Comet Catcher Remake 1.8_2026.09.03.sdfz`,
`infolog.txt`, `tape_0.txt`, `runs/gate18.swing.txt`. The spectator ran check_game, vs_winners `--map`, `sim_check`,
`decide --check` and `perf_check` (outputs quoted below; `overview.py` and `game_view.py` were not run by the spectator).

Pace: 1-4 real s per game minute; no lag minute. The game took ~1:26 real. **Frames over 33 ms: 0** (gate17: 56); the worst
live frame 30 ms at f=24901 (13:50, builders); see §4.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00.

## 0. Load

- `[ANV-START] box=(0,0)-(1638,6144) cands=476 H=1847 best=(1378,3698) v=5704`: placed at (1377,3697), the same spot as
  gate03-17. BARb at (6899,684) (`[HARNESS] start team=1`), as in gate16-17.
- `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)` (2,590 off), as gate17.
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Banks, static, killed / lost: `[HARNESS] stats` team 0. Labs, constructors:
`[HARNESS] tech` team 0. BARb: `[HARNESS] stats/tech` team 1 (the situation we faced).

| min | metal inc | energy inc | army | extractors | builders / labs | metal bank | energy bank | static | killed / lost | BARb army / towers / metal inc |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **2.0 / 8.9** | 90 / 70 | 0 / 0 | **1 / 3** | 1 / 1 | **62** (winners 764) | 892 | 515 | 0 / 0 | 0 / 0 / 6.6 |
| 2 | **6.6 / 8.9** | **97 / 120** | 54 / 155 | **2 / 3** | 2 / 1 | **29** (winners 190) | 790 | 626 | 0 / 0 | 120 / 90 / 8.9 |
| 3 | 13.5 / 13.5 | **124 / 150** | 216 / 341 | 5 / 5 | 3 / 1 | 76 | 645 | 931 | 0 / 54 | 240 / 90 / 15.8 |
| 4 | 17.1 / 15.8 | 151 / 150 | 324 / 547 | **6 / 7** | 4 / 1 | 333 | 1,139 | 1,391 | 0 / 108 | 360 / 270 / 20.4 |
| 5 | 23.7 / 22.7 | **178 / 220** | **432 / 772** | 9 / 10 | 5 / 1 | **1,171/1,550** | 1,346 | 1,441 | 240 / 158 | 730 / 540 / 22.7 |
| 6 | 31.8 / 34.1 | **185 / 290** | **702 / 942** | **13 / 15** | 6 / 1 | **1,749/1,750 (full)** | 289 | 1,912 | 240 / 212 | 1,280 / 540 / 24.9 |
| 7 | 45.6 / 38.7 | **192 / 350** | **940 / 1,822** | 19 / 16 | 7 / 1 | **2,049/2,050 (full)** | 241 | 2,112 | 240 / 283 | 1,775 / 540 / 24.9 |
| 8 | 47.9 / 41.0 | **192 / 430** | **1,351 / 2,843** | 19 / 17 | 7 / 1 | **2,049/2,050 (full)** | 58 | 2,677 | 240 / 333 | 2,180 / 630 / 24.9 |
| 9 | 66.4 / 47.9 | **212 / 510** | **1,773 / 2,637** | 19 / 22 | 8 / 2 | **2,146/2,150 (full)** | **0** | 3,277 | 240 / 538 | 3,120 / 915 / 27.2 |
| 10 | 49.0 / 54.8 | **366 / 580** | 2,543 / 3,001 | 20 / 24 | 9 / 2 | **2,196/2,200 (full)** | 1,687 | 3,627 | 240 / 538 | 4,295 / 1,460 / 31.5 |
| 11 | 47.9 / 54.8 | **453 / 580** | 3,673 / 4,242 | 20 / 25 | 10 / 3 | **2,277/2,300** | 846 | 3,887 | 360 / 648 | 5,335 / 1,640 / 36.9 |
| 12 | 48.8 / 54.8 | 453 / 580 | 4,772 / 3,881 | 16 / 25 | 10 / 4 | 2,144 | 907 | 3,582 | 595 / 1,494 | 6,035 / 2,015 / 40.8 |
| 13 | 42.7 / 54.8 | 457 / 590 | 5,460 / 3,121 | 15 / 25 | 13 / 4 | 2,146 | 423 | 3,301 | 830 / 3,132 | 7,005 / 3,605 / 42.2 |
| 14 | 30.4 / 54.8 | 312 / 660 | 5,930 / 3,586 | 15 / 25 | 15 / 3 | 1,991 | **0** | 2,585 | 1,425 / 4,733 | 6,770 / 3,890 / 51.3 |
| 15 | 48.2 / 54.8 | 279 / 580 | 4,860 / 3,586 | 13 / 25 | 16 / 3 | 1,943 | **7** | 2,455 | 3,065 / 8,057 | 5,370 (T2 lab up) / 5,460 / 57.1 |
| 16 | **22.2 / 54.8** | 239 / 580 | 4,319 / 4,480 | 12 / 25 | 16 / 3 | 1,894 | **0** | 2,890 | 3,830 / 10,516 | 5,295 (690 T2) / 6,590 / 64.0 |
| 17 | 38.7 / 54.8 | 259 / 590 | **3,215 / 4,440** | 16 / 25 | 16 / 1 | 1,899 (full) | 733 | 2,080 | 5,360 / 13,285 | 4,455 / 6,770 / 80.0 |
| 18 | 36.4 / 54.8 | 292 / 580 | **2,995 / 3,735** | 15 / 25 | 15 / 3 | 1,950 | 131 | 1,880 | 6,275 / 14,901 | 3,540 / 8,640 / 96.1 |
| 19 | 34.1 / 54.8 | 258 / 580 | **3,059 / 3,735** | 14 / 25 | 13 / 2 | 1,853 | 1,003 | 2,040 | 6,275 / 16,826 | 4,540 (2,380 T2) / 9,985 / 109.8 |
| 20 | 27.2 / 54.8 | 331 / 580 | 3,649 / 3,735 | 10 / 25 | 12 / 3 | 1,794 | 892 | 2,415 | 6,395 / 17,879 | 4,420 / 10,935 / 113.3 |
| 21 | 19.9 / 54.8 | 231 / 580 | 4,295 / 3,735 | 7 / 25 | 12 / 3 | 930 | 1,811 | 1,390 | 6,395 / 19,813 | 6,070 (4,030 T2) / 11,970 / 127.1 |
| 22 | **11.2 / 54.8** | 244 / 580 | 4,384 / 3,735 | 5 / 25 | 11 / 4 | 438 | **1** | 1,755 | 6,750 / 21,318 | 5,715 / 13,775 / 146.6 |
| 23 | 13.5 / 54.8 | 268 / 580 | **3,293 / 3,735** | 6 / 25 | 14 / 4 | 357 | **3** | 1,700 | 6,750 / 23,126 | 5,715 / 14,550 / 167.2 |
| 23:08 | 15.8 | 288 | 3,533 | | | 262 | 26 | 1,750 | 6,750 / 25,826 (decided) | 5,715 / static 42,329 / 208.7 |

Notes on the table:
- **The opening is gate17's to the second**: three Solars (0:12, 0:22, 0:32), the Bot Lab at 0:51 (`built armlab t=51s`;
  winners 70-82 s), first extractor 0:59, a radar at 1:09, Construction Bot 1:16, first Pawn ordered f=2295 (76.5 s),
  done 1:35. `mex_before_lab 0 vs 3`, `energy_before_lab 3 vs 2`; metal bank 62 / 29 at 1-2 (winners 764 / 190).
- **New in this game: metal banked full from 5:00 to 20:00** (1,171 of 1,550 at 5:00, then 1,749-2,277 at the cap every
  minute 6-16) while **energy income stayed under every winner from 5:00 to the end** (178-212 at 5-9 against 220-510).
  check_game: `[FAIL] metal waste: minutes 6,7,8,9,10,17`, `[FAIL] energy stall: minutes 9,14,15,16,22,23`, `[FAIL]
  builders idle while wasting: minutes 7,8,9,10`. gate17 had the reverse (metal short, energy stalled 7-12, but 45 Solars).
- **No energy building from 4:02 to 7:59** (`built armsolar t=242s`, next `armsolar t=479s`); 28 Solars and 3 Advanced
  Solars in the whole game (gate17: 45 and 7); 2 converters (gate17: 22). With metal full, the second lab came only at
  8:11 (`armlab t=491s`; gate17: Vehicle Plant 6:31), the Vehicle Plant at 10:31.
- **Extractors peaked at 20 (10-11) and fell to 5 by 22:00**; static 3,887 at 11:00 -> 1,390 at 21:00. The base was worn
  down from 12:00 while the army defended.
- Composition (`[ANV] built`, whole game): 65 Maces, 46 Pawns, 36 Blitzes, 10 Fleas, 5 Janus, 3 Rocketeers, 3 Rovers, 1
  Warrior; 18 Construction Bots, 2 Construction Vehicles, 1 Beaver; 46 extractors, 28 Solars, 3 Advanced Solars, 2
  converters, 7 radars, 4 Sentries; 7 Bot Labs and 3 Vehicle Plants built in all (`lab=1..4/0/0` standing). No advanced lab.

### Opening (0:00-5:00): the plan kept, then the extractor gave way to a radar

- The commander's plan at f=1 is gate17's: `order energy@1384,3624 > energy > energy > lab@1488,3664 > mex@1256,3704 >
  mex@1176,3336 > mex@1368,2728 ...` (n=81, `army_from=inf/42`). It ran as planned to the 5th job (`next as planned`
  f=391, 691, 991, 1546).
- First stale at f=1786 (60 s, gate17: 79 s): `stale: economy (0, 0) m=63 e=881 where it foresaw (2, 0) m=0 e=1211 at 59 s`,
  `replanned (economy): other job armrad@1584,3584 (planned armmex@1176,3336)`. The second extractor gave way to a radar
  (gate17: the third), so extractors were 2 at 2:00 (winners 3) and under every winner again at 4 and 6.
- Lab orders: Construction Bot f=1545, Pawn f=2295, Construction Bot f=2865 (`pM=57.65`), Pawn f=3720. 10 Fleas in the game
  (gate17: 14 Ticks; the lab making the cheapest scout-raider still acts).

### Swing: below the players on both from 11:00

`Below the players on both from 11:00 (frame 19800): economy and army - metal income ours 47.90 vs the players 54.80
(played on)` (gate17: 6:00). First under the median two minutes running: metal income 1:00, extractors 1:00, energy income
2:00, army 2:00. Metal income was above the median at 4-5 and 7-9 (66.4 vs 47.9 at 9:00) but the metal was not spent: army
under every winner at 5-9 with a full store. At 11:00 `defend kept (3744,2352) n=34 ours=6621 enemy=6748`, every unit in
`defend` (`atk/raid/def 0/0/36`).

### 5:00-11:00: metal full, energy short, one lab

- The army attacked at 6:00 (45 looks, `attack kept (7323,2036) n=19 ours=3363 enemy=1811` at 9:00) and at 8-9 (30 / 15),
  then went home to `defend` from 10:00 and never attacked again.
- Builders' picks with metal full showed energy priced near nothing: `pM=1.00 pE=0.017` (the converter rate,
  `conv=140.0/0.0172` in `[ANV-SIM]`), `energy:armsolar@1288,3848 v=-6326 ... [com_risk=6172]` against `mex:armmex@2968,1880
  v=-55` (f=12661, 7:03). The far extractors' values were negative (`v=-170` to `v=-310975` with `risk=`), so builders sat
  idle (`idleB 1-3` at 7-10) or helped, while the metal store was full and energy income under every winner.

### 11:00-23:08: defend all game, the base worn down

- `defend` 35-60 looks every minute 10-23, 957 `defend kept` lines in all; **19 mode switches in the whole game** (gate17:
  51). `attack` 93 lines, all at 6-9.
- The army's enemy estimate ran over the truth: `defend kept (2576,2112) n=32 ours=7427 enemy=10439 unseen=575
  unknown_m=3960` at 14:00 (true BARb army 6,770), `enemy=8936` at 12:00 (true 6,035). Our army 4,772-5,930 at 12-14 sat
  at (2576,2112) / (1377,3694) while their army and towers took our outer extractors (20 -> 15 at 11-13).
- Fights at home 12-17 traded badly: killed 595 -> 5,360, lost 1,494 -> 13,285 (`contact 416 fired 281 noReply 44
  outranged 48 idleInRange 176` at 15; `contact 514 ... idleInRange 152` at 17). BARb's tier-2 (690 at 16:00, 4,030 at 21:00)
  and towers (14,550) pushed in; our commander took fire from 14:28 (21 contacts, rescues refused `dies` 2-84 a minute) and
  died at 23:08 under Cortex HLLT fire.

## 2. Decisions

- **The opening plan held as in gate17** (lab 51 s, first Pawn ordered 76.5 s), and it still puts no extractor before the
  lab: `mex_before_lab 0 vs 3`, metal bank 62 / 29 at 1-2 against 764 / 190. The first stale came at 60 s (gate17: 79 s) and
  gave the second extractor to a radar.
- **The economy turned the other way at 5:00**: the full metal store was not turned into energy, labs or army. Energy was
  priced at the converter rate (`pE=0.017`) while energy was the short resource, the Solar carried `com_risk` of 6,172
  against its own value, and the second lab waited until 8:11. This is the top gap below (5:00 `m_bank` 1,171 vs 217).
- **The army defended from 10:00 to the end** with an enemy estimate 1.3-1.5x the truth at 12-14 (unseen + `unknown_m`), and
  did not hold the outer extractors either.
- **Watch: attack-move.** **None.** `fight_to` has no caller in `core-rs/src` or `core-rs/examples` (grep at 889dd64: only
  its definition). `[ANV-ARMY]` has no `fight` mode or order this game (0 hits for ` fight `); the modes were `defend` 1,107,
  `attack` 93, `retreat` 28, `raid` 12, `intercept` 11.
- **Watch: `[ANV-PLAN]`.** **108 `stale`, 86 `replanned`** (gate17: 187 / 167, with more builders and labs). Per minute
  (stale): 0:1, 2:3, 3:2, 4:3, 6:3, 9:2, 10:1, 11:17, 12:7, 13:12, 14:11, 15:6, 16:7, 17:2, 18:4, 19:3, 20:7, 21:4, 22:11,
  23:2. Reasons: 53 `economy`, 19 `done`, 15 `a building lost on its ground or nearest it`, 11 `a lab done it did not
  foresee` (gate17: 36), 7 `its order was dropped`, 3 `a fighter of theirs reaches the next site`.
- **`[ANV-PLAN] weighed again`: 704 lines** (gate17: 33), 21-93 a minute from 6:00 (93 at 17:00). Each names its reason:
  105 `claims`, 89 `base+claims`, 81 `wrecks+base+claims`, 64 `economy`, 43 `wrecks+base`, 40 `enemies`, 38
  `wrecks+base+enemies+claims`... See §3.
- **Enemy start**: assumed 2,590 off; `[ANV-RAID] their_home=6626,1668` at 11:00 (990 off).
- **Scouting** (check_game): 8 sent, 6 looked, 0 wedged, 2 died; first 1:35 (`armpw#7431`) (gate17: 39 sent, 24 died).
- check_game: `[ok] army idle while stronger`; `[FAIL] factory idle: 9,11,18,19`; `[FAIL] standing still under fire:
  12-19,23`; `commander contacts: 21` (gate17: 0).

## 3. Querytardation

`decide runs/gate18/g00 --check` (built at 889dd64): `check: the replay matches the game, 20880 lines (game 20880, replay
20880)`, `every question was answered from the tape`. `[ANV-ASK]` per minute (asked / asked again / units in use):

| min | asked | again | units | asked per unit | again share | top repeat |
|---|---|---|---|---|---|---|
| 0 | 62,496 | 1,289 | 4 | (defs read once) | 2% | `Economy_getUsage@safety` 197/218 |
| 1 | 2,292 | 1,113 | 10 | 229 | 49% | `Unit_getPos@w.refresh` 235/373 |
| 4 | 4,550 | 1,523 | 31 | 147 | 33% | `Unit_getPos@w.refresh` 331/1,501 |
| 6 | 10,901 | 2,013 | 52 | 210 | 18% | `Unit_getPos@w.refresh` 482/2,297 |
| 8 | 13,855 | 3,872 | 84 | 165 | 28% | `Unit_getPos@w.refresh` 1,210/3,739; `path waypoint@raid_paths.miss` 668/5,373 |
| 10 | 10,251 | 2,896 | 125 | 82 | 28% | `Unit_getPos@w.refresh` 1,272/6,124 |
| 11 | 15,824 | 4,055 | 145 | 109 | 26% | `w.refresh` 1,120/8,249; **`path init@raid_paths.miss` 278/284** |
| 12 | 19,334 | 4,191 | 154 | 126 | 22% | `w.refresh`; `path init@raid_paths.miss` 288/290 |
| 13 | 19,590 | 4,224 | 161 | 122 | 22% | `w.refresh`; `path init@raid_paths.miss` 383/384 |
| 14 | 22,702 | 5,917 | 167 | 136 | 26% | `w.refresh`; `Unit_Weapon_getReloadFrame@w.micro` 606/788; `path init@raid_paths.miss` 502/505 |
| 16 | 17,624 | 5,337 | 133 | 133 | 30% | `w.refresh`; `getReloadFrame@w.micro` 580/789; `Feature_getReclaimLeft@reclaim.weigh` 323/326 |
| 18 | 14,406 | 4,293 | 125 | 115 | 30% | `w.refresh`; `Feature_getPosition@reclaim.weigh` 264/269 |
| 20 | 14,225 | 4,092 | 139 | 102 | 29% | `w.refresh`; `path init@raid_paths.miss` 266/269 |
| 22 | 13,403 | 3,254 | 139 | 96 | 24% | `w.refresh` 1,109/7,221 |

- **The raid-path change acted on its target**: `path waypoint@raid_paths.miss` is gone from the top lists after 8:00
  (gate17: up to 13,271 again of 32,225 a minute at 16:00), and asked-per-unit at 11-16 is 109-136 (gate17: 177-207).
- **A new top repeat in its place: `path init@raid_paths.miss`**, 144-502 a minute at 11-20, asked again 98-99% of the time
  (502/505 at 14:00). The kept paths ask the path's start again for the answer it had. Querytardation by the owner's
  definition; small in questions, but nearly every one is a repeat.
- `Unit_Weapon_getReloadFrame@w.micro` 150/233 (11:00) -> 606/788 (14:00) -> 580/789 (16:00): reload frames read again in the
  home fights.
- `Feature_getReclaimLeft/getPosition@reclaim.weigh` 323/326 at 16:00, 264/269 at 18:00: every wreck re-weighed (as gate17).
- `Unit_getResourceMake@update` 190-542 again a minute at 6-16 (converters' and producers' output read each update).
- perf_check (below) fails on growth: questions a unit in use OVER the first half's busiest (at most 109.4) at 12 (125.5),
  13 (126.6), 14 (150.5), 15 (126.2), 16 (136.6), 18 (123.1); asked again a unit OVER 29.6 at 13-20 (31.6-50.5). Ground
  questions asked again: `Map_findClosestBuildSite=520/1840 Map_isPossibleToBuildAt=516/897`.
- Decisions that repeat: `[ANV-PLAN] weighed again` 704 (gate17: 33), each with a named reason (claims, base, wrecks,
  enemies, economy); 93 at 17:00 with 15-16 builders. Each names what changed, so it is not querytardation by itself, but
  `claims` alone (105) and `base+claims` (89) say builders re-weigh whenever another builder claims a job; a count to watch.
  `stale` 108 / `replanned` 86. The army did not flip (19 mode switches).

## 4. AI time and frames

`[ANV-TIME]` per minute, gate18 against gate17 (ms / calls):

| min | total | `raid_paths.miss` | `raid_paths.tail` | `army.scout` | gate17 total | gate17 `raid_paths.miss` | gate17 `army.scout` |
|---|---|---|---|---|---|---|---|
| 1-5 | 54-119 | 1-6 / 5-19 | 0-2 / 3-6 | 0-14 / 60 | 54-104 | 3-10 / 12-20 | 1-5 / 60 |
| 6 | 173 | 7 / 31 | 2 / 14 | 73 / 60 | 128 | 10 / 23 | 3 / 60 |
| 7 | 466 | 26 / 111 | 3 / 16 | 71 / 60 | 120 | 11 / 23 | 3 / 60 |
| 8 | 594 | 8 / 21 | 7 / 18 | 197 / 60 | 307 | 27 / 62 | 14 / 60 |
| 9 | 904 | 31 / 93 | 1 / 15 | 279 / 60 | 347 | 29 / 57 | 33 / 60 |
| 10 | 1,093 | 12 / 78 | 9 / 30 | 379 / 60 | 489 | 79 / 195 | 18 / 60 |
| 11 | 1,195 | 1 / 74 | - | **482** / 60 | 1,011 | 79 / 174 | 61 / 60 |
| 12 | 1,479 | 3 / 284 | - | **476** / 60 | 711 | 97 / 136 | 43 / 60 |
| 13 | 2,028 | 2 / 290 | - | 213 / 60 | 846 | 136 / 239 | 112 / 60 |
| 14 | 1,370 | 3 / 384 | - | 165 / 60 | 1,071 | 185 / 249 | 152 / 60 |
| 15 | 1,492 | 5 / 505 | - | 152 / 60 | 1,532 | 169 / 242 | 66 / 60 |
| 16 | 1,209 | 1 / 149 | - | 204 / 60 | 1,145 | 98 / 89 | 229 / 60 |
| 17 | 1,854 | 2 / 228 | - | 177 / 60 | 1,350 | **300** / 322 | 265 / 60 |
| 18 | 1,668 | 2 / 159 | - | 206 / 60 | 1,309 | 239 / 215 | 262 / 60 |
| 19 | 1,685 | 2 / 177 | - | 196 / 60 | 1,326 | **434** / 282 | 179 / 60 |
| 20-23 | 1,078-1,317 | 1-3 / 55-269 | - | 156-193 / 60 | 839-1,157 | 1-21 / 8-126 | 84-430 / 60 |

- **Raid paths: the change acts.** `raid_paths.miss` 1-5 ms a minute at 11-23 for 55-505 calls (gate17: 98-434 ms for
  89-322 calls at 12-19), about 1/100 of the time per call. `raid_paths.tail` appears at 3-10 (0-9 ms / 3-30 calls) and is
  silent from 11:00 (the army stopped raiding; it defended). The whole `raid_paths` part: 2-7 ms a minute at 11-23
  (gate17: 99-435 at 12-19).
- **Scout: no fall seen.** `army.scout` is called 60 times a minute as before and costs 152-482 ms a minute from 8:00
  (482 at 11:00, 8 ms a call), against gate17's 14-430. The scout's look being worked out once per sight did not show as a
  drop here; the situation differs (here the army sat in `defend` at home), so the two games can't separate it. A
  per-sight count in the log would show whether it is reused.
- Total per minute: 54-173 at 1-6, 466-1,093 at 7-10, 1,078-2,028 at 11-23 (worst 2,028 at 13:00: builders 1,316).
  Builders are the largest part in 19 of 23 minutes.
- **0 frames over 33 ms** (gate17: 56). Worst live frames: **30 ms at f=24901 (13:50), builders** (`worst_parts=0/0/30/0/0`,
  `jobs=27/1, options=26/1, other=14/10, site=14/2, lab=5/5, mex=5/2`); 24 ms at f=12841 (7:08, `lab=10/5 tower=8/8
  site=8/40 raid_paths=3/5`), f=14581 (8:06, `tower=18/8 tower.setup=13/5 raid_paths.miss=12/31`), f=16801 (9:20, `tower=11/8
  lab=8/5 raid_paths.tail=7/7`), f=22771 (12:39, `lab=14/5 lab.out=7/36 site=7/6 mex=6/2`).

`python -I tools/perf_check.py runs/gate18/g00:0 --to 23:08`: **FAIL**, on question growth, not on frames:

```
23 minutes replayed in 28 s; slowest frame 29 ms at 14:00; heaviest minute 1.9 s of AI at 17:00 (68 ours, 54 theirs)
  heaviest minute's parts (ms/calls): jobs=1289/193 options=1175/193 mex=452/369 lab=432/948 lab.cvall=420/8560
  lab.cv=419/2619 lab.out=388/4261 cv.mexloop=340/2619 cv.hold=259/148638 tower=244/1442 cv.hold_miss=243/16355
  memo.held_miss=212/69106
questions a unit in use ... OVER in minutes 12 (125.5), 13 (126.6), 14 (150.5), 15 (126.2), 16 (136.6), 18 (123.1)
asked again a unit in use ... OVER in minutes 13 (31.6), 14 (50.5), 15 (39.6), 16 (47.3), 17 (39.3), 18 (46.5), 19 (38.8), 20 (35.5)
ground questions asked again: Map_findClosestBuildSite=520/1840 Map_isPossibleToBuildAt=516/897
```

The heaviest minute's top parts are the builders' option search: `lab.cvall` 8,560 calls, `cv.hold` 148,638 calls,
`memo.held_miss` 69,106 calls in one minute.

## 5. Parity ([ANV-SIM], sim_check)

`sim_check ../runs/gate18/g00` (889dd64): `272 states, 30 s ahead: metal |err| 119 (bias -17), energy |err| 309 (bias +99)`
(gate17: 234 / 412). By 3-minute band (|err| / bias, from the per-state table; err = sim - truth):

| min | metal | energy |
|---|---|---|
| 0-3 | 121 / +100 | **352** / -14 |
| 3-6 | 37 / -9 | 154 / -33 |
| 6-9 | 25 / +5 | 244 / **+226** |
| 9-12 | 110 / +39 | **385 / +198** |
| 12-15 | 131 / -8 | **363 / +252** |
| 15-18 | 160 / -63 | **417 / +253** |
| 18-21 | 155 / -33 | 411 / -128 |
| 21-24 | 282 / -282 | 8 / -8 |

- **The first 30 s: the model spends the starting metal too slowly**, as gate17: `0:05 m_sim 901 m_true 584`, `0:15 767 /
  304`, `0:20 777 / 164`.
- **Energy over the truth at 6-18** (bias +198 to +253): the model foresees a store where the engine ends empty. Worst:
  `13:00 e_sim 2480 e_true 0`, `12:55 2239 / 0`, `13:05 2033 / 5`, `17:00 2250 / 257`. gate17 had the opposite sign (under
  by 330-760 at 15-18 and 21-24). With the metal store full most of the game, metal error is bounded by the cap (25-160 at
  3-21), so this game tests the energy side: something the engine draws (the fights' repairs, the labs at 12-17, the
  converter's level) the state does not hold, or an income the state counts the engine lost (extractors and Solars dying
  at 12-15).
- Metal under by 282 at 21-24 as the extractors fell to 5.

## 6. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew".

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 151 / 240 (0.63x) | 0 / 1,230 | 18.1 / 15.8 | 1 |
| 5 | **40 / 730 (0.05x)** | 0 / 2,480 | 29.5 / 22.7 | 1 |
| 6 | **28 / 1,280 (0.02x)** | 140 / 2,890 | 38.7 / 24.9 | 1 |
| 7 | 1,149 / 1,775 (0.65x) | 530 / 3,490 | 45.6 / 24.9 | 1 |
| 9 | 1,422 / 3,120 (0.46x) | 530 / 5,855 | 52.5 / 27.2 | 1 |
| 11 | 4,424 / 5,335 (0.83x) | 670 / 8,404 | 68.6 / 36.9 | 1 |
| 13 | 6,125 / 7,005 (0.87x) | 670 / 10,530 | 66.3 / 42.2 | 1 |
| 15 | 6,221 / 5,370 (1.16x) | 920 / 13,560 | 91.5 / 57.1 | 1/1 |
| 17 | 4,420 / 4,455 (0.99x) | 970 / 18,010 | 96.1 / 80.0 | 1/1 |
| 19 | 4,402 / 4,540 (0.97x) | 2,370 / 23,275 | 109.9 / 109.8 | 1/1 |
| 21 | 5,052 / 6,070 (0.83x) | 2,370 / 31,395 | 119.0 / 127.1 | 1/1 |
| 23 | 4,812 / 5,715 (0.84x) | 3,373 / 41,750 | 130.5 / 167.2 | 1/1 |

- **Their army unknown at 5-6** (40 and 28 of 730 and 1,280): 8 scouts in the whole game (gate17: 39). Class **in a
  player's sight** (a scout or a raid would see it) and **inferable** (their income and the clock).
- **The army's own `enemy=` estimate ran 1.3-1.5x over the truth at 12-14** (`enemy=8936` / `10439` with `unseen` and
  `unknown_m` added, true 6,035 / 6,770), while the known count (6,024 / 6,880) was right. That estimate is what kept the
  army in `defend`. Class **inferable** (a player counts what their income could have bought).
- **Their income over-read 40-85% at 6-13** (45.6 vs 24.9 at 7:00, 52.5 vs 27.2 at 9:00), then right at 17-19 and under at
  21-23 (130.5 vs 167.2). Class **inferable** (count the extractors seen). Same as gate15-17.
- **Their buildings seen 670-3,373 of 8,404-41,750** from 11:00: our army never went to their base after 9:00. Class **in a
  player's sight** if scouted.
- **Their advanced lab** (15:00) and tier-2 army (690-4,030 at 16-23): not reported before contact. Class in sight if
  scouted.
- **Their start**: assumed 2,590 off at 0-3; `their_home` (6626,1668) at 11:00, 990 off. Class **inferable**.

## 7. Bottom line

- **LOSS at 23:08** (commander killed at home under Cortex towers and army), below the players on both from **11:00**
  (gate17: from 6:00, and a win at 23:20). Metal income was above the median at 4-5 and 7-9, but energy income stayed
  under every winner from 5:00 and the metal store sat full from 5:00 to 20:00; extractors fell from 20 to 5 at 11-22.
- **The changes**: raid paths act (`raid_paths.miss` 1-5 ms a minute at 11-23 against gate17's 98-434; `path waypoint`
  gone from the repeats), with a new near-100% repeat `path init@raid_paths.miss` (144-502 a minute). The scout's cost
  did not fall (`army.scout` 152-482 ms a minute from 8:00, 60 calls). Frames: **0 over 33 ms** (gate17: 56), worst 30 ms.
- **The gaps that matter most** (vs_winners on this map):
  1. **Metal bank spent to nothing in the opening**: `2:00 m_bank ours 29 winners 190 gap 9.47`, `1:00 m_bank 62 vs 764 gap
     3.48`; lab first (`lab_s 51 vs 77.5 gap 2.14`, `mex_before_lab 0 vs 3`).
  2. **Then metal piled up unspent**: `5:00 m_bank ours 1171 winners 217 gap 7.82`; full store 6-16, metal waste 6-10 and 17,
     builders idle while wasting 7-10, energy income under every winner 5-23 (`3:00 e_inc 124 vs 150 gap 1.30`).
  3. **Army under every winner at 5-9** (`5:00 army 432 vs 772 gap 0.98`; 940 vs 1,822 at 7:00, 1,351 vs 2,843 at 8:00) with
     one lab until 8:11, then an army that defended from 10:00 on an enemy estimate 1.3-1.5x the truth.
- **Attack-move**: none issued (§2).
- **Querytardation**: `[ANV-PLAN]` stale 108 / replanned 86 (11 for a lab not foreseen); `weighed again` 704 (gate17: 33);
  `path init@raid_paths.miss` asked again 98-99%. perf_check FAILs on questions per unit in use at 12-18 and asked-again
  per unit at 13-20.
- **Parity**: metal |err| 119, energy 309 (bias +99): energy over the truth at 6-18, up to 2,480 at 13:00.
- **decide --check**: the replay matches (20,880 lines).

## 8. check_game (spectator's run; `python -I tools/check_game.py runs/gate18/g00`)

- `[FAIL] metal waste: minutes 6,7,8,9,10,17`; `[ok] metal stall`; `[ok] energy waste`; `[FAIL] energy stall: minutes
  9,14,15,16,22,23`.
- `[ok] army idle while stronger`; `[ok] army did not move`; `[FAIL] below top players' army: minutes 1-23`; `[FAIL] builders
  idle while wasting: minutes 7,8,9,10`; `[FAIL] factory idle: minutes 9,11,18,19`.
- Micro: `[ok] more units idle with a target in reach than firing`; `[FAIL] more units hit without replying than firing: 23`;
  `[FAIL] more outranged hits than shots fired: 23`; `[FAIL] units standing still under fire: 12-19,23`; `[ok] lag`.
- `[FAIL] behind the winners` (109 winner games weighted by likeness): extractors 1-6, 8-23; constructors 1-23; factories
  3-8, 17, 19-21; energy 2-23; army 1-23.
- `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 2 energy 97 vs 153.8 (-1.4)`, `minute
  2 constructors 2 vs 3.1 (-1.4)`, `minute 4 army 324 vs 633.8 (-1.4)`, `minute 17 factories 1 vs 2.9 (-2.4)`.
- `NEXT JOB: extractors at minute 1`. `opening by 3:00 ... mex=5/5.7 solar=4/4.7 pw=5/0.0 rad=1/1.0 ck=2/0.0 llt=0/1.7
  lab=1/0.0 makr=1/0.0 vp=0/1.0`. `win chance skipped: No module named 'numpy'` (run under `python -I`).

## 9. vs_winners (`python -I tools/vs_winners.py runs/gate18 --map "Comet Catcher Remake 1.8"`, 3 player-games)

```
mex_before_lab         0/0/0                  3/3/3
energy_before_lab      3/3/3                  2/2/2
lab_s                  51/51/51               70/77/82
first_armed_s          76.5/76.5/76.5         85/96/110
largest gaps (|ours - winners| / winners spread):
  2:00 m_bank        ours 29       winners 190.0    gap 9.47
  5:00 m_bank        ours 1171     winners 217.0    gap 7.82
  1:00 m_bank        ours 62       winners 764.0    gap 3.48
  lab_s              ours 51       winners 77.5     gap 2.14
  3:00 e_inc         ours 124      winners 150.0    gap 1.30
  2:00 mex           ours 2        winners 3.0      gap 1.00
  1:00 e_inc         ours 90       winners 70.0     gap 1.00
  5:00 army          ours 432      winners 772.0    gap 0.98
```
