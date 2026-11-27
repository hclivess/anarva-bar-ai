# Spectator summary: swe216-220 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Per-game notes: [swe216](swe216.md), [swe217](swe217.md), [swe218](swe218.md), [swe219](swe219.md), [swe220](swe220.md).
Previous batch: [swe211-215](swe211-215-summary.md). Winners' yardstick: `runs/vs_winners_216-220.txt` (106 1v1 winners
in `runs/replays.db`, weighted by likeness to this map).

Changes under test:
1. `brain.as` TailGrowth: the army share of the lab is capped by the energy left after the constructors' energy;
2. core `BuilderManager.cpp:610` (e2548365): an energy shortfall is priced at `(mInc x pM + eInc x pE) / eInc` per energy.

The script compiled in all five games.

## Mechanism verdicts

### (1) TailGrowth energy cap: it acts, but in the wrong direction
- The 75-80 s dry energy bank of swe206-215 is gone in all five games.
- But the cap did not put plants and extractors first. It added a **second solar before the lab** (`armsolar (before the
  lab: ... the lab loses 0)` at 44-45 s) and **pushed the lab from 58 s to 80-84 s** (ordered at 60-63 s).
- At the lab decision, lab-now still beats nearest-spot-first:

  | game | lab now V | nearest spot first V | best first |
  |---|---|---|---|
  | swe211 | 7902 | 6742 | armsolar -998 |
  | swe216 | 7381 | 7212 | armsolar -63 |
  | swe217 | 7386 | 7303 | armsolar -65 |
  | swe218 | 7377 | 7293 | armsolar -65 |
  | swe219 | 7387 | 7316 | armsolar -63 |
  | swe220 | 7381 | 7212 | armsolar -63 |

  The margin closed from 1160 to 70-170, but there is still no third extractor before the lab.
- **e_inc at 1:00 is 50 in all five games** (winners 78, q1 70). The expected value was above 50.
- Both banks are full at 1:00: metal 866-915/1100 (winners 557), energy at its cap. The commander builds solar 2 while
  900 metal waits on a lab 20 s away.
- Side effect: the start moved to (1408,2800) in all games; swe206-215 started at (1306,3328). The start plans now carry
  5 producers before the lab. The start is forward 0.86 (winners 0.50-0.80), the 3rd-nearest spot is 638 out (winners
  188-381), and the second extractor comes at 32 s (swe211: 25 s).

### (2) Shortfall price: applied, but outweighed by a gain that counts the same shortage as value
- The new price shows in the cost. swe216 nano: cost 595, against ~330 if covered (pLose 0.148 per E against 0.085).
  swe218: 547. swe220: 610.
- The nano was still picked on a short bank:

  | game | pick | bank then | BPVAL gain, V |
  |---|---|---|---|
  | swe216 | 126 s | E 37 | 4.0, 1074 |
  | swe218 | 113 s | E 372 | 2.8, 674 |
  | swe220 | 127 s | E 142 | 4.4, 1915 |

- **Why:** BPVAL's `gain` is metal overflow. The metal bank (416-476 at 2:00) piled up *because* energy was short. Build
  power on a dry energy bank adds no output, so the gain needs the same energy cap as change (1).
- Effects:
  - swe218: energy dry at 142 s and 164 s, then metal 0 at 3:00-4:00;
  - swe220: energy dry at 141 s;
  - swe217: the nano was picked on a covered bank (built 220 s), but its running draw (200 bp assisting) dried the bank
    at 4:00 (0/1500, demand 250 vs income 150). The price covers the nano's build energy, not its running draw.

### Other checks
- **pE 0.0692 on full banks:** most picks at a bank of 90% or more:

  | game | full-bank picks at pE 0.0692 |
  |---|---|
  | swe216 | 17/28 |
  | swe217 | 59/59 |
  | swe218 | 47/64 |
  | swe219 | 64/87 |
  | swe220 | 17/27 |

  In swe219 at 167 s, E 1450/1450 with metal bank 19, the commander chose a fourth solar over an extractor
  (`armsolar=450 vs armmex=582`, `[ANV-BOOST] switches to energy`). Energy waste was 48.5/s at 3:00.
- **Commander far trips after 55 s:** 780 (216, 220), 774 (218), 724-746 (217), 427 (219). Distance from base reached
  1400 (217, 180 s) and 1106 (219, 180 s). swe218 had 18 CommRedirects: `gain 754 < risk 5173 (danger 0.0 cover
  11.0)`, a high risk at zero danger.
- **First Flash:** 125 s (220), 147-152 s (217-219). Lab order: Construction Vehicle / Rover / Construction Vehicle,
  then a Flash every ~15 s. Winners' first armed unit: 96 s median.

## Per game

| game | BARb lab | stop | reason | m_inc ours/BARb | army ours/BARb | mex | lab | first Flash | nano | energy dry |
|---|---|---|---|---|---|---|---|---|---|---|
| 216 | corvp | 2:00 | army+buildings 1266/1820 | 8.9/8.9 | 31/120 | 3 | 84 s | - | picked 126 s @E37 | 125 s (36) |
| 217 | corlab | 4:00 | damage share 0.08/0.92 | 15.8/18.1 | 550/344 | 5 | 80 s | 147 s | built 220 s | **4:00 (0/1500)** |
| 218 | corvp | 4:00 | army 581/700 | 11.2/15.8 | 581/700 | 4 | 80 s | 152 s | built 186 s | **142 s, 164 s**; metal 0 at 3-4 min |
| 219 | corlab | 3:00 | army+buildings 2210/2592 | 8.9/13.5 | 220/172 | 3 | 83 s | 151 s | not built | none; E waste 48/s at 3:00 |
| 220 | corvp | 2:00 | army+buildings 1266/1501 | 8.9/6.6 | 31/146 | 3 | 84 s | 125 s | picked 127 s @E142 | **141 s (0)** |

check_game's top gap is the same in all five: **minute 1 factories 0 vs 0.9 (-3.7 spreads)**, then energy 50 vs 77
(-1.9) and extractors 2 vs 2.8 (-1.2) at minute 1, and constructors 2 vs 3.2 at minute 2 (-1.4).

Army failures recur: idle while stronger at 3:00 (217 ratio 5.3, 219 ratio 3.5, both against enemyArmyKnown 43 vs a
real 172-215), and in 217-218 dealt 0-42 against 457-628 damage taken.

## vs winners (`runs/vs_winners_216-220.txt`)
| measure | ours (med) | winners (med) | gap (spreads) |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 e_inc | 80 | 164 | 1.31 |
| 1:00 m_bank | 906 | 557 | 1.24 |
| lab_s | 83 | 64 | 1.21 |
| 4:00 mex | 4.5 | 9 | 1.12 |
| 4:00 m_inc | 13.5 | 19.1 | 1.10 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |

energy_before_lab is 2 vs 3. 2:00 builders 1-2 vs 3. 3:00 army 251 vs 364.

## Sight gaps
- The enemy army is read as 0-43 while BARb has 86-344. This is **inferable** by a player from the clock, the lab type
  and the income shown. In swe220 the Rover saw 120 of 146, which is close.
- Extractors and towers are in sight or radar only. We had no radar by 3:00 in any game (winners 1.0).
- BARb's energy bank is hidden from players too.
- No new script-blind fact.

## Top issues, ranked
1. **The opening has a lab 20 s late on 50 E/s with 900 metal idle at 1:00** (lab_s 83 vs 64, e_inc 1.65 spreads,
   m_bank 1.24 spreads). The winners reach 3 extractors and 3 energy before a lab at 64 s, so they build more
   *producers* before the lab, not a delayed lab. Ours spends commander time walking 552 to a second spot from a
   forward start. Treat start, extractors, energy and lab as one plan (CLAUDE.md "design it as one"):
   - the start choice changed with this TailGrowth edit and needs re-checking against the 3rd-nearest spot;
   - lab-now vs nearest-spot is within 70-170 V, so the plan's valuation of the third extractor is the deciding term.
2. **BPVAL's gain counts energy-starved metal overflow as build-power value.** Cap the gain by the energy that build
   power could actually spend (the same cap as change 1), and price the nano's running draw, not only its build
   cost. Seen in swe216/218/220 (short-bank picks) and swe217 (draw stall at 4:00).
3. **pE sits at 0.0692 on a full energy bank**: 17-64 picks per game; swe219 built a solar over an extractor at
   E 1450/1450 with metal at 19. The energy price should fall to its overflow value when the bank is full.
4. **Enemy army underestimated, so the army idles "while stronger"**: ratio 3.5-5.3 against a known 43 vs a real
   172-215. A player infers BARb's army from the clock, its lab and its income; the enemy model should too.
5. **Army trades badly when it fights**: dealt 0 vs took 628 (218), 42 vs 457 (217). Raids into the base were met by
   Flashes on `defend`. Radar is 0 by 3:00 (winners 1).
6. **Commander risk model**: 18 redirects at `danger 0.0` with risk 5173 (218). Commander trips of 724-780 after 55 s.
