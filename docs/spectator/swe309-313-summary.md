# Spectator summary: swe309-313 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe304-308's plus (1) the raid estimate corrected by sighting their lab (`[ANV-RAIDOBS]`), (2) Radar::Update
precompute and a per-frame cache in Command's OursThreatened. No script error in any game.

## Per game
| game | stop | stat | state at the stop | note |
|---|---|---|---|---|
| [swe309](swe309.md) | 3:00 | army 186 vs 266 | income 15.8 vs 11.2, mex 6 vs 4, **armed 155 vs 146** | **small numbers while ahead**: `army_m` counts BARb's units in production; only the scout lost |
| [swe310](swe310.md) | 5:00 | kill share 0.33 vs 0.67 | **army 942 vs 120**, damage 0.51, energy stalled | **small numbers while ahead**: kill share is a unit *count* (2 vs 4: three 50-metal extractors and a Rover); in metal 240 killed vs 181 lost |
| [swe311](swe311.md) | 6:00 | metal income 13.5 vs 20.4 | mex 5 vs 8, army 911 vs 1260 | real: 3 extractors to Incisors at 240-272 s, not rebuilt; army lead of 5:00 (911 vs 340) unused |
| [swe312](swe312.md) | 3:00 | damage share 0.00 vs 1.00 | income 15.8 vs 8.9, mex 6 vs 3, **army 440 vs 240** | **small numbers while ahead**: 102 hp in all, the scout's death to their commander |
| [swe313](swe313.md) | 3:00 | army 251 vs 386 | armed 141 vs 386, income 11.2 = 11.2 | real: lab opened armcv first, 3 constructors in its first 6; far extractor lost at 165 s |

Three of five stops (309, 310, 312) came while we led in income, extractors and (armed) army. The swing rule's
damage/kill shares and `army_m` need an absolute floor or metal weighting before they can judge a game this early:
- `killed_m`/`lost_m` in `zz_ai_test_harness.lua` are `unitsKilled`/`unitsDied` (counts), not metal;
- `army_m` sums `GetTeamUnits`, which includes nanoframes in the lab (swe309: 266 vs the tech line's armed 146).

## RAIDOBS
| game | line | k, T, rate (model) | forecast vs truth (Grunt-units; Rascal ~0.4, Incisor ~1.9) |
|---|---|---|---|
| 309 | t=99 s | 0.4 in 42 s -> 0.03/s (0.12) | 3:00: 3.1 vs ~2.2 (Rascals) - 1.4x high; in metal at 43, 133 vs armyM 146 |
| 310 | t=103 s | 0.0 in 46 s -> 0.02/s (0.12) | 2:00 0.4 vs 1.9, 3:00 1.7 vs 3.9, 4:00 3.0 vs 5.8 - 2-5x low |
| 311 | t=103 s | 0.0 in 45 s -> 0.02/s (0.12) | as 310 to 4:00; a silent re-base at ~280 s took it to 6.9-9.8 (5:00 truth ~5.4) |
| 312 | t=101 s | 0.0 in 44 s -> 0.02/s (0.12) | 2:00 0.4 vs 1.9, 3:00 1.8 vs 3.9 |
| 313 | t=133 s | 0.0 in 77 s -> 0.01/s (0.12) | 3:00 0.6 vs ~6 - ~10x low |

- It acts in every game: the model's 0.12/s (the 10-12 "raiders due" of swe307) is gone. Stay-home "raiders due"
  **dropped** to 2.8-3.2 (309, f=5430-5880), 2.1-3.0 (310, f=6270-7920), 1.6-3.0 (311 before 294 s), against swe307's
  10.4-12.5 at 144-161 s.
- But it now errs low against Incisors. Two causes in `ObserveRaidLab` (brain.as ~3550): (a) the rate counts one
  *raider* (the model's Grunt) per interval while k is in strength units, so each Incisor (~1.9) adds only 1; (b) k
  counts only the units known at the sighting: in 4 of 5 games the scout reached their plant before or just after its
  first unit and saw k=0, so (k + 1)/T reads the lab's age, not its output - worst with a late sighting (313: 77 s).
- Re-bases are silent: logged only on the first sighting or at `int(now) % 30 == 0` (swe311's jump 3.0 -> 6.9 at 294 s
  has no line).

## CPU (change 2)
Radar::Update 5-7 ms per minute (in the top 6 only at f=3600 / 5400); Command::Update 39-128 ms per minute, max 1-3 ms,
against 38-57 in swe307/308 with similar armies; ANV-CPU mean 0.32-0.74 ms, max 9-77 ms after load. No regression, no
measurable gain at these unit counts.

## vs_winners (runs/vs_winners_309-313.txt, ours vs 106 1v1 winners)
1. **1:00 e_inc 50 vs 78** (gap 1.65); `energy_before_lab 1 vs 3`, `mex_before_lab 2 vs 3` (gap 1.00 each).
2. **5:00 mex 5.5 vs 12** (1.30) and **5:00 m_inc 14.7 vs 24.8** (1.18): the economy stops at ~6 extractors after 3:00
   (310, 311).
3. 4:00 m_bank 412 vs 116 (1.17): metal unspent; 2:00 m_inc 6.6 vs 8.0 (1.17).
- At 3:00 we are at the winners' median (m_inc 15.8 vs 12.6, army 361 vs 364, mex 6 vs 6); the gap opens after 3:00.
  `first_armed_s` 57 vs 96: our first armed unit is the scout Rover.

## The 3 most important things
1. **The stop rule stops won games on small numbers** (309, 310, 312). swe312 f=5400: damage 0 vs 102 hp (the scout's
   death at f=3166) with income 15.8 vs 8.9 and army 440 vs 240; swe310 f=9000: kill share 2 vs 4 *units* with army 942
   vs 120 and 240 metal killed vs 181 lost (`[ANV-CHECK] t=5m ... killed=240`); swe309 f=5400: army 186 vs 266 where the
   armed metal was 155 vs 146. These games say nothing about the change under test past 3:00.
2. **The far extractors still die to single Incisors, and the answer comes as they die**: (2480,2880) in 310 (f=7099),
   311 (f=7706), 313 (f=4958); (1376,5344) in 310 (f=6406); swe311's (2032,3360) at f=8170 845 out with 6 units
   engaging since f=8100, and its radar at f=8370. Ops are created at the Incisor's sighting (`op enemy 24675 ... units
   4` f=6300, `engage` f=6330, extractor dead f=6406), i.e. when it is already on the extractor: no radar
   (`radars 0` in 4 games) and squads of single units (`sizes=1,1,1,1,1,1` swe311 f=6750, `1,1,1,1` swe312 f=5400).
3. **The commander still loops on marginal risk**: `CommRedirect: armllt gain 59 < risk 60` / `CommRisk: leaving job`
   every second (309: 19 in 19 s, f=4860-5400; 311: 16 in 30 s around f=6900-7121; 313: 9 in 5 s, f=5040-5196), and the
   CommRisk line prints the safe job's numbers (`risk 12 > gain 59`), since `CommSafeJob -> CommBestJob` overwrites
   `lastRisk`/`lastGain` before the log. Meanwhile it stands 1330-2021 from base (312, 313 at 180 s; 310 at 300 s)
   against the 1v1 winners' median 276 at 3-6 min. And the lab and army leave leads unused: swe311 5:00-6:00 two raids
   recalled within 1 s (f=9390) and 20 s (f=11400) to meet single Incisors, the lab on constructors only, while BARb's
   armyM went 340 -> 1260.
