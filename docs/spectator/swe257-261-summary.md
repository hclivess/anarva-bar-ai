# Summary: swe257-261 - script f2169a0/0ac2d1f (written afterwards from the logs)

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1296,3776).
- Sources: `runs/swe257..261/g00/infolog.txt`, `runs/swe25N.swing.txt`, `runs/vs_winners_257-261.txt`.
- No per-game spectator notes exist for this batch.

## Stops
| game | stop | stat | metal ours/BARb | army ours/BARb |
|---|---|---|---|---|
| swe257 | 4:00 | damage share 0.44 vs 0.56 | 15.8 / 13.5 | **691 / 86** |
| swe258 | 4:00 | kill share 0.25 vs 0.67 | 20.4 / 18.1 | 691 / 240 |
| swe259 | 3:00 | army+buildings 2060 vs 2375 | 11.2 / 12.3 | 330 / 215 |
| swe260 | 4:00 | damage share 0.00 vs 1.00 | 13.5 / 13.5 | 691 / 387 |
| swe261 | 4:00 | damage share 0.33 vs 0.67 | 20.4 / 13.5 | 691 / 506 |

In four of five games we were ahead on army, and mostly on metal, at the stop. Each stop came on a share of small
damage numbers while the army stood:
- swe257 4:00: `ratio=11.2 moving=4/7 attack=0 none=7`;
- swe260 4:00: `ratio=10.9 ... attack=0 none=7`, damage 0 / 1.

## Opener (the same in all five)
- extractors 13 / 29-30 s, a solar at 40-42 s, the plant (armvp) at 62-67 s;
- then 3-4 commander solars (78-157 s) and the 3rd extractor at 127-151 s.
- The winners' (57d1df6a, 18a2046b, ea25036b) 3rd extractor comes at 31-52 s.
- The commander's furthest point from base by 4:00 was 525-902 (`[ANV-AWARE]`). It never died.
- Dry spell at 81-85 s (bank 1-11: swe257 f=2441 bank 6, swe261 f=2441 bank 1). swe259 was dry for 88-120 s (bank
  1-13, lab with 1 solar), and its solar at (872,3688) died at 81 s.

## vs_winners (257-261), top gaps
| measure | ours | winners | gap |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | 1.65 |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| extractors / energy before the lab | 2 / 1 | 3 / 3 | 1.00 |
| 3:00 / 4:00 builders | 3 / 3 | 5 / 6 | 1.00 |
| 2:00 extractors | 2 | 3 | 1.00 |

By 3:00-4:00 metal and army caught up with the winners (3:00 m_inc 13.5 vs 12.6; 4:00 army 691 vs 602). Builders (3 vs
6) and extractors at 4:00 (7 vs 9) did not.

## Verdict
The opener is stable but slow: 2 extractors at 2:00 in all five. Past 3:00 the economy and the army are level with the
winners or ahead. The games are lost on use: an army 2-11x the known enemy stays home, and extractors 1200-1900 out die
to single coraks/corgators:
- swe257 (2480,2880) at 181 s;
- swe258 (1056,5632) at 236 s;
- swe260: 3 extractors and 2 radars at 211-251 s.

## Top issues
1. Commander solars before the 3rd extractor. Taken up by swe263-265, the constructor schedule.
2. An army that leads and does not trade (`attack=0` with ratio 3-11).
3. Builders 3 vs 5-6 at 3:00-4:00.
4. Far extractors lost to lone raiders, with no LLT or radar covering them.
