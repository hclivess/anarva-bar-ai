# Summary swe339-343 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe334-338's, plus two changes:
- (1) the raid forecast (`RaidCount`) subtracts the enemy lab's first constructors, from the chosen start plan's own
  constructor schedule (`PlanConsBy`: `Opening::planCons`, one every `planConEvery`); `ArmyShare` returns 1;
- (2) swing.py's army stat needs a gap of at least a tenth of the smaller side's army+buildings.

Start (1283,3720) vs (6899,684) and the opener (armmex 9 s, armmex 23 s, armsolar, armvp 55-58 s) were the same in
every game. BARb opened a vehicle plant in all five; their lab was never in our sight (no `ANV-RAIDOBS` line in any game).
Notes: [swe339](swe339.md), [swe340](swe340.md), [swe341](swe341.md), [swe342](swe342.md), [swe343](swe343.md).

## Results
| game | BARb's first Incisor | stop | stat at stop | income ours/BARb | mex | army | real? |
|---|---|---|---|---|---|---|---|
| swe339 | ~3:00 (army 26 at 2:00) | 5:00 | damage share 0.38 | 31.6 / 22.7 | 10 / 9 | 335 / 600 | borderline: economy ours; 1 Incisor did ~330 metal of damage |
| swe340 | ~3:00 | 8:00 | kill share 0.38 | 68.7 / 29.5 | 16 / 12 | 1136 / 776 | **real fight, not a lost game**: 19 Flashes raided into Levelers + tower, 15 died (461-480 s) |
| swe341 | ~3:00 | 3:00 | metal income | 13.5 / 15.8 | 5 / 6 | 225 / 240 | **premature**: one extractor behind; the income stat has no floor |
| swe342 | **before 2:00** (146) | 4:00 | metal income | 11.2 / 18.1 | 4 / 7 | 586 / 626 | **real**: 1 Incisor held our extractor line from 160 s |
| swe343 | **before 2:00** (146) | 5:00 | metal income | 15.8 / 20.4 | 6 / 8 | 665 / 480 | **real**: 1 Incisor killed 3 extractors at 160-203 s; we had 2 extractors at 3:00-4:00 |

## Measures
| measure | 339 | 340 | 341 | 342 | 343 | winners |
|---|---|---|---|---|---|---|
| lab's first picks (to ~5:00) | cv, Stout, cv, cv, cv, Flash x3, cv, cv, cv, Rover | cv, Stout, cv, cv, cv, Flash x3, cv, Rover, cv, cv, Flash x4 | cv, Stout, cv, cv, Flash, Flash | cv, Stout, cv, cv, Flash x3, Rover, cv, Flash | cv, Stout, cv, cv, Flash x4, Rover, cv, Flash, cv | 2-3 constructors then raiders |
| builders 3:00 / 4:00 / 5:00 | 3 / 5 / 7 | 3 / 5 / 8 | 3 / - / - | 4 / 4 / - | 3 / 4 / 5 | 5 / 6 / 7 |
| extractors 3:00 / 4:00 / 5:00 | 6 / 5 / 10 | 5 / 6 / 9 | 5 / - / - | 3 / 4 / - | 2 / 2 / 6 | 6 / 9 / 12 |
| income vs BARb 3:00 | 15.8 / 11.2 | 13.5 / 11.2 | 13.5 / 15.8 | 8.9 / 11.2 | 12.9 / 13.5 | |
| income vs BARb 4:00 | 13.5 / 15.8 | 15.8 / 15.8 | - | 11.2 / 18.1 | 6.6 / 15.8 | |
| income vs BARb 5:00 | 31.6 / 22.7 | 21.5 / 20.4 | - | - | 15.8 / 20.4 | |
| extractors (and frames) lost to 1-2 raiders by 5:00 | 2 + tower frame | 1 | 0 | 2 + radar | 3 | |
| lone Stout raiding their side at ~2:30 | yes | yes | yes | no | yes | |
| energy stall with metal banked | 4:00 (e 21, m 232) | - | - | - | - | |
| metal floated on one lab | no (bank 6-262) | no (0-252) | no | no | no | |

Builders improved (5:00: 5-8, at the winners' 7 in two games). Extractors did not: 2-6 at 3:00-4:00 against the winners'
6-9, because the extra builders' extractors were killed by single Incisors.

## Mechanisms
**(1) Constructors subtracted from the forecast: acts in every game.** E read 0 in every lab pick to 119-155 s (swe334:
53 at 123 s), and the lab made **3 constructors in its first 4-5 picks** in all five (smk53 pattern), the first Flash at
177-209 s. But the forecast is now **too low** where it matters:
- swe342/343: BARb's Incisor was out before 2:00 (army 146) and killed at 160 s, while the lab chose armcv at 119 s and
  148 s (E 0/0, f=3565-4449). The plan's schedule assumes their lab builds its constructors first; this BARb built a
  raider first (con 1 at 2:00).
- "raiders due" stayed at 0-2 to 5:00 against 3-5 Incisors (swe339 f=7050 `0.0 raiders due`, swe343 f=8580).
- Without a sighting of their lab (none in 5 games) nothing corrects the forecast.

**(2) Army-stat floor: acts, no false army stop.** swe339-341 had 225 vs 240-266 at 3:00 (swe334 stopped there); none
stopped. No real loss went unstopped: the real ones (342, 343) stopped on income. Two stops are doubtful: swe341 on
income (one extractor at 3:00, no floor on that stat) and swe339 on damage share while leading income +39%.

## vs_winners (runs/vs_winners_339-343.txt)
| measure | ours | winners | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 4:00 m_inc | 12.35 | 19.1 | 1.32 |
| 2:00 m_bank | 6 | 245 | 1.25 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 4:00 mex | 4.5 | 9 | 1.12 |
| 2:00 army | 225 | 86 | 1.12 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |

New against swe334-338: **4:00 income and extractors** (the raids), **2:00 metal bank 6** (the Stout at 89 s spends
everything) and **2:00 army 225 vs 86** (a 225-metal Stout where the winners have a raider or nothing). 5:00 builders
are at the winners' median (7 vs 7); 5:00 extractors 9 vs 12.

## Top problems
1. **One raider takes our extractors and nothing answers it.** Three of five games lost 2-3 extractors to one Incisor at
   160-217 s. The answer was absent: the only fighter, a slow 225-metal Stout, was raiding their far side
   (swe339/340/341/343 ops at ~2:30) or picketing the wrong spot (swe343, its picket moved every few seconds; `value in
   the army -976` f=5970). The commander broke off every chase (`CommDefend ... stops`, swe342/343). Flashes came after
   the losses.
2. **The raid forecast is blind without a sighting.** Subtracting the plan's constructors made it right against a slow
   BARb (swe341) and too low against a raider-first BARb (swe342/343). No lab sighting in any game (the lab makes no
   scout until 226-255 s). `ANV-ENEMY`/`enemyArmyKnown` forget units once out of view (0 at 4:00 in swe339/343 right
   after fights). A player scouts their lab and remembers the raiders he has seen.
3. **The army does not convert.** swe340: an army of 2016 (7:00) walked between empty raid spots for two minutes (ten ops
   "target gone ... killed 0"), then 19 Flashes went into Levelers and a tower with `loss~-152` (a negative loss estimate,
   f=13170) and were not recalled until 15 had died. Also the 1-s engage/pull-back loop of the Stout on one Incisor
   (swe340 f=6360-6480).

Also seen: commander builds 3-4 solars by 99-111 s with metal 6-7 banked and energy 800-1400 (2:00 m_bank gap); a
cancelled nanoframe counted as lost 155 (`attacker=-1`, swe342 f=3414, swe343 f=6188); swing's income stat has no floor.
