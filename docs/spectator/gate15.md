# gate15: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 22:55, launched by `tools/swing.py runs/gate15` into `runs/gate15/g00`, on 191bc54 (energy priced
only where it binds: `pE` with `m_cover`). Start rule: choose in game (`startpostype=2`). Played to its end.

**Result: loss at 27:03** (`[HARNESS] decided f=48711`, `RESULT winners=1`; swing.py: `LOSS at 27:03 (winners=1); below the
players on both from 6:00`). Killed 7,365 / lost 32,810 (gate14: 4,414 / 21,737). At the decision we had the commander
and 669 of army, no static.

BARb (the situation we faced): one Cortex lab all game, its advanced lab by 16:00 (`lab=1/1/0` at f=28800); towers from
3:00 (`defM=90`), 12,955 of them by 19:00; at the decision army 32,769, static 97,852, metal income 305.4.

The record is on disk: demo in `runs/gate15/g00/demos/`, `infolog.txt` (21,504 lines), `tape_0.txt` (27 MB),
`runs/gate15/results.json`, `runs/gate15.swing.txt`. check_game and vs_winners were run by the spectator (outputs quoted
below; `overview.py` was not run by the spectator).

Pace: 1-6 real s per game minute; no lag minute. Frame 0 at ~25 real s; the whole game took 1:50 real.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2`.
- Placed at (1377,3697) (`[ANV-START] ... best=(1378,3698) v=5704`), the same spot as gate03-14. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Bank, static, killed / lost: `[HARNESS] stats` team 0. Builders: check_game.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | static | killed / lost |
|---|---|---|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | 70 / 70 | 42 / 0 | **1 / 3** | 1 | 243 | **0** | 410 | 0 / 0 |
| 2 | 6.6 / 8.9 | 117 / 120 | 150 / 155 | **2 / 3** | 2 | 28 | 1,331 (full) | 780 | 0 / 0 |
| 3 | 13.5 / 13.5 | 124 / 150 | 216 / 341 | 5 / 5 | 3 | 43 | 350 | 1,131 | 43 / 42 |
| 4 | 15.8 / 15.8 | 131 / 150 | **237 / 547** | 6 / 7 | 4 | **0** | 1,023 | 1,486 | 86 / 42 |
| 5 | **16.2 / 22.7** | 151 / 220 | **382 / 772** | **6 / 10** | 4 | **0** | 1,215 | 1,641 | 172 / 265 |
| 6 | **18.1 / 34.1** | 188 / 290 | 490 / 942 | **7 / 15** | 6 | **0** | 94 | 1,882 | 172 / 286 |
| 7 | 19.2 / 38.7 | 228 / 350 | 951 / 1,822 | 7 / 16 | 6 | **0** | 1,578 | 2,642 | 172 / 286 |
| 8 | 25.8 / 41.0 | 261 / 430 | 1,654 / 2,843 | 10 / 17 | 5 | **0** | 1,604 | 3,002 | 172 / 458 |
| 9 | 27.2 / 47.9 | 281 / 510 | 2,767 / 2,637 | 13 / 22 | 5 | 53 | **0** | 3,287 | 226 / 512 |
| 10 | 41.0 / 54.8 | 381 / 580 | 3,971 / 3,001 | 17 / 24 | 5 | 14 | 270 | 3,967 | 269 / 859 |
| 11 | 43.3 / 54.8 | 421 / 580 | 5,501 / 4,242 | 18 / 25 | 5 | 348 | **0** | 4,764 | 269 / 871 |
| 12 | 47.9 / 54.8 | 434 / 580 | 7,071 / 3,881 | 20 / 25 | 4 | 959 | 738 | 5,069 | 312 / 1,002 |
| 13 | 47.3 / 54.8 | 518 / 590 | 8,127 / 3,121 | 18 / 25 | 4 | **2,025/2,350** | 1,995 | 5,189 | 312 / 1,366 |
| 14 | 45.6 / 54.8 | 612 / 660 | 7,429 / 3,586 | 19 / 25 | 10 | 2,033/2,500 | 1,744 | 5,859 | 312 / 2,404 |
| 15 | 56.7 / 54.8 | 641 / 580 | 8,595 / 3,586 | 23 / 25 | 9 | 2,233/2,800 | 2,450 | 5,994 | 1,412 / 3,835 |
| 16 | 51.1 / 54.8 | 662 / 580 | 8,729 / 4,480 | 21 / 25 | 9 | **2,707/2,800** | 2,432 | 6,449 | 1,455 / 5,855 |
| 17 | 52.5 / 54.8 | 655 / 590 | 11,189 / 4,440 | 22 / 25 | 8 | **2,844/2,850** | 1,525 | 6,849 | 1,595 / 6,125 |
| 18 | 44.6 / 54.8 | 678 / 580 | 13,373 / 3,735 | 18 / 25 | 7 | 2,172 | 2,481 | 6,044 | 1,724 / 7,550 |
| 19 | **11.7** / 54.8 | **152** | 13,187 | 14 / 25 | 13 | 1,946/2,200 | **0** | **2,135** | 2,124 / **13,877** |
| 20 | 7.2 | 100 | 13,187 | 11 | 8 | 1,562 | **0** | 2,160 | 2,254 / 15,478 |
| 21 | 43.3 | 93 | **7,110** | 8 | 10 | 1,793 (full) | 1 | 980 | 4,854 / 21,786 |
| 22 | 5.4 | 72 | 4,487 | 8 | 7 | 1,698 (full) | 1 | 740 | 5,814 / 25,662 |
| 23-26 | 2.0-6.6 | 37-58 | 4,595 -> 864 | 0-2 | 2-5 | full | 0-full | 440 -> 0 | 5,944-7,322 / 26,296-31,983 |
| 27:03 | 2.0 | 30 | 669 | 0 | 1 | 613 | 79 | 0 | 7,365 / 32,810 (decided) |

Notes on the table:
- **Metal, not energy, was short to 8:00** (the reverse of gate14): metal bank 0-53 at 4:00-9:00 with energy 1,000-1,600
  banked at 4, 5, 7, 8. check_game: `[FAIL] metal stall: minutes 4,5,6,7,8`; `[FAIL] energy stall: 1,9,11,19-23`;
  `metal waste 24-26`; `energy waste 2, 25`.
- **The lab came first and early: Bot Lab at 0:27** (`built armlab t=27s`), winners 70-82 s (`lab_s 27 vs 77`). The first
  extractor at 0:09, then the lab, then 2 Ticks (0:33, 0:39) and 2 Solars (0:38, 0:48) before the second extractor (1:10).
  vs_winners: `mex_before_lab 1 vs 3`, `energy_before_lab 0 vs 2`, `first_armed_s 28 vs 96`.
- **Extractors 1 at 1:00 and 2 at 2:00** (winners 3 and 3): check_game's first minute wrong is `minute 1 extractors 1 vs 2.8
  (-3.1 spreads)`, `NEXT JOB: extractors at minute 1`. Metal income 4.3 / 6.6 at 1-2, under every winner.
- **Army at the median at 1-2 (42, 150), then under every winner at 4-8** while the metal bank was empty. Above the
  median from 9:00, 2-3.6x the winners' median at 12-18 (13,373 vs 3,735 at 18:00).
- Builders: first Construction Bot at **1:13** (gate14: 4:10); 2 at 2:00, 3 at 3:00, 4 at 4:00 (winners 2, 3, 4): at the
  winners to 4:00, then 4-6 against 6-10.
- Labs: Bot Lab 0:27, Vehicle Plant 3:55, **Hovercraft Platform 5:37** (planned at 3:56: `next as planned: lab:armhp@1584,3664
  v=9499 t=180, 4 left` on metal income 13.5; a hover lab on a map with no water, the fourth game running), then **5 more
  Bot Labs** at 13:55, 14:58, 15:19, 17:50, 26:41. No advanced lab.
- Composition (`[ANV] built`, whole game): 84 Pawns, 22 Anacondas, 13 Blitzes, 11 Centurions, 9 Ticks, 7 Stouts,
  6 Janus, 3 Rovers; 23 Construction Bots, 4 Construction Vehicles, 4 Construction Hovercraft, 1 Beaver; 42 extractors
  (+2 Twilights), 22 Solars, 4 Advanced Solars, 5 Energy Converters, 15 Sentries (LLT), 2 radars.
- **The base fell at 18:00-19:00** (static 6,044 -> 2,135, lost 7,550 -> 13,877 in one minute) while the army (40 units,
  10,964) was at (2,072, 5,282), 1,650 south of the start. See §1, 13:00-21:00.

### Opening (0:00-5:00)

- The commander: extractor 0:09 (f=286), **Bot Lab ordered at f=301** (`next as planned: lab:armlab@1488,3664 v=18389 t=21,
  93 left`) and standing at f=832 (0:27). gate14's skip (the engine's late idle clearing the next planned job) did not
  recur: no `idle after 0 frames` on a planned lab in this game. Then Solar f=841, Solar f=1156, extractor f=1471 (done 1:10).
- The lab's first two outputs were Ticks (0:33, 0:39: `[ANV-FAC] f=840 execute armflea fighter v=41.932`), then the first
  Construction Bot at 1:13, Pawns from 1:31.
- Metal bank 243 at 1:00, 28 at 2:00 (winners 764, 190): the metal went to the lab and the Ticks before extractors.
  vs_winners' largest gaps: `2:00 m_bank 28 vs 190` (9.53), `lab_s 27 vs 77.5` (4.08), `first_armed_s 28 vs 96` (2.67),
  `1:00 m_bank 243 vs 764` (2.58), `5:00 mex 6 vs 10` (2.00).

**Watch (1): the second builder's jobs, 0:00-5:00.** The first Construction Bot (`armck#8705`, done 1:13):
- f=2221 (1:14) **radar** `armrad@1584,3584` (`nosite=armgeo`), done 1:45;
- f=3181 (1:46) **Twilight** (`armamex`, the cloaked extractor) at (2104,4328), 900 from the start, `v=61906 t=192`, done
  2:54 (f=5224); its plan `mex@2104,4328 > mex@2424,3736 > mex@1992,3288 ...`;
- f=5236 (2:54) `stale: a fighter of theirs reaches the next site in 13 s` -> **Solar** `armsolar@1496,3800` (planned
  `armamex@2424,3736`);
- f=7546 (4:11) **Solar** `armsolar@1272,3832`.
- So: 1 extractor (a Twilight) in its first 4 minutes, a radar, 2 Solars. **No Geothermal**: `armgeo` appears only as
  `nosite=armgeo` in every pick (the map offers no site in reach); it was never picked or built.
- The second Construction Bot (`armck#31154`, 2:21): extractor `armmex@2424,3736` (f=4261), Twilight (3128,4312) at
  f=5706, a converter `armmakr@1336,3736` (f=8074, picked at 4:29 with `pE=0.017`, metal 0, energy 984/1600), Solars.

**Watch (5): `pE` while the metal store is 0 and energy full.** Picks with metal under 2% of the store and energy over 90%:
`f=4201 u=2720 pM=17.23 pE=0.017 m=0/1250 e=1335/1350 mex:armmex@536,4536` and `f=4261 u=31154 pM=10.31 pE=0.017 ...
mex:armmex@2424,3736`. With energy 50-90% full and metal 0 (4:09-8:02) every pick had `pE` 0.017-2.18, `pM` 4.4-24.2,
and the jobs were extractors, Solars and a converter. 191bc54's `m_cover` acted: energy was not priced high while metal
bound (sim ord1 had `pE=2.14` with metal 0, energy full). One case reads the other way: **9:14-9:52 `pE=0.017`
with the energy store empty** (`f=17437 tower:armllt ... pE=0.017 m=0/2200 e=63/2300`; check_game energy stall at 9) since
metal was 0 too; the cover share made energy free while both stores were empty.

### Swing: below the players on both from 6:00

`Below the players on both from 6:00 (frame 10800): economy and army - metal income ours 18.10 vs the players 34.10 (played
on)` (gate14: 5:00). First under the median two minutes running: metal income and extractors 1:00, energy and army 2:00.
In the half minute before it the army (6-7) `defend kept (2432,3744)`; `[ANV-SIM] f=10500 m=0.0/1800 e=209.0/1900`;
`[ANV-CHECK] t=6m metal=STALL energy=ok banked=0/1800 army=490 enemyArmyKnown=215`; the scout `armfav` and a Tick died on
the way to (6626,1812).

### 7:00-13:00: the army finds their base, then flips between attack and defend

- First `attack` at 7:11 with 14 units (2,730) at (6116,1699), then (6747,654) and (6489,732), **420 from their real
  start** (6899,684): their base was found this game (gate14 never found it).
- From 8:30 the target was (6489,732) every time, but **the mode flipped between attack and defend 3-7 times a minute**
  (mode switches per minute: 8:5, 10:7, 11:5, 12:5, 14:7, 16:10, 19:9, 21:8), e.g. `f=19327 defend (2432,3744) n=13`,
  `f=19417 attack (6489,732) n=25`, `f=19477 defend n=14`, `f=19627 attack n=25` (10:44-10:54). The army count swings
  with it (n=13-25): part of the army goes, part stays. Querytardation in the decision itself: a choice that flips on
  each look without anything new.
- check_game: `[FAIL] army idle while stronger: 1,2,3,8,10,12,14-20`; ratio known 2.1-2.9 at 10-18. Killed only 312 by
  13:00, 1,724 by 18:00, while the army was 2-3.6x the winners' median.

### 13:00-21:00: the army goes south, the base falls, the army dies at their base

- 13:00-18:00: `defend` at (2624,4608), (3136,4320), (2472,5336) and many single-unit `intercept`s (n=1-6) in the south
  (2,000-3,500, 4,800-5,600). Their raid came there: killed 312 -> 1,412 at 14-15, lost 2,404 -> 3,835.
- 18:00-19:00: the main group (n=40, 10,964) `intercept kept (2072,5282)` (`f=33397 ... enemy=17377`) while **their army
  took our base**: static 6,044 -> 2,135, lost 7,550 -> 13,877, metal income 44.6 -> 11.7, energy 678 -> 152.
- 20:43: `f=37387 attack (6489,732) n=49 ours=13527 enemy=7877` into their base (towers 12,955 at 19:00, 44,647 static
  at 21:00): killed 2,254 -> 4,854, lost 15,478 -> 21,786; army 13,187 -> 7,110 -> 4,487 at 21-22.
  check_game micro at 21: `contact 783 fired 476 noReply 106 outranged 88 idleInRange 360`.
- 22:00-27:03: Extractors 8 -> 0, the commander alone from 25:00 (`26:46-27:03 hold=1 leave=29 hp 2647 -> 70 LOW`).

## 2. Decisions

- **The opening plan was carried out**: lab ordered at f=301, standing at 0:27 (gate14's dropped lab is fixed). But the plan
  put the lab and 2 Ticks before the second extractor: 1 extractor at 1:00 (winners 3), metal bank 28 at 2:00.
- **A Hovercraft Platform at 5:37** on metal income ~16 and a metal bank at 0, then 5 more Bot Labs at 13:55-26:41.
  `lab:armhp` was picked 64 times in the game, including `f=39361 u=2720 lab:armhp@1584,3664 v=-116485` after the base
  fell.
- **Watch (2): towers.** 15 Sentries (`armllt`), the first at **6:15** (t=375s), then 8:38, 9:39, 10:01, 10:25, 11:40,
  11:54, 12:05, 12:17, 12:28, 13:33, 14:05, 14:34, 17:20, 18:27. Placed at the base ring (1296,2656), (1488,3600),
  (2000,3200), (1904,3296), (2048,3264), (1168,3712), (1600,3792), (1584,3872), (1696,3760) and from 13:23 at the south
  extractors (2048,5440), (1792,5424), (2048,5392), (1696,5520), (1984,5312). One Guard picked (`tower:armguard`), none
  built. The first (6:15) was `armck#8705`'s (`[ANV-WALK] f=10800 ... 8705:armllt@50`); of the 59 logged tower picks, 58 were the commander's. Winners by 3:00: `llt=0/1.7`.
- **Watch (3): attack-move.** None. `fight_to` (core-rs/src/game.rs:1345) has no caller; no FIGHT order in the infolog;
  the army's orders are `attack/defend/intercept/retreat/raid` moves.
- **Watch (4): `[ANV-PLAN]`.** 165 `stale`, 154 `replanned` in the game (gate14: 59 stale). Per minute (stale/replanned):
  1:1/1, 2:1/1, 3:2/2, 5:2/2, 6:3/2, 7:1/1, 8:3/3, 9:1/1, 10:4/4, 11:8/8, 12:1/1, 13:3/2, 14:6/4, 15:8/7, 16:10/11,
  17:7/7, **18:15/15, 19:20/20, 20:13/13, 21:17/17, 22:19/18**, 23:9/5, 24:9/7, 25-26:1/1. Reasons: 80 `a building
  lost on its ground or nearest it` (the base falling, 18-24), 33 `economy`, 14 `its next site can't be built
  (energy:armsolar ...)`, 11 `a lab done it did not foresee`, 8 `a fighter of theirs reaches the next site`, 7 `next site
  can't be built (mex)`, 6 `its order was dropped`, 6 `done`. Also 32 `skips armmex: another builder took it`.
- **The same pick every 15 frames** (querytardation): the commander picked `tower:armllt@2048,5248` 11 times at f=32131-32716
  (17:50-18:10) and `tower:armllt@1696,5520` ~30 times at f=39376-41041 (21:52-22:48), each with a negative value
  (`v=-43957 ... worth=0`) and `room=0`/`room=1` flipping, alongside `[ANV-HELP] ... none refused`. A negative best job
  was taken and re-weighed each 15 frames with nothing changed but `room`.
- **Enemy start**: `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`; `their_home` (7496,5872) 1:30,
  (7641,72) 2:00, (7786,1378) 3:00, (7351,1232) 4:30, (6916,1378) 6:00 (694 off), (6626,1668) 8:00-20:30 (1,021 off),
  then **(1488,3664), our own lab site, at 20:30-25:30** (their army in our base read as their home), then (6626,1958).
- **Scouting** (check_game): 14 sent, 6 looked, 0 wedged, 8 died; first 0:34 (`armflea#6860`).

## 3. Querytardation: AI time per minute

- `[ANV-TIME]` total per minute: 81 at 1 (f=1 worst 29 ms; gate14 89 ms), 68-160 at 2-7, 201-531 at 8-13, 764-1,675 at
  14-18, **2,298 at 19** (builders 1,483 as the base fell), 1,152-1,803 at 20-22, 382-985 after.
- Decisions that repeat: the army's attack/defend flip (§1), the commander's same negative tower pick every 15 frames (§2).

## 4. Frames over 33 ms: 20 (gate14: 5)

- None at f=1 (29 ms). f=21661 (12:02) 38 ms; 2 at 15:00 (41 ms at f=26596); 1 at 16:00 (36 ms); **11 at 18:00-19:00
  (worst 55 ms at f=33136**, builders: `[ANV-PLAN] f=33136 u=375 replanned (a building lost on its ground or nearest it)`
  as the base fell); 4 at 19-20 (46 ms at f=35401); 1 at 20-21 (39 ms, f=36421, the 4 builders replanned onto
  `armvp@2368,5296`). All in the builders' part (`worst_parts=0/0/55/0/0`).

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew".

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 66 / 172 (0.38x) | 190 / 1,530 | 20.4 / 13.5 | 1 |
| 5 | 124 / 831 (0.15x) | 290 / 2,300 | 31.8 / 22.7 | 1 |
| 8 | 397 / 1,585 (0.25x) | 875 / 5,870 | 45.6 / 34.1 | 1 |
| 10 | 1,633 / 2,453 (0.67x) | 1,363 / 8,675 | 61.7 / 43.7 | 1 |
| 13 | 2,873 / 3,468 (0.83x) | 1,503 / 14,623 | 80.0 / 60.1 | 1 |
| 15 | 3,449 / 4,385 (0.79x) | 1,806 / 18,827 | 84.6 / 68.5 | 1 |
| 18 | 6,250 / 11,227 (0.56x) | 1,906 / 29,322 | 98.4 / 78.4 | 1/1 |
| 20 | 7,947 / 12,513 (0.64x) | 4,906 / 35,682 | 109.9 / 131.0 | 1/1 |

- **Their army undercounted 0.15-0.38x at 3-9** (124 known of 831 at 5:00, when our army was under every winner and their
  raiders came), 0.56-0.83x after. Class: **in a player's sight** (14 scouts sent, 8 died) and **inferable** (income
  and clock).
- **Their income over-read 30-50% at 3-15** (61.7 vs 43.7 at 10:00), under-read at 20 (109.9 vs 131.0). Class
  **inferable** (a player reads the extractors seen). The reverse of gate14 (under-read 2x at 10:00).
- **Their towers** (`defM` 90 at 3:00, 2,905 at 10:00, 12,955 at 19:00): our buildings-seen stays at 1,363-1,906 from
  10:00 to 18:00 against 8,675-29,322 true. The 20:43 attack walked into 13k of towers it had not counted. Class **in a
  player's sight** (the army reached (6489,732) at 8:30 and 13:11) and **inferable** (BARb's static grows with its income).
- **Their start**: `their_home` 694-1,021 off at 6:00-20:30, then our own lab site at 20:30-25:30. Class **in a player's
  sight** (our army stood at their base) and **inferable**: no player places the enemy's home in their own base.
- **Their advanced lab** (16:00) and tier-2 army (`armyM=7267/4360` at 19:00): not seen before it reached us. Class in
  sight if scouted.
- **The first raider**: `[ANV-HEARD] f=4560 blip #27147 ... read as corak by its speed 81`, then `corgator` (82) and `corah`
  (87) on the same blip; truth `corak#27147` (`[ANV-FOES] f=5400`). Same blind spot as gate14: a blip read from its
  speed alone flips with the speed.

## 6. Bottom line

- **Loss at 27:03.** The opening is now carried out (lab at 0:27, builders at the winners' count to 4:00), but it spends the
  metal on the lab and 2 Ticks first: extractors 1 / 2 at 1:00 / 2:00 (winners 3 / 3), metal stall 4-8, below the players
  on both from 6:00. The army caught up at 9:00 and was 2-3.6x the winners' median at 12-18, but flipped between attack and
  defend, was away in the south when their army took the base at 18-19, and died attacking their towers at 20:43-22.
- **191bc54 (`m_cover`)**: acted. With metal 0 and energy full, `pE=0.017` (2 picks), never the ~2 of sim ord1. But `pE`
  is also 0.017 with both stores empty (9:14-9:52, energy stall).
- **The gaps that matter most** (vs_winners on this map, check_game):
  1. **Extractors at 1-2 min (1-2 vs 3)**: the lab and 2 Ticks before the second extractor (`mex_before_lab 1 vs 3`,
     `energy_before_lab 0 vs 2`; `2:00 m_bank 28 vs 190`, gap 9.53). check_game: `NEXT JOB: extractors at minute 1`.
  2. **Metal stall 4-8 with extractors 6-10 vs 7-17**: second builder's first 4 minutes went to a radar, one Twilight and
     2 Solars; a Hovercraft Platform at 5:37 and a Vehicle Plant at 3:55 on ~15 metal income.
  3. **The army's mode flips (3-10 a minute) and its absence when the base fell (18-19)**; then an attack into 13k of
     towers not counted (buildings seen 1,906 of 29,322 at 18:00).

## 7. check_game (spectator's run; `python -I tools/check_game.py runs/gate15/g00`)

- `[FAIL] metal stall: 4-8`; `[FAIL] metal waste: 24-26`; `[FAIL] energy waste: 2, 25`; `[FAIL] energy stall: 1, 9, 11,
  19-23`.
- `[FAIL] army idle while stronger: 1,2,3,8,10,12,14-20`; `[FAIL] army did not move: 7`; `[FAIL] below top players' army:
  3-8, 20-27`; `[FAIL] builders idle while wasting: 24`; `[FAIL] factory idle: 15`.
- Micro: `[FAIL] idle in reach > firing: 20`; `[FAIL] outranged > fired: 5, 10`; `[FAIL] standing still under fire: 21,
  22`; `[ ok ] hit without replying`; `[ ok ] lag`.
- `[FAIL] behind the winners` on extractors, constructors and energy every minute; factories 3, 22-27; army 3-8, 20-27.
- `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 2 constructors 2 vs 3.1 (-1.4)`,
  `minute 3 energy 124 vs 182.1 (-1.3)`, `minute 4 army 237 vs 633.8 (-1.7)`.
- `win chance skipped: No module named 'numpy'` (run under `python -I`).
