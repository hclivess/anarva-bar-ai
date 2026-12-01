# Spectator summary: swe314-318 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

What this batch tested:
- The harness now counts killed_m and lost_m in metal (cost x progress, only when an enemy did the killing).
- army_m counts only finished armed units.
- Energy Converters (`armmakr`) are now offered beside extractor jobs.

Every game was stopped by swing.py; none reached 5:00 except swe317. Notes: [swe314](swe314.md), [swe315](swe315.md),
[swe316](swe316.md), [swe317](swe317.md), [swe318](swe318.md).

| game | stop | stat | real or small totals | state at the stop |
|---|---|---|---|---|
| swe314 | 3:00 | damage share 0.20/0.80 | **small totals** (209 hp) | ahead: m_inc 15.8 vs 11.2, mex 6 vs 4, army 330 vs 172 |
| swe315 | 4:00 | damage share 0.30/0.70 | real | m_inc 11.2 vs 18.1, mex 4 vs 7 (3 far extractors lost to 2 Grunts); army 550 vs 258 idle in a raid/recall loop |
| swe316 | 3:00 | army 110 vs 266 | real | one Incisor took the scout, an extractor and a Flash; army split 1,1 |
| swe317 | 7:00 | metal income 22.7 vs 29.5 | real | mex 9 vs 12 (6 lost to single Incisors), towers 170 vs 630; we won the fights (Flash trade 3.86, damage 0.60) |
| swe318 | 3:00 | army 220 vs 266 | **small totals** (46 metal) | ahead: m_inc 13.6 vs 11.2, mex 5 vs 4; first converter built |

## (1) The measurement fix: correct
- In every sample of every game, team 0 killed_m = team 1 lost_m and the reverse. Examples:
  - swe317 7:00: 386 = 386, 293 = 293;
  - swe315: an 84% frame counted as 42 metal, a progress-0 frame as nothing.
- `army_m` = `armyM` in every sample, so the army stat no longer counts unfinished units.
- Two stops came from small totals, both while we were ahead on economy:
  - swe314: damage share over 209 hp;
  - swe318: army 220 vs 266.
- The other three stops are honest. **Suggestion for swing.py:** require a minimum total before a share stat can stop a
  game. The floor should be computed (for example, the value of one unit from the lab), not a fixed number.

## (2) Converters: offered and picked, built only once
- **Built once in 5 games:** swe318 at **116 s** (f=3489), by the commander.
  - The bank was at 702/1350 when it was picked (f=2985).
  - After the converter was built, the bank held at 75-82% of its cap. In the other games it sat at 96-99%.
  - No energy stall followed. Metal was still at 0 (`metal=STALL 1.9/s`).
- **Picked but never built in swe314-317.** The commander picked `armmakr` repeatedly, then switched to another job
  before reaching the site:
  - swe316: 20 picks at f=3775-4288 while it walked to a far extractor;
  - swe315: 17 picks at 120-145 s and again at 250 s.
- **Energy sat at its cap with metal at 0 in every game.** Examples:
  - swe317 3:00: `metal=STALL 20.0/s short energy=WASTE 3.5/s`;
  - swe317 7:00: `M 0/1550 E 2100/2100`, `eInc 450 ePullReal 226-244`, and builders picked `13:armmex` with no
    converter in the list.
- **Cause found in `BuilderManager.cpp` (~620-642): `wasted` is computed from the energy builders request, not the
  energy actually used.**
  - The code computes `surplusE = AvgEnergyIncome - GetEnergyPull()`.
  - During a metal stall, builders keep requesting energy they cannot spend, so the pull stays high.
  - swe314 f=4144: eInc 120, ePullReal 160, surplus 0, while the bank stood at E 1239/1350.
  - So `wasted` reads 0 and the yield comes out negative exactly when the converter is needed.
  - **Fix:** take the surplus from the bank's own movement (the bank near its cap and rising), or from the real pull.
- **Second cause: the commander holds the converter job alone and drops it for the next pick.** No constructor at base
  took it over.

## (3) RAIDOBS (the raider forecast)
| game | RAIDOBS line | forecast ("raiders due") | truth | error |
|---|---|---|---|---|
| swe315 | 1.0 raiders seen in 77 s | 3.0 | 3 Grunts | about right |
| swe317 | 0.0 seen in 44 s | 2.4-3.3 | about 6-7 Grunt-equivalents | about 2.5x too low |
| swe316 | none (scout died first) | 12.1-12.5 (the fixed model rate) | 4-5 | about 2.5x too high |
| swe314 | none (scout died first) | 6.4 | about 2 | too high |
| swe318 | none (scout died first) | not logged (no stay-home line) | - | - |

- Against Grunts the forecast is right.
- Against Incisors it is too low: an Incisor counts as one raider, but it is worth about 1.9 Grunts.
- Without a sighting of their lab, the fixed model rate (0.12/s) is about 2.5x too high.

## vs_winners: top gaps (`runs/vs_winners_314-318.txt`)
| measure | ours | winners | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |
| 5:00 mex | 7 | 12 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
| 2:00 mex | 2 | 3 | 1.00 |

- We build the lab at 55 s (winners: 64 s) on 2 extractors and 1 energy building (winners: 3 and 3).
- The first minute is short of energy and the second short of metal.
- 4:00 mex 5.5 against the winners' 9.

## The 3 most important things seen
1. **Far extractors lost to single raiders, answered only when the raider arrives.** 13 extractors or frames were lost
   across the batch. The op forms when the raider is seen on the extractor, and the extractor dies between the op and
   the engage:
   - swe316: op f=4830, extractor died f=4899, engage f=4980;
   - swe315: op f=6360, deaths at f=6495 and f=6716, engage f=6750;
   - swe317: four extractors at f=7166-10646, against an army that won its fights 3.86 to 1 and led 1021 vs 800.

   In swe317, BARb went from 6 to 11 extractors in 4:00-6:00 while we went from 7 to 5.
2. **Raid/recall loops: the army neither raids nor defends.** The Director creates a raid op, then recalls it the next
   tick to meet a raider it never creates an op for:
   - swe315: 21 recalls at f=4890-5580 (`meeting the corak at (1221,5719) saves 232`), then the frame at (1376,5344)
     was left at f=5576;
   - swe317: 4 recalls at f=6930-7020.

   The army also splits into squads of one: `1,1,1,1,1` (swe315), `1,1` against an Incisor (swe316).
3. **Energy at its cap with metal at 0, and the converter test reads the request.** See (2). Late in swe317 we also never
   attacked their towers (two ops on their commander pulled back at `defence 13.8` vs strength 12.9) while BARb's towers
   grew from 90 to 630 metal.

## Sight gaps
- **No new script-blind fact in the batch.**
- The gaps were acting on what was in sight (raiders on our extractors) and the forecast's Incisor weighting.
- BARb's energy stalls (swe315 3:00 `e=0`, swe316 `e=2/1300`) are hidden from players too.
