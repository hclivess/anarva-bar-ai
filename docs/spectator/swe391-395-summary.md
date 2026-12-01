# Spectator summary: swe391-395 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code under test (vs swe386-390):
1. Work::Eval kind 8 "assist the lab" (GUARD on the lab). The yardstick is the winner's commander, which guarded the plant
   from 1:55 to past 4:00 (epienriz 6241036b).
2. RealPull counts only finished converters.
3. An Eye at hot cells is valued at the heat; the rez lab is valued.
4. The live-efficiency correction is a sqrt.

Opener identical in all five (spots 50 and 45, a solar 0:23, vehicle plant 0:34, lab standing 55-56 s).
Notes per game: [swe391](swe391.md), [swe392](swe392.md), [swe393](swe393.md), [swe394](swe394.md), [swe395](swe395.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | army at 4:00 | army at stop | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe391 | bot (Grunts) | 6:00 | damage share 0.24 | 32.8 / 22.7 | 13 / 9 | 440 / 344 | 1281 / 760 | 129 / 222 | mostly not: ahead on every total; lone Grunts on extractors, and the army never attacked |
| swe392 | vehicle (Incisors, Leveler) | 6:00 | damage share 0.25 | 32.8 / 24.9 | 13 / 10 | 330 / 360 | 911 / 900 | 240 / 407 | partly: 2 Incisors took 5 extractors in 32 s; 8 one-Blitz raids killed 0 |
| swe393 | bot (Grunts, Thud) | 6:00 | damage share 0.31 | 24.9 / 20.4 | 9 / 8 | **801** / 398 | 674 / 704 | 488 / 617 | partly: a 2x army never attacked; the lab made only constructors and Rovers 3:37-5:54 |
| swe394 | vehicle (Rascals, Incisors) | 5:00 | damage share 0.28 | 26.0 / 22.7 | 10 / 9 | 361 / 506 | 440 / 746 | 120 / 181 | **real**: 4 constructors in 5 units on known 26 (ratio 15.5) |
| swe395 | bot (Grunts) | **crash 4:53** | (0.17 at 4:00) | 26.6 / 15.8 | 9 / 6 | 581 / 398 | - | 43 / 241 | **real** and a **crash**: Grunts killed 5 extractors, 6 solars, then the lab; Spring access violation in SkirmishAI.dll the same frame |

0 wins. Four swing stops, all on damage share, and one crash. swe395's swing file says "no swing: ... even or ours"
because the game ended in the crash; that line is false.
- Economy at the stop is ahead in all five (income +11% to +68%).
- Army at 4:00: mean **503**, median 440 (swe386-390: median 361).
- The exchange: killed 1020, lost 1668 (swe386-390: 817 / 2262).

## What the changes did
| change | 391 | 392 | 393 | 394 | 395 | verdict |
|---|---|---|---|---|---|---|
| (1) kind 8 orders (commander) | 8 (0) | 23 (2) | 21 (7) | 3 (0) | 11 (1) | **acts for constructors**. It speeds the lab when guards stand there (391 Blitz 7.6 s vs 14.4 s; 395 8-10 s vs 25-29 s). The **commander never guards like the winner**: its orders come at 4:03-4:27 as 32-47 s walks from far spots, broken within 11-14 s by `hold/defend (-1,-1)` or a solar. Constructors leave for base solars (391 5:06) |
| lab units 1:30-4:00 | 8 (~19 s) | 8 (~19 s) | 10 (15 s) | 8 (~19 s) | 10 (15 s) | the winner made a Rover every 3-4 s. The lab is metal-bound (bank 81-140 at 2-3:00) and spends 2-4 of its 8-10 units on constructors |
| (2) RealPull finished converters | conv 5:40 | 4:59 | 5:57 | 4:23 | none | nothing to act on before 4:23. Energy waste with no converter in 391 (63-132/s), 393 (62.8/s) and 395 (60/s) |
| (3) Eye at hot cells | none | **(5645,1901) in BARb's half** at 6:00 | queued 6:04 | none | queued, not built | acts late; the hottest cell is where lone Blitzes died in BARb's half, so the Eye goes there (as swe387's) |
| (4) sqrt live efficiency | - | 4.44 -> 1.22 | 2.28 -> 0.85 | 2.28 | 0.66 | no visible effect on the unit choice |
| Tech | not yet, 1.43x | not yet, 1.43x | not yet, 1.71x | not yet, 1.32x | not yet, 1.43x | returns above 1x are still "not yet" in all five |

## Common failures, ranked
### 1. The enemy army is forgotten, so the lab makes constructors and a stronger army never attacks (all 5)
| game | t | truth | known | ratio | effect |
|---|---|---|---|---|---|
| swe394 | 4:00 | 506 | 26 | **15.5** | 4 constructors in 5 units 3:01-4:29 (`armcv as constructor value 1705 per metal 10.47`); army 361 vs 506 |
| swe393 | 4:00-5:00 | 398 / 594 | 86 / 86 | 6.5 | no fighter 3:37-5:54; metal bank 94 -> 1242; `attack=0` with an army 2x BARb's |
| swe391 | 5:00-6:00 | 497 / 760 | 0 / 0 | 2.0 / 1.0 | 4 Grunts met 3:45-5:07 not remembered; `attack=0` every minute with army 1281 vs 760 |
| swe392 | 6:00 | 900 | 220 | 6.1 | one-Blitz raids `defence 0.0` into a Leveler and corllts |
| swe395 | 4:00 | 398 | 172 | 2.3 | - |

This is the same as swe386-390's failure 2, and it is still the most consequential. A unit seen once is dropped when it
leaves sight, so the lab's fighter value and the attack decision both run on 5-25% of the truth.

### 2. Home raiders are not caught before they hit; no towers (all 5)
| game | evidence |
|---|---|
| swe392 | Incisors 26693 / 27274 took 5 extractors, a radar and two solars at 4:14-4:46 (spot 45 376 from base, solar 147 from base); each op killed its Incisor only after that |
| swe393 | the 7-Blitz op was recalled 3:55 to Grunt 15781, ran 49 s and ended `target gone` (killed 43); the Grunt meanwhile killed spot 54 and **a constructor 83 from base** at 4:38 |
| swe395 | 5 extractors and 6 solars 3:43-4:42, then the lab. `skip enemy 13840 at (1076,3636) ... strength 1.7 vs defence 2.2 gain -34` came 4 s before the Grunt killed the lab. The army was on a 1-unit op at BARb's corner (`ops 1 [5@6984,584]` at 4:00) |
| swe391 | recalls 4:10, 4:42, 5:07 on Grunts 15631 / 1038, all `target gone`, killed 0-43 each; spots 68, 61, 38 lost |
| swe394 | spots 36, 68, 43, 30 to single Incisors / one Rascal |

- defM is 0 in all five games, against BARb's 270-720.
- Op positions off the map: swe391 (-504,1809), swe394 (59444,88049).

### 3. Kind 8 does not give the winner's lab rate; lone raiders continue (all 5)
- The lab is metal-bound and spends on constructors, so guards add build power the metal can't feed (392: bank 87-138 at
  2-3:00 with 2 guards, still ~19 s per unit).
- The commander's guard: 0 orders in 391 and 394. In 392, 393 and 395 the first order comes at 4:03-4:27 from 1700+ away,
  and **`hold/defend at (-1,-1)`** breaks it (392 x5, 393 x2, 394 x7, 395 x6).
- One-unit raids persist: 392 eight at 4:57-5:51, killed 0, 3 Blitzes lost to corllts and a Leveler; 395's 2:17
  one-unit op kept 5 units at BARb's corner until 4:16.

### 4. The crash (swe395)
`Exception: Access violation (0xc0000005)` in `Anarva\stable\SkirmishAI.dll [0x61fdc]` at f=8810, in the same frame as
three events:
- `[ANV-DEATH] armflash beingBuilt=1 progress=0.32`;
- `cancel armflash`;
- `[ANV-DEATH] armvp ... attacker=13840 corak`: the lab's death.

Kind 8 had guard orders on that lab at 4:49 and 4:51. Suspect a lab or task reference used after the factory's death.

### 5. Smaller defects
- Energy waste with no converter: 391 (63-132/s to 5:40), 393 (62.8/s), 395 (60/s).
- An Eye placed in BARb's half: 392 (5645,1901).
- Energy 50 at 1:00 against the winners' 77: in every check_game.
- Extractors at 2:00 only 2 in all five.

## Sight gaps (all five)
| gap | games | class |
|---|---|---|
| Enemy army not remembered after it leaves sight (known 0-220 vs truth 398-900) | all | player sight (seen earlier): **script-blind, no last-seen record** |
| Unseen enemy army not estimated from BARb's lab time and income | all | inferable to a player |
| BARb's income / extractor count not estimated | all | inferable to a player, not logged |
| Raiders at our extractors not on radar before they fire | 392, 394, 395 | player radar: our radar is late |
| Towers that killed our raiders not in the raid's `defence 0.0` | 391, 392, 393 | in sight, not used |
| Our own lab not in the stake of a home fight (395 skip at 4:49) | 395 | in sight, not used |

## Top vs_winners gap
`runs/vs_winners_391-395.txt` (ours min/median/max against the winners' 25/50/75%):
```
1:00 e_inc             50/50/50               70.0/78.0/87.0
2:00 m_inc             6.6/6.6/6.6            7.7/8.0/8.9
2:00 builders          2/2/2                  3.0/3.0/4.0
3:00 m_inc             18.1/18.1/20.4         10.3/12.6/14.9
3:00 builders          3/3/3                  4.0/5.0/6.0
4:00 army              361/440/581            480.0/602.0/720.0
4:00 m_bank            329/333/368            38.0/116.0/290.0
5:00 m_bank            280/575/1242           106.0/302.0/527.0

largest gaps (|ours - winners| / winners spread):
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  3:00 m_inc         ours 18.1     winners 12.6     gap 1.20
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  4:00 m_inc         ours 24.9     winners 19.1     gap 1.14
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
  energy_before_lab  ours 1        winners 3.0      gap 1.00
  3:00 builders      ours 3        winners 5.0      gap 1.00
```
The 4:00 army gap dropped below one spread: median 440 against 361 in swe386-390, and swe393's 801 is above the winners'
75%. The 3:00 and 4:00 m_inc gaps are in our favour. The gaps that remain:
- energy at 1:00 (one solar before the lab against three);
- builders at 2-3:00;
- a metal bank at 4-5:00 that goes unspent (333 / 575 against 116 / 302).

## Measures
- Army at 4:00: median 440 (swe386-390: 361). Killed/lost 1020 / 1668 (817 / 2262).
- Extractors at 3:00: 7, 8, 7, 7, 6.
- Kind 8 acts for constructors, not for the commander as in the winner's game.
- Next:
  1. Fix the crash (lab death with guards on it).
  2. A last-seen enemy army record, with an estimate of the unseen army. It feeds the lab's fighter value and the attack
     decision.
  3. Home defence that counts the buildings at stake, and towers at far spots.
