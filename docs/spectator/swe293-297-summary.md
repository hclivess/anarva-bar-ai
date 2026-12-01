# Spectator summary: swe293-297 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

The code: the square-law pickets from swe288-292 (`PicketHolds`, `PicketCost`), plus the ledger term's modelled raid
`eL = max(Opening::raidStrength, Production::RaidExists(t), seenE[k])`. The model is the raiders BARb's lab has made by the
clock, not one Grunt. Notes: [swe293](swe293.md), [swe294](swe294.md), [swe295](swe295.md), [swe296](swe296.md),
[swe297](swe297.md).

No script error and no crash in any game; the only stacktrace is the load-time `Stacktrace (load)` at f=-1.

## Results
| game | stop | stat at the stop | m_inc ours/BARb | army ours/BARb | extractors ours/BARb | BARb opening |
|---|---|---|---|---|---|---|
| swe293 | 3:00 | damage 0.10 (46 / 406) | 13.5 / 8.9 | 330 / 258 | 5 / 4 | bot lab, Grunts |
| swe294 | 5:00 | damage 0.32 (2390 / 5043) | 15.8 / 18.1 | 942 / 820 | 6 / 7 | bot lab, Grunts |
| swe295 | 3:00 | army 220 / 386 | 15.8 / 8.9 | 220 / 386 | 6 / 3 | vehicle plant |
| swe296 | 4:00 | damage 0.13 (62 / 402) | 22.0 / 15.8 | 581 / 746 | 7 / 6 | vehicle plant |
| swe297 | 5:00 | metal income 20.4 / 22.7 | 20.4 / 22.7 | 1131 / 600 | 8 / 9 | vehicle plant |

Against the earlier batches (same map, same factions):
| batch | stops | extractors at the stop (ours) | incomes at the stop (ours/BARb) | armies at the stop |
|---|---|---|---|---|
| swe283-287 | 4:00, 6:00, 3:00, 3:00, 3:00 | 5, 11, 5, 4, 6 (BARb 5, 9, 5, 5, 5) | - | - |
| swe288-292 | 3:00, 3:00, 3:00, 3:00, 5:00 (damage 0.09, damage 0.27, army, kill share, income) | 5, 6, 5, 6, 5 (BARb 5, 4, 5, 4, 7) | 13.5/13.5, 15.8/11.2, 13.5/13.5, 15.8/11.2, 13.5/18.1 | 220/172, 220/172, 186/386, 220/215, 990/430 |
| **swe293-297** | 3:00, 5:00, 3:00, 4:00, 5:00 | 5, 6, 6, 7, 8 (BARb 4, 7, 3, 6, 9) | 13.5/8.9, 15.8/18.1, 15.8/8.9, 22.0/15.8, 20.4/22.7 | 330/258, 942/820, 220/386, 581/746, 1131/600 |

Mean stop time: 3:36 (swe293-297), 3:24 (swe288-292), 3:48 (swe283-287). Our income at the stop led in 3 games of 5, and
the army in 3. Two of the stops are on tiny totals: swe293 (406 damage) and swe296 (402 damage, no kill on either side).
Every game is still a loss by the swing rule.

`vs_winners.py` over the batch (`runs/vs_winners_293-297.txt`). The largest gaps:
- energy income at 1:00: 50 vs 78 (gap 1.65);
- **extractors at 4:00: 4 vs 9 (1.25)**;
- metal income at 2:00: 6.6 vs 8.0 (1.17);
- energy income at 5:00: 135 vs 256 (1.09);
- extractors and energy before the lab: 2 vs 3 and 1 vs 3;
- extractors at 5:00: 7 vs 12.

## Did the change act?
- **(a, b) Yes, as designed.** No picket was posted on the ledger term in any game: 0, 7, 0, 4 and 0 posts. Every post
  came after measured losses (`losses there 45/316/179...`, all `win 1.00`). Post churn fell from ~38/min (swe292) to
  0-5/min.
- **But it did not save the far extractors.** They died at:
  - (2480,2880): 178 s (swe293), 195 s (swe294) and 169 s (swe297);
  - (1376,5344): 186 s (swe294) and 192 s (swe295).

  With nothing posted, the free Flashes were somewhere else:
  - on a far raid 5000 out (swe293);
  - at the hold point, 1900 from the site (swe295);
  - singly, 1-3 per squad (swe294, swe297).
- **The army answers each raid as a group, 2-4 s late.** The op starts when the raider is seen at the site:
  - swe294: ops at 183 s, 194 s and 221 s, each 2-4 s before or after a loss; one Grunt killed three extractors;
  - swe295: the op started 4 s before the loss;
  - swe297: engaged at 170 s, the extractor died at 169 s.
  - Chases of fast units end "target gone" with 0 killed: four ops on one Rascal in swe296, `enemy speed 107.7`.

## Main finding for the next change
`RaidExists` (BARb's lab output by the clock) feeds **only the pickets**. Every other decision still reads last-seen
units:
- **The ops' defence and `enemyArmyKnown`.** swe294's deep op at 244 s read `defence 1.1` on known 43, while BARb had
  armyM 594: it lost 550 for 183 (`f=8400 pull back ... <= defence 13.0`).
- **The lab's E.** swe295 built a constructor at 154 s reading `E 0/512` against an actual 386.
- **The stay-home check.** It reads `1.0 raiders due` in every line of every game: 44 lines in swe297, 35 in swe293. In
  swe293 it let two Flashes reinforce a raid 5000 out at 163 s; the site died at 178 s. The home value it compares
  against jumps 94-2399 from one second to the next.
- **The ratio-led attack decision.** In swe297 there was no op for 85 s (188-273 s) at ratio 3.9 on known 240 against an
  actual 480, with `attack=0 raid=0 none=9`. That army never converted its 1.9x lead, while the extractors stalled at
  4 from 164 s to 241 s.

The next change: one enemy-army estimate, `max(seen, RaidExists by the clock and their income)`, used by:
- the ops' defence;
- `enemyArmyKnown`;
- the lab;
- the stay-home "raiders due".

Separately, the 4:00 extractor gap (4 vs 9) is the winners' top gap. In swe297 no extractor was started for 77 s while
the lab took the metal.
