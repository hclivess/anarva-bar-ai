# Summary swe364-368 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe359-363's, plus (1) a raider that outruns our squad is met at the producer of ours it reaches first among those
the squad reaches before it (instead of the op ending "target gone"); (2) the tower's 'measured' term is
exposure/(losses+1) on both covered and uncovered lives; (3) the loss rate at a spot (SpotRaids measBase) is timed from
the first possible raid arrival, not from the first loss. Expected: no tower spike after an extractor loss, fewer ops on
lone raiders ending with 0 killed, fewer extractors lost to them.

Start (1283,3720) vs (6899,684) and the opener (armmex, armmex, armsolar, armvp at 34-35 s) the same in every game. Lab
first unit: scout Rover in swe364, 366, 368; armcv in swe365, 367. BARb opened a **vehicle plant** in swe364, 366-368
and a **bot lab** in swe365. No `ERR  :` line.
Notes: [swe364](swe364.md), [swe365](swe365.md), [swe366](swe366.md), [swe367](swe367.md), [swe368](swe368.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe364 | vehicles | **7:00** | damage share 0.41 | 27.2 / 27.2 | 11 / 11 | 5 / 5 | **1491 / 1251** | 120 / 223 | mostly not: totals +20%; 10 Rovers lost one by one at their side; first 22-unit attack at 6:23 |
| swe365 | bots | 3:00 | metal income | 11.2 / 13.5 | 4 / 5 | **2 / 3** | 428 / 215 | 0 / 31 | real in the economy: one constructor in 3 min, six fighters |
| swe366 | vehicles | 5:00 | metal income | 18.1 / 22.7 | 7 / 9 | 3 / 3 | 659 / 746 | **0** / 224 | real: 18 Rovers in a row from f=4581, income flat 3:00-4:00 |
| swe367 | vehicles | 5:00 | damage share 0.20 | 25.8 / 24.9 | 10 / 10 | 5 / 4 | 696 / 746 | **0** / 131+ | partly: totals +18%; 4 extractors lost to lone raiders, 0 kills |
| swe368 | vehicles | 5:00 | damage share 0.24 | 22.7 / 21.5 | 9 / 9 | 3 / 4 | 640 / 720 | 26 / 379 | partly: level economy; 11 Rovers lost, 8 of them in two 3-s fights with single Incisors |

swe364 reached 7:00 (the latest stop in three batches); three games stopped on damage share with the economy level or
ahead.

## Measures
| measure | 364 | 365 | 366 | 367 | 368 | median | swe359-363 median | winners |
|---|---|---|---|---|---|---|---|---|
| extractors 3:00 / 4:00 / 5:00 | 5 / 6 / 8 | 4 / - / - | 5 / 5 / 7 | 5 / 6 / 10 | 4 / 7 / 9 | **5 / 6 / 8.5** | 5 / 6.5 / 8 | 6 / 9 / 12 |
| builders 3:00 / 4:00 / 5:00 | 3 / 4 / 4 | 2 / - / - | 3 / 3 / 3 | 3 / 4 / 5 | 3 / 3 / 3 | **3 / 3.5 / 3.5** | 3 / 3.5 / 4 | 5 / 6 / 7 |
| income at 4:00 ours / BARb | 15.8 / 15.8 | - | 13.5 / 15.8 | 16.0 / 18.1 | 18.1 / 18.1 | 15.9 | 17.0 | 19.1 |
| `[ANV] MexPorc` first line (before any loss) | 2198 | 345 | 2929 | 577 | 218 | | | |
| `[ANV] MexPorc` after an extractor kill | 1004 (f=7110) | - | 1821 (f=6000), 1408 (f=7590) | 921 (f=5220), 990 (f=5670) | 2048 (f=6900) | **921-2048** | 13667-29111 | |
| 'measured' term non-zero | 1 of 7 (196) | 0 of 1 | 0 of 7 | 0 of 5 | 0 of 6 | **1 of 26** | | |
| towers built (defM) | 2 (170) | 0 | 2 (170) | 1 (85) | 2 (170) | | 1-2 | |
| tower jobs ended "builders 0, not started" | 4 of 6 | 0 of 0 | 4 of 6 | 3 of 4 | 3 of 5 | **14 of 21** | 20 of 28 | |
| `[ANV] Radar` values / radars built | 102-320 / 0 | 99-120 / 0 | 69 / 0 | 110-292 / 0 | 106 / 0 | 69-320 / **0** | 85-486 / 1 | |
| extractors (incl. frames) lost to lone raiders | 3 | 0 | 2 | 4 | 3 | **12 total** | 10 total | |
| ops on lone raiders ended with 0 killed | 4 of 5 | 0 of 0 | 2 of 2 | 4 of 4 | 2 of 2 | **12 of 13** | 8 of 15 | |
| Rovers lost | 10 | 1 | 4 | 1 | 11 | 27 | | |
| lab units to stop: constructors / army | 5 / 26 | 1 / 8 | 2 / 21 | 4 / 11 | 2 / 16 | | | |
| commander converter at metal <= 15 (2:02-2:07) | yes (6) | no | yes (9) | yes (10) | yes (15) | 4 of 5 | | |

## Mechanism: did the changes act?
- **(1) Interception: acted twice, killed nothing.** swe364 op f=7680 on Rascal 23651 stood at (1296,3776) - our base -
  by 270 s (`ops 1 [8@1296,3776]`), ended "target gone" after 31 s, 0 killed; swe366 op f=7560 on Incisor 27701 stood at
  (1839,2676) by 270 s, ended "target gone" after 45 s, 0 killed. In swe367/368 the op positions stayed at the raider's
  last position. The "target gone" endings are mostly the raider **leaving sight**, which the change does not cover
  (it applies only to a visible raider moving away faster than the squad). Ops on lone raiders: **12 of 13 with 0 killed**
  (8 of 15 before) and 12 extractors lost to them (10 before). No better; the change is not logged, so each case can only
  be read from the `[ANV-AWARE]` op positions.
- **(2) 'measured' term: no visible effect** - 0 in 25 of 26 MexPorc lines (196 once, swe364 f=12240, at 6:48).
- **(3)+(2) Tower spike after a kill: down x7-30, not gone.** 921-2048 right after an extractor kill (swe366 356 -> 1821
  at f=6000, 99 frames after the kill at f=5901; swe368 540 -> 2048 at f=6900), against 13667-29111 in swe359-361. The
  jump is now carried by the **ledger** term (1814, 2045, 1405, 1000, 975, 917), ledger x odds 1.00 each time. The first
  line of a game can also be large from the site term alone, before any raider was seen (swe366 2929 = site 884 x hit
  0.86 x raids 3.8; swe364 2198). Unstarted tower jobs 14 of 21 (20 of 28 before).
- **Extractors and builders unchanged**: 5 / 6 / 8.5 and 3 / 3.5 / 3.5 at 3:00/4:00/5:00 (before 5 / 6.5 / 8 and 3 /
  3.5 / 4; winners 6 / 9 / 12 and 5 / 6 / 7).

## vs_winners (runs/batch364-368.log)
| measure | ours (med) | winners (med) | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_bank | 0 | 245 | 1.28 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
| 2:00 mex | 2 | 3 | 1.00 |

4:00 metal bank (400 vs 116 in swe359-363) dropped off the list; 2:00 extractors (2 vs 3) is new. The top gap is again
energy at 1:00, unchanged since swe354.

## Top problems
1. **The lab builds Rovers as fighters and throws them at Incisors.** swe366: Rover x18 in a row f=4581-8745 (value 42 ->
   7 per metal, constructor 21.6 -> 4.0), two constructors in 5 minutes, income flat 13.5 at 3:00-4:00 and the swing on
   metal income. swe368: Rover at 111.3 vs constructor 32.7 (f=3633), then four Rovers dead in 3 s to Incisor 6851
   (f=6362-6461) and four more in 3 s to Incisor 24233 (f=8103-8197), 0 killed; swe364 ten Rovers lost one by one at their
   side (f=9698-12825). 27 Rovers lost in the batch. The value is computed against `S 0-848/381-1230` with Incisors mostly
   unseen (`enemyArmyKnown=0-26` while the truth was 506-746 at 4:00-5:00): the unit choice sees the Rascal it saw, not
   the Incisors the lab age implies.
2. **Ops on lone raiders still kill nothing (12 of 13), and the raiders take extractors (12).** Endings are "target gone"
   after 3-45 s: the raider leaves sight (swe367 f=6300, 7830, 9150, 9180; swe364 f=6450, 7230, 8610, 9360) rather than
   outrunning a visible squad, so interception rarely applies; when the squad does meet the raider it is 3-4 Rovers
   against an Incisor and loses (swe368 f=6030, loss~145 predicted, 4 lost). The interception itself is unlogged.
3. **The first two minutes and the spending of the bank.** Energy 50 vs 78 at 1:00 is the top gap for the third batch;
   metal 0-15 at 2:00 in all five games, and in four the commander built a **converter at 2:02-2:07 with metal 6-15**
   (swe364 f=3721 armmakr 84 vs armmex 143, E 885). Later the bank is spent on second labs, nanos and advanced solars
   rather than extractors and constructors (swe364 metal 609 -> 1187 at 5:00-6:00 with constructors on nanos at 17-26 vs
   armmex 18-80, f=9870-10790; swe366 armlab 8.7 vs armmex 8.9 at 4:25). The tower ledger spike (921-2048 after a kill)
   still sends builders to tower jobs that 14 of 21 times never start.
