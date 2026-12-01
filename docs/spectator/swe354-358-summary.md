# Summary swe354-358 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe349-353's (extractor window = builder's window less the constructors' whole-schedule loss, `[ANV-MEXVAL]`),
plus the lab's enemy surface estimate `eSurf = max(in sight, Remembered(), RaidFloor)`, Remembered() = armed enemy units
seen and not seen to die (raidSeenSum - raidDeadSum, `ObserveRaidLab`) x raidStrength, shown as `E air/surf` in
`[ANV-PROD]`. Expected: the lab builds army against what BARb really has, not 43-86 against 594-1391.

Start (1283,3720) vs (6899,684) and the opener (armmex, armmex, armsolar, armvp) the same in every game. The lab's first
unit was the scout Rover in swe354-356 (f=1701) and a constructor in swe357-358 (f=1685). BARb opened a **vehicle
plant** (Rascals, Incisors) in swe354, 357, 358 and a **bot lab** (Grunts) in swe355, 356. No `ERR  :` line.
Notes: [swe354](swe354.md), [swe355](swe355.md), [swe356](swe356.md), [swe357](swe357.md), [swe358](swe358.md).

## Results
All five stopped at **5:00**.
| game | BARb lab | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|
| swe354 | vehicles | damage share 0.46 | 18.1 / 18.1 | 7 / 7 | 3 / 4 | 806 / 600 | 266 / 459 | partly: economy level, army 1.3x; exchange lost to 2 lone raiders (one Incisor killed a Flash, a constructor, 2 frames) |
| swe355 | bots | metal income | **11.2 / 22.7** | 4 / 9 | 4 / 4 | 1026 / 868 | **0** / 274 | **real**: 10 army units 2:03-4:37, metal 0 from 4:00, 6 ops on lone Grunts all "target gone" |
| swe356 | bots | metal income | 15.8 / 22.7 | 6 / 9 | 3 / 5 | 741 / 648 | 43 / 255 | **real**: 2 extractors to Grunts at 194-199 s; 9 Rovers vs 1 Grunt; second lab at 3:48 |
| swe357 | vehicles | metal income | 15.8 / 18.1 | 6 / 7 | **5 / 4** | 696 / 626 | **0** / 81 | partly: totals +7%, builders at the winners' 5; no kill in 5 min |
| swe358 | vehicles | damage share 0.36 | 15.8 / 20.4 | 7 / 8 | 3 / 4 | **930 / 626** | 120 / 143 | partly: 1.5x army idle at 5:00 with 3 builders; second lab at 4:40 |

## Measures
| measure | 354 | 355 | 356 | 357 | 358 | winners |
|---|---|---|---|---|---|---|
| builders 3:00 / 4:00 / 5:00 | 3 / 4 / 3 | 3 / 3 / 4 | 2 / 3 / 3 | 3 / 4 / 5 | 3 / 3 / 3 | 5 / 6 / 7 |
| extractors 3:00 / 4:00 / 5:00 | 5 / 5 / 7 | 4 / 3 / 4 | 5 / 4 / 6 | 5 / 5 / 6 | 5 / 5 / 7 | 6 / 9 / 12 |
| income ours / BARb at 4:00 | 13.5 / 15.8 | 8.9 / 20.4 | 11.2 / 15.8 | 11.2 / 13.5 | 13.5 / 13.5 | 19.1 |
| army ours / BARb at 4:00 | 445 / 480 | 806 / 495 | 411 / 409 | 555 / 506 | 600 / 386 | 602 |
| army ours / BARb at 5:00 | 806 / 600 | 1026 / 868 | 741 / 648 | 696 / 626 | 930 / 626 | 826 |
| lab units to 5:00: constructors / army | 3 / 11 | 3 / 13 | 3 / 14 | 5 / 8 | 3 / 15 | |
| armcv value per metal when army won (3:00-5:00) | 4.4-9.0 | 4.5-23 | 13.6-17.2 | 10.6-13.0 | 4.4-18.2 | |
| extractors (incl. frames) lost to lone raiders before 5:00 | 6 | 3 | 2 | 1 | 1 | |
| kills (metal) at stop | 266 | 0 | 43 | 0 | 120 | |
| ops on lone raiders ending "target gone" with 0 killed | 3 of 5 | 6 of 6 | 2 of 3 | 3 of 3 | 4 of 5 | |
| energy full (>=95%) with metal < 100 | 2:24-4:37 | 2:40-4:22 | 2:40-3:00 | 2:50-3:00 | 2:50-4:00 | |
| commander's first non-extractor after 2:00 (value vs armmex) | converter 2:04 (44 vs 151), llt 2:24 (10.6 vs 92) | converter 2:04, llt 2:24 (12.7 vs 89), radar 2:35 (6.6 vs 84) | converter 2:05, llt 2:24 (19.7 vs 228), radar 2:27 (13.8 vs 231) | converter 2:07, llt 2:25 (15.9 vs 102) | llt 2:23 (8.6 vs 141), radar 2:33 (9.4 vs 141) | |
| constructors' radar picks (value vs armmex) | 3:56, 4:11 | 2:48 (18.8 vs 150), 2:52 (6.5 vs 53.5) | 2:48 (5.1 vs 133), 3:03 (8.9 vs 55) | - | 2:38 (3.1 vs 515) | |

## Mechanism: the lab's remembered enemy
**It acts: E surf is no longer 43-86.** `E surf` (strength; our own army reads ~2 per metal in `ANV-AWARE`) against
BARb's true army metal, converted at 2 per metal:
| game | 2:00-3:00 | 3:00-4:00 | 4:00-5:00 |
|---|---|---|---|
| swe354 | 330 (~165 vs 146-386) | 608 then 330 (~165-305 vs 386-480) | 277 (~140 vs 480-600) |
| swe355 | 143-287 (~70-145 vs 43-129) | 575-719 (~290-360 vs 129-495) | 613-779 (~305-390 vs 495-868) |
| swe356 | 143 (~70 vs 43-129) | 287 then 143 (~145, ~70 vs 129-409) | 688 (~345 vs 409-648) |
| swe357 | 330 floor (~165 vs 146-386) | 608 (~305 vs 386-506) | 678-885 (~340-440 vs 506-626) |
| swe358 | 330 (~165 vs 146-386) | 330 then 143 (~165, ~70 vs 386) | 330-608 (~165-305 vs 386-626) |
- Level with the truth to ~3:00, then **0.2-0.7x**; in swe355 ahead of it at 3:00-4:00. Last batch 0.06-0.15x.
- **It falls with every kill** (swe354 608 -> 277 after 2 kills; swe356 287 -> 143 after one Grunt; swe358 330 -> 143 after
  one Incisor): `raidDeadSum` subtracts what we killed, but nothing is added for what their lab made since we last saw it
  (the RAIDOBS rate x the lab's age is there, `rate 0.03-0.04/s`, and only "re-bases" on new sightings).
- **The lab did not under-build army.** Our army was level with or above BARb's at 4:00 in every game (411-806 vs
  386-506) and 1.1-1.5x at 5:00. Even against E 143-277 the lab kept Rover/Flash above armcv (per-type terms, S surf
  rising 381 -> 1700-2400). It **over-built army against constructors** in four games: 3 constructors in 5 minutes
  (swe354, 355, 356, 358) with armcv valued 4.4-18 against Flash/Rover 6.6-27; only swe357 (lab armcv first, 4 more
  constructors) reached the winners' 5 builders at 5:00.

## vs_winners (runs/vs_winners_354-358.txt)
| measure | ours (med) | winners (med) | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 4:00 m_inc | 11.2 | 19.1 | 1.55 |
| 2:00 m_bank | 0 | 245 | 1.28 |
| 5:00 mex | 6 | 12 | 1.20 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 5:00 m_inc | 15.8 | 24.8 | 1.05 |
| 4:00 e_inc | 130 | 221 | 1.01 |
| 1:00 m_inc, (also builders 3 vs 5 / 3 vs 6 / 3 vs 7 at 3/4/5:00) | 6.6 | 7.7 | 1.00 |
Army at 3:00 (349 vs 364), 4:00 (555 vs 602) and 5:00 (806 vs 826) is at the winners' level; income, extractors and
builders are not. 3:00 m_inc (13.5 vs 12.6) is ahead, then 4:00 falls back (11.2 vs 19.1): the 3:00-4:00 minute is where
the gap opens, as in swe349-353.

## Top problems
1. **The army does not kill lone raiders, and they take the extractors.** 18 of 22 ops on single Grunts/Incisors/Rascals
   ended "target gone" after 1-25 s with 0 killed and 335-995 metal sent; 13 extractors (finished or frames) lost; two
   games with 0 kills in 5 minutes. One Incisor (swe354 27238, swe358 4905) killed 3-4 units each. This is the 3:00-4:00
   income stall (extractors 5 -> 5, 4 -> 3) in every game.
2. **Builders: 3 at 5:00 in four games (winners 7).** The lab's army now matches the winners', so the lab's constructor
   value (4.4-18 per metal from 3:00) loses to Rovers and Flashes that sit idle (swe358 930 vs 626, `none=12`).
   Constructors that do exist spend 2:24-4:40 on towers, radars (3.1-19 vs armmex 53-515), nanos, advanced solars and a
   second lab (swe356 3:48, swe358 4:40) with energy full and metal at 0-30.
3. **Remembered() only subtracts.** Out of view, BARb's army is not grown by its lab's rate, so E falls to 0.2-0.5x
   right after each kill. With the army over-built this did not cost army in this batch, but it feeds `enemyArmyKnown`
   (26-269 vs 386-868) and `ratio=1.1-6.7`, which decide attacks; and the unscouted 4:00-5:00 (their extractors 6 -> 9)
   is a player's sight gap - a player sends the scout again.
