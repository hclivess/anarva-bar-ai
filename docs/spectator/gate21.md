# gate21: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8. Launched by `tools/swing.py
runs/gate21` into `runs/gate21/g00` at about 04:22 on 2026-12-05, on fd2f7a6 (tape written out at every update and
before every job search) with the working tree's uncommitted changes (`econ.rs`, `tape.rs`, `run_match.py`, `swing.py`,
`check_game.py`). A first launch at 04:21 failed at once (a syntax error in `run_match.py`, no `g00`, `results.json`
"crash", swing printed "RESULT: none ... 0:00"); that output was overwritten by the real run. Start rule: choose in game.
Played to its end. **No HUNG** (the game quit by itself; the tape ends `F 55683`).

**Result: LOSS at 30:56** (`[HARNESS] decided f=55684`, `final f=55846 dead=true team=0`, `RESULT winners=1`; swing.py:
`LOSS at 30:56 (winners=1); below the players on both from 30:00`). Killed 11,631 / lost 67,843 metal at the decision
(gate19: 5,492 / 24,602, loss at 28:56).

BARb (the situation we faced): advanced lab at 16:00 (tier-2 army 1,380), tier 3 at 24:00 (4,200 at 26:00, 14,000 at
30:00); towers `defM` 3,125 at 16:00, 18,380 at 22:00, 53,845 at 30:00; metal income 66.7 at 16:00, 192.6 at 22:00,
349 at 30:00; extractor upgrades from 18:00 (`mex=32/2`, 45/24 at the end).

Record on disk: demo `runs/gate21/g00/demos/2026-12-05_03-22-25-282_Comet Catcher Remake 1.8_2026.09.03.sdfz` (719 KB),
`infolog.txt`, `tape_0.txt`, `runs/gate21.swing.txt`, `runs/gate21/check_game.txt`.

Pace: 1-6 real s per game minute. **Frames over 33 ms: 62**, worst 100 ms at f=27487 (15:16); every one from 9:30 on,
most at 14-17 (7 / 12 / 9 a minute) and 22-23 (7). gate19 had 5.

The yardstick is the players who won 1v1 on this map (`runs/replays.db` via swing.py): n=3 to 10:00, 2 at 11-14, 1 at
15-18, "as won" from 19:00.

## 0. Load

- Placed at (1377,3697) (`[ANV-START] best=(1378,3698)`), as gate03-19. BARb at (6899,684).
- `[ANV-THEIRSTART]` assumed (6626,3262), 2,590 off the truth, as gate17-19.

## 1. Build order, first 3 minutes

Commander (`[ANV-ORDER]` f=1 plan: extractor, Solar x3, lab, then far extractors):

| time | builder | build |
|---|---|---|
| 0:00 | commander | Metal Extractor (1256,3704) |
| 0:10 | commander | Solar (1384,3624) |
| 0:20 | commander | Solar (1384,3544) |
| 0:30 | commander | Solar (1304,3624) |
| 0:40 | commander | Bot Lab (1488,3664) |
| 0:58 | lab | Constructor (armck) |
| 0:59 | commander | Metal Extractor (1176,3336) |
| 1:22 | lab | Pawn (first armed unit; also the first scout, 1:34) |
| 1:22 | constructor #17982 | Metal Extractor (1992,3288) |
| 1:34 | lab | Constructor |
| 1:57 | lab | Pawn, Pawn |
| 1:58 | constructor #30645 | Solar (1384,3800) |
| 2:00 | constructor #17982 | Metal Extractor (2424,3736) |
| 2:23 | lab | Pawn |
| 2:35 | constructor #30645 | Metal Extractor (2432,3664) (resent twice, "never held"), then (2104,4328) |
| 2:37 | lab | Constructor |
| 2:44 | constructor #30645 | Energy Converter (1480,3784) |

By 3:00, ours / the 3 winners on this map (check_game): extractors 7 / 5.7, Solar 4 / 4.7, Bot Lab 1 / 0, Vehicle Plant
0 / 1, Rover 0 / 10.7, constructor vehicles 0 / 2, Pawns 4 / 0, bot constructors 3 / 0, Sentry 0 / 1.7, radar 0 / 1.
The extractor came first this time (gate19: lab at 49 s, no extractor first). The winners here open a Vehicle Plant and
Rovers; we open a Bot Lab and Pawns.

## 2. The game, minute by minute

Ours from `[HARNESS] stats/tech` team 0; players' median from swing.py; BARb only as the situation faced.

| min | metal inc (players) | energy inc (players) | army (players) | static | extractors (players) | labs | mode | BARb army / towers / inc |
|---|---|---|---|---|---|---|---|---|
| 1 | 4.3 (8.9) | 90 (70) | 0 (0) | 515 | 1 (3) | 1 | - | 0 / 0 / 6.6 |
| 2 | 8.9 (8.9) | 104 (120) | 54 (155) | 665 | 4 (3) | 1 | none | 146 / 90 / 6.6 |
| 3 | 15.8 (13.5) | 124 (150) | 216 (341) | 921 | 6 (5) | 1 | defend | 360 / 90 / 8.9 |
| 4 | 15.8 (15.8) | 178 (150) | 270 (547) | 1,531 | 6 (7) | 1 | defend | 360 / 270 / 15.8 |
| 5 | 27.8 (22.7) | 198 (220) | 746 (772) | 1,906 | 7 (10) | 2 | defend | 600 / 270 / 18.1 |
| 6 | 26.6 (34.1) | 215 (290) | 1,112 (942) | 2,161 | 9 (15) | 2 | defend | 650 / 630 / 22.7 |
| 7 | 27.2 (38.7) | 242 (350) | 1,649 (1,822) | 2,601 | 11 (16) | 2 | defend | 1,325 / 630 / 24.9 |
| 8 | 41.0 (41.0) | 289 (430) | 2,253 (2,843) | 3,527 | 17 (17) | 2 | defend | 1,560 / 1,095 / 27.2 |
| 9 | 47.9 (47.9) | 369 (510) | 2,982 (2,637) | 4,502 | 23 (22) | 3 | attack | 2,400 / 1,095 / 31.8 |
| 10 | 61.4 (54.8) | 516 (580) | 3,394 (3,001) | 4,912 | 25 (24) | 3 | attack | 3,040 / 1,275 / 36.4 |
| 11 | 60.5 (54.8) | 540 (580) | 3,990 (4,242) | 5,449 | 26 (25) | 4 | defend | 4,135 / 1,275 / 41.0 |
| 12 | 61.7 (54.8) | 600 (580) | 5,055 (3,881) | 6,280 | 26 (25) | 6 | attack | 5,075 / 1,535 / 45.6 |
| 13 | 54.8 (54.8) | 663 (590) | 6,235 (3,121) | 6,855 | 22 (25) | 7 | defend | 6,000 / 1,535 / 52.9 |
| 14 | 58.2 (54.8) | 800 (660) | 8,104 (3,586) | 8,410 | 27 (25) | 7 | attack | 6,805 / 2,285 / 50.2 |
| 15 | 66.9 (54.8) | 968 (580) | 11,167 (3,586) | 9,546 | 27 (25) | 8 | defend | 7,045 / 2,285 / 54.8 |
| 16 | 54.2 (54.8) | 994 (580) | 14,047 (4,480) | 9,583 | 20 (25) | 8 | defend | 8,425 (T2 1,380) / 3,125 / 66.7 |
| 17 | 43.6 (54.8) | 813 (590) | 12,419 (4,440) | 7,409 | 17 (25) | 4 | defend | 6,830 / 3,125 / 91.5 |
| 18 | 67.4 (54.8) | 818 (580) | 12,124 (3,735) | 8,592 | 12 (25) | 5 | defend | 7,970 / 6,780 / 93.8 |
| 19 | 47.3 | 848 | 12,016 | 7,604 | 10 | 5 | defend | 7,130 / 6,780 / 96.1 |
| 20 | 38.9 | 806 | 11,898 | 7,353 | 9 | 6 | defend | 6,850 / 9,775 / 112.2 |
| 21 | 59.4 | 908 | 13,002 | 8,018 | 12 | 6 | attack | 7,850 / 9,775 / 134.8 |
| 22 | 123.2 (reclaim) | 925 | 11,827 | 8,269 | 16 | 6 | attack | 8,080 / 18,380 / 192.6 |
| 23 | 41.0 | 977 | 12,354 | 8,370 | 17 | 6 | defend | 6,430 / 18,380 / 153.5 |
| 24 | 50.3 | 783 | 13,526 | 6,708 | 17 | 6 | attack (n=61) | 6,150 (T3 lab) / 21,105 / 160.4 |
| 25 | 38.7 | 811 | 12,616 | 6,753 | 16 | 6+T2 | defend | 10,300 / 21,105 / 190.2 |
| 26 | 58.1 | 798 | 13,900 | 7,269 | 17 | 7 | defend | 13,530 (T3 4,200) / 27,355 / 213.3 |
| 27 | 34.1 | 775 | 10,532 | 6,544 | 14 | 7 | defend | 18,430 / 27,355 / 230.3 |
| 28 | 7.7 | 422 | 5,396 | 4,744 | 8 | 6 | defend | 20,280 / 37,255 / 256.9 |
| 29 | 13.5 | 149 | 1,965 | 1,900 | 7 | 3 | defend | 25,010 / 37,255 / 307.3 |
| 30 | 11.2 | 37 | 465 | 200 | 4 | 0 | defend | 25,010 / 53,845 / 349.2 |

Players' values from 19:00 are their "as won" state: metal 54.8, energy 580, army 3,735, extractors 25.

Notes:

- **The economy matched the players to 15:00** for the first time on this map: metal income at or above their median
  at 2-5 and 8-15, extractors at or above at 2-3 and 8-14 (27 at 14:00, players 25). Energy income was under every winner
  at 2:00, 3:00, 5:00-8:00 and below to 11:00 (`first under two minutes running: energy 2:00, army 2:00, extractors 4:00,
  metal 6:00`). The lag at 6-7 (extractors 9-11 vs 15-16) closed by 8:00.
- **We never teched.** Eight tier-1 labs at 15:00 (`lab=8/0/0`), no advanced lab until 25:00, no extractor upgrade
  (`mex=27/0`), no fusion all game. BARb had its advanced lab at 16:00, upgraded extractors from 18:00 and tier 3 at
  24:00; at 30:00 its army was 10,060 tier 2 + 14,000 tier 3. Our 12-14k army was all tier 1 to the end.
- **16:00-17:00 took four labs and ten extractors** (labs 8 -> 4, extractors 27 -> 17, static 9,583 -> 7,409, lost
  4,925 -> 12,175 in one minute) while our 118-138 units stood in `defend`. Extractors kept falling to 9 at 20:00. The
  commander refused 494 rescues (`[ANV-RESCUE] armcom ... none`: `worth=0` early, `dies` from 15:00).
- **The army lead was never converted.** From 12:00 to 27:00 our army stood at 1.4-3.7x the players' "as won" army and
  our own `[ANV-CHECK] ratio` read 2.1-4.5, yet the mode was `defend` in all but short pushes: attack episodes at 4:39
  (n=7), 8:40-9:53 (toward (6116,2676), into the Sentries the scout had seen: lost 863, killed 0), 11:00, 11:40-12:04
  (lost ~730, killed ~625), 13:56-14:22, 21:00, 22:24 and 24:13-24:54 (n=61 toward (6916,3698), then retreat). Their tower
  line grew from 2,285 (15:00) to 53,845 meanwhile.
- **The collapse came at 26-29:** army 13,900 -> 10,532 -> 5,396 -> 1,965, BARb's tier 3 arriving; base gone by 30:00.
- **Waste:** metal store full at 10:00 (2,549/2,550), 11:00 (2,658/2,700) and 12:00 (2,892/2,900), the minutes after the
  extractors reached 25; energy waste 75.6/s at 1:00 and 94.4/s at 10:00. Metal stall at 16, 20 and 21; energy stall at
  9, 14 and 26-29. Builders 33-34 at 19-20 with 9-10 extractors and the metal bank empty.

## Swing

`Below the players on both from 30:00 (frame 54000): metal income 11.2 vs 54.8, army 465 vs 3,735 (played on)`. On
metal income alone we went under from 16:00-17:00 and stayed under in most minutes from 19:00; the army was above the
players' to 28:00. gate19 was below on both from 4:00.

## 3. Watched points

- **Attack-move: none.** `fight_to` (`core-rs/src/game.rs:1401`, `COMMAND_UNIT_FIGHT` = 44) has no caller, and the
  decision tape holds 0 `cmd 44` orders (move `cmd 42`: 2,412; build `cmd 35`: 2,366). The infolog's "fight" hits are
  the factory's `fighter` role (`[ANV-FAC]`), `t_fight=` in `[ANV-POST]`, and 11 `[ANV-SAFE] ... fight` lines (the
  commander's own self-defence state), none an order.
- **"ended raider unseen": 0** (gate19: not counted; self32/33: 207/169).
- **Scouting:** 7 Pawns, 4 Flashes and a Janus sent as scouts. The first went to the assumed start (6626,2828) and down
  the east edge; scouts sent toward the real base (6771,1378) at 7:23 / 9:14 / 11:34 / 23:39 all died on the way.
  `bases=0/1` in every `[ANV-SCOUT]` line: their base and labs were never seen. No radar at 3:00 (players 1).
- **Raids on extractors:** extractors 26 -> 22 at 12-13, 27 -> 17 at 16-17, 17 -> 9 at 17-20, 17 -> 8 at 26-28.

## 4. Sight gaps

Truth (`[HARNESS]` team 1) against what Anarvā logged (`[ANV-ARMY] enemy=` with its unseen estimate, `static=` buildings
seen, `inc=` its income estimate).

| min | their army known / true | their buildings seen / true | their income est / true |
|---|---|---|---|
| 3 | 312 / 360 (0.87x) | 0 / 940 | 18.1 / 8.9 |
| 5 | 665 / 600 (1.11x) | 0 / 1,870 | 31.8 / 18.1 |
| 8 | 1,070 / 1,560 (0.69x) | 370 / 4,065 | 50.2 / 27.2 |
| 10 | 2,928 / 3,040 (0.96x) | 860 / 5,765 | 59.4 / 36.4 |
| 12 | 5,563 / 5,075 (1.10x) | 820 / 8,490 | 66.3 / 45.6 |
| 14 | 5,684 / 6,805 (0.84x) | 820 / 10,897 | 80.0 / 50.2 |
| 15 | 10,874 / 7,045 (1.54x) | 820 / 15,597 | 86.9 / 54.8 |
| 16 | 12,087 / 8,425 (1.43x) | 1,050 / 16,412 | 89.2 / 66.7 |
| 18 | 9,277 / 7,970 (1.16x) | 1,150 / 28,132 | 100.7 / 93.8 |
| 20 | 6,250 / 6,850 (0.91x) | 2,450 / 39,167 | 112.2 / 112.2 |
| 22 | 7,514 / 8,080 (0.93x) | 2,790 / 42,772 | 119.0 / 192.6 |
| 24 | 5,390 / 6,150 (0.88x) | 3,275 / 57,657 | 125.9 / 160.4 |
| 26 | 6,003 / 13,530 (0.44x) | 5,923 / 72,657 | 130.5 / 213.3 |
| 28 | 7,133 / 20,280 (0.35x) | 6,408 / 90,177 | 151.2 / 256.9 |
| 30 | 13,341 / 25,010 (0.53x) | 6,458 / 123,102 | 169.5 / 349.2 |

`[ANV-CHECK] enemyArmyKnown` (the seen part only) is lower: 3,230 at 14:00, 6,815 at 16:00, 3,060 at 24:00.

Classed:

- **Their army over-read at 15-16 (1.4-1.5x)**, the minutes our 11-14k army stood in `defend`: the extra is the unseen
  estimate. *Inferable by a player* (from the income and the clock), and our estimate was wrong high.
- **Their army under-read from 26:00 (0.35-0.53x)**: the tier-3 units built at their base were not seen until they came.
  *In a player's sight* had the base been scouted (radar, air scout); never looked at (`bases=0/1`).
- **Their buildings: 5-11% seen all game** (52k of towers at 30:00, the advanced lab at 16:00, tier 3 at 24:00 never
  seen; no tier line in our log). *In sight, not looked at.*
- **Their income over-read at 3-16 (up to 1.8x), under-read from 22:00 (0.6x)** while they upgraded extractors (`mex
  32/2` -> 45/24) and built fusions. Extractor upgrades and fusions are *in a player's sight* if scouted, otherwise
  *inferable* from the clock; our estimate counts spots, not upgrades.
- Nothing found that is hidden from players too.

## 5. Bottom line (top failings)

1. **No tech:** eight tier-1 labs and 33 constructors instead of an advanced lab, extractor upgrades and fusion; BARb's
   tier 2 (16:00) and tier 3 (24:00) beat a tier-1 army 2-3x the players' size.
2. **The army lead sat in `defend`** at 12-27 (ratio 2-4.5 by its own count), and lost four labs and ten extractors in
   one minute (16-17) without stopping it.
3. **Their base never found** (`bases=0/1`); scouts sent to the assumed start, later ones died on the way; no radar,
   no air scout.
4. **Frames over 33 ms: 62** (worst 100 ms at 15:16), against 5 in gate19.
5. **Opening unit choice:** Bot Lab + Pawns where the winners here go Vehicle Plant + Rovers and constructor vehicles;
   energy under every winner at 2-8.
