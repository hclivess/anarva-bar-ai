# Spectator summary: swe231-235 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Notes: [swe231](swe231.md), [swe232](swe232.md), [swe233](swe233.md), [swe234](swe234.md), [swe235](swe235.md).
vs winners: `runs/vs_winners_231-235.txt`. All five compiled (no `ERR  :`), all five stopped by swing.py, none won.
Change under test (brain.as, Command op fight step): a unit outranged by the nearest armed enemy closes on that
enemy's lead position (order key "close...") instead of holding at its own range and strafing.

## Stops
| game | BARb lab | stop | reason | army ours/BARb | m_inc ours/BARb | lost (ours) | op raiders killed | replay-model win chance at stop |
|---|---|---|---|---|---|---|---|---|
| swe231 | corlab | 3:00 | metal income 11.2 vs 13.5 | 220/312 | 11.2/13.5 | 1 Rover | - (no op) | 54% |
| swe232 | corvp | **6:00** | kill share 0.31 | 1021/800 | 29.5/23.8 | 5 Rovers, 1 Blitz, 2 extractors, radar | 3 Incisors | - |
| swe233 | corvp | 5:00 | damage share 0.40 | 897/560 | 22.7/20.4 | 1 Rover, 1 Pawn | 2 Incisors | 52% |
| swe234 | corvp | 5:00 | damage share 0.46 | 911/726 | 22.7/22.7 | 2 Rovers, 1 extractor | 2 Incisors | 73% |
| swe235 | corlab | 5:00 | damage share 0.38 | 1021/344 | 24.9/24.9 | 1 Rover | 3 Grunts | 74% |

The games went longer than swe226-230 (stops 3:00-4:00 there; 5:00-6:00 here in four of five). In four games we led or
matched on army and income at the stop; three were stopped on damage share with kill share 0.50-0.75.

## Mechanism verdict: acts, and does what it was meant to
- **Fire rate in op fights.** `[ANV-MICRO]` samples inside op windows (from `[ANV-CMD] op enemy` to its
  `[ANV-FIGHT] ... ended`), summed:
  | set | contact | fired | noReply | outranged |
  |---|---|---|---|---|
  | swe226-230 (before) | 48 | 26 (54%) | 20 (42%) | 22 (46%) |
  | swe231-235 (after) | 103 | **86 (83%)** | **8 (8%)** | **14 (14%)** |
  Per game after: swe232 32/41 fired, 233 20/25, 234 24/25, 235 10/12 (swe231 had no op).
- **Raiders killed, and how fast.** 15 ops, 10 raiders killed (995 enemy metal) in 10-32 s, median 12 s. Before: 7 ops,
  86 enemy metal killed in total; swe230's Grunt lived through a 53 s op and killed 3 extractors.
  Against the same enemy as swe230 (Grunt, corlab): swe235 killed 3 Grunts in 10, 10 and 11 s with no loss.
- **Cost of closing.** No unit died to a tower or group right after a close. One unit was lost inside an op (swe233,
  a Pawn arriving first, 269 s, to the Incisor it was sent at, which died 13 s later).
- Not fixed by this: raiders still kill before the op contacts them (swe232 op 7969: no micro sample for 18 s while the
  squad walked to its own centre, spread 5.8r -> 1.4r, and the Incisor killed a Rover, an extractor and the radar);
  and a fast raider escapes (swe234 Rascal 12218: three ops of 2-8 s, killed 0, then 463 damage to buildings).
- Caveat: three of four ops-games were against BARb's vehicle plant (Incisors), only one against the Grunt.

## vs winners (runs/vs_winners_231-235.txt, 106 1v1 winners)
Largest gaps (in winners' spreads): **1:00 energy 50 vs 78 (1.65)**; 2:00 metal income 6.6 vs 8.0 (1.17); 1:00 metal
income 6.6 vs 7.7 (1.0); extractors before the lab 2 vs 3 (1.0); energy buildings before the lab 1 vs 3 (1.0); builders
at 3:00 3 vs 5 (1.0); 2:00 extractors 2 vs 3; 2:00 builders 2 vs 3. Lab at 69 s (winners 64). At 5:00 our army is above
the winners' median (904 vs 826) and income level (22.7 vs 24.8), but builders 4 vs 7 and extractors 9 vs 12.
The top gap is unchanged from swe226-230 to the digit: this change does not touch the opener.

## Top issues, ranked by what they cost
1. **A larger army that never attacks or raids.** At the stop: swe232 1021 vs 800 (`none=10`, 1221 banked), swe233 897 vs
   560 (`none=11`, 10 squads of 1-2), swe234 911 vs 726 (`none=9`), swe235 **1021 vs 344** (`none=10`, 526 banked).
   `attack=0` in every `[ANV-CHECK]`. The raid value counts only the raiders due: swe232 6:00 `stay home: raid spot
   (6176,2784) ... gain -89 (strength 2.0 vs defence 10.8) <= home 0 (3.0 raiders due, 10 fighters)`. check_game "army
   idle while stronger" in all four. This is the convert-the-advantage gap and what the winners' curve does from 4:00.
2. **The opener: energy 50 vs 78 at 1:00, 2 extractors to ~2:15.** All five: 2 extractors + 1 solar before the lab at
   67-70 s, 3-4 solars after it, the 3rd extractor at 134-139 s (swe235 114 s; winners 48-52 s). Then a metal stall at
   3:00 with a full energy bank (swe231 `STALL 32.1/s`, bank E 1439/1450, M 0; swe233 `STALL 28.8/s`, E 1438/1450).
   It cost swe231 (stopped at 3:00 on metal income 11.2 vs 13.5) and is the vs_winners top gap.
3. **Constructors 4 against the winners' 6.6-7.8** from 4:00 on in every game (BARb itself had 7 in swe235). Builders
   stuck at 4 while metal banked 337-1221 at 5:00-6:00.
4. **Rovers fed as deep scouts.** 10 Rovers lost in the batch, 8 of them 3758-5775 out on `job=task2` (swe232 alone:
   5 Rovers, trade 0.18 - the kill-share stop at 6:00 while we led income 29.5 vs 23.8).
5. **The enemy picture is lost or frozen.** `enemyArmyKnown` falls to 0 a minute after seeing 120-240 (swe232 4:00,
   swe233 5:00, swe234 3:00); in swe235 `enemy armed 3 strength 1120` and `enemyArmyKnown=86` don't change from 180 s
   to 300 s while three Grunts died. A player remembers what he saw and counts the lab's output from the clock.
6. **Raiders hit before contact**: the op squad joins its centre before engaging (swe232 op 7969, 18 s without
   contact, 3 kills by the raider); Grunts reached our vehicle plant (157 damage) in swe235 with 6 pickets spread 901.
7. **Commander 1040-1116 from base at 3:00** (swe231, swe233) on extractor trips after 70 s.
8. Measurement: three stops came on damage share while kill share was 0.50-0.75 and the replay model gave 52-74%; the
   damage share counts damage absorbed by units and buildings that survived. And `[ANV-DMG]` has no line after t=3m
   in swe233 though 2766 damage was taken (log blind spot).

## Sight gaps
No new script-blind fact. BARb's energy stalls (bank 6-43 at 2:00 and 5:00 in four games) are hidden from players too.
The repeated gap is ours, not the script's: memory (units seen and then forgotten, `enemyArmyKnown` back to 0) and
inference (the lab's output from the clock). Those are model gaps a player doesn't have.
