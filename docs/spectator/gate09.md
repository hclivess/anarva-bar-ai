# gate09: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-04 16:33, launched by `tools/swing.py runs/gate09` into `runs/gate09/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the first game of 611c7b7 (their start read from every building of
theirs ever seen, dead ones too), with 0683aa4 (a finished building adds its storage to the economy forecast) and 9eb2377
(a site the engine gives kept as its own answer).

**Result: loss at 20:54** (`[HARNESS] decided f=37644`, `RESULT winners=1` at f=37836; swing.py: `LOSS at 20:54
(winners=1); below the players on both from 4:00`). It ended on our commander's death at (2281,4511), 900 south-east of
our start: its last `[ANV-SAFE]` line (f=37635) has it leaving with 1,465 hp under two Levelers
(`corlevlr#3428`, `corlevlr#21532`, `dps_in=385 t_die=3.8`), a Goliath (`corgol#16004`) on it from f=37560.

At the end: we had killed 935 metal and lost 19,119 (gate08: 3,408 / 15,069), 11,256 of it in the last two minutes
(lost 5,893 at 19:00 -> 19,119 at 20:54). Army 8,305 at 18:00 (`armyM` in `[HARNESS] tech`), 2,410 at the end.

BARb (the situation we faced): one Cortex lab all game, its advanced lab at 11:00-12:00 (`lab=1/1/0` first at f=21600),
no experimental; at the end army 17,940, static 57,381, metal income 176, energy income 3,178, 26 builders, 14 nanos.

The record is on disk:
- demo `runs/gate09/g00/demos/2026-12-04_15-33-42-081_Comet Catcher Remake 1.8_2026.09.03.sdfz`;
- `infolog.txt`, `tape_0.txt`, `runs/gate09/results.json`, `runs/gate09/g00/check_game.txt`, `runs/gate09.swing.txt`.

Pace: 1-4 real s per game minute (check_game); no lag minute.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`). n is 3 up
to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by
likeness, ~62 effective at minute 8) agrees on every row.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 ... start=2`, frames ran to 37,836. No crash, `script_errors: 0`.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03-08. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: unchanged.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=`. Bank: `m=` / `e=` in `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **3.1 / 8.9** | 50 / 70 | 0 / 0 | **1 / 3** | 1 | 309 | **0** | 0 / 0 |
| 2 | 8.9 / 8.9 | 77 / 120 | 108 / 155 | 3 / 3 | 2 | 260 | **0** | 0 / 0 |
| 3 | 8.9 / 13.5 | 117 / 150 | 270 / 341 | 3 / 5 | 2 | 77 | **0** | 0 / 54 |
| 4 | 13.5 / 15.8 | 117 / 150 | 486 / 547 | 5 / 7 | **2** | 232 | 206 | 0 / 54 |
| 5 | 15.8 / 22.7 | 144 / 220 | 648 / 772 | 6 / 10 | 3 | 528 | 1,405 | 120 / 75 |
| 6 | 18.9 / 34.1 | 191 / 290 | 615 / 942 | 7 / 15 | 4 | 751 | 1,229 | 120 / 204 |
| 7 | 26.1 / 38.7 | 191 / 350 | 907 / 1,822 | 10 / 16 | 4 | 1,507 | 1,217 | 290 / 258 |
| 8 | 36.8 / 41.0 | 198 / 430 | 1,091 / 2,843 | 15 / 17 | 5 | **1,871/1,875** | 1,250 | 410 / 258 |
| 9 | 36.4 / 47.9 | 212 / 510 | 1,199 / 2,637 | 15 / 22 | 7 | **full** | 626 | 410 / 526 |
| 10 | 36.4 / 54.8 | 246 / 580 | 1,707 / 3,001 | 15 / 24 | 9 | full | 106 | 530 / 576 |
| 11 | 35.3 / 54.8 | 239 / 580 | 1,989 / 4,242 | 15 / 25 | 8 | full | **0** | 650 / 1,243 |
| 12 | 34.1 / 54.8 | 239 / 580 | 2,920 / 3,881 | 14 / 25 | 8 | 1,840 | **0** | 650 / 1,310 |
| 13 | 29.5 / 54.8 | 259 / 590 | 3,602 / 3,121 | 15 / 25 | 9 | full | **0** | 650 / 1,418 |
| 14 | 29.5 / 54.8 | 306 / 660 | 4,056 / 3,586 | 14 / 25 | 9 | 1,963 | **0** | 885 / 2,209 |
| 15 | 60.3 / 54.8 | 346 / 580 | 5,156 / 3,586 | 12 / 25 | 9 | 1,856 | **0** | 885 / 2,389 |
| 16 | 18.1 / 54.8 | 332 / 580 | 6,336 / 4,480 | 13 / 25 | 7 | 1,317 | **0** | 885 / 2,769 |
| 17 | 31.8 / 54.8 | 343 / 590 | 7,276 / 4,440 | 16 / 25 | 8 | 1,539 | **0** | 885 / 2,769 |
| 18 | 41.0 / 54.8 | 370 / 580 | 8,305 / 3,735 | 17 / 25 | 9 | 1,812 | **0** | 935 / 3,471 |
| 19 | 29.0 / 54.8 | 363 / 580 | 7,925 / 3,735 | 15 / 25 | 8 | full | **0** | 935 / 5,893 |
| 20 | 6.6 / 54.8 | **58** / 580 | 7,125 / 3,735 | **7** / 25 | 5 | full | **0** | 935 / **11,256** |
| 20:54 | 6.6 | 37 | 2,410 | 6 | 2 | 1,699/1,700 | 0 | 935 / 19,119 (final) |

Notes on the table:
- check_game: energy STALL at 1-3 and **11-20**; metal WASTE at 9, 11, 13; energy WASTE at 5. **8:00-20:00: metal store
  full (1,812-2,211) while the energy store was empty from 11:00**: as in gate08, metal we could not spend because energy
  income stayed at 117-370 against the players' 150-660 (check_game's wider yardstick: 2,037 +-1,163 at 18:00).
- Energy income under every winner on this map every minute from 2:00 to the end (swing.py).
- Army above the players' median from 13:00 (3,602 vs 3,121) to 20:00, against winners whose games had ended ("as won")
  or n=1; check_game's wider yardstick has it under every minute (8,305 vs 9,957 +-4,378 at 18:00). All tier 1: no
  advanced lab all game.
- Labs: Bot Lab at 0:31 (f=937), second at 8:00 (t=480 s), third at 12:15 (t=735 s), a Hovercraft Plant at 15:31
  (t=931 s). Labs 4 at 16:00-19:00, all lost 20:00-20:54.
- Composition (`[ANV] built`, whole game): 49 Pawns, 25 Hammers, 18 Warriors, 8 Fleas, 2 Rocketeers, 2 hover tanks
  (`armanac`); 18 Construction Bots, 1 Construction Hovercraft; 24 extractors + 1 Twilight, 15 Solars, 2 Energy Converters,
  19 LLTs, 1 Beamer, 1 radar, 1 nano.

### Opening (0:00-3:00): the lab first now, but before any extractor

- **0:00**: `[ANV-ORDER] f=1 ... order energy@1384,3624 > energy@1384,3624 > energy@1384,3624 > lab@1488,3664 >
  mex@1256,3704(w=3) > ...` (the same first order as gate08).
- **The lab was not put off**: `[ANV-PLAN] f=406 u=23495 next as planned: lab:armlab@1488,3664`, where gate08 logged
  `stale: economy ... e=1050 where it foresaw ... e=1000` three times (f=406, 736, 1066), each a Solar more. **0683aa4 acted**:
  no stale replan before f=3076 (1:42). Builds: Solar 0:12, **Bot Lab 0:31** (gate08 0:53), extractors 0:39 and 1:05,
  Construction Bot 1:05, first Pawn 1:23, third extractor 1:41.
- **Stale replans in the first two minutes: 1.** `f=3076 stale: economy (0, 2) m=246 e=15 where it foresaw (0, 1) m=0
  e=1250 at 102 s` -> `other job armsolar@1288,3592 (planned armmex@1992,3288)`. The plan foresaw a full energy store at 102 s
  and the store was empty (energy STALL at 1, 2, 3: `e=0/1150`, `0/1250`, `0/1350` at the minute marks): **the forecast was
  wrong in the other direction this time** (an empty store foreseen full), so the stale was real, not querytardation. Then
  f=3736, 4321, 4366 (2:04-2:26): three more `economy (0, 0) ... where it foresaw (0, 2)` (energy at 12-31 where it foresaw
  0), each replacing a planned job (LLT, Dragon's Claw, extractor) with a Solar, LLT or Beamer.
- vs_winners on this map: `mex_before_lab 0 vs 3`, `energy_before_lab 1 vs 2`, `lab_s 31 vs 77 (gap 3.76)`. The winners
  put 3 extractors and 2 energy before their lab at ~77 s; we put the lab 46 s earlier with no extractor under it, and
  stalled energy for three minutes.
- check_game, opening by 3:00 against the 3 winners on this map: `fav=0/10.7 mex=3/5.7 solar=4/4.7 pw=6/0.0 llt=1/1.7
  cv=0/2.0 rad=0/1.0 ck=1/0.0 lab=1/0.0 vp=0/1.0`. The winners open a Vehicle Plant with Rovers and Construction Vehicles;
  we opened a Bot Lab and made Pawns.
- **The lab made one constructor first, then eleven Pawns**: `[ANV-FAC] f=945 execute armck` (0:31), then `armpw` from
  f=1980 to f=6960 (11 in a row), the second `armck` at **f=7305 (4:03)**, the third at f=9675 (5:22). Builders 2 at
  2:00-4:00 (winners 2-3-4), 3 at 5:00 (winners 6). Winners: 2-3 constructors, then fighters.
- vs_winners top gaps: `2:00 m_bank 260 vs 190 (gap 4.12)`, `lab_s 31 vs 77.5 (3.76)`, `5:00 m_bank 528 vs 217 (2.55)`,
  `1:00 m_bank 309 vs 764 (2.25)`, `5:00 mex 6 vs 10 (2.0)`, `4:00 builders 2 vs 4 (2.0)`, `3:00 mex 3 vs 5 (2.0)`.
  check_game: `where it started going wrong: minute 1 extractors 1 vs 2.8 (-3.1 spreads)`, `minute 1 energy 50 vs 76.1
  (-1.9)`, `minute 2 constructors 2 vs 3.1 (-1.4)`, `minute 6 army 615 vs 1088.5 (-1.3)`.

### Swing: below the players on both from 4:00

`Below the players on both from 4:00 (frame 7200): economy and army - metal income ours 13.50 vs the players 15.80`, one
minute later than gate03-08 (3:00). First under the median two minutes running: energy income 1:00, army 2:00, metal income
and extractors 3:00.

### 4:00-13:00: metal piles up, energy flat

- Extractors 5 -> 15 by 8:00 (winners 7 -> 17), then **flat at 14-15 from 8:00 to 19:00** (winners 22-25).
- The metal store was full from 8:00 (`m=1871/1875`) and stayed full to the end, while energy fell from 1,250 (8:00) to 0
  (11:00) and stayed there: energy income 198-306 at 8-14 against the players' 430-660.
- Builders grew to 9 by 10:00 (winners on the wider yardstick 14.3 +-4.8).
- The army defended at home (`defend (2000,3296)`, `(2112,4336)`, `(2448,2816)`) and made short raids east
  (`raid (5256,3112)`, `(4312,1832)`, `(4968,1704)` at f=9817-10927, 5:27-6:04).

### 13:00-18:00: the army east, still tier 1

- `f=13627 attack (5744,2336) n=17`, `f=18037 attack (5082,1788) n=28`, then `attack kept (5082,1788)` with **`here=10-55`**
  (something of theirs at the target, unlike gate08's `here=0`), n=28 -> 65 by f=31057 (17:15).
- f=30037-30757 (16:41-17:05): **attack/defend flipped 8 times in 24 s** between `attack (5082,1788) n=64` and
  `defend (2624,4608) n=40-55` as their raiders hit the south.
- BARb's advanced lab came at 11:00-12:00; its army went 4,095 (12:00) -> 7,890 (18:00) -> 17,940 (20:54) with 14,080 of it
  tier 2 at the end (`armyM=3860/14080/0`). We never built an advanced lab.

### 18:00-20:54: the base falls

- `f=32047 defend (1377,3694) n=40 ... here=350 hit=57` (17:48): their army at our start. Then 20-21 mode changes a minute
  at 18-20 (`defend`, `retreat`, `intercept` among (1377,3694), (1376,2736), (3136,4320), (1511,5257), n=1-36).
- Lost 3,471 (18:00) -> 5,893 (19:00) -> 11,256 (20:00) -> 19,119 (20:54). Extractors 17 -> 7, converters 2 -> 0, energy
  income 370 -> 58, labs 4 -> 3 -> 0.
- The commander, leaving south-west to (1760,5280), was caught at (2281,4511) by two Levelers and a Goliath at 20:54.

## 2. Decisions

- **Attack-move: none.** `fight_to` (`core-rs/src/game.rs:1351`) has no caller in `core-rs/src`; the tape (`tape_0.txt`)
  holds no fight order. Modes logged in `[ANV-ARMY]`: `defend` 804, `attack` 177, `intercept` 91, `raid` 56, `retreat` 18.
- **Target flips** (`[ANV-ARMY]` lines that are not `kept` and differ from the one before; changes / mode changes):

  | min (from) | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | changes | 1 | 5 | 6 | 6 | 9 | 6 | 6 | 13 | 11 | 11 | 25 | 16 | 6 | 9 | 7 | 30 | 44 | 25 |
  | mode changes | 0 | 1 | 1 | 1 | 4 | 4 | 0 | 7 | 1 | 10 | 14 | 6 | 0 | 7 | 5 | 20 | 20 | 21 |

- **Enemy start (611c7b7)**: see Sight gaps. `their_home` (`[ANV-RAID]`) was (6626,3262) to 2:30, (7496,5872) at 2:30
  (f=4500), **(7568,1536) from 3:00 (f=5400) to the end**. The army never went to an empty corner: its attack targets were
  (7568,1536) at f=8947-9697 (n=10-14, 4:58-5:23, broken off for raids), then (5744,2336), (5008,1776) and (5082,1788), all
  on their side with their units or buildings there (`here>0`).
- **`[ANV-PLAN] stale`**: 48 in the game: 20 `a building lost on its ground or nearest it`, 14 `economy`, 5 `done`, 5 `a
  fighter of theirs reaches the next site`, 3 `its next site can't be built`, 1 `a lab done it did not foresee`.
  - Querytardation still there: **economy stales at the metal store's edge**: `f=18166 stale: economy (0, 2) m=1973 e=10
    where it foresaw (1, 2) m=1975 e=0 at 0 s` and again at f=18211 (`at 1 s`, 45 frames later, the plan made at f=18166),
    f=20941 (`m=1925` vs `1975`), f=22084 (`m=1905` vs `1917`, `at 1 s`), f=27121 (`m=1786` vs `1790`, `at 0 s`): a store
    2-50 metal short of full where full was foreseen, each a new search. The plan did what it foresaw within a few metal.
- **Scouting** (`[ANV-SCOUT]`): 8 sent, 4 looked, 4 died; first 1:23 (`armpw#14667`).
- **Rescues**: `sent=0` every minute; refused for `worth<cost` and `dies` (63 `dies` at 19:00).

## 3. Querytardation: the builders' searches grew with the game

- AI time per minute (check_game): 76-133 ms at 1-5, 237-390 at 7-8, then **959-1,833 ms at 9-20** (builders 544-1,260 at
  9-15, army 641-1,017 at 16-18). The army had 9-65 units and the builders 4-9.
- `[ANV-SEARCH]`: 95-158 searches a minute at 8-14, two thirds of them `helping` (`m=9 total=156 armck#19887=34(help:10,
  helping:24)`); the commander `armcom#23495=59(help:4,helping:55)` at 18:00. gate08's 120-a-minute commander loop came back
  at a third of the rate, spread over every builder.

## 4. Frames over 33 ms: 7 (gate08: 11)

`[ANV-TIME]` per minute: 1:00 1 over (worst 65 ms at f=1, the opening plan: `plans=47/1,plans.eval=45/212`), 15:00 1 (42,
f=26257, `army.raiders=33/20`), 17:00 1 (56, f=30466, `site=43/57`), 19:00 1 (34, f=34126, plans), 20:00 3 (67 at f=34291,
`plans=55/1,plans.eval=54/179`). All other minutes 9-28 ms worst.

## 5. Sight gaps

Truth: `[HARNESS] stats` / `tech` for team 1. Known: check_game's "what we knew" (`budget` and `static` in `[ANV-ARMY]`,
`enemyArmyKnown` in `[ANV-CHECK]`).

| min | enemy army known / budget / true | their static seen / true | their income (we estimated / true metal) | their labs (true) |
|---|---|---|---|---|
| 3 | 0 / 593 / 240 | 50 / 1,090 | 20.4 / 11.2 | 1 |
| 6 | 240 / 285 / 1,090 | 330 / 3,680 | 38.7 / 29.5 | 1 |
| 9 | 715 / 803 / 2,515 | 710 / 6,940 | 57.1 / 31.8 | 1 |
| 12 | 2,745 / 2,949 / 4,095 | 820 / 9,363 | 75.4 / 60.1 | 1/1 (T2 11:00-12:00) |
| 15 | 4,080 / 4,318 / 6,240 | 820 / 23,175 | 89.2 / 107.6 | 1/1 |
| 18 | 4,450 / 4,663 / 7,890 | 1,343 / 41,395 | 103.0 / 135.1 | 1/1 |
| 20 | 6,650 / 6,921 / 14,840 | 1,343 / 46,821 | 116.7 / 176.4 (20:54) | 1/1 |

- **Their start was never found, but the guess stayed on the right side (611c7b7 acted).**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`; truth (6899,684), 2,590 off (as gate03-08).
  - The scout Pawn #14667 checked (6626,2828), (6626,2538), (6626,2248) (f=4297-4687, `seen=-0`), was sent to (8076,72) and
    died at (7305,1911) at f=5167 (2:52) with `seen=50` (one building of theirs). From f=5400 `their_home=7568,1536`: the open
    candidate nearest their buildings seen, **1,080 from their real start** (gate08's (7496,5872) was 5,200 off). It did not
    move again, though later scouts saw more: Pawn #22892 died at (6314,982), ~650 from their start, at f=11437 with
    `seen=650`; the candidate list's (7641,218), 760 from the truth, stayed unpicked.
  - Every send logged `bases=0/1`. Class: **in a player's sight** (one look at the north corner) and **inferable** (their
    raiders and their buildings all came from the north-east).
- **Their army undercounted 2-4x from 4:00 to 10:00** (known 120-715 against 360-2,785; ratio 0.25-0.39 in check_game), and
  0.40-0.47x at 19-20 when the tier-2 push came. Class: **inferable** (the income shown and the clock bound what they can
  have made; our own income estimate for them was close: 57 vs 32 at 9:00, 103 vs 135 at 18:00).
- **Their tier 2 (11:00-12:00) and their static** (9,363-57,381, seen 820-1,343): never scouted, no `[ANV]` line names it.
  Class: in a player's sight if scouted; **inferable** from their income (60-176) and the clock.

## 6. Bottom line

- **Loss at 20:54**, the commander killed by two Levelers and a Goliath at (2281,4511) while leaving the base that fell
  18:00-20:54 to their tier-2 army (14,080 of 17,940 tier 2). 13 minutes earlier than gate08.
- Against the 1v1 winners on this map: below on both from 4:00 (gate03-08: 3:00); energy under every winner every minute
  from 2:00; extractors under the median every minute but 2:00, flat at 14-15 from 8:00 to 19:00 against the players' 22-25.
- **What changed from gate08:** the lab came first (0:31, no Solar put in front of it by a stale), the army never stood in
  an empty corner (attack targets on their side with `here>0`), 7 frames over 33 ms (gate08: 11).
- **The three findings that matter most:**
  1. **Energy never grew, metal sat full 8:00-20:00** (1,812-2,211 with energy at 0 from 11:00; income 117-370 against the
     players' 150-660): the same failure as gate08, so the spending model still doesn't turn metal into energy (2 Energy
     Converters, 15 Solars, no wind or advanced energy all game).
  2. **The opening runs short of extractors and energy**: the lab at 0:31 before any extractor (winners: 3 extractors and 2
     energy first, lab at ~77 s), energy STALL 1-3, then 11 Pawns in a row before the second Construction Bot (4:03);
     extractors 1 vs 3 at 1:00, builders 2 vs 4 at 4:00.
  3. **No tier 2 against their tier 2** (theirs at 11:00-12:00, unscouted), and the army flipping 20 modes a minute at 18-20
     while the base fell. The builders' `helping` searches grew the AI's time to 1-1.8 s a game minute.

## 7. check_game (`runs/gate09/g00/check_game.txt`)

- `[FAIL] metal waste: minutes 9,11,13`; `[FAIL] energy waste: minutes 5`; `[ ok ] metal stall`;
  `[FAIL] energy stall: minutes 1,2,3,11,12,13,14,15,16,17,18,19,20`.
- `[FAIL] army idle while stronger: minutes 3,4,16,18`; `[ ok ] army did not move`; `[FAIL] factory idle: minutes 10,13,16`;
  `[ ok ] builders idle while wasting`.
- `[FAIL] micro: more units hit without replying than firing: minutes 6`; `more outranged hits than shots fired: 6`;
  `units standing still under fire: 11`. `[ ok ]` idle with a target in reach; `[ ok ]` lag.
- `[FAIL] behind the winners` on extractors, constructors, energy and army every minute; factories at 3-8, 11, 12, 20.
- Commander contacts: 3:54 fight, 8:06 hold, 20:19-20:54 fight/leave (3,417 -> 1,465, killed).
