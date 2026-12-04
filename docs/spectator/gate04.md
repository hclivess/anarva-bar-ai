# gate04: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots), started
2026-12-04 11:47 by `tools/swing.py runs/gate04` into `runs/gate04/g00`. Start rule: choose in game (`startpostype=2`).
Played to its end (no early stop). It was meant as the gate tape for f03f16a (frame cap removed, `[ANV-SEARCH]`,
converter metal from mmUse, stalled extractors, parked enemies).

**Result: loss at 29:52** (`[HARNESS] RESULT winners=1`, f=53964; swing.py: `LOSS at 29:52 (winners=1); below the players
on both from 3:00`). The game ended on our commander's death at (4900,6095), on the bottom map edge, 3,600 from our start.

At the end we had:
- killed 4,728 metal, lost 24,345 (`[HARNESS] final`, `results.json`);
- tier 1 only all game; no lab left from about 27:00 (`tech f=52200 team=0 lab=0/0/0 ... con=1`), 10 extractors.

BARb (the situation we faced): advanced lab by 13:00 (`tech f=23400 team=1 lab=1/1/0`), experimental by 25:00 (`f=45000 lab=1/1/1`); at the end
army 32,515 (tiers 2,345/11,270/18,900), static 130,920, metal income 300.

The record is on disk:
- demo `runs/gate04/g00/demos/2026-12-04_10-47-30-786_Comet Catcher Remake 1.8_2026.09.03.sdfz` (519 KB);
- `infolog.txt` (~10 MB), `tape_0.txt` (~25 MB), `runs/gate04/results.json`, `runs/gate04.swing.txt`.

The yardstick: the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py / `vs_winners.py --map "Comet Catcher
Remake 1.8"`). n is 3 to 10:00, 2 at 11-14, 1 at 15-18, 0 (all "as won") from 19:00.

## 0. This game did not run f03f16a: the install copied the 10:11 build

**The most important finding of this game is about the setup, not the play.**
- The installed `C:\Hry\Beyond-All-Reason\data\AI\Skirmish\Anarva\<ver>\SkirmishAI.dll` is dated 2026-12-04 10:11:42 and is
  byte-identical (`cmp`) to `core-rs/target/release/SkirmishAI.dll` of 10:11, the gate03 build. The install directory was
  touched at 11:46:53, so `tools/install.ps1` ran, but it installs `core-rs\target\release\SkirmishAI.dll` by default
  (install.ps1 line 13).
- The f03f16a build is `core-rs/target/tools3/release/SkirmishAI.dll` (11:44:59). It contains the string `ANV-SEARCH`; the
  installed DLL does not (`grep -c -a`: 1 vs 0).
- In the game: **0 `[ANV-SEARCH]` lines and 0 `[ANV-ASK*]` lines**, while `brain/mod.rs:1880` logs `[ANV-SEARCH]` every
  game minute. The `[ANV-TIME]` line still carries the frame-cap fields, and the commander re-pick loop of gate03 is back
  unchanged (§3).
- So gate04 is a **second gate03** (same code, same map, same matchup), not a check of f03f16a. Its tape can't serve as the
  gate tape for f03f16a. Fix: build with the default target dir (or pass `-Dll core-rs\target\tools3\release\SkirmishAI.dll`)
  and check the installed DLL for a string new in the commit before calling a game a gate.
- Useful all the same: gate03 and gate04 are two games of identical code, so their difference is the game-to-game spread
  (CLAUDE.md §3, "results on identical code vary as much as one change does").

## 1. Load and start

- `[ANV-INIT]` defs=594, spots=80, `start=2`. No load crash.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03. BARb at (6899,684).
- `[ANV-THEIRSTART]` likeliest (6626,3262), then (7496,5872), (7641,72): the truth is 2,590 from the first guess, as in
  gate03 (see Sight gaps).
- The game ran fast: 29:52 of game in about 1:55 wall time.

## 2. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=` (commander included). Bank: `m=` in
`[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | killed / lost |
|---|---|---|---|---|---|---|---|
| 1 | **4.3 / 8.9** | 30 / 70 | 0 / 0 | **1 / 3** | 1 | 570 | 0 / 0 |
| 2 | 6.6 / 8.9 | **50 / 120** | 75 / 155 | 2 / 3 | 1 | 390 | 0 / 0 |
| 3 | 8.9 / 13.5 | 90 / 150 | 291 / 341 | 3 / 5 | 1 | 297 | 0 / 0 |
| 4 | 11.2 / 15.8 | 137 / 150 | 400 / 547 | 4 / 7 | 2 | 120 | 0 / 21 |
| 5 | 11.2 / 22.7 | 150 / 220 | 583 / 772 | **5 / 10** | 2 | 298 | 120 / 351 |
| 6 | 18.1 / 34.1 | 157 / 290 | 821 / 942 | **7 / 15** | 2 | 0 | 120 / 351 |
| 7 | 20.4 / 38.7 | 157 / 350 | 1653 / 1822 | 8 / 16 | 2 | 482 | 240 / 351 |
| 8 | 16.9 / 41.0 | 205 / 430 | 1512 / 2843 | 8 / 17 | 6 | 575 | 360 / 588 |
| 9 | **15.8 / 47.9** | 285 / 510 | 1977 / 2637 | **9 / 22** | 6 | 128 | 360 / 609 |
| 10 | 26.1 / 54.8 | 285 / 580 | **3135 / 3001** | 11 / 24 | 6 | 232 | 600 / 714 |
| 11 | 34.1 / 54.8 | 319 / 580 | 3729 / 4242 | 16 / 25 | 8 | 771 | 600 / 714 |
| 12 | 49.4 / 54.8 | 366 / 580 | **4701 / 3881** | 20 / 25 | 9 | 1462 | 890 / 1059 |
| 13 | 52.5 / 54.8 | 453 / 590 | 3879 / 3121 | 22 / 25 | 10 | **2404 / 2500** | 1245 / 2763 |
| 14 | 45.6 / 54.8 | 499 / 660 | 4259 / 3586 | 19 / 25 | 8 | 1932 | 1480 / 4968 |
| 15 | 37.6 / 54.8 | **258 / 580** | 4163 / 3586 | 18 / 25 | 5 | **2196 / 2200** | 2425 / **9856** |
| 16 | 16.9 / 54.8 | 105 / 580 | 3191 / 4480 | 18 / 25 | 6 | 2099 / 2100 | 3047 / 12783 |
| 18 | 13.5 / 54.8 | 58 / 580 | 2735 / 3735 | 16 / 25 | 5 | 1999 / 2000 | 3713 / 15458 |
| 20 | 51.1 / 54.8 | 118 / 580 | 1979 / 3735 | 15 / 25 | 5 | 1946 / 1950 | 4168 / 16919 |
| 22 | 11.2 / 54.8 | 30 / 580 | 2379 / 3735 | 12 / 25 | **1** | 1700 / 1700 | 4168 / 19790 |
| 25 | 13.5 / 54.8 | 30 / 580 | 2769 / 3735 | 11 / 25 | 1 | 1650 / 1650 | - |
| 29 | 24.9 / 54.8 | 30 / 580 | 2824 / 3735 | 10 / 25 | 1 | 1500 / 1500 | 4168 / 20575 |

- `[ANV-CHECK]`: energy STALL at 2, 8-11 and every minute 15-28; metal STALL at 6; **metal WASTE (store full) every minute
  15-29** except 19, 20, 22, with energy income 30-118. Fifteen minutes of a full metal store and no energy: the
  never-waste rule broken for the whole second half.
- Labs: Bot Labs at 0:55, 5:21, 7:56, 12:57, 13:50 (`[ANV] built armlab t=55s/321s/476s/777s/830s`). Five Bot Labs, no
  other lab type, no advanced lab. Labs alive (`tech lab=`): 4 at 13-14, 3 at 15, 2 at 16-21, 1 at 22, 0 by 29.
- Composition (`[ANV] built`): 54 Pawns, 28 Hammers, 20 Warriors, 6 Rocketeers, 5 Ticks, 14 Construction Bots.

### Opening (0:00-3:00): the same opening as gate02 and gate03

- **0:01: extractor, then the lab** (`[ANV-ORDER] f=43 u=28387 mex@1368,2728 first`). The f=43 pick offered one lab,
  `lab:armlab@1520,3680 v=1587`; the first `lab:armvp` was weighed at 3:42 (`f=6673 lab:armvp@1680,3472 v=-509`) and
  never built. Built: extractor 0:32, Bot Lab 0:55, Tick 1:02, extractor 1:32, Pawn 1:44, Solars 1:46, 2:00, 2:20.
  - The players: 3 extractors and 2 energy buildings before the lab, lab at 77 s, and a Vehicle Plant opening (Rovers and
    2 vehicle constructors by 3:00). Ours: 1 and 0, Bot Lab at 55 s. Still the PRIORITY 1 gap of gate02/gate03.
- **First Construction Bot at 3:18**, after a Tick and five Pawns; the second at 4:59. Builders 1 until 4:00 and 2 until
  8:00 (gate03: first constructor at 2:44). Energy STALL at 2:00 (50 vs the players' 120).
- A light laser tower at 2:51 before the third extractor (2:32 / 3:19).

### Swing: below the players on both from 3:00

swing.py: `first under the players' median two minutes running: metal income 1:00, energy income 1:00, extractors 1:00,
army 2:00`; `below the players on both from 3:00`, the same minute as gate03. The decisions before it: one extractor
before the lab, a Bot Lab with no other lab weighed, a Tick and five Pawns before the first constructor.

### 6:27-11:39: attacks near their real base (new against gate03)

- Their base was found at 2:58 (`[ANV-SCOUT] f=5347 end #9070 at (8076,72) ... [cormex cormex cormex]`), and from 3:09 the
  scout lines read `bases=1/1`. `their_home` moved to (7568,1536) then (7200,848), 330 from their start (6899,684).
  In gate03 it was never found (`bases=0/1` to the end).
- `6:27 attack (7577,1731) n=12 ours=2819 enemy=276`, retargeted to (5682,1628)-(5214,1437) at 7:05-7:43, `7:40 attack
  (7200,848) n=15`, then home at 7:45 (`defend`, enemy=937). Killed 120 → 360, lost 351 → 588 (6:00-8:00).
- `10:08 attack (5681,1293) n=29 ours=6508 enemy=2067` and `11:05 attack (5681,1293) n=31`; back to defend at 10:34 and
  11:39. Killed 360 → 600 and lost 609 → 714 (9:00-11:00): little traded either way.
- From 10:00 to 15:00 our army was **at or above the winners' median** (3,135 vs 3,001 at 10:00, 4,701 vs 3,881 at 12:00,
  4,163 vs 3,586 at 15:00) while metal income stayed under it (26-52 vs 54.8).

### 12:20-16:00: the base lost

- What came: `[ANV-FOES] f=21600` (12:00): Levelers (corlevlr) x7, Brutes (corraid) x6, a Wolverine, massed at
  (5000-5500, 1800-2100). At 13:00 they were at (2750-3370, 2900-3400); at 14:00 (f=25200) at (1600-2050, 2660-2920), 700-
  1,000 from our start, with Reapers, Garpikes, a Thud and a corcrash.
- Our army line flipped every 1-2 s between two defend points 1,700 apart: `12:21 defend (2976,1888) n=31 ours=9432`,
  `12:22 (3472,3520)`, `12:23 (2976,1888)`, `12:39 (3472,3520) n=23`, `12:42 (2976,1888) n=6`, `12:51 (3472,3520) n=6`,
  then from 12:57 to 15:44 `retreat`/`defend` swaps every 1-7 s with n=1-26 (`13:19 defend (1904,1776) n=2 ours=1018
  enemy=11828`, `13:33 defend (1152,1712) n=1`, `14:28 defend (4272,5232) n=2`). The same army-in-pieces pattern as gate03
  at 13:35-16:00.
- Lost 1,059 (12:00) → 2,763 (13:00) → 4,968 (14:00) → **9,856 (15:00)** → 12,783 (16:00); killed 890 → 3,047. Static
  4,875 → 1,690 from 14:00 to 16:00; energy income 499 → 105; labs 4 → 2; builders 10 → 5.
- `[ANV-CHECK]` micro: 13:00 contact 120, fired 108, idleInRange 28; 15:00 contact 146, fired 102, **idleInRange 57**;
  16:00 contact 155, fired 120, idleInRange 50.

### 15:00-29:52: the commander parked in a corner while the rest died

- The commander walked out south-east from 11:00: (1625,5507) at 11:00, (3159,4955) at 12:40, (4210,5680) at 14:00,
  **(4800,5890) from 15:00 to 29:00**, 3,500 from our start. It was answering `[ANV-RESCUE]` lines (`armlab#20837 dies
  taken=25355/3700`, `armrad#14702 dies taken=91165/3700`) and `[ANV-SAFE] leave` lines that sent it toward cover away from
  the raiders.
- There it stood 14 minutes with the metal store full and no energy, refusing every job: `[ANV-PICK] f=49318 u=28387 ...
  pE=0.593 room=0 | tower:armdl@3360,4752 v=-5341 t=191 | tower:armllt v=-3646 | lab:armhp@1504,3632 v=-20170 t=274 |
  convert:armmakr v=-18168 | energy:armwin v=-18144 | radar v=-18272 | mex v=-53120`. Every site was back at base, a
  99-274 s walk; no Solar was offered (only Wind), and it also refused to help (`[ANV-HELP] ... none refused`).
- **Death, 29:46-29:52**: `[ANV-SAFE] f=53595 armcom leave at (4900,6095) to (4885,6144) hp=2015 dps_in=1300 t_die=1.5
  t_kill=517.0 ... dps=55 foes=2 [correap, corraid]`. The cover points were on the map edge (z=6144), 50 from where it
  stood: it was cornered. hp 2,015 → 306 by f=53760 against Reapers and Brutes, `dps=0` (not firing back) and no D-gun
  (0 `[ANV-DGUN]` lines all game).

## 3. Querytardation, attack-move and perf

### Querytardation

- No `[ANV-ASK]`/`[ANV-ASK-ALL]` lines: the installed build predates them (§0). What the logs show instead:
- **The commander re-picked every 15 frames with every option negative** (`[ANV-PICK]` for u=28387 per minute): 48-82 a
  minute at 15-21, **115-120 a minute from 22:00 to 28:00**, the same list each time (values within a few per cent, e.g.
  `tower:armdl v=-5341, -5328, -5327, -5520`). Nothing it weighed had changed: same position, same full store, same empty
  energy. This is the gate02/gate03 commander loop, unchanged (the f03f16a job-search fix was not in this build).
- `[ANV-CUTS] f=49303 u=28387 ended after 12 attempts over 12 frames`, repeated with each pick.

### Attack-move

- None. The army modes logged are `attack` (138), `defend` (1,074), `retreat` (36), `intercept` (2), `raid` (2). The build
  is the gate03 code, where `fight_to` (COMMAND_UNIT_FIGHT) is defined in `game.rs` but not called. The tape does not record
  orders, so this rests on the code and the logs.
- 233 `[ANV-AIM]` picks, bunched on the fights (67 at 12:00, 58 at 14:00, 44 at 15:00, 53 at 29:00). Targets: 152 Brutes, 80
  Levelers, 48 Reapers, 43 Incisors (corgator), 19 extractors.

### Frames over 33 ms

Four minutes had a frame over 33 ms (`[ANV-TIME] over=1`):
- 7:00: **112 ms** at f=11588, `army.orders=110/1` (the attack order at 6:27-7:00 to n=12-14);
- 8:00: 46 ms at f=13747, `army.orders=46/1`;
- 14:00: 45 ms at f=24300, army part 44 ms (`walkers=0/7` named, the rest unnamed);
- 15:00: **188 ms** at f=25763, `lab.cv=187/2, cv.mexloop=186/2, cv.hold=186/101, cv.hold_miss=186/82`: one lab's
  constructor choice walked 101 held-spot checks, 82 of them misses.
- AI time per game minute: 50-480 ms to 7:00, 1.2-1.6 s at 10-13, **4.3 s at 14:00**, 2.0-3.0 s from 15:00 to the end with
  1-6 builders (`builders=2190` ms of 2,691 at 24:00 with one builder, the commander: the re-pick loop above).

## 4. Sight gaps

Truth: `[HARNESS] stats` army_m/static_m for team 1. Known: `enemyArmyKnown` in `[ANV-CHECK]`; the `[ANV-ARMY]` `enemy=` is
in the Brain's own value (not metal), with the unseen estimate in brackets.

| min | enemy army known / true | `[ANV-ARMY]` enemy (unseen) | their static true |
|---|---|---|---|
| 3 | 0 / 240 | 1,047 (1,047) | 1,320 |
| 6 | 120 / 1,085 | **283 (57)** | 3,510 |
| 9 | 1,060 / 2,620 | 2,308 (228) | 6,365 |
| 12 | 3,825 / 5,255 | 8,024 (965) | 10,185 |
| 15 | 3,865 / 5,320 | 11,876 (2,695) | 19,247 |
| 18 | 4,890 / 5,420 | 10,239 (1,895) | 26,787 |
| 21 | 4,670 / 7,495 | 9,424 (1,649) | 40,757 |
| 24 | 4,670 / 10,255 | 11,549 (2,190) | 62,222 |
| 29 | 6,975 / 25,515 | 13,252 (2,310) at 27 | 119,395 |

- **Their start: guessed (6626,3262), truth (6899,684).** Found this time: the first Tick searched (6626,2682), (6626,3262),
  (6626,2102), (8076,6018), then saw 3 extractors at (8076,72) at 2:58 and `bases=1/1` from 3:09. Class: **inferable by a
  player** (start boxes, spots, where their units come from). Better than gate03 (never found), but the first four looks
  went to the wrong half of their box.
- **6:00: the unseen estimate fell to 57** (truth army 1,085; known 120) and the attack at 6:27 went out on `enemy=276`.
  Same as gate03 (72 at 6:00, attack at 6:05). Class: **inferable by a player** (their lab since before 2:00, the clock,
  the units already met). A model fault: the unseen part should grow with their income, not drain.
- **Scouts after 3:00 all died on the same lane**: 6 sends to (7154,600)/(6983,429)/(6934,1140) from 7:00 to 15:00 (Ticks,
  Pawns, a Hammer, a Warrior), each dead at (5100-5600, 1450-2500) (`[ANV-SCOUT] end ... dead`). Not blindness: a decision
  to repeat a lone scout down a lane where the last one died.
- **Their tier 2 and 3** (advanced lab by 13:00, experimental by 25:00; tier 3 army 18,900 at the end): met as Reapers,
  Garpikes and a Thud from 14:00. Class: **in a player's sight when met**. Nothing on our side changed tier.
- **Their static** (10,185 at 12:00, 62,222 at 24:00) was not seen after the 2:58 look. Class: **in a player's sight if
  scouted**; the scouts never got there.
- No new script blindness found in the logs.

## 5. Bottom line

- **Loss at 29:52 on the commander's death**, cornered on the map edge at (4900,6095) after standing there 14 minutes. Below
  the 1v1 winners on this map on economy and army from 3:00 (as gate03); metal income under their median every minute.
  Army at or above their median at 10:00-15:00, then the base was lost at 12:20-16:00.
- **The three findings that matter most:**
  1. **The game ran the gate03 build, not f03f16a** (§0): `install.ps1` installed `core-rs/target/release` (10:11) while
     the new build was in `target/tools3/release` (11:44). No `[ANV-SEARCH]` or `[ANV-ASK*]` line, the commander re-pick
     loop unchanged. gate04 can't be the gate tape for f03f16a; it is a second game of gate03's code (useful for the
     spread). Install from the right target and check for a new log string before the next gate game.
  2. **The base fell to one Leveler/Brute push (12:20-16:00) while the army split**: 31 units flipping between two defend
     points 1,700 apart every 1-2 s, then n=1-26 `retreat`/`defend` swaps; lost 1,059 → 12,783 while killing 890 → 3,047;
     labs 4 → 2, energy 499 → 105. The same pattern as gate03 13:35-16:00: the defend target needs a hold (keep the point
     unless another is better by more than the change between looks), and the army has to fight as one.
  3. **Fifteen minutes of a full metal store with no energy, and a commander that parked 3,500 from home**: metal WASTE
     every minute 15-29 at energy 30-118; the commander (the only builder from 22:00) re-picked 115-120 times a minute,
     every option negative because every site was a 99-274 s walk away, offered no Solar, refused help, and died cornered.
     A player rebuilds energy with the banked metal and brings the commander home.
- Same as gate03 and still open: the opening (one extractor before a Bot Lab chosen alone; Vehicle Plant never weighed at
  the start), builders 1-2 until 8:00 (players 3-9), and no tier 2 all game.
