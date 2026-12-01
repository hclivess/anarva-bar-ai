# Summary swe344-348 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe339-343's, plus: the lab's scout information value (`[ANV-PROD] ... as scout`, the `info N` terms) spans,
while their lab is unseen, from what we have seen to the raiders-first opening (`RaidExistsRush`), not only to the
constructors-first forecast.

Start (1284,3720) vs (6899,684) and the opener (armmex 9 s, armmex 22-23 s, armsolar 34-35 s, armvp 55-57 s) were the
same in every game. BARb opened a vehicle plant in three games (344, 345, 348) and a **bot lab** (Grunts) in two (346,
347). Their lab entered our sight in one game (swe348, `ANV-RAIDOBS` at 139 s).
Notes: [swe344](swe344.md), [swe345](swe345.md), [swe346](swe346.md), [swe347](swe347.md), [swe348](swe348.md).

## Results
| game | BARb's lab | stop | stat at stop | income ours/BARb | mex | army | real? |
|---|---|---|---|---|---|---|---|
| swe344 | vehicle | 5:00 | metal income | 18.1 / 24.9 | 7 / 10 | 555 / 600 | **real**: 3 extractors killed by 1-2 Incisors, 912 metal floated |
| swe345 | vehicle | 5:00 | metal income | 11.2 / 15.8 | 4 / 6 | 411 / 846 | **real**: towers instead of extractors 2:30-4:30, 2 extractors lost |
| swe346 | bot | 3:00 | metal income | 8.9 / 11.2 | 3 / 4 | 445 / 172 | partly: army 2.6x theirs, but 2 builders at 3:00 (1 constructor in 7 picks) |
| swe347 | bot | 5:00 | damage share 0.22 | 19.1 / 20.4 | 7 / 8 | 471 / 704 | borderline: economy level; lone Grunts at our extractors, army on 1-unit raids |
| swe348 | vehicle | 5:00 | metal income | 18.1 / 22.7 | 7 / 9 | 566 / 746 | **real**: energy stall at 4:00 (income 10.0 vs 20.4), 0 kills in 5 min |

## Measures
| measure | 344 | 345 | 346 | 347 | 348 | winners |
|---|---|---|---|---|---|---|
| scout Rover picked (pick #, frame) | 1st, f=1701 | 2nd, f=2661 | 2nd, f=2685 | 1st, f=1733 | 2nd, f=2685 | |
| scout fate | met a Rascal at 100 s, died 159 s ~2000 short | never reached their lab | died 134 s at their start, lab not in LOS | died 96 s mid-map to a Grunt | **saw their plant at 139 s**, died there | |
| `ANV-RAIDOBS` | - | - | - | - | 139 s: 0.04/s (model 0.12/s); truth ~0.03-0.04/s | |
| lab's split to stop (constructors / fighters) | 4 / 8 (3 Rovers, Stout, Flash x4) | 5 / 8 (6 Rovers) | 1 / 6 | 7 / 6 | 6 / 13 (Rover x11) | 2-3 constructors then raiders |
| builders 3:00 / 4:00 / 5:00 | 3 / 5 / 5 | 3 / 4 / 6 | 2 / - / - | 4 / 5 / 7 | 3 / 5 / 7 | 5 / 6 / 7 |
| extractors 3:00 / 4:00 / 5:00 | 6 / 7 / 7 | 4 / 5 / 4 | 3 / - / - | 5 / 5 / 7 | 4 / 5 / 7 | 6 / 9 / 12 |
| income vs BARb 3:00 | 15.8 / 11.2 | 11.7 / 8.9 | 8.9 / 11.2 | 13.9 / 11.2 | 11.6 / 11.2 | |
| income vs BARb 4:00 | 18.1 / 20.4 | 13.5 / 15.8 | - | 13.5 / 15.8 | **10.0 / 20.4** | |
| income vs BARb 5:00 | 18.1 / 24.9 | 11.2 / 15.8 | - | 19.1 / 20.4 | 18.1 / 22.7 | |
| extractors (and frames) lost to 1-2 raiders by 5:00 | 3 | 2 | 1 | 2 + radar | 0 | |
| raider at our extractor skipped (`skip enemy ... strength X vs defence Y`) | Incisor 6678, 1.9 vs 2.2 | Incisor 4930, 1.8 vs 2.6 | - | Grunt 6081, 1.6 vs 2.2 | - | |
| army into defences | no | no | no | no | Rovers at their base skipped (0.4-0.9 vs 2.6), 1 died | |
| energy stall with metal banked | - | 2:00 (e 0, m 15) | - | - | 2:00 (e 0), **3:30-4:00 (STALL 43.9/s)** | |
| metal floated | **543-916** (nanos, towers) | 234-338 (towers) | no (0-40) | no | no | |
| kills by stop | 146 | 120 | 0 | 86 | **0** | |

## Mechanisms
**Scout information spanning to the raiders-first opening: acts in the pick in all five games.** The Rover was the 1st
pick (344, 347: `info 6387`, `info 6453`, value per metal 80-81 vs armcv 14) or the 2nd after one armcv (345, 346, 348:
value per metal 185-188 vs armcv 37). **It reached the result once in five.** Their lab entered LOS only in swe348
(`ANV-RAIDOBS t=139s ... rate 0.04/s (model 0.12/s)`). That reading matched the truth (Rascal by 2:00, 2 Incisors by
3:00). In the other four games the Rover met a raider mid-map (344, 347) or died at their start without the factory in
LOS (346: died at (6552,774), 350 from their start). The forecast stayed at `1.0-2.0 raiders due` against 2-5 raiders.

**The lab's split does not follow BARb's actual opening.** The picks follow the units seen, not the opening read:
- swe346 (bot lab, slow army 43 at 2:00): 1 constructor in 7 picks, Flash x3 against a 172-metal army;
- swe348 (RAIDOBS correct): 11 Rovers out of the next 13 picks, which killed nothing;
- swe347 (bot lab): the only game near the winners' builders (4/5/7).

**Single raiders still take extractors** in 4 of 5 games (1-3 each). The army skips a lone raider at our own extractor
on one squad's strength (1.6-1.9 vs 2.2-2.6), while the rest is on 1-unit raids to their far spots (swe347: `ops 4
[1@...]` at 5:00).

**smk55 income drop: recurs in 4 of 5, with three causes:**
- swe344: builders on nano turrets (11-16 builder-ms per metal) and towers (25) instead of extractors (38-50); 900 metal
  floated; extractors added = extractors killed.
- swe345: commander and a constructor on towers 2:30-4:30. The commander's `armmex` 530-550 vs `armllt` 40-79: its
  extractor window is cut to a constructor's arrival (`BuilderManager.cpp` MEXVAL `tOther`).
- swe348: energy stall. The converter `armmakr` at 120 s, then 6 Rovers in 45 s (ENEED f=6338 `pull 309` vs 164
  income): income 11.6 -> 10.0 while BARb went 11.2 -> 20.4.
- smk55 itself: armadvsol and solars, and a constructor switched from an extractor to armadvsol at f=6606 with
  E 1237/1400 banked.

## vs_winners (runs/vs_winners_344-348.txt)
| measure | ours | winners | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_bank | 18 | 245 | 1.19 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 4:00 m_inc | 13.5 | 19.1 | 1.10 |
| 4:00 army | 339.5 | 602 | 1.09 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |

The opener gaps (1:00 energy, 2 extractors and 1 energy before the lab, the 2:00 metal bank) are unchanged from
swe339-343. Other gaps:
- 4:00 army 340 vs 602 is new: the money went into Rovers and towers, or was lost to raids;
- 5:00 extractors 7 vs 12; 5:00 builders 6.5 vs 7.

## Top problems
1. **Builders do not build extractors while open spots remain.** Towers, nano turrets, advanced solars and converters win
   the builder pick over extractors in swe344, 345, 348 and smk55. The commander's extractor value is cut by the
   constructor-arrival window, so it builds towers 1100-1500 from base (345, 347). The result is 5:00 extractors 4-7
   against the winners' 12.
2. **One raider at our extractor is not answered.** The skip compares one squad's strength with the raider's defence.
   Meanwhile the army is split into 1-unit raid ops or pickets elsewhere; 1-3 extractors lost per game.
3. **The lab's split ignores what the scout learned.** One sighting in five, because a factory in LOS is the only
   trigger. A Rover dying at their start (346) tells nothing, nor do the raiders it met. When the reading was right
   (348), the lab still made 11 Rovers that killed nothing. Seen units are forgotten out of view (347: `enemyArmyKnown=0`
   at 5:00 against 704).

Also seen:
- the converter `armmakr` at 116-128 s in every game, with energy 0 at 2:00 in 345 and 348;
- swe346 stopped at 3:00 on income with the army 2.6x theirs.
