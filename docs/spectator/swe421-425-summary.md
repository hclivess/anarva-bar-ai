# Batch swe421-425: summary - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Changes under test: no constructor veto; whole-map radar coverage (`RadarCover`); guard, assist and hold step aside for a queued
order; wait or interrupt. All five games ran clean (no `ERR  :`, no crash), and all were stopped by swing.py on **damage share**.

## Results
| game | BARb opening | stop | income ours/BARb | army ours/BARb | army+bldg | verdict |
|---|---|---|---|---|---|---|
| [swe421](swe421.md) | bot lab (Grunts) | 5:00, dmg 0.35 | 31.8 / 20.4 | 440 / 626 | +24% | **real on army**: 5 constructors in a row at 3:07-5:03, army flat at 440 |
| [swe422](swe422.md) | bot lab (Grunts) | 5:00, dmg 0.29 | 22.7 / 20.4 | 660 / 344 | +30% | false: ahead; damage from Grunt raids on extractors and radars |
| [swe423](swe423.md) | vehicle plant | 5:00, dmg 0.24 | 18.1 / 20.4 | 801 / 600 | +12% | half real: one bad minute (4 Rovers lost in 9 s), then an idle army |
| [swe424](swe424.md) | vehicle plant + towers | 6:00, dmg 0.46 | 29.5 / 24.9 | 990 / 120 | -5% (their towers) | false: 8x army, but bank 1696/1700 and the lab idle |
| [swe425](swe425.md) | vehicle plant | 5:00, dmg 0.25 | 24.9 / 20.4 | 550 / 966 | +17% | **real on army**: constructors every other unit |

We out-earned BARb in 4 of 5 games. The armies never fought a battle. Every game turned on raids against extractors,
constructors and radars, answered late by one or two Blitzes. `attack=0` all game in all five.

## Do the changes act?
| change | evidence | verdict |
|---|---|---|
| 1. No veto | `no constructor can carry out`: **0** in all five. `expired`: **0** in all five. Failed orders were only `command not taken`, `nothing stands there`, `no site or target` (10-14 per game) | **acts** |
| 2. RadarCover | radars by 5:00: 2, 3, 2, 3 (6:00), 3. First radar at 2:35-3:00 in every game; the winners' first is at about 3:19, median 3 by 8:00. **5 of 17 radars died** (swe421 1, swe422 2, swe425 1), all on forward or raided cells | **acts; placement and priority wrong** |
| 3. Step aside for a queued order | 17 of 17 queued radar orders got their `->` in 0-26 s (median about 10 s). The swe416 never-built radar did not recur | **acts** |
| 4. Interrupts | 5 in 5 games: swe421 1 (base radar, justified); swe423 1 (dragon's eye where losses happened, justified); swe424 1 (forward radar, free, but sends a constructor 74 s out); swe425 2 (base radar justified; **a duplicate base radar** 2 s after two had finished, wasteful) | **acts; 1 wasteful of 5** |

The swe416 vehicle plant that sat silent 7:03-10:00 did not recur: no game reached 7:00. The labs lines show `asked 0-13 s
ago` throughout. In swe424 the lab was idle with the bank full (`factory idle` 6, `idleFactories 1/1`), but that was the
production choice, not a stuck lab.

## Top 3 problems
1. **Enemy army estimate H follows our own fighter share, not their spending.** This is the lab loop.
   - H against the truth at the last minute: 254/626, 489/344, 762/600, **767/120**, 436/966.
   - When we make constructors, H falls, the lab's enemy pressure E falls, and the lab makes more constructors:
     - swe421: 5 in a row, E 704 -> 388 against S 1025;
     - swe425: 6 constructors to 5 Blitzes.
   - When we make fighters, H rises past the truth and the army stays home: swe424, 6x over, army idle while stronger 2-4.
   - **Cause:** `held to H x str/m` multiplies their lab ceiling by our own fighter share. It ignores the metal they visibly
     spent on towers (defM up to 450) and the metal we killed (swe424: 240 of ~360).
   - Wanted: their metal spent (income x time) minus what we saw go into towers and constructors, minus kills.
2. **Responses and raids launch with one unit.**
   - swe422: 1 Blitz against Grunt 24505; the radar and extractor died first.
   - swe423: 4 Rovers chased Incisors to 2300 and died in 9 s.
   - swe424: four 1-unit raids, three pulled back in 2-7 s.
   - swe425: 1 Blitz chased a Rascal for 62 s and killed 0.
   - The op takes whatever is free and lets reinforcements trickle in. The extractor is lost before the second unit arrives.
   - Lone raiders took extractors in every game: swe421 1, swe422 2, swe423 2, swe424 1, swe425 2 (one extractor twice).
3. **RadarCover maximises uncovered cells and ignores survival and travel.**
   - (3936,1824) and (3937,1837), 3283 from base toward their side, died in swe421 and swe425 and were ordered again on the
     same cell both times.
   - swe425 gave that 85-s walk to the commander.
   - Every cover order logs `value 0`, so in swe423 it lost to every other job and was ordered 4 times before it stood.
   - Fix: weigh a cell by the time until it dies (enemy reach and the losses there) and the walk, the same as other builds.

Also seen:
- an unspent lead in swe424: bank 1696/1700, no second lab, no tier 2;
- Rovers picked as `fighter` in swe423 (4 at pm 22-46);
- a duplicate base radar ordered from a stale coverage map (swe425 5:11).

## Sight gaps (batch)
- **Their army** is the main blind input. A player infers it from their lab type, the clock, what was seen and what was killed
  (b). Anarvā infers it from our own production share, so the error runs both ways: 0.26x to 6.4x.
- **Their towers**: defM 90-450 in every Cortex game, and no Anarvā line counts that metal (a when scouted, b otherwise).
  The Rover saw the base in every game (2:07-2:13; swe424 logged `defence 8.7` there).
- **Their income**: close where the spot set is 36 (swe423, swe424: 18.1/20.4 and 29.5/24.9). Badly low where it stays at 8
  (swe422: 7.6 vs 20.4). The 8-spot set appears when the shared spots are not classified; `8.0 dark of 8` all game in swe421
  and swe425 (b).
- Seen enemy mobile metal stayed at 0-146 in every game: the radars saw nothing of their army before it reached our
  extractors.
