# Spectator summary: swe304-308 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

The code: swe303's, plus:
- (1) energy converters (armmakr) get a metal yield in the core's builder job value: only the energy surplus, free when the
  bank would overflow within one job window, else priced at pE (`[ANV-CONV]`);
- (2) the commander's risk test values a reclaim/resurrect job at the wreck metal in its area, timed as walk + reclaim
  (bridge `AiReclaimJob`).

Notes: [swe304](swe304.md), [swe305](swe305.md), [swe306](swe306.md), [swe307](swe307.md), [swe308](swe308.md).

No script error and no crash in any game; only the load-time engine/widget errors at f=-1.

## Results
| game | stop | stat at the stop | m_inc ours/BARb | army ours/BARb | extractors ours/BARb | lost before the stop |
|---|---|---|---|---|---|---|
| swe304 | 3:00 | army 265 / 386 | **13.5 / 11.2** | 265 / 386 | 5 / 4 | Rover 105 s (then (1376,5344) 196 s, (2480,2880) 208 s) |
| swe305 | 3:00 | army 330 / 386 | **18.1 / 8.9** | 330 / 386 | **7 / 3** | Rover 102 s only |
| swe306 | 4:00 | damage 0.42 (628 / 862) | 13.5 / 13.5 | **660 / 344** | 5 / 5 | Rover 126 s, (2480,2880) 196 s |
| swe307 | 3:00 | damage 0.02 (11 / 492) | 11.2 / 8.9 | **440 / 258** | 4 / 3 | Rover 95 s, a cancelled frame (then (2480,2880) 182 s, (2896,2944) 184 s) |
| swe308 | 3:00 | damage 0.06 (7 / 104) | 13.5 / 11.2 | **330 / 215** | 5 / 4 | Rover 101 s only |

Against the earlier batches (same map, same factions):
| batch | stops | extractors at the stop (ours/BARb) | incomes at the stop (ours/BARb) | armies at the stop |
|---|---|---|---|---|
| swe298-302 | 3:00, 3:00, 4:00, 4:00, 3:00 | 4/5, 6/4, 4/7, 5/6, 6/4 | 11.2/13.5, 15.8/6.6, 11.2/18.1, 13.5/15.8, 15.8/11.2 | 361/172, 440/129, 550/215, 581/387, 330/215 |
| **swe304-308** | 3:00, 3:00, 4:00, 3:00, 3:00 | 5/4, 7/3, 5/5, 4/3, 5/4 | 13.5/11.2, 18.1/8.9, 13.5/13.5, 11.2/8.9, 13.5/11.2 | 265/386, 330/386, 660/344, 440/258, 330/215 |

- Mean stop 3:12 (swe298-302: 3:24). **Income at or above BARb's at the stop in 5 of 5** (2 of 5 in swe298-302);
  extractors ahead in 4 of 5. Army ahead in 3 of 5.
- BARb went vehicles in swe304-305 (Incisors, Rascals) and bots in swe306-308 (Grunts).
- **Three of the five stops are on tiny totals while we led**: swe305 (army 17% over in one sample, income 2x ours),
  swe307 (503 damage in all, one Grunt), swe308 (111 damage in all: the scout Rover). As in swe299/302, the swing rule
  reads a single scout or a single Grunt as "outplayed".

`vs_winners.py` over the batch (`runs/vs_winners_304-308.txt`). The largest gaps:
- `1:00 army 31 vs 0 (gap 31000000)`: a division by a zero spread (the winners have no army at 1:00; our 31 is the scout
  Rover). An artefact of the tool, not a gap;
- energy income at 1:00: 50 vs 78 (gap 1.65);
- metal income at 2:00: 6.6 vs 8.0 (1.17);
- **metal income at 4:00: 13.5 vs 19.1 (1.10)**, **extractors at 4:00: 5 vs 9 (1.00)** (one game, swe306);
- extractors and energy before the lab: 2 vs 3 and 1 vs 3;
- builders at 2:00 2 vs 3 and 3:00 3 vs 5; army at 2:00 0 vs 86 (median).
- At 3:00 we sit inside the winners' range on income (13.5 vs 12.6 median), extractors (5 vs 6) and army (330 vs 364).

## Did the changes act?
- **(1) Converters: never evaluated, in any game.** 0 `[ANV-CONV]` lines, no type 12 in any `[ANV-PICK]` list, 0 armmakr
  built.
  - The case did come up: the E bank sat at the cap at 3:00 in all 5 games (1363-1446 of 1400-1450), and metal was empty
    with energy full in swe307 (`M 16/1300 E 1446/1450`) and swe308 (`f=3972 ... M 0/1200 E 1397/1400`, `metal=STALL` at
    2:00).
  - **Why: a BARb gate in front of the new value.** `CEconomyManager::UpdateMetalTasks`
    (`ref/circuitai/src/circuit/module/EconomyManager.cpp` ~1100-1150) returns an extractor task whenever a spot is
    buildable, and queues a converter only after that (and only if `IsEnergyFull() && !IsMetalFull()`). With open spots
    all over the map in the first minutes, no converter job ever exists, so the yield in `BuilderManager.cpp:620-642`
    is never computed. In swe303 the first `12:armmakr` appeared at f=19349 (10:45).
  - "Not built while energy is short": trivially true (none built).
  - To test the value, the converter has to be offered next to the extractor and let the builders' metric choose, like
    the energy tasks already are (`UpdateEnergyTasks` before the extractor branch).
- **(2) Commander reclaim risk: never tested.** `reclaimOrders=0` in all 5 games, wrecks 1-4 (7-98 metal). The commander
  survived every game (no `ANV-DEAD ... armcom`); farthest 1334-1504 from base at 150-180 s (far extractors).
- **Side findings on the commander (not from this change):**
  - **A redirect loop on far extractors**: 13 `CommRedirect` in 8-9 s in swe307 (f=5060-5320) and swe308 (f=4942-5188),
    `armmex gain ~780 < risk ~4900 (danger 0.0 cover 10.5-12.5)`, the commander re-picking the same extractor every
    0.5-0.8 s between them. The same line was in swe293 (`gain 692 < risk 5015 (danger 0.0 ...)`), so it is older than
    this batch. A ~4900 risk at danger 0.0 is the term to read.
  - **CommDefend across the map**: in swe304 (`-> corfav at (6170,1116)`), swe306 (`-> corak at (5420,1755)`) and swe307
    (`-> corak at (5727,1445)`) the commander was sent at the unit that killed the scout Rover, 4500-6000 away; each
    stopped 1-2 s later.

## Other observations
- **The scout Rover dies in every game, 95-126 s, in or near BARb's base** (to the commander in swe304/305, to Grunts in
  306-308). After it, `seen last minute 0.06-0.10 of the map`, no radar in 4 of 5 games, and `enemyArmyKnown` stays at
  the 2:00 value (146 vs 386 in swe304/305; 43 vs 258 in swe307; 0 at 4:00 in swe306 with ~8 Grunts alive).
- **"Raiders due" still 11-12.5** (swe307, f=4500-4830, while BARb had 2-3 Grunts) and the home value still jumps
  `331 .. 1076` second to second: the `RaidExists` overcount of swe298-302 is unchanged.
- **The far extractor (2480,2880) died in 3 of 5 games at 182-208 s**, (1376,5344) in 1, each to one raider, with the
  army's op 1-6 s late (swe306 `f=5850 op enemy 30654` and the death at f=5882; swe307 op at f=5280, deaths at
  f=5466/5527).
- **swe304's lab chose Rovers as fighters** against Incisors (`armfav as fighter (value 820 per metal 22.61 ...)`): 6
  Rovers and 2 Flashes by 200 s, the only game where army fell behind on composition.
- Army gap at 2:00: 0 in swe304/305/308 (winners 86-107): Rover, 2 constructors, then the first fighter at 139-150 s.
- Squads of 1-2 at 180 s in every game; `attack=0 raid=0` at ratio 3.5-7.1.

## Main finding for the next change
1. **The converter value cannot act until a converter is offered.** Queue a converter job beside the extractor jobs
   whenever energy would overflow (the same test the value already makes) and let the builder metric compare them; the
   metal-empty, energy-full windows of swe307/308 are where it should first show.
2. **The swing stop needs a floor of evidence**: three stops this batch (and two in swe298-302) came from totals below
   one unit's cost or from one sample, while we led income and army. That is a `tools/swing.py` question for the owner's
   rule, flagged again.
3. Unchanged from swe298-302: one enemy-army estimate that is right in size (`RaidExists` and `enemyArmyKnown`), and the
   scouting after the Rover dies, so the far extractors get defended before the first raider arrives.
