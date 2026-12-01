# Spectator summary: swe406-410 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code under test (vs swe401-405): (1) pickets join a defence op if they can arrive within the fight time plus the time the
raider needs to kill the building it stands on; (2) the lab's fighter valuation counts that a fighter passed over comes
only after the alternative's build time. The opener was the same in all five (vehicle plant standing ~0:55, constructor,
Rover, then the Blitz decided at 1:35-1:37). Notes: [swe406](swe406.md), [swe407](swe407.md), [swe408](swe408.md),
[swe409](swe409.md), [swe410](swe410.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | army at stop (true ratio / r) | army+bldg | killed/lost | dmgm out/in | real? |
|---|---|---|---|---|---|---|---|---|---|---|
| swe406 | bot (Grunts) | 5:00 | damage share 0.17 | 31.8 / 20.4 | 13 / 8 | 722 / 344 (2.10 / 5.0) | +30% | 86 / 265 | 110 / 544 | trade real (4 buildings to 2 Grunts), position false |
| swe407 | vehicle (Incisors) | **6:00** | damage share 0.36 | 29.9 / 22.7 | 12 / 9 | 1021 / 815 (1.25 / 1.0) | +7% | 240 / 322 | 271 / 482 | mostly false: an attack in flight |
| swe408 | vehicle (Incisor, Rascal) | 5:00 | damage share 0.30 | 22.7 / 20.4 | 9 / 8 | 660 / 720 (0.92 / 1.1) | +22% | 146 / 477 | 299 / 696 | **real**: raiders at our base from 3:09, army behind at 3:00 and 5:00 |
| swe409 | bot (Grunts) | **7:00** | damage share 0.29 | 39.7 / 24.9 | 16 / 10 | 990 / 594 (1.67 / 2.6) | +30% | 215 / 231 | 246 / 589 | false on position, real on waste (bank 1515, energy waste 233/s) |
| swe410 | bot (Grunts) | 5:00 | damage share 0.27 | 36.4 / 20.4 | 15 / 8 | 440 / 562 (**0.78 / 3.3**) | +26% | 86 / 181 | 106 / 292 | **real on army**: the lab stopped fighters at 3:35 |

0 wins, 5 swing stops, all on damage share. No crash, no access violation, no lab death.
- Income at the stop ahead in all five (+11% to **+78%**; swe401-405: +0% to +56%); army+buildings ahead in all five
  (+7% to +30%); army ahead in three (1.25x-2.1x), behind in two (0.92, 0.78).
- Two games lasted past 5:00 (6:00, 7:00); in swe401-405 one did.
- Exchange: killed **773**, lost **1476** (swe401-405: 861 / 1946); dmgm **1032 out / 2603 in** (1307 / 2766).
- Buildings lost to raiders: 4, 3, 6, 5, 4 = **22** (swe401-405: 23). Not fewer.

## What the changes did
### Change 1 - pickets join defence ops
| | 406 | 407 | 408 | 409 | 410 |
|---|---|---|---|---|---|
| defence op sizes at start | 3, 4, 5 | 6, 7 | 2, 5, 3 | 1, 5, 1, 3 | 1, 1 |
| `pickets join` lines | 1 | 0 | 1 (2 pickets) | 1 | 0 |
| raiders killed by ops | 3 Grunts | 2 Incisors | Incisor x2 (+ Rascal hurt) | 4 Grunts | 2 Grunts |
| buildings lost before/during the op | 4 | 3 + a Blitz | 6 + a Blitz | 5 | 4 |

**Acts, partly.** In swe401-405 every op started with 1 unit and most ended `target gone, killed 0`. Now 9 of 14 ops
started with 3-7 units and almost every op killed its raider (killed 43 or 120 at the end). But **the raider still kills
one or two buildings before it dies**: the op starts on the first kill (swe406 3:40: radar and solar died during the op's
first 3 s; swe408 3:09: the op started 2 s before a solar 273 from base died), and the chase takes 13-46 s (swe407 4:13: 7
Blitzes for 31 s against one Incisor, two extractors and a Blitz lost meanwhile; swe408 4:39: 46 s, chased to (4344,1663)
in BARb's half). `pickets join` fired only 4 times in 5 games. When the army is split into one-Blitz raids or is 2-3 units,
the op is 1 unit again (swe409 5:31: `ops 3 [1@...]`, `1 pickets join ... units 1`; swe410 3:18 and 3:32 `units 1`).

### Change 2 - the lab's fighter valuation
| | 406 | 407 | 408 | 409 | 410 |
|---|---|---|---|---|---|
| first Blitz decided | 1:37 | 1:35 | 1:36 | 1:35 | 1:35 |
| army 2:00 ours / BARb | 141 / 43 | 141 / 0 | 141 / 146 | 141 / 86 | 141 / 86 |
| Blitzes by 5:00 | 6 | 8 | 7 | 6 | **4** |
| constructors after 3:30 (lab) | 3 | 2 | 3 (+ Rover) | 3 (8 by 7:00) | 3 |
| behind in army by 4:00/5:00? | no (1.5, 2.1) | no (2.2, 2.3) | **yes at 3:00 (0.65) and 5:00 (0.92)** | no vs BARb; behind the winners 6-7:00 | **yes at 5:00 (0.78)** |

**Acts at 2:00, not after 3:30.** The first Blitz is now at 95-97 s in every game (swe401: 2:18) and the army at 2:00 is
141 in all five (winners 107 +- 82). From ~3:30 the lab goes back to constructors in every game; in two of five it then
fell behind BARb's army (408, 410), and in 409 the late constructors fed a metal bank of 1349-1515.

## Common failures, ranked by impact
### 1. The lab and the Director read "no threat" while BARb builds its army (408, 410; also 409 at 6-7:00)
The lab plans against the enemy it has seen: swe410 4:41 `armcv as constructor (value 1019 per metal 6.26; ... E 0/143;
per type ours/theirs corak 880/196) | ... armflash 2.18` - BARb then built 476 metal of army in that minute (86 -> 562) and
the army was 0.78x at the stop. swe408 3:31 `armcv per metal 2.53` vs `armflash 1.48` with BARb at 386 vs our 251. The
Director's inference is no better: swe410 5:00 `inferred threat 2 (lab ceiling 34, income ceiling 2 ...) their income
~10.7` (truth 20.4) -> r 3.3 vs a true 0.78. Their income estimate equals our own to the decimal in 407 (3:00, 5:00) and 410
(3:00, 4:00), and is from **1 spot looked at** in 406, 409, 410 (`spots taken/looked 1/8.6`) - half or double the truth.
- Sight gap: a player infers BARb's income and its lab's output from the clock and the spots taken on its half; Anarvā has
  neither when it hasn't looked (SCRIPT_SIGHT: their income, their production since the lab stood).

### 2. Raiders still take 1-2 buildings each before the op kills them (all 5; ~22 buildings, most of damage-in)
See change 1. Ops are larger but start on the first kill, chase for 13-46 s, follow the raider into BARb's half, and send
reinforcements to predicted points off the map (408 `reinforce (-1370,3064)`, op ended at (-366,-119); 410 `reinforce
(-859,6028)`, ended at (-1686,4255)). Pickets churn: up to 16 `[ANV-PICKET]` re-assignments in 6 s (409 5:27-5:33), with
values `4-95 > its value in the army 0`; extractors with a picket assigned a minute earlier died unguarded (406
(2464,3808) 4:06 -> died 5:02).

### 3. A lead is not spent: no attack, one-Blitz raids, metal and energy banked (406, 409, 410; 407 partly)
`attack=0` in every minute of four games at true ratios up to 5.1x (409 4:00, 410 4:00). swe406 4:58 `stay home: raid spot
(7616,2016) worth 159 gain 102 (strength 6.9 vs defence 2.5) <= home 361 (3.1 raiders due, 8 fighters)`; swe409 6:46-7:02
nine one-Blitz raids, killed 43; swe410 one Blitz lost to a tower on a 68-s one-Blitz raid. The only army attack was swe407
4:51 (7 Blitzes, `value 4218`) - **pulled back on `strength 14.2 x trade 1.0 <= defence 14.3`**, a 1% difference - and 5:49
(8-9 Blitzes, in flight at the stop). Metal bank 1424 (407 6:00), 1349-1515 (409 6:00-7:00); energy WASTE in every game
(52-233/s), converters only from 6:00.

### Also
- Constructors 7 vs 6.7 at 5:00 (winners) in 409/410 - the lab's late constructors don't show up as spending.
- `[ANV-IDLE] armflash>corgator still hit x3 | moving hit x5` (407): Blitzes hit while standing against an Incisor;
  check_game `units standing still under fire` in 406, 407, 408, 410.
- vs winners: energy at 1:00 50 vs 77 in all five (check_game NEXT JOB every game); factories 1 vs 1.0-1.3 from 5:00.

## Top recommendation
**Give the lab and the Director one enemy-army estimate that a player would have: what BARb's lab can have produced since
it stood, bounded by an income inferred from the clock and the spots on its half (not from the 1 spot we looked at, and
never our own income).** Use it in the lab's fighter value in place of `E` (seen) and in r. In 408 and 410 the lab chose
constructors against `E 0/143` while BARb was building 386-562; in 406/409 the same estimate (r 4.4-5.0, true 2.1-5.1)
would have shown the lead that `stay home` refused to spend. Fixing this one input acts on failures 1 and 3 together; the
raider response (failure 2) is next - start the op on the raider's approach, not on its first kill.
