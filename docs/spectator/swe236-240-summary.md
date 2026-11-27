# Spectator summary: swe236-240 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, 1v1

Changes under test:
1. The start choice's simulated opener caps metal and energy at the start stock plus each building's storage.
2. From a0ae121, an outranged unit closes on the enemy's lead position.

Per-game notes: [swe236](swe236.md), [swe237](swe237.md), [swe238](swe238.md), [swe239](swe239.md), [swe240](swe240.md).
The previous batch, swe231-235, stopped at 3:00, 6:00, 5:00, 5:00 and 5:00.

## Stops
| game | BARb opened | stop | reason | m_inc ours/BARb | army ours/BARb | mex | what decided it |
|---|---|---|---|---|---|---|---|
| swe236 | vehicle plant | 3:00 | damage share 0.28/0.72 | 11.2 / 11.2 | 220 / 240 | 4 / 4 | 1 scout Rover lost in BARb's base (115 s) |
| swe237 | bot lab | 3:00 | damage share 0.04/0.96 | 11.2 / 11.2 | 330 / 258 | 4 / 4 | 1 Grunt: CV hit 439, extractor 1810 out killed at 69%, a lone Blitz sent at it |
| swe238 | vehicle plant | 3:00 | army 330/386 | 11.2 / 13.5 | 330 / 386 | 4 / 5 | 2nd plant (armlab) at 123 s while BPVAL V -482; metal stall |
| swe239 | bot lab | 3:00 | metal income 8.9/13.5 | 8.9 / 13.5 | 141 / 172 | 3 / 5 | 3rd extractor at 153 s; 2nd plant picked at `M 1/1200` |
| swe240 | bot lab | **4:00** | damage share 0.23/0.77 | **22.7** / 13.5 | **550** / 172 | 9 / 5 | 2 lone Rovers lost; army 3.2x BARb's idle at home |

4 of 5 stopped at 3:00, so this batch is earlier than swe231-235. swe240 had the best economy of both batches:
at 4:00 it was at the winners' median on income and extractors (m_inc 22.7 vs 19.1, mex 9 vs 9).

## vs the winners (`runs/vs_winners_236-240.txt`, ours q1/med/q3 vs the 1v1 winners)
| measure | ours | winners |
|---|---|---|
| extractors before the lab | 2 | 3 |
| energy buildings before the lab | 1 | 3 |
| lab started | 69 s | 64 s (56-72) |
| first armed unit | 71 s | 96 s |
| 1:00 e_inc | 50 | 78 |
| 2:00 m_inc / mex / builders / army | 6.6 / 2 / 2 / 31 | 8.0 / 3 / 3 / 86 |
| 3:00 m_inc / mex / builders / army / m_bank | 11.2 / 4 / 3 / 251 / **0** | 12.6 / 6 / 5 / 364 / 96 |
| 4:00 (swe240 only) m_inc / mex / builders / army | 22.7 / 9 / 3 / 550 | 19.1 / 9 / 6 / 602 |

Largest gaps, in winners' spreads:
1. 1:00 e_inc 50 vs 78 (1.65).
2. 2:00 m_inc 6.6 vs 8.0 (1.17).
3. 1:00 m_inc 6.6 vs 7.7 (1.00).
4. extractors before the lab 2 vs 3 (1.00).
5. energy buildings before the lab 1 vs 3 (1.00).
6. builders 3 vs 6 at 4:00 and 3 vs 5 at 3:00 (1.00 each).
7. 2:00 mex 2 vs 3 (1.00).

The worst gaps are all in the first two minutes, and the opener was the same in all five games.

## Change 1 (start plan storage cap): it acts on the bank, not on the decision
- **E values in the step traces are capped.** Max E is 1000 + 50 per solar. The pair starts' last steps read
  `armsolar E1020, E1100, E1150, armvp E1200`. In swe235 the same steps reached E1946-4355.
- **The pair plans did not change.**

  | start | value before | value now | plan | lab done |
  |---|---|---|---|---|
  | (832,2392) | 56915 | 56859 (-56) | `mex mex solar solar mex solar solar solar armvp`, 5 solars | @95 |
  | (1024,2528) | 57693 | 57634 (-59) | same, 5 solars | @96 |
  | chosen (1189,2858) | 62220 | 62215 | 1 solar | @63 |

- **The chosen start was (1189,2859) in all 5 games.** The candidate lines were identical across games, so the choice
  is deterministic.
- **The in-game opener was identical in all 5 games** (`ANV-OPEN`):

  | step | ours | winners |
  |---|---|---|
  | extractors | 12 s and 31 s | 9 s and 16 s |
  | solar | 42-43 s | 25-41 s |
  | plant | ordered 43-44 s, done **69-70 s** | done 69-81 s |
  | 3rd extractor | **119-153 s** | 31-52 s |
  | solars by 3:00 | 4-5 | about 4.7 |

  Only the plant timing matches the winners.
- **Why the plan did not change** (from the swe241 diagnostic, see below): the rule that adds a step before the lab
  takes any step that yields more than 0 while "the lab loses 0". The lab's loss is computed as 0, even though each
  solar costs 8 s of commander time. The cap cannot reach that comparison.
- **Verdict: no effect on the decision.** Change 1 makes the traces honest (no energy above storage), but no start,
  plan or opener changed.

## Change 2 (outranged unit closes): it acts, but the fights were too small to judge it
`[ANV-MICRO]` counts by game:

| game | engagement | outranged samples | after closing | result |
|---|---|---|---|---|
| swe236 | 1 sample, scouting Rover | 0 | fired=1 | no fight |
| swe237 | a Blitz on a Grunt (f=5310-5640) | 4 (`noReply=1`) | `fired=1` 3 samples later (~4 s after closing) | the Blitz dealt 0, took 151 by the stop; check_game minute 3: contact 3 / fired 0 / noReply 3 / outranged 3 (FAIL) |
| swe238 | f=5400 | 1 | `fired=1` from f=5430 | - |
| swe239 | a Blitz on a Grunt | 0 | fired f=5820-5910 | the Grunt was killed (43); the Rover under the tower read outranged=1, noReply=1 |
| swe240 | a Rover on a Grunt | 2 (minute 3: contact 4, fired 2, noReply 1, idleInRange 1) | - | the Rover died |

- When a unit is outranged, it closes and fires within 1-4 s.
- Every engagement was one unit against one unit, so the outcome was decided by the size of the op, not by micro.

## Top issues, ranked by cost
1. **The first two minutes: the 3rd extractor at 119-153 s (winners 31-52 s).** This is the biggest gap, and it drives
   the 2:00 m_inc 6.6 vs 8.0 and the 3:00 builders 3 vs 5.
   - In the start plan, the "before the lab" rule logs `armsolar yields 5 ... the lab loses 0`, so the chosen start's
     plan takes no extra extractor before the lab.
   - In the game, the commander abandons its extractor walk for a solar every time: `[ANV-SWITCH] armcom 13->4`.

     | game | switches (`left`) |
     |---|---|
     | swe236 | 678, 573 |
     | swe237 | 777 |
     | swe238 | 782 |
     | swe239 | 674, 580 |
     | swe240 | 777, 590 |

     The solar's pick value jumps when the energy bank dips under the plant's 83 E/s draw (`ANV-EDEMAND plantDraw 83 ...
     income 66 bank 188`).
2. **A second plant at 2:03-2:28 on 6.6 metal income** (swe238, swe239, and swe241).
   - swe238: the pick was `armlab=83.73` at `M 168` while `[ANV-BPVAL] V -482/-514/-195`.
   - swe239: picked at `M 1/1200`, with BPVAL V 412 that came only from full-bank energy (`gain 1.4`).
   - Result: build_m 1360-1495 vs BARb's 830-860, the metal bank at 0 at 3:00, the army below BARb's, and factories 2 vs
     the winners' 1.0.
   - The metal a plant can get has to bound its value, and the pick has to follow BPVAL.
3. **A lead in army that is never used, and ops of one unit** (swe240 stop, swe237).
   - swe240: `[ANV-CHECK] t=4m army=550 ... ratio=4.4 ... none=5`, with pickets 5 at home. Every raid spot was skipped
     with `strength 1.6 vs defence 9.8`, which is one raider's strength, not the army's 1281.
   - swe237: `op enemy 14930 ... strength 1.7 units 1` sent one Blitz against the Grunt, while 2 fighters stayed home.
4. **Scout Rovers lost alone in 4 of 5 games** (115, 117, 136, 145/197 s, at 3400-5800 out). In swe236 and swe240 these
   losses alone were the damage-share stop. A scout that meets a Grunt or an Incisor keeps fighting instead of coming
   back.
5. **No army before 2:30.** The first Blitz came at 121-162 s; the winners have Rovers every ~5 s from 84-96 s (army at
   2:00: ours 0-141, the winners 86). The lab's first units were a Rover scout and 2 Construction Vehicles.
6. **The seen-army estimate lags the clock.**

   | game | time | enemyArmyKnown | truth | ratio read |
   |---|---|---|---|---|
   | swe238 | 3:00 | 120 | 386 | 2.8 (while weaker) |
   | swe239 | 3:00 | 43 | 172 | - |
   | swe237 | 3:00 | 86 | 258 | - |

   A player would infer the army from the enemy's plant and the clock.
7. **The commander is 1100-1540 from base by 3:00-4:00**, building the second plant or extractors to the south. Minor
   by itself, but it combines with issue 2.

## Sight gaps (all games)
- Each game had the same pattern:
  - At 2:00 BARb's army was inferable (one plant x the clock), but Anarvā knew 0-120.
  - At 3:00, 1-2 units were in sight and the rest was inferable.
  - BARb's energy stalls (swe236 e 16, swe239 e 0, swe240 e 6) were hidden from players too.
- **No new script-blind fact.** The gap is the inference already listed in SCRIPT_SIGHT.md as the seen-army estimate.
