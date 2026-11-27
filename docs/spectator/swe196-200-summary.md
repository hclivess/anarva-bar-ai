# Spectator summary: swe196-200 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Script 768acdc. Core 648114a0: the commander's extractor value counts only the time it is up sooner than the nearest
constructor. That now includes one the lab can still make (`ref/circuitai/src/circuit/module/BuilderManager.cpp:697-756`).

Per-game notes: [swe196](swe196.md), [swe197](swe197.md), [swe198](swe198.md), [swe199](swe199.md), [swe200](swe200.md).

## Stops and the commander
| run | BARb | stop | stat | army at stop | mex 1:00/2:00/3:00 | e_inc 1:00/2:00/3:00 | armcom spot 54 (dist, frame) | MEXVAL window then |
|---|---|---|---|---|---|---|---|---|
| swe196 | bot lab | 3:00 | damage share 0.17 | **330 / 258** | 2 / 2 / 5 | 50 / 120 / 150 | 926, f=2801 | 14 s |
| swe197 | vehicle | 3:00 | army 220 / 386 | 220 / 386 | 2 / 2 / **2** | 50 / 120 / 150 | 829, f=2809 | 1 s |
| swe198 | bot lab | 3:00 | m_inc 8.9 / 13.5 | **251 / 172** | 2 / 2 / 3 | 50 / 120 / 140 | 979, f=2321 | 32 s |
| swe199 | vehicle | 3:00 | **kill share** 0 / 1 (the Rover) | **440 / 386** | 2 / 2 / **7** | 50 / 120 / 130 | 887, f=3242 | - |
| swe200 | bot lab | 3:00 | m_inc 11.2 / 13.5 | **330 / 215** | 2 / 2 / 4 | 50 / 120 / 130 | 835, f=2199 | 36 s |

- **Extractors at 3:00:** median 4 (2-7). swe191-195 had median 3; the winners have 6.
- **Energy income:** identical to swe191-195 (50 / 120 / ~140). The winners have 78 / 164 / 190.
- **Our army led at the stop in four of five.**

## Mechanism verdict: the value now acts, the commander still walks out
- **The window is cut.** `[ANV-MEXVAL]` at 60 s (f=1817) reads `window 45-46` in all five, against the ~570 s of swe191-195.
  The later reads before spot 54 are 14-36 s, down to 1 s in swe197 (f=2801, V 2).
- `[ANV-COMMEX]` (18-45 lines a game) shows `tOther` 30-67 s and windows 0-16 s.
  - The log fires only when f%300 < 9 (BuilderManager.cpp:750), so it misses the spot 54 decisions. MEXVAL covers them.
- **The commander still took spot 54 at 829-979 in all five** (f=2199-3242). Then it went on to 935-1324 for LLTs, radars and
  far spots (swe196, swe199, swe200).

**Why.** The extractor is not what makes it go. The energy price is.
- In every spot 54 pick, `pE 0.0143`: the energy price floor. Two cases:
  - **with a near-empty bank:** swe197 `E 67/1250`, swe196 `E 108/1250`;
  - **with no solar on the list at all:** swe198 and swe200, where only mex and armcv were listed.
- With the price at the floor, even a 1-14 s window beats the solar (swe197: mex 666 vs solar 1081; swe196: 1051 vs 1652).
- At f=2857 in swe197, `ePlanned` rose from 78 to 103, above eInc 88. `pE` jumped to 0.0692, the solar scored 65.8 vs the
  mex's 1703, and the commander turned back.
- **The code:** the think-ahead branch prices energy only when `GetPlannedEnergy() > GetAvgEnergyIncome()`
  (BuilderManager.cpp:417). The bank level and the lab's next units (Flashes at 72 E/s) do not count until they are planned.
  - The energy ran empty at 2:00 anyway in swe197 (e 1).
  - This is the same step the code's own comment at 403-405 warns about. It flips with the plan, not with the need.

## Top problems (ranked)
1. **Energy price is a step on planned vs income, blind to the bank and the lab's coming draw** (BuilderManager.cpp:412-421).
   - It sends the commander out and makes it flip mex <-> solar.
   - Energy then stalls at 2:00 or overflows at 3:00 with metal at 0: swe196 m bank 0 at 2:00 and 3:00, swe197 e 1 at 2:00.
   - Fix direction: price energy by when the bank runs dry at the draw the lab will make. That is the lab's queued unit energy
     per second against income, from the unit defs. Do not wait for it to be planned.
2. **Stale sightings and the OurPower floor still set the defence.**
   - swe199 `strength 1.8 vs defence 11.6`, from a corgator, corcom and corfav seen at 107 s.
   - swe198 `1.6 vs 2.2` with 86-172 of Grunts on the map.
   - These are problems 1 and 2 of [swe186-190](swe186-190-summary.md) (brain.as:5717-5727, 6137).
3. **A raider in our base is skipped.**
   - swe197: 24 `skip enemy 2772` lines, an Incisor walking to 80 from our start, `strength 1.7 vs defence 2.2-2.6`.
   - It killed the nano (230 metal).
   - The defence around it is the stale sightings again (problem 2).
4. **The home chase ends `target gone`** (swe198 7 s, killed 0). One success: swe200 killed a Grunt at our base after a raid
   recall (`saves 4371`). The extractors at (2480,2880) and (576,4608) were lost again (swe196, swe200).
5. **swing.py stops on a one-kill share.** swe199 was ahead on army (440/386), income (18.1/11.2) and extractors (7/4), and
   stopped on kill share 1.0 from one Rover. A share of a total that small says nothing about who is outplayed.
6. **check_game.py:**
   - swe196 FAILs: metal stall at 2:00 and 3:00; army idle while stronger in minutes 1 and 3; behind the winners on extractors
     and constructors in minutes 1-3.
   - swe197 FAILs: energy stall at 2:00 and metal stall at 3:00; units idle with a target in reach in minute 3.
   - swe198 FAILs: metal stall at 2:00; army idle while stronger in minutes 1-3; behind the winners on energy, extractors and
     constructors in minutes 1-3.
   - swe199 FAILs: army idle while stronger in minutes 1 and 3; behind the winners on energy in minutes 1-3.
   - swe200 FAILs: metal stall at 2:00; behind the winners on energy, extractors and constructors in minutes 1-3.
7. **Opener and lab unchanged** (M M E L at 58 s), so the 1:00 gaps are the same as in the last three batches.

## vs the winners (`runs/vs_winners_196-200.txt`)
- **Top gaps:**
  - 1:00 e_inc 50 vs 78 (1.65);
  - 2:00 m_bank 0 vs 245 (1.28);
  - 2:00 m_inc 6.6 vs 8.0 (1.17);
  - 1:00 m_inc, mex_before_lab 2 vs 3, energy_before_lab 1 vs 3, 3:00 builders 3 vs 5 (each 1.00).
- `1:00 army 31 vs 0` is the zero-spread artefact.
- **3:00:**
  - m_inc 11.2 vs 12.6;
  - mex 4 vs 6;
  - army 330 vs 364 (inside the winners' q1-q3 for the first time in these batches);
  - e_inc 140 vs 190.

## Sight gaps (all five)
- **Unseen army.** **Inferable**; read as our power.
- **Stale sightings** of the commander, a Rascal and an Incisor at ~106 s. **Inferable as stale**: a player knows their age.
  Check whether the per-enemy last-seen frame reaches the script; if not, it belongs in SCRIPT_SIGHT.md.
- **Raiders' targets.** **Inferable** from heading.
- **Towers** (defM 90 in swe197 and swe199). **In sight or radar only.**
- No new script-blind fact confirmed.
