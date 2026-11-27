# Spectator summary: swe181-185 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: 8ffb5e2 - (1) opener-sim walks less the pathfinder's zero-trip overhead; (2) the simulated bank capped only during the
walk; (3) before the lab, producers valued by what they bank before the lab; (4) the expansion tail counts constructor walks
as a route; (5) the unseen enemy army capped at their labs' output since the lab stood; (6) core: energy plants priced alike
while energy is short. Line refs are to brain.as at 8ffb5e2. Per-game notes: [swe181](swe181.md), [swe182](swe182.md),
[swe183](swe183.md), [swe184](swe184.md), [swe185](swe185.md).

## Stops
| run | stop | stat | BARb lab | our lab built | energy stall | army 3:00 | m_inc 3:00 |
|---|---|---|---|---|---|---|---|
| swe181 | 3:00 | damage share 0.07 (one scout; army **330 vs 215**) | bot lab | 58 s | no | 330 / 215 | 13.5 / 13.5 |
| swe182 | 3:00 | army 296 vs 386 | vehicle plant | 57 s | 2:00 (115.9/s) | 296 / 386 | 18.8 own / 11.2 |
| swe183 | **8:00** | kill share 0.30 (army 1681 vs 1790, m_inc 38.7 vs 29.5) | vehicle plant | 57 s | 3:00 (139.9/s) | 471 / 360 | 12.3 / 13.5 |
| swe184 | 3:00 | army 220 vs 360 | vehicle plant | 58 s | 2:00, metal 3:00 | 220 / 360 | 8.9 / 11.2 |
| swe185 | 3:00 | army 330 vs 386 (kill share, one Rover) | vehicle plant | 57 s | no | 330 / 386 | 15.8 / 11.2 |

swe176-180: lab 83-96 s, two stops at 2:00. This batch: lab 57-58 s in all five, no stop before 3:00, one game to 8:00 with
the economy ahead from 4:00. No `ERR  :` line. Two stops are doubtful: swe181 on a 107-damage exchange (one scout), swe185 on
one Rover with our economy ahead (army gap 56 metal).

## Mechanism verdicts
1. **Walk overhead subtraction - acts.** Start plans read `w0` for near steps; candidates with a far 2nd extractor show
   `w21..w27` and lose.
2. **Bank capped only during the walk - works.** Lab (vehicle plant) at **57-58 s** in all five (winners 56/64/72 s,
   `vs_winners lab_s 57/57/58`). Order M M E L.
3. **Producers valued by what they bank before the lab - acts** (commander: mex 3.30, mex 0.98, solar 0.02, then the lab
   "affordable now"). But only 2 extractors and 1 plant before the lab against the winners' 3 and 3 (`mex_before_lab`,
   `energy_before_lab`, gap 1.00 each), and 50 E/s at 1:00 against 78 (the top gap).
4. **Expansion tail as a route - start (1307,3328) in all five**, value 61584 (highest). 3rd-nearest spot 538 (swe176-180: 774;
   winners 188-381): better, still outside.
5. **Unseen army capped at their labs' output - does not bind.** Raids: one in swe181 (f=4140, `value 110 defence 1.1 strength
   1.6`), one in swe183 (f=10890, pulled back at once); otherwise hundreds of `stay home` lines with the defence equal to our own
   power (swe181 `strength 1.6 vs defence 4.9`; swe183 `21.7 vs 17.5`). Cause: the cap (6129) grows with lab build rate
   (raidRate = 1 / (raider buildTime / lab buildSpeed), 4435) from `raidLabAt`, i.e. a lab producing nonstop with no income or
   constructor limit, so it is above `max(lastEnemySeen, OurPower())` and the floor `OurPower()` decides (6131).
6. **Plants priced alike while energy short - failed in 3 of 5.** Energy stall in swe182 (2:00), swe183 (3:00), swe184 (2:00).
   swe182: no `[ANV-PLANT]` line in the stall window (f=2342-3939), a Construction Vehicle idle (`-`, v=0.00) f=2769-3140 with
   a solar priced 14937-18919 against 700-1300 for an extractor (its `pE 0.0143` vs the commander's 0.0692); at f=3601 (E 12)
   the commander took an extractor over a solar. swe184 overshoots the other way (4 solars after the lab, energy 1382/1400 and a
   metal stall at 3:00). The wind turbine is never in the payback list (wind mean 2.3-3.3).

## Top problems (ranked)
1. **The unseen-army read is our own power** (6124-6131, 4435). Every raid spot on their side reads the defence of our whole
   army, so a squad never raids and the army sits home stronger (check_game swe183: idle while stronger minutes 3-6, ratio 3.9,
   6.7, 10.5, 2.5). Bound it by what they can have paid for: their income (known or inferred from the clock and extractors) x
   time less what we have seen built, split by the labs' build rate - the bound a player uses.
2. **FightGain ignores what the fight kills and what the raider destroys** (5850-5860). Winning branch `value - metal*r*r`:
   swe183 f=11520 `str 21.7 def 17.5 gain -738..-582` against a spot worth 165-175, so being stronger still reads as a loss.
   Losing/parity branch `defMetal*k*k - metal`: swe184 skips a lone Gator at our extractors `gain -21` while the stake grows
   904 -> 4205; swe183 loses four extractors and a radar to one Gator at 2:43-5:53; swe182 a solar, three Rovers and an
   extractor. The gain should add the enemy metal killed (in the win branch) and the stake the raider destroys if left (both).
3. **Plant pricing for constructors does not see the stall** (core, `pE` per builder; ANV-PICK swe182 f=2769-3601). A
   constructor's energy price 0.0143 against the commander's 0.0692 in the same frame; plant valuation stops while E is 0.
   And it overshoots once energy recovers (swe184). Wind never offered.
4. **The lab picks Rovers as fighters against Gators** (swe182 `ANV-PROD` per metal 153.7 -> 41): on unit facts (Rover light,
   short range; Gator heavier) the trade is a loss (`ANV-TRADE armfav 0.23-0.57`); swe183 Flashes attacked Levelers head on at
   7:43-7:49 (`armflash<-corlevlr=5213`, trade 0.55, outranged 27 in minute 8).
5. **Pull-back test logs a contradiction**: swe183 f=13530 `strength 16.1 x trade 1.0 <= defence 9.0` - the compared quantity
   is not the one logged. Check the pull-back line against its test.
6. **No rescout** after the first Rover dies (swe181 107 s, swe184 105 s, swe185 134 s): every later enemy read is a model.
7. **Before the lab: 2 extractors, 1 plant** against the winners' 3 and 3; constructors 3 vs 5 at 3:00, 3 vs 6 at 4:00.
8. **swing.py judges a share on a tiny exchange** (swe181: 107 damage; swe185: one 31-metal Rover). A floor from the game (the
   exchange at least a unit's cost) would stop false stops.

## vs the winners (`runs/vs_winners_181-185.txt`, 106 1v1 winners)
Largest gaps by the winners' spread: **1:00 e_inc 50 vs 78 (1.65)**; 2:00 m_inc 6.6 vs 8.0 (1.17); 5:00 army 1241 vs 826
(1.08, ours ahead - swe183 only); 4:00 e_inc 130 vs 221 (1.01); 1:00 m_inc 6.6 vs 7.7; mex_before_lab 2 vs 3;
energy_before_lab 1 vs 3; 4:00 builders 3 vs 6 (each 1.00). Lab time 57 vs 56/64/72 and first armed unit 88 s vs 76/96/120
are now inside the winners. The next target is the top gap: energy at minute 1, together with the 3rd extractor before the
lab (the winners' opener MMMEE: three extractors then two plants, then the lab).

## Sight gaps (all five)
- **Enemy army, unseen part** (every game, 2:00-3:00): truth 146-386, known 0-266. Inferable from their income x time less
  buildings; Anarvā instead reads its own power (problem 1). Script blindness: none - the inputs exist (their income shown,
  clock, seen buildings); the model does not use them.
- **Their extractors** seen 1 vs truth 3-5 (swe181): inferable from the clock and their income.
- **BARb's lab type** at 1:00-2:00: we assumed their lab at our lab time (59 s); truth lab 0 at 1:00 (swe181). Inferable only
  from a scout.
- **Towers** (swe182 defM 90, swe183 `corllt`): in sight only with a scout or radar - the missing rescout.
No new script-blind fact found; nothing to add to SCRIPT_SIGHT.md from this batch.
