# Summary swe381-385 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: (1) generators valued at two sites, beside the base and in the builder's reach where it stands (`[ANV-EVAL]`
armsolar@base / @here); (2) extractor value minus the energy its metal needs, lab/nano value bound by unspent metal and
energy (`[ANV-PROD] t=`); (3) a lab values no fighter's fight before the earliest possible raid (" early N"); (4) crash
fix (a core task removed before it is aborted).

Start (1283,3720) vs (6899,684) and the opener (armmex 0:09, armmex 0:23, armsolar 0:34-0:35, vehicle plant 0:35-0:56)
the same in every game. In all five the lab's first unit is a constructor (out 1:26-1:27) and its second is a Rover (1:27-1:28).
BARb opened a **bot lab** in swe381, 383 and 384 and a **vehicle plant** in swe382 and 385. No `ERR  :` line from the AI and no "Access violation".
Notes: [swe381](swe381.md), [swe382](swe382.md), [swe383](swe383.md), [swe384](swe384.md), [swe385](swe385.md).

## Results
| game | BARb lab | stop | stop stat | income ours/BARb | mex | builders | army | killed/lost | real? |
|---|---|---|---|---|---|---|---|---|---|
| swe381 | bots | 3:00 | metal income | 8.9 / 11.2 | 3 / 4 | 3 / 3 | 141 / 172 | 0 / 0 | partly: totals +39%, but metal 0 with energy full, no constructor on extractors |
| swe382 | vehicles | 5:00 | metal income | 18.1 / 20.4 | 7 / 8 | 5 / 4 | 555 / 866 | **0 / 103** | real: led at 3:00, then the army stood while two raiders hit the economy |
| swe383 | bots | 5:00 | damage share 0.35 | **22.7 / 22.7** | 9 / 9 | 5 / 7 | **330 / 258** | 129 / 262 | partly: level economy, army ahead, exchange lost to lone Grunts |
| swe384 | bots | 6:00 | damage share 0.20 | **22.7 / 22.7** | 9 / 9 | 5 / 10 | **770 / 301** | 129 / 365 | partly: 2.6x the army standing while Grunts take 4 extractors |
| swe385 | vehicles | 6:00 | damage share 0.37 | **26.0 / 20.4** | **10 / 8** | 7 / 5 | 691 / 1110 | 246 / 418 | real: income ahead, army 0.6x, 6 forward buildings lost 3:07-3:44 |

In swe376-380 two games stopped at 3:00 on energy and the best income at the stop was 19.2. Here the games run
1-3 minutes longer and income is level or ahead in three of five. No game stops on energy.

## Common failures, ranked
1. **The army doesn't catch lone raiders, and doesn't fight when it is stronger.**
   - Extractors lost to one or two raiders:

     | game | extractors lost | when |
     |---|---|---|
     | swe382 | 1 | 3:09 |
     | swe383 | 2 | 3:02, 3:25 |
     | swe384 | 4 | 3:38, 4:55, 5:05, 6:00 |
     | swe385 | 4 | 3:12, 3:22, 5:46, 5:57 |

     Solars and radars were lost too.
   - Ops on the raider end `target gone` / `pulled back` after 7-22 s. swe384 sent 440-660 metal and killed 43 per op. In swe382 an op on an Incisor was `pulled back` after 12 s, and a Rascal raided 90 s with no op on it.
   - Raids go out one Blitz at a time: 15 re-issues in swe382 and 7 raids in swe385, which killed 200 in total. A Rover and a Blitz died at their base in swe383 (4:24-4:25).
   - `army idle while stronger` fails in swe382-384.
2. **The known enemy army is forgotten,** so the ratio is wrong and the army holds.

   | game | time | ratio | enemyArmyKnown | true enemy army |
   |---|---|---|---|---|
   | swe382 | 4:00 | 21.2 | 26 | 626 |
   | swe384 | 4:00-6:00 | 8.8-15.2 | 43 | 301-344 |
   | swe385 | 4:00 | 1.0 | 0 | 480 |
   | swe383 | 4:00 | - | 0 | 172 |

   This is the same still-blind gap as swe376-380, the per-unit last-seen record.
3. **Energy is overbuilt once the stall is gone.**
   - Metal 0 with the energy store full at 3:00 in swe381, 382, 384 and 385.
   - Energy waste in all four later games:

     | game | WASTE at 5:00-6:00 |
     |---|---|
     | swe382 | 233.5/s |
     | swe383 | 166.8/s |
     | swe384 | 80-112/s |
     | swe385 | 222.6/s |

   - Constructors take 89-92 s Advanced Solars at 2:05-2:18 (swe381, 384), and base solars (swe385 2:04).
   - The `[ANV-EVAL]` energy price doesn't see the full store: 0.08 M/E with a metal stall in swe382 (4:26).
   - The commander then builds converters: swe383 4:57, swe384 5:57, swe385 5:31.
4. **Constructors are short.** We had 3 at 3:00 in every game (2 plus the commander) against the winners' 5. The Rover takes the
   1:28 slot, and Blitzes/Stout come before the third constructor (swe382: 4:10, swe384: 4:33).
5. **Smaller defects that persist:**
   - The radar `expired` and was re-queued: x3 in swe383, x4 in swe384 and x8 in swe385, where it was built only at 6:06.
   - The commander was given `hold/defend at (-1,-1)`: swe382, 383 and 385 (x2).
   - From 4:53 in swe385, `armnanotc: no unit adds value now` appears x44: the nano is still handled as a producer.
   - The `armavp` order flip-flops between `in 303 s` and `Tech: not yet` (swe383, 384).
   - In swe384 an `assist the lab` order and `CommRisk: leaving job` come in the same frame.

## Top vs_winners gap (runs/vs_winners_381-385.txt)
1. **1:00 e_inc 50 vs 78 (gap 1.65 spreads)**: the same as swe376-380. There is one solar before the lab: `energy_before_lab` is 1 vs 3, and `mex_before_lab` is 2 vs 3.
2. 2:00 m_inc 6.6 vs 8.0 (1.17), 1:00 m_inc 6.6 vs 7.7 (1.00).
3. 3:00 builders 3 vs 5, 2:00 builders 2 vs 3, 2:00 mex 2 vs 3 (each 1.00).

The 2:00 metal bank gap of swe376-380 (643 vs 245) is gone: ours is 90, the winners' 245. Mechanisms 1 and 2 removed the energy stall. The first-minute opener is still the top gap. From 3:00 our income is at or above the winners' median (15.8 vs 12.6). Army and builders stay below it at 4:00-5:00.

## Measures
| measure | 381 | 382 | 383 | 384 | 385 |
|---|---|---|---|---|---|
| 2nd constructor out | 2:16 | 1:56 | 2:05 | 2:05 | 2:04 |
| extractors 3:00 / 4:00 / 5:00 / 6:00 | 3 | 6 / 6 / 7 | 7 / 9 / 9 | 5 / 6 / 7 / 9 | 6 / 5 / 8 / 10 |
| builders 3:00 / 5:00 | 3 | 3 / 5 | 3 / 5 | 3 / 4 | 3 / 6 |
| orders issued / failed | 15 / 2 | 32 / 7 | 33 / 6 | 39 / 8 | 51 / 18 |
| core tasks aborted at the stop | 331 | 755 | 773 | 964 | 1125 |
| extractors lost to raiders | 0 | 1 | 2 | 4 | 4 |
| second lab / nano | - | - | - | armlab 5:12 (5:38) | nano 3:35 (4:52) |
| energy waste (check_game min) | - | 5 | 3, 5 | 4-6 | 3, 5, 6 |

## Mechanism: did the changes act?
- **(1) Two generator sites: acted.**
  - `[ANV-EVAL]` @base / @here appears in every game.
  - The commander builds @here solars 1000-1700 from base, beside its far extractors. Some of them were lost to raiders: swe384 at 3:42, swe385 at 3:23.
  - When energy runs ahead the solar values go negative (`v -14 .. -44`), and the commander takes extractors instead.
  - No energy stall after 2:00 in any game.
  - The constructors' solars and Advanced Solars are not covered by this line, so energy is now overbuilt.
- **(2) Extractor minus energy, unspent bound: acted.**
  - `t=` lines appear in every game.
  - swe384: `unspent 0.34 M/s (energy-bound 7.76)` at 319 s, and a second lab ordered at 5:12.
  - swe385: a nano at 3:35.
  - In the other games nothing was unspent, so correctly no extra producer.
  - The extractor's energy subtraction has no log line of its own.
- **(3) No fight before the earliest raid: acted.**
  - `early N` terms at 1:27-1:37 in all games.
  - The 2nd constructor came out at 116-136 s against the expected ~115 s.
  - **There were never 4 constructors by 3:00**: we had 3, counting the commander. The Rover scout and the fighters took the slots.
- **(4) Crash fix: acted.** No "Access violation" and no ERR line in any of the five games.

## Sight gaps to expose
- **Memory of enemy units seen earlier.** This is the per-unit last-seen record. It is on the SCRIPT_SIGHT still-blind list.
  - Rule 2 above shows the gap in four games: swe382, 383, 384 and 385.
  - A player would keep those units in memory.
  - This is the gap that holds an army 2.6x the enemy's in defend (swe384).
- **Enemy towers and builders.** BARb had defM 360-540, 7-10 builders and a nano by 5:00-6:00. None of it was logged.
  - Raiding Blitzes saw their base, but nothing was kept.
  - A player would have it from a scout over their base.
