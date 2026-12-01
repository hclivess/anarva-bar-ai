# Summary swe359-363 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe354-358's, plus (1) radar value = covered units' stakes x warning/horizon instead of their whole stakes;
(2) a tower's kills counted once, not once per raid round trip; (3) each producer's raid loss at a tower site weighted
by min(1, answer x raidDps / health). Expected: radar and tower values fall from 6573-10581 and 2729-19477, builders
leave towers/radars for extractors.

Start (1283,3720) vs (6899,684) and the opener (armmex, armmex, armsolar, armvp at 34-35 s) the same in every game. Lab
first unit: scout Rover in swe359, 361; armcv in swe360, 362, 363. BARb opened a **vehicle plant** in swe359-362 and a
**bot lab** in swe363. No `ERR  :` line.
Notes: [swe359](swe359.md), [swe360](swe360.md), [swe361](swe361.md), [swe362](swe362.md), [swe363](swe363.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe359 | vehicles | **6:00** | damage share 0.44 | **22.7 / 20.4** | 9 / 8 | 6 / 4 | 1057 / 1225 | 266 / 463 | partly: economy ahead 3:00-6:00; damage lost to lone Incisors and 1-unit raids |
| swe360 | vehicles | 5:00 | metal income | 20.4 / 24.9 | 8 / 10 | 6 / 4 | **445 / 626** | 120 / 131 | partly: totals +19%; lab built 4 constructors in a row against E 143 (truth 506) |
| swe361 | vehicles | **6:00** | damage share 0.32 | 22.7 / 22.7 | 9 / 9 | 5 / 4 | 1009 / 1225 | 146 / 286 | mostly not: totals +17%; army idle at home 4:40-6:00 with `enemyArmyKnown=0` |
| swe362 | vehicles | 4:00 | metal income | 18.1 / 20.4 | 7 / 8 | 4 / 3 | 476 / 386 | 120 / 0 | not: totals +5%; slow 1:00-3:00 (commander assisted the lab 36 s) |
| swe363 | bots | 3:00 | metal income | 11.2 / 13.5 | 4 / 5 | **2 / 4** | 428 / 215 | 0 / 44 | not: army 2x, totals +17%; one constructor in 3 minutes |

Two games reached 6:00 (swe354-358: all stopped at 5:00).

## Measures
| measure | 359 | 360 | 361 | 362 | 363 | median | swe354-358 median | winners |
|---|---|---|---|---|---|---|---|---|
| extractors 3:00 / 4:00 / 5:00 | 6 / 6 / 8 | 5 / 6 / 8 | 6 / 7 / 6 | 3 / 7 / - | 4 / - / - | **5 / 6.5 / 8** | 5 / 5 / 6 | 6 / 9 / 12 |
| builders 3:00 / 4:00 / 5:00 | 3 / 3 / 4 | 3 / 4 / 6 | 3 / 3 / 3 | 3 / 4 / - | 2 / - / - | **3 / 3.5 / 4** | 3 / 3 / 3 | 5 / 6 / 7 |
| income at 4:00 ours / BARb | 15.8 / 13.5 | 15.8 / 18.1 | 18.1 / 15.8 | 18.1 / 20.4 | - | 17.0 | 11.2 | 19.1 |
| `[ANV] Radar` values | 143-371 | 107-486 | 86-393 | 85-386 | 149-166 | **85-486** | 6573-10581 | |
| radars built | 1 (250 s) | 0 | 0 | 0 | 0 | | 1-2 per game | |
| `[ANV] MexPorc` values, calm | 131-302 | 191-1650 | 129-426 | 157-604 (4317 first, f=4290) | 211-279 | **129-1650** | 2729-19477 | |
| `[ANV] MexPorc` right after an extractor kill | 13667 (f=5400) | 29111 (f=6420) | 26566 (f=6570) | - | - | | | |
| towers built (defM) | 1 (85) | 2 (170) | 2 (170) | 2 (170) | 1 (85) | | 2 (170) | |
| tower jobs ended "builders 0, not started" | 8 of 9 | 4 of 6 | 4 of 6 | 3 of 5 | 1 of 2 | | | |
| extractors (incl. frames) lost to lone raiders | 3 | 3 | 2 | 1 | 1 | **10 total** | 13 total | |
| ops on lone raiders "target gone", 0 killed | 1 of 4 | 2 of 4 | 2 of 3 | 2 of 3 | 1 of 1 | **8 of 15** | 18 of 22 | |
| lab units to stop: constructors / army | 5 / 18 | 6 / 5 | 5 / 13 | 4 / 4 | 1 / 8 | | | |

## Mechanism: did the change act?
- **Radar: yes.** Values 85-486 against 6573-10581 (x0.01-0.07); one radar built in five games (swe359 at 250 s)
  instead of commander and constructor radar picks at 2:27-2:52. The radar no longer outbids extractors.
- **Tower, calm: yes.** 129-604 in four games (swe360's first 1650, swe362's first 4317 before any raider was seen).
  Constructors' tower picks are fewer (swe359: only 3:00-3:14).
- **Tower, right after a kill: no.** Within 30 frames of an extractor kill the value jumps to **13667 / 29111 / 26566**
  (swe359 f=5370 -> 5400, swe360 f=6390 -> 6420, swe361 f=6557 -> 6570), above any swe354-358 value. Then the builders
  all switch to tower picks at once (swe360 four at 3:34 at 1.3-10 vs armmex 16-49; swe361 three at 3:39-3:48 at 2.5-6.5
  vs 15-122), and most of those jobs end with no builder (`TOWEREND ... builders 0, built not started`, 20 of 28).
  The answer x raidDps / health weight evidently does not reach the "loss seen there" branch.
- **Extractors: up one at 4:00 and two at 5:00** (median 6.5 / 8 vs 5 / 6), still 2.5-4 behind the winners. Income at
  4:00 17.0 vs 11.2 before (winners 19.1).
- **Lone raiders still take extractors** (10 in five games vs 13), but more ops kill them (7 of 15 with a kill vs 4
  of 22).

## vs_winners (runs/vs_winners_359-363.txt)
| measure | ours (med) | winners (med) | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_bank | 0 | 245 | 1.28 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 4:00 m_bank | 400 | 116 | 1.13 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
4:00 m_inc (17.0 vs 19.1) and 5:00 mex (8 vs 12) dropped off the list (swe354-358 gaps 1.55 and 1.20). New: **4:00
metal bank 400 vs 116** - metal unspent (swe360 515-727, swe361 440-625) with energy full: builders on towers, nanos,
advanced solars and second labs, not on extractors or constructors. Army at 3/4/5:00 287 / 538 / 727 vs 364 / 602 / 826.

## Top problems
1. **The post-kill tower spike.** One extractor kill sends the tower value to 13667-29111 (swe359 f=5400, swe360
   f=6420, swe361 f=6570), every builder picks a tower within seconds, and 20 of 28 tower jobs end "builders 0, built not
   started". The extractors stall exactly then (swe361 7 -> 6 at 4:00-5:00; swe360 3:34 four tower picks against armmex
   16-49). The answer x raidDps / health weight has to apply to the seen-loss term too.
2. **The lab's remembered enemy only falls, and nobody rescouts.** swe360: E 143 after one kill (truth 506) -> four
   constructors in a row f=5889-8473, army 445 vs 626 at 5:00 against 5 raiders (strength 1162). swe361: `enemyArmyKnown=0`
   at 5:00 and 6:00 with `ratio=2.3-2.6`, army 899-1009 idle at home (`none=10-11`, forward 0.11-0.13) while BARb grew
   796 -> 1225 unseen; no scout after 116 s. The opposite in swe363: E 143-431, six fighters, one constructor in 3
   minutes (builders 2 vs 4). The lab age x RAIDOBS rate is not added to Remembered().
3. **The first two minutes.** 1:00 energy 50 vs 78 is again the top gap; metal 0 at 2:00 in four games (`STALL
   5.8/s`); 2 extractors before the lab vs 3. swe362 shows how fragile it is: the commander assisted the lab's
   constructor 0:58-1:34 (`armcom -> armcv 509 vs armmex 785`, f=1745), energy fell to 35 at 1:34, two solar frames
   were lost unstarted, energy 2 at 2:00 (`energy=STALL 18.6/s`) and extractors 3 at 3:00 (winners 6).
