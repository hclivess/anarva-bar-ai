# gate16: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-05 00:37, launched by `tools/swing.py runs/gate16` into `runs/gate16/g00`, on 8893fa0 (perf_check
gate14 PASS: store jumps in the forecast, waited orders' queues read by length first, plans held on the economy). Start
rule: choose in game (`startpostype=2`). Played to its end.

**Result: loss at 30:29** (`[HARNESS] decided f=54891`, `RESULT winners=1`; swing.py: `LOSS at 30:29 (winners=1); below the
players on both from 4:00`). Killed 6,905 / lost 19,156 (gate15: 7,365 / 32,810). The base was gone by 18:00; from 18:00 to
the end we had the commander and 13-16 units (army 1,266-1,484), no extractor income past 4.3/s.

BARb (the situation we faced): one Cortex lab to 15:00, its advanced lab by 15:00 (`lab=1/1/0` at f=27000), 4 labs by
18:00; towers from 4:00 (`defM=90`), 6,285 by 15:00, 12,515 by 18:00; at the decision army 47,685, static 134,211, metal
income 307.

The record is on disk: demo in `runs/gate16/g00/demos/`, `infolog.txt`, `tape_0.txt` (24 MB), `runs/gate16/results.json`,
`runs/gate16.swing.txt`. The spectator ran check_game, vs_winners `--map`, `sim_check` and `decide --check` (outputs quoted
below; `overview.py` and `game_view.py` were not run by the spectator).

Pace: 1-4 real s per game minute; no lag minute. The game took ~2:25 real. No frame over 33 ms (worst 31 ms at f=4891,
builders).

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2 ourLabs=armlab,armvp,armap,armhp`.
- Placed at (1377,3697) (`[ANV-START] ... best=(1378,3698) v=5704`), the same spot as gate03-15. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Banks, static, killed / lost: `[HARNESS] stats` team 0. Builders and labs:
`[HARNESS] tech` team 0. BARb: `[HARNESS] stats/tech` team 1 (the situation we faced).

| min | metal inc | energy inc | army | extractors | builders / labs | metal bank | energy bank | static | killed / lost | BARb army / towers / metal inc |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | **50 / 70** | 0 / 0 | **1 / 3** | 1 / 1 | 294 | **1** | 205 | 0 / 0 | 0 / 0 / 6.6 |
| 2 | 8.9 / 8.9 | **50 / 120** | **0 / 155** | 3 / 3 | 1 / 1 | **405** (winners 190) | **0** | 305 | 0 / 0 | 86 / 0 / 8.9 |
| 3 | **11.2 / 13.5** | **78 / 150** | 225 / 341 | **4 / 5** | 2 / 1 | 405 | **0** | 560 | 0 / 0 | 172 / 0 / 13.5 |
| 4 | 13.5 / 15.8 | **78 / 150** | 366 / 547 | **5 / 7** | 2 / 1 | **818** | **0** | 765 | 43 / 0 | 172 / 90 / 18.1 |
| 5 | **13.5 / 22.7** | **128 / 220** | 471 / 772 | **5 / 10** | 3 / 1 | **978** (winners 217) | 654 | 870 | 86 / 375 | 215 / 270 / 20.4 |
| 6 | **13.5 / 34.1** | **148 / 290** | 801 / 942 | **8 / 15** | 3 / 2 | 486 | **0** | 1,380 | 129 / 406 | 172 / 270 / 29.5 |
| 7 | **22.7 / 38.7** | **215 / 350** | 1,631 / 1,822 | **9 / 16** | 4 / 2 | 275 | 88 | 1,860 | 129 / 437 | 435 / 540 / 31.8 |
| 8 | **27.2 / 41.0** | **215 / 430** | 2,190 / 2,843 | **11 / 17** | 4 / 2 | 628 | 529 | 2,145 | 345 / 767 | 973 / 1,200 / 36.4 |
| 9 | **22.7 / 47.9** | **232 / 510** | **2,124 / 2,637** | **9 / 22** | 6 / 2 | 972 | 721 | 2,225 | 764 / 1,278 | 1,350 / 1,565 / 39.4 |
| 10 | **18.1 / 54.8** | **262 / 580** | 1,893 / 3,001 | **7 / 24** | 7 / 3 | 871 | **0** | 2,630 | 1,066 / 1,939 | 1,637 / 1,940 / 46.3 |
| 11 | **22.7 / 54.8** | **306 / 580** | **1,596 / 4,242** | **10 / 25** | 10 / 3 | 743 | **0** | 2,985 | 1,336 / 2,885 | 2,150 / 2,800 / 53.6 |
| 12 | 29.5 / 54.8 | **379 / 580** | **2,232 / 3,881** | 12 / 25 | 9 / 3 | 961 | 2,205 (full) | 3,180 | 1,616 / 3,512 | 3,070 / 3,265 / 52.0 |
| 13 | 31.8 / 54.8 | **335 / 590** | 3,182 / 3,121 | 13 / 25 | 6 / 3 | 1,267 | 1,991 | 3,720 | 1,616 / 3,942 | 3,964 / 3,925 / 55.6 |
| 14 | 36.4 / 54.8 | **355 / 660** | 4,033 / 3,586 | 15 / 25 | 6 / 4 | 1,648 | 2,056 | 3,330 | 1,659 / 4,441 | 5,126 (600 T2) / 6,090 / 58.9 |
| 15 | 36.4 / 54.8 | **327 / 580** | 4,931 / 3,586 | 15 / 25 | 5 / 4 | **2,015/2,150** | **0** | 3,270 | 1,965 / 5,295 | 5,420 (1,200 T2) / 6,285 / 58.1 |
| 16 | **18.1 / 54.8** | **70 / 580** | 5,213 / 4,480 | 13 / 25 | 3 / **1** | **1,738/1,750** | **4** | **1,360** | 2,579 / **9,822** | 5,821 / 7,495 / 72.7 |
| 17 | 18.1 / 54.8 | **50 / 590** | 4,693 / 4,440 | 7 / 25 | 1 / **0** | 1,350 (full) | 753 | 905 | 2,579 / 10,932 | 8,541 / 8,035 / 91.5 |
| 18 | **8.9 / 54.8** | **30 / 580** | **2,110 / 3,735** | **3 / 25** | 1 / 0 | full | full | 235 | 4,349 / 13,913 | 7,655 / 12,515 / 110.6 |
| 19-28 | 4.3 | 30 | 1,484 -> 1,266 | 1 | 1 / 0 | full | full | 50 | 4,392-6,298 / 14,724-14,992 | 8,521 -> 36,343 |
| 29 | 31.3 | 30 | 225 | 1 | 1 / 0 | full | full | 50 | 6,696 / 16,083 | 40,485 |
| 30:29 | 2.0 | 30 | 0 | 0 | 1 / 0 | 995/1,000 | 617 | 0 | 6,905 / 19,156 (decided) | 47,685 |

Notes on the table:
- **Energy, not metal, was short from 0:40 to 4:00** (the reverse of gate15): energy bank 0-1 every sample from 0:40 to
  4:00 (`sim_check` e_true 0-2 from 0:40) while metal banked 294 -> 818. check_game: `[ ok ] metal stall`;
  `[FAIL] energy stall: 1,2,3,4,6,10,11,15,16`. vs_winners' top gap is the unspent metal: `2:00 m_bank ours 405 winners
  190 gap 12.65`, `5:00 m_bank 978 vs 217 gap 6.24`, `3:00 e_inc 78 vs 150 gap 3.60`.
- **The Vehicle Plant came first, at 0:33** (`built armvp t=33s`; winners' first lab 70-82 s, `lab_s 33 vs 77.5`), after one
  Solar (0:12) and before any extractor (first at 0:43): vs_winners `mex_before_lab 0 vs 3`, `energy_before_lab 1 vs 2`.
- **Extractors 1 at 1:00** (winners 3): check_game's first minute wrong again is `minute 1 extractors 1 vs 2.8 (-3.1 spreads)`,
  then `minute 1 energy 50 vs 76.1 (-1.9)`, `minute 2 constructors 1 vs 3.1 (-2.6)`, `minute 2 army 0 vs 110.8 (-1.4)`;
  `NEXT JOB: extractors at minute 1`.
- **Builders 1 to 2:00, 2 at 3-4, 3 at 5-6** (winners 2, 3, 4, 6). The plant's first output was a Beaver (ordered f=1020,
  0:34; done 2:02, 88 s under the energy stall), then a Stout at 2:52; the first Construction Vehicle at 4:00, the first
  Construction Bot at 6:11.
- **Extractors fell 11 -> 7 at 8-10** (raided) and never reached the winners' median; metal income under every winner at
  5-11.
- Army at the median only at 1 (0/0); under the players 2-12, above them 13-17 (4,931 vs 3,586 at 15:00), under again
  from 18.
- Labs: Vehicle Plant 0:33, Bot Labs 5:39, 9:02, 13:52. No Hovercraft Platform built this time (gate12-15 built one), but
  `lab:armhp` is still a candidate in 290 pick lines, including after the base fell (`lab:armhp@3648,4960 v=-9421` at
  17:00). No advanced lab, no converter, no wind.
- Composition (`[ANV] built`, whole game): 52 Pawns, 24 Blitzes, 9 Stouts, 5 Rocketeers, 5 Rovers, 4 Ticks, 3 Maces,
  2 Centurions; 6 Construction Bots, 4 Construction Vehicles, 1 Beaver, 1 Construction Turret; 40 extractors (+1
  Twilight), 12 Solars, 1 Advanced Solar, 4 Sentries (LLT), 2 radars.
- **The base fell at 15:00-18:00** (static 3,270 -> 1,360 -> 905 -> 235; labs 4 -> 1 -> 0; lost 5,295 -> 9,822 at 15-16)
  while our army stood at 4,693-5,213, above the winners' median. See §1, 14:00-18:00.

### Opening (0:00-5:00)

- The commander's first pick: `f=1 ... energy:armsolar@1384,3624 v=12505` (done 0:12). At f=391 the plan went stale on
  the economy and was **replanned to the Vehicle Plant** (`replanned (economy): other job armvp@1488,3664 (planned
  armsolar@1384,3544)`; `lab:armvp ... v=33913 t=19` with `pE=0.017`, metal 863, energy 1,030).
- Then the plan ran a chain of extractors walking south: `mex@1256,3704` (f=1021), `mex@584,4088` (f=1321), `mex@536,4536`
  (f=2506), `mex@616,5320` (f=3436), `mex@1016,5560` (f=4651): the commander 1,900 south of the start at 3:00 (`[ANV-RESCUE]
  f=5685 armcom ... at (896,5241)`), with no energy built from 0:12 to 2:42.
- **The plan foresaw the stall and kept it**: at f=5446 the commander's plan went stale with `where it foresaw (0, 2) m=561
  e=0 at 168 s (inc 12.3/78 dem 5.2/106)`: made at f=391, it had forecast an empty energy store at 2:48 and the plan's
  price for energy was `pE=0.017` the whole time (every commander pick 0:00-3:00). The second builder (the Beaver,
  #23257) priced energy at `pE=1.95-2.44` from 2:02 (`energy:armsolar@1384,3800 ... short=54.6`), so the two builders
  priced the same shortage 100x apart.
- The Beaver's picks at 2:43-3:01 were towers: `tower:armguard@3952,3200 v=-9747` (f=4891), `tower:armhlt@1664,4064
  v=-6739` (f=5191), negative values taken as the best job.
- At 3:01 a converter was picked with energy 24 and metal 418 (`convert:armmakr@1288,3608 v=-32`, then `v=6`); never built.

### Swing: below the players on both from 4:00

`Below the players on both from 4:00 (frame 7200): economy and army - metal income ours 13.50 vs the players 15.80 (played
on)` (gate15: 6:00, gate14: 5:00). First under the median two minutes running: energy income 1:00, army 2:00, metal income
and extractors 3:00. At 4:00: energy income 78 vs 150 (under every winner), army 366 vs 547, metal bank 818 unspent. In the
half minute before it the army raided (3 units), `[ANV-WALK] f=7200 ... 23257:armmex@113 28881:armsolar@174`.

### 5:00-9:00: the army attacks a base that is not there

- From 5:00 the army (8-15 units, 1,646-4,641) went `attack` to (6176,2784), (5953,2676), (6295,2706), (6626,2828): our
  `their_home` was (6626,2828) at 4:00-8:00, **2,150 from their real start** (6899,684). BARb's base was not found until
  `their_home` moved to (7061,1378) at 10:00 (710 off).
- killed 129 -> 764 at 6-9, lost 406 -> 1,278. check_game micro at 6: `contact 3 fired 5 noReply 8 outranged 13`
  (`[FAIL] more outranged hits than shots fired: 6`): it ran into towers at (6048,2800) (`[ANV-HEARD] f=11185 tower #26008
  corllt at (6048,2800) hit #28651 ... 458 away (range 435)`).
- Meanwhile extractors fell 11 -> 7 at 8-10 at home.

### 9:00-14:00: defend, army under the players

- `defend` every look 10:00-14:00 (60 a minute), at (2000,3296), (1377,3694), (2616,4600). Army 1,596-4,033 against the
  winners' 3,000-4,242; `[FAIL] army idle while stronger: 3,5,9,10`.

### 14:00-18:00: the army splits and flips target every second while the base falls

- From 14:40 the army is a dozen groups (n=1-17), and **the target changes nearly every look** (one look per 30 frames):
  `f=26557 retreat (1377,3694) n=11`, `f=26587 defend (2616,4600) n=14`, `f=26677 defend (1377,3694) n=16`, `f=26797
  intercept (4641,5012) n=2`, `f=26917 defend (4240,5840) n=4`, `f=26947 defend (2112,4336) n=5`, `f=26977 defend
  (1377,3694) n=16` ... (14:40-15:00). Mode switches per minute: 15:23, 16:25, 17:15 (gate15's worst was 10).
- check_game: `moving 35/60` at 15, `34/61` at 16, `20/58` at 17: half the army stood while the base fell; `idleInRange`
  29 and 34 at 15-16; `[FAIL] standing still under fire: 11,15,18,20`.
- BARb's army was 5,420-5,821 with its first tier-2 units (1,200-1,560) against our 4,931-5,213: comparable in value, but
  ours was split and flipping. Static 3,270 -> 235, labs 4 -> 0 by 18:00. The big fight came at 18:00 (`contact 562 fired
  340 idleInRange 244`), when the army was already at 2,110.
- 18:00-30:29: the commander and 13-16 units; `defend` 60 a minute at home. Their army reached 36,343 by 28:00 and killed the
  rest at 29-30.

## 2. Decisions

- **The opening put the Vehicle Plant first and no energy for 2.5 minutes**: lab at 0:33 with 1 Solar and 0 extractors
  before it (winners: 3 extractors, 2 energy, lab at 70-82 s). The commander's plan priced energy at `pE=0.017` while it
  forecast the store at 0 (§1 opening).
- **Watch (towers)**: 4 Sentries (`armllt`) at 6:43, 6:52, 7:13, 11:35. Negative-value tower picks were taken as the best job
  (`tower:armguard v=-9747`, `tower:armhlt v=-6739`, neither built). Winners by 3:00: `llt=0/1.7`.
- **Watch: attack-move.** **None.** No FIGHT order was issued. `fight_to` (`core-rs/src/game.rs:1365`) has no caller in
  `core-rs/src`; `CMD_FIGHT` appears only in `play.rs` (the world model's order table). The army's orders were
  `attack/defend/intercept/retreat/raid` moves (`[ANV-ARMY]`); the 37 `[ANV-RESCUE]` sends are all `move`. The commander's
  `fight=` in check_game's contact list is its firing classification, and `Job::Fight` (econ.rs) is a builder's rescue job
  label, issued as a move.
- **Watch: `[ANV-PLAN]`.** 46 `stale`, 44 `replanned` in the game (gate15: 165 / 154, with the base lasting 3 minutes
  longer). Per minute (stale/replanned): 0:1/1, 3:1/1, 5:2/1, 6:2/2, 7:2/0, 8:1/2, 9:2/3, 10:5/5, 11:6/6, 12:8/8,
  13:7/7, 14:6/5, 15:3/2, 19:0/1. Reasons: 23 `a building lost on its ground or nearest it` (raids 10-15), 17 `economy`, 3
  `a lab done it did not foresee`, 2 `a fighter of theirs reaches the next site`, 1 `done`. Also 7 `skips ...: another
  builder took it`. No reason repeats on the same builder without a change between; the economy re-plans held (17, against
  33 in gate15).
- **The same pick re-weighed with nothing changed**: the commander, alone from 17:00, took `radar:armrad@1344,5216` ~40
  times at 17:00-18:00 (`v=-17268 ... -19542`, negative every time), with `lab:armhp@3648,4960` (`v=-9421`) and the same
  candidates (`mex@1160,216`, `armsolar@1368,3672`, `armmakr@1384,3688`) in each of 48 pick lines that minute. A negative
  best job taken and re-weighed each look (as gate15's `tower:armllt` at 17:50).
- **Enemy start**: `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`; `their_home` (6626,2828) 4:00-8:00
  (2,150 off), (6916,2392) 8:00, (7061,1378) 10:00-18:00 (710 off), then **(1760,3664), our own base, 18:00-29:00** (their
  army in our base read as their home, as in gate15).
- **Scouting** (check_game): 18 sent, 7 looked, 1 wedged, 10 died; first 2:52 (`armstump#14760`).

## 3. Querytardation

`decide runs/gate16/g00 --check` (built at 8893fa0): `the replay matches the game, 16491 lines`, `every question was
answered from the tape`. `[ANV-ASK]` per minute (asked / asked again / units in use):

| min | asked | again | units | asked per unit | again share |
|---|---|---|---|---|---|
| 0 | 62,354 | 1,342 | 4 | (defs read once) | 2% |
| 1 | 1,886 | 1,225 | 6 | 314 | 65% |
| 2 | 3,249 | 1,428 | 10 | 325 | 44% |
| 4 | 3,779 | 1,701 | 22 | 172 | 45% |
| 6 | 5,556 | 1,639 | 43 | 129 | 29% |
| 8 | 11,929 | 2,287 | 59 | 202 | 19% |
| 10 | 12,309 | 3,703 | 82 | 150 | 30% |
| 12 | 13,541 | 3,316 | 145 | 93 | 24% |
| 14 | 16,349 | 3,933 | 183 | 89 | 24% |
| 15 | 16,190 | 4,604 | 173 | 94 | 28% |
| 16 | 12,490 | 2,020 | 159 | 79 | 16% |
| 17 | 13,130 | 4,036 | 135 | 97 | 31% |
| 18 | 6,757 | 2,159 | 114 | 59 | 32% |
| 19-27 | 3,717-4,542 | 1,939-2,774 | 110-113 | 33-41 | 47-73% |
| 28-30 | 1,811-3,050 | 761-1,713 | 105-119 | 15-29 | 42-56% |

- **No growth per unit**: questions per unit in use fall from ~320 at 1-2 to ~90 at 12-17 and ~35 after the base fell.
  Totals follow the units (peak 16,349 at 14 with 183 units).
- **The again share rises when nothing happens**: 47-73% at 19-27, with one commander and a dozen units at home. The top
  repeats there are the same every minute: `Economy_getPull/getIncome/getUsage@pick` 168-240 of 168-240 (every pick
  re-reads the whole economy and gets the same answer: the commander re-weighing its negative jobs, §2),
  `Team_getRulesParamFloat@safety` 120/120, `getEnemyUnits@w.refresh` 91-120/120, `Unit_CurrentCommand_getId/Params@safety`
  212/227 at 14, `Unit_getCurrentCommands@army.rejoin` 131-147 of 131-147 at 22-24 (with `command move@army.rejoin`
  0/131: a rejoin order re-sent every look). `Unit_getPos@w.refresh` again 216-1,756 of 1,592-9,010 (moving state, expected).
- `Unit_Weapon_getReloadFrame@w.micro` 794/1,266 again at 17 (the big fights).
- Decisions that repeat: the army's target flips at 14:40-17:00 (§1, 23-25 a minute), the commander's negative pick each
  look at 17:00-18:00 (§2), the rejoin order at 22-24.

## 4. AI time and frames

- `[ANV-TIME]` total per minute: 70 at 1 (f=1 worst 16 ms), 34-420 at 2-8, 218-562 at 9-12, 703-1,107 at 13-16, 581-809
  at 17-18, 113-405 after. Worst frame 31 ms (f=4891, 3:00, builders); **no frame over 33 ms** (gate15: 20).

## 5. Parity ([ANV-SIM], sim_check)

`sim_check ../runs/gate16/g00` (8893fa0): `360 states, 30 s ahead: metal |err| 68 (bias +18), energy |err| 142 (bias
-11)`. By 3-minute band (|err| / bias):

| min | metal | energy |
|---|---|---|
| 0-3 | 86 / +36 | 74 / +60 |
| 3-6 | 124 / +77 | 132 / +31 |
| 6-9 | 109 / +19 | **341 / -58** |
| 9-12 | 104 / -89 | 112 / -24 |
| 12-15 | 82 / -38 | **411 / -319** |
| 15-18 | 140 / +140 | 107 / -36 |
| 18-30 | 0-27 | 2-125 |

- The `now` fields against the engine: at 3:00 `flows=12.6/133.8 use=6.3/78.3 pull=12.6/145.8` (the model's flows match the
  pull; use is lower because energy is stalled). At 12:00 `flows=18.6/205.0 use=28.8/332.5 pull=28.8/332.5` and at 15:00
  `flows=27.2/363.1 use=34.1/508.8 pull=34.1/588.8`: **the state's flows hold 60-70% of the engine's draw** at 12-15 (the
  jobs it does not hold), yet the 30 s energy forecast is *under* the truth by 319 at 12-15: check what the state misses on
  the income side there (the Advanced Solar at 11:01, the Construction Turret at 10:20, or BARb's raids cutting the draw).
- At 21:00 (no buildings left) `flows=0.0/0.0 use=0.0/503.0 pull=0.0/1003.0`: an energy draw of 500-1,000 with no flow in
  the state, for the commander and 13 units. Something draws energy that the model does not list (the commander's own
  actions or a unit's ability).

## 6. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew".

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 52 / 172 (0.30x) | 0 / 1,000 | 22.7 / 13.5 | 1 |
| 5 | 59 / 215 (0.27x) | 50 / 3,010 | 34.1 / 20.4 | 1 |
| 6 | 13 / 172 (0.08x) | 50 / 3,660 | 41.0 / 29.5 | 1 |
| 8 | 62 / 973 (0.06x) | 340 / 6,435 | 50.2 / 36.4 | 1 |
| 10 | 1,311 / 1,637 (0.80x) | 290 / 8,441 | 59.4 / 46.3 | 1 |
| 13 | 3,539 / 3,964 (0.89x) | 866 / 14,571 | 75.4 / 55.6 | 1 |
| 15 | 5,514 / 5,420 (1.02x) | 866 / 22,201 | 89.2 / 58.1 | 1/1 |
| 17 | 5,501 / 8,541 (0.64x) | 866 / 29,981 | 91.5 / 91.5 | 1/1 |
| 20 | 5,910 / 10,885 (0.54x) | 2,051 / 42,436 | 123.6 / 153.0 | 4/1 |
| 25 | 6,627 / 20,943 (0.32x) | 2,101 / 76,751 | 146.6 / 229.2 | 4/1/1 |

- **Their army undercounted 0.06-0.30x at 3-8**, while our army was attacking (6626,2828), a place 2,150 from their base.
  Class: **in a player's sight** (the army stood 2,000 from their base for 4 minutes; 18 scouts sent, 10 died) and
  **inferable** (their income and the clock).
- **Their income over-read 30-65% at 3-15** (89.2 vs 58.1 at 15:00), under-read from 20 (123.6 vs 153.0). Class
  **inferable** (a player reads the extractors seen). Same as gate15.
- **Their buildings seen 866 from 11:00 to 17:00** against 10,228-29,981 true (towers 2,800-8,035). Class **in a player's
  sight** (our army walked by (6048,2800) at 6:00 and was shot by a tower there) and **inferable** (BARb's static grows
  with its income).
- **Their start**: `their_home` 2,150 off at 4:00-8:00, 710 off at 10:00-18:00, then **our own base at 18:00-29:00**. Class
  **inferable**: the start box and the map's spots put their base in the north-east corner; no player places the enemy's
  home in their own base.
- **Their advanced lab** (by 15:00) and tier-2 army (1,200 at 15:00, 4,160 at 17:00): not seen before it reached us. Class
  in sight if scouted.
- **Blip reads flip with the speed**: 179 blips read by speed; the same blip read as 2-5 different units (`#11410 corah
  corgarp corlevlr corsh corthud`; `#27174 corck corhvytrans cornecro corthud`; `#23642 corcv corstorm corthud`). Same blind
  spot as gate14-15. Class **inferable** (a player keeps a blip's last identity and reads the unit types BARb has made).

## 7. Bottom line

- **Loss at 30:29**, below the players on both from **4:00** (gate15: 6:00). The base fell at 15-18 with our army at or
  above the winners' median in value.
- **The gaps that matter most** (vs_winners on this map, check_game):
  1. **The opening: Vehicle Plant at 0:33 before any extractor, then no energy for 2.5 minutes** (energy bank 0 from 0:40
     to 4:00, metal 405-978 unspent; `2:00 m_bank 405 vs 190` gap 12.65, `3:00 e_inc 78 vs 150` gap 3.60, `mex_before_lab
     0 vs 3`, extractors 1 vs 3 at 1:00, builders 1 vs 3 at 2:00). The commander's plan forecast the empty energy store and
     priced energy at `pE=0.017` throughout; the Beaver priced the same shortage at ~2.
  2. **The army attacked a wrong home for 4 minutes (5-9)**, 2,150 from their base, into towers, while home extractors fell
     11 -> 7.
  3. **At 14:40-17:00 the army split into a dozen groups whose targets flipped every second** (23-25 mode switches a
     minute, half the army standing) while BARb's 5,400-5,800 army took the base and all 4 labs.
- **Attack-move**: none issued (§2).
- **Querytardation**: no growth per unit in use (320 -> 90 -> 35 questions per unit); the again share rises to 47-73% when
  nothing happens (19-27), driven by the per-pick economy reads, the commander's negative pick re-weighed each look and
  the army's rejoin order re-sent each look. `[ANV-PLAN]` stale 46 (gate15 165), no repeated reason.

## 8. check_game (spectator's run; `python -I tools/check_game.py runs/gate16/g00`)

- `[ok] metal stall`; `[FAIL] energy stall: 1,2,3,4,6,10,11,15,16`; `[FAIL] metal waste: 17,19-30`; `[FAIL] energy waste:
  18-20, 22-30`.
- `[FAIL] army idle while stronger: 3,5,9,10`; `[FAIL] below top players' army: 1-6, 9-30`; `[FAIL] builders idle while
  wasting: 17,19,22-27`.
- Micro: `[FAIL] more units hit without replying than firing: 6`; `[FAIL] more outranged hits than shots fired: 6`;
  `[FAIL] units standing still under fire: 11,15,18,20`.
- `[FAIL] behind the winners` on extractors, constructors and energy every minute; factories 3-5, 16-30; army 1-6, 9-30.
- `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 1 energy 50 vs 76.1 (-1.9)`, `minute
  2 constructors 1 vs 3.1 (-2.6)`, `minute 2 army 0 vs 110.8 (-1.4)`, `minute 16 factories 1 vs 2.9 (-2.3)`.
- `NEXT JOB: extractors at minute 1`. `win chance skipped: No module named 'numpy'` (run under `python -I`).
