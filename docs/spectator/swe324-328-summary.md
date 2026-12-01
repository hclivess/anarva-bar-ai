# Spectator summary: swe324-328 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe319-323's, plus (1) the raid forecast subtracts killed raiders (`RaidAlive` = `RaidCount` - `raidDeadSum`, ids that
left the enemy list), (2) the opener shifts each plan's raid arrival by its own lab time. No script error in any game.

| game | BARb opened | stop | stat at the stop | income ours/BARb | army ours/BARb | extractors lost | note |
|---|---|---|---|---|---|---|---|
| [swe324](swe324.md) | bot lab | 4:00 | army+buildings 2610/3289 | 13.5 / 15.8 | 550 / 269 | 2 | real; their lab never seen |
| [swe325](swe325.md) | bot lab | 4:00 | army+buildings 2661/3001 | 11.2 / 18.1 | 691 / 301 | 3 | real; one Grunt took 2 extractors + radar while chased |
| [swe326](swe326.md) | vehicle plant | 7:00 | army 801/1090 | **22.7 / 20.4** | 801 / 1090 | 4 | doubtful: army stat alone, +39% overall; commander killed 5 Flashes |
| [swe327](swe327.md) | bot lab | 6:00 | metal income 13.5/21.5 | 13.5 / 21.5 | 832 / 884 | 5 | real; 7 Grunts vs an army held home on "3 due" |
| [swe328](swe328.md) | bot lab | 6:00 | metal income 15.8/18.1 | 15.8 / 18.1 | 990 / 1261 | 4 | real; lead at 3:00-4:00 (7 vs 4 extractors, 2x army) given away |

## Verdicts
**(1) Raid forecast less the dead: acts only after their lab is seen, and then over-subtracts.**
- swe324, swe325: their lab never seen (Rover died at f=2886 / f=4271), **no `[ANV-RAIDOBS]` line**, `raidSeenT < 0`, no
  subtraction: 14.4 due at f=5310 vs 4 Grunts (3.6x high), 12.4 at f=4770 vs 5 (2.5x). A Grunt seen implies a bot lab,
  but the chain waits for the lab itself.
- swe326-328: lab seen, the subtraction runs, and the forecast falls **far below the truth**: swe326 3.5 due (f=11910)
  with 14.6 seen and 31% of BARb's army killed; swe327 3.1-3.3 at 5:00 vs 15 Grunts (4.5x low); swe328 2.1 at f=9060 vs
  ~23 (10x low).
- **Cause in the core**: `Bridge_GetEnemyIds` skips `IsHidden()` enemies (`ref/circuitai/src/circuit/script/InitScript.cpp:1084`),
  and `CMapManager::HostileInLOS` sets HIDDEN when a unit is out of radar/LOS and its last position comes back into our LOS
  (`map/MapManager.cpp:79-82`). A raider that walked away is booked dead for good. The death needs the `EnemyDestroyed`
  event, not "left the list". The lab-sight rate (0.02-0.04/s from 0-1.9 seen in 46-77 s) adds to the low line.
- Did the army leave home with the raiders dead? swe324: both seen Grunts dead by f=6600, but no subtraction and no raid
  spot weighed after; held. swe326/327: it did go out (f=7710, f=7050). swe327/328 at 5:00: stayed home with 9-10 fighters
  against 2-4 due, because the **home value** (165-5204) stayed above the raid gain (130-228). The due count is no
  longer what keeps it home.

**(2) Opener lab shift: acts, opener unchanged.** In every game `arr - lab` = 92-93 s for each plan (t=24:
`lab@86 raid -561 arr 179` vs `lab@56 raid -0 arr 149`). The same 4 decisions every game: armmex 9 s, armmex 23 s,
armsolar 34 s, **armvp 55-56 s** (2 extractors, 1 energy before the lab; winners 3 and 3, lab at 64 s).

## vs_winners (`runs/vs_winners_324-328.txt`)
```
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  5:00 mex           ours 6        winners 12.0     gap 1.20
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  4:00 m_inc         ours 13.5     winners 19.1     gap 1.10
  5:00 m_inc         ours 15.8     winners 24.8     gap 1.05
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
  energy_before_lab  ours 1        winners 3.0      gap 1.00
```
Also: builders 3 vs 6 at 4:00, 5 vs 7 at 5:00; metal bank 288 vs 116 at 4:00. At 3:00 we are above the winners on
income (14.5 vs 12.6) and lose it by 4:00 (13.5 vs 19.1): the 3:00-4:00 raids. Army at or near the winners' median.

## The three most important things seen
1. **Extractors lost to single raiders, ~18 in 5 games (2, 3, 4, 5, 4)**, the answer forming on the extractor: swe325 op
   f=6630 / deaths f=6731, f=6947 (one Grunt, 4-6 Flashes chasing); swe328 three in f=6108-6417; swe324 f=5486, f=6209.
   This is what turns a 3:00 lead (swe328 7 vs 4 extractors, swe325 6 vs 4) into a 4:00-6:00 deficit.
2. **The enemy army is not remembered, and the forecast now inherits the same blindness.** `enemyArmyKnown` 43 vs 979
   (swe328 5:00), 43 vs 669 (swe327 5:00); the raid forecast 4.5-10x low once their lab is seen, because hidden units count
   as dead. A player keeps "seen minus seen killed" plus "their lab keeps producing". Fix in the bridge: expose hidden
   enemies (or the destroyed event) to the script.
3. **The army does not convert a lead.** swe328 801 vs 387 at 4:00, `none=8 ops=0`, no raid spot weighed until f=9060;
   swe324 6 Flashes held after f=6900; swe327/328 stay home against 2-4 due on the home value. Meanwhile BARb added 1000+
   metal of buildings (swe324) or 600 of army (swe328). Plus: too few builders (3 at 4:00) and the bank at 288-496.

Also: swing.py's **army stat has no floor** (swe326 stopped at +39% army+buildings, +2.3 M/s); hp on surviving buildings is
still priced as loss (dmgm_in 210 vs lost 131 in swe324, 660 vs 407 in swe327); five advanced solars at once caused an
energy then metal stall in swe327 4:00-6:00; their commander 2000 out killed 5 Flashes valued at `defence 6.5` (swe326).
