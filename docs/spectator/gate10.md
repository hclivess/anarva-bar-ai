# gate10: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 17:01, launched by `tools/swing.py runs/gate10` into `runs/gate10/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first game of 4163e48 (when the four sides fail, a site is searched
on the map's grid ring by ring outward from the place asked).

**Result: loss at 19:38** (`[HARNESS] decided f=35342`, `RESULT winners=1` at f=35538; swing.py: `LOSS at 19:38
(winners=1); below the players on both from 5:00`). Our commander was still alive at the decision: its last `[ANV-SAFE]`
line (f=35340) has it leaving (3661,4359) with 837 hp under a Goliath (`corgol#26200`, `dps_in=155 t_die=5.4`); the
harness decided the game on the losses (`dead=false`, killed 4,019 / lost 20,633).

At the end: we had killed 4,019 metal and lost 20,633 (gate09: 935 / 19,119), 11,707 of it in the last three minutes
(lost 8,926 at 17:00 -> 20,633 at 19:38). Army 9,229 at 16:00 (`army_m`), 4,144 at the end.

BARb (the situation we faced): one Cortex lab all game, its advanced lab at 12:00-13:00 (`lab=1/1/0` first at 13:00), no
experimental; at the end army 7,591 (`armyM=2121/5470/0`), static 37,904, metal income 146, energy income 2,408, 29
extractors + 8 advanced, 23 builders, 7 nanos, 1 fusion.

The record is on disk:
- demo `runs/gate10/g00/demos/2026-12-04_16-02-04-522_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate10/results.json`, `runs/gate10/g00/check_game.txt`, `runs/gate10.swing.txt`.

Pace: 1-4 real s per game minute (check_game); no lag minute.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`). n is 3 up
to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") at 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 ... start=2`, frames ran to 35,538. No crash, `script_errors: 0`.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03-09. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=`. Bank: `m=` / `e=` in `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **3.1 / 8.9** | 50 / 70 | 0 / 0 | **1 / 3** | 1 | 307 | **0** | 0 / 0 |
| 2 | **4.3 / 8.9** | 97 / 120 | 162 / 155 | 3 / 3 | 2 | 37 | **0** | 0 / 0 |
| 3 | 13.5 / 13.5 | 104 / 150 | 162 / 341 | 5 / 5 | 3 | 5 | **0** | 0 / 54 |
| 4 | 11.2 / 15.8 | 131 / 150 | 270 / 547 | 7 / 7 | 4 | 79 | **0** | 0 / 108 |
| 5 | 15.8 / 22.7 | 171 / 220 | 434 / 772 | 10 / 10 | 4 | 299 | 2 | 0 / 291 |
| 6 | 27.2 / 34.1 | 231 / 290 | 1,078 / 942 | 11 / 15 | 4 | 616 | 1,256 | 120 / 341 |
| 7 | 41.0 / 38.7 | 238 / 350 | 1,420 / 1,822 | 18 / 16 | 5 | 1,513 | 1,311 | 290 / 545 |
| 8 | 42.2 / 41.0 | 278 / 430 | 2,232 / 2,843 | 19 / 17 | 5 | **2,093/2,250** | **1** | 290 / 599 |
| 9 | 33.0 / 47.9 | 299 / 510 | 2,401 / 2,637 | 15 / 22 | 8 | **2,014/2,050** | **0** | 436 / 980 |
| 10 | 33.0 / 54.8 | 307 / 580 | 3,352 / 3,001 | 14 / 24 | 9 | **full** | **1** | 556 / 1,188 |
| 11 | 36.4 / 54.8 | 330 / 580 | 3,970 / 4,242 | 15 / 25 | 9 | 1,891 | **0** | 676 / 1,644 |
| 12 | 27.2 / 54.8 | 378 / 580 | 3,655 / 3,881 | 14 / 25 | 10 | 1,657 | **0** | 846 / 2,664 |
| 13 | 36.4 / 54.8 | 485 / 590 | 4,791 / 3,121 | 15 / 25 | 11 | 1,566 | 126 | 1,066 / 3,658 |
| 14 | 61.2 / 54.8 | 506 / 660 | 6,056 / 3,586 | 14 / 25 | 11 | 1,660 | **0** | 2,226 / 4,517 |
| 15 | 38.7 / 54.8 | **586 / 580** | 7,762 / 3,586 | 16 / 25 | 11 | 1,769 | 1,813 | 2,226 / 4,777 |
| 16 | 46.6 / 54.8 | **593 / 580** | 9,229 / 4,480 | 18 / 25 | 12 | 1,709 | 2,846/2,950 | 2,496 / 6,159 |
| 17 | 38.7 / 54.8 | 571 / 590 | 8,453 / 4,440 | 15 / 25 | 9 | **full** | 2,735/2,800 | 3,626 / 8,926 |
| 18 | 37.6 / 54.8 | 548 / 580 | 8,180 / 3,735 | 15 / 25 | 6 | **full** | 2,569/2,650 | 3,759 / 11,226 |
| 19 | 38.7 / 54.8 | 556 / 580 | 6,161 / 3,735 | 16 / 25 | 7 | **full** | 2,598/2,700 | 4,019 / 14,322 |
| 19:38 | 44.5 | 549 | 4,144 | 15 | 6 | 2,148/2,150 | 1,590 | 4,019 / 20,633 (final) |

Notes on the table:
- check_game: energy STALL at 1-5, 8-12, 14; metal WASTE and energy WASTE at 17, 18 (both stores full). Energy STALL
  minutes 13 (gate09: 1-3 and 11-20); the store emptied at 8:00-14:00 with the metal store full from 8:00 to 10:00, as in
  gate09, but the energy income kept climbing (278 -> 506 at 8-14, gate09 198 -> 306) and caught the players' median at
  15-16 (586/593 vs 580). check_game's wider yardstick still has energy under the winners every minute (548 vs 2,037 +-1,163
  at 18:00).
- Energy came from 16 Solars, 2 Advanced Solars (12:17, 14:41) and 2 Energy Converters (15:46, 19:15): **no Wind Turbine
  was built** (see 2: every Wind order was refused).
- Extractors reached 19 at 8:00 (gate09 15; winners 17), above the median at 7-8 for the first time in the gate series,
  then fell to 14-16 and stayed there to the end (winners 22-25): 55 extractors were built in the game, 15 standing at the
  end, so ~40 were lost and rebuilt.
- Builders 4 at 4:00 (winners 4; gate09 2), peak 12 at 16:00, then 6-7 at 18-19 (check_game's wider yardstick: 31.8 +-14 at
  18:00).
- Army above the players' median from 13:00 (4,791 vs 3,121) to the end, against winners whose games had ended or n=1;
  check_game's wider yardstick has it under at 11-14 and 17-19 (8,126 vs 9,957 +-4,378 at 18:00). All tier 1: no advanced
  lab all game.
- Labs: Bot Lab at 0:31 (f=937), Vehicle Plant at 4:37 (t=277 s), second Bot Lab 7:19 (t=439 s), third 9:02 (t=542 s).
  Labs 4 from 10:00 to the end.
- Composition (`[ANV] built`, whole game): 68 Pawns, 48 Hammers, 11 Warriors, 11 Fleas, 2 Rocketeers, 12 Flashes, 17
  Stumpies, 1 Rover (`armfav`), 4 Beavers; 12 Construction Bots, 1 Construction Vehicle; 55 extractors, 16 Solars, 2
  Advanced Solars, 2 Energy Converters, 19 LLTs, 3 radars.

### Opening (0:00-3:00): unchanged, the lab before any extractor

- **0:00**: the opening order at f=1 begins `mex@1256,3704` / `energy@1384,3624`; builds: Solar 0:12, **Bot Lab 0:31**,
  extractors 0:40 and 1:05, Construction Bot 1:06, first Pawn 1:22, radar 1:49.
- **Stale replans in the first two minutes: 3** (gate09: 1). `f=1997 stale: economy (0, 2) m=308 e=32 where it foresaw (0,
  1) m=0 e=1250 at 66 s`: the plan made at f=1 foresaw a full energy store at 66 s, the store was empty (energy STALL 1-5).
  Then f=2386 and f=2387 (both builders, 1 frame apart): `economy (0, 0) ... where it foresaw (0, 2) m=248/300 e=0`, each
  replacing a planned **Wind Turbine** (`armwin@1240,3624`, `armwin@1592,3768`) with a Solar.
- vs_winners on this map: `mex_before_lab 0 vs 3`, `energy_before_lab 1 vs 2`, `lab_s 31 vs 77 (gap 3.76)`,
  `first_armed_s 66.5 vs 96`.
- check_game, opening by 3:00 against the 3 winners on this map: `mex=5/5.7 fav=0/10.7 solar=3/4.7 pw=4/0.0 llt=1/1.7
  ck=2/0.0 cv=0/2.0 rad=1/1.0 lab=1/0.0 vp=0/1.0`.
- **The lab made constructors earlier than gate09**: `[ANV-FAC] f=960 execute armck`, then three Pawns, `armck` at
  **f=3330 (1:51)** and f=4380 (2:26) (gate09: the second at 4:03). Builders 3 at 3:00, 4 at 4:00 (winners 3 and 4).
- vs_winners top gaps: `2:00 m_bank 37 vs 190 (gap 9.00)`, `lab_s 31 vs 77.5 (3.76)`, `3:00 e_inc 104 vs 150 (2.30)`,
  `1:00 m_bank 307 vs 764 (2.26)`, `first_armed_s 66.5 vs 96.1 (1.16)`, `4:00 army 270 vs 547 (1.02)`, `5:00 builders 4 vs 6
  (1.00)`, `4:00 m_inc 11.2 vs 15.8 (1.00)`. check_game: `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1
  spreads)`, `minute 1 energy 50 vs 76.1 (-1.9)`, `minute 2 constructors 2 vs 3.1 (-1.4)`, `minute 3 army 162 vs 356.6
  (-1.4)`.

### Swing: below the players on both from 5:00

`Below the players on both from 5:00 (frame 9000): economy and army - metal income ours 15.80 vs the players 22.70`, one
minute later than gate09 (4:00) and two later than gate03-08 (3:00). First under the median two minutes running: metal and
energy income 1:00, army 3:00, extractors 9:00 (gate09: 3:00).

### 5:00-10:00: extractors at the players' level, then lost

- Extractors 10 -> 19 by 8:00 (winners 10 -> 17), metal income 41-42 at 7-8 (winners 38.7-41.0): above the median both
  minutes.
- Then 19 -> 15 -> 14 at 9-10 (lost 599 -> 1,188): their raiders took the far extractors (`stale: a building lost on its
  ground or nearest it` 47 times in the game) and the count stayed at 14-16 for the rest of the game.
- The metal store filled at 8:00 (`m=2093/2250`) and stayed near full to 11:00 while energy was at 0-1.
- The army: `raid` at 6-7 (`0/18/0` raid at 7:00 in check_game), `attack (6322,1323) n=8` at f=9667 (5:22), `attack
  (7568,1536) n=14` at f=11887 (6:36), then defend at home 8-9.

### 10:00-17:00: tier 1 army east, their tier 2 arrives

- `f=17767 attack (5711,1565) n=33` (9:52), kept with `here>0` through `n=53` at f=25957 (14:25): on their side, their units
  there.
- BARb's advanced lab came at 12:00-13:00; its tier-2 army went 690 (14:00) -> 3,340 (17:00) -> 5,470 (19:38). We never
  built an advanced lab.
- 16:00-17:00: army 9,229 -> 8,453 and lost 6,159 -> 8,926 while `attack (5711,1565) n=49-53` alternated with `retreat
  (1377,3694)` and `defend (1024,5568)`/`(1792,5520)` (f=30097-31717).

### 17:00-19:38: the army spent, both stores full

- Metal and energy full at 17-19 (WASTE both, check_game), builders 12 -> 6: the store filled because the builders died,
  not because energy caught up.
- 10 mode changes a minute at 17-19: `attack (5711,1565)`, `attack (3984,3360)`, `defend (2224,432)`, `(3520,5472)`,
  `(4272,5232)` (f=32347-33187), n=25-71.
- Lost 8,926 (17:00) -> 14,322 (19:00) -> 20,633 (19:38). The commander left south-east under a Goliath (837 hp at f=35340).

## 2. Decisions

- **Attack-move: none.** The tape (`tape_0.txt`) holds no fight order (its 9 `fight` matches are unit-def text in `K`
  lines). Modes logged in `[ANV-ARMY]`: `defend` 727, `attack` 221, `raid` 81, `intercept` 40, `retreat` 13.
- **Target flips** (`[ANV-ARMY]` lines that are not `kept` and differ from the one before; changes / mode changes):

  | min (from) | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | changes | 13 | 6 | 3 | 13 | 10 | 10 | 5 | 11 | 9 | 13 | 9 | 14 | 11 | 18 | 11 | 21 | 14 |
  | mode changes | 8 | 5 | 3 | 3 | 3 | 0 | 1 | 8 | 1 | 0 | 4 | 5 | 3 | 8 | 10 | 10 | 10 |

- **Sites (4163e48)**: `[ANV-PICK] nosite=` over 450 picks: `armfmkr` 272, `armfrad` 271, `armtl` 271, `armgeo` 213,
  `armfhlt` 35, `armuwgeo` 35, `armsolar` 25, `armadvsol` 17, **`armmakr` 1** (f=22951), **`armwin` 0** (gate09: armwin/armmakr
  in 296 of 354 picks, armsolar 228). The sea defs and the geothermals (no vent near) are the expected ones. The land misses
  left: `armsolar` from f=12166 to f=33871 (25, 16 of them at 12:00), `armadvsol` f=22531-28846 (17).
  - The Wind Turbine now gets a site (`energy:armwin` among the options 229 times; gate09: 20) but **was never built**:
    every order was refused by the engine. `f=5524 build armwin resent` -> `f=5571 at (1288,3816) never held` -> `f=5581
    [ANV-DROP] armwin at (1288,3816) after 105 frames ... can_build=true`; the same at (1512,3512) f=14145-15033 (two
    builders), (1192,3480) f=20040-20101 and (1352,3848) f=21016-21076. Four sites, five builders, 0 held. A site the
    search calls good that the engine won't take: why (the map's wind, the def's build options, the ground) is not in the
    logs: blind, see 5.
- **Enemy start**: see Sight gaps. `their_home` (`[ANV-RAID]`) was (6626,3262) to 2:30, (7496,5872) at f=4500, (7568,1536)
  from f=5400 (3:00), **(6832,2576) from f=12600 (7:00) to the end**.
- **`[ANV-PLAN] stale`**: 117 in the game (gate09: 48): 47 `a building lost on its ground or nearest it`, 41 `economy`, 10
  `done`, 9 `a fighter of theirs reaches the next site`, 4 `its next site can't be built`, 4 `a lab done it did not
  foresee`, 2 `its order was dropped`.
  - The `economy` stales of the opening are real (an empty energy store foreseen full or the reverse: f=1997, 3616, 5311,
    5821, 6556); none at the metal store's edge in the first eight minutes.
- **Scouting** (`[ANV-SCOUT]`, check_game): 11 sent, 6 looked, 1 wedged, 4 died; first 1:23 (`armpw#1951`).
- **Rescues**: `sent=0` every minute; refused for `worth<cost` (65 at 8:00) and `dies` (41 at 13:00).

## 3. Querytardation: the site searches grew

- AI time per minute (check_game): 93-180 ms at 1-6, 254-477 at 7-8, then **1,073-1,915 ms at 9-19** (builders 701-1,182
  at 9, 10, 13, 14, 16, 17; army 543-923 at 11, 12, 15, 18, 19). gate09: 959-1,833 at 9-20.
- `site=` (ms/calls per minute, `[ANV-TIME] jobs`): 12/28 at 1:00, 31/154 at 8:00, **127/436 at 10:00, 237/775 at 14:00,
  179/507 at 17:00** (gate09: 3-71 ms, 23-490 calls; 29/225 at 14:00). Per call 0.13 ms (gate09, 14:00) -> 0.31 ms; at
  14:00 `site@other=147/235` (0.63 ms a call) and `site@lab.site=61/308`. The ring walk costs ~2-5x the old search per
  minute, spread: no single frame over 29 ms from it (`site=29/14` in the 38 ms frame at f=16801). `site.keep` (the kept
  answers, 9eb2377) 2,769 calls at 14:00 for 1 ms.
- No `Map_isPossibleToBuildAt` blowup visible: no frame with `site` above 29 ms.

## 4. Frames over 33 ms: 7 (gate09: 7)

`[ANV-TIME]` per minute: 1:00 1 over (worst 64 ms at f=1, the opening plan: `plans=44/1,plans.eval=43/212`), 10:00 1 (38,
f=16801, `jobs=38/1,options=37/1,site=29/14`), 16:00 1 (36, f=27286, `jobs=30/1,site=18/22`), 17:00 4 (42, f=29401,
`plans=24/1,plans.eval=23/96`). All other minutes 9-28 ms worst.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew" (`budget` and `static` in `[ANV-ARMY]`,
`enemyArmyKnown` in `[ANV-CHECK]`).

| min | enemy army known / true | their static seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 151 / 240 | 50 / 1,140 | 20.4 / 11.2 | 1 |
| 6 | 420 / 970 | 370 / 3,010 | 38.7 / 22.7 | 1 |
| 9 | 1,597 / 2,996 | 1,000 / 6,615 | 54.8 / 36.4 | 1 |
| 12 | 3,172 / 4,176 | 2,740 / 11,473 | 73.1 / 53.2 | 1 |
| 15 | 4,303 / 4,296 | 2,740 / 18,869 | 77.7 / 75.4 | 1/1 (T2 12:00-13:00) |
| 18 | 3,598 / 5,581 | 4,620 / 32,344 | 93.8 / 95.5 | 1/1 |
| 19 | 5,608 / 6,341 | 4,620 / 35,304 | 105.3 / 107.6 | 1/1 |

- **Their start: the guess moved away from it at 7:00.**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`; truth (6899,684), 2,590 off (as gate03-09).
  - Scout `armpw#1951` checked (6626,2828), (6626,2538), (6626,2248) (f=4297-4627, `seen=-0`) and died at (7359,1857) on
    the way to (8076,72) at f=5137 (`seen=50`). From f=5400 `their_home=7568,1536`, 1,080 from their real start (as gate09).
  - Scout `armpw#31350` died at **(6251,842), ~650 from their start**, at f=7237 with `seen=370`; scout `armpw#5119` went to
    (8076,6018), the empty south-east corner (f=7567-9937). At f=12600 `their_home` moved to **(6832,2576), 1,893 from the
    truth**, farther than the guess it replaced, and stayed there to the end. Every send logged `bases=0/1`.
  - Class: **in a player's sight** (one look at the north corner; our scout died 650 from it) and **inferable** (their
    raiders, buildings and the scouts' deaths all in the north-east).
- **Their army undercounted 0.43-0.71x at 5:00-10:00** (check_game ratio; 0.53 at 9:00), close at 13-16 (0.89-1.00), 0.64x
  at 18:00 when the tier-2 push came. Class: **inferable** (our income estimate for them was close from 15:00: 77.7 vs 75.4,
  93.8 vs 95.5; 1.5x high at 6-9).
- **Their tier 2 (12:00-13:00) and their static** (11,473-37,904, seen 2,740-4,620): never scouted, no `[ANV]` line names
  it. Class: in a player's sight if scouted; **inferable** from their income and the clock.
- **The Wind Turbine refused by the engine at four sites the search called good** (f=5581, 15033, 20101, 21076;
  `can_build=true`): the reason the engine refuses is not exposed to the script. A player sees at once that the build is
  refused and why (the placement ghost turns red). Class: **in a player's sight**; candidate for SCRIPT_SIGHT.md
  (the engine's placement answer for the exact site and facing at order time).

## 6. Bottom line

- **Loss at 19:38**, decided on losses (killed 4,019 / lost 20,633) with the commander alive under a Goliath; the army
  (9,229 at 16:00) was spent at 16-19 against their tier 2 (5,470 of 7,591 at the end). 1:16 earlier than gate09.
- Against the 1v1 winners on this map: below on both from 5:00 (gate09 4:00); extractors at or above the median at 2-5 and
  7-8 (19 vs 17 at 8:00, a first), then 14-16 to the end against 22-25; energy under every winner to 14:00, at the median at
  15-16 (586/593 vs 580).
- **What changed from gate09:** wind and converters get sites (`nosite` armwin 0, armmakr 1, armsolar 25 against 296/296/228),
  energy income 278-506 at 8-14 (gate09 198-306), constructors 4 at 4:00 (gate09 2), energy STALL 13 minutes against 16.
- **The three findings that matter most:**
  1. **Every Wind Turbine order was refused** (four sites, f=5524-21076, `never held` -> `[ANV-DROP] ... can_build=true`):
     the site search now finds a place the engine won't build on, so energy still came only from Solars. Expose the
     engine's placement answer for the site and facing ordered.
  2. **Extractors lost faster than rebuilt from 8:00** (19 -> 14-16; 55 built, 15 standing at the end; 47 `building lost`
     stales): the players hold 22-25.
  3. **The opening still puts the lab first** (0:31, no extractor; winners 3 extractors and 2 energy first, lab at ~77 s),
     energy STALL 1-5, `2:00 m_bank 37 vs 190 (gap 9.00)`; and no tier 2 against their tier 2 (12:00-13:00, unscouted).
     The site searches cost 2-5x gate09's per minute (237 ms at 14:00).

## 7. check_game (`runs/gate10/g00/check_game.txt`)

- `[FAIL] metal waste: minutes 17,18`; `[FAIL] energy waste: minutes 17,18`; `[ ok ] metal stall`;
  `[FAIL] energy stall: minutes 1,2,3,4,5,8,9,10,11,12,14`.
- `[FAIL] army idle while stronger: minutes 2,13,14,16,17,18`; `[ ok ] army did not move`; `[FAIL] builders idle while
  wasting: minutes 17`; `[FAIL] factory idle: minutes 18`.
- `[FAIL] micro: more units idle with a target in reach than firing: minutes 15`; `more outranged hits than shots fired:
  4,5,7`; `units standing still under fire: 11,13,17,18,19`. `[ ok ]` hit without replying; `[ ok ]` lag.
- `[FAIL] behind the winners` on constructors and energy every minute, extractors every minute but 7, army at 1, 3-7, 9,
  11-14, 17-19; factories at 3-4.
- Commander contacts: 3:26 hold, 4:38 hold, 16:29-16:37 fight/leave (3,708 -> 3,126), 18:43 leave, 19:16-19:38 leave
  (2,939 -> 799, LOW, alive at the decision).
