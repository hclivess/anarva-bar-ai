# gate22: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8. Launched by `tools/swing.py
runs/gate22` into `runs/gate22/g00` on 2026-12-06 (demo stamped 13:52), on fde9538 (field hold counts our labs too).
Start rule: choose in game. Played to its end. **No HUNG** (no `g00/HUNG`; the game quit by itself after the result).

**Result: LOSS at 44:13** (`[HARNESS] decided f=79607`, `final f=79773 dead=true team=0`, `RESULT winners=1`; swing.py:
`RESULT: LOSS at 44:13 (winners=1); below the players on both from 5:00`). Killed 10,289 / lost 31,130 metal. From 30:00
only the commander was left (army 0, one extractor); it lived 14 more minutes and died running from a Karganeth.

BARb (the situation we faced): its first raider (a Grunt, `corak#16431`) reached our extractors at 3:10; advanced lab at
14:00 (`lab=1/1/0`), tier-2 army 4,360 at 17:00, 10,720 at 22:00; towers `defM` 3,075 at 11:00, 14,310 at 22:00; tier 3
at 33:00; metal income 41 at 10:00, 119 at 20:00, 195 at 30:00.

Record on disk: demo `runs/gate22/g00/demos/2026-12-06_13-52-26-609_Comet Catcher Remake 1.8_2026.09.03.sdfz` (975 KB),
`infolog.txt`, `tape_0.txt`, `runs/gate22.swing.txt`.

Pace: the game ran fast (about 4-5 real s per game minute). `[ANV-TIME]`: **4 frames over 33 ms** all game, worst 65 ms
at f=47475 (26:22) (gate21: 62).

The yardstick is the players who won 1v1 on this map (`runs/replays.db` via swing.py / `vs_winners.py --map`): n=3 to
10:00, fewer after, "as won" from 19:00.

## 0. Load

- Placed at (1377,3694), as gate03-21. BARb at about (6550, top-right box).
- `[ANV-THEIRSTART]` assumed (6626,3262) again (box centre (7373,3072), 476 candidates).

## 1. Opening: the lab dropped out of the plan at 0:29

The f=1 order was the same as gate21's: extractor, Solar x3, Bot Lab at (1488,3664), then extractors. It did not hold:

| time | builder | build |
|---|---|---|
| 0:00 | commander | Metal Extractor (1256,3704) |
| 0:10 | commander | Solar (1384,3624) |
| 0:20 | commander | Solar (1384,3544) |
| 0:29 | commander | **replanned**: `[ANV-PLAN] f=886 stale: economy ... m=739 e=1050 where it foresaw m=677 e=1100` -> extractor (584,4088) instead of the third Solar; the new plan holds no lab near the front |
| 0:57 | commander | Metal Extractor (536,4536) |
| 1:15 | commander | Solar (600,4328) |
| 1:26 | commander | Metal Extractor (1176,3336), then walks north |
| 3:03 | commander | Metal Extractor (904,2296) |
| 3:12 | commander | **replanned (economy)**: Bot Lab at (944,2448), 1,250 from the start, done 3:30 |
| 3:42 | lab | first Pawn (first armed unit; players 1:36) |
| 4:12-5:00 | commander | extractors (1144,1704), (600,872), (840,536)... in the far north |
| 4:33 | lab | first constructor |

One look at the economy that differed by 50 energy from the forecast threw away the opening plan (querytardation: the
game did nearly what the plan foresaw). The new plan sent the commander on an extractor walk with **no lab until 3:30,
no unit until 3:42 and the metal store full** (826/1100 at 1:00, 1091/1150 at 2:00, **1250/1250 at 3:00, `metal=WASTE`**).

Same-map winners (`vs_winners.py runs/gate22 --map "Comet Catcher Remake 1.8"`, n=3): lab at 77 s (ours 210 s), first
armed unit 96 s (ours 210 s), metal bank 190 at 2:00 (ours 1,091), builders 4 at 4:00 (ours 1), extractors 10 at 5:00
(ours 3).

**3:10-4:00: one Grunt took the south base.** `corak#16431` killed extractors and Solars at (584,4088), (536,4536) and
the start (`[ANV-LAND] corak_gator_laser on armmex`); the commander, at (812,2431), refused every rescue (`[ANV-RESCUE]
armcom ... none: armmex ... worth=0`, 30+ lines). Extractors 5 -> 2, metal income 15.8 -> 6.6, lost 715. The economy took
until 8:00 to get back to its 3:00 level.

## 2. The game, minute by minute

Ours from `[HARNESS] stats/tech` team 0; players' median from swing.py; BARb only as the situation faced.

| min | metal inc (players) | energy inc (players) | army (players) | extractors (players) | labs | turrets | mode mix (`[ANV-ARMY]` lines) | BARb army / towers / inc |
|---|---|---|---|---|---|---|---|---|
| 1 | 6.6 (8.9) | 70 (70) | 0 (0) | 2 (3) | 0 | 0 | - | 0 / 0 / 6.6 |
| 2 | 8.9 (8.9) | 90 (120) | 0 (155) | 3 (3) | 0 | 0 | - | 86 / 0 / 8.9 |
| 3 | 15.8 (13.5) | 90 (150) | 0 (341) | 5 (5) | 0 | 0 | - | 215 / 90 / 13.5 |
| 4 | 6.6 (15.8) | 70 (150) | 108 (547) | 2 (7) | 1 | 0 | defend 40, intercept 9, raid 3 | 551 / 180 / 15.8 |
| 5 | 5.4 (22.7) | 77 (220) | 162 (772) | 3 (10) | 1 | 0 | defend 40, attack 19, raid 1 | 508 / 540 / 18.1 |
| 6 | 15.8 (34.1) | 104 (290) | 216 (942) | 5 (15) | 1 | 0 | defend 56, attack 4 | 728 / 630 / 22.7 |
| 7 | 15.8 (38.7) | 131 (350) | 216 (1,822) | 6 (16) | 1 | 0 | attack 24, defend 24, intercept 8, raid 4 | 1,075 / 810 / 24.9 |
| 8 | 44.6 (41.0) | 158 (430) | 366 (2,843) | 6 (17) | 1 | 0 | attack 58, defend 2 | 1,202 / 1,490 / 26.0 |
| 9 | 21.3 (47.9) | 198 (510) | 657 (2,637) | 8 (22) | 1 | 0 | attack 60 | 1,506 / 1,580 / 31.8 |
| 10 | 20.4 (54.8) | 225 (580) | 765 (3,001) | 11 (24) | 2 (+Hovercraft 9:38) | 0 | attack 60 | 1,969 / 1,930 / 41.0 |
| 11 | 31.8 (54.8) | 358 (580) | 1,922 (4,242) | 13 (25) | 2 | 0 | intercept 22, defend 18, raid 15, retreat 4, attack 1 | 2,098 / 3,075 / 45.6 |
| 12 | 34.1 (54.8) | 338 (580) | 2,732 (3,881) | 15 (25) | 2 | 1 (11:48) | defend 29, intercept 27, attack 4 | 2,641 / 3,360 / 51.9 |
| 13 | 72.2 (54.8) | 385 (590) | 3,380 (3,121) | 15 (25) | 2 | 1 | defend 35, intercept 25 | 2,199 / 4,230 / 61.1 |
| 14 | 32.7 (54.8) | 465 (660) | 5,054 (3,586) | 13 (25) | 2 | 1 | intercept 45, defend 15 | 2,567 (T2 lab) / 5,540 / 63.4 |
| 15 | 33.3 (54.8) | 459 (580) | 5,486 (3,586) | 13 (25) | 2 | 1 | intercept 45, defend 15 | 3,281 / 6,795 / 72.3 |
| 16 | 27.0 (54.8) | 376 (580) | 5,324 (4,480) | 6 (25) | 1 | 1 | intercept 60 | 3,204 / 7,850 / 75.4 |
| 17 | 12.5 (54.8) | 427 (590) | 5,324 (4,440) | 4 (25) | 2 (Bot Lab 16:24) | 1 | intercept 58, defend 2 | 6,312 (T2 4,360) / 9,900 / 91.5 |
| 18 | 14.8 (54.8) | 490 (580) | 5,324 (3,735) | 5 (25) | 2 | 1 | intercept 38, defend 14, retreat 8 | 6,966 / 10,095 / 103.0 |
| 19 | 26.0 | 526 | 5,519 | 5 | 2 | 1 | intercept 40, retreat 18, defend 2 | 9,026 / 11,860 / 116.7 |
| 20 | 19.8 | 544 | 6,018 | 6 | 2 | 1 | intercept 28, retreat 17, defend 12 | 11,309 / 12,720 / 119.0 |
| 21 | 24.2 | 504 | 5,365 | 6 | 2 | 1 | retreat 44, intercept 16 | 11,286 / 14,020 / 125.9 |
| 22 | 28.5 | 483 | 6,034 | 7 | 1 | 1 | retreat 34, defend 14, intercept 12 | 13,739 / 14,310 / 142.0 |
| 23 | 20.4 | 401 | 4,849 | 8 | 1 | 1 | intercept 38, retreat 14, defend 8 | 15,469 / 14,310 / 142.0 |
| 24 | 26.7 | 314 | 4,394 | 10 | 1 | 1 | defend 25, intercept 21, retreat 14 | 15,693 / 16,095 / 142.0 |
| 25 | 24.9 | 261 | 3,984 | 10 | 1 | 0 | intercept 28, retreat 26, defend 6 | 17,063 / 16,095 / 142.0 |
| 26 | 25.5 | 239 | 3,259 | 10 | 1 (Bot Lab 26:18) | 0 | retreat 28, intercept 16, defend 1 | 19,036 / 19,075 / 148.9 |
| 27 | 20.4 | 112 | 1,299 | 8 | 0 | 0 | retreat 23, intercept 13, defend 11 | 19,176 / 25,375 / 150.0 |
| 28 | 13.5 | 30 | 1,299 | 5 | 0 | 0 | retreat 17 | 21,318 / 25,465 / 174.1 |
| 29 | 11.2 | 30 | 355 | 4 | 0 | 0 | defend 53, retreat 7 | 23,738 / 29,165 / 181.0 |
| 30 | 4.3 | 30 | 270 | 1 | 0 | 0 | defend 16, retreat 3 | 26,478 / 30,465 / 194.8 |
| 31-44 | 2-6.6 | 30 | 0 | 0-2 | 0 | 0 | none (commander only) | 28,548 -> 97,239 at the end; tier 3 from 33:00 |

Players' values from 19:00 are their "as won" state: metal 54.8, energy 580, army 3,735, extractors 25.

Notes:

- **Labs: no spam this time.** Never more than 2 at once (`lab=2/0/0` at most). Built: Bot Lab 3:30 (944,2448),
  Hovercraft Plant 9:38, Bot Lab 16:24 (after the first was lost at 16:00), Bot Lab 26:18, and one more late; the
  Vehicle Plant was ordered at 14:33 (1504,3456) and again at 25:27 but never finished. Winners: 3 tier-1 labs by
  15:00; we had 2.
- **Construction Turrets: 1** (11:48, (1624,3672)), gone by 25:00. Winners: about 3 by 10:00.
- **No tech.** The advanced lab was ordered at 17:50 (1352,3464) and 21:15 (1432,2648) and never finished (`lab=x/0/0`
  all game). **No moho** (`mex=n/0` all game; one Twilight, `armamex`). Winners: advanced lab median 12:42, 6 mohos by
  20:00.
- **Extractors peaked at 15 (12-13 min)** against the winners' 25, then fell 13 -> 6 at 15-16 and 6 -> 4 at 17, the
  minutes BARb's advanced lab came out; never above 10 again.
- **Energy under every winner from 2:00 to the end**; energy income fell from 544 (20:00) to 30 (28:00).
- **Waste:** metal store full at 2:00-3:00 (opening, no lab), 7:00 (1,398/1,400), 9:00 (1,499/1,500), 16:00
  (1,498/1,500), 25:00-26:00 (1,723/1,725), 28:00-30:00 (full). Energy stalled at 4-6 (44, 2, 29 banked) and 10, 12-13.
- The army: Pawns (39), Anacondas (32), Skimmers (16), Fleas (8), Wombats (5), 2 Hammers, 2 Beamers, a Warrior. After
  9:38 the Hovercraft Plant made most of it.

## Swing

`Below the players on both from 5:00 (frame 9000): metal income 5.4 vs 22.7, army 162 vs 772 (played on)`. First under
the players' median two minutes running: energy 2:00, army 2:00, metal 4:00, extractors 4:00. The army went above the
players' median from 13:00 to 25:00 (5,000-6,000 vs 3,100-4,500) while metal income and extractors stayed under
every winner from 15:00. gate21 was below on both only from 30:00: this is the worst opening on this map since gate19.

## 3. Army

- **Where it went.** Attacks at 5:38-5:59 (n=2-3 toward (2740-3383, 2600-3100)), 7:16-8:02 (n=4-6 toward (3383,2642)),
  and 10:17-11:00 (n=12-18 toward (3543,2135) and (1895,1777)), all short of the map's middle (x=4096). Pawn raids to
  (6840,2312) at 4:44, (5256,3112) at 4:53-5:04, (4312,1832) at 7:48, and 1-2 units to (5144-7544, 4136-5560) at
  11:25-11:44. **From 11:01 to the end every `[ANV-ARMY]` target is in our own half** (x < 2500): intercepts at our
  extractors and the start, defend posts at (912,2304), (2000,3296), (1792,5520), and `retreat (1377,3694)` from 18:05.
  `attack` lines: 0 after 12:24. The owner's complaint holds: from 11:00 the army stayed home, 5-6k of it at 13-25 while
  BARb's towers grew from 3,075 to 19,075 and its tier 2 to 14,820.
- **Trades:** killed / lost 652 / 1,131 at 10:00, 2,603 / 3,136 at 15:00, 4,073 / 6,120 at 20:00, 7,733 / 18,039 at
  25:00, 10,289 / 31,130 at the end. 11:00-14:00 was the only even stretch (2,517 / 2,482 at 14:00); from 16:00 every
  minute lost more than it killed, and 21:00-28:00 lost 20,000.
- **Attack-move: none.** No `CMD_FIGHT`, `cmd 44`, `fight_to` or attack-move in the infolog (0 matches). The `fight`
  words are the commander's own `[ANV-SAFE] ... fight` state (46 lines) and `t_fight=` in `[ANV-POST]`/`[ANV-RESCUE]`.

## 4. Commander

- **No freeze, no panic, no walk into towers.** States: `leave` 353, `hold` 84, `fight` 46. It fought single raiders
  near it (2:55 a Grunt at (806,2454): `fight ... t_kill=1.4`, won), and left when outmatched.
- **It refused rescues it should have made** at 3:10-4:00 (`worth=0` on extractors 18-49 s away while the only enemy
  was one Grunt), which cost the south base.
- **`heard=` (unseen shooters placed by hit direction): 8 commander lines**, first at 20:17 (f=36525: `heard=
  [(2350,3465):850/85]`, it left to the start) and at 20:30 (`cover=[home:shot ...]`). Constructors logged it too (14:10
  `armck #8266 ... heard=[(3415,2855):380/24]`, 19:28 `armck #6972`). It acted on them (leave toward cover).
- **Death at 44:13**, alone since 30:00, running south from a Karganeth (`corkarg#28913: 1,001 dps @374`, `t_kill=inf`)
  at (854,5284).

## 5. Sight gaps

Truth (`[HARNESS]` team 1) against what Anarvā logged (`[ANV-ARMY] enemy=` with its unseen estimate, `static=` buildings
seen, `inc=` its income estimate), at the first `[ANV-ARMY]` line of each minute.

| min | their army known / true | their buildings seen / true | their income est / true |
|---|---|---|---|
| 4 | 282 / 551 (0.51x) | 0 / 2,060 | 27.2 / 15.8 |
| 8 | 934 / 1,202 (0.78x) | 560 / 5,301 | 43.3 / 26.0 |
| 10 | 569 / 1,969 (0.29x) | 560 / 7,524 | 61.7 / 41.0 |
| 12 | 3,642 / 2,641 (1.38x) | 560 / 10,739 | 73.1 / 51.9 |
| 14 | 2,414 / 2,567 (0.94x) | 560 / 14,166 | 84.6 / 63.4 |
| 16 | 4,014 / 3,204 (1.25x) | 560 / 20,501 | 98.4 / 75.4 |
| 18 | 3,270 / 6,966 (0.47x) | 560 / 24,501 | 109.9 / 103.0 |
| 20 | 7,582 / 11,309 (0.67x) | 610 / 37,651 | 119.0 / 119.0 |
| 22 | 10,014 / 13,739 (0.73x) | 800 / 43,316 | 125.9 / 142.0 |
| 24 | 13,124 / 15,693 (0.84x) | 1,185 / 46,146 | 132.8 / 142.0 |
| 26 | 19,773 / 19,036 (1.04x) | 1,365 / 52,376 | 139.7 / 148.9 |
| 28 | 20,373 / 21,318 (0.96x) | 5,165 / 55,896 | 158.1 / 174.1 |
| 30 | 19,624 / 26,478 (0.74x) | 5,165 / 67,336 | 167.2 / 194.8 |

Classed:

- **Their army under-read at 17-22 (0.47-0.73x)**: BARb's tier-2 army (4,360 at 17:00, 10,720 at 22:00) built at its
  base after its advanced lab at 14:00. *In a player's sight* had the base been scouted, and *inferable* from the clock
  and their income (an advanced lab by 14:00 is standard); we never saw the base (`[ANV-SCOUT] ... bases=0/1` in every
  line; the first scout went to the assumed start (6626,2828) at 3:43 and found nothing, the next saw only six LLTs and
  a radar at (6626,3698) at 8:15).
- **Their buildings: 1-9% seen all game** (the advanced lab at 14:00 and tier 3 at 33:00 never seen). *In sight, not
  looked at*; no radar until 7:52, no air scout.
- **Their income over-read at 4-18 (up to 1.7x), under-read from 22:00 (0.9x)**: our estimate counts spots and the
  clock, not upgrades. *Inferable*.
- **The raider at 3:10** was in sight of the extractors it killed (`[ANV-FOES] corak#16431@1527,2839` at 3:00): not a
  sight gap but a decision gap (the rescue valued the extractors at 0).
- Nothing found that is hidden from players too.

## 6. Bottom line (top failings)

1. **The opening plan was thrown away at 0:29** over a 50-energy difference from its forecast (`[ANV-PLAN] f=886 stale:
   economy`), and the new plan put the lab at 3:12 on the far north side: no unit until 3:42, metal store full at 3:00,
   one Grunt took the south base at 3:10-4:00. Below the players on both from 5:00. Lab 210 s vs the winners' 77 s.
2. **The rescue valued our extractors at 0** (`[ANV-RESCUE] armcom ... none: armmex ... worth=0`) while one Grunt shot
   them.
3. **The army stayed home from 11:00** (no `attack` after 12:24, every target in our half, `retreat` from 18:05) with
   5-6k army at 13-25, above the players' median, while BARb teched and towered.
4. **No tech:** the advanced lab ordered twice (17:50, 21:15), never finished; no moho; one Construction Turret.
5. **Their base never scouted** (`bases=0/1`), their tier 2 under-read at 17-22.

Good: labs not spammed (2 at most), no attack-move, no hang, 4 frames over 33 ms (gate21: 62), the commander didn't freeze
and used `heard=` to leave.
