# Summary: swe268-272 - the commander extractor schedule with the plants' future constructors (core 44197924)

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1296,3776) in every game.
- Script f2169a0/0ac2d1f, unchanged.
- The change: the schedule from [swe263-265](swe263-265-summary.md) now also counts the constructors each plant can go
  on making: one per build period of its fastest constructor, after the unit it is on, over the horizon.
- Notes: [swe268](swe268.md), [swe269](swe269.md), [swe270](swe270.md), [swe271](swe271.md), [swe272](swe272.md).
  Against the winners: `runs/vs_winners_268-272.txt`.

## Stops
| game | stop | stat | other |
|---|---|---|---|
| swe268 | 3:00 | damage share 0.10 vs 0.90 | army 271 vs 386; 2 extractors lost to a corgator |
| swe269 | 4:00 | damage share 0.29 vs 0.71 | **metal 13.5 vs 20.4, extractors 5 vs 8**; army 660 vs 344 |
| swe270 | 3:00 | army 265 vs 360 | metal 13.5 vs 11.2; damage share 1.0 / 0 |
| swe271 | 4:00 | damage share 0.43 vs 0.57 | army **770 vs 430**, extractors 7 vs 7 |
| swe272 | 3:00 | army 141 vs 258 | metal stall at 3:00; 2 extractors lost to coraks |

Three games stopped at 3:00 and two at 4:00. For comparison: swe263-265 stopped 3 of 3 at 3:00, and swe257-261 stopped
4 of 5 at 4:00.

Ranked by cost, the stops come from two causes:
- **A late army.** It stood at 31 at 2:00 in all five games, against BARb's 43-146 (swe268, 270, 272).
- **An army ahead that stays home** while far extractors die (swe269, 271).

## The change
| | 268 | 269 | 270 | 271 | 272 | swe263-265 | swe257-261 |
|---|---|---|---|---|---|---|---|
| largest commander window (s) | ~100 | 84 | 138 | 171 | - | 900-1240 | - |
| solars between the lab and the 3rd extractor | 3 | 3 | 3 | 3 | 3 | 1 / 3 / 3 | 3-4 |
| 3rd extractor | 131 s | 132 s | 147 s | 131 s | 133 s | 117-145 s | 127-151 s |
| metal 2:00 (extractors) | 6.6 (2) | 6.6 (2) | 6.6 (2) | 6.6 (2) | 6.6 (2) | 6.6-8.9 (2-3) | 6.6 (2) |
| metal 3:00 (extractors) | 11.2 (4) | 13.5 (5) | 13.5 (5) | 13.5 (5) | 13.5 (4) | 11.2-13.5 | 11.2-18.1 |
| metal 4:00 (extractors) | - | 13.5 (5) | - | 16.9 (7) | - | - | 13.5-20.4 |
| commander from base, max by 3:00 | 648 | **1248** | **1492** | **1319** | **1357** | 518-1603 | 525-869 |
| lowest energy bank after the lab | 130 | 2 (82 s) | 100 | 2 (79 s) | 0 (83 s) | 1-51 | 1-11 |

Winners (57d1df6a, 18a2046b, ea25036b): 3rd extractor at 31-52 s; metal 8.0 at 2:00, 12.6 at 3:00 and 19.1 at 4:00;
commander within ~450.

**Mechanism.** The windows are bounded now (70-171 s, where they were 900-1240), but the order did not change.
- Near spots go to the Construction Vehicle due next, so the commander's window there is small. Example, swe270
  f=3001: `(624,4160) busy 19 tOther 34 window 14`.
- The commander's best extractor is therefore still a far one:
  - spot 67 at 1843 (swe270);
  - spot 28 at 1233-1237 (swe269, 272);
  - spot 36 at 957 (swe271).
- Otherwise the commander turns to energy: `ANV-BOOST armcom switches to energy`, `ANV-SWITCH armcom 13->4 left 1852`.
- Result: 3 commander solars, then a walk 1250-1500 out in 4 games of 5.

Energy:
- The dry spells are short and come at the lab's start (79-83 s), before the walk.
- From ~138 s the energy bank stands full (1100-1450) in every game, while metal sits at 0-290.

## vs_winners (268-272), top gaps
| measure | ours | winners | gap (spreads) |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| extractors / energy before the lab | 2 / 1 | 3 / 3 | 1.00 |
| 3:00 / 4:00 builders | 3 / 3 | 5 / 6 | 1.00 |
| 2:00 extractors | 2 | 3 | 1.00 |

- The top gaps are unchanged from swe257-261.
- 2:00 e_inc is no longer a top gap: 120 against 164 (it was 80 in swe263-265).
- We are above the winners at 3:00 on metal (13.5 vs 12.6) and at 4:00 on army (715 vs 602).

## Verdict
**Not an improvement in the commander's play.**
- The bounded windows fix the numbers but not the decision. The commander still builds 3 solars, then walks 1250-1500
  out in 4 games of 5; the winners' commander stays within ~450.
- Results are level with swe257-261 at best: 2:00 is identical and 3:00 a little better. Three of the five games stopped
  at 3:00.
- The commander is not what decides these games. Three other things do:
  - the army before 2:00 (31 against 43-146);
  - an army ahead that does not attack (swe269, 271);
  - far extractors with no cover. (2032,3360) and (2144,4400) were lost in swe268, 269 and 272.

## Top issues (by cost)
1. **No fighter before ~130 s**, while BARb has 43-146 army at 2:00. This caused 3 of the 5 stops.
   - The lab order is the same in every game: a Construction Vehicle, a scout Rover, a Construction Vehicle, then
     fighters, and only once raiders are seen.
   - `[ANV-OPEN]` predicts the earliest corak raid at 0 s, but that prediction does not enter the fighter value.
2. **An army ahead stays home.**
   - swe271 at 4:00: 770 vs 430. `[ANV-CMD] stay home: raid spot ... gain -91 (strength 1.6 vs defence 9.8)`, while
     BARb's harness line shows `def` 0. Where does the 9.8 come from (stale sight of raiders?).
   - swe269: 660 vs 344, `attack=0`.
3. **Far extractors at 845-1052 lost to lone coraks and corgators** (swe268, 269, 272), with the army at
   (1300-1500,3490).
   - Keeping an extractor is worth its income, but neither the army's trade nor the builder pick counts a picket or an
     LLT there.
4. **The commander's extractor value.**
   - Today it is judged against the constructors' turn alone: the window = tOther - busy, which still rewards spots far
     from every constructor.
   - It should be judged against the commander's own alternative, a solar or a builder assist at base, with the walk
     time and its exposure at the spot charged.
   - swe273-277 adds the walk back to busy.
5. **Energy before the lab is 1 solar against the winners' 3, and from 138 s energy is full while builders are 3 against
   5-6.** The 4th commander solar (147-150 s, in swe269, 271 and 272) comes when energy is already in excess.
