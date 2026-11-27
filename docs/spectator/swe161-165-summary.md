# Spectator summary: swe161-165 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Changes under test: (a) a fighter's value counts only the enemy raiders that can reach us by the time the unit is ready (swe156-160 counted every raider their lab had made); (b) the scout's information value uses what exists anywhere on the map. Scouting watched for issue #123.
Per-game notes: [swe161](swe161.md), [swe162](swe162.md), [swe163](swe163.md), [swe164](swe164.md), [swe165](swe165.md). No `ERR  :` line in any game. Start (1216, 3408) and the opener to the lab (2 extractors, 1 solar, armvp ordered 38-39 s, up 59-64 s) are identical in all five. BARb opened vehicle plant (corgator) in 4, bot lab (corak) in swe163.

Values are ours / BARb from `[HARNESS]` at the minute (con = builders incl. commander).

| game | stop | stat (ours vs BARb) | con 2:00 | con 3:00 | con 4:00 | mex 2:00 | mex 3:00 | mex 4:00 | m_inc 2:00 | m_inc 3:00 | m_inc 4:00 | army 2:00 | army 3:00 | army 4:00 | 1st scout | scouts lost |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| swe161 | 3:00 | army 251 vs 386 | 2 / 1 | 3 / 2 | - | 2 / 2 | 3 / 5 | - | 6.6 / 6.6 | 8.9 / 13.5 | - | 31 / 146 | 251 / 386 | - | 91 s | 0 (hit, alive) |
| swe162 | 3:00 | army 220 vs 386 | 2 / 2 | 3 / 3 | - | 2 / 2 | 3 / 5 | - | 6.6 / 6.6 | 8.9 / 11.2 | - | 31 / 146 | 220 / 386 | - | 91 s | 1 (136 s), none after |
| swe163 | 3:00 | metal income 11.2 vs 13.5 | 2 / 2 | 3 / 4 | - | 3 / 3 | 5 / 5 | - | 6.6 / 8.9 | 11.2 / 13.5 | - | 31 / 86 | 220 / 172 | - | 94 s | 1 (134 s), none after |
| swe164 | 4:00 | metal income 15.8 vs 20.4 | 2 / 2 | 3 / 3 | 3 / 4 | 2 / 2 | 4 / 5 | 6 / 8 | 6.6 / 6.6 | 11.2 / 13.5 | 15.8 / 20.4 | 31 / 120 | 330 / 240 | 770 / 480 | 91 s | 1 (133 s), none after |
| swe165 | 3:00 | energy short 1.00 vs 0.00 | 2 / 2 | 3 / 2 | - | 2 / 2 | 4 / 4 | - | 6.6 / 6.6 | 11.2 / 11.2 | - | 31 / 266 | 141 / 386 | - | **60 s** | 0 (alive) |
| **median** | **3:00** | | **2 / 2** | **3 / 3** | 3 / 4 (n 1) | **2 / 2** | **4 / 5** | 6 / 8 (n 1) | **6.6 / 6.6** | **11.2 / 13.5** | 15.8 / 20.4 (n 1) | **31 / 146** | **220 / 386** | 770 / 480 (n 1) | **91 s** | 3 of 5, 0 replaced |
| swe156-160 median | 3:00 | | 1 / 2 | 2 / 4 | 2 / 3.5 (n 2) | 3 / 2 | 4 / 5 | 3 / 5.5 (n 2) | 6.6 / 6.6 | 11.2 / 13.5 | 8.9 / 14.7 (n 2) | 251 / 129 | 471 / 215 | 612 / 466 (n 2) | 65 s | 4 of 5, 2 replaced |

## What the five show
- **Change (a) swung the lab back to constructors, past the winners on army.** Every game's lab built `armcv`, `armfav`, `armcv` (swe165: `armfav`, `armcv`, `armcv`) before its first armflash at f=3869-4161. Builders at 2:00 went 1 -> 2 (winners 3), at 3:00 2 -> 3 (winners 5); army at 2:00 went 251 -> **31** (the scout only; winners 26/86/150) and at 3:00 471 -> 220 (winners q1 234). The previous batch's overshoot is now an undershoot: army 31 vs BARb 146 and 2 of 5 stops on army.
- **The fighter's value steps from 0 to huge at the first seen raider.** Before contact `E 0/0` in every pick to f=2993-3125 (the raid model says `earliest raid 109 -> 152 s`, and no raider reaches us before the armcv is out ~28 s later). Then one corgator or corak gives `armflash ... value 33752 per metal 211.71 ... E 0/276` (swe161), `17540` (swe162), `25724` (swe163, corak E 132), `17217` (swe164); the next pick at about the same E reads 3289-3599. The horizon is "by the time the unit is ready", but the unit lives under those raiders for its whole life: extractors at (1408,2800) and (624,4160) fell at 176-197 s in swe161/165, and swe164 lost the start extractor and radar at 243-248 s.
- **Extractors are still behind**: 4 vs 5 at 3:00 (winners 6), with more builders than in swe156-160 (3 vs 2). The first constructor's first jobs flip between `1:armnanotc` and `13:armmex` (swe161 `f=2777 -> 1:armnanotc`, `f=2792 -> 13:armmex`, extractor up at 159 s; swe162 ends on `22:-` at f=2934 with `13:armmex=2636.75` listed; swe163 makes 29 `-> 1:armnanotc` picks walking away from the lab and builds none).
- **After 3:00 the lab over-builds fighters again** (swe164, the only game past 3:00): 7 armflash in a row against 1-2 seen corgator, army 770 vs 480 at 4:00 while extractors were 6 vs 8 and metal stalled 16.8/s; stopped on metal income. Damage out 69 all game, kills 0.
- **Energy**: 1:00 e_inc 50 vs winners 78 (the largest gap again); swe165 stopped on energy short (bank 0/1400 at 3:00, while `[ANV-CHECK] t=3m ... energy=ok`). swe163 e bank 34 at 3:00.
- Fights: one kill-free [ANV-FIGHT] after another (`enemy metal killed meanwhile 0` in every line); kill share 0.00 in all five. `stay home` reads `home 0 (11.1 raiders due, 3 fighters)` (swe161 f=4830) and `home 32 (11.1 raiders due, 2 fighters)` (swe165 f=4410) while PROD's E at the same time reads 1-2 raiders: two estimates of the same enemy disagree.
- [ANV-CPU] max 135.1-143.7 ms at 1:00 (start search) in all five, 16.2-40.4 ms at 3:00, 45.6 ms at 4:00 (swe164).

## Scouting (issue #123)
| game | ordered | at 120 s | died | fromBase / nearestEnemy | after |
|---|---|---|---|---|---|
| swe161 | f=2721 (91 s) | (3804,2058) forward 0.47 | - (hit by corgator 128 s) | - | 2 later armfav built **as fighter** |
| swe162 | f=2725 (91 s) | (3841,2047) forward 0.48 | **136 s** at (6270,1060) | 5572 / corgator@245 | none: `scouts=0 ... alive 0.00 (walk 50 s, life 42 s) cellSurv 0.00` |
| swe163 | f=2833 (94 s) | (3250,2326) forward 0.37 | **134 s** at (5435,1413) | 4666 / corak@24 | none: `alive 0.00 (... life 25 s) cellSurv 0.00` |
| swe164 | f=2737 (91 s) | (3934,1984) forward 0.50 | **133 s** at (6010,1159) | 5295 / corgator@208 | none at f=5400 and f=7200 (`val 6136 ... alive 0.00`) |
| swe165 | **f=1793 (60 s)** | (5594,1531) forward 0.77 | - | - | `scouts=1 ... alive 0.96` |

- One scout per game, ordered at 91-94 s (60 s in swe165). In swe165 the lab stood at f=1770 and picked at f=1793, **before** the minute's scout update at f=1800: every unit carried an `info` term (armfav 6550). In the other four the pick came at f=1805, after that update, and `armfav=0.00` with no `info` term, so a 12-frame order decided the first unit.
- Three scouts died at 133-136 s at BARb's base edge (fromBase 4666-5572). **None was replaced**: after one death the next scout reads `cellSurv 0.00` / `alive 0.00`, so its value is 0 to the end. The scout's look at their base left no record (`theirs seen 0` in all five through the stop).
- `[ANV-AWARE] seen last minute`: 30 s and 60 s read 1.00 (the start artifact), 90 s 0.00 (0.06 in swe165), 120 s 0.06-0.15, 150-240 s 0.06-0.19.

## vs the 1v1 winners (`runs/vs_winners_161-165.txt`)
largest gaps (|ours - winners| / winners spread):
```
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  4:00 e_inc         ours 130      winners 221.0    gap 1.01
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
  energy_before_lab  ours 1        winners 3.0      gap 1.00
  4:00 builders      ours 3        winners 6.0      gap 1.00
  3:00 builders      ours 3        winners 5.0      gap 1.00
```
Against swe156-160: `2:00 builders` (gap 2.00), `2:00 army` (1.33) and `4:00 m_inc` (2.00) left the list; 2:00 army is now 31 vs winners 26/86/150 (inside the band, at its low end) and 3:00 army 220 vs 234/364/430 (below). The opener gaps (energy at 1:00, extractors and energy before the lab) are unchanged: they sit before any lab decision.

## Sight gaps across the five (truth `[HARNESS] team=1` vs Anarvā's log)
| t | BARb truth (median) | Anarvā knew | player access |
|---|---|---|---|
| 1:00 | army 0, mex 2, lab 0 | `seen: none`, E 0/0 | Nothing missed. |
| 2:00 | army 146 (86-266), mex 2, con 2, lab 1 (+ tower `defM=90` in swe161) | `seen: none` in 4 (swe165: `corgator:1`, `enemyArmyKnown=120`); PROD E 0/0 at f=2993-3125 in all five | Not in sight (scouts mid-map at 120 s). **Inferable**: their lab stood ~60 s; these raiders reached our extractors by 176-197 s. |
| ~2:15 | scouts at their base edge (3 games) | nothing logged from what they saw | In sight for seconds; not recorded. |
| 3:00 | army 386 (172-386), mex 5, con 3 | `seen: 1-2 raiders`, `enemyArmyKnown=86-146`, `theirs seen 0` | Partly in sight; extractors inferable. |
| 4:00 (swe164) | army 480, mex 8, con 4 | `seen: corgator:2`, `enemyArmyKnown=240`, `theirs seen 0` | Inferable from the time and BARb's build rate. |

### Missing to the bot (collected)
1. **Raiders due during the unit's life**, not only by its ready time (all five): E 0/0 until the first contact, then values of 17217-33752 on one raider. The raid-time model (`earliest raid 109 -> 152 s`) already holds the arrival.
2. **Expected enemy extractors / income from the time** (all five; `theirs seen 0` at 3:00 vs 4-5, at 4:00 vs 8). Without it the lab can't see that BARb out-expands it while it builds its 7th armflash (swe164).
3. **What a scout saw**: three scouts reached BARb's base edge; no line records the lab type, extractors or towers they passed.
4. **Scout replacement after a death** (3 of 3 deaths): one loss sets the next scout's survival to 0.00 (`cellSurv 0.00`), so scouting ends at ~135 s.
- Not blindness, readings to fix: the scout's `info` term exists only before the minute's scout update (f=1793 vs f=1805, swe165 vs the rest); `stay home ... 11.1 raiders due` vs PROD's 1-2; `[ANV-CHECK] energy=ok` with bank 0/1400 (swe165); `[ANV-AWARE] seen last minute 1.00` in the first minute.

## Rework first
1. Fighter value: count raiders due within the unit's useful life (from the raid-time model), so it neither reads 0 before contact nor jumps to 33752 on one raider. Then set it against the extractors a constructor would add (swe164: 7 armflash with 6 vs 8 extractors).
2. Scout (issue #123): a death should lower, not zero, the next scout's value, and the path should avoid the cell that killed it; record what the scout saw; make the info value independent of the update order.
3. First constructor's job flip-flop (armnanotc / armmex / `22:-`): 3 builders at 3:00 gave 4 extractors vs the winners' 6.
4. Energy before the lab (1 solar vs winners' 3; 1:00 e_inc 50 vs 78) is the largest gap and unchanged across 15 games.
