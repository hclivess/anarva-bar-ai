# Spectator: swe252x g00 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Batch swe252-256, first run (change: script 77f9ccc - the Bottleneck "carried" gate is gone; Value() charges the lab's
production lost while the energy bank is dry, and the opener compares "lab now" against "one more producer first" by plan
value). This run was renamed swe252x and the batch stopped after it, on this note's alert. The fixes that followed are
40ff1a1 (the lab-now plan pays the commander time its post-lab solars take) and 7459c47 (what goes before the lab is
chosen by value difference alone; `min(gain, diff)` favoured far spots). Compiled, no `ERR  :` line.

Stopped by swing.py at **5:00** on **damage share 0.29 vs 0.71**. At the stop:
- metal income **23.8 vs 20.4** (ahead, the best 5:00 of swe236-251), energy 190 vs 225;
- army **1131 vs 258**; buildings 2065 vs 2490; army+buildings 4191 vs 3938;
- extractors 9 vs 8, BARb defM 360 (towers), ours 85 (one Sentry/LLT);
- damage out 553, in 1386: two extractors lost to Grunts (corak), (1408,2800) at 195 s and (2256,496) at 276 s (44% built).

The stop is on damage taken. Grunts walked into the base and the far expansion while the army of 11 stood at home
(`none=11` at 5:00).

## Start
(1408,2800), the same as swe247-251, but its plan has changed:

| | first steps | lab in plan |
|---|---|---|
| swe247-251 (value 61741) | `armmex[w0] armmex[w12] armmex[w1] armsolar armsolar armvp` | armvp@68 |
| swe252x (value 60818) | `armmex[w24] armmex[w12] armmex[w1] armsolar armsolar armvp` | armvp@93 |

- Every candidate now opens with `{t0 armmex: before the lab: spot N yields X before a constructor could build it, the
  lab loses 0}`, and most first steps walk 16-25 s. The planned labs range over 66-103 s; only (906,613) and (880,608)
  are below 70.
- The far-first order comes from the "yields before a constructor could build it" term. It ranks a far spot above the
  one next to the commander. 7459c47 targets this.

## Opener vs the winners
| ours | time | winners (57d1df6a, 18a2046b, ea25036b) |
|---|---|---|
| armmex (spot 30, **786 out**: `ANV-MEXEXEC f=2 armcom spot=30 ... dist=786`) | **27 s** | 10 s |
| armmex (spot 28, 153 out) | 36 s | 16 s |
| armsolar | 50 s (ordered 37 s) | 25 s |
| armvp | **73 s** (ordered **51 s**, 2 extractors, 1 solar) | 64-81 s |
| armsolar | 90, 101, 115 s (commander, after `ANV-SWITCH f=3153 armcom 13->4`) | commander solars 79-102 s |
| armcv (lab, first) | 104 s | 85-106 s |
| armmex (3rd) | **132 s** | 31-52 s |
| armcv | 143 s | |
| armmex | 153, 157, 176, 185 s | |
| Sentry (armllt) 229 s, armrad 282 s | | |

- Before the lab: 2 extractors and 1 solar (winners 3 and 2-3). The 3rd extractor was not before the lab.
- The first extractor at 27 s is the regression: swe247-251 had it at 12-13 s at the spot 3 out. With a walk of 786 the
  commander spent its first 24 s walking.

## The change: does it act?
- **The new line logs.**
  - At 0 s: `lab gap 52 E/s, 4.8 M/s; bank at lab 20 E vs 847 to close it plant by plant`.
  - At 51 s: `lab gap 32 E/s, 0.2 M/s; bank at lab 203 E vs 391`. The old gate would have failed here (203 < 391).
- **The decision went "lab now", with 1 solar:** `t=51s commander -> armvp (... 50 E/s covers its production ...; best
  first: armsolar -31 | nearest spot first: [... armvp@106 ... V 6717] vs lab now: [... armvp@70 ... V 6828])`.
  - The margin is 111 out of ~6800 (1.6%).
  - This is the swe250/251 branch.
- **The dry spell is back** (`ANV-EDEMAND` / `ANV-ENEED`):

  | frame | time | bank | demand | income |
  |---|---|---|---|---|
  | f=2225 | 74 s | 279 | 129 | 50 |
  | f=2706 | 90 s | **9** (`stall 1`) | | |
  | f=2729 | 91 s | **2** | 161 | 70 |
  | f=3035 | 101 s | 12 (`stall 1`) | | |
  | f=3057 | 102 s | 21 | 161 | 90 |
  | f=3368 | 112 s | 493 | 102 | 100 |
  | f=3677 | 123 s | 1060 | 97 | 120 |

  So the charge for lost production did not prevent the dry spell. It was ~12 s at near 0, and then the commander was
  switched to solars (105 s). The real cost is the 3rd extractor: it was pushed to 132 s.
- **Full bank before the lab order: ~0 E.** The bank was 447 at 37 s (`ENEED f=1105`) and 803 at 51 s (`f=1529`); it never
  reached the store before the order. That is better than the waiting branch (~1100 E lost) and the same as swe250.
- **After the dry spell the bank went to the store and stayed there.** 1060 at 123 s; harness 1238/1400 at 3:00,
  1416/1450 at 4:00, 1518/1550 at 5:00; check_game `energy WASTE 34.9/s` at 5:00. The three post-lab solars were one too
  many: about 20 E/s of income built after the deficit was closed.

## Minute by minute (harness)
| t | m_inc ours/BARb | e_inc ours/BARb | m bank ours/BARb | e bank ours/BARb | mex ours/BARb | con ours/BARb | army ours/BARb |
|---|---|---|---|---|---|---|---|
| 1:00 | 6.6 / 6.6 | **50** / 70 | 784 / 727 | 753/1050 / 1085 | 2 / 2 | 1 / 1 | 0 / 0 |
| 2:00 | 6.6 / 6.6 | 120 / 97 | 112 / 354 | 945 / 291 | 2 / 2 | 2 / 2 | 31 / 86 |
| 3:00 | **15.8** / 11.2 | 130 / 124 | 69 / 221 | 1238/1400 / **0** | 6 / 5 | 3 / 3 | 361 / 172 |
| 4:00 | 20.4 / 13.5 | 110 / 178 | 331 / 183 | 1416/1450 / 1579 | 8 / 5 | 3 / 5 | 801 / 258 |
| 5:00 | **23.8** / 20.4 | 190 / 225 | 651 / 320 | 1518/1550 / 981 | 9 / 8 | 3 / 7 | 1131 / 258 |

Extractors went from 2 to 6 between 2:00 and 3:00 (153-185 s). The two Construction Vehicles and the commander's far
walk (1327 from base at 180 s) recovered most of the opener loss.

## Commander
- From base: 165 at 0:30, 211 at 1:00, 309 at 1:30, 428 at 2:00, 980 at 2:30, **1327 at 3:00**, 1048, 1230, 539 at
  4:30, 397 at 5:00.
- `CommDefend: commander -> corak at (1344,2814), stake-risk 38` after the extractor at the start was lost (195 s).

## Army
- The first products were a Construction Vehicle (104 s), a Rover scout (`armfav as scout value 6580`) and a Construction
  Vehicle (143 s). Flashes came after a Grunt was seen (`armflash as fighter ... corak 0/143`).
- Army idle while stronger at minutes 3-5 (ratio 5.8, 12.9). At 5:00, `none=11`, and every raid was `stay home: ... gain
  -350 (strength 9.7 vs defence 20.5)`.
- Trades: `ANV-TRADE t=300s armflash dealt 324 got 280 (1.16)`. Two extractors were lost to single Grunts (`ANV-DEAD
  t=195s armmex ... nearestEnemy=corak@43`; `t=276s armmex ... (2256,496) fromBase=2458 ... corak@166`).
- The swing counts the damage share. Our losses were ~100 metal of extractors, BARb's 43, so the stop says more about
  undefended extractors than about the army.

## check_game.py
- FAIL:
  - energy waste (minute 5);
  - army idle while stronger (minutes 3-5);
  - army did not move (minute 2);
  - below top players' army (minutes 1-2);
  - behind the winners on extractors (1-5), constructors (1-5), factories (3-5) and energy (1-5).
- Where it started going wrong:
  - minute 1 energy 50 vs 77.3 (-1.9 spreads);
  - minute 1 extractors 2 vs 2.8 (-1.2);
  - minute 3 constructors 3 vs 4.5.
- vs winners at 5:00: extractors 9 vs 12.1, constructors 4 vs 6.6, energy 190 vs 256, army 1131 vs 863.

## Sight gaps
| t | BARb truth (harness) | Anarvā knew | class |
|---|---|---|---|
| 2:00 | lab, army 86, LLT (defM 90) | enemyArmyKnown 0, `armed mobile enemies seen: none` | **Inferable**: `earliest raid: corak from corlab at 117 s` was logged at 0 s |
| 3:00 | army 172, **e bank 0/1400** | 43 (`corak:1`), ratio 5.8 | Army **inferable** (seen 1, production since); the stall is **hidden from players too** |
| 4:00 | army 258, defM 270 | 43, ratio 12.9 | **Inferable**. Ratio 12.9 against a true 3.1 |
| 5:00 | army 258, mex 8, defM 360 | 0, ratio 1.0 | **Inferable**: the count fell back to 0 once out of sight (script memory, not sight) |

- No new script-blind fact. As in swe251, the known enemy army is not kept once out of sight. The raid's `defence 20.5`
  does count BARb's towers.
