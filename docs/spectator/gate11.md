# gate11: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 17:27, launched by `tools/swing.py runs/gate11` into `runs/gate11/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first game of bccca9f (the defs the game blocks, read once from
`unitdef_blocked_<def>`, are taken off every option list) and 63a8659 (their base: with no lab of theirs seen, an open
start comes before their buildings; a look rules a start out only when it saw no lab near it).

**Result: loss at 25:20** (`[HARNESS] decided f=45622`, `RESULT winners=1` at f=45815; swing.py: `LOSS at 25:20
(winners=1); below the players on both from 3:00`). Our commander was alive at the decision (`dead=false`, last contact
25:06-25:20 `leave=19`, 3,413 -> 757 hp, LOW) and dead at the final frame (`final f=45815 dead=true`). The harness decided
on the losses: killed 6,711 / lost 34,310 (gate10: 4,019 / 20,633), 20,508 of it after 23:00 (13,802 at 23:00 -> 34,310).

Army 13,546 at 23:00 (`army_m`, the game's peak), 5,076 at 24:00, 670 at the decision. 5.7 minutes longer than gate10.

BARb (the situation we faced): one Cortex lab, its advanced lab at 14:00-15:00 (`lab=1/1/0` first at 15:00), its
experimental gantry at 22:00-23:00 (`lab=1/1/1` at 23:00, `armyM=...` third column 4,200 at 24:00, 9,100 at the end); at the
decision army 15,580 (`armyM=1160/10220/4200`), static 76,637, metal income 246.7, energy income 4,168, 37 extractors + 17
advanced, 27 builders, 15 nanos, 3 fusions.

The record is on disk:
- demo `runs/gate11/g00/demos/2026-12-04_16-27-31-919_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate11/results.json`, `runs/gate11/check_game.txt`, `runs/gate11.swing.txt`.

Pace: 1-5 real s per game minute (check_game); no lag minute.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`). n is 3 up
to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8, ~12 at 25) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2`, frames ran to 45,815. No crash,
  `script_errors: 0`.
- **`[ANV-INIT] blocked by the game:` 101 defs, `armwin` and `corwin` among them** (with the sea defs: `armfmkr`, `armfrad`,
  `armtl`, `armfhlt`, `armasy` ...). `armwin` appears nowhere else in the infolog: no option, no order.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03-10. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=`. Bank: `m=` / `e=` in `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **3.1 / 8.9** | 50 / 70 | 0 / 0 | **1 / 3** | 1 | 306 | **0** | 0 / 0 |
| 2 | 7.7 / 8.9 | **77 / 120** | 108 / 155 | 3 / 3 | 2 | 253 | **0** | 0 / 0 |
| 3 | **8.9 / 13.5** | **104 / 150** | **162 / 341** | **3 / 5** | 3 | **0** | 79 | 0 / 50 |
| 4 | **8.9 / 15.8** | 114 / 150 | 324 / 547 | **3 / 7** | 4 | 309 | 870 | 146 / 50 |
| 5 | 14.6 / 22.7 | 138 / 220 | 432 / 772 | 6 / 10 | 5 | 44 | **0** | 146 / 50 |
| 6 | 15.8 / 34.1 | 178 / 290 | 814 / 942 | 7 / 15 | 5 | 122 | **0** | 266 / 50 |
| 7 | 19.2 / 38.7 | 178 / 350 | 1,147 / 1,822 | 9 / 16 | 5 | 198 | **1** | 506 / 99 |
| 8 | 20.4 / 41.0 | 198 / 430 | 1,542 / 2,843 | 11 / 17 | 5 | 339 | **1** | 506 / 261 |
| 9 | 60.7 / 47.9 | 318 / 510 | 2,739 / 2,637 | 12 / 22 | 5 | 794 | 1,629 | 626 / 261 |
| 10 | 29.5 / 54.8 | 359 / 580 | 3,104 / 3,001 | 12 / 24 | 8 | 290 | 1,382 | 746 / 554 |
| 11 | 41.0 / 54.8 | 382 / 580 | 4,552 / 4,242 | 18 / 25 | 7 | 38 | 273 | 746 / 672 |
| 12 | 36.4 / 54.8 | 440 / 580 | 5,516 / 3,881 | 15 / 25 | 8 | 396 | 118 | 796 / 1,088 |
| 13 | 36.4 / 54.8 | 508 / 590 | 6,328 / 3,121 | 20 / 25 | 11 | 566 | **0** | 1,036 / 1,143 |
| 14 | 46.8 / 54.8 | 528 / 660 | 7,833 / 3,586 | **25 / 25** | 11 | 1,065 | **0** | 1,156 / 1,503 |
| 15 | 53.1 / 54.8 | **606 / 580** | 10,227 / 3,586 | 22 / 25 | 8 | 1,181 | 2,067 | 1,396 / 2,295 |
| 16 | 52.6 / 54.8 | 679 / 580 | 11,518 / 4,480 | 21 / 25 | 7 | 1,493 | 2,398 | 1,396 / 3,605 |
| 17 | 45.0 / 54.8 | 698 / 590 | 11,128 / 4,440 | 17 / 25 | 7 | **2,347/2,350** | 2,466 | 3,841 / 5,908 |
| 18 | 29.2 / 54.8 | 740 / 580 | 9,044 / 3,735 | **10 / 25** | 15 | **1,993/2,000** | 2,608 | 4,351 / 8,134 |
| 19 | 30.8 / 54.8 | 733 / 580 | 8,786 / 3,735 | 10 / 25 | 24 | **1,981/2,000** | 2,842 | 5,551 / 9,452 |
| 20 | 40.1 / 54.8 | 787 / 580 | 10,170 / 3,735 | 15 / 25 | 28 | 2,142/2,250 | 3,147 | 5,551 / 9,552 |
| 21 | 41.5 / 54.8 | 720 / 580 | 11,057 / 3,735 | 16 / 25 | 20 | 2,037/2,300 | 2,722 | 5,786 / 11,518 |
| 22 | 46.2 / 54.8 | 717 / 580 | 12,742 / 3,735 | 18 / 25 | 20 | **2,335/2,400** | 2,681 | 5,786 / 12,179 |
| 23 | 42.7 / 54.8 | 784 / 580 | 13,546 / 3,735 | 16 / 25 | 17 | **2,298/2,300** | 2,743 | 5,786 / 13,802 |
| 24 | 55.8 / 54.8 | 730 / 580 | 5,076 / 3,735 | 9 / 25 | 12 | **1,839/1,850** | 2,481 | 6,711 / 24,057 |
| 25 | 28.4 / 54.8 | 696 / 580 | 6,265 / 3,735 | 9 / 25 | 10 | 793 | 2,301 | 6,711 / 25,448 |
| 25:20 | 31.1 | 629 | 670 | 9 | 9 | 571 | 2,235 | 6,711 / 34,310 (final) |

Notes on the table:
- check_game: energy STALL at 1, 2, 5, 6, 7, 8, 13, 14 (8 minutes; gate10 13: 1-5, 8-12, 14); metal STALL at 3; metal
  WASTE at 17; **energy WASTE: none**. The metal store sat within 1-2% of full at 17-19 and 22-24 (check_game flags 17
  only); builders went 7 -> 28 at 17-20 to spend it.
- Energy income under every winner on this map to 14:00 (198 vs 430 at 8:00; gate10 278), at or above the median from
  15:00 (606 vs 580) to the end, against winners whose games had ended (n=1 at 15-18, 0 from 19). check_game's wider
  yardstick has it under every minute (740 vs 2,037 +-1,163 at 18:00, 696 vs 4,542 +-2,517 at 25:00).
- Energy came from 23 Solars, 4 Advanced Solars (8:08, 14:04, 15:32, 22:24) and 7 Energy Converters (the first at 5:16 and
  8:51, both with the energy store at 0-1). No Wind Turbine was ordered (blocked, see 0). Solars by 8:00: 7 (0:12, 1:43,
  2:42, 4:02, 5:34, 5:45, 7:29).
- Extractors 3 from 1:44 to 4:21 (winners 3 -> 5 -> 7), 12 at 9-10 (winners 22-24), at the median once (25 at 14:00), then
  25 -> 10 at 14-18 and 9-18 to the end: 56 built, 9 standing at the decision.
- Builders 5 from 5:00 to 9:00 (winners 6 at 5:00; wider yardstick 6.5 -> 12.4 at 5-9), then 28 at 20:00 (38 Construction
  Bots and 18 Construction Vehicles built in the game, 33 of them at 15:59-23:22).
- Army above the median from 9:00 to the end except at 10 (n=3 to 10:00): the winners' games ended at 11-19, so from
  15:00 the median is the state they won with. check_game's wider yardstick: under at 1-8, 10, 18-25 (11,057 vs 15,070
  +-5,363 at 21:00). All tier 1: **no advanced lab all game**.
- Labs: Bot Lab 0:31, Vehicle Plant 4:50, Bot Lab 9:21, Vehicle Plant 10:01, Bot Lab 14:59. 5 labs from 15:00.
- Composition (`[ANV] built`, whole game): 49 Pawns, 29 Warriors, 21 Hammers, 19 Flashes, 16 Stumpies, 10 Janus, 8 Pincers,
  8 Fleas, 7 Rocketeers (`armrock`, 18:57-22:58), 4 Rovers (`armfav`), 1 Beamer, 4 Beavers; 38 Construction Bots, 18
  Construction Vehicles; 56 extractors, 23 Solars, 4 Advanced Solars, 7 Energy Converters, 9 LLTs, 8 radars.

### Opening (0:00-4:30): the lab first, then two minutes without an extractor

- **0:00**: the opening order at f=1 begins `energy@1384,3624 > energy > energy > lab@1488,3664 > mex@1256,3704`; builds:
  Solar 0:12, **Bot Lab 0:31**, extractors 0:39, 1:03, 1:44, 2:11, Construction Bot 1:05, first Pawn 1:23.
- **No extractor from 2:11 to 4:21**: the builders made an LLT (2:31), a Solar (2:42), a radar (3:26), a Solar (4:02); the
  commander walked to `mex@536,4536` (ordered f=3151, 1:45; at (608,4720) at f=5205) and the extractor lost at ~2:50 (lost
  50) left 3 standing at 3:00 and 4:00 (winners 5 and 7). Metal STALL at 3:00 (`m=0`), metal income 8.9 at 3-4 (winners
  13.5-15.8).
- Stale replans in the first three minutes: 3 (gate10: 3), all `economy`: `f=1921 ... m=305 e=2 where it foresaw (0, 1)
  m=0 e=1250 at 64 s` (the f=1 plan foresaw a full energy store, the store was empty), `f=3151 ... m=252 e=15 where it
  foresaw m=315 e=0`, `f=4891 ... m=22 e=12 where it foresaw m=33 e=0`.
- vs_winners on this map: `mex_before_lab 0 vs 3`, `energy_before_lab 1 vs 2`, `lab_s 31 vs 77 (gap 3.76)`,
  `first_armed_s 66 vs 96`.
- check_game, opening by 3:00 against the 3 winners on this map: `mex=4/5.7 fav=0/10.7 solar=3/4.7 pw=3/0.0 llt=1/1.7
  ck=2/0.0 cv=0/2.0 rad=0/1.0 lab=1/0.0 vp=0/1.0`.
- vs_winners top gaps: `lab_s 31 vs 77.5 (gap 3.76)`, `2:00 m_bank 253 vs 190 (3.71)`, `3:00 e_inc 104 vs 150 (2.30)`,
  `1:00 m_bank 306 vs 764 (2.27)`, `3:00/4:00/5:00 mex 3/3/6 vs 5/7/10 (2.00 each)`, `3:00 m_inc 8.9 vs 13.5 (2.00)`.
  check_game: `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 1 energy 50 vs 76.1
  (-1.9)`, `minute 2 constructors 2 vs 3.1 (-1.4)`, `minute 3 army 162 vs 356.6 (-1.4)`.

### Swing: below the players on both from 3:00

`Below the players on both from 3:00 (frame 5400): economy and army - metal income ours 8.90 vs the players 13.50`, two
minutes earlier than gate10 (5:00), as gate03-08. First under the median two minutes running: metal and energy income
1:00, army 2:00, extractors 3:00 (gate10: 9:00).

### 5:00-10:00: the army out early, the economy under every winner

- The army attacked from 5:00: `attack (6032,1712) n=7` (5:0x), `raid` over the middle at 6:00 (n=11-15, `ours=2321
  enemy=600-630`), `attack (6283,2622) n=15` at 7:00, then raids back west and `defend` at 7-8. Killed 506 by 7:00 (lost 99).
- Metal income 15.8-20.4 at 6-8 (winners 34.1-41.0), extractors 7-11 (winners 15-17), builders 5, energy 0-1 in the store
  at 5-8. 9:00: 60.7 metal income (a spike; 794 in the store), extractors 12.

### 10:00-17:00: tier-1 army 2-3x the winners', on defend; extractors up to 25, then lost

- `attack (6626,1232) n=31-46` (their base as guessed, see 5) alternated with `defend` at (2448,2816), (2864,2880),
  (3104,4800) every few seconds at 11-13 (11 mode changes at 11:00).
- From 13:00 the army stayed on `defend`: `[ANV-CHECK]` `attack=0 raid=0 defend=N` every minute 13-25 with `ratio=` 1.57
  (15:00) to 3.10 (22:00) against the army we knew of. check_game: `army idle while stronger` at 8, 10, 12-23.
- The army's own strength reading was even (`f=27007 defend kept (4272,5232) n=30 ours=13236 enemy=12976 ... budget=5053
  ... att=-111.7`): 10,227 metal of ours (Pawns, Warriors, Hammers, Flashes) read no stronger than 5,053 metal of theirs
  (`mix=corlevlrx4.2(dps=673 ...),corraidx9.5,corgatorx6.3,corwolvx3.2,corgarpx2.1`).
- Extractors 15 -> 25 at 12-14 (16 built at 12:07-14:27), then 25 -> 10 at 14-18 while the army stood at home
  (`f=27907 defend kept (1377,3694)`, `f=28807 retreat kept (1377,3694)`): lost 1,503 -> 8,134. Rescues refused as `dies`
  12-44 a minute at 14-18 (`f=27855 armcom ... armmex#23025 dies taken=95985/3709`).
- Their advanced lab came at 14:00-15:00 (truth), their tier-2 army 690 at 16:00 -> 4,030 at 20:00.

### 17:00-23:00: the metal store full, builders mass, the army at home

- The metal store at 98-100% at 17-19 and 22-23 with the army at 9-13.5k on `defend` (1377,3694), (5168,5888) at 18-19,
  (1168,224) at 21. The builders went 7 -> 28 (17-20) and rebuilt extractors to 18 at 22:00.
- Their experimental gantry at 22:00-23:00 (truth), Goliaths, Reapers and Banishers in our `mix` at 22:00
  (`corgolx1.1(dps=578 hp=7800 c=1650)`, `correapx2.1`, `corbanx1.1`).

### 23:00-25:20: their push into our base

- At 23:00 their army was at our base (`[ANV-FOES] f=41400`: `corgol#21714@2150,3303`, `corban#3155@2317,3287`,
  `correap#10437@2016,3463`, `corraid`s), 600-900 from our start. Our groups `retreat (1377,3694) n=10-13 here=5119-21326
  hit=813-3723` and `intercept` with n=1-2 at f=41677-42397.
- Lost 13,802 (23:00) -> 24,057 (24:00) -> 34,310 (25:20); army 13,546 -> 5,076 -> 670. Killed 5,786 -> 6,711.

## 2. Decisions

- **Blocked defs (bccca9f)**: `[ANV-INIT] blocked by the game:` 101 defs, `armwin`/`corwin` included. **0 `never held`
  orders of any def** (gate10: 5, all `armwin`), **0 `[ANV-DROP]` lines** (gate10: 4, all `armwin`). Three `[ANV-ORDER] ...
  resent` (all `armmex`, f=1952, 4931, 5609), all held after.
  - 9 `stale: its order was dropped` (no `[ANV-DROP]` line for them, they fell within 15 frames):
    `armadvsol@1392,3520` (f=16246, 16261), `armadvsol@1168,3888` (f=21002, 21016), `armmex@1144,1704` (f=19921, 19937),
    `armmakr@1320,3352/3336` (f=18481, 18496), `armllt@1440,3872` (f=10067). Each was replaced by a Solar or an LLT at
    the next site.
- **Sites**: `[ANV-PICK] nosite=` over 760 picks: `armgeo` 363, `armuwgeo` 27 (no vent near), `armsolar` 41, `armadvsol`
  23, `armrad` 5, `armmakr` 4, `armnanotc` 3, `armbeamer` 1. The sea defs are gone from the list (gate10: `armfmkr`,
  `armfrad`, `armtl` 271-272 each): they are blocked.
  - **A plan with a Solar at (0,0)**: `f=18466 u=8193 stale: its next site can't be built (energy:armsolar at 0,0)`, made
    at f=15976. A site of (0,0) in a plan is a missing site carried as a coordinate.
  - `its next site can't be built` 18 times in the game, 15 of them extractors at 18:00-24:50 (`armmex at 2104,4328` three
    builders at f=35836-35972; `armamex at 4232,5832` twice).
- **Enemy start**: see Sight gaps. `their_home` (`[ANV-RAID]`) was (6626,3262) to f=4500 (2:30), **(7496,5872) at
  f=4500-9900 (2:30-5:30), 5,222 off**, **(6626,1232) from f=9900 (5:30) to the end, 612 off** (gate10: 1,893 off from 7:00).
- **`[ANV-PLAN] stale`**: 166 in the game (gate10: 117): 73 `a building lost on its ground or nearest it`, 45 `economy`,
  12 `its next site can't be built`, 11 `a fighter of theirs reaches the next site`, 10 `done`, 9 `its order was dropped`,
  6 `a lab done it did not foresee`.
- **Scouting** (check_game): 15 sent, 10 looked, 0 wedged, 5 died; first 1:24 (`armpw#31346`).
- **Rescues**: `sent=4/1` at 5-6, then 0 to 22:00 (refused `worth<cost` at 9-11, `dies` 12-44 a minute at 13-22);
  73 and 101 sent at 23-24 as their army reached the base.

## 3. Querytardation: AI time per minute

- AI time per minute (check_game / `[ANV-TIME]`): 76-194 ms at 1-9, 335-662 at 10-14, **1,066-1,910 ms at 15-24**
  (builders 610-1,084 ms, army 292-502). gate10: 1,073-1,915 at 9-19: the same level, later in the game.
- At 19:00 (f=34200): `plans=317/40 plans.eval=293/1531 plans.sim=225/1531`, `options=409/56`, `site=68/278`,
  `army.attack=203/538 att.eval=123/16906`, `cv.hold=91/42318`, `lab.cv=148/714`, `lab.cvall=149/1890`. A plan search
  of 45 jobs costs ~95 ms on one frame (see 4); 73 of them in the game began on `a building lost on its ground`.

## 4. Frames over 33 ms: 17 (gate10: 7)

`[ANV-TIME]` per minute: 1:00 1 (68 ms at f=1, the opening plan), 4:00 2 (46), 12:00 1 (35), 13:00 1 (40), 16:00 2
(48, f=28007), 17:00 3 (49, f=29086), 18:00 2 (48), **19:00 4 (95 ms at f=32717)**, 24:00 1 (33). All parts were
builders. f=32717: `stale: a building lost on its ground or nearest it, 46 jobs left` -> `[ANV-ORDER] f=32717 u=22055
... n=45 order radar@1600,4000 > lab@2248,3864 > mex@2104,4328 > ...`, one 45-job plan search in one frame.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew" (`budget` and `static` in `[ANV-ARMY]`,
`enemyArmyKnown` in `[ANV-CHECK]`).

| min | enemy army known / true | their static seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 184 / 386 | 0 / 1,040 | 18.1 / 11.2 | 1 |
| 6 | 163 / 600 | 50 / 2,730 | 38.7 / 24.9 | 1 |
| 9 | 646 / 1,835 | 600 / 5,845 | 50.2 / 34.1 | 1 |
| 12 | 2,180 / 4,525 | 2,175 / 10,605 | 68.6 / 97.4 | 1 |
| 15 | 5,053 / 6,075 | 2,225 / 18,235 | 86.9 / 75.4 | 1/1 (T2 14:00-15:00) |
| 18 | 4,033 / 4,330 | 2,455 / 31,730 | 100.7 / 96.1 | 1/1 |
| 21 | 4,297 / 5,545 | 2,940 / 44,215 | 116.7 / 135.1 | 1/1 |
| 24 | 6,109 / 11,400 | 3,190 / 62,675 | 128.2 / 190.6 | 1/1/1 (experimental 22:00-23:00) |
| 25 | 6,095 / 14,700 | 3,190 / 72,039 | 142.0 / 260.3 | 1/1/1 |

- **Their start: closest guess of the gate series, but 3 minutes on the wrong corner first.**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262) v=6424`; the next candidates `(7496,5872)=6397
    (7641,72)=6390` almost equal. Truth (6899,684), 2,592 off.
  - Scout `armpw#31346` looked at (6626,2828), (6626,2538), (6626,2248) (f=4297-4597, `seen=-0`): the box centre ruled
    out, `their_home` moved at f=4500 to **(7496,5872), the empty south-east corner, 5,222 off**. The scout then went to
    (8076,72) (f=5587, `seen=-0`; 1,330 from their start, outside its 429 sight) and on to (8076,6018), the south-east
    corner (f=7477, nothing).
  - At f=9157 it saw a `cormex` at (6626,1522); at f=9900 `their_home` became **(6626,1232), 612 from the truth**, and
    stayed to the end (gate10 1,893, gate09 1,080). Every send logged `bases=0/1`; no lab of theirs was ever seen.
  - Class: **in a player's sight** (one look 1,330 closer to the north corner) and **inferable** (the first raiders came
    from the north-east; the start boxes' corners: the north one was never looked at before the south one).
- **Their army undercounted 0.27-0.54x at 3:00-12:00** (0.05x at 7:00, check_game ratio), 0.83-0.96x at 14-18, 0.41-0.54x at
  24-25 when the experimental-lab army came. Their income estimate 1.5x high at 6-9 (38.7 vs 24.9), 0.7x at 12 and at
  24-25 (128 vs 191, 142 vs 260). Class: **inferable** (their income, the clock).
- **Their static and their tech**: static seen 3,190 of 72,039 at the end; their advanced lab (14:00-15:00) and experimental
  gantry (22:00-23:00) never seen. Their tier-2 units were seen from ~20:00 (`corgol`, `correap`, `corban` in the 22:00
  `mix`), the experimental units not before the decision. Class: in a player's sight if scouted; **inferable** from their
  income (97-260) and the clock.
- **Strength, not metal, decided the army** (`ours=13236 enemy=12976` against `budget=5053` at f=27007): known and correct
  (their T1 mix: Levelers, Raiders, Garpikes measured against our light bots). Not a sight gap; see finding 2.

## 6. Bottom line

- **Loss at 25:20**, decided on losses (killed 6,711 / lost 34,310) with the commander alive at the decision (757 hp) and
  dead at the final frame; their tier-2 and experimental army (10,220 + 4,200 at the decision) broke the army at our base
  at 23-25 (13,546 -> 670).
- Against the 1v1 winners on this map: below on both from 3:00 (gate10 5:00); extractors under every winner at 3-9 (3 at
  2-4 against 5-7), at the median once (25 at 14:00), then 9-18; energy under every winner to 14:00, above the median from
  15:00 against winners whose games had ended (wider yardstick: under every minute).
- **What the two commits did:** no Wind Turbine ordered, no order never held, no `[ANV-DROP]` (gate10: 5 and 4, all Wind);
  energy STALL 8 minutes (gate10 13), no energy WASTE; `their_home` 612 off from 5:30 (gate10 1,893 from 7:00), but 5,222
  off at 2:30-5:30.
- **The three findings that matter most:**
  1. **The opening: two minutes without an extractor (2:11-4:21) after a lab at 0:31** (`mex_before_lab 0 vs 3`, `lab_s 31
     vs 77`): extractors 3 at 2-4 (winners 3/5/7), metal STALL at 3:00, metal income 8.9 vs 13.5-15.8 at 3-4, builders 5 at
     5-9 (winners 6+), energy income 198 vs 430 at 8:00 with the store empty at 5-8 and two Energy Converters built into
     that empty store (5:16, 8:51). Below the players on both from 3:00.
  2. **An army 2-3x the winners' that neither traded nor held ground** (check_game `army idle while stronger` 12-23,
     `attack=0` from 13:00): 10-13.5k metal of tier-1 bots read even with 5k of their T1 vehicles (`ours=13236
     enemy=12976`), sat on `defend` while extractors fell 25 -> 10 at 14-18 (rescues refused `dies`), and was broken at home
     by their tier 2 and experimental (lost 20,508 after 23:00, killed 6,711 all game). No advanced lab all 25 minutes
     while their tier 2 came at 14-15 and their experimental at 22-23.
  3. **Their base guessed in the wrong corner at 2:30-5:30** (`their_home=(7496,5872)`, 5,222 off, after the scout ruled out
     the box centre and skipped the north corner), and the extractors and the builders the metal store was waiting for
     at 17-24 (store 98-100% full, builders 7 -> 28); one plan with a Solar at (0,0) (f=18466); 17 frames over 33 ms
     (95 ms at f=32717: a 45-job plan search on a `building lost` stale).

## 7. check_game (`runs/gate11/check_game.txt`)

- `[FAIL] metal waste: minutes 17`; `[FAIL] metal stall: minutes 3`; `[ ok ] energy waste`; `[FAIL] energy stall: minutes
  1,2,5,6,7,8,13,14`.
- `[FAIL] army idle while stronger: minutes 8,10,12,13,14,15,16,17,18,19,20,21,22,23`; `[ ok ] army did not move`;
  `[FAIL] builders idle while wasting: minutes 17`; `[FAIL] factory idle: minutes 15,16`.
- `[FAIL] micro: more units idle with a target in reach than firing: minutes 18,23,24`; `more outranged hits than shots
  fired: 23`; `units standing still under fire: 16,17,18,21,23,24`. `[ ok ]` hit without replying; `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors, constructors and energy every minute; army at 1-8, 10, 18-25; factories at 3-4.
- Commander contacts: 15, from 2:56 to 25:20; 23:08-23:19 leave (3,716 -> 2,588), 25:06-25:20 fight/leave (3,413 -> 757,
  LOW, alive at the decision).
