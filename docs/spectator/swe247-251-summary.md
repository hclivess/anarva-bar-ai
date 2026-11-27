# Summary: swe247-251 - lab-first check with the mean plant draw and a stepwise bank (script 4de94d9, core 20260c83)

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, 1v1, one game at a time with swing.py and a spectator.
Game notes: [swe247](swe247.md), [swe248](swe248.md), [swe249](swe249.md), [swe250](swe250.md), [swe251](swe251.md).

## Stops
| game | stop | on | at the stop |
|---|---|---|---|
| swe247 | **2:00** | army+buildings 1371 vs 1551 | army 31 vs 146; metal income 8.9 vs 6.6 |
| swe248 | **2:00** | army+buildings 1371 vs 1551 | a near-copy of swe247 |
| swe249 | 3:00 | army 220 vs 386 | damage share 0.16; metal income 13.5 vs 11.2 |
| swe250 | 5:00 | damage share 0.41 vs 0.59 | **army 1021 vs 172**; win chance 85% (check_game) |
| swe251 | 5:00 | metal income 18.1 vs 20.4 | army 911 vs 800; extractors 7 vs 8 |

Before: swe236-240 stopped at 3:00 ×4 and 4:00; swe242-246 at 3:00, 5:00, 4:00, 4:00, 3:00. The mean stop is ~3.4 min
here against 3.2 and 3.8 before. No change in results.

## vs_winners (all five; `python tools/vs_winners.py runs/swe247 ... runs/swe251`)
| measure | ours | winners | gap (spreads) |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | **1.65** |
| 5:00 mex | 6.5 | 12.0 | **1.10** |
| 1:00 m_bank | 865 | 557 | 1.09 |
| lab_s | 80 (q1 70, q3 81) | 63.6 (56-72) | 1.03 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
| 2:00 e_inc | 100 | 164 | 1.00 |

Further down the table, 4:00 mex is 6 vs 9 and 5:00 m_inc 17.0 vs 24.8. Army by 4-5:00 is at or above the winners'
(636 vs 602, 966 vs 826).

## Verdict: the mechanism acts, but it splits the opener into two branches; neither matches the winners
The start moved to (1408,2800) in all five games. The new check makes most start plans wait for 5 solars, with the lab at
89-104 s. (1408,2800) was one of the few plans with the lab at 68 s: 3 extractors and 2 solars. Its forward is 0.86
(winners 0.50-0.80), and its 3rd-nearest spot is 638 out (winners 188-381).

From the same state at ~44 s (2 extractors, 1 solar, 50 E/s, bank ~960-1050), the live check went either way:

| | swe247-249: waited for a 2nd solar | swe250-251: lab with 1 solar |
|---|---|---|
| lab ordered / stands | 59-61 s / **80-81 s** | 44-50 s / 70 s |
| lowest energy bank 70-150 s | 186, 186, 282 (no dry spell) | 176, **8** (swe251: `ANV-ENEED f=2751 bank 8 stall 1`) |
| `ANV-SWITCH armcom 13->4` | 111 s (247, 248); none (249) | 73 s (251) |
| 3rd extractor | **98-100 s** | 133 s, **141 s** |
| full bank before the lab order (estimate) | **~1090-1190 E** (harness 1:00: E 1067/1100, 1050/1050, 1100/1100; swe249 `energy=WASTE 62.0/s`) | ~350-515 E |
| stop | 2:00, 2:00, 3:00 (army) | 5:00, 5:00 |

- The dry spell is gone when the check waits. It still appears when the check passes with 1 solar (swe251), so "the
  bank must pay the gap step by step" does not hold in that case.
- Why it flips: in Bottleneck (brain.as ~5274-5278) it is `t.E >= useE`.
  - `t.E` is the bank left once the lab stands; `useE` is (32 + 12 E/s) × one solar's build-plus-walk from the lab site.
  - At 44 s these are close, so a second of walk or ~50 E of bank decides.
  - Once the bank is full, waiting no longer raises `t.E`. The wait ends only when another solar shrinks `needE`, so the
    second solar is built into a full bank.
- The energy lost at the store before the order is an estimate. There are no bank samples before 82 s (the PICK lines
  start at f≈2465), so it is reconstructed from the start plan's own step model: start 1000 E, 30 E/s, 500 E per
  extractor, solars free. That gives ~960 at 32 s against a store of 1000. It matches the harness 1:00 samples.
- In the waiting branch about 1100 E is lost: ~55 s of a solar's output, or ~13 s of the plant's production at 83 E/s.
  The lab also stands at the winners' latest (80-81 s vs 69-81 s, q3 72). Both 2:00 stops follow from it: the first
  product is a Construction Vehicle (110 s), and army is 31 vs BARb's 146.
- In the early-lab branch the lab is on time, but the 3rd extractor comes at 133-141 s. In swe251 the bank went dry and
  the commander switched to solars.
- In every game the plan and the live game disagree on the opener. The plan for (1408,2800) is 3 extractors and 2
  solars; live, the commander took a solar at 32-34 s (`metal 6.6/s short of 6.8 ... armsolar 0.27`). The live 2nd
  extractor yields 6.6 M/s against the plan's 5.4. **No game had 3 extractors before the lab** (winners: 3, at 31-52 s).
- Keep or revert: neither branch reaches the winners' MMM-EE(E)-L with the plant at ~64 s. The check is still one term
  of a system that has to be designed as one (CLAUDE.md, "What did not help").

## Top issues, ranked by cost (log evidence)
1. **Expansion falls behind from minute 1 and never catches up.** Extractors at 5:00: 6.5 vs 12.0; metal income 17.0 vs
   24.8 (vs_winners).
   - The 3rd extractor comes at 98-141 s (winners 31-52).
   - After the lab the commander builds solars:
     - swe249: 116, 127, 140 s;
     - swe250: 81, 102, 116 s;
     - swe251: 91-131 s after `ANV-SWITCH f=2197 armcom 13->4`.
   - The energy bank then sits at the store from 3:00 on: harness swe250 1406/1450, 1531/1550, 1573/1600; swe251
     1409/1450, 1556/1600; swe249 1312/1450.
   - So energy is overbuilt and extractors underbuilt for minutes 3-5. swe251 was stopped on exactly this (metal income
     18.1 vs 20.4).
2. **The army idles while stronger** (check_game FAIL at minutes 3-5 in swe250 and swe251), and raiders take our
   extractors.
   - swe250 at 5:00, army 1021 vs 172: `stay home: raid spot (6352,592) worth 123 gain -285 (strength 6.4 vs defence
     18.5) <= home 0 (0.0 raiders due, 10 fighters)`. Meanwhile one Grunt killed extractors at 838 and 1494 out
     (`ANV-DEAD t=243s/291s ... nearestEnemy=corak`).
   - swe251: `gain -127 ... <= home 0`, and an extractor and radar were lost to a corgator at 838 out.
   - The Director values raids on towered extractors and nothing in between: neither clearing a seen raider from our own
     extractors nor holding ground to cover expansion. Same gap as swe230.
3. **The opener's lab check sits at its threshold and wastes ~1100 E in the waiting branch.** Evidence in the verdict
   above: lab at 80-81 s and the 1:00 harness banks full. Linked: the plan and the live game differ on the 3rd extractor.
4. **No army by 2:00 → 2:00/3:00 stops** (swe247-249).
   - The first lab product is always a Construction Vehicle, then a Rover scout.
   - `armflash=0.00` in every `ANV-PROD` line until an armed enemy is seen (swe247 f=4501, 150 s). Yet the opener itself
     predicts `earliest raid: corak from corlab at 117 s`.
   - Army at 2:00: 31 vs winners 86 (q1 26).
5. **The enemy army is forgotten once out of sight.**
   - swe251: `enemyArmyKnown` 120 at 3:00, then **0** at 4:00-5:00 (truth 460 and 800).
   - swe249: ratio 1.8 read as stronger when the truth was 220 vs 386 (0.57).
   - A player keeps the count and adds the enemy's production since. This is a memory and valuation gap, not a sight
     gap.

## Sight gaps (batch)
- **No new script-blind fact.** Every miss was a valuation or memory gap on facts Anarvā had seen or could infer:
  - raiders seen on our extractors (`ANV-DEAD ... nearestEnemy=corak@173`) but valued 0 at home;
  - enemy count dropping to 0 out of sight;
  - fighters valued 0 before first contact despite the predicted earliest raid.
- BARb's energy stalls (e bank 0-1 at 2:00 in swe247, 248, 250 and 251) are hidden from players too.
