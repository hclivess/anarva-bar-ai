# Spectator summary: swe401-405 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code under test (vs swe396-400): the enemy-army inference is `min(lab ceiling, income ceiling)` - what their labs can have
made since they stood, and what their estimated income buys after their buildings - in place of the floor that read our
own army back. The opener was identical in all five (spots 0:09/0:23, solar 0:33-0:34, vehicle plant standing 0:55-0:56).
Notes per game: [swe401](swe401.md), [swe402](swe402.md), [swe403](swe403.md), [swe404](swe404.md), [swe405](swe405.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | army at stop (true ratio / r) | killed/lost | dmgm out/in | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe401 | bot (Grunts) | 5:00 | damage share 0.16 | 23.8 / 20.4 | 10 / 8 | **801 / 86 (9.31 / 2.0)** | 86 / 436 | 122 / 621 | base real, army false: 2 Grunts took 5 extractors + a solar against 1-unit ops; a 9x army at home |
| swe402 | vehicle (Incisors, Rascal) | 5:00 | damage share 0.33 | 24.9 / 20.4 | 10 / 8 | 911 / 480 (1.90 / 1.0) | 266 / 365 | 297 / 609 | mostly false: the first attack (7 Blitzes) left at 4:45 and was cut by the stop |
| swe403 | vehicle (Incisors) + towers | 6:00 | damage share 0.40 | 22.7 / 20.4 | 9 / 8 | 1083 / 680 (1.59 / 1.3) | 260 / 642 | 510 / 758 | real 3-5:00 (2 Blitzes into towers, an Incisor took a constructor + 4 extractors), false at 6:00 |
| swe404 | bot (Grunts) | 5:00 | damage share 0.26 | 31.8 / 20.4 | 13 / 8 | 220 / 344 (0.64 / 0.5) | 129 / 262 | 162 / 469 | army real: 2 Blitzes all game, 5 constructors 3:04-4:41; economy +56% |
| swe405 | vehicle (Rascal, Incisors) | 5:00 | damage share 0.41 | 20.4 / 20.4 | 8 / 8 | 538 / 746 (0.72 / 1.3) | 120 / 241 | 216 / 309 | real, narrowly: weakest economy, r too high |

0 wins, 5 swing stops, all on damage share. No crash, no access violation, no lab death.
- Income at the stop ahead or even in all five (+0% to +56%); army ahead in three (1.6x, 1.9x, **9.3x**).
- Exchange: killed **861**, lost **1946** (swe396-400: 798 / 1381). dmgm 1307 out / 2766 in.
- **Most of the damage in is buildings to 1-3 raiders, not army fights**: extractors/solars/constructors lost to raiders
  in every game (401: 6, 402: 3, 403: 7 incl. a constructor, 404: 5, 405: 2).
- vs the 106 1v1 winners (`runs/vs_winners_401-405.txt`): top gaps energy at 1:00 (50 vs 78), metal income at 1-2:00,
  extractors and energy before the lab, builders at 3:00 (3 vs 5); our 3:00 income is *above* theirs (18.1 vs 12.6).
  Army 4:00 median 459 vs 602, 5:00 660 vs 826.

## What the change did
| | 401 | 402 | 403 | 404 | 405 |
|---|---|---|---|---|---|
| r, 2-5:00 | 0.4 3.5 4.8 2.0 | 1.0 0.7 1.8 1.0 | 1.0 0.7 1.3 0.9 (6:00 1.3) | 0.4 0.5 0.6 0.5 | **8.3** 2.1 1.3 1.3 |
| true ratio, 2-5:00 | 0.72 2.56 4.26 9.31 | 1.19 1.72 1.79 1.90 | - 1.05 0.92 1.14 (1.59) | 0.36 1.28 0.73 0.64 | 0.21 0.95 0.91 0.72 |
| inferred (lab, income) at 5:00 | 7 (32, 7) | 16 (26, 16) | 14 (17, 14) | 4 (8, 4) | 6 (10, 6) |
| their income est. = ours | no | **4:00, 5:00** | **3:00, 4:00, 5:00** | **4:00** | no |
| attack>0 | never | never | 4:00 (2-Blitz op into towers) | never | never |

**Verdict: the change acts** - r is no longer pinned at 1.0 (1 of 20 game-minutes 2-5:00 read exactly 1.0 against
16 of 20 in swe396-400) and is within ~35% of the truth in 12 of 20. It fails in three ways:
1. **Lab ceiling starts at 0 until we see the plant** (403 at 4:00: ~34 vs 360 real; 404 at 4:00: 0 vs 301; **405 at
   2:00: r 8.3 vs a true 0.21**). Every opponent has a lab by ~1:00; a player counts from the clock, not from the sighting.
2. **Their income estimate falls back on ours** when few of their spots were looked at (402/403/404: equal to the
   decimal), so the income ceiling reads our own army back (402 5:00: inferred 16 = allPow 16.5, r 1.0 vs true 1.9).
3. **Income spent on constructors counts as army** (401: BARb 12 constructors and 86 of army; inferred 7 strength,
   r 2.0 vs 9.3). And `lost track 0` forgets units seen a minute before (402, 404 at 4:00).
r is still not what decides the bad outcomes below: in 401 r 3.5-4.8 gave `attack=0`; in 404 r 0.5 still gave
constructors.

## Common failures, ranked by impact
### 1. Raiders kill buildings because the response is one unit at a time (all 5; ~60% of damage in)
Every defence op against a Grunt, Rascal or Incisor started with **1 unit** and was reinforced +1 at a time; the raider
left (`target gone`) and came back to the next extractor while 4-12 units stood at home (`none=4-12`).
- swe401: `op enemy 26365 ... strength 1.7 units 1` 3:20 -> target gone, killed 0; `op enemy 18325 ... value 2015 units 1`
  3:31 -> 27 s to kill it; again 4:01. Two Grunts (86 metal) killed 5 extractors and a solar (dmgm in 621 vs out 122)
  while the army was 2.6-4.3x BARb's.
- swe404: three ops `units 1` 3:10-4:30 (`op enemy 8635 ... value 1297 units 1` -> target gone, killed 0); 4 extractors lost.
- swe403: `skip enemy 15116 at (839,5393) value 5721: strength 1.8 vs defence 4.3` (x3) - the Incisor was worth 5721
  and skipped because 3 Blitzes were away; it killed a constructor (1402 damage) and 3 extractors.
- swe402/405: `op enemy 25071 (Rascal) units 1` (402, twice, once reinforced to `(-2091,6441)`, an off-map point);
  `op enemy 14743 strength 0.5 units 1` (405) -> target gone.
- Pickets churn: `[ANV-PICKET] armflash -> (944,2368)` at 3:20 in swe401; that extractor died at 4:12.

Why fights trade evenly: the Blitz itself trades well (`armflash dealt/got` 3.12 in 401, 1.49 in 405, 1.82 at 4:00 in 405)
or about even against Incisors (1.18 in 402, 0.91 in 403 where it fought towers and the commander). The bad damage-metal
trade comes from the buildings, not from the Blitz fights. Rovers as fighters trade 0.13-0.42 every game (405 made three
`armfav as fighter` at 3:34-3:44).

### 2. The army does not attack while ahead (401, 402, 403)
`attack=0` in every minute of every game but one (403 4:00). swe401 at 5:00: `stay home: raid spot (6880,2384) worth 171
... <= home 3113 (0.0 raiders due, 8 fighters)` - home valued 3113 with no raider due and the two Grunts dead, against
BARb with 12 constructors and 86 of army. The first army-sized ops came at 4:45 (402, 7 Blitzes) and 6:17 (403, 9
Blitzes), both cut by the stop. One-Blitz raids on far spots (401: 8 at 4:20-4:30, killed 0) are not an attack.
swe403's one attack was the wrong one: `skip enemy 13667 ... strength 3.8 vs defence 9.0 gain -126` then in the same
second `op enemy 13667 ... defence 2.5 strength 3.0 units 2` - two defence readings for one target; 2 Blitzes lost to
`corllt`, killed 0.

### 3. The lab builds constructors while behind, against its own enemy estimate (404, 405)
swe404: army 220 from 3:00 to 5:00 (true ratio 1.28 -> 0.64), the lab made 5 constructors and a Rover:
`armcv as constructor (value 1299 per metal 4.53; ... E 0/287) ... armflash=1.87`. The lab plans against `E 0/143-287`
(what it has seen) while the Director's r read 0.5-0.6 - two enemy estimates in one AI; the lab doesn't use the
inference under test. swe405 the same with r too high (1.3 vs 0.72). Plus 4 solars at once at 4:00 in 405 (energy
stall 158/s, then waste 116/s) and no converter before 4:40-5:42 in any game (energy WASTE 27-140/s).

### Also
- Commander `hold/defend at (-1,-1)` (61-114 s walks): 403 x4, 404 x6; 0 in 401, 402, 405.
- The swing on cumulative damage share stopped 402 and 403 while ahead on army and army+buildings (+11%, even) - and both
  attacks in flight; noted, not a reason to discount the raids.

## Top recommendation
**Answer a raider in our field with the whole force needed to kill it before it leaves, at once.** Size the defence op
from the target's facts against ours (its hp and speed, our units' dps, speed and distance: time to kill must be shorter
than the time it takes to reach the next building or leave sight) and commit the idle home units that meet that, instead
of 1 unit grown +1 at a time; keep the op on the raider's predicted path rather than dropping it on `target gone`. This is
the source of most damage-in in all five games (the swing's own stat), and once raiders die quickly the home value that
holds a 2-9x army (`home 3113`, failure 2) has less to protect - fix 2 next, by making the home value fall with the
threats actually present.
