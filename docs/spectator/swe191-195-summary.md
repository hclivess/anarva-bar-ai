# Spectator summary: swe191-195 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Script 768acdc (as in swe186-190). New core: the commander's extractor value counts only the time it is up sooner than the
nearest constructor, standing or in the lab (`ref/circuitai/src/circuit/module/BuilderManager.cpp:697-719`).
BARb opened the bot lab in all five.

Per-game notes: [swe191](swe191.md), [swe192](swe192.md), [swe193](swe193.md), [swe194](swe194.md), [swe195](swe195.md).

## Stops and the commander
| run | stop | stat | army at stop | mex 1:00/2:00/3:00 | e_inc 1:00/2:00/3:00 | armcom far spots engaged (dist) |
|---|---|---|---|---|---|---|
| swe191 | 3:00 | m_inc 8.9 / 13.5 | 220 / 258 | 2 / 2 / 3 | 50 / 120 / 150 | 54 (649), 62 (632) |
| swe192 | 4:00 | damage share 0.08 | **581 / 387** | 2 / 2 / 5 | 50 / 100 / 130 | 43 (585), 38 (774) |
| swe193 | 3:00 | damage share 0.36 | 220 / 258 | 2 / 2 / **2** | 50 / 120 / 150 | 54 (810), 62 (560) |
| swe194 | 3:00 | damage share 0.09 | 220 / 215 | 2 / 2 / **2** | 50 / 120 / 150 | 54 (870) |
| swe195 | 4:00 | damage share 0.33 | **660 / 484** | 2 / 2 / 7 | 50 / 100 / 130 | 54 (671) |

Winners (`runs/vs_winners_191-195.txt`): mex 3 / 3 / 6, e_inc 78 / 164 / 190.

## Mechanism verdict: the commander still walks out
- **In all five, armcom took a spot beyond 450 after the lab** (585-870, `[ANV-MEXEXEC] engage=1`).
- `[ANV-PICK]` shows it building its solars on the way out (swe191: 446 -> 651 -> 912 from the start; swe195: up to 1324 for an
  LLT and a radar). It did not build them at the base.
- **Why the fix did not act:** at 60 s no constructor stood and the lab was on the Rover, so `tOther` stayed unset. The far
  spot kept its whole window (the coordinator's diagnosis, borne out in every game).
- **The result.**
  - swe193 and swe194 had **2 extractors at 3:00**, with metal at 0 and energy full (1450/1450).
  - swe192 and swe195 had two Construction Vehicles early and reached 5-7.

## Other findings
1. **The defence still grows with our army.**
   - swe195 `strength 3.2 vs defence 12.9`; swe192 `3.2 vs 8.2`.
   - This is the OurPower floor of the unseen army (brain.as:6137), problem 2 of [swe186-190](swe186-190-summary.md).
2. **The home chase ends `target gone` while raiders kill buildings.**
   - swe195: 550 metal sent for 40 s, killed 43. Two extractors (208 s, 218 s) and two solars were lost in the south.
   - swe192: 4 s, killed 0. The extractor at (2480,2880) was lost at 176 s.
   - Problem 3 of swe186-190 (op update brain.as:5925-5940).
3. **swing.py stopped swe192 and swe195 on damage share while our army led 581/387 and 660/484.** Most of the damage was
   buildings lost to single Grunts, which is the real problem (2). But the stop takes no account of the army lead.
4. **No rescout:** the Rover died at 103-135 s in all five.
5. **check_game.py FAILs:**
   - energy stall at 2:00 in swe191 (95.9/s) and swe194;
   - metal stall at 3:00 in swe191, swe193 and swe194 (swe193 also at 2:00);
   - army idle while stronger in all five (swe192 and swe195 in minutes 3-4);
   - behind the winners on extractors and constructors in minutes 1-4.

## vs the winners (`runs/vs_winners_191-195.txt`)
- **Top gaps:**
  - 1:00 e_inc 50 vs 78 (1.65);
  - 2:00 m_inc 6.6 vs 8.0 (1.17);
  - 2:00 m_bank 52 vs 245 (1.01);
  - mex_before_lab 2 vs 3, energy_before_lab 1 vs 3, 4:00 mex 5 vs 9 (each 1.00).
- `1:00 army 31 vs 0 gap 31000000` is the zero-spread artefact again.
- The opener is unchanged (M M E L at 58 s), so the 1:00 rows are identical to swe186-190.

## Sight gaps (all five)
- **Unseen army** (truth 172-484, known 43-215). **Inferable** from the clock and the bot lab; the model floors it at our power
  instead.
- **A raider's target** (swe192, swe195). **Inferable** from its heading; the Grunts were in sight of our buildings.
- **Towers** (defM 90 in swe192 and swe195 by 4:00). **In sight or radar only.**
- No new script-blind fact.
