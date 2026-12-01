# Summary swe349-353 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe344-348's, plus: the commander's extractor window is its own window less the constructors' whole-schedule
loss (BuilderManager.cpp ~834-1039: the crew is the standing constructors, those in production and one per build
period from every plant to H; `lost=(schedule(-1)-schedule(target))*yield/inc[target]`, `window=max(0, window -
lost/yield)`), shown in `[ANV-MEXVAL] ... window N`. Expected: builders choose extractors over towers, nano turrets
and converters.

Start (1283,3720) vs (6899,684) and the opener (armmex 9 s, armmex 23 s, armsolar 34 s, armvp 55 s) were the same in
every game. BARb opened a **bot lab** (Grunts) in all five. Their lab entered our sight in two (swe349 at 138 s,
swe352 at 133 s, both `RAIDOBS ... rate 0.04/s (model 0.12/s)`).
Notes: [swe349](swe349.md), [swe350](swe350.md), [swe351](swe351.md), [swe352](swe352.md), [swe353](swe353.md).

## Results
| game | stop | stat at stop | income ours/BARb | mex | army | real? |
|---|---|---|---|---|---|---|
| swe349 | 5:00 | metal income | 18.1 / 24.9 | 7 / 10 | 586 / 648 | **real**: income flat 13.5 from 3:00 to 4:00; tower, radars, advanced solars, nanos instead of extractors |
| swe350 | 3:00 | metal income | 11.2 / 13.5 | 4 / 5 | 366 / 215 | partly: army 1.7x theirs, 2 builders vs 4; commander and constructor on tower+radar at 144-165 s |
| swe351 | 7:00 | damage share 0.09 | 34.1 / 27.2 | 14 / 11 | - | **real on the army**: killed 0, lost 487 (8 extractors); economy ahead |
| swe352 | 6:00 | damage share 0.19 | 24.9 / 22.7 | 10 / 9 | 885 / 863 | **real on the army**: 1 kill in 6 min, 3 extractors to single Grunts; economy ahead |
| swe353 | 6:00 | damage share 0.39 | 18.1 / 18.1 | 7 / 7 | 445 / 1391 | **real**: BARb army tripled 5:00-6:00, ours flat at 476 from 4:00; metal stall with energy wasted |

## Measures
| measure | 349 | 350 | 351 | 352 | 353 | winners |
|---|---|---|---|---|---|---|
| builders 3:00 / 4:00 / 5:00 | 2 / 3 / 5 | 2 / - / - | 3 / 4 / 6 | 2 / 3 / 5 | 2 / 4 / 5 | 5 / 6 / 7 |
| extractors 3:00 / 4:00 / 5:00 | 5 / 5 / 7 | 4 / - / - | 4 / 4 / 8 | 6 / 7 / 9 | 5 / 5 / 4 | 6 / 9 / 12 |
| income ours / BARb at 4:00 | 13.5 / 20.4 | - | 11.2 / 16.9 | 18.1 / 11.2 | 13.5 / 13.5 | 19.1 |
| commander's first non-extractor (s, value vs armmex) | llt 144 (7.5 vs 138) | llt 144 (6.4 vs 151) | converter 126 | converter 127 (120 vs 166), llt 143 (20.7 vs 111) | llt 143 (8.5 vs 125) | |
| towers + radars before 4:00 (all builders) | 3 | 4 | several (0.86-3.3 vs 26-99) | 4 | 9 | |
| extractors lost to single raiders before stop | 2 (216, 218 s) | 0 | 8 (159-412 s) | 3 (194, 292, 349 s) | 2 (168, 289 s) | |
| kills (metal) at stop | 86 | 0 | 0 | 43 | 174 | |
| `ANV-PICKET` reassignments | - | - | 122 | 20 | 51 | |
| solars/advanced solars placed with energy >= 70% full | yes (282-295 s) | - | - | yes (260-296 s) | yes (197-290 s) | |
| `enemyArmyKnown` vs truth at 5:00 | - | - | - | 86 vs 734 | 43 vs 594 | |

## Mechanisms
- **The window acts and is not overstated.** Commander `build 6` lines: far spots keep 140-350 s (swe352 f=4641 travel
  51 window 347, swe353 f=4476 travel 66 window 171); near spots drop to the head start (swe352 f=3211 travel 18 window
  53) and late ones to 0-3 (swe352 f=8369, swe353 f=8153). If anything the window is **understated**: the crew counts
  one constructor per build period from the lab to H, while the lab alternated constructors with Rovers/Flashes
  (swe352: 6 constructors in 6 minutes; swe353: 5).
- **It did not change the picks.** The extractor still lost to towers (0.86-21), radars (5.5-15.6), advanced solars
  (18-25) and solars (6-24 builder-ms per metal) against extractors at 23-500. The window is not what keeps builders
  off extractors; the tower/radar values under raids and the energy planner's `ePlanned` (390-477 vs `eInc` 160-226,
  real pull 124-203, swe352 f=7801-8861) are.

## vs_winners (runs/vs_winners_349-353.txt)
| measure | ours (med) | winners (med) | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 3:00 builders | 2 | 5 | 1.50 |
| 2:00 m_bank | 0 | 245 | 1.28 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 4:00 m_inc | 13.5 | 19.1 | 1.10 |
| 1:00 m_inc, mex_before_lab (2 vs 3), energy_before_lab (1 vs 3) | | | 1.00 |
Army at 3:00 (366 vs 364) and 4:00 (571 vs 602) is at the winners' level; builders, extractors and income are not.

## Top problems
1. **Towers, radars and energy beat extractors in the picks.** Every game's commander left extractors at 126-144 s for
   a converter or tower (values 0.86-20.7 vs extractors 111-166); constructors built radars at 8.9-15.6 vs 102-569.
   Energy buildings are picked against `ePlanned` while storage is full. This is where the 4:00 income gap (13.5 vs
   19.1) comes from, not the extractor window.
2. **The army does not kill single raiders.** Ops end "target gone" or "pulled back" with 0-43 killed (swe351 0 kills in
   7 min with 122 picket reassignments; swe352 1 kill in 6 min); 15 extractors lost to lone Grunts across the batch.
3. **Few builders, and the enemy army forgotten out of view.** 2 builders at 3:00 in four games (winners 5); the lab
   makes 2-3 Rovers that die at their base. `enemyArmyKnown` 43-86 against 594-1391 at 5:00-6:00 gives `ratio=3.2-6.6`
   with armies level or BARb 3x ahead (swe353): the count of what their lab has made since we saw it is inferable and
   not kept.
