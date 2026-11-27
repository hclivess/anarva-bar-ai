# Spectator summary: swe226-230 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Notes: [swe226](swe226.md), [swe227](swe227.md), [swe228](swe228.md), [swe229](swe229.md), [swe230](swe230.md).
vs winners: `runs/vs_winners_226-230.txt`. All five compiled (no `ERR  :`). All five stopped by swing.py; none won.

## Mechanism verdicts
1. **TailGrowth (brain.as): acts, but only at non-pair starts.** (1189,2858): lab 89 s / 3 solars in swe221 -> 63 s / 1
   solar in the plan; built at 66-70 s in all five games (winners 70-82 s; vs_winners lab_s med 69 vs 64). Factories at
   1:00 now 1 vs 0.9 (the -3.7-spread gap is gone). The extractor-pair starts (832,2392) 56915 and (1024,2528) 57693 are
   unchanged to the digit (lab 95-96 s after 5 solars, plan eInc 130): the tail term is not reached there. So the start
   stayed at (1189,2859), 390 from the winners' (936,2562), and the 3rd-nearest spot is 551 (winners 188-381).
2. **Spare energy at a full bank (BPVAL): acts.** Gains > 0 at near-full banks where the old rule read 0: swe226 f=3492
   gain 1.6 V 422 (E 1084/1300, income 100, pull 56, planned 155); swe228 V 494-2608; swe230 gain 1.2 V 152 at E 1441/1450.
   The nano was **picked** once (swe228, 228-229 s, E 1446/1450, `armnanotc=105-109` vs `armmex=274`) but never built:
   50 frames later the same builder valued it 163 against an extractor at 25. Never picked while energy was short
   (all short-energy picks at 1e12). Zeros at a full energy bank are the metal side (metal bank spent), which is right.

## Per game
| game | BARb lab | stop | reason | army ours/BARb | m_inc ours/BARb | e_inc 1:00/2:00 | m bank 1:00/2:00 | builders 2:00/3:00 | dry spell | idle stronger | lab done / 1st unit | 3rd mex |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| swe226 | corvp | 3:00 | army 155 vs 386 | 155/386 | 13.5/11.2 | 50/100 | 624/230 | 2/2 | none | no (weaker) | 66 s / Rover 75 s | 133 s |
| swe227 | corlab | 4:00 | damage 0.16 | 691/344 | 15.8/15.8 | 50/80 | 750/428 | 2/3 | 121-133 s | 3, 4 | 70 s / Rover 79 s | 118 s |
| swe228 | corlab | 4:00 | damage 0.30 | 660/301 | 15.8/19.2 | 50/120 | 734/152 | 2/3 | 88-89 s | 3, 4 | 69 s / cv 100 s | 137 s |
| swe229 | corlab | 3:00 | army 141 vs 258 | 141/258 | 15.8/13.5 | 50/120 | 734/156 | 2/3 | 88-89 s | no (weaker) | 69 s / cv 100 s | 137 s |
| swe230 | corlab | 4:00 | damage 0.20 | 770/301 | 13.5/18.1 | 50/120 | 640/111 | 2/3 | none | 3, 4 | 66 s / cv 95 s | 124 s |

Commander [ANV-MEXEXEC] after 55 s: swe226 518, 763; swe227 779, 487; swe228 682, 826, 313; swe229 678, 819; swe230 486,
873 (1362 from base at 3:00). Start: (1189,2859), value 62220, in all five.

## vs winners (runs/vs_winners_226-230.txt, 106 1v1 winners)
Largest gaps (in winners' spreads): 1:00 energy 50 vs 78 (1.65); 2:00 metal income 6.6 vs 8.0 (1.17); 1:00 metal income
6.6 vs 7.7 (1.0); extractors before the lab 2 vs 3; energy buildings before the lab 1 vs 3; builders at 3:00/4:00 3 vs
5/6; 2:00 extractors 2 vs 3. At 4:00 our army is above the winners' (691 vs 602) and our extractors below (6 vs 9).

## Top issues, ranked
1. **A larger army stands while 1-2 Grunts kill outer extractors** (swe227, 228, 230; swe230: one Grunt killed 3
   extractors and a Rover in 46 s while 8 fighters stayed home). The Director values home at 0-50 and raids negative, so
   the army does nothing; a seen raider on our extractors is not counted as a target. This cost the damage share in all
   three 4:00 stops and turned a 72% (3:00) game into 43%. Also enemyArmyKnown stays 43-86 against a real 172-344.
2. **Energy at 1:00 is 50 against 78, and the opening has 2 extractors + 1 solar before the lab** (winners 3 + 2-4).
   The pair starts' plan still builds 5 solars before a 95 s lab, so the start is not at the pair and the 3rd extractor
   comes at 118-137 s (winners 48-52 s). TailGrowth must reach the pair starts' plan.
3. **Metal at 2:00 is 6.6 against 8.0**: same cause as 2 (two extractors to ~2:00); metal bank 111-230 at 2:00 means
   it is spent, not floating.
4. **Builders 3 vs 5-6 at 3:00-4:00**, while swe229 took a 3rd Construction Vehicle with the enemy army read as 0 and
   ended with one fighter at 3:00 against 258. The production choice needs the inferred enemy army (lab type x time).
5. **Commander trips 680-1360 out** in minutes 1-3 (winners' commanders build solars at base at 79-102 s).
6. **Full energy bank still priced as scarce**: 49-88 of 80-191 full-bank picks at pE 0.0692; solars picked at a full
   bank (swe227 211-219 s). And a picked nano was dropped 50 frames later as the builder walked (swe228).
7. **Rovers as fighters** against an Instigator (swe226: 6 lost in 8 s). Micro at 4:00: units hit without replying /
   outranged (swe227, swe230).
8. Log blind spot: the `[ANV-BPVAL]` 10 s throttle is shared across types, so the second lab hides the nano's lines.

## Sight gaps
No new script-blind fact. The repeated gap is inference: the enemy army read 0-86 against a real 129-386 (a player counts
a bot lab's output from the clock). In swe226 the production model (corfav 318 + corgator 297) and ANV-CHECK (120) differ
5x on the same state. BARb's energy stalls (bank 0-2 at 2:00-3:00 in four games) are hidden from players too.
