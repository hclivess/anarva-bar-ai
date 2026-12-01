# Spectator summary: swe329-333 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe324-328's, plus (1) dead raiders from `AiGetKnownEnemyIds` (hidden enemies included: a raider counts dead only
when the core drops it), (2) seen-dead raiders subtracted even when their lab was never seen, (3) the raid rate capped by
`ArmyShare()` x income / raider cost. No script error in any game. BARb opened a **vehicle plant** in all five (Incisor,
Rascal); one forecast "raider unit" is a Grunt's strength, an Incisor reads 1.9 (~63 metal per unit).

| game | stop | stat at the stop | income ours/BARb | army ours/BARb | extractors lost (to) | note |
|---|---|---|---|---|---|---|
| [swe329](swe329.md) | 6:00 | metal income 19.1/24.9 | 19.1 / 24.9 | 770 / 1356 | 2 (one Rascal) | real; 691 vs 386 at 4:00 given away chasing one Rascal (5 ops, 0 killed) |
| [swe330](swe330.md) | 5:00 | metal income 11.2/18.1 | 11.2 / 18.1 | 801 / 600 | 2 (one Incisor) | real; pull 25-27 vs income 9-11; a raid did go out (f=6420) |
| [swe331](swe331.md) | 5:00 | metal income 13.5/15.8 | 13.5 / 15.8 | 1241 / 560 | 2 (single Incisors) | real on income; 13 fighters idle at home (`none=13`), lab never seen |
| [swe332](swe332.md) | 3:00 | army 220/266 | **15.8 / 8.9** | 220 / 266 | 0 | **false stop**: army stat alone, +28% army+buildings, 6 vs 3 extractors |
| [swe333](swe333.md) | 5:00 | metal income 18.1/20.4 | 18.1 / 20.4 | 1021 / 480 | 1 (one Incisor) | borderline; attack on their base under way (f=7560), kill share 0.78 |

## Verdicts
**(1) Known enemy ids: acts, the forecast no longer collapses.** swe330: re-based to 6.2 seen at f=7440, the due then
rose 4.4 (f=7890) -> 6.0 (f=9150): hidden Incisors stayed alive, while in swe326-328 the same sequence fell to 2-3.
swe333: the Incisor seen at 133 s stays in the count while `enemyArmyKnown` dropped it (26 at 4:00, 0 at 5:00). swe329 and
swe332: nothing of theirs died, so there was nothing to check.

**(2) Dead subtracted without their lab seen: the case it was made for came up once and can't be seen.** In swe331 the lab
was never seen and 2 Incisors died (3.8 units), but `RaidAlive` is printed only in `stay home`, which never ran. The line
that did act there is the plant's `RaidFloor`, and it subtracts no dead: from f=6945 E was above S, reaching E 2259 vs
S 2050 at f=8121, ~15 units at 0.12/s against 4-9 true (2-4x high).

**(3) ArmyShare cap: never binds.** Our labs made mostly Flashes (ArmyShare 0.6-0.8), so share x income / raider cost
stays above the model's 0.12/s. Where the lab was seen, the sighting's rate (k+1)/T decides: 0.013/s (swe329, 0 raiders
seen at 78 s), 0.03-0.04/s elsewhere. swe332 (Rascal-first lab, share ~0.15) is the only game where the two came out
equal, and it stopped at 3:00.

**Forecast vs truth** (reconstructed; printed only in swe330):

| game | forecast | truth | error |
|---|---|---|---|
| swe329 | ~4.7 units (~300 metal) at 6:00 | 1356 | 4-7x low (0-raider sighting cap) |
| swe330 | 5.8 units (~365) at 5:00 | 600 | 1.6x low |
| swe331 | plant floor ~15 units | 240-560 | 2-4x high |
| swe332 | 2.8 units (~175) at 3:00 | 266 | 1.5x low |
| swe333 | ~6.2 units (~390) at 5:00 | 480 | 1.2x low |

Last batch was 3.6x high to 10x low; this one is 4x high to 7x low, with three games inside 1.6x.

**Does the army leave home when ahead?** Sometimes:
- swe330: a raid on their start at f=6420.
- swe333: an attack on their base at f=7560 at 2.1x.
- swe329: the army did not leave at 1.8x, and only went at 6:00.
- swe331: the army stood idle at 2.2x (`none=13`).

`stay home` printed only in swe330; elsewhere the army either chased or did nothing. In every game it chased lone
raiders first:
- swe329: Rascal 12545, 5 ops, 0 killed, and it took 2 extractors anyway.
- swe333: Rascal 6383, 6 ops (f=4410-7350) for 26 metal.
- swe330 and swe331: the Incisor took its extractor under the op before dying.

## Also tracked
- **Extractors lost to single raiders: 7 in 5 games**, at the same spots: (2480,2880) in swe330, swe331 and swe333;
  (1376,5344) in swe329, swe331 and swe332 (after its stop). Every loss came with an op on the raider under way.
- **Metal bank after 4:00:**
  - low in swe329-331: 9-342, with a stall at 3:00 in swe331;
  - 433 at 5:00 in swe333;
  - builders over-committed in swe330 (pull 25-27 against income 9-11).
- **Builders at 4:00:** 3 constructors + commander in every game, against the winners' 4/6/7 (q1/median/q3).
  `idleBuilders` was 0 in every game, so the limit is the lab's choice (Flash value above `armcv`), not idleness.
- **`enemyArmyKnown` forgets** Incisors that go out of sight (swe329 26 vs 386-1356; swe330 120 vs 480; swe333 0 vs 480).
  `ratio` reads 1.8-5.8 when the true ratio is 0.6-2.1. A player keeps a seen raider that wasn't killed, so this is
  script blindness in the army count; the forecast's dead set already holds those units.
- **swing.py army floor:** swe332 stopped at 3:00 on 220 vs 266, while we led income +78%, extractors 6 vs 3 and
  army+buildings +28%. Second false stop on the army stat (after swe326).
- **Hp on surviving buildings counted as loss:** swe333's damage share was 0.37 while its kill share was 0.78 (508 metal
  of damage taken, but lost_m only 74). `dmgm_in` books chip damage on extractors and constructors that lived. The
  damage share is not a swing signal while the kill share disagrees this much.

## vs winners (`runs/vs_winners_329-333.txt`, 106 1v1 winners in `runs/replays.db`)
```
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  5:00 mex           ours 5        winners 12.0     gap 1.40
  4:00 m_inc         ours 12.35    winners 19.1     gap 1.32
  5:00 m_inc         ours 13.7     winners 24.8     gap 1.29
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  4:00 mex           ours 4.5      winners 9.0      gap 1.12
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
```
These are the same gaps as last batch:
- The opener: 2 extractors and 1 solar before the lab (the winners make 3 and 3), so 1:00 energy is 50 vs 78.
- Extractors from 4:00: 4.5 vs 9 at 4:00 and 5 vs 12 at 5:00.

Our army sits above the winners' q3 at 4:00 (746 vs 602, q3 720) and in range at 5:00. Builders are low at 4:00 (3
vs 6). The army is not short; the metal it costs comes out of extractors, and it doesn't stop raiders reaching them.

## The three most important problems
1. **The army chases lone raiders and loses the extractor anyway.**
   - 7 extractors fell to single Rascals or Incisors in 5 games, each with an op on the raider under way.
   - The op value (`defence 0.4 loss~0-1`) reads a chase as free, but a Flash can't catch a Rascal that runs, and the
     raider reaches its extractor before the op does.
   - A player covers the spot (a tower or a picket at the extractor raiders come to, the same three spots every game)
     and keeps the army trading.
2. **Too few extractors and builders (the top vs_winners gaps).**
   - We had 3 constructors at 4:00 against the winners' 6, with no builder idle.
   - The lab keeps valuing Flashes over constructors while our army is already above the winners' q3 (746 vs 602).
   - The opener is still 2 extractors and 1 solar before the lab.
3. **The army count and the stop are blind.**
   - `enemyArmyKnown` forgets raiders out of sight, which inflates `ratio`, and the army idles or misjudges: swe329 read
     1.8-2.1 while BARb's army was 1.9x ours; in swe331 13 fighters stood idle.
   - The forecast is printed only in `stay home`, so mechanisms (2) and (3) can't be checked in 4 of 5 games. Log
     `RaidAlive`/`RaidCount`/`RaidRateNow` in `ANV-CHECK` every minute.
   - swing.py's army stat needs a floor (swe332 was a false stop).
