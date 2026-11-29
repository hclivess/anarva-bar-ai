# Summary: swe263-265 - commander extractor windows from a constructor schedule (core 25ce955e + follow-up)

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1296,3776) in every game.
- Script f2169a0/0ac2d1f, unchanged from swe257-261.
- The batch was stopped after swe265 on the far-walk finding below. swe266 was cut off and 267 did not run.
- Notes: [swe263](swe263.md), [swe264](swe264.md), [swe265](swe265.md). Against the winners:
  `runs/vs_winners_263-265.txt`.

## Stops
| game | stop | stat | other |
|---|---|---|---|
| swe263 | 3:00 | army 155 vs 386 | metal **13.5 vs 11.2**, extractors 5 vs 4 |
| swe264 | 3:00 | army+buildings 2041 vs 2376 | buildings 820 vs 1130; extractor lost to a corfav |
| swe265 | 3:00 | metal income 11.2 vs 13.5 | army 330 vs 172; extractor (2480,2880) lost to a corak |

All three stopped at 3:00. swe257-261 stopped at 4:00 in four games of five.

## The change
| | swe263 | swe264 | swe265 | swe257-261 |
|---|---|---|---|---|
| solars between the lab and the 3rd extractor | **1** | 3 | 3 | 3-4 |
| 3rd extractor | **117 s** | 145 s | 136 s | 127-151 s |
| metal 2:00 (extractors) | **8.9 (3)** | 6.6 (2) | 6.6 (2) | 6.6 (2) in all |
| metal 3:00 (extractors) | 13.5 (5) | 11.2 (4) | 11.2 (4) | 11.2-18.1 (4-7) |
| commander from base, max by 3:00 | **1603** | 753 | 518 | 525-869 |
| energy dry after the lab | 118-140 s (bank 1-6) | 98 s, 133 s (36, 51) | 98 s (45) | 81-85 s (1-11) |

Winners (57d1df6a, 18a2046b, ea25036b): 3rd extractor 31-52 s; metal 8.0 at 2:00 and 12.6 at 3:00; commander within
~450.

**Mechanism.** The schedule queues every open spot on the map, the enemy side included. The constructors' greedy picks
take the near spots first, so:
- near spots read windows of 0-40 s (the commander's extractor there is worth ~0, so it builds solars);
- far spots read 900-1240 s (the commander's extractor there is worth the most, so it walks out).

Examples:
- `[ANV-COMMEX] f=5401 (2480,2880) window 932`, `(720,2416) window 1137`, `(624,4160) window 0` (swe264);
- swe263 f=3901 `(3008,1952) window 1162`.

This is the opposite of the winners' division of labour: their commander builds near base and their constructors take
the far spots (replays.db cbuild: commander builds at 104-465).

Two more faults:
- The schedule counts only constructors standing or in production, not the ones the lab keeps making. A far spot's turn
  therefore comes at ~1000 s.
- The turn order flips between evaluations. In swe265 f=5100 a near spot read `window 944` and a far one `window 0`.

The commander then sets out and turns back to a solar on the way (swe265: `armcom 13->4 left 1265 / 1175 / 1239`).

## vs_winners (263-265), top gaps
| measure | ours | winners | gap (spreads) |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 e_inc | 80 | 164 | 1.31 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| extractors / energy before the lab | 2 / 1 | 3 / 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |

## Verdict
**Not an improvement; reworked (core 44197924).**
- The schedule does move the commander off solars once (swe263: 3rd extractor at 117 s, 8.9 metal at 2:00, the best
  2:00 of any recent batch).
- It does so by sending the commander to the far spots: 1603 out at 3:00. In the other two games it read the near spots
  as worth nothing and went back to 3 solars.
- All three games stopped at 3:00.

## Top issues (by cost)
1. **The commander extractor window treats the whole map as the constructors' queue.**
   - Fix in progress: count the plants' future constructors (44197924).
   - Also needed: open spots limited to the ones our production reaches in the horizon, and exposure charged at the spot.
2. **No army before ~140 s while BARb has 129-146 at 2:00** (all 3 games).
   - The fighter value stays 0 until an enemy is seen, though `[ANV-OPEN] earliest raid: corak from corlab at 108 s` is
     known at 0 s.
3. **The army does not trade when ahead.** swe265: 330 vs 172, ratio 2.6, damage share 0.08.
4. **Energy before the lab: 1 solar vs the winners' 3** (1:00 e_inc 50 vs 78, the largest gap, unchanged for 3 batches).
5. **No radar or LLT by 3:00** (winners 1.0 / 1.7). The extractor at (2480,2880) is lost to a lone corak in a game
   after game.
