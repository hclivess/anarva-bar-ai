# gate06: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The game
started 2026-12-04 12:03, launched by `tools/swing.py runs/gate06` into `runs/gate06/g00`. Start rule: choose in game
(`startpostype=2`). It was played to its end. It was the gate tape for d7ecb67, which holds:
- f03f16a: frame cap removed, `[ANV-SEARCH]`;
- 26633d2: nanoframe health;
- d7ecb67: feature def id 0 skipped at load, and splash weighed by each target def's side spacing.

**Result: loss at 33:53** (`[HARNESS] decided f=61010`, `RESULT winners=1` at f=61191; swing.py: `LOSS at 33:53 (winners=1);
below the players on both from 3:00`). It ended on our commander's death at home, at (1401,3674), 30 from our start, killed
by a Karganeth (corkarg, BARb's tier 3) with Hammers and Thuds.

At the end:
- we had killed 21,571 metal and lost 47,936 (gate04: 4,728 / 24,345);
- we were still tier 1, plus one Hovercraft Platform (17:52), with 2 extractors from 28:00.

BARb (the situation we faced):
- advanced lab at 19:00 (`tech lab=1/1/0`), experimental at 30:00 (`lab=1/1/1`);
- at the end: army 35,442, static 111,135, metal income 282-324.

The record is on disk:
- demo `runs/gate06/g00/demos/2026-12-04_11-03-39-355_Comet Catcher Remake 1.8_2026.09.03.sdfz` (1.0 MB);
- `infolog.txt` (23.8 MB), `tape_0.txt` (47 MB), `runs/gate06/results.json`, `runs/gate06.swing.txt`.

The game ran fast: 33:53 of game in about 3:50 of wall time.

The yardstick is the 3 players who won 1v1 on this map (`runs/replays.db`, swing.py / `vs_winners.py runs/gate06 --map
"Comet Catcher Remake 1.8"`). n is 3 up to 10:00, 2 at 11-14, 1 at 15-18, and 0 ("as won") from 19:00.

## 0. Load: past it. The gate05 crash is fixed.

- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 ... start=2` at f=-1, then frames ran to 61,191, with 24k `[ANV-*]` lines by
  the first minute. gate05's `FeatureDef_getName(0)` access violation did not recur.
- The installed DLL (`Anarva/stable`, 11:59) is byte-identical to `core-rs/target/release/SkirmishAI.dll` and contains
  `ANV-SEARCH` (1 hit). 33 `[ANV-SEARCH]` lines, one per game minute. So this is the new build: the first game of
  f03f16a + 26633d2 + d7ecb67.
- Placed at (1377,3697) (`[HARNESS] start team=0`), the same spot as gate03/04. BARb at (6899,684).

## 1. The game, minute by minute

Ours / the players' median (swing.py). Builders: `[HARNESS] tech con=` (the commander included). Bank: `m=` in
`[HARNESS] stats`.

| min | metal inc | energy inc | army | extractors | builders | metal bank | energy bank | killed / lost |
|---|---|---|---|---|---|---|---|---|
| 1 | **2.0 / 8.9** | 30 / 70 | 0 / 0 | **1 / 3** | 1 | 506 | 0 | 0 / 0 |
| 2 | 4.3 / 8.9 | 77 / 120 | 120 / 155 | 2 / 3 | 2 | 95 | 1 | 0 / 0 |
| 3 | 8.9 / 13.5 | 117 / 150 | 336 / 341 | 3 / 5 | 2 | 26 | 661 | 0 / 54 |
| 4 | 9.8 / 15.8 | 144 / 150 | 411 / 547 | **3 / 7** | 3 | 139 | 1,120 | 86 / 158 |
| 5 | 15.8 / 22.7 | 158 / 220 | 465 / 772 | 6 / 10 | 5 | 178 | 941 | 86 / 158 |
| 6 | 16.4 / 34.1 | 165 / 290 | 627 / 942 | **6 / 15** | 6 | 405 | 1,309 | 129 / 279 |
| 7 | 23.0 / 38.7 | 232 / 350 | **735 / 1,822** | 8 / 16 | 7 | 711 | 741 | 129 / 517 |
| 8 | 27.2 / 41.0 | 332 / 430 | **951 / 2,843** | 11 / 17 | 7 | 1,018 | 1,158 | 129 / 596 |
| 9 | 40.3 / 47.9 | 446 / 510 | 1,005 / 2,637 | 14 / 22 | 9 | **1,848/1,850** | 1,799 | 129 / 596 |
| 10 | 35.6 / 54.8 | 486 / 580 | 1,317 / 3,001 | 14 / 24 | 9 | 1,835 | 1,836 | 172 / 929 |
| 12 | 39.3 / 54.8 | 513 / 580 | 2,547 / 3,881 | 17 / 25 | 10 | 2,111 | 2,116 | 688 / 1,923 |
| 13 | 27.2 / 54.8 | 506 / 590 | 3,465 / 3,121 | 11 / 25 | 9 | 1,971/2,050 | **62** | 1,075 / 3,142 |
| 14 | 35.1 / 54.8 | 555 / 660 | 4,721 / 3,586 | 12 / 25 | 16 | 1,712 | **30** | 1,301 / 3,583 |
| 15 | 26.1 / 54.8 | 454 / 580 | 6,007 / 3,586 | 12 / 25 | 13 | 1,426 | **2** | 2,303 / 5,293 |
| 16 | 34.2 / 54.8 | 575 / 580 | 6,397 / 4,480 | 13 / 25 | 16 | 1,511 | 2,349 | 2,745 / 6,013 |
| 17 | 29.7 / 54.8 | 582 / 590 | 5,038 / 4,440 | 11 / 25 | 18 | 1,649 | 2,451 | **6,781** / 8,273 |
| 18 | 43.5 / 54.8 | 582 / 580 | 4,809 / 3,735 | 17 / 25 | 17 | 2,435/2,550 | 2,208 | 7,758 / 10,194 |
| 19 | 102.7 / 54.8 | 568 / 580 | 6,041 / 3,735 | 18 / 25 | 15 | **2,552/2,625** | **0** | 7,952 / 11,480 |
| 20 | 38.7 / 54.8 | 554 / 580 | 7,002 / 3,735 | 17 / 25 | 13 | 2,405/2,550 | **0** | 9,060 / 13,103 |
| 21 | 31.8 / 54.8 | 541 / 580 | 7,929 / 3,735 | 15 / 25 | 11 | 2,285/2,450 | **0** | 10,077 / 14,355 |
| 22 | 31.8 / 54.8 | 555 / 580 | 9,225 / 3,735 | 13 / 25 | 12 | 1,978 | 85 | 11,732 / 15,961 |
| 23 | 18.1 / 54.8 | 555 / 580 | 9,073 / 3,735 | **7** / 25 | 12 | 1,019 | 755 | 11,959 / 18,896 |
| 24 | 16.6 / 54.8 | 608 / 580 | 7,345 / 3,735 | **4** / 25 | 19 | **0** | 2,870 | 12,853 / 21,686 |
| 26 | 13.8 / 54.8 | 562 / 580 | 8,241 / 3,735 | 3 / 25 | 13 | **0** | 2,619 | 14,566 / 23,783 |
| 28 | 11.7 / 54.8 | 619 / 580 | 4,742 / 3,735 | 2 / 25 | 20 | **0** | 2,896 | 18,782 / 28,876 |
| 30 | 11.8 / 54.8 | 549 / 580 | 5,615 / 3,735 | 2 / 25 | 14 | **0** | 2,580 | 19,832 / 31,593 |
| 32 | 82.4 / 54.8 | 312 / 580 | 5,336 / 3,735 | 2 / 25 | 7 | 213 | 1,624 | 21,031 / 37,894 |
| 33 | 9.6 / 54.8 | 288 / 580 | 3,338 / 3,735 | 2 / 25 | 3 | 1,002 | 1,525 | 21,301 / 41,064 |

Notes on the table:
- The 102.7 at 19:00 and the 82.4 at 32:00 are one-minute spikes, which look like reclaim.
- `[ANV-CHECK]`:
  - energy STALL at 1-2, 13-15 and 19-21;
  - metal WASTE at 9:00;
  - **metal STALL every minute 24-31** (bank 0, energy 2,600-2,900 banked);
  - energy WASTE at 33.
- Labs:
  - Bot Labs at 0:20, 9:57, 10:36, 10:55, 11:32 and 17:03 (`[ANV] built armlab t=20s/597s/636s/655s/692s/1023s`);
  - a Hovercraft Platform at 17:52;
  - six labs from 18:00 to 30:00 (`tech lab=6/0/0`);
  - no advanced lab all game.
- Composition (`[ANV] built`): 230 Pawns, 28 Warriors, 15 Hammers, 15 Anacondas (hover tanks), 12 Ticks, 1 Rocketeer.
  The builders were 63 Construction Bots and 7 Construction Hovers. 65 extractors were built and 28 light laser towers.

### Opening (0:00-3:00): lab first, the opposite error from gate04

- **0:01: the lab first**:
  - `[ANV-ORDER] f=1 u=16424 lab@1520,3680 first: the others wait least after it`;
  - order `lab(v=1642) > mex@1256,3704(v=4011) > mex@1176,3336`;
  - Bot Lab done at 0:20, extractors at 0:35 and 1:15, first Construction Bot at 1:31, Solars at 1:30, 1:45, 2:00.
- vs_winners, largest gaps:
  - `lab_s ours 20, winners 77` (gap 4.65 spreads);
  - `mex_before_lab 0 vs 3`, `energy_before_lab 0 vs 2`;
  - `2:00 m_bank 95 vs 190` (gap 5.59);
  - extractors 3 vs 5-7 at 3-5 min.
- The players build 3 extractors and 2 energy buildings, then the lab at 77 s. gate02-04 built 1 extractor before a lab
  at 55 s. This build builds 0, with the lab at 20 s. The commander's order search gives a different answer each build;
  neither is the players' pattern. The first-minute metal income is 2.0 against their 8.9.
- Builders were better than gate04: 2 at 2:00 and 5 at 5:00 (players 2 and 6; gate04 1 and 2). The first armed unit came
  at 92 s, against the players' 85-110 s. It was a Rocketeer (armrock), sent at once to scout.

### Swing: below the players on both from 3:00

swing.py reports the first minute under the players' median, two minutes running:
- metal income, energy income and extractors from 1:00;
- army from 2:00;
- `below the players on both from 3:00`, the same minute as gate03 and gate04.

The decisions before it: lab first with no extractor, then 2 extractors by 2:00 against the players' 3.

### 3:00-12:00: a small army and a slow expansion

- Army 735 at 7:00 and 951 at 8:00, against the players' 1,822 and 2,843. This is the largest army gap of the game.
  - Builders (7 by 7:00) and extractors (8-11) went up instead. gate04 had the opposite: 2 builders and a bigger army.
  - Metal income stayed at 50-85% of the players'.
- **9:00: metal store full** (1,848/1,850, `[ANV-CHECK] metal=WASTE`) with 9 builders and one lab. Four more Bot Labs went
  up at 9:57-11:32 to spend it.
- An early attack at 5:49, `attack (7616,2016) n=8 ours=1473 enemy=198`, and one at 10:09 on `(4347,2097) n=26 ours=3601
  enemy=4773`. Little was traded either way: killed 129 → 172, lost 596 → 929 at 6:00-10:00.

### 12:00-17:00: the base held this time, and the army traded

- BARb's push came in at 11:42-14:00: Grunts (corak), Thuds, Storms and Garpikes at (1100-2400, 2000-3300). Extractors fell
  17 → 11 at 13:00, and energy stalled (bank 62 → 2 at 13-15).
- Labs fell 5 → 4. The base held: unlike gate04 (labs 4 → 2, energy 499 → 105), energy income stayed at 450-575.
- Army 3,465 → 6,397 (above the players' median from 13:00). Killed 1,075 → 2,745 and lost 3,142 → 6,013 at 13-16.
- **16:39-17:00: the best trade of our gate games**: `attack (7699,1696) n=59 ours=12058 enemy=3136`. Killed 2,745 → 6,781
  and lost 6,013 → 8,273 in one minute; BARb's army fell 4,554 → 2,234.

### 17:00-24:00: the army attacked mid-map while Grunt raids took every extractor

- From 16:39 to 24:00 the army was in `attack` (`[ANV-CHECK] attack=50-63` units) with 40-56 units, `ours=9,000-15,000
  enemy=4,400-6,800`.
- The target flipped every 1-3 s between their supposed base (7699,1696) and mid-map points (3100-4900, 2100-2800). At
  21:00-21:16 there were 13 changes:
  - (4282,2702) → (3866,2833) → (3453,2438) → (4197,2707) → (4319,2684) → (4480,2720) → (3453,2438) → (7699,1696) → ...
  - So the army stood in the middle of the map. Killed 7,758 → 12,853 and lost 10,194 → 21,686 at 18-24.
- Meanwhile Grunt packs (6-10 corak) raided our half: north at (1150-2350, 1700-2050) and south at (1550-2950,
  5300-5520) (`[ANV-FOES] f=39600-43200`).
  - **Extractors fell 18 (19:00) → 13 (22:00) → 7 (23:00) → 4 (24:00) → 2 (28:00)** and never came back.
  - BARb's metal income rose 61 → 102 over the same minutes. It reached its advanced lab at 19:00.
- In the replays a player with a 2:1 army against a raided base either ends the game with the army or sends part of it
  home. Ours did neither: the attack never reached their real base (6899,684); the scouts never found it, see Sight gaps.

### 24:00-33:53: no metal, an army of tier 1 against tier 2-3

- **Metal STALL every minute 24-31.** Income was 10-17 with 2-4 extractors, and 13-20 builders. Energy sat full at
  2,600-2,900.
- Constructors kept picking extractors 94-219 s away (`mex:armmex@1336,5272 v=10114 t=94`, `@3784,4200 t=151`) and died on
  the way (871 `[ANV-PLAN] stale: a building or builder lost`, 63 constructors built).
- BARb: tier 2 from 19:00 (army tier 2 of 600 at 20:00, 9,320 at 30:00), tier 3 at 30:00, static 39k → 104k.
  Its Necros (cornecro) also resurrected our wrecks: Pawns, Warriors, Hammers, Anacondas and a Tick appear in
  `[ANV-FOES]` from about 20:00 (137 Pawn sightings).
- 30:00-33:53: labs 5 → 2 → 0, builders 14 → 3, army 5,615 → 3,338. The commander stayed home and died there to a
  Karganeth at 33:5x (`[ANV-SAFE] f=61005 armcom leave at (1401,3674) to (1377,3694) hp=8 dps_in=1832 ... [corkarg#2683:917@269
  armham#21577:60@320]`). The "armham" is a resurrected Hammer.
- Our D-gun fired 4 times (gate04: 0), all at f=57015-59430:
  - a resurrected Warrior (`armwar#22516`, twice);
  - a Morty;
  - a resurrected Anaconda.

## 2. Decisions

- **`[ANV-AIM]`**: 2,368 picks (gate04: 233). Targets: Storm 708, Grunt 693, Thud 499, Sumo 62, Necro 61, resurrected
  Warriors 59 and Pawns 59, Can 46. A Necro (61 picks) was a sound target, since it turned our wrecks into their army.
- **`[ANV-PICK]`**: 1,737 picks; the commander made 478 of them.
- **`[ANV-ARMY]`**: 1,904 lines:
  - 330 `attack` lines, almost all at 16:39-24:00;
  - `[ANV-CHECK]` modes: defend through 16:00, attack at 17-18 and 21-24, defend at 19-20 and 25-33.
- **`[ANV-TIME]`**:
  - AI time per game minute: 66-241 ms up to 5:00, 1.5-1.8 s at 10-11, **3.2-5.4 s from 12:00 to 31:00**;
  - the builders part is 2.0-4.7 s of that (`builders=4650` of 5,352 at 28:00).
- **`[ANV-SEARCH]`** (job searches per minute, by how they ended):
  - 1-17 a minute up to 6:00, 39-93 at 7-13, **83-217 at 14-31**;
  - most are `job`, i.e. a constructor taking a new job: 5-13 a minute for one constructor late in the game, while its
    plans went stale on every loss (below);
  - the commander's searches are `help`/`helping` (nothing positive, so it went to assist).

### Attack-move: none

- No `fight_to` caller in the code: `game.rs:1284` defines it, and `rg "\.fight_to\("` over `core-rs/src` finds nothing.
- The army's modes are `attack`, `defend`, `retreat`, `intercept` and `raid`; the commander's are `fight`, `hold` and
  `leave` (moves).
- The tape doesn't record orders (`[ANV-ASK-ALL]` counts commands only on replay), so this rests on the code and the logs.

## 3. Querytardation

- **The commander's re-pick loop is back in a new form.** It stayed home all game (within 800 of its start, unlike gate04's
  14 minutes parked 3,500 out). But its `[ANV-PICK]` count per minute was:
  - 2-13 up to 26:00;
  - **88 at 27:00 and 120 at 29:00** (one every 15 frames), 24 at 28, 11-17 at 30-32.
  - Its `[ANV-SEARCH]` at those minutes: `armcom#16424=90(help:88...)` and `armcom#16424=120(help:120)`. Every search ended
    in `help`: every option negative, the same list each time.
  - Example: `f=52111 ... nosite=armfmkr,armfrad,armllt,armmakr,armsolar,armtl,armwin | lab:armhp@1152,3472 v=-130720 t=102
    [... com_risk=130007 ...] | lab:armvp v=-128288 [com_risk=127457] | tower:armdl v=-229689 | mex:armmex@5864,5560
    v=-383942 | radar v=-313843`.
  - **The commander-risk term (125k-140k) outweighs every job.** Its own position, the store (empty), the energy (full) and
    the sites didn't change between picks. A search repeated with nothing changed, 120 times a minute: the gate04 symptom
    with a new cause. In gate04 the cause was walk time from a far corner; here it is `com_risk` at home.
  - Also: no Solar or Wind site was found anywhere (`nosite=...armsolar,armwin`).
- **Every loss anywhere makes every builder's plan stale.** There were 1,031 `[ANV-PLAN] stale` lines, 871 of them `a
  building or builder lost` (econ.rs:1073; econ.rs:168: "a building or builder lost since, and every plan is weighed
  again").
  - Per minute: 2-15 up to 13:00, 35-46 at 14-16, **51-77 at 22-31**.
  - Each one sends a builder into a new search whether or not the loss touched its plan. One Grunt killing one far
    extractor replans 10-20 constructors.
  - This is the main source of the 83-217 searches a minute late in the game. A candidate fix: stale only when the lost
    unit is in the plan, on its path, or changes the plan's economy class.
- `[ANV-ASK]`/`[ANV-ASK-AGAIN]` are replay-only lines (gate05 note). Run `decide runs/gate06/g00 --check` on this tape for
  the per-minute engine questions.

## 4. Frames over 33 ms: 461, all in the builders' job search

With the frame cap gone, `[ANV-TIME] over=` adds up to **461 frames over 33 ms**:
- one minute (gate04 had 4 such minutes; it ran the old build, with the cap);
- 6 at 10:00, 15 at 11:00, **40 at 12:00**;
- 4-33 a minute from 12:00 to the end;
- in the first ten minutes, 1-4 at 1:00, 4:00, 6:00 and 7:00.

Every worst frame was in the builders part (`worst_parts=0/0/N/0/0`), inside one `jobs`/`options` call. The worst:
- **171 ms at 14:00** (f=23536):
  - `jobs=169/1`, `options=168/1`, `site=83/50`, `other=80/10`, `lab.cv=40/17`, `cv.mexloop=39/17`;
  - **`cv.hold=39/857`**, `cv.hold_miss=39/152`, `tower.raid=36/429`;
  - the same lab-constructor held-spot loop as gate04's 188 ms at 15:00 (`cv.hold=186/101`).
- **138 ms at 27:00**: `tower=101/9`, **`tower.setup=93/6`, `raid_paths=93/6`, `raid_paths.miss=93/32`**: tower placement
  walking raid paths.
- 122 ms at 11:00 and 112 ms at 12:00: `site=74-76/91`, `lab.site=42-44/12`.
- 123 ms at 26:00 and 118 ms at 25:00: `plans=60/1`, `plans.eval=58/270`, `plans.sim=49/270` (the order search simulating
  270 orders).
- 116 ms at 24:00, 104 ms at 30:00 and 102 ms at 23:00 and 29:00: `site=57-61/96-121`, `lab.site=22-24/20`.

`perf_check` would fail this game. The cap hid one long search per pick, and these are its parts:
- the lab-constructor held-spot loop;
- tower raid paths;
- the lab site search;
- the order simulation.

## 5. Does the army still flip? (12-16 min, against gate04)

Target or mode changes in `[ANV-ARMY]` per minute (a line that isn't `kept` and differs from the one before), from
`flip.py` over both infologs:

| | 12 | 13 | 14 | 15 | 12-16 total | of them, mode changes |
|---|---|---|---|---|---|---|
| gate04 | 9 | 20 | 9 | 6 | 44 | 26 |
| gate06 | 15 | 14 | 9 | 9 | 47 | 14 |

- **Still flipping, as often as in gate04.** gate04's 1,700-apart pair ((2976,1888) ↔ (3472,3520)) is gone. The defend
  target now jumps among seven points, from 600 to 3,000 apart:
  - (2432,3744), (2000,3296) and (1184,3344), all near home;
  - (544,4544), (624,5328), (4240,5840) and (848,544), far out.
  - Example: 12:29 (544,4544) n=10 → 12:33 (2432,3744) n=18 → 12:37 (544,4544) n=8 → 12:40 (624,5328) n=11 → 12:43
    (2432,3744) → 12:45 (4240,5840) n=8 → 12:46 (2432,3744) → 12:48 (4240,5840) → 12:49 (624,5328).
  - n swings 34 → 8 → 5 → 33 within seconds. The army splits as before.
  - Fewer of the changes were mode changes (14 vs 26): fewer retreat/defend swaps.
- 14:33: `attack (2832,4195) n=71 ours=11017 enemy=10684`, then one second later `attack (2758,4172) n=17`, then `defend
  (2432,3744) n=9`: a 71-unit decision that fell apart in 2 s.
- Later in the game it is worse: 20-50 changes a minute at 20-31, with **50 at 29:00**. Attack targets alternated between
  their base and mid-map points every 1-3 s (§1, 17:00-24:00).
- The splash fix (d7ecb67) did not stop the flip: whatever weighed the two points close in gate04, the defend and attack
  targets still have no hold. To keep a point, the alternative must be better by more than the value can move between looks.

## 6. Metal full with no energy

- 13:00-15:00: metal 1,971/2,050 → 1,426 with energy 62 → 2 (energy STALL).
- **19:00-21:00: metal 2,552/2,625, 2,405/2,550, 2,285/2,450 with energy 0/3,300** (energy STALL, income 541-568). Three
  minutes of a near-full metal store and no energy. gate04 had 15 minutes of it.
- From 24:00 the reverse: metal 0, energy 2,600-2,900 banked, with 6 converters (`conv=6/0`) idle for want of the energy
  share. The extractors were lost, so energy had nothing to buy. The converters could have run on that energy.

## 7. Sight gaps

Truth: `[HARNESS] stats` for team 1 (army_m, static_m). Known: `enemyArmyKnown` in `[ANV-CHECK]`. `[ANV-ARMY]` `enemy=` is
in the Brain's own value, with the unseen part in brackets.

| min | enemy army known / true | `[ANV-ARMY]` enemy (unseen) | their static true | their labs (true) |
|---|---|---|---|---|
| 3 | 293 / 172 | 327 (0) | 1,620 | 1 |
| 6 | 853 / 1,264 | 1,842 (238) | 3,110 | 1 |
| 9 | 1,221 / 2,669 | 3,136 (277) | 5,441 | 1 |
| 12 | 3,715 / 3,661 | 9,109 (978) | 10,056 | 1 |
| 15 | 3,511 / 4,221 | 9,116 (1,148) | 15,946 | 1 |
| 18 | 1,632 / 2,847 | 4,457 (754) | 19,496 | 1 |
| 21 | 2,495 / 4,298 | 5,755 (861) | 28,861 | 1/1 (T2 from 19:00) |
| 24 | 4,167 / 7,013 | 8,895 (1,414) | 39,101 | 1/1 |
| 27 | 3,145 / 6,442 | 6,478 (1,214) | 58,625 | 1/1 |
| 30 | 6,987 / 12,197 | 15,387 (3,116) | 79,540 | 1/1/1 (T3) |
| 33 | 12,839 / 30,222 | 20,767 (0) | 103,520 | 1/1/1 |

- **Their start was never found.**
  - `[ANV-THEIRSTART] likeliest (6626,3262)`, truth (6899,684), 2,590 off, as in gate03/04.
  - Every one of 39 scout sends logged `bases=0/1`. The scouts searched along x=6626 ((6626,2682), (6626,2248),
    (6626,3262), (6626,1958), (6626,4858)) and (8076,6018). None looked at (6899,684).
  - From 30:00 they were sent to (8076,72) and died on our side of the map. 33 scouts ended `dead`.
  - gate04 found the base at 2:58 by luck of the route.
  - Class: **inferable by a player** (the start box, where their first raiders came from, the side their extractors were
    on). The army attacked a guessed (7699,1696) all of 16:39-24:00.
- **Their tier 2 (advanced lab at 19:00) and tier 3 (30:00).** The first tier-2 units appear in `[ANV-FOES]`: Can at 23:00,
  Morty at 25:00, Sumo at 26:00, Hercules (corhrk) at 29:00. The Karganeth that killed the commander was first logged at
  33:5x. Class: **in a player's sight when met**. We met them 4-7 minutes after the lab; there was no tech scouting. We
  never changed tier.
- **Their static** (28,861 at 21:00, 103,520 at 33:00) was never seen. Class: **in a player's sight if scouted**; the
  scouts never got there.
- **Resurrected units.**
  - Necros turned our wrecks into BARb's units, logged as foes by their Armada names (`armpw#4927`, `armwar#22516`,
    `armanac#26231`, `armham#21577`).
  - They are handled correctly: they were aimed at, D-gunned, and counted in `enemyArmyKnown`.
  - Class: **in a player's sight**. No gap, but our wrecks feed their army, and that cost is not in our reclaim weighing.
- 12:00 and 15:00: the `[ANV-ARMY]` enemy value (9,109-9,116) is 2.5x the true army in metal. That is the Brain's value
  unit, not metal, so it is not comparable 1:1; the known metal (3,715 / 3,511) matched the truth well.
- No new script blindness found in the logs.

## 8. Bottom line

- **Loss at 33:53, on the commander's death at home** to a Karganeth.
- Against the 1v1 winners on this map: below on economy and army from 3:00 (as gate03/04), metal income under their median
  every minute except two reclaim spikes.
- The army was above their median from 13:00 to 32:00, and the trade was better than any gate game so far: killed 21,571
  (gate04: 4,728).
- The new build loaded and ran (gate05's crash is fixed). This tape is the first one of f03f16a + 26633d2 + d7ecb67.
- **The three findings that matter most:**
  1. **The army attacked mid-map while the economy was raided to nothing (17:00-24:00).**
     - 40-56 units at 2:1 attacked with a target flipping every 1-3 s between a guessed base (7699,1696) and mid-map points
       (13 changes at 21:00-21:16). They never reached their real base, which was never scouted (`bases=0/1` all game).
     - Meanwhile 6-10-Grunt packs took our extractors 18 → 4 (19:00-24:00).
     - Metal stalled for the rest of the game, against BARb's 100-320 income and tier 2/3.
     - The army's target needs a hold, and the attack needs a real base to go to: scouting is inferable from the start box.
       The raids at home need an answer from part of a 2:1 army.
  2. **461 frames over 33 ms, every one in the builders' job search.** Removing the frame cap exposed them:
     - 171 ms `cv.hold` 857 calls (the gate04 188 ms loop);
     - 138 ms `tower.setup`/`raid_paths`;
     - 112-122 ms `lab.site`/`site`;
     - 118-123 ms `plans.sim` 270.

     Alongside them, two kinds of querytardation:
     - every building or builder lost makes every plan stale (871 replans, 51-77 a minute late);
     - the commander re-picks 120 times a minute with every option negative, because the `com_risk` term (~130k)
       outweighs every job at home (gate04's loop with a new cause).

     `perf_check` fails on this game.
  3. **The army still flips its target (12-16 min: 47 changes against gate04's 44)**, among seven defend points up to 3,000
     apart, with n swinging 34 → 5 → 33. That is fewer mode swaps (14 vs 26), and the base held this time. The splash
     change did not stop the flip; the target choice has no hold.
- Still open from gate02-04:
  - the opening, now lab-first at 20 s with 0 extractors (players: 3 extractors and 2 energy buildings, lab at 77 s);
  - no tier 2 all game, while BARb went T2 at 19:00 and T3 at 30:00;
  - metal full with no energy at 19-21, shorter than gate04's 15 minutes;
  - six Bot Labs and 230 Pawns.
