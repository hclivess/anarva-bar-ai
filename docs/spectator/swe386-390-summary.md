# Spectator summary: swe386-390 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code under test (vs swe381-385): (1) JobTime - a job's time includes when its metal/energy can be paid; (2) assist kind 7
(help a frame another builder builds); (3) ConverterDraw - converters' energy counted as free; (4) OrderedBuildPower - labs
and nanos valued on the spending left after the ordered ones; (5) T2 horizon in Tech::Allowed; (6) CatchTime raid recall.
Opener identical in all five: extractors at spots 50 and 45, a solar at 0:23, vehicle plant 0:34-0:35, lab standing 56 s.
Notes per game: [swe386](swe386.md), [swe387](swe387.md), [swe388](swe388.md), [swe389](swe389.md), [swe390](swe390.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe386 | vehicle (Incisors) | 5:00 | metal income 23.7 vs 27.2 | 23.7 / 27.2 | 10 / 11 | 5 / 4 | 476 / 506 | 240 / 409 | partly: out-expanded from 3:00, 4 extractors lost to 1-2 Incisors |
| swe387 | vehicle (Incisors, Brutes, Leveler) | 6:00 | damage share 0.18 | 22.7 / 18.1 | 9 / 7 | 4 / 4 | 815 / 1340 | 120 / 883 | **real**: Rovers spent raiding BARb's base, 5 home extractors to 2 Incisors |
| swe388 | vehicle (Incisors) | 5:00 | damage share 0.25 | 22.7 / 20.4 | 9 / 8 | 7 / 4 | 330 / 626 | 240 / 336 | partly: the lab made only constructors from 3:21 (enemy known 26) |
| swe389 | bot (Grunts) | 6:00 | damage share 0.25 | 31.8 / 20.4 | 13 / 8 | 4 / 9 | 925 / 594 | 131 / 270 | mostly not: ahead on every total; metal bank 1617/1750 unused |
| swe390 | bot (Grunts) | 5:00 | damage share 0.13 | 31.8 / 18.1 | 13 / 7 | 5 / 4 | 722 / 852 | 86 / 364 | partly: 2 Grunts took 4 extractors; BARb's army 852 vs known 129 |

0 wins, 5 swing stops (4 on damage share). Economy is ahead in 4 of 5 at the stop (income +11% to +76%), and
army+buildings ahead in all 5. **Every game is lost on the exchange**: killed 817 in total against 2262 lost.

## What the changes did
| change | 386 | 387 | 388 | 389 | 390 | verdict |
|---|---|---|---|---|---|---|
| (1) JobTime: extractors at 3:00 (winners 6.3) | 6 | 7 | 8 | 6 | 8 | **acts**: mean 7.0 vs 6 max in swe381-385; never an Advanced Solar; cost a metal stall (swe386 10.9/s at 4:00, swe390 21.9/s at 3:00) |
| (2) assist kind 7 | no | no | no | no | no | **never acts**: `assisting 0` in every summary; same-site re-orders are retakes of lost extractors |
| (3) ConverterDraw | 70 E/s | 140 E/s | - | - | - | acts when converters stand (386, 387); 388-390 built none while wasting energy (277/s, 125/s, 56/s) |
| (4) OrderedBuildPower: nanos / metal bank at stop | 0 / 335 | 1 / 560 | 1 / 74 | 2 / **1617** | 1 / 741 | acts, too slowly: the bank fills (swe389 1617/1750 at 6:00); `no unit adds value` x62 (387), x43 (389) |
| (5) T2 horizon | not yet | not yet (1.29x) | not yet (1.48x) | **building at 5:49 then not yet at 5:57** | not yet | acts; never builds T2; returns above 1x still "not yet" (387, 388); flips with the bank (389) |
| (6) CatchTime recall | none | 1 (wrong way) | 1 (killed the Incisor) | 9 | 5 | **acts from 388**: brings raids home to the raider; the op it feeds then kills one unit and ends `target gone` |

## Common failures, ranked
### 1. Ops on a home raider end `target gone` with one kill while the raider takes extractors (all 5)
Extractors lost to one or two raiders before the stop: 386 4, 387 5, 388 3, 389 1, 390 4.
| game | evidence |
|---|---|
| swe386 | ops on Incisor 3:47 `pulled back` after 10 s at the **off-map position (14357,1162)**; 3:59 and 4:34 `target gone`, killed 120 each |
| swe387 | 4:08 (3 units) `pulled back` after 5 s; 4:26 and 5:37 (8 units) `target gone`, killed 120 each; extractors lost 4:02-5:49 to Incisors 7771 / 26684 |
| swe389 | 4:12 op sent 815 metal, `target gone` 4:43, killed 43; 4:49 sent 894, `target gone` 5:21, killed 43; 10 of 10 ops ended `target gone`/`pulled back` |
| swe390 | 3 ops on Grunts 6494 / 25898 with 1-2 units, `target gone` after 16-22 s (43, 0, 43 killed); Grunt 25898 took spots 68, 62, 54 and a solar 3:39-4:15 |

Raiders are faster than the units sent (Rovers, Blitzes and Grunts against Incisors). An op that ends when the target
leaves its sight never catches them, and no tower guards a far extractor (LLT 0 vs the winners' 1.7 by 3:00 in every game).

### 2. The enemy army is forgotten: `enemyArmyKnown` is 5-25% of the truth (all 5)
| game | t | truth | known | ratio | effect |
|---|---|---|---|---|---|
| swe388 | 4:00-5:00 | 506 / 626 | 26 / 26 | 14.4 / 14.5 | the lab made only constructors from 3:21 (fighter 5.97 vs constructor 9.83 per metal); army flat at 330 |
| swe389 | 5:00 | 594 | 43 | 13.2 | the late units were Rovers "as scout" (37.53 per metal); no attack with a 56% army lead |
| swe390 | 5:00 | 852 | 129 | 1.3 | raid=6 into BARb's half while it had more army |
| swe386 | 4:00 | 626 | 146 | 2.1 | - |
| swe387 | 5:00 | 710 | 240 | 3.0 | an 8-unit raid into Brutes and a Leveler, 9 Rovers lost |

Units seen once are dropped when they leave sight. A player keeps counting what they saw and adds what BARb's lab time
and income could have made. **Still blind**: there is no last-seen army record and no estimate of the unseen army.

### 3. Rovers are sent alone or in a stream into BARb's half (387, 389, 390; 386 too)
- 386: six one-unit raids 4:20-4:30, killed 0; Rovers lost at (5873,1837) and (5769,2287).
- 387: 13 Rovers 4:02-6:06; an 8-unit raid on (7536,784) 4:52-5:28, `pulled back ... killed 0`; Rovers lost 5:25-5:34 to
  Brutes and a Leveler. A constructor was sent to build an **Eye at (5692,868) beside BARb's base** (105 s walk) and was
  killed 5:54 by a corllt; a second got the same order at 6:00.
- 389: Rovers picked "as scout" 5:19-5:55 (four in 36 s); lone Rovers lost at (6057,1191) and (5511,1339), the last to a
  corllt. Commander Eye order 5:10, `no site or target`.
- 390: Rovers "as scout" 4:46-5:05 after fighters had been valued 12-22 per metal.

### 4. Energy waste with no converter, and base solars from constructors (386, 388, 389, 390)
388: five base solars "in 30-33 s" by constructors 4:17-4:29, then `WASTE 277.0/s`, bank 2038, converter `no site or
target`. 389: WASTE 110.7 / 124.8 / 76.4 at 4-6:00 with 0 converters. 386: WASTE 103.5/s together with a metal STALL
10.9/s at 4:00.

### 5. Smaller defects
- **Commander `hold/defend at (-1,-1)`** (no position): swe388 x5 (3:00-4:42), swe390 x1 (3:40); as in swe382-385.
- **Opener re-send `command not taken`** at 0:25 / 0:36 in 4 of 5 games, and builder fails up to 11 per game (swe390: 5
  `command not taken`, 3 radars `expired`/`nothing stands there`).
- **Energy 50 at 1:00 against the winners' 77** in all five games: the NEXT JOB in every check_game.
- **Constructors**: 3 from 2:05 to 5:03 in swe389 (winners 4.5 at 3:00, 6.7 at 5:00), but 7 in swe388.

## Sight gaps (all five)
| gap | games | class |
|---|---|---|
| Enemy army not remembered after it leaves sight (known 26-240 vs truth 506-1340) | all | player sight (seen earlier) - **script-blind: no last-seen record** |
| Unseen enemy army not estimated from BARb's lab time and income | all | inferable to a player |
| BARb's income / extractor count not estimated (spots seen taken) | all | inferable to a player - not logged |
| Raiders at far extractors not seen until they hit (radars expired / killed at 0.09) | 390, 386 | player radar - our radar is late (0 vs 1.0 by 3:00) |
| Towers and Brutes met by our raiders not priced in the raid or Eye site | 387, 389, 390 | in sight, not used |
| BARb's lab type (bot vs vehicle) from the first units seen | all | inferable at 2:00 |

## Top vs_winners gap
`runs/vs_winners_386-390.txt` (ours min/median/max against the winners' 25/50/75%):
```
1:00 e_inc             50/50/50               70.0/78.0/87.0
1:00 mex               2/2/2                  2.0/3.0/3.0
2:00 m_inc             6.6/6.6/8.9            7.7/8.0/8.9
2:00 builders          2/2/2                  3.0/3.0/4.0
3:00 m_inc             15.8/18.1/20.4         10.3/12.6/14.9
3:00 mex               6/7/8                  4.0/6.0/7.0
3:00 builders          3/3/3                  4.0/5.0/6.0
4:00 army              330/361/617            480.0/602.0/720.0
4:00 m_bank            357/363/373            38.0/116.0/290.0
5:00 army              476/722/767            648.0/826.0/1032.0
5:00 m_bank            335/404/741            106.0/302.0/527.0

largest gaps (|ours - winners| / winners spread):
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  3:00 m_inc         ours 18.1     winners 12.6     gap 1.20
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  4:00 army          ours 361      winners 602.0    gap 1.00
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
  energy_before_lab  ours 1        winners 3.0      gap 1.00
  3:00 builders      ours 3        winners 5.0      gap 1.00
```
The 3:00 m_inc gap is in our favour (18.1 vs 12.6). The real gaps: energy at 1:00 (one solar before the lab against the
winners' three), army at 4:00 (361 vs 602), and the metal bank at 4-5:00 (363-404 vs 116-302), which is unspent.

## Measures
- Extractors at 3:00: mean 7.0 (swe381-385: at most 6); income at 3:00 above the winners' 75% in all five.
- The army and the exchange did not improve: killed/lost 817 / 2262 over the five games.
- Next: an op on a raider has to catch it, which means remembering it, its speed against ours, and towers at far spots.
  Next is a last-seen enemy army record with an estimate of the unseen army (sight gap 1). Then the energy at 1:00.
