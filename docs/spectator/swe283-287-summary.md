# Summary: swe283-287 - picket raider strengths summed per site, plant sites by tower cover

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1284,3720) in every game.
- Code: working tree on 66c1c96 with `brain.as` modified (`Pickets`: `seenE[] += st`, `seenD[] += dps`), core 0742430c
  (`EconomyManager.cpp`: plant site covered-by-tower first, then build time; no random offset).
- Notes: [swe283](swe283.md), [swe284](swe284.md), [swe285](swe285.md), [swe286](swe286.md), [swe287](swe287.md).
  Against the winners: `runs/vs_winners_283-287.txt`.
- No crash. Only the load-time `Stacktrace (load)` at f=-1 appears.

## Stops
| game | stop | stat | metal income | army | extractors | note |
|---|---|---|---|---|---|---|
| swe283 | 4:00 | damage share 0.28 vs 0.72 | 13.5 vs 13.5 | **581 vs 86** | 5 vs 5 | 3 extractors lost to single Grunts, each at a picket site |
| swe284 | 6:00 | kill share 0.30 vs 0.45 | 22.7 vs 22.7 (27.2 vs 18.1 at 5:00) | 1031 vs 1140 | **11 vs 9** | lead at 5:00 unused; energy stall from a 2nd lab at 340 s |
| swe285 | 3:00 | army 344 vs 386 | 13.5 vs 13.5 | 344 vs 386 | 5 vs 5 | army 0 at 2:00; 1 extractor lost at a picket site |
| swe286 | 3:00 | damage share 0.02 vs 0.98 | 13.5 vs 13.5 | 220 vs 172 | 4 vs 5 | 2 extractors lost to Grunts at picket sites |
| swe287 | 3:00 | damage share 0.15 vs 0.85 | **15.8 vs 13.5** | **440 vs 215** | 6 vs 5 | 119 damage in all: the scout Rover |

Previous batch, swe278-282: stops 3:00, 5:00, 3:00, 3:00, 3:00; extractors at the stop 6/5/5/4/7 vs 5/8/4/5/4.
This batch: 4:00, 6:00, 3:00, 3:00, 3:00; extractors 5/11/5/4/6 vs 5/9/5/5/5. Two games went past 3:00 (one in
swe278-282). swe284 is the longest game of the two batches and the only one with 11 extractors.

**The damage-share stop on small totals is still the commonest end** (283, 286, 287; 287 on 119 damage while ahead on
income, army and extractors). The scout Rover dies at 95-178 s in all five games.

Against the winners (`vs_winners.py`): energy 50 vs 78 at 1:00 and 120 vs 164 at 2:00; energy before the lab 1 vs 3;
extractors 2 vs 3 at 2:00 and 6 vs 9 at 4:00; builders 3 vs 5 at 3:00. The opener is unchanged (lab 56 s, 3rd
extractor 122-140 s against the winners' 31-52 s).

## Which changes visibly acted
| change | 283 | 284 | 285 | 286 | 287 | verdict |
|---|---|---|---|---|---|---|
| 1. picket: summed raider strengths | 44 posts, all win 1.00 | 177 posts: 173 at 1.00, 1 at 0.64, **2 at 0.48** | 24, all 1.00 | 7, all 1.00 | 17, all 1.00 | **acts only in swe284**, the one game with 2-3 Incisors together. There the win share falls (0.48), but the lone Flash is still posted, since its "value in the army" is 0 |
| 1b. extractors at picket sites | **3 of 3 lost at picket sites** | **2 of 2** | **1 of 1** | **2 of 2** | none lost | every extractor lost (8) died at a site with a picket posted 8-131 s before, most at `win 1.00` against one Grunt/Incisor |
| 1c. army answers raids as a group | 1-2 units, after the loss | **5-6 units** at 5:44 (f=10320), after the loss | 3-4 units | 1-2 units | two 1-unit ops at once | groups only once the army is big (284); otherwise ones and twos, and every op ended "target gone" |
| 2. plants by tower cover | no tower at any plant | 10 plants incl. 2 advanced solars after LLTs | no tower | no tower | no tower | **not testable**: every plant goes to one site `(928,3360)` (the offset is gone); tower positions are not logged, so cover can't be checked |
| 3a. raid score | 2 defence ops | raid + pull back | defence op | raid | raid + pull back | acts as before; no unit lost to a tower |
| 3b. builder re-pick | 0 | 5 | 3 | 1 | 2 | acts, no loop |
| 3c. CPU | 78 ms/min | **237 ms/min, spike 109 ms at 6:00** | 86 | 47 | 62 | fine to 5:00; swe284's 6:00 spike (47 units) is the first over 100 ms since swe273 |
| 3d. radar | 1 at a building | 3, the last by the Rover at the front | 0 | **1 at the Flash** (front unit) | 1 at a building | the front-unit site acted in 286 and 284 |
| 3e. tower types | LLT x2 | LLT x3 | - | - | - | LLT only; armbeamer/armhlt never picked |

## Findings, ranked
1. **Pickets do not save extractors.** All 8 extractors lost in the batch died at picket sites, most 8-20 s after a lone
   Flash or Rover was posted there at `win 1.00 ... kill time 3 s`. The post is decided every 1-3 s and moves between 5-6
   sites 1500 apart (44-177 `[ANV-PICKET]` lines per game), so a picket rarely stands where the raider arrives. The value
   compares a sure win against a raider that is at the site now with a unit that is ~1500 away; the travel time to the
   site is not set against the raider's time to kill the extractor (an extractor dies in ~10 s to one Grunt). Next
   change: value a post by whether the picket can be there before the extractor dies (its travel time vs the raider's
   kill time on the extractor), and hold it (no re-post while the raid threat lasts); where no unit arrives in time,
   the value goes to a tower (MexPorc already values one at 2418-2720 > 94 but it is built after the losses).
2. **The summed strength acted where it could** (swe284, 0.48 against a pair of Incisors), but the post still went ahead
   because the unit's value in the army reads 0 (or negative, -4911 in swe285). A 0.48 post of one Flash lost the Flash
   at 296 s.
3. **The damage-share stop still ends games we lead** (287; 283 with army 581 vs 86).
4. **Leads are not used**: swe284 had 27.2 vs 18.1 income and 11 vs 7 extractors at 5:00 with `attack=0 raid=0`; then
   a second lab at 340 s stalled energy (`energy=STALL 172.3/s short`, bank 0).
5. **Logging gap**: our buildings' positions (towers) are not logged, so plant cover can't be judged; add the position
   to `[ANV] built`.
