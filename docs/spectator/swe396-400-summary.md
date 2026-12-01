# Spectator summary: swe396-400 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code under test (vs swe391-395):
1. BARb's lab fallback in CFactoryManager::DisableFactory removed (swe395 crashed when the lab died).
2. The enemy army counts the enemies we lost track of ("lost track N"), and it is bounded below by
   Economist::InferredEnemyThreat: what the enemy's estimated income buys at our strength per income.
3. Kind 8 "assist the lab" unchanged.

The opener was identical in all five (spots 50 and 45, a solar 0:23, vehicle plant 0:35, lab standing 55-56 s).
Notes per game: [swe396](swe396.md), [swe397](swe397.md), [swe398](swe398.md), [swe399](swe399.md), [swe400](swe400.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | army at 4:00 (true ratio / r) | army at stop | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe396 | vehicle (Incisors, Rascal) | 5:00 | damage share 0.32 | 29.5 / 23.8 | 12 / 10 | 327 / 386 (0.85 / 1.0) | 265 / 626 | 120 / 403 | **real**: 19 Rovers in a row, 13 eaten by two Incisors; bank full 1698/1700 |
| swe397 | vehicle (Rascal, Incisors) | 5:00 | damage share 0.21 | 24.9 / 18.1 | 10 / 7 | 361 / 386 (0.94 / 1.0) | 581 / 746 | 120 / 318 | partly: a Rascal ran 83 s against a 2-unit op, took 2 spots and a base solar |
| swe398 | bot (Grunts) | 7:00 | damage share 0.18 | 38.4 / 24.9 | 15 / 10 | 361 / 258 (1.40 / 1.2) | **1334 / 680** | 163 / 274 | partly false: ahead on every stock; a 2x army at attack=0; one Grunt took 3 spots |
| swe399 | bot (Grunts) | 6:00 | damage share 0.24 | 27.2 / 24.9 | 11 / 10 | **550 / 258 (2.13 / 1.0)** | 1097 / 650 | 129 / 195 | partly: 2-3x army at attack=0; two Grunts took 2 spots, a radar, 3 Rovers |
| swe400 | vehicle (Incisors, Rascal) | 5:00 | damage share 0.36 | 31.8 / 18.1 | 13 / 9 | 330 / 480 (0.69 / 1.0) | 330 / 600 | **266 / 191** | army real: the lab made 5 constructors of 6 units 3:18-4:53 while behind |

0 wins, 5 swing stops, all on damage share. **No crash** and no "Access violation" in any of the five.
- Economy at the stop is ahead in all five (income +9% to +76%).
- Army at 4:00: median **361**, mean 386 (swe391-395: median 440).
- The exchange: killed 798, lost 1381 (swe391-395: 1020 / 1668).

## What the changes did
| change | 396 | 397 | 398 | 399 | 400 | verdict |
|---|---|---|---|---|---|---|
| (1) crash fix | no lab death | no lab death | no lab death | no lab death | no lab death | **not exercised**: no lab died, so the fixed path never ran. No access violation. |
| (2) lost track | 120 at 5:00 | 26 at 5:00 | 43 at 3:00, 4:00, 7:00 | 0 | 26 at 2:00-3:00 | **acts**: it remembers what it has seen. Most of BARb's army was never seen at all (396 4:00: known 26 vs 386). |
| (2) inferred floor | 0-5 | 0-10 | 0-26 | 8-19 | 0-6 | **pins r at 1.0** (below). It reads our own army back, not BARb's. |
| Director r, 2-5:00 | 1.0 1.0 1.0 0.3 | 1.0 1.0 0.9 1.0 | 0.4 1.0 1.2 1.0 | 1.0 1.0 1.0 1.0 | 1.0 1.0 1.0 1.0 | 16 of 20 game-minutes read exactly 1.0; the others 0.3, 0.4, 0.9, 1.2 |
| true army ratio, 2-5:00 | 1.19 1.82 0.85 0.42 | 0.21 0.57 0.94 0.78 | 0.24 2.10 1.40 1.26 | 0.72 1.92 2.13 2.97 | 0.21 0.85 0.69 0.55 | from 0.21 to 2.97 |
| attack>0 | 0 min | 0 | 0 | 0 | 0 | **never, in any minute of any game** |
| (3) kind 8 orders (commander) | 6 (0) | 12 (3) | 23 (1) | 13 (4) | 10 (0) | acts for constructors at base. The commander guards in 397/399 (3:45-4:43, 35-45 s walks; 399 home at 5:00). |
| commander `hold/defend (-1,-1)` | 1 | 5 | 0 | 0 | 4 | still there |
| converter standing | none | 4:27 | 4:58 | none (ordered 5:59) | none | energy waste before it in all five |

## Common failures, ranked
### 1. The inferred floor pins the ratio at 1.0, so a 2-3x army never attacks and an army that is behind does not grow (all 5)
`EnemyThreat = max(seen + lost track, InferredEnemyThreat)`, with `InferredEnemyThreat = OurPower / ourIncome *
EcoPos::theirs`. EcoPos counts unseen spots as theirs, up to our own extractor count. With 8-33% of the map seen, theirs
= ours, so the inferred threat = our own power: `inferred threat N vs seen M` tracks our `allPow` (399: 8/9/13/19 vs
allPow 8.0/10.0/13.8/19.3). When the seen army is smaller than ours, r = 1.0 exactly; when it is larger, r < 1.0 (396 at
5:00: 0.3).

| game | t | truth ours/BARb | known (seen + lost) | inferred | r | effect |
|---|---|---|---|---|---|---|
| swe399 | 5:00 | 767 / 258 (**2.97**) | 86 | 13 | 1.0 | `attack=0`, `defend=12`; 15 units with no order at 6:00; check_game `army idle while stronger 4-6` |
| swe398 | 6:00 | 863 / 375 (**2.30**) | 332 (seen in full) | 15 | 1.0 | `attack=0`; seeing the enemy army almost in full does not help, the floor = our power |
| swe396 | 3:00 | 265 / 146 (1.82) | 146 (seen in full) | 4 | 1.0 | `attack=0`; at 4:00 the unseen Incisors arrive (386) |
| swe400 | 2:00-5:00 | 31-330 / 146-600 (0.21-0.55) | 26 / 146 / 0 / 0 | 0-6 | 1.0 | lab: **5 constructors of 6 units 3:18-4:53**; army flat at 330 |
| swe397 | 2:00-3:00 | 31-220 / 146-386 (0.21-0.57) | 26 / 146 | 0-4 | 1.0 | lab: constructors 3:42, 4:08, 4:26 (per metal 3.5 vs Blitz 2.4-3.7) |

The bound does what it says: it never lets an unseen enemy read as nothing. But it is built from our own spending, so
it carries no information about BARb. A player looking at the same screen sees the clock, BARb's lab type (when
scouted), the spots seen taken or open, and what met their raiders. None of those enters the estimate. The floor also
sets the enemy's income equal to ours: 3:00 income 20.4 vs BARb's 8.9-13.5 in all five games.

### 2. Lone raiders take extractors while ops chase them and end "target gone" (all 5)
| game | evidence |
|---|---|
| swe398 | **Grunt 24368 killed spot (2032,3360) 845 from base twice (3:07, 4:45) and spot (2464,3808) 4:53**; ops on it 4:41 -> `target gone` 6 s, 4:53 -> 17 s |
| swe397 | **Rascal 22430: spots 54 (3:20), 62 (3:32), a solar 147 from base (4:13)**; op 3:27 -> `target gone` after **83 s**, killed 0 |
| swe399 | Grunt 22188: spot (2032,3360) and its radar 4:32 (op with 8-9 units -> 17 s, killed 43); Grunt 27198: a spot and 3 Rovers 4:47-5:01 (op with 11 units -> 16 s, killed 43) |
| swe400 | Rascal 9948: spot (624,4160) 773 from base 3:20; op 3:16 with 2 units -> `target gone` 43 s, killed 26 |
| swe396 | Incisors 5066 / 17089 killed 13 Rovers (op 4:40 -> `pulled back` 4:54, killed 0) |

- defM 0 in all five, against BARb's 180-720.
- Spot (2032,3360) is lost in 398 (twice) and 399: the same spot, 845 from base.
- One op target off the map: swe398 5:19-5:41, `op enemy 29434 ... ended at (38,-629)`.

### 3. The lab's unit choice: Rovers as fighters, constructors while behind (396, 397, 399, 400)
- swe396: **19 Rovers in a row** 2:30-5:18 (`armfav as fighter`, per metal 13.95 vs Blitz 10.63; factors `hits 1.00
  taken 1.00` vs Blitz `hits 0.69`). The live record reads `live 0.92/0.24`, yet the line says **`eff x1.00 over 14.9
  fights`**, so the live correction does not act. The bank filled (1698/1700): 31-metal Rovers can't spend 29 metal/s.
- swe399: 10 Rovers `as fighter` 4:08-5:01; 3 of them died to one Grunt.
- swe397 and swe400: constructors at a pinned r = 1.0 while the truth was 0.55-0.94 (see 1).
- swe398: Rovers `as scout` x4 5:28-5:50 and x2 6:51-6:57 (value per metal 6.8-135).

### 4. Smaller defects
- Energy waste with no converter: 396 (126/s), 397 (108/s until 4:27), 399 (18-209/s, first converter ordered 5:59), 398
  (390/s at 7:00 with 2 converters).
- Radar: 398 had six radar orders fail (`expired` / `no site`) 2:27-4:25, so the first radar stood at 4:58. 399 lost its
  radar at 4:32 (0 radars at 5:00).
- Commander `hold/defend at (-1,-1) (defend: corgator)`: 397 x5, 400 x4, 396 x1.
- The commander 2800-3150 from base at 5-6:00 (398).
- 398: `[ANV-DMG]` credits 720 dmgm on our solars and 352 on our extractors to `armfav`. `[ANV-ENEMY] t=6m ...
  armfav:1` lists an enemy-owned Rover. Not explained by the log; check whether friendly fire is credited to the
  attacker's type, or whether a unit changed team.
- The Eye: built only in 399, at (2242,3866), on our side. No Eye was placed in BARb's half.
- Tech: `not yet armavp` at returns above 1x (397: 1.53x at 5:00).

## Sight gaps (all five)
| gap | games | class |
|---|---|---|
| Most of BARb's army never seen (known 0-146 vs truth 386-650 at 4-6:00) | 396, 397, 399, 400 | hidden from us; **inferable to a player** from the lab's type and time and the clock |
| The unseen army is estimated from our own spending (the floor = our power) | all | inferable: a player estimates from BARb's side (lab, clock, spots), not from their own |
| BARb's income assumed equal to ours (20.4 vs 8.9-13.5 at 3:00) | all | inferable from spots seen taken/open; EcoPos counts every unseen spot as theirs, up to our own count |
| Raiders at our extractors not on radar before they fire | 397, 398, 399 | player radar: our radar is late (398) or lost (399) |
| Map seen per minute 0.08-0.33 | all | the same for a player without scouts; our scouts die in BARb's half (398 x5) |

## Top vs_winners gap
`runs/vs_winners_396-400.txt` (ours min/median/max against the winners' 25/50/75%):
```
1:00 e_inc             50/50/50               70.0/78.0/87.0
2:00 m_inc             6.6/6.6/6.6            7.7/8.0/8.9
2:00 builders          2/2/2                  3.0/3.0/4.0
3:00 m_inc             20.4/20.4/20.4         10.3/12.6/14.9
3:00 builders          3/3/3                  4.0/5.0/6.0
4:00 army              330/361/361            480.0/602.0/720.0
5:00 army              330/581/581            648.0/826.0/1032.0
5:00 m_bank            687/782/793            106.0/302.0/527.0

largest gaps (|ours - winners| / winners spread):
  3:00 m_inc         ours 20.4     winners 12.6     gap 1.70
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  5:00 m_bank        ours 782      winners 302.0    gap 1.14
  4:00 m_inc         ours 24.9     winners 19.1     gap 1.14
  4:00 army          ours 361      winners 602.0    gap 1.00
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
```
- The 3:00 and 4:00 m_inc gaps are in our favour.
- The gaps against us:
  - a 5:00 metal bank of 782 against 302: the income is not turned into army;
  - the army at 4:00 is 361 against 602, back at one spread (swe391-395: below one);
  - energy at 1:00 is 50 against 78.

## Measures
- Army at 4:00: median 361 (swe391-395: 440). Killed/lost 798 / 1381 (1020 / 1668).
- Extractors at 3:00: 8, 7, 8, 8, 8.
- No crash (swe395 crashed), but the crash path was not exercised.
- attack>0 in no minute of any of the five games. The army was larger than BARb's at 3:00-6:00 in 398 and 399, and at 3:00 in 396.
- Next:
  1. Estimate BARb's army from BARb's side, not from our power: their lab type and the time it has run, the spots seen
     taken or open (their income), and the units met. Drop the cap of the unseen-spot count at our own extractor count.
     Then r can exceed 1.0 when we are ahead and fall below it when they have spent on army.
  2. Home raiders: the op on a lone raider must reach it before the next spot. Spot (2032,3360) fell in 398 and 399.
     Value a tower at the spots that are raided again.
  3. Make the live efficiency correction act on the unit choice (396: `eff x1.00 over 14.9 fights` with live 0.92/0.24).
