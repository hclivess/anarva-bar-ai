# Summary swe334-338 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe329-333's, plus three changes:
- (1) `eSurf = max(seen, RaidFloor)`, with no own-army floor;
- (2) the raid rate's army share is `Opening::planArmyShare`;
- (3) `RaidFloor` subtracts the seen-dead raiders.

The start (1283,3720) and the opener (armmex 9 s, armmex 23 s, armsolar 34 s, armvp 56 s) were the same in every
game. Notes: [swe334](swe334.md), [swe335](swe335.md), [swe336](swe336.md), [swe337](swe337.md), [swe338](swe338.md).

## Results
| game | BARb opening | stop | stat at stop | income ours/BARb | mex | army | real? |
|---|---|---|---|---|---|---|---|
| swe334 | vehicle plant | 3:00 | army 186 vs 266 | 15.8 / 11.2 | 6 / 4 | 186 / 266 | **false** (army stat alone; 6 Rovers at home) |
| swe335 | vehicle plant | **won 7:19** | their commander killed | 13.5 / 20.4 at 7:00 | 6 / 8 | 1264 / 1148 | win, but behind on economy (10 extractors lost) |
| swe336 | vehicle plant | 7:00 | energy short 1.00 | 22.7 / 20.4 | 14 / 8 | 438 / 1382 | **real**: energy stall with 1900 metal banked; Flashes fed into towers |
| swe337 | bot lab | 5:00 | damage share 0.28 | 33.6 / 15.8 | 6 / 6 | 880 / 691 | borderline (3 extractors and a radar lost to 1-2 Grunts; everything else ours) |
| swe338 | bot lab | 7:00 | damage share 0.19 | 29.5 / 20.4 | 12 / 8 | 1348 / 980 | **mostly false** (664 damage in, 234 lost); the real fault is an idle army and 1628 metal banked |

## Measures
| measure | 334 | 335 | 336 | 337 | 338 | winners |
|---|---|---|---|---|---|---|
| builders 4:00 | - | 4 | 4 | 4 | 4 | 6 (q1-q3 4-7) |
| builders 5:00 | - | 5 | 4 | 5 | 4 | 7 (5-9) |
| extractors 5:00 | - | 7 | 12 | 6 | 9 | 12 (9-14) |
| income 5:00 vs BARb | - | 18.1 / 18.1 | 29.5 / 22.7 | 33.6 / 15.8 | 22.7 / 18.1 | |
| extractors lost to single raiders | 0 | **10** (4 while the army was on an op at their base) | 1 | 3 + radar | 2 | |
| idle army at home | 6 Rovers (3:00) | - | - | 2 fighters (2:00) | **13-18 units, 6:00-7:00** | |
| army-stat false stops | 1 | - | - | - | - | |
| damage-stat false stops | - | - | - | (borderline) | 1 | |

Builders lag in every game: 4 at 4:00 against the winners' 6. Extractors at 5:00 reach the winners' median only in
swe336.

## Mechanisms
**(1) No own-army floor: acts in every game.** E no longer follows S. E against the truth, with E converted to metal
(Flash-type 2.3 per metal, Grunt 3.3 per metal):

| BARb opening | games | lab in sight | how E reads |
|---|---|---|---|
| vehicle plant | swe334-336 | yes; `ANV-RAIDOBS` read 0.03-0.07/s | **low**: 1.4-3.5x under the truth, 4-16x after BARb rebuilt (swe335 7:00). Examples: f=5125 3x low (swe336), f=12565 E 160-573 vs 1148 (swe335) |
| bot lab | swe337-338 | no; no `RAIDOBS` line, so the model rate 0.12/s held | swe337 exact (0.8-1.1x, f=2817-8701); swe338 **1.4-2.7x high** (f=8997: ~790 vs 289), because BARb spent on 9-11 constructors |

So the floor's removal works. The error now comes from the raid rate: a sighting just after their lab appears reads a
lab with its raiders already out as near idle, and no sighting can't tell an eco opening from a raid opening.

**(2) planArmyShare: ~0.99 in every game.** The chosen start's tail was `army 6.7-6.9/s` against a lab spend of 6.8,
so the share never capped and no "plan split" line appeared. It is inert on this start.

**(3) Dead raiders subtracted: acts where kills happen.**
- swe335: E 1216 -> 661 -> 437 -> 160 (f=9493-11653) after the 1265-metal defence fight. It then read too low while
  BARb rebuilt to 1148.
- swe336: 554 -> 278 (f=6465) and 433 -> 311 (f=7385).

In swe334, 337 and 338 there were few or no kills, so it was not exercised.

## vs_winners (runs/vs_winners_334-338.txt)
Largest gaps (gap = |ours - winners median| / winners' spread):

| measure | ours | winners | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
| 2:00 mex | 2 | 3 | 1.00 |
| 2:00 builders | 2 | 3 | 1.00 |

Also: lab at 56 s against the winners' 64. 4:00 builders 4 vs 6, 4:00 mex 6 vs 9, 5:00 mex 8 vs 12, 5:00 builders
4.5 vs 7. Income and army at 5:00 are at the winners' median (26.1 vs 24.8; 786 vs 826). The top gaps are all the
opening: the lab comes 8 s earlier than the winners' after 2 extractors and 1 solar (theirs: 3 and 3). That costs
energy and metal through 2:00 and leaves one builder short through 5:00.

## Top problems
1. **The opener: lab before economy, and builders short all game.** The lab stands at 56 s after 2 extractors and
   1 solar; the winners' lab comes at 64 s after 3 and 3. The result is a builder short at 2:00-5:00 (4 vs 6 at 4:00)
   and 1-3 fewer extractors at 4:00. These are the top 8 vs_winners gaps.
2. **The army does not convert or defend at the right place.**
   - Single raiders took 10 extractors in swe335, 4 of them while the army was on an op at their base.
   - Raids fed Flashes into towers: 7 Flashes lost for 410 killed in swe336, because the spot defence read 2.2 with
     `corllt` there.
   - In swe338 a 38% army lead sat at home against a 2.7x-high raider forecast (`30.9 raiders due`).
   - The raid estimate's sighting (too low after a vehicle plant) and the lack of one (too high after an eco bot
     opening) are both script blindness. A player who scouts reads the lab's clock and the constructors at their base.
3. **Spending and energy.**
   - swe336 stalled on energy from 5:50 with 1900 metal banked: 3 advanced solars committed (5950, f=9438) and
     nothing cheap built while they were up, plus a second lab and a nano on top.
   - swe338 floated 1628 metal on one lab that built 31-metal Rovers singly, and never built a second plant.
   - swing.py's damage share counts damage taken on units and buildings that survived (swe338: 664 in, 234 lost), and
     its army stat has no floor (swe334). Two of five stops are false.

Also seen: a cancelled nanoframe is counted as lost 110 in `ANV-CHECK`/`ANV-DEAD` (swe337 f=3298), and `ANV-CHECK`
`ratio` uses the seen army only (10.6 against a true 1.1, swe337 4:00).
