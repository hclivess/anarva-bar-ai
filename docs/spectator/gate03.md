# gate03: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots), started
2026-12-04 10:13 by `tools/swing.py runs/gate03` into `runs/gate03/g00`. Start rule: choose in game. Played to its end (no
early stop). Comets is the gate02 retry with the new army targeting (no FIGHT orders), threat-weighed wreck reclaim, the
kept cover point and commander danger.

**Result: loss at 25:05** (`[HARNESS] RESULT winners=1`, f=45363; swing.py: `LOSS at 25:05 (winners=1); below the players
on both from 3:00`). The game ended on our commander's death (f=45135-45166, see §3d), with 87 units and army_m 7,718 still
standing (`[HARNESS] decided f=45166`).

At the end we had:
- killed 6,116 metal, lost 25,808 (`results.json`);
- tier 1 only all game (`[HARNESS] tech team=0 lab=3/0/0` at f=45166), 8 extractors, metal income 23.4.

BARb (the situation we faced): advanced lab by 12:00 (`tech f=21600 team=1 lab=1/1/0`), experimental lab by 22:00
(`f=39600 lab=1/1/1`); at the end army 20,975 (tiers 2,585/9,290/9,100), static 61,414, metal income 239.

The record is on disk:
- demo `runs/gate03/g00/demos/2026-12-04_09-14-00-536_Comet Catcher Remake 1.8_2026.09.03.sdfz` (506 KB);
- `infolog.txt` (8.5 MB) and `tape_0.txt` (29.5 MB);
- `runs/gate03/check_game.txt`, `runs/gate03/results.json`.

The yardstick: the 3 players who won 1v1 on this map (`runs/replays.db`; `python -I tools/vs_winners.py --map "Comet
Catcher Remake 1.8" --minutes 18 runs/gate03`). After a winner's game ended its last state stands in: n is 3 to 10:00, 2 at
11-14, 1 at 15-18, 0 (all "as won") from 19:00. Past 14:00 the comparison rests on one game or on final states.

## 1. Load and start

- `[ANV-INIT]` defs=594, spots=80, `start=2`. Ground pieces for 25 move types in 1053 ms; fields to 80 spots for 11
  builder move types in 522 ms. No load crash.
- `[ANV-START] best=(1378,3698) v=5704` from 476 candidates; placed at (1377,3697) (`[HARNESS] start team=0`).
- `[ANV-THEIRSTART]` assumed (6626,3262). BARb placed at (6899,684), **2,590 away**, as in gate02 (see Sight gaps).
- The game ran fast: 25:05 of game in about 2:10 wall time.

## 2. The game, minute by minute

Ours / the players' median (swing.py and vs_winners `--map`). Builders include the commander.

| min | metal inc | energy inc | army | extractors | builders | metal bank |
|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | 30 / 70 | 0 / 0 | **1 / 3** | 1 / 1 | 570 / 764 |
| 2 | 6.6 / 8.9 | 70 / 120 | 117 / 155 | 2 / 3 | **1 / 2** | **382 / 190** |
| 3 | 8.9 / 13.5 | 97 / 150 | 225 / 341 | 3 / 5 | 2 / 3 | 327 / 120 |
| 4 | 11.2 / 15.8 | 97 / 150 | 237 / 547 | 4 / 7 | 2 / 4 | 414 / 275 |
| 5 | 11.2 / 22.7 | 157 / 220 | 507 / 772 | **4 / 10** | 2 / 6 | 31 / 217 |
| 6 | **13.5 / 34.1** | 164 / 290 | 766 / 942 | **5 / 15** | **3 / 8** | 47 / 296 |
| 7 | 18.1 / 38.7 | 184 / 350 | 1372 / 1822 | 7 / 16 | 3 / 9 | 0 / 366 |
| 8 | 18.1 / 41.0 | 204 / 430 | 1750 / 2843 | 10 / 17 | 3 / 9 | 48 / 62 |
| 9 | 24.9 / 47.9 | 204 / 510 | 2020 / 2637 | 14 / 22 | 3 / 10 | 550 / 205 |
| 10 | 38.7 / 54.8 | **204 / 580** | 2302 / 3001 | 16 / 24 | 3 / 9 | 1473 / 223 |
| 11 | 33.0 / 47.9 | **211 / 560** | 2734 / 3190 | 16 / 21 | 4 / 13.5 | **2098 / 165** (full) |
| 12 | 38.7 / 51.3 | 285 / 640 | 3212 / 3130 | 16 / 22 | 6 / 14.5 | **2095 / 730** (full) |
| 13 | 34.1 / 55.5 | 353 / 705 | 3862 / 3016 | 14 / 21 | **10 / 15.5** | 1818 / 1122 |
| 14 | 34.1 / 49.0 | 393 / 820 | 5681 / 3243 | 15 / 21 | **10 / 19** | 1453 / 1264 |
| 15 | 29.5 / 18.1 | 374 / 550 | 5887 / 3431 | 12 / 8 | 13 / 16 | 1457 / 0 |
| 16 | 19.8 / 48.7 | 362 / 420 | 6243 / 4480 | 11 / 6 | 17 / 15 | 1376 / 799 |
| 18 | 43.3 / 13.5 | 516 / 530 | 7328 / 3735 | 18 / 5 | 19 / 10 | 2035 / 788 |
| 20 | 36.6 | 580 | 5771 | 15 | - | 1561 |
| 23 | 19.8 | 593 | 8410 | 6 | - | 0 (STALL) |
| 25 | 22.2 | 480 | 7826 | 8 | - | 0 (STALL) |

`check_game.py`: energy STALL at 6, 8, 9, 11 and 16; metal STALL at 7, 23 and 25; metal WASTE (store full) at 11-12.
Killed/lost by minute: 4: 139/287, 9: 1,612/1,930, 14: 2,168/3,179, 16: 2,698/6,382, 18: 4,520/7,869,
20: 5,810/14,866, 22: 6,272/18,711, 25: 7,746/26,600 (`[ANV-CHECK]`).

`vs_winners` ranks these as the largest gaps:
- metal bank at 2:00 (382 vs 190, 11.3 spreads) and at 11:00 (2,098 vs 165.5, 6.3);
- builders at 13:00 (10 vs 15.5, 5.5) and 14:00 (10 vs 19, 4.5); builders at 6:00 (3 vs 8, 5.0);
- extractors at 6:00 (5 vs 15, 5.0); energy income at 6:00 (164 vs 290, 4.2).

### Opening (0:00-3:00): the same opening as gate02

- **0:01: extractor, then the lab** (`[ANV-ORDER] f=43 order mex@1368,2728 > lab@1520,3680 > mex@1176,3336`,
  `mex@1368,2728 first`). Built: extractor 0:32, Bot Lab 0:55, extractor 1:28, Solar 1:43 and 1:58, extractor 2:33
  (`[ANV] built`).
  - The players open with 3 extractors and 2 energy buildings before the lab (`mex_before_lab` 3, `energy_before_lab` 2)
    and finish the lab at 77 s. Ours: 1 and 0, lab at 55 s.
- **Lab type was not a decision at the start.** The f=43 pick offered only `lab:armlab@1520,3680 v=1587`. The first
  `lab:armvp` was weighed at 2:50 (`[ANV-PICK] f=5099 lab:armvp@1920,3168 v=558`). The Vehicle Plant came at 19:10 and a
  Hovercraft Platform at 19:04. The winners here open a Vehicle Plant (by 3:00 `vp=1.0, cv=2.0, fav=10.7`: about 11
  Rovers and 2 vehicle constructors). Still a PRIORITY 1 gap (open since gate02).
- **The lab made fighters before a constructor.** Ticks at 1:02, 1:11, 1:33, Pawns from 1:57 (`[ANV-FAC] f=1680 execute
  armflea fighter`...). The first Construction Bot came at 2:44, the second at 5:25, the third at 10:16. Builders were 2-3
  from 3:00 to 10:00 (players 3 to 10).
- **The first constructor's first plan led with a light laser tower** (`[ANV-ORDER] f=4961 u=30477 order
  tower@1472,2816(v=1826) > mex@1256,3704 > radar...`).
- **3:22-3:36: the commander re-picked every 15 frames with every option negative** (`[ANV-PICK] f=6063 ... f=6478
  u=28351 pE=0.017`: `lab:armvp v=-927`, `energy:armsolar v=-663`, `convert v=-1340`, ... the same list 28 times). Energy
  store empty (pE=0.017). This is the gate02 late-game querytardation, here in the opening.

### Swing: below the players on both from 3:00

swing.py: `first under the players' median two minutes running: metal income 1:00, energy income 1:00, extractors 1:00,
army 2:00`; `below the players on both from 3:00`. Our decisions before it are the opening above: one extractor before
the lab, a Bot Lab instead of a weighed lab choice, three Ticks and a Pawn before the first Construction Bot (2:44), and that
constructor sent to a tower first. We never came back on the economy: metal income stayed under the players' median every
minute to 14:00, energy income under every winner to 18:00.

### Mid game (3:00-13:00)

- **Second Bot Lab at 4:13** (`built armlab t=253s`) with 4 extractors and metal income 11.2. Bot Labs 3, 4 and 5 came at
  10:47, 13:14 and 14:06. Five Bot Labs, all tier 1; no advanced lab ever (`lab=x/0/0`).
- **Small attacks at (7282,2208), 6:05-11:31** (`[ANV-ARMY] f=10950 attack (7282,2208) n=15 ours=2200 enemy=67`, then n=6-9
  at 7:44, 8:26, 9:34, n=19 at 10:56). The point is 1,560 from their real start (6899,684). Killed 309 → 2,029 and lost
  574 → 2,773 from 7:00 to 11:00.
- **Metal banked while energy stalled, 10:00-12:00**: bank 1,473, 2,098, 2,095 (store 2,100: WASTE) with energy 204-285
  against the players' 560-640, and builders 3-6 (players 9-14.5).
- **Composition**: 80 Hammers, 33 Pawns, 27 Warriors, 15 Ticks, 9 Anacondas, 8 Blitzes, 4 Stouts (`[ANV] built`). Better
  than gate02's 75 Pawns, but no tier 2.

### 13:35-16:00: the army in pieces

- At 13:23 `attack (7282,2208) n=31 ours=9495`, one second later `defend (1184,3344)`. From 13:45 to 15:48 the army line
  flipped between `intercept` and `defend` targets every 1-3 s with **n=1-3** (`13:45 intercept (1201,3573) n=1 ours=287
  enemy=10146`, `14:08 intercept (2320,4256) n=1`, `14:25 retreat n=1`...).
- Lost 3,179 (14:00) → 5,286 (15:00) → 6,382 (16:00); killed stayed 2,168 then 2,698. Extractors 16 → 11.
- `check_game` micro at 15:00: contact 144, idleInRange 40.

### 16:47-19:20: the big attack

- `16:50 attack (7282,2208) n=53 ours=12465 enemy=9565`, held to 18:48, then `attack`/`retreat` flips (18:48, 18:49, 18:56,
  18:57, 19:08, 19:09) and `attack (4576,2720)` at 19:04. Back to `defend` at 19:19.
- What it met: `[ANV-FOES] f=32400` (18:00) lists Brutes (corraid) x10, Reapers x2, a Leveler and Incisors massed at
  (3100-3400, 2400-2800). `[ANV-AIM]` targets in 18:00-19:59: 70 Brutes, 24 light laser towers (corllt), 18 Reapers, 15
  extractors, 8 Incisors, 7 corgol.
- Trade 17:00-20:00: killed 2,698 → 5,810 (+3,112), lost 6,792 → 14,866 (+8,074). Army value fell from 7,328 to 5,771.
- `check_game` micro 19:00: contact 232, fired 227, noReply 52, outranged 48, idleInRange 54.

### Late game (20:00-25:05): their tier 2 and 3 against our tier 1

- Defend at home from 19:19; the targets swapped between (2112,4336), (2480,5344), (2000,3296) every 1-4 s at 20:46-21:12
  with n=2-15.
- Extractors 15 → 6 at 23:00; metal STALL at 23 and 25. Lost 14,866 → 26,600 from 20:00 to 25:05, killed 5,810 → 7,746.
- 22:00 micro: contact 262 unit-seconds, **idleInRange 177**, fired 128. Two thirds of the contact time had an enemy in
  reach and no shot.
- Their T2/T3: Goliath (corgol) heard at f=33615 (18:40), Banishers (corban) and Garpikes (corgarp) in `[ANV-FOES]` from
  f=36000, a Karganeth (corkarg) at our base at 24:43 (`[ANV-RESCUE] f=44505 ... foes=corkarg#30028`).

## 3. The new behaviour: did it act?

### (a) No FIGHT / attack-move; the army moves and picks targets: **acted**

- `core-rs/src/game.rs` still defines `fight_to` (COMMAND_UNIT_FIGHT), but nothing in `core-rs/src` calls it. The army
  modes logged are `attack`, `defend`, `intercept`, `raid`, `retreat` only (1,435 `[ANV-ARMY]` lines). The tape does not
  record orders, so this rests on the code and the logs.
- **653 `[ANV-AIM]` lines**, from 3:15 to 25:00, e.g. `f=5850 u=23736 armpw #2836 corgator threat=94 rate=90.2 left=820
  worth=10.31 value=15.29 of=1 was=-` and retargets with `was=#...` (`f=12450 armpw #24024 corgator ... of=2
  was=#231`). Per minute they bunch on the fights: 94 at 14:00, 118 at 18:00, 101 at 21:00, 79-74 at 24-25.
- Targets picked: 391 Brutes, 82 Incisors, 50 Levelers, 32 light laser towers, 29 Reapers, 22 extractors, 19 Wolverines,
  14 Banishers, 7 corgol. Aimers: 470 Hammer lines, 74 Warrior, 35 Pawn, 35 Anaconda.
- Caveat: `[ANV-AIM]` covers only some of the contact time. In the big fights `idleInRange` was 54 (19:00), 36 (20:00),
  177 (22:00) and 49 (25:00) unit-seconds. Units in reach without a shot rose against gate02's 30-66. Whether those units
  had an `[ANV-AIM]` target in reach, or were left on a move order, the logs can't say: the deep capture (`game_view`)
  should check.

### (b) Wreck reclaim weighs enemy reach: **acted, towers not visible in the line**

- 43 `[ANV-RECLAIM]` lines with the new inputs (`foe=` time to enemy reach, `kept=` the metal kept against it, `deny=`,
  `t_them`/`t_ours`) and chains: `f=8832 u=28351 4 more queued, 87 s busy`, `f=17323 u=8372 11 more queued, 332 s busy`,
  `f=42131 u=13828 12 more queued, 440 s busy`.
- Reach cut the value once: `f=21916 u=1558 feature 124 ... kept=49/66 ... foe=inf`. Every other line has kept equal to
  its total.
- **Chains walked into the enemy half**: `f=17323 u=8372 feature 16751 at (6541,2601) walk=114 ... foe=inf deny=162
  t_them=14 t_ours=17`. 9:38 later this constructor fled an Incisor at (3000,2700) and died (hp 38 at f=18195). `foe=inf`
  means no known enemy reach on the path, while the spot was 14 s from theirs and 17 s from ours.
- Towers: no line names a tower as the reach; the `[ANV-RECLAIM]` line has no field showing which foes set `foe=`. Add
  one so the tower part can be checked.

### (c) A fleeing constructor keeps its cover point: **mostly acted**

Counted over all `[ANV-SAFE] leave` lines (a script over `infolog.txt`): for one unit, consecutive leaves 15 frames apart
against **the same foes**:
- 1,015 such pairs: **813 (80%) kept the same `to`**, 72 (7%) moved it by 16 or less, **130 (13%) chose a new one**
  (124 Construction Bots, 5 the commander, 1 Construction Hovercraft).
- Kept, example: `armck #8372` chased by Incisor #17437, `to (3003,2652)` at f=18135, 18150, 18165, 18180, 18195.
- Not kept, example: `armck #1558` chased by Incisor #231 alone, f=22665-22755: `to (3374,3412)`, `(3382,3431)`,
  `(3260,2782)`, `(3265,3795)`, `(3276,3774)`, `(3128,3048)`, `(3251,3090)`. The cover list's top two were near-equal
  (`(3382,3431):1502 (3249,2761):1520`) and the best one flipped between them as the unit moved. Meanwhile the unit went
  east (3567 → 3614) while every cover point lay west. The hold needs a margin: keep the point unless another is better by
  more than the scores' change from one step.
- 14 leave lines with `foes=0 []` and `to` = the unit's own position (`f=42570 armck #1558 leave at (6222,5498) to
  (6222,5498) ... dps_in=101`): danger from a dps with no listed foe.

### (d) Commander danger: **acted, but the commander died to it**

- There are **no `[ANV-COM]` lines** in this game (0). Commander danger shows in `[ANV-SAFE]` (67 leave, 9 fight lines for
  `armcom #28351`), `[ANV-RESCUE]` (308 lines) and `[ANV-DGUN]` (3).
- First danger 20:58 (`f=37770 armcom leave at (2290,3664) hp=3700 dps_in=862 t_die=4.3`). It walked home with the
  cover held, `to (1937,3713)` for 23 steps (f=37980-38310), and took no damage (hp 3,700 to f=38835).
- **The death, 24:40-25:05:**
  - f=44505-44775: `[ANV-RESCUE] armcom ... to (1616,3696) move ... save=armhp@1616,3696 worth=9397 raid=5914 ...
    taken=829/3702 foes=corkarg#30028`. It left to save the Hovercraft Platform from a Karganeth, costed at 829 of 3,702 hp.
  - f=44880: `leave ... hp=3678 dps_in=789 t_die=4.7 t_kill=57.7 foes=7 [correap#3694, corraid x6]`.
  - **f=44895-44940: `fight` with `t_die` 16.9 → 6.3 and `t_kill` 37.3 → 41.6**. It chose to fight with its time to die
    under its time to kill, and hp fell 3,585 → 3,031.
  - f=44955-44970: Banishers #11357/#16192 in reach, `dps_in=1940 t_die=0.6`, hp 2,125 → 1,122. D-gun at a Brute and a
    Reaper (`[ANV-DGUN] f=44910-44970`).
  - f=45000-45135: `fight`/`leave` swaps, `to` changing each step, hp 959 → 244. It was dead by f=45166.
  - Our army at the same time: `intercept (1384,3576) n=15` at f=45009, then n=4 and n=2 (f=45098, 45160). Only 15 units
    out of 87, about 200 from the commander.
- In this game, a player's commander dying ends the game (as it did). The rescue weighed hp `taken` against one
  Karganeth. It did not count the Brutes and Banishers that reached it, and the fight test went ahead with t_die < t_kill.

## 4. Perf

- No frame over 33 ms: worst 27 ms (f=33691 and f=41071), `over=0` every minute (`[ANV-TIME]`).
- AI time per game minute: 96-854 ms before 9:00, 1.0-1.7 s at 9-12, **3.9-5.6 s from 13:00**. Builders were most of it
  (`f=37800 builders=4820 ... jobs=4729/1616`). With 11-19 builders that is about 250-400 ms per builder a game minute.
  `perf_check --cost` on this tape will show it.

## 5. Sight gaps

Truth: `[HARNESS] stats` army_m/static_m for team 1. Known: `enemyArmyKnown` in `[ANV-CHECK]`. The `[ANV-ARMY]` `enemy=`
(with the unseen estimate) is in the Brain's own value, not metal: its `ours=` reads about 1.7x our army_m.

| min | enemy army known / true | `[ANV-ARMY]` enemy (unseen part) | their static true |
|---|---|---|---|
| 3 | 0 / 266 | 1,192 (1,192) | 1,170 |
| 6 | 0 / 700 | **72 (72)** | 2,910 |
| 9 | 575 / 2,220 | 1,324 (182) | 5,360 |
| 12 | 3,680 / 4,650 | 8,739 (1,402) | 7,104 |
| 15 | 5,550 / 6,910 | 16,751 (3,125) | 17,289 |
| 18 | 4,770 / 6,780 | 8,067 (666) | 25,029 |
| 21 | 7,185 / 8,305 | 12,982 (1,933) | 34,994 |
| 24 | 10,345 / 20,485 | 16,760 (2,115) | 53,524 |

- **Their start: assumed (6626,3262), truth (6899,684), 2,590 off, and their base was never seen.**
  - The first Tick searched (6626,2682), (6626,3262), (8076,6018), (6626,2102) and (6626,4858) from 1:03 to 2:51, then
    died at (7297,2547) on the way to (8076,72) at 3:11.
  - 21 scouts were sent one at a time to (8076,72) or (8076,218): 8 Ticks, 7 Hammers, 4 Warriors, a Pawn and a Blitz.
    16 died on the way (`[ANV-SCOUT] end ... dead`), and the logs show none reaching it. `bases=0/1` on every line to
    the last (f=41407).
  - `their_home` in `[ANV-RAID]` moved (6626,3262) → (7496,5872) → (7641,72) → (7616,2016) → (6888,2584) → (6888,5837)
    (f=41400, the opposite corner). Every attack went to (7282,2208), 1,560 from their start.
  - Class: **inferable by a player** (start boxes, spot layout, where their units come from). A player would also have
    seen the start in the pregame if BAR shows it in "choose in game" (not checked here). Sending 21 lone scouts down
    the same lane into the same deaths is not blindness: it is a decision, the e2e001-002 and gate02 lone-scout pattern.
- **6:00: the unseen estimate collapsed to 72** (truth 700) and the army attacked at 6:05 on `enemy=67`.
  - BARb had had a lab since before 2:00 and 21 units at 3:00.
  - Class: **inferable by a player** (their lab time, the clock, the units already met at 4:00: killed 139, lost 287).
    The estimate dropping instead of growing with their income is a model fault, not missing sight.
- **Their tier 2 and 3** (advanced lab by 12:00, experimental by 22:00; tier-2/3 army 6,680/2,500 at 22:00):
  - We met a corgol (heard) at 18:40, Banishers and Garpikes from 20:00, and a Karganeth at 24:43.
  - Class: **in a player's sight when met**. Nothing on our side changed tier (no advanced lab all game).
- **Static**: their static was 25,029 at 18:00 and 53,524 at 24:00, nearly all unseen (their base never scouted).
  - Class: **in a player's sight if scouted**.
- No new script blindness in the logs. Two fields are missing for checking: which foe sets `foe=` in `[ANV-RECLAIM]`, and
  the foe behind a `foes=0` `dps_in` in `[ANV-SAFE]`.

## 6. Bottom line

- **Loss at 25:05, on the commander's death**, with an army of 7,718 still standing. We were below the 1v1 winners on
  this map on economy and army from 3:00, and on economy (metal under the median to 14:00, energy under every winner
  to 18:00) for most of the game.
- **New behaviour:**
  - (a) acted: no FIGHT; 653 `[ANV-AIM]` picks. But idleInRange reached 177 of 262 unit-seconds at 22:00.
  - (b) acted: `foe=`/`kept=`/chains. But the reach cut value once only, and a 332 s chain walked a constructor into
    their half.
  - (c) mostly acted: 80% of same-foe steps kept the point, 13% flipped between near-equal points.
  - (d) acted, and lost the game: a rescue for the Hovercraft Platform weighed one Karganeth, then a `fight` with t_die
    < t_kill, then Banishers.
- **Top gaps against the winners, in the order they cost:**
  1. Builders and extractors: builders 2-3 from 3:00 to 10:00 (players 3-10), 10 at 13-14 (players 15.5-19). Extractors
     5 vs 15 at 6:00. Ticks and Pawns came before the first Construction Bot (2:44), and the second Bot Lab at 4:13
     (five Bot Labs in all).
  2. Energy: under every winner to 18:00 (204-211 vs 510-580 at 9-11). Metal banked full (2,098/2,100) at 11-12 while
     energy stalled.
  3. Lab type still not weighed at the start (only `armlab` at f=43). The winners here open a Vehicle Plant (Rovers and 2
     vehicle constructors by 3:00); ours came at 19:10. Never tier 2 while BARb had tier 2 by 12:00 and tier 3 by 22:00.
- Also costly: the army in n=1-3 pieces at 13:45-15:48, the 16:50-19:09 attack on a point 1,560 from their base (lost
  8,074, killed 3,112), and 21 lone scouts into the same lane.
