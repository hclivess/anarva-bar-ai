# gate07: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The game
started 2026-12-04 14:57, launched by `tools/swing.py runs/gate07` into `runs/gate07/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It is the new gate tape for 41258df, the first game of:
- 691c0ae: builders' search querytardation (empty lab-site searches kept; a loss stales only the plans it touches);
- bd283b7: plan searches bounded;
- f1bfa18: kept sites let go only when the freed ground can take the kind;
- 2e69ffb: tower raid asked once per site;
- ce66b85: order-search site pairs;
- 41258df: order waits bounded by what can change.

**Result: loss at 35:18** (`[HARNESS] decided f=63562 dead=true team=0`, `RESULT winners=1` at f=63681; swing.py:
`LOSS at 35:18 (winners=1); below the players on both from 3:00`). It ended on our commander's death at (1432,2586),
1,100 from our start, killed by a Toaster (`cortoast#14460`, never seen: 0% in the blind view) after an LLT had taken it
to 261 hp. The commander had been our only unit with a weapon since 29:00 (army 0 from 30:00).

At the end:
- we had killed 5,422 metal and lost 16,180 (gate06: 21,571 / 47,936);
- no lab from 22:00, no extractor from 29:00; the commander alone with a full store (1,000/1,000) for the last 12 minutes.

BARb (the situation we faced):
- second Cortex lab at 17:00 (`lab=2/0/0` at f=30600), four by 23:00, advanced lab at 27:00 (`lab=4/1/0`), experimental
  at 35:00 (`lab=4/2/1`);
- at the end: army 25,016, static 112,992, metal income 270.

The record is on disk:
- demo `runs/gate07/g00/demos/2026-12-04_13-58-04-380_Comet Catcher Remake 1.8_2026.09.03.sdfz` (0.9 MB);
- `infolog.txt`, `tape_0.txt`, `runs/gate07/results.json`, `check_game.txt`, `blind.txt`, `overview/`, `runs/gate07.swing.txt`.

The game ran fast: 35:18 of game in about 3:10 of wall time (pace 1-7 real s per game minute, 15 at 28:00).

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py). n is 3 up to 10:00, 2 at 11-14, 1 at
15-18, and 0 ("as won") from 19:00. check_game's wider yardstick (109 winner games weighted by likeness, ~62 effective at
minute 8) agrees on every row.

## 0. Load

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 ... start=2` at f=-1, frames ran to 63,681. No crash.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03/04/06. BARb at (6899,684).
- check_game: `start (chosen): forward 0.84 (winners 0.52-0.82), 3rd-nearest spot 737 (winners 189-405)`: a start further
  forward and further from its spots than any winner's.

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=`. Bank: `m=` / `e=` in `[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **2.0 / 8.9** | 50 / 70 | 0 / 0 | **0 / 3** | 1 | 337 | 466 | 0 / 0 |
| 2 | **2.0 / 8.9** | 57 / 120 | 108 / 155 | 2 / 3 | 2 | 62 | **0** | 0 / 0 |
| 3 | 8.9 / 13.5 | **57 / 150** | 162 / 341 | 3 / 5 | 2 | 4 | **0** | 0 / 54 |
| 4 | 5.4 / 15.8 | 57 / 150 | 270 / 547 | 3 / 7 | 2 | 0 | **0** | 86 / 104 |
| 5 | 7.7 / 22.7 | 77 / 220 | 434 / 772 | 3 / 10 | 2 | 0 | 10 | 86 / 104 |
| 6 | 11.2 / 34.1 | 107 / 290 | 671 / 942 | 5 / 15 | 3 | 145 | 1 | 172 / 158 |
| 7 | 8.9 / 38.7 | 134 / 350 | 896 / 1,822 | **3 / 16** | 4 | 15 | 242 | 226 / 279 |
| 8 | 7.6 / 41.0 | 161 / 430 | 1,251 / 2,843 | **2 / 17** | 5 | 0 | 1,271 | 269 / 329 |
| 9 | 15.8 / 47.9 | 168 / 510 | 1,530 / 2,637 | 6 / 22 | 6 | 3 | 752 | 269 / 329 |
| 10 | 18.1 / 54.8 | 165 / 580 | 2,049 / 3,001 | 7 / 24 | 7 | 2 | 332 | 355 / 484 |
| 11 | 15.8 / 54.8 | 230 / 580 | 2,265 / 4,242 | 10 / 25 | 9 | 185 | 0 | 355 / 534 |
| 12 | 18.1 / 54.8 | 270 / 580 | 3,022 / 3,881 | 7 / 25 | 9 | 0 | 344 | 355 / 959 |
| 13 | 20.6 / 54.8 | 263 / 590 | 2,771 / 3,121 | 8 / 25 | 8 | 2 | 1,530 | 582 / 2,211 |
| 14 | 19.4 / 54.8 | 328 / 660 | 3,355 / 3,586 | 7 / 25 | 6 | 7 | 1,546 | 711 / 2,898 |
| 15 | 8.6 / 54.8 | 315 / 580 | **4,053 / 3,586** | **2 / 25** | 5 | 208 | 1,663 | 926 / 3,557 |
| 16 | 13.2 / 54.8 | 333 / 580 | 3,781 / 4,480 | 4 / 25 | 7 | 410 | 1,986 | 1,142 / 3,912 |
| 17 | 20.1 / 54.8 | 285 / 590 | 3,411 / 4,440 | 5 / 25 | 11 | 582 | 1,665 | 1,142 / 4,637 |
| 18 | **4.3** / 54.8 | **59** / 580 | 3,041 / 3,735 | 9 / 25 | 5 | 881 | **0** | 1,272 / **8,162** |
| 19 | 2.0 / 54.8 | 51 / 580 | 2,987 / 3,735 | 6 / 25 | 4 | 244 | 0 | 1,272 / 8,571 |
| 20 | 2.0 / 54.8 | 44 / 580 | 3,097 / 3,735 | 5 / 25 | 3 | 125 | 0 | 1,492 / 8,731 |
| 21 | 7.2 / 54.8 | 37 / 580 | 2,335 / 3,735 | 3 / 25 | 2 | 389 | 0 | 1,578 / 10,074 |
| 22 | 2.0 / 54.8 | 37 / 580 | 982 / 3,735 | **0** / 25 | 2 | 936/1,000 | 1,050/1,050 | 2,736 / 12,452 |
| 24 | 4.3 / 54.8 | 30 / 580 | 757 / 3,735 | 1 / 25 | 1 | **1,050/1,050** | 998/1,000 | 3,516 / 12,677 |
| 27 | 4.3 / 54.8 | 30 / 580 | 456 / 3,735 | 1 / 25 | 1 | full | full | 5,051 / 16,401 |
| 30 | 2.0 / 54.8 | 30 / 580 | **0** / 3,735 | 0 / 25 | 1 | full | full | 6,136 / 17,093 |
| 35 | 2.0 / 54.8 | 30 / 580 | 0 / 3,735 | 0 / 25 | 1 | 1,000/1,000 | full | 7,354 / 17,151 |

Notes on the table:
- `[ANV-CHECK]` / check_game: energy STALL at 2-6, 11 and 18-21; metal STALL at 4, 5, 8, 10, 12; metal and energy WASTE
  from 22-24 to the end (one commander, full stores, nothing it would build).
- Labs: a Bot Lab at 0:37, a Vehicle Plant at 3:51. Both lost at 17:00-18:00 (`lab=0/0/0` at f=32400); a Vehicle Plant
  rebuilt at 18:36 and a Bot Lab at 19:31, both lost again by 22:00. No advanced lab all game.
- Composition (`[ANV] built`): 30 Pawns, 7 Stumpies, 7 Flashes, 6 Janus, 3 Fleas, 2 Hammers, 1 Warrior, 1 Rover; 12
  Construction Bots, 3 Construction Vehicles, 3 Beavers; 35 extractors, 10 Solars, 1 Advanced Solar (13:04), 2 Energy
  Converters (7:17, 7:40), 6 LLTs, 3 radars.
- Builders peaked at 11 (17:00) against the winners' 30 (check_game, 29.7 +- 13.1).

### Opening (0:00-3:00): lab at 37 s, the near extractors skipped, one Solar, energy empty for four minutes

- **0:00**: the order search put energy first: `[ANV-ORDER] f=1 ... order energy@1384,3688 > energy@1384,3688 >
  mex@1256,3704(w=3) > mex@1176,3336(w=7) > lab@1488,3664 > ...`. One Solar was built (0:16).
- **0:17**: `[ANV-PLAN] f=511 stale: economy (0, 1) m=865 e=1040 where it foresaw (0, 0) m=714 e=1000` replanned to
  `lab@1488,3664 > mex@1992,3288(w=19) > mex@2424,3736(w=26) > mex@2104,4328(w=24) > mex@1256,3704(w=5) > mex@1176,3336`.
  - The two extractors 3-7 s from the start went to 5th and 6th; the commander walked 19-26 s to three far ones first.
  - Bot Lab at 0:37, first Construction Bot 1:00, extractors at 1:05, 1:40, 2:15. **Metal income 2.0 at 1:00 and 2:00**
    against the players' 8.9; extractors 0 at 1:00 (players 3).
- **No second energy building until 4:28** (`armsolar t=268s`). Energy bank 0 from 2:00 to 6:00 with income 57 against the
  players' 120-150; energy STALL every minute 2-6.
  - `[ANV-PLAN] f=4081 stale: economy (2, 2) m=1 e=12 where it foresaw (0, 2) m=353 e=0`: at 2:16 the plan expected metal
    353 and energy 0 and got the reverse. It then replanned to an LLT (`tower@2688,4176`), and at 2:54 to a far extractor
    with five Solars queued behind it.
- check_game, opening by 3:00 against the 3 winners on this map: `fav=0/10.7 mex=3/5.7 solar=1/4.7 pw=4/0.0 llt=1/1.7
  cv=0/2.0 lab=1/0.0 ck=1/0.0 vp=0/1.0 rad=0/1.0`. The winners here open a Vehicle Plant with Rovers and Construction
  Vehicles and ~5 Solars; we opened a Bot Lab with Pawns and 1 Solar.
- vs_winners top gaps (swing.py): `minute 1 extractors 0 vs 2.8 (-4.9 spreads)`, `minute 1 energy 50 vs 76.1 (-1.9)`,
  `minute 2 constructors 2 vs 3.1 (-1.4)`, `minute 3 army 162 vs 356.6 (-1.4)`.

### Swing: below the players on both from 3:00

`below the players on both from 3:00 (frame 5400): metal income ours 8.90 vs the players 13.50`, the same minute as
gate03/04/06. First under the median two minutes running: metal income, energy income and extractors at 1:00, army 2:00.

### 3:00-11:00: raided, slow, energy-poor

- Extractors 5 → 3 → 2 at 6:00-8:00 while the winners went 15 → 17. Lone Grunts walked into the base:
  `[ANV-FOES] f=12600 ... corak#25176@2240,3696:12600L`, `f=16200 corak#2680@1796,3424 corak#22646@1735,3504`.
  The commander fought them (`[ANV-SAFE] f=6390 armcom fight ... [corak#3583:74@517]`, D-gun at 6:54 on a Pawn).
- Two Energy Converters at 7:17 and 7:40 with metal income 8.9 and energy income 134: energy turned into metal while
  energy itself was what stalled at 2-6. Metal STALL again at 8, 10, 12.
- Army 896 at 7:00 against the players' 1,822; 1,251 at 8:00 against 2,843.

### 11:00-17:00: one attack, then the army dissolved into single-unit posts

- **11:24: the only real attack**: `[ANV-ARMY] f=20527 attack (7554,1863) n=19 ours=5033 enemy=3505`, then at 12:24
  `attack (5680,3296) n=11 ours=3142 enemy=4687`, abandoned one second later for `defend (2000,3296)`. The target was the
  guessed base, 1,200 from the real one (6899,684).
  - Lost 959 → 2,211 at 12-13 while killing 355 → 582.
- **From 12:45 the army never fought as one again.** `[ANV-ARMY]` shows `n=1`-`n=4` with `ours=150-950` while the harness
  army was 2,800-4,000 and `[ANV-CHECK]` counted 23-34 units in `defend`. The rest stood in `[ANV-POST]` posts, one per
  Grunt seen: 25,208 `[ANV-POST]` lines, **15,922 of them `n=1`**, 6,194 `n=0`, only 600 with n >= 4.
  - Example 13:00 (f=23287-23647): `intercept (3179,3993) n=1` → `(1590,3516) n=1` → `(3214,3930) n=1` → `(1590,3515)` →
    `(3260,3887)` → `defend (1184,3344) n=1` → `intercept (3136,4320)` → `(2688,4176)` → `(3136,4320)` → `defend
    (1184,3344)`: one unit's target swinging 1,600 between two points every 1-2 s.
- **15:00: extractors 7 → 2** while the army (4,053) was at its peak and above the players' median for that one minute.

### 17:00-22:00: BARb's push took the base

- `[ANV-FOES] f=30600`: 25-30 Thuds, Storms, Garpikes, Grunts and Gators plus resurrected Janus at (2100-2600,3800-4400),
  1,000 from our start. `[ANV-SAFE] f=30600 armck #14309 leave ... dps_in=1179 foes=19`.
- Lost 4,637 → 8,162 in one minute (17-18); both labs gone at 18:00; energy income 285 → 59 (Solars lost); static 1,927 →
  860.
- Our army (3,041 at 18:00, `defend=26`) was at `ours=243-1,538 n=1-6` per decision: `intercept (1384,3800) n=1` /
  `intercept (592,4096) n=1` / `defend (1952,672) n=6` / `retreat` at 17:00-18:00. It never met the push together.
- The two labs were rebuilt (18:36, 19:31) into the same push and lost again by 22:00. Army 3,097 (20:00) → 982 (22:00).
  Extractors 0 at 22:00.

### 22:00-35:18: the commander alone

- From 22:00 the commander and 0-9 survivors; army 0 from 30:00. Stores full (metal 1,000-1,050, energy 1,000) for the
  last 12 minutes: `[FAIL] builders idle while wasting: minutes 24-28,33,34`.
- **The commander never rebuilt anything.** Every option was negative, e.g. f=44011 (24:27): `radar v=-141`,
  `tower:armllt v=-2024`, `convert v=-5584 [com_risk=5552]`, `energy:armsolar v=-5798 [com_risk=5552]`,
  `lab:armhp v=-5836`, `mex v=-10266..-10743 t=158-170`. It chose `help` 120 times a minute (§3).
- It moved to (999,2162) by 27:36, fought Grunts at 28:51-29:02 (hp 3,709 → 2,560, D-gun on two Grunts), retreated and
  regenerated, and was worn down by an LLT (`corllt#30815`) at (1409,3161) at 34:58-35:00 (hp 261), then killed by an unseen
  Toaster at 35:18.
- D-gun fired 6 times: a Pawn (resurrected, 6:54), two Grunts (28:53), a Pyro (32:18), a Construction Vehicle and a Muskrat
  (34:34).

## 2. Decisions

- **`[ANV-AIM]`** 287 picks (gate06: 2,368), **`[ANV-PICK]`** 1,459 (gate06: 1,737), **`[ANV-ARMY]`** 1,630.
- **Attack-move: none.** `fight_to` is still defined only at `core-rs/src/game.rs:1351`; `rg "fight_to"` finds no caller.
  Army modes logged: `defend`, `intercept`, `retreat`, `raid` (one, 12:23) and `attack` (four lines: 11:24, 11:30, 12:24 and
  21:49 at (1473,2640)).
- **Target flips** (`[ANV-ARMY]` lines that are not `kept` and differ from the one before; changes / of them mode changes):

  | min | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | changes | 6 | 12 | 15 | 17 | 15 | 23 | 26 | 15 | 21 | 12 |
  | mode changes | 3 | 6 | 9 | 8 | 8 | 5 | 14 | 12 | 16 | 8 |

  12-16 total: 82 (gate06: 47, gate04: 44). With n=1-4 these are small groups, not the whole army.
- **`[ANV-PLAN] stale`**: 74 in the whole game (gate06: 1,031). `a building lost on its ground or nearest it` 34 (gate06:
  871 `a building or builder lost`). 691c0ae worked: a loss now stales only the plans it touches.
- **`[ANV-SEARCH]`**: 1-5 a minute to 5:00, 18-109 at 6-22, then **120 a minute at 23-27** and 104-116 at 28 and 33, all
  the commander's (`armcom#22356=120(help:120)`).
- **Rescues**: `sent=0` every minute from 7:00; buildings refused for `dies` (11-39 a minute at 13-21) and `worth<cost`.
- **Scouting**: 18 sent, 11 died, first at 1:20 (swing.py). See Sight gaps.

## 3. Querytardation: the commander's 120 searches a minute (gate06's loop, still there)

- With the commander alone, `[ANV-PICK] u=22356` ran 120 times a minute at 23:00-27:00 (one every 15 frames), 103 at
  28:00 and 116 at 33:00. Each ended in `help` with the same negative list. Its store, position, energy and sites did not
  change between picks.
- **28:00 cost 4,172 ms of AI time and 30 frames over 33 ms, with one unit** (`[ANV-TIME] f=50400 ... builders=3412
  worst=102 over=30`). Per minute: `jobs=3188/120`, `mex=1962/120`, `mex.held=936/6720`, `lab=815/720`,
  `memo.held_miss=678/36120`, `memo.back_miss=610/5640`, `cv.hold=529/108480`.
  - 36,120 memo misses and 108,480 `cv.hold` calls in a minute for one builder with nothing changing: the memo is not
    keeping what it was asked the last time.
  - The fix that belongs here: a search that ended in `help` with every option negative is kept until something it
    weighed changes (an income, a store crossing, a site freed, a threat moving), not re-asked every 15 frames.
- 23:00-27:00 also sit at 1.7-2.1 s a minute for the same one commander.

## 4. Frames over 33 ms: 39 (gate06: 461)

`[ANV-TIME]` per minute (total ms / worst / over):
- 1-10: 80-613 ms, worst 80 ms at 1:00 (`plans.sim=53/243`, the opening search), 2 + 1 over at 1-2;
- 11-22: 0.9-1.9 s, worst **163 ms at 19:00** (`jobs=59/1, options=58/1, site=43/25, other=30/15, lab=10/9,
  memo.held_miss=5/935`), 82 ms at 20:00 (`mex=16/2`), 46-47 ms at 15 and 22; 1 over each;
- **28:00: 30 over, worst 102 ms** (`mex=49/1, lab.out=36/6, lab.cvall=36/10, cv.mexloop=35/10, mex.held=27/56`): the
  commander loop above;
- 34:00: 1 over.

gate06's 171 ms `cv.hold` loop, 138 ms `tower.setup`/`raid_paths` and 118-123 ms `plans.sim` 270 are gone. What is left is
the lab site search at 19:00 and the commander's repeat search.

## 5. Sight gaps

Truth: `[HARNESS] stats` for team 1. Known: `enemyArmyKnown` in `[ANV-CHECK]`; budget, buildings seen: swing.py's "what we
knew".

| min | enemy army known / true | army budget / true | their static seen / true | their labs (true) |
|---|---|---|---|---|
| 3 | 86 / 129 | 108 / 129 | 190 / 1,150 | 1 |
| 4 | - | **16 / 409** | 190 / 1,770 | 1 |
| 5 | - | **13 / 713** | 190 / 2,250 | 1 |
| 6 | 463 / 1,187 | 540 / 1,187 | 520 / 2,650 | 1 |
| 9 | 1,292 / 2,626 | 1,417 / 2,626 | 720 / 5,705 | 1 |
| 12 | 1,550 / 3,458 | 1,663 / 3,458 | 1,153 / 11,723 | 1 |
| 15 | 3,917 / 5,227 | 4,138 / 5,227 | 1,383 / 19,798 | 1 |
| 18 | 5,632 / 6,089 | 5,896 / 6,089 | 1,383 / 24,697 | 2 |
| 21 | 5,989 / 10,639 | 6,243 / 10,639 | 1,703 / 35,072 | 2 |
| 24 | 9,943 / 12,539 | 10,311 / 12,539 | 1,988 / 43,721 | 4 |
| 27 | 9,082 / 12,809 | 9,388 / 12,809 | 2,608 / 48,421 | 4/1 (T2 27:00) |
| 29 | 12,803 / 13,403 | 13,198 / 13,403 | 2,608 / 57,038 | 4/1 |
| 35 | 13,085 / 24,016 | - | - | 4/2/1 (T3) |

- **Their start was seen, and not taken as their start.**
  - `[ANV-THEIRSTART] box centre (7373,3072) assumed start (6626,3262)`, truth (6899,684), 2,590 off, as in gate03/04/06.
  - At 5:20 the scout Pawn #25785 died at (6476,922) on its way to (8076,72), and `[ANV-FOES] f=10800` holds what it saw:
    `corthud#14342@6916,922 corak#24710@6387,759 corak#25176@6754,560 corthud#31838@6935,958`, four fresh units 240 from
    their real start. A player reads that as the lab's door.
  - Every one of the 18 sends still logged `bases=0/1`; `[ANV-RAID] their_home=7504,1808` all game. The base is only
    taken from a lab seen (`labs=-0`), and the scout died before seeing one.
  - Class: **in a player's sight** (units leaving a lab at 5:20) and **inferable** (the start box, the side their raiders
    came from). The one attack (11:24) went to (7554,1863).
- **4:00-5:00: their army almost vanished from our count** (budget 16 and 13 against 409 and 713), with `unplaced`
  4,164-5,912. The early Grunts walked out of sight and were dropped. Class: **inferable** (a player keeps counting units
  seen leave and adds the income shown).
- **Their tier 2 at 27:00 and tier 3 at 35:00** came after our base was gone; no gap that mattered here.
- **Their static** (24,697 at 18:00, 112,992 at the end) was seen at 1,383-2,608. Class: in a player's sight if scouted;
  the scouts died on the way.
- **The Toaster that killed the commander** was never seen (0% in the blind view, `blind.txt`). Class: in a player's sight
  when met: it was a static defence at the edge of our old base, which BARb had built there after 22:00.
- Resurrected units (Janus, Stumpy, Pawn, Flash under their Armada names) were counted and fought; no gap.

## 6. Bottom line

- **Loss at 35:18**, the commander killed alone by an unseen Toaster; base lost at 17:00-22:00.
- Against the 1v1 winners on this map: below on both from 3:00 (as gate03/04/06), metal income under every winner every
  minute; army above their median for one minute (15:00).
- **The five findings that matter most:**
  1. **The opening** (0:17 replan): lab at 37 s, the two extractors 3-7 s away put 5th and 6th behind three 19-26 s away,
     one Solar until 4:28. Metal income 2.0 at 1-2 min (players 8.9), energy empty 2:00-6:00 (STALL every minute).
  2. **The army dissolved into single-unit posts from 12:45** (15,922 `[ANV-POST] n=1`), with targets swinging 1,600
     between two points every 1-2 s; 82 flips at 12-16 (gate06: 47). The push at 17:00 met 1-6 units at a time and took
     both labs.
  3. **Their start was seen at 5:20** (four units 240 from it) **and never taken as their base** (`bases=0/1` all game); the
     only attack went to the guess.
  4. **The commander's repeat search**: 120 `help` picks a minute at 23-27 with nothing changing; 4.2 s of AI time and 30
     frames over 33 ms at 28:00 for one unit (36,120 memo misses, 108,480 `cv.hold` calls).
  5. **Performance otherwise much better**: 39 frames over 33 ms all game (gate06: 461), 74 stale plans (gate06: 1,031).
     The worst frame left is 163 ms at 19:00 in the lab-site search.
- Also: two Energy Converters at 7:17-7:40 while energy was the stall; with full stores and every option negative the
  commander built nothing for 12 minutes (metal and energy WASTE 22-35).
