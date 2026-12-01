# Batch swe426-430: summary - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Changes under test: labs commanded directly (each lab gets its next unit as its own build command, `[ANV-LAB]`); resurrected
units commanded by the script. All five games ran clean (no `ERR  :`, no crash, no lab death), and all were stopped by
swing.py on **damage share**.

## Results
| game | BARb opening | stop | income ours/BARb | army ours/BARb | army+bldg | lab orders (con/Blitz/Rover) | verdict |
|---|---|---|---|---|---|---|---|
| [swe426](swe426.md) | bot lab + towers (defM 1185) | 8:00, dmg 0.36 | 36.1 / 27.2 | 1571 / 626 | +32% | 47 (15/27/5) | half real: 10 Blitzes lost hopping raid spots under LLTs 7:08-7:43; Grunts in our side meanwhile |
| [swe427](swe427.md) | bot lab | 5:00, dmg 0.22 | 24.9 / 19.2 | 550 / 833 | +23% | 16 (7/7/2) | **real on army**: 4 of 6 orders at 3:26-4:42 constructors while their army doubled |
| [swe428](swe428.md) | vehicle plant | 6:00, dmg 0.33 | 31.8 / 24.9 | 1162 / 1066 | -3% | 24 (4/11/9) | half real: bank 1749/1750, one plant; Rovers as fighters (trade 0.73) |
| [swe429](swe429.md) | vehicle plant | 5:00, dmg 0.18 | 24.9 / 18.1 | 1021 / 626 | +20% | 15 (5/9/1) | false on stocks, real on raids: 9 Blitzes chased one Rascal 55 s off the map edge, killed 0 |
| [swe430](swe430.md) | vehicle plant | 6:00, dmg 0.34 | 22.7 / 20.4 | 1100 / 820 | +10% | 19 (8/10/1) | half real: extractors 6-9 (winners 15); 10 Blitzes 88 s on one raid spot, killed 0 |

We out-earned BARb at the stop in all five and led on army in four. No game was lost to a battle: every swing came from
raids on extractors, solars and radars (dmgm in 352-1935 vs out 100-1110) and from ops that spent their time without a kill.
`attack=0` all game in all five.

## Did the lab change act?
**Yes.** 121 `[ANV-LAB]` orders in five games, one at a time:
- gaps between orders 3-33 s, matching the build times; **no gap over 40 s** in any game (the swe416 plant that stood 7:03-10:00
  did not recur);
- `cmds 1 ordered 2-31 s ago` on every minute line; `cmds 0 ... (not yet in its queue)` only in the frame or 1-2 s after an
  order (in flight, swe426 0:56 and 7:22, swe429 5:00, swe430 twice);
- **`cmds 2` never appears**, no unit was ordered twice; `factory idle` ok in all five;
- one display bug: swe427 f=1696 (0:56) printed `cmds 0 ordered -47877236 s ago` for a lab not yet ordered (should read
  `never`).

What the change does not do: it executes the production choice faithfully, so the choice's own faults now show plainly -
constructor runs while their army grows (swe427 4 of 6, swe430 4 in a row at 4:56-5:50, swe426 15 of 47), Rovers as fighters
(swe428 9 of 24), and one lab only while the bank fills (swe428 1749/1750; the second lab came only in swe426 at 8:07).

**Resurrected units: untested** - `rez=0/0` in all five, no wreck was raised.

## Top 3 problems
1. **Ops spend their time without a measure of progress.**
   - swe430: `op raid spot at (7568,1536) ... units 9` - 10 Blitzes 88 s at their base, `killed 0`, while their army
     rebuilt 480 -> 820.
   - swe429: `op enemy 8979` (one Rascal), engage with 7, `ended after 55 s at (-46,5904) ... metal sent 990, killed 0`; two
     extractors and a solar died to that Rascal meanwhile.
   - swe428: 2 units after Rascal 29654 for 92 s, killed 0.
   - swe427: 1 Blitz after Grunt 1355 for 23 s, killed 0; both half-built extractors died.
   - An op is judged once on opening (value, strength vs defence), never on what it achieves while it runs; a fast raider
     is chased with units that cannot catch it.
2. **Raid targets ignore the towers and the army near them** (swe426): raid spots at (4672,2560), (3872,880), (3904,224)
   valued `defence 3.2 loss~13-18` under corllt with BARb defM 1095; three spots in 20 s, each `target gone`, **10 Blitzes,
   1 constructor and a radar lost 7:08-7:43**. In swe428 the opposite: `pull back ... 13.5 <= 15.5` twice in 3 s against
   their whole army, then hold.
3. **Raiders reach the base and nearest extractors before any response.** Extractors lost before the stop: 4, 3, 2, 3, 4.
   Base buildings lost: swe429 base solar and base radar 175-200 from the base centre (5:05); swe430 base solar (4:15) and an
   extractor 376 from the base. The same extractor died twice (swe430 (2464,3808) 4:31 and 6:14). Responses are now
   group-sized (4-9 units in swe428-430, up from 1-2 in swe421-425) but start after the loss.

Also seen:
- **Constructor overbuild / underbuild both**: swe426 14 at 7:00 (winners 9.3); swe428 4-5 (winners 6.7-7.8); runs of
  constructors after the army has fallen behind.
- **Off-map positions**: op points (-598,3679) swe427, (-37,1107) swe428, (12504638,-1635530) and (-46,5904) swe429.
- **Radars**: 2 of 2 died in swe429, 3 of 4 cover radars in swe426 (the (3936,1824) cell again, 4th batch running).
- **Opener** (vs_winners below): 2 extractors and 1 energy before the lab (winners 3 and 3), e_inc 50 at 1:00 (winners 78).
- Converters placed and cancelled at 0 % (swe430 x2); an advanced solar cancelled at 0 % (swe426).

## Sight gaps (batch)
- **Their income is read as our own income.** `their income ~X` equals our m_inc exactly in every game: swe426 3:00-4:00
  (13.5, 18.1), swe427 3:00-5:00 (15.8, 18.1, 24.9), swe428 4:00-6:00 (20.4, 24.9, 31.8), swe429 3:00 (15.8), swe430 3:00 and
  6:00 (15.8, 22.7). Truth was 0.6-0.9x of that. A player infers their income from the spots seen taken and the clock (b).
- **The spot-set switch (8 -> 35-41 spots) resets the estimate**: swe426 6:00 `income ~0.0 ... less static 0`, swe428 3:00
  `income ~2.6, static 273` (b).
- **Their army H**: closer than swe421-425 at some minutes (swe426 6:00 736/790, swe430 6:00 849/820), but still 2-4x over
  at 3-5 (swe426) and 0.55x under once their army grows (swe427 458/833). Kills are not subtracted quickly (swe430 5:00:
  H 845 after we killed 266, truth 480) (b).
- **Their towers in raid value**: corllt seen at the raid spots (`nearestEnemy=corllt@76-364` on our deaths), not counted
  in the raid's `defence` (a: in sight).
- **Fast raiders' positions**: a Rascal out of sight is tracked to a garbage point (swe429), and the op follows it (a: last
  seen / radar dot).

## vs_winners (runs/vs_winners_426-430.txt)
```
largest gaps (|ours - winners| / winners spread):
  1:00 e_inc         ours 50       winners 78.0     gap 1.65
  2:00 m_bank        ours 10       winners 245.0    gap 1.23
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
  energy_before_lab  ours 1        winners 3.0      gap 1.00
  3:00 builders      ours 3        winners 5.0      gap 1.00
  2:00 mex           ours 2        winners 3.0      gap 1.00
```
The top gaps are all in the opener: one energy building before the lab (winners 3) gives 50 e_inc at 1:00 (winners 78);
the lab at 55 s (winners 64) leaves the bank empty at 2:00 (10 vs 245) and 2 extractors (winners 3). From 3:00 we match or
lead the winners on income (15.8 vs 12.6) and army (330 vs 364 median, 770 vs 826 at 5:00).
