# gate13: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 19:38, launched by `tools/swing.py runs/gate13` into `runs/gate13/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first real game of 61f3f1c (the plan carried out is the plan
weighed: the lead job alone leaves the order, its energy copies stay).

**Result: loss at 26:18** (`[HARNESS] decided f=47352 dead=true team=0 units=1`, `RESULT winners=1` at f=47476; swing.py:
`LOSS at 26:18 (winners=1); below the players on both from 3:00`). Killed 1,151 / lost 10,164 (gate12: 6,518 / 27,060).
At the decision we had one unit (the commander, 253 hp, `26:05-26:18 leave=27 ... LOW`), no army, no static.

BARb (the situation we faced): one Cortex lab to 15:00, its advanced lab at 14-15 (`lab=1/1/0` at f=27000), an experimental
lab by 25:00 (`lab=1/1/1` at f=45000); at the decision army 29,815, static 72,580, metal income 272.8, energy 4,128.

The record is on disk:
- demo `runs/gate13/g00/demos/2026-12-04_18-38-38-378_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate13/results.json`, `runs/gate13/check_game.txt`, `runs/gate13/vs_winners.txt`,
  `runs/gate13.swing.txt`.

Pace: 1-3 real s per game minute (check_game); no lag minute. `script_errors: 0`.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) is quoted where it differs.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2`; `[ANV-INIT] blocked by the game:` the same list
  as gate12. Load to frame 0 in ~23 real s.
- Placed at (1377,3697) (`[ANV-START] placed (1377,3697) sent (1378,3698)`), the same spot as gate03-12. BARb at (6899,684)
  (`[HARNESS] start team=1 x=6899 z=684`).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Bank, killed / lost, static: `[HARNESS] stats` team 0. Builders: check_game.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **2.0 / 8.9** | 130 / 70 | 0 / 0 | **0 / 3** | 1 | 219 | 1,240/1,250 | 0 / 0 |
| 2 | **2.0 / 8.9** | 130 / 120 | **0 / 155** | **0 / 3** | 1 | **0** | 1,250/1,250 | 0 / 0 |
| 3 | **2.0 / 13.5** | 110 / 150 | **0 / 341** | **0 / 5** | 1 | **0** | 1,347/1,350 | 0 / 0 |
| 4 | **3.0 / 15.8** | 130 / 150 | 162 / 547 | **0 / 7** | 1 | **0** | 1,306 | 0 / 0 |
| 5 | **3.0 / 22.7** | 130 / 220 | 162 / 772 | **0 / 10** | 1 | **0** | 1,306 | 0 / 54 |
| 6 | 3.0 / 34.1 | 130 / 290 | 162 / 942 | 0 / 15 | 1 | **0** | 1,308 | 0 / 108 |
| 7 | 3.0 / 38.7 | 137 / 350 | 162 / 1,822 | 0 / 16 | 2 | **0** | 1,361 | 0 / 108 |
| 8 | 3.0 / 41.0 | 137 / 430 | 216 / 2,843 | 0 / 17 | 2 | **0** | 1,361 | 0 / 108 |
| 9 | 11.7 / 47.9 | 144 / 510 | 291 / 2,637 | 2 / 22 | 3 | 99 | 319 | 0 / 108 |
| 10 | 17.0 / 54.8 | 138 / 580 | 345 / 3,001 | 4 / 24 | 5 | 354 | 1,188 | 120 / 129 |
| 11 | 9.9 / 54.8 | 171 / 580 | 528 / 4,242 | 3 / 25 | 4 | 647 | 1,104 | 120 / 339 |
| 12 | 13.5 / 54.8 | 178 / 580 | 744 / 3,881 | 5 / 25 | 5 | 648 | 682 | 146 / 339 |
| 13 | 20.4 / 54.8 | 258 / 590 | 831 / 3,121 | 8 / 25 | 5 | 814 | 865 | 266 / 489 |
| 14 | 25.8 / 54.8 | 278 / 660 | 1,267 / 3,586 | 10 / 25 | 5 | 347 | 1,417 | 386 / 593 |
| 15 | 10.0 / 54.8 | 51 / 580 | 1,109 / 3,586 | 6 / 25 | 4 | 582 | **0** | 621 / **4,134** |
| 16 | 59.2 / 54.8 | 51 / 580 | 783 / 4,480 | 2 / 25 | 4 | **1,100/1,100** | 1,147 | 621 / 5,580 |
| 17-21 | 4.3-7.3 | 37-57 | 783 -> 216 | 1-2 | 2 | 965-1,100 (full) | 259-1,048 | 621-911 / 5,900-6,517 |
| 22-26 | 4.3-8.9 | 30 | **0** | 1-3 | 1 | 1,037-1,150 (full) | 178-998 | 1,031-1,151 / 7,004-7,304 |
| 26:18 | 2.0 | 30 | 0 | 0 | 1 | 1,000 | 395 | 1,151 / 10,164 (decided) |

Notes on the table:
- **No extractor stood until 8:22** (`[ANV] built armmex t=502s`): metal income 2.0 (the commander's own) to 3:00, 3.0 to
  8:00 (a converter). Under every winner on this map at every minute 1-26 on extractors, builders and army.
- check_game: metal STALL at 2-8 (7 minutes); metal WASTE at 16, 19-21, 24-25 (the store full with nothing left to build
  with); energy WASTE at 1-3 (the store full on 5 Solars and no metal: `[ANV-CHECK] t=3m metal=STALL energy=WASTE 74.5/s`),
  16-17, 25; energy STALL 15.
- Builders: 1 (the commander) until the first Construction Bot at **6:29** (`built armck t=389s`); winners 2 at 2:00, 3 at
  3:00, 6 at 5:00.
- Labs: Bot Lab 2:21 (`built armlab t=141s`), Vehicle Plant 13:22, a second Bot Lab 14:05. A Hovercraft Platform frame
  (see the opening) never finished. No advanced lab.
- Composition (`[ANV] built`, whole game): 26 Pawns, 4 Fleas, 4 Flashes, 1 Beamer; 5 Construction Bots, 1 Construction
  Vehicle; 24 extractors, 8 Solars, 1 Advanced Solar, 6 Energy Converters, 6 LLTs, 3 radars.
- 14:00-15:00: their army (9,270 at 15:00, Cortex tier 1: `corraid`, `corwolv`, `corlevlr`, `cormist`, `corthud` in
  `[ANV-FOES] f=27000` at (1392-3044, 3570-4069), at our base) took our base: static 2,700 -> 710 -> 100, lost 593 -> 4,134.

### Opening (0:00-5:00): the plan carried out, 5 Solars then the lab, and no extractor

**The fix acted: the commander built exactly the weighed plan.**
- f=1: `[ANV-ORDER] f=1 u=209 n=81 ... order energy@1384,3624 > energy > energy > energy > energy > lab@1488,3664(v=1578
  b=17) > mex@1256,3704 > mex@1176,3336 > ...`, `energy@1384,3624 first: the others wait least after it`.
- `[ANV-PLAN] next as planned` at f=406, 721, 1036, 1351 (four more Solars), then f=1666 `next as planned:
  lab:armlab@1488,3664`. No replan in between.
- Solars stood at 0:12, 0:23, 0:33, 0:44, 0:54 (f=381, 696, 1011, 1326, 1641). The lab began at 0:55 and stood at **2:21**
  (f=4231). gate12: 1 Solar, lab at 0:31.

**But the plan itself is the bug: it foresaw a 2:22 lab on no extractor and took it.**
- 5 Solars took 775 metal of the 1,000 start bank (static 775 at 1:00; metal bank 219 at 1:00, 0 from 2:00). The lab then
  built on 2.0 metal income for 86 s.
- The plan's own forecast said so: `[ANV-PLAN] f=4261 u=209 stale: economy (0, 1) m=2 e=1350 where it foresaw (2, 0) m=0
  e=1250 at 142 s (inc 2.0/130 dem 4.9/82)`. The search knew the lab would land at 142 s with metal 0 and the energy store
  full, and valued that order first (`best=317309696`).
- The winners here: `mex_before_lab 3`, `energy_before_lab 2`, `lab_s 77` (70-82); ours 0, 5, 141 (vs_winners, gap 5.14 on
  `lab_s`). check_game by 3:00: `solar=5/4.7 mex=0/5.7 cv=0/2.0 vp=0/1.0 lab=1/0.0 fav=0/10.7`: our Solar count matches
  theirs, but they had 5.7 extractors and a Vehicle Plant making Rovers.

**After the lab: one extractor job, dropped for a raider, then a Hovercraft Platform for 5 minutes.**
- f=4261 (2:22): `replanned (economy): same job armmex@1256,3704` (120 from the start), `order mex@1256,3704(v=285864) >
  convert > mex@1176,3336 > mex@584,4088 > radar`. The extractor was not finished: at f=5115 a `corgator` blip came, the
  commander was pulled to rescue a Solar (`[ANV-RESCUE] f=5205 armcom #209 ... save=armsolar@1384,3544`), and at f=5386
  `stale: a fighter of theirs reaches the next site in 5 s, before the job is done in 20 s` -> `other job armmakr@1288,3800`.
- **f=5776 (3:12): the commander's next job was a Hovercraft Platform**: `[ANV-ORDER] f=5776 u=209 n=2 order
  lab@1584,3648(v=446 b=402 w=5) > tower@1552,3824`; the pick `lab:armhp@1584,3648 v=446 t=406 ... mInc=2.0`. It stayed on
  it from 3:12 to 8:20 (`[ANV-WALK] f=7200 ... 209:armhp@199 age=47` ... `f=14400 ... age=287`) on 2-3 metal income, and
  it never finished. The plan ended at f=15001 (`stale: a building lost on its ground`), and only then did the commander
  build an extractor (`armmex@1176,3336`, 8:22). A hover lab on a map with no water, ordered on 2.0 metal income: gate12 had
  the same lab at 13:59.
- The lab made 5 Pawns (3:03-5:13) before the first Construction Bot at 6:29: with metal 0 and one builder, the first lab
  output was not a builder.
- Stale replans in the first three minutes: **2** (gate12: 6): f=4261 `economy` (the forecast above) and f=5386 `a fighter of
  theirs reaches the next site`. **No `can't be built` replan in the first 3 minutes**; the game's only one is at f=15091
  (`its next site can't be built (mex:armmex at 1176,3336)`).

**Metal income and army at 1:00-5:00**, ours / the players' median / gate12 / the in-memory forecast for this fix:

| | 1:00 | 2:00 | 3:00 | 4:00 | 5:00 |
|---|---|---|---|---|---|
| metal income, gate13 | **2.0** | **2.0** | **2.0** | **3.0** | **3.0** |
| winners' median | 8.9 | 8.9 | 13.5 | 15.8 | 22.7 |
| gate12 | 3.1 | 6.6 | 11.2 | 11.2 | 13.5 |
| in memory (61f3f1c) | 4.5 | 11.2 | 13.5 | 18.1 | 27.2 |
| army, gate13 | 0 | 0 | 0 | 162 | 162 |
| winners' median | 0 | 155 | 341 | 547 | 772 |

**The in-memory game did not play this plan.** `runs/sim/solo12b/g00/infolog.txt` has the same f=1 order (5 Solars > lab
> extractors) but then: `f=271 stale: economy ... m=863 e=1010 where it foresaw m=841 e=1050`, `f=541 stale: economy`,
`f=811 stale: its next site can't be built (energy:armsolar at 0,0)` -> `armmakr`, then `mex@1256,3704` 0:42 and the lab
at 0:59. In memory the plan was replanned three times in 27 s and only 3 Solars were built; in the engine none of those
replans fired and all 5 were built. The model also differs from the engine on a Solar (8-9 s in memory, 10.5 s in the
engine: f=381, 696, 1011) and produced a Solar site at (0,0). So 4.5/11.2/13.5/18.1/27.2 was the result of a different
build, not of this plan. To fix in `play.rs`/`sim.rs` (the energy forecast that went stale only in memory, the (0,0) site,
the Solar time), then judge the plan search again in memory on gate13's tape.

### Swing: below the players on both from 3:00

`Below the players on both from 3:00 (frame 5400): economy and army - metal income ours 2.00 vs the players 13.50 (played
on)`, the same minute as gate11-12; under every winner on metal income, extractors and army from 1:00-2:00 already. First
under the median two minutes running: metal income and extractors 1:00, army 2:00, energy 3:00.

The decisions in the half minute before it (swing.py, 2:30-3:00): `[ANV-SIM] f=5100 m=0.0/1100 e=1350.0/1350 make=2.00/130.00`
(metal 0, energy full); the corgator blip at f=5115; the commander's rescue of a Solar (f=5205-5385); the extractor at
(1256,3704) dropped for a converter at f=5386; `[ANV-CHECK] t=3m metal=STALL energy=WASTE 74.5/s army=-0`.

### 5:00-14:00: one builder to 6:29, one short attack

- Extractors 0 to 8:22, 2-10 at 9-14; builders 1-5.
- **9:31 (f=17137): `attack (973,2340) n=5 ours=772 enemy=460`**, kept 2 s; **9:58 (f=17947): `attack (5683,826) n=7
  ours=1052 enemy=248`** towards their base (their start (6899,684), 1,224 off), kept to ~10:08. Killed 0 -> 120 at 10:00.
  The only attacks of the game (24 `attack` lines; 751 `defend`, 243 `intercept`, 73 `retreat`).
- check_game `army idle while stronger`: ok (our army was never the stronger).

### 14:00-15:00: their tier-1 army takes our base

- `[ANV-FOES] f=25200`: `corraid`, `cormh`, `corgarp`, `corwolv`, `corthud` at (2320-3327, 2988-3723); at f=27000
  `corlevlr` x3 at (1392-1445, 3583-3756), on our start. Lost 593 -> 4,134, static 2,700 -> 710. Rescues: `14m sent=0
  dies=105`. The commander left (`14:41-15:31 leave=...`, 3,700 hp kept).

### 15:00-26:18: a commander and a few builders, metal store full

- Army 1,109 -> 783 -> 0 by 22:00; metal store full at 16-26 (WASTE 16, 19-21, 24-25) with 1-2 builders; extractors 1-3.
- The commander lived to 26:05-26:18 (`leave=27`, 3,728 -> 253 hp) and died at the decision.

## 2. Decisions

- **The commander's plan is now kept as weighed** (61f3f1c acted: 4 `next as planned` Solars, then the lab). The plan search
  ranked the 5-Solar order first while its own forecast put the lab at 142 s with metal 0 (see the opening). The defect is
  the value, not the carrying-out: 775 metal of Solars before any extractor, energy store full 1-3.
- **A second lab (Hovercraft Platform) on 2.0 metal income at 3:12**, v=446, 5 minutes of the only builder, never finished.
  gate12 ordered a Vehicle Plant at 2:03 on 6.6 income: the same pattern, one minute later and on a third of the income.
- **The lab's first outputs were Pawns** (5 before the first Construction Bot at 6:29) with one builder and metal 0.
- **`[ANV-PLAN] stale`**: 34 in the game (gate12: 341): 19 `a building lost on its ground or nearest it`, 8 `a fighter of
  theirs reaches the next site`, 5 `economy`, 1 `a lab done it did not foresee`, 1 `its next site can't be built`. Fewer
  builders, fewer replans.
- **Army**: two attacks of 5-7 units at 9:31 and 9:58 (the second towards their base), else `defend`/`intercept`; killed
  1,151 all game against lost 10,164.
- **Enemy start**: `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262) v=6424` (2,592 off), `their_home`
  (6626,1958) at 4:30, **(6626,1232) at 6:00 (612 off)**, (6626,1958) again at 10:00. No empty-corner attack this game
  (gate12 attacked (7496,5872) at 5:31).
- **Scouting** (check_game): 8 sent, 5 looked, 0 wedged, 3 died; first 3:04 (`armpw#4714`).
- D-gun: 2 `[ANV-DGUN]`.

## 3. Querytardation: AI time per minute

- `[ANV-TIME]` total per minute: 25-74 ms at 1-7, 122-532 at 8-14, **1,008 at 15:00 (worst 44 ms at f=25861)**, 908 at 16,
  322-965 at 17-22, 47-471 at 23-26. Small army and few builders: not comparable with gate12 (1,000-1,822 at 17-26).

## 4. Frames over 33 ms: 2 (gate12: 20)

`[ANV-TIME]`: 1:00 one (36 ms at f=1, the f=1 plan search), 15:00 one (**44 ms at f=25861**: `[ANV-PLAN] f=25861 u=12339
replanned (economy): other job armhp@1360,3936`, the base falling). A count that follows the game's smallness, not a fix.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew" (`budget` in `[ANV-ARMY]`, buildings seen).

| min | enemy army known / true | their buildings seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 142 / 386 (0.37x) | 0 / 1,050 | 22.7 / 15.8 | 1 |
| 6 | 266 / 1,206 (0.22x) | 370 / 2,730 | 38.7 / 27.2 | 1 |
| 9 | 257 / 2,056 (0.12x) | 370 / 5,495 | 54.8 / 38.7 | 1 |
| 10 | 135 / 2,861 (0.05x) | 600 / 6,320 | 64.0 / - | 1 |
| 12 | 1,483 / 5,875 (0.25x) | 600 / 8,370 | 70.8 / 43.3 | 1 |
| 15 | 5,122 / 9,270 (0.55x) | 600 / 11,689 | 86.9 / 54.2 | 1/1 |
| 18 | 8,609 / 11,650 (0.74x) | 600 / 23,420 | 109.9 / - | 1/1 |
| 20 | 8,710 / 13,180 (0.66x) | 600 / 31,515 | 119.0 / 110.3 | 1/1 |

- **Their army undercounted 0.05-0.37x at 3-12** (135 known of 2,861 at 10:00), the minutes their raiders were in our
  base and their army grew to 5,875. A player with one look at their side would see it; class: **in a player's sight** (one
  scout, first sent at 3:04 this game) and **inferable** (their income and the clock: 27-43 metal a second for 6-12 min).
- **Their income over-read 1.4x at 3-12** (54.8 vs 38.7 at 9:00), close-ish later; class **inferable**.
- **Their start**: assumed (6626,3262), 2,592 off, to 4:30; (6626,1232) from 6:00, 612 off; back to (6626,1958) at 10:00.
  Class **in a player's sight** and **inferable** (the north corner of their start box).
- **Their buildings**: 600 of 31,515 seen at 20:00; their advanced lab (14-15) and experimental lab (by 25:00) never seen.
  Class in sight if scouted; inferable from income and the clock.
- **The raider at 2:50**: `[ANV-HEARD] f=5115 blip #23674 at (1556,3158) read as corgator by its speed 85`: correct (truth:
  `corgator#23674@1229,3246` in `[ANV-FOES] f=5400`). Not a gap.

## 6. Bottom line

- **Loss at 26:18**: no extractor until 8:22, one builder until 6:29, base taken at 14-15 by a tier-1 army 7x ours; killed
  1,151 / lost 10,164. The worst opening of the gate series.
- **What 61f3f1c did**: it acted as meant. The commander built the weighed order, 5 Solars then the lab, with no replan.
  That exposed the plan search's value. The plan foresaw the lab at 142 s with metal 0 and ranked it first. In memory the
  same plan was replanned three times and so never tested; the forecast 4.5/11.2/13.5/18.1/27.2 came from a different
  build. The engine gave 2.0/2.0/2.0/3.0/3.0.
- **The three gaps that matter most** (vs_winners on this map, check_game):
  1. **Extractors before the lab: 0 vs 3; the lab at 141 s vs 77 s** (`lab_s` gap 5.14; `3:00 mex 0 vs 5` gap 5.00; `5:00
     mex 0 vs 10` gap 5.00; `3:00 m_inc 2 vs 13.5` gap 5.00). 5 Solars took 775 of 1,000 start metal. The winners here build
     2 energy and 3 extractors before the lab, at 77 s.
  2. **Metal bank 0 from 2:00 to 8:00** (`2:00 m_bank 0 vs 190`, gap 11.18): every job starved, the lab 86 s, then the
     commander on a Hovercraft Platform (`lab:armhp v=446`) from 3:12 to 8:20 on 2-3 metal income, never finished.
  3. **Builders 1 vs 2-6 at 2:00-5:00** (`4:00 builders 1 vs 4`, gap 3.00): the lab's first five outputs were Pawns, the
     first Construction Bot came at 6:29.
- **The army**: never stronger, so check_game's `idle while stronger` is ok. Two short attacks (9:31 n=5, 9:58 n=7 towards
  their base, killed 120); otherwise `defend`/`intercept` at home (751/243 lines). It did not hold the base at 14-15. It
  neither committed nor traded: 1,151 killed all game.

## 7. check_game (`runs/gate13/check_game.txt`)

- `[FAIL] metal waste: minutes 16,19,20,21,24,25`; `[FAIL] metal stall: minutes 2,3,4,5,6,7,8`; `[FAIL] energy waste:
  minutes 1,2,3,16,17,25`; `[FAIL] energy stall: minutes 15`.
- `[ ok ] army idle while stronger`; `[ ok ] army did not move`; `[FAIL] builders idle while wasting: 16,19,20,21`; `[ ok ]
  factory idle`.
- Micro: `idle with a target in reach than firing: 14`; `outranged hits than shots fired: 17`; `standing still under fire:
  15`. `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors, constructors, factories, army every minute; energy 2-26.
- `where it started going wrong: minute 1 extractors 0 vs 2.8 (-4.9 spreads)`, `minute 1 factories 0 vs 0.9 (-3.7)`,
  `minute 2 constructors 1 vs 3.1 (-2.6)`, `minute 2 army 0 vs 110.8 (-1.4)`, `minute 3 energy 110 vs 182.1 (-1.7)`.
- `NEXT JOB: extractors at minute 1 - find in the replays why the winners have 3 by then, and why we have 0`.
- `win chance skipped: No module named 'numpy'` (run under `python -I`; a tool note).
