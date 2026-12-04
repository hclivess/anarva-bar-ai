# gate08: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 16:07, launched by `tools/swing.py runs/gate08` into `runs/gate08/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first game of 10acbd1 (sites off our builders, a lab's ground and
the metal spots; labs sited first and never re-sited from the stand; a plan's constructors paid for).

**Result: loss at 34:01** (`[HARNESS] decided f=61234 dead=true team=0`, `RESULT winners=1` at f=61373; swing.py:
`LOSS at 34:01 (winners=1); below the players on both from 3:00`). It ended on our commander's death in the south-west
corner; its last `[ANV-SAFE]` line (f=59550, 33:05) has it at (644,5251) with 270 hp, leaving a Gator (`corgator#29347`).
The army was 0 from 26:00.

At the end: we had killed 3,408 metal and lost 15,069 (gate07: 5,422 / 16,180). Base gone at 17:00-22:00
(`lab=0/0/0` at f=32400 and again from f=39600), no extractor from 26:00, full stores from 21:00.

BARb (the situation we faced): one Cortex lab all game, its advanced lab at ~15:00 (`lab=1/1/0` at f=27000), experimental
at ~21:00 (`lab=1/1/1` at f=37800); at the end army 89,410, static 175,492, metal income 482.

The record is on disk:
- demo `runs/gate08/g00/demos/2026-12-04_15-07-49-485_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate08/results.json`, `runs/gate08/g00/check_game.txt`, `runs/gate08.swing.txt`.

Pace: 1-4 real s per game minute (check_game); 34 minutes in under 2 minutes of infolog time after load.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`). n is 3 up
to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) agrees on every row.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 ... start=2`, frames ran to 61,373. No crash.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03/04/06/07. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged from
  gate07, further forward and further from its spots than any winner's.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=`. Bank: `m=` / `e=` in `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **2.0 / 8.9** | 90 / 70 | 0 / 0 | **0 / 3** | 1 | 120 | 878 | 0 / 0 |
| 2 | 6.6 / 8.9 | 97 / 120 | 129 / 155 | 2 / 3 | 2 | 18 | 626 | 0 / 0 |
| 3 | 7.4 / 13.5 | 97 / 150 | 237 / 341 | 2 / 5 | 2 | **0** | 1,001 | 0 / 0 |
| 4 | 9.4 / 15.8 | 90 / 150 | 228 / 547 | **1 / 7** | **1** | 10 | 676 | 0 / 289 |
| 5 | 11.7 / 22.7 | 90 / 220 | 606 / 772 | 2 / 10 | **1** | 80 | 25 | 0 / 289 |
| 6 | 6.6 / 34.1 | 117 / 290 | 714 / 942 | 2 / 15 | 2 | 114 | 932 | 0 / 343 |
| 7 | 11.2 / 38.7 | 117 / 350 | 984 / 1,822 | 4 / 16 | 2 | 93 | 56 | 0 / 343 |
| 8 | 15.8 / 41.0 | 117 / 430 | 1,254 / 2,843 | 6 / 17 | 2 | 609 | 593 | 26 / 343 |
| 9 | 20.4 / 47.9 | 124 / 510 | 1,329 / 2,637 | 8 / 22 | 3 | 1,344 | 833 | 146 / 447 |
| 10 | 27.2 / 54.8 | 151 / 580 | 1,599 / 3,001 | 10 / 24 | 4 | **1,600/1,600** | **0** | 146 / 497 |
| 11 | 20.4 / 54.8 | 151 / 580 | 1,923 / 4,242 | 9 / 25 | 4 | 1,422 | **0** | 146 / 597 |
| 12 | 11.2 / 54.8 | 191 / 580 | 2,463 / 3,881 | 7 / 25 | 4 | 1,461 | **0** | 146 / 870 |
| 13 | 13.5 / 54.8 | 145 / 590 | 2,733 / 3,121 | 5 / 25 | 6 | 1,302 | 6 | 146 / 1,487 |
| 14 | 11.7 / 54.8 | 206 / 660 | 2,895 / 3,586 | 5 / 25 | 9 | 1,164 | **0** | 266 / 1,556 |
| 15 | 86.0 / 54.8 | 206 / 580 | 3,327 / 3,586 | 11 / 25 | 9 | 1,749/1,750 | 9 | 736 / 1,716 |
| 16 | 24.9 / 54.8 | 171 / 580 | 4,029 / 4,480 | 10 / 25 | 4 | full | 0 | 1,000 / 3,038 |
| 17 | 15.8 / 54.8 | 184 / 590 | 4,191 / 4,440 | 7 / 25 | 3 | full | 0 | 1,139 / 4,552 |
| 18 | 8.9 / 54.8 | **37** / 580 | 4,029 / 3,735 | 3 / 25 | 2 | | | 1,139 / **7,503** |
| 19 | 25.4 / 54.8 | 37 / 580 | 3,414 / 3,735 | 2 / 25 | 2 | | | 2,280 / 8,484 |
| 20 | 4.3 / 54.8 | 64 / 580 | 1,599 / 3,735 | 2 / 25 | 3 | | | 2,821 / 10,751 |
| 21 | 80.4 / 54.8 | 64 / 580 | 1,383 / 3,735 | 3 / 25 | 3 | 1,250/1,250 | 16 | 2,821 / 11,349 |
| 22 | 79.3 / 54.8 | 30 / 580 | **54** / 3,735 | 1 / 25 | 1 | 1,050/1,050 | 787 | 3,547 / 14,009 |
| 26 | 2.0 / 54.8 | 30 / 580 | **0** / 3,735 | 0 / 25 | 1 | full | full | 4,183 / 14,267 |
| 34 | 4.3 / 54.8 | 30 / 580 | 0 / 3,735 | 1 / 25 | 1 | 1,050/1,050 | 1,000/1,000 | 3,408 / 15,069 (final) |

Notes on the table:
- check_game: energy STALL at 5, 10-17, 19; metal STALL at 3; metal WASTE at 10, 15-17, 21-34; energy WASTE 23-34.
  **9:00-17:00: metal store full (1,344-1,750) while the energy store was empty**: metal we could not spend because energy
  income stayed at 117-206 against the players' 430-660.
- Metal income 86 at 15:00 and 80 at 21-22 are short spikes (reclaim) into an already full store.
- Labs: a Bot Lab at 0:53 (f=1612), a second Bot Lab at 10:42 (t=642 s) and a third at 18:37 (t=1117 s). No Vehicle Plant,
  no advanced lab all game. Both labs lost 17:00-18:00 (`lab=0/0/0` at f=32400).
- Composition (`[ANV] built` to 14:00): 28 Pawns, 9 Warriors, 2 Fleas, 1 Rocketeer; 12 Construction Bots (only one by
  5:45); 23 extractors, 9 Solars, 1 Energy Converter (1:05), 7 LLTs, 2 radars.
- Builders: 1-2 to 9:00 (winners on this map 4-6 by 4-5 min), peak 9 at 14-15.

### Opening (0:00-3:00): three Solars and the lab before any extractor

- **0:00**: `[ANV-ORDER] f=1 ... order energy@1384,3624 > energy@1384,3624 > energy@1384,3624 > lab@1488,3664 >
  mex@1256,3704(w=3) > mex@1176,3336(w=7) > ...`.
- **Siting (10acbd1)**: the commander stood at (1377,3697). The first buildings went to (1384,3624), (1384,3544),
  (1304,3624) (Solars), (1488,3664) (lab, 111 away) and (1384,3768) (converter, 71 away). **None under the commander and
  none on a metal spot** (the nearest spots, (1256,3704) and (1176,3336), stayed free and took the first two extractors).
  10acbd1's siting did what it was meant to.
- **The lab was put off three times, each for one more Solar**: `[ANV-PLAN] f=406 stale: economy (0, 1) m=864 e=1050
  where it foresaw (0, 0) m=778 e=1000` -> `other job armsolar@1384,3544 (planned armlab@1488,3664)`; the same at f=736
  (`e=1100` foreseen `1050`) and f=1066. Each stale is the energy store reaching full a little above the forecast: the plan
  did what it foresaw and was searched again anyway (querytardation).
- Solars at 0:12, 0:23, 0:34, **Bot Lab at 0:53**, **Energy Converter at 1:05** (`armmakr`, energy store 1,243/1,250,
  metal 136), first extractor **1:13**, second 1:38. **Metal income 2.0 at 1:00** (players 8.9), extractors 0 (players 3).
- check_game, opening by 3:00 against the 3 winners on this map: `fav=0/10.7 solar=3/4.7 mex=2/5.7 pw=4/0.0 cv=0/2.0
  rad=1/1.0 llt=0/1.7 lab=1/0.0 ck=1/0.0 vp=0/1.0 flea=1/0.0 makr=1/0.0`. The winners open a Vehicle Plant with Rovers and
  Construction Vehicles; we opened a Bot Lab and made Pawns.
- **The lab made one constructor in its first five minutes**: `[ANV-FAC]` from f=2340 to f=10400 executed 12 fighters
  (9 Pawns, a Warrior, a Rocketeer, a Flea) and no constructor; the second Construction Bot came at 5:45 (t=345 s).
  - The only Construction Bot (#3903) walked to (616,5320), 2,100 from the start, and was hunted there by a Rascal:
    `[ANV-SAFE] f=5430 armck #3903 leave at (393,5585) ... hp=18 ... foes=1 [corfav#11067...]`. Builders 1 at 4:00-5:00.
- vs_winners top gaps: `2:00 m_bank 18 vs 190 (gap 10.1)`, `5:00 mex 2 vs 10 (4.0)`, `4:00 builders 1 vs 4 (3.0)`,
  `3:00 m_inc 7.4 vs 13.5 (2.65)`, `3:00 e_inc 97 vs 150 (2.65)`.

### Swing: below the players on both from 3:00

`Below the players on both from 3:00 (frame 5400): economy and army - metal income ours 7.40 vs the players 13.50`, the
same minute as gate03/04/06/07. First under the median two minutes running: metal income and extractors 1:00, energy
income and army 2:00. Metal income was under every winner every minute except the reclaim spikes.

### 3:00-9:47: few builders, energy flat

- Extractors 2 -> 1 -> 2 -> 2 at 3-6 while the winners went 5 -> 15. Energy income 90-117 to 8:00 (players 150-430).
- Army target flips at 3:00: 20 changes, 11 of them mode changes (one Rascal raiding the far builder:
  `[ANV-POST] f=5257 #11067 dropped at (1584,3664) n=1` / `kept` alternating every 30 frames).

### 9:47-16:15: the whole army stood six minutes in the empty corner

- **f=17617 (9:47)**: `[ANV-ARMY] attack (7496,5872) n=21 ours=3881 enemy=1015`. The target is `[ANV-RAID]
  their_home=7496,5872`, the south-east corner; their real start was (6899,684), the north-east, **5,200 away**.
- The army got there: `[ANV-FORM] f=20107 attack n=23 ... armpw#27416@7528,5876 d=250`, and then stayed:
  `attack kept (7496,5872)` with **`here=0`** on every line from f=18457 to f=28057 (n=21 -> 33). Zero target changes in
  minutes 10-15. Nothing of theirs was there; kills 146 -> 309 in six minutes.
- Meanwhile metal was full and energy empty at home (10-14).

### 16:15-22:00: raiding far away while the base fell

- From f=29647 (16:28) the army raided extractors in the south-east, `raid (5864,5560) n=38`, `raid (6200,4264)`, and
  flipped between `raid` and `defend (1377,3694)` / `defend (3136,4320)` **20 times in 3 minutes** (f=29647-32797), never
  getting home.
- `[ANV-FOES] f=30600`: Raiders, Levelers, Reapers and Mist at (1816-2343,3545-3865), 450-1,000 from our start.
- Lost 4,552 -> 7,503 at 17-18, both labs and the converter gone (`lab=0/0/0 conv=0/0` at f=32400), energy income 184 -> 37.
  Army 4,029 (18:00) -> 54 (22:00), split to n=7-23 between `retreat (1377,3694)` and `defend (1152,1712)`.

### 22:00-34:01: the commander alone

- From 22:00 the commander and 1-3 builders; army 0 from 26:00; stores full (WASTE 21-34).
- The commander fell to 441 hp at 15:07-15:37 (check_game: `LOW`), recovered, then was worn to 115 at 32:30-32:34 and
  killed at 34:01 near (640,5250).

## 2. Decisions

- **Attack-move: none.** `fight_to` has no caller in `core-rs/src` (only its definition). Modes logged: `defend`, `attack`,
  `raid`, `retreat`, `intercept`.
- **Target flips** (`[ANV-ARMY]` lines that are not `kept` and differ from the one before; changes / mode changes):

  | min | 3 | 4 | 6 | 8 | 10-15 | 16 | 17 | 18 | 19 | 20 | 21 |
  |---|---|---|---|---|---|---|---|---|---|---|---|
  | changes | 20 | 6 | 7 | 6 | **0** | 5 | 16 | 10 | 6 | 17 | 16 |
  | mode changes | 11 | 3 | 0 | 0 | 0 | 2 | 12 | 8 | 6 | 9 | 10 |

  One target held for six minutes with nothing there, then raid/defend swings once the base was attacked.
- **`[ANV-POST]`**: 2,205 lines, 1,310 of them `n=1` (gate07: 25,208 / 15,922): b18ea22's posts are far fewer.
- **`[ANV-PLAN] stale`**: the opening's three stales (energy store crossing full) each put the lab back one Solar.
- **Scouting** (`[ANV-SCOUT]`, 22 lines, 4 Pawns): see Sight gaps.
- **Rescues**: `sent=0` every minute except 13:00 (`sent=11`); refused for `worth<cost` and `dies`.

## 3. Querytardation: the commander's 120 searches a minute, still there

- `[ANV-SEARCH] m=26 total=120 armcom#17648=120(helping:120)`, the same at 27, 28, 29, 30 and 115 at 33: one pick every
  15 frames for one commander with nothing changing (gate07's loop). AI time 950-1,050 ms a minute at 27-31 and 1,184 at 34
  with one or two units.

## 4. Frames over 33 ms: 11 (gate07: 39)

`[ANV-TIME]` per minute: 1:00 4 over (worst 164 ms, the opening search), 2:00 1 (88), 6:00 1 (40), 14:00 3 (46),
20:00 2 (120). The commander loop at 26-31 stayed under 33 ms per frame this time (worst 12-32 ms).

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: `enemyArmyKnown` in `[ANV-CHECK]`, `budget` and `static` in
`[ANV-ARMY]`.

| min | enemy army known / budget / true | their static seen / true | their labs (true) |
|---|---|---|---|
| 3 | 26 / 33 / 266 | 0 / 1,180 | 1 |
| 5 | 146 / 168 / 746 | 0 / 2,160 | 1 |
| 8 | 600 / 657 / 1,345 | 190 / 5,085 | 1 |
| 10 | 480 / 526 / 2,560 | 190 / 7,555 | 1 |
| 12 | 1,080 / 1,154 / 5,105 | 190 / 9,404 | 1 |
| 15 | 1,315 / 1,414 / 6,940 | 240 / 14,582 | 1/1 (T2 ~15:00) |
| 18 | 5,900 / 6,174 / 9,350 | 330 / 26,657 | 1/1 |
| 21 | 6,605 / 6,911 / 7,965 | 330 / 41,137 | 1/1/1 (T3 ~21:00) |
| 24 | 7,835 / 8,157 / 18,940 | 330 / 59,587 | 1/1/1 |
| 33 | 8,085 / - / 81,210 | - / 167,652 | 1/1/1 |

- **Their start was never found, and the guess moved to the wrong corner.**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`; truth (6899,684), 2,590 off (as gate03-07).
  - The scout Pawn #19089 checked (6626,2828), (6626,2538), (6626,2248), then **(8076,72) at f=5827 (3:14): `seen=-0
    labs=-0 []`**. Its straight path from (6626,2248) to (8076,72) passes ~770 from their real start, outside its 429 sight.
  - After the centre came up empty, `[ANV-RAID] their_home` switched to **(7496,5872)** (64 lines), the second candidate in
    `[ANV-THEIRSTART] likeliest: (6626,3262)=6424 (7496,5872)=6397 (7641,72)=6390 ...`. (7641,72), 760 from the truth, scored
    6390 against 6397: the scout looked near it but not at it, and its north corner was never looked at again.
  - Every send logged `bases=0/1`. At f=9487 the scout saw an extractor at (6626,1522) (`[cormex]`), died at f=9667 at
    (6407,1832); `[ANV-FOES]` held `corgator#17293@6305,1690`. Units and extractors north-east, none south-east.
  - Class: **inferable** (the side their raiders came from, extractors seen at (6626,1522), no contact at all in the
    south-east) and **in a player's sight** with one more look at the north corner. A player would not walk 21-33 units to an
    empty corner and hold them there six minutes.
- **Their army was undercounted 3-5x from 3:00 to 15:00** (known 480-1,315 against 2,560-6,940). Class: **inferable**
  (the income shown and the time give a player a floor on what they can have made).
- **Their tier 2 (~15:00) and tier 3 (~21:00) and their static** (14,582-167,652, seen 190-330): never scouted. Class: in a
  player's sight if scouted.

## 6. Bottom line

- **Loss at 34:01**, the commander killed alone in the south-west; the base fell at 17:00-18:00 to a push our army was not
  home for.
- Against the 1v1 winners on this map: below on both from 3:00 (as gate03/04/06/07), metal income under every winner every
  minute but two reclaim spikes, extractors and builders behind every minute.
- **The three findings that matter most:**
  1. **The army attacked an empty corner for six minutes** (`attack kept (7496,5872)` with `here=0`, 9:47-16:15, n=21-33):
     the scout missed their start at (6899,684) by ~770 at 3:14 and the guess moved to the south-east, though their units
     and extractors had been seen north-east. Then it raided far away and flipped raid/defend 20 times in 3 minutes while
     the base fell (17:00-18:00).
  2. **The opening**: three Solars and the lab before any extractor (lab put off three times by an energy store crossing
     full that the plan had foreseen; first extractor 1:13, metal income 2.0 at 1:00 vs 8.9), then **one constructor in the
     lab's first five minutes** (12 fighters in a row), and that one lost far away. Builders 1-2 to 9:00 against the
     players' 4-6.
  3. **Energy never grew**: 90-206 income all game against the players' 150-660; 9:00-17:00 the metal store sat full
     (1,344-1,750) with energy at 0 (metal WASTE and energy STALL in the same minutes). Then the commander's 120-a-minute
     repeat search (`helping:120`) for the last eight minutes, as in gate07.
- Better than gate07: siting (no building under the commander or on a spot), 11 frames over 33 ms (gate07: 39), posts
  `n=1` 1,310 (gate07: 15,922).

## 7. check_game (`runs/gate08/g00/check_game.txt`)

- `[FAIL] metal waste: 10,15,16,17,21-31,33,34`; `[FAIL] energy waste: 23,25-31,33,34`;
  `[FAIL] metal stall: 3`; `[FAIL] energy stall: 5,10-17,19`.
- `[FAIL] army idle while stronger: 2`; `[FAIL] army did not move: 23,24`; `[FAIL] factory idle: 21`;
  `[FAIL] builders idle while wasting: 15,33,34`.
- `[FAIL] micro: more units hit without replying than firing: 4,8`; `more outranged hits than shots fired: 4,6`;
  `units standing still under fire: 19`. `[ ok ]` idle with a target in reach; `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors, constructors, energy and army every minute; factories from 3:00.
- Commander contacts: LOW at 15:07-15:37 (3,717 -> 441), 32:14-32:21 (509) and 32:30-32:34 (112).
