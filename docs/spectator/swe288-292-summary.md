# Summary: swe288-292 - picket posts by the square law

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1284,3720) in every game.
- Code: working tree on 66c1c96 with `brain.as` modified (`Pickets`: `PicketHolds` = 1 if the picket is the stronger, else
  0; `PicketCost` = its cost when weaker, (E/S)^2 of it when stronger; seen raider strengths summed per site; a post
  against seen raiders only if the picket arrives before the first of them has the extractor dead, `seenT`; the ledger
  term set against max(modelled raid, seen raiders)).
- Notes: [swe288](swe288.md), [swe289](swe289.md), [swe290](swe290.md), [swe291](swe291.md), [swe292](swe292.md).
  Against the winners: `runs/vs_winners_288-292.txt`.
- No crash, no script error. Only the load-time `Stacktrace (load)` at f=-1 appears.

## Stops
| game | stop | stat | metal income | army | extractors | note |
|---|---|---|---|---|---|---|
| swe288 | 3:00 | damage share 0.09 vs 0.91 | 13.5 vs 13.5 | 220 vs 172 | 5 vs 5 | 118 damage in all; (2480,2880) lost at 190 s while the 2 Flashes chased another Grunt |
| swe289 | 3:00 | damage share 0.27 vs 0.73 | **15.8 vs 11.2** | 220 vs 172 | **6 vs 4** | 138 damage in all: the scout Rover only |
| swe290 | 3:00 | army 186 vs 386 | 13.5 vs 13.5 | 186 vs 386 | 5 vs 5 | BARb vehicle opening; we made 8 Rovers, no Flash |
| swe291 | 3:00 | kill share 0.50 vs 1.00 | **15.8 vs 11.2** | 220 vs 215 | **6 vs 4** | one kill each; Flashes on a raid when (2480,2880) died at 189 s |
| swe292 | **5:00** | metal income 13.5 vs 18.1 | 13.5 vs 18.1 (15.8 vs 11.2 at 3:00) | **990 vs 430** | 5 vs 7 | 3 extractors lost at 191-199 s; 2.3x army unused |

Previous batch, swe283-287: stops 4:00, 6:00, 3:00, 3:00, 3:00; extractors at the stop 5/11/5/4/6 vs 5/9/5/5/5.
This batch: 3:00, 3:00, 3:00, 3:00, 5:00; extractors 5/6/5/6/5 vs 5/4/5/4/7. Four games stopped at 3:00 (three in
283-287). Three of the 3:00 stops were on tiny totals (damage 118 and 138; one kill each) while level or ahead on
income, extractors and army - the stop rule, not the play, ended them. The scout Rover dies at 95-105 s in four games
(swe292's lived to 295 s).

Against the winners (`vs_winners.py`, same as 283-287): energy 50 vs 78 at 1:00; energy before the lab 1 vs 3;
extractors 2 vs 3 at 2:00; builders 3 vs 5 at 3:00; in swe292 extractors 4 vs 9 at 4:00 and 5 vs 12 at 5:00. The opener
is unchanged (lab 55-56 s, 3rd extractor 121-127 s against the winners' 31-52 s).

## Did the change act?
| question | 288 | 289 | 290 | 291 | 292 | verdict |
|---|---|---|---|---|---|---|
| win values 0 or 1 (never 0.48) | 11 posts, all 1.00 | 23, all 1.00 | **0 posts** | 4, all 1.00 | 86, all 1.00 | **yes, no fractional win** (swe284 had 0.48 and 0.64). But 123 of 124 posts are on the ledger term (`losses there 0`) against the one-raider model, which a Flash always beats: the square law reads 1 there by construction |
| win 0 keeps weak units home | - | - | **6-8 Rovers never posted** (in 283-287 Rovers were posted at 1.00) | - | - | **acts** in the one game where the free units were weaker than the modelled raider |
| lone posts against raider pairs | none | none | none | none | none (2 Grunts seen, no post valued on them) | the seen-raider term (`seenLoss`) never decided a post: raiders are seen ~200 from the extractor, when `seenT` has already run out |
| extractors at picket sites | (2480,2880): post left 27 s before | none lost by the stop | none | (2480,2880): no post ever | (2480,2880): post left 2 s after it came, 17 s before; (1376,5344) posted 20 s before | **still dying at or near picket sites**, now because the post is moved, not because it loses |
| pickets lost | 0 | 0 | 0 | 0 | 0 | no picket died (5 Flashes and 3 Rovers died in 283-287) |
| army answers as a group | 2 units, wrong Grunt, killed 0 | no op | held home, squad of 5 | recalled from a raid 4.6 s before the loss | 4 units then 6, both "target gone", killed 43 | groups form, after the loss, and chase single Grunts that walk away |
| post churn | ~4/min | ~24/min (2 Flashes) | 0 | ~3/min | **~38/min at 4:00** (3-4 Flashes) | still re-posted every 1-3 s between sites 600-1940 apart |

Carry-over:
- Builder re-pick: 2, 1, 3, 1, 3 `picks again`, no loop.
- CPU: `[ANV-CPU]` mean 0.45-0.73 ms, max 25-44 ms in play (the load-time f=1800 max ~200 ms from `Opening::Update`, as
  before); the 109 ms spike of swe284 did not recur (swe292 to 5:00, 29 units: max 25.5 ms; Radar 231 ms/min the heaviest).
- Radar: 1, 1, 0, 1 (by the Flash), 1 built.
- Towers: LLT only (1, 0, 1, 0, 4); armbeamer/armhlt never picked. swe292's four LLTs all came after its three losses.
- Idle builders 0 and no metal/energy waste in all five.

## Findings, ranked
1. **The same two extractors die to the first Grunts at the same time every game.** (2480,2880) died at 190 s (288),
   189 s (291), 191 s (292) and was hit at 198 s (289); (1376,5344) at 199 s (292). Over the last 15 games
   (swe279-292) these two sites hold 16 of the 19 extractors lost before 4:00, at 173-237 s (`ANV-DEAD` lines; two of
   the 16 were nanoframes). A
   player who loses the same spot to the same raid twice puts a defender there *before* ~175 s and keeps it there.
   Our pickets are posted only by the one-raider ledger model (all `losses there 0`), then moved away within 2-27 s
   (swe292 `f=5220 armflash -> (2480,2880)`, `f=5280 armflash -> (2896,2944)`; extractor dead at f=5753). Next change:
   a post holds while the raid it was posted for is due (the opener's raid model gives the arrival time; measured
   losses give the site), so the re-post churn (up to ~38/min) stops; and the raid model should carry the raiders
   BARb's lab has made by then (4 Grunts by 3:00 in every bot game, `armyM 172`), not one.
2. **Leads are not used**: swe292 had army 801 vs 301 at 4:00 and 990 vs 430 at 5:00, `attack=0 raid=0` every minute,
   while constructors stayed at 3 (BARb 5) and extractors fell to 4-5 (winners 9-12). Same as swe284.
3. **The stop rule ends games on tiny totals** (288: 118 damage; 289: 138, all the scout Rover; 291: one kill each),
   each while level or ahead on income/army/extractors.
4. **Against a vehicle opening (swe290) the lab made only Rovers** and ended at half BARb's army metal (186 vs 386).
5. **Logging gap**: rejected picket candidates are not logged, so `PicketHolds` = 0 can be read only from the absence of
   posts (swe290). Log the best rejected site per unit (V, win, cost) once per decision.
