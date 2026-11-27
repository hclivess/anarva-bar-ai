# Spectator summary: swe171-175 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Change under test (commit 083cd6d, #124): Command's stay-home value is the group's marginal,
`home = DefenceGainGroup(stay + picked) - DefenceGainGroup(stay)` (brain.as 6221-6227 at 083cd6d), instead of the sum of
`EcoPos::DefenceGain` per picked unit as sole defender; Production's fighter `defence` term is
`DefenceGainGroup(have, d) - DefenceGainGroup(have)` (brain.as 3074-3080). All five games ran on 083cd6d (14:40-14:44; ac05afb
was committed at 14:47).
Per-game notes: [swe171](swe171.md), [swe172](swe172.md), [swe173](swe173.md), [swe174](swe174.md), [swe175](swe175.md).
No `ERR  :` line in any game. Start (1216, 3408) and the opener (extractor 13 s, solar 24 s, extractor 37 s, vehicle plant ordered
38 s, up 59 s) are identical in all five and to swe161-170. BARb vehicle plant in 171/172/174, bot lab in 173/175.

| game | stop | stat (ours vs BARb) | mex 2:00 | mex 3:00 | m_inc 3:00 | army 2:00 | army 3:00 | e bank 2:00 | ops created | stay home (home 0) |
|---|---|---|---|---|---|---|---|---|---|---|
| swe171 | 3:00 | army 220 vs 386 | 2 / 2 | 3 / 4 | 8.9 / 11.2 | 31 / 146 | 220 / 386 | 25 | 0 | 60 (8) |
| swe172 | 3:00 | metal income 8.9 vs 13.5 | 2 / 3 | 4 / 5 | 8.9 / 13.5 | 31 / 120 | **361 / 240** | **1** | 0 | 194 (**134**) |
| swe173 | **4:00** | energy short 1 vs 0 | 3 / 3 | 5 / 5 | 12.3 / 13.5 | 31 / 43 | 251 / 215 | 84 | 5 (4:00: **471 / 301**) | 255 (25) |
| swe174 | 3:00 | metal income 8.9 vs 13.5 | 2 / 3 | 3 / 5 | 8.9 / 13.5 | 31 / 120 | 141 / 240 | 10 | 0 | 50 (0) |
| swe175 | 3:00 | metal income 8.9 vs 11.2 | 2 / 3 | 3 / 5 | 8.9 / 11.2 | 141 / 129 | **251 / 172** | **0** | 1 | 61 (0) |

swe171 stopped with the same line, to the metal, as swe170 (`army 220 vs 386`). 4 of 5 games ended at 3:00, before more than 2-4
fighters existed: the case the change targets (a large army held home, swe166 at 6:00 with 24 fighters) never arose.

## Did the change act? Yes, as coded; it is not what keeps the army home
- **Production:** in every game only the first Flash carries a `defence` term (`swe171 f=4101 defence 11697`, `swe172 f=3873
  defence 5464`, `swe173 f=3857 defence 5780`, `swe174 f=3997 defence 41722`); every later Flash has none and its value falls
  (swe172: 29.25 -> 20.36 -> 8.83 per metal). Before: `swe167 f=5585 defence 556`, `swe168 f=5225 defence 109` on later Flashes.
- **Command:** `home` is now 0-1483 with 2-6 fighters (swe166 pre-change: 11731 at 24, 91363 at 14). It falls as the stay group
  grows, as intended (`DefenceGainOf` odds reach 1 at the raid's strength, brain.as 460).
- **But the army still never raids from home.** 0 raid ops from the stay-home branch in five games; **134 of 194 stay lines in swe172
  read `home 0`**, e.g. `stay home: raid spot (7616,2016) worth 158 <= home 0 (1.0 raiders due, 3 fighters)` with army 361 vs 240.
  The test is `FightGain(cv, S, dfc, metal) <= home` (brain.as 6228); with home 0 the raid's own FightGain is <= 0. For a spot on
  their side `dfc >= unseenArmy = max(lastEnemySeen, OurPower()) - KnownEnemyThreat()` (brain.as 6047, applied 6085): every spot
  is assumed to hold an army as large as all of ours minus what we see. A squad facing its own size at an extractor worth ~150
  reads FightGain = 150 - metal x (D/st)^2 < 0 for any metal above ~200. So the summed home value is gone and the same idle army
  is now produced by the unseen-army defence.
- The log line hides this: it prints `worth` (cv) and `home`, not the FightGain it compares (brain.as 6229).

## Top problems, ranked
1. **Opener economy: extractors and energy** (3 of 5 stops on metal income, 1 on energy). Extractors 3-5 at 3:00 vs BARb 4-5 and
   winners 6 (q1 4); 1 solar before the lab (winners 3); e_inc 50 at 1:00 vs 78 (gap 1.65); bank alternates 0 metal / 0 energy
   (`swe172 t=2m energy=STALL 118.2/s short`, `swe171 t=3m metal=STALL 23.7/s short`). Identical in all five: the opener's plan
   (`t=38s commander -> armvp (lab: affordable now; ... 50 E/s covers its production (5.0 M/s, 72 E/s)`) never compares a plan with
   2-3 plants before the lab, and "covers" is false at 50 vs 72. Lab order Rover / Construction Vehicle x2 / Flash puts the first
   Flash at 129-137 s (swe171-174; winners' first armed ~96 s).
2. **Raids on their side can never pay** (brain.as 6047/6085, `unseenArmy`): see above; with the old home value it was masked.
   An army leading 361 vs 240 (swe172) and 471 vs 301 (swe173) stayed home; check_game `army idle while stronger` in 172, 173, 175.
   The unseen part should be bounded by what their lab could have built (plant run time x its rate, income) minus what we have seen
   or killed, and spread over the places it can be, not placed whole at every spot.
3. **Home defence by trickle**: swe173 one Grunt killed 3 extractors, the last at our start (`t=239s armmex (1216,3408) fromBase=0
   nearestEnemy=corak@45`), against `op enemy 20071 ... units 1` -> `reinforce +1` -> `reinforce +1` -> `target gone ... killed 43`,
   with 5 Flashes on the map. swe175 the same (`op enemy 22689 ... units 1`, `reinforce +1`). Plus a Flash idle in range:
   `[ANV-IDLE] | armflash>corak still - x12` (swe173 f=6810-7140, `idleInRange=1 fired=0`) while the Grunt killed the start extractor.
   (ac05afb, after this batch, makes pickets join home fights; the reinforcement one unit at a time is separate.)
4. **No memory of armed units seen**: swe175 `enemyArmyKnown=0` at every minute although the Rover was outranged by a Grunt at 1:39
   and a Grunt killed our extractor at 184 s; swe173 `enemyArmyKnown=0` at 3:00 after `recall raid ... meeting the corak` at f=5580;
   swe174 the Rover's view of their base left `knownM=120` and `0 theirs seen`. This feeds `KnownEnemyThreat`, hence `unseenArmy`.
5. **Scouting**: the Rover died at their base edge at 133-137 s (171, 174) to an Incisor; swe174 rebuilt a second Rover
   (`f=5169 armfav as scout`) before its second Flash.
6. Smaller: the first Flash's `defence` term varies 8x between identical openers (5464-11697 vs 41722 in swe174), from the raid
   model's inputs, not from the marginal; the log line at brain.as 6229 (above).

## Sight gaps (all five)
- **Units seen are forgotten**: `enemyArmyKnown` holds only what is in sight now (swe173, swe175 above). A player remembers them: ours.
- **Their extractors and income**: `0-2 theirs seen` vs BARb's 4-7; their income (11.2-18.1 vs ours 8.9-15.8) is in a player's score
  screen - inferable, no input.
- **Their tower** (defM 90 by 2:00-3:00 in 4 games): never logged, though the Rover reached their base in 171/173/174.
- **Their unseen army**: a player bounds it by their lab's run time; we assume it equals ours (`unseenArmy`).

## vs the 1v1 winners (`runs/vs_winners_171-175.txt`)
Largest gaps (|ours - winners| / spread): `4:00 m_bank 581 vs 116 (1.85; swe173 only)`, **`1:00 e_inc 50 vs 78 (1.65)`**,
`4:00 e_inc 100 vs 221 (1.34)`, `2:00 m_inc 6.6 vs 8.0 (1.17)`, `1:00 m_inc 6.6 vs 7.7 (1.00)`, `mex_before_lab 2 vs 3 (1.00)`,
`energy_before_lab 1 vs 3 (1.00)`, `4:00 mex 5 vs 9 (1.00)`. Army is inside the winners' range at 2:00-3:00 (31 vs 26/86/150;
251 vs 234/364/430). The top gap is the same as swe161-170: energy at 1:00 and the plants before the lab.
