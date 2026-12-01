# Spectator summary: swe319-323 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: swe314-318's, plus (1) swing.py judges damage share in metal with an exchange floor (a tenth of the smaller side's
army+buildings+constructors), (2) the converter surplus uses energy actually spent, (3) raid sighting counts every armed
unit ever seen and re-bases when more were seen than forecast. No script error in any game.

| game | BARb opened | stop | stat at the stop | income ours/BARb | army ours/BARb | note |
|---|---|---|---|---|---|---|
| [swe319](swe319.md) | vehicle plant | 6:00 | damage share 0.33/0.67 | 24.9 / 24.9 | 1241 / 900 | real; 5 extractors lost to 2 Incisors |
| [swe320](swe320.md) | vehicle plant | 4:00 | army+buildings 2720/3515 | 15.8 / 15.8 | 660 / 360 | real by its rule; 445 metal unspent |
| [swe321](swe321.md) | vehicle plant | 3:00 | army 330/386 | **18.1 / 11.2** | 330 / 386 | while ahead; the army stat has no floor |
| [swe322](swe322.md) | bot lab | 5:00 | metal income 14.6/24.9 | 14.6 / 24.9 | 990 / 215 | real; 5 extractors lost to 3 Grunts |
| [swe323](swe323.md) | vehicle plant | 5:00 | damage share 0.29/0.71 | **23.2 / 15.8** | 1021 / 600 | doubtful; 44% of it is hp on our surviving lab |

## Verdicts
**(1) Swing in metal with a floor: works, games run longer, two gaps remain.** Stops at 6:00, 4:00, 3:00, 5:00, 5:00
(swe314-318: mostly 3:00). The floor removed scout-only exchanges every time (swe320 2:00-3:00, swe322 2:00-3:00, swe321)
and one extractor at 4:00 in swe319; the old hp rule would have stopped swe319 at 5:00, swe320 and swe322 at 3:00.
Remaining: the **army stat has no floor** (swe321: -56 metal of army while +6.9 M/s and +3 extractors; also swe318), and
**hp on surviving buildings is priced as lost metal** (swe323: `armvp<-corgator=780`, ~179 of 403 metal taken, the plant
repaired, kill share 0.53 ours).

**(2) Converter surplus: reads the waste right; one converter built.** `[ANV-CONV]` shows `wasted 1` whenever the bank is
full (swe319 f=3838, swe320 f=3838, swe322 f=3934). In swe319-322 the commander picked `armmakr` 20-27 times at
f=3397-4366 on its walk south and never built it, and E sat at >=97% with M < 150 in 25-137 pick samples per game. In
swe323 it was picked once near base (f=3025) and **built at 115 s**, and the capped-bank-with-no-metal samples fell to
**0 of 356**. After ~4:00 every game piled metal instead (swe319 995, swe320 445, swe323 970): spending is short there.

**(3) Raid sighting: re-base fixes the low case, not the high one.**
- Incisors, re-based (swe319 f=6270, swe320 f=6840 to 3.9): 0.8-0.9x of the truth after, ~2.4x low before.
- No re-base (swe321): 0.4-0.5x.
- swe323 (lab seen late, 1.9 seen): 1.6x, 1.0x, 0.9x at 3/4/5:00.
- Grunts (swe322): **1.9x high** (9.7 due vs 5 alive, f=9060) and it kept a 4.6x army home: `RaidCount` is a straight
  line with no kill subtraction and only an upward re-base, so it cannot see BARb turning to economy.

## vs_winners (top gaps, `runs/vs_winners_319-323.txt`)
- 1:00 energy income 50 vs 78 (1.65 spreads), energy before the lab 1 vs 3;
- 4:00 metal bank 412 vs 116 (1.17): under-spending;
- 1:00-2:00 metal income 6.6 vs 7.7-8.0, extractors before the lab 2 vs 3;
- 5:00 extractors 7 vs 12; 4:00 builders 3 vs 6.
- Army is at or above the winners' median from 3:00 (5:00: 990 vs 826); the gap is economy and builders, not army.

## The three most important things seen
1. **Extractors lost to single raiders while the army was 2-4.6x theirs; the answer forms when the raider is already on
   the extractor.** swe319: op f=6330 / death f=6408, op f=7290 / death f=7310, op f=8310 / death f=8434. swe322: Grunt
   2105 op f=7290, engage with 7, extractor dead f=7435; Grunt 10334 op f=8160, extractor dead f=8822. swe323: engage
   with 4 at f=6300, extractor dead f=6450. 14 extractors lost by the stops (5, 2, 0, 5, 2), most of the stop cost in swe319/322.
2. **Too few builders, metal banked.** 3-4 constructors at 4:00-5:00 against the winners' 6-7; banks at 445 (swe320
   4:00), 970 (swe323 5:00), 995 (swe319 6:00); swe320's pull 5.0 vs income 16.5 at 4:00 lost it on buildings while
   the army led 1.8x. BARb went 4 -> 10 extractors in 3:00-5:00 in swe322 while we lost ours.
3. **The enemy army is not remembered.** `enemyArmyKnown` drops units that leave sight: swe319 120 -> 0 at 5:00 with
   Incisor 30441 alive and still hit at 6:00; swe322 stayed 43 with Grunts 2105, 12621, 10334 all seen; swe323 26 at
   4:00 with Incisor 21543 seen at f=7577. Meanwhile the raid forecast never subtracts kills (swe322 9.7 due vs 5). A
   player keeps "seen minus killed"; neither count is that.

Also: squads of one until ~3:15 in every game (`sizes=1,1,1,1,1` at f=5400-5850).
