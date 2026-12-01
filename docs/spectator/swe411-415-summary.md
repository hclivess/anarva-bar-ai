# Spectator summary: swe411-415 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Batch: enemy-army inference ("held to H"), the lab's eSurf floor from it, Cover counting the unseen commander, the claim
estimate of their extractors. Notes: [swe411](swe411.md) [swe412](swe412.md) [swe413](swe413.md) [swe414](swe414.md)
[swe415](swe415.md). No script error, crash or lab death in any game.

## Results
| game | BARb opener | stop | share (ours) | income ours/BARb | army ours/BARb | army+bldg | killed/lost | verdict |
|---|---|---|---|---|---|---|---|---|
| 411 | vehicle plant (Incisor, Rascal) | 6:00 | 0.28 | 32.8 / 29.5 | 832 / 896 (0.93x) | +2% | 240 / 491 | **real** (army 0.50x at 4:00: 4 Rovers as fighters) |
| 412 | bot lab (Grunt) | 5:00 | 0.21 | 27.2 / 22.7 | 990 / 605 (1.64x) | +43% | 86 / 147 | false on position |
| 413 | vehicle plant (Incisor) | 6:00 | 0.39 | 28.7 / 23.8 | 880 / 795 (1.11x) | +17% | 240 / 286 | false on position, real trend |
| 414 | vehicle plant (Incisor, Rascal) | 5:00 | 0.24 | 29.5 / 22.7 | 581 / 600 (0.97x) | +11% | 146 / 406 | real on the trade |
| 415 | bot lab (Grunt) | 6:00 | 0.33 | 37.4 / 24.9 | 1154 / 581 (1.99x) | +82% | 258 / 506 | false on position |

All five stopped on **damage share**; we led on income in all five and on army+buildings in all five. The share is set by
1-3 buildings lost to one or two raiders in minutes 3-5. 415 is the best game yet against the winners (army 1318 vs 1106
and extractors 15 vs 15.2 at 6:00).

## Which mechanisms acted
1. **Inference H - acts.** Close (within ~10-30%) while BARb builds army: 411 at 5:00, 413 at 2:00-5:00, 415 at 4:00. Wrong
   when BARb's spending differs from ours: over 1.5-3x when BARb builds constructors or banks (412, 415 after 4:00), under
   29% when BARb makes army while we make constructors (414 at 4:00, 413 at 6:00). H follows **our** share into fighters.
2. **eSurf floor - acts early, and in 412/415 the whole game.** 412: 8 Blitzes in a row; 415: 6 in a row; army at or above
   the winners from 3:00. It **fails as a loop** in 413 (4:54-6:00 only constructors, army flat 880 while BARb +220) and 414
   (3:05-3:33 constructors, army flat 361 while BARb 266 -> 600): fewer fighters lower H, which lowers the floor. In 411 the
   floor rose but the lab made Rovers "as fighter" (per metal 17.66 vs Blitz 12.41).
3. **Cover with the unseen commander - acts.** 0 Blitzes died to `corcom` in their base (412's one death was 2100 out, the
   commander seen). Base targets skipped at `defence 8.7-10.2` (412, 414). But it also turns raids away far from their base
   (below).
4. **Claim estimate - not working.** Equal to our income in most minutes (the cap at our extractor count binds); the spot
   set on their side is 8 in some games and 35-44 in others for the same start; 415 at 6:00 read 7.5 vs truth 24.9.

## Top 3 problems
1. **Raids launch and pull back in a second, then the army sits.** 415 3:05-3:23: six cycles `op raid spot at (7296,5552)
   defence 1.1 strength 1.7 units 1` -> `reinforce +1` -> `pull back: strength 3.4 <= defence 7.6`; 413 3:44 the same (2.2 ->
   8.7). **Cause:** the continuation test (brain.as 7433) uses `Cover(op.pos, max(tFightN, tLeft))` with `tLeft` from the
   squad's centroid; a reinforcement leaving our base drags the centroid home, `tLeft` grows, and the unseen commander's reach
   `range + speed x t` (brain.as 7132, assumed at their start) swallows the target - the ~6.5 jump in every case is
   `corcom.threat`. Also 414: raids sent **one Blitz each** (5 at 2:41, 4 at 4:18), each losing its own strength test, 0 kills.
2. **Raiders take 1-3 buildings before an op starts.** 412: 3 extractors to 2 Grunts, ops started at/after the first kill;
   414: Incisor 7587 `skip ... strength 1.8 vs defence 2.2` 12 times in 11 s while 4-5 Blitzes stood ~500 away, then took an
   extractor, radar and solar; 415: a 6-Blitz raid at their base recalled 5400 (`saves 875`) and arrived after the extractor
   and solar died. **Cause:** the response is tested per op (one unit's strength vs the raider), not with the army that can
   reach it; and the recall values buildings it cannot reach in time.
3. **The lab stops fighters when H says we lead (413, 414) and the lead isn't spent.** 413: `S surf 2050 E 1009-1118`,
   constructors 4:54-6:00, factory idle 6:00, BARb's army +38% in that minute; 414 metal bank 951 at 5:00; `attack=0` in every
   game. **Cause:** the floor is `inferredMetal x labStrPerM` and inferredMetal scales by our own fighter spending.

Also every game: energy WASTE 37-177/s (bank full, converters late); 413 a metal stall at 5:00 alongside waste 146.7/s.
Off-map orders: `reinforce (-395,4829)` (414), `(-1629,11199)` and `(191875520,-267175936)` (411). Lab line: negative-age
sentinel at 0:56 in 411-413, `asked never` in 414-415; no lab ever unasked for long.

## Sight gaps a player would have and Anarvā lacks
- **Their spending mix from a scout's look (b):** the Rover reached their base in every game (2:09-2:15) and saw
  constructors, a tower, the lab type; a player lowers or raises the army estimate from that. H only follows our spending.
- **Where the unseen commander is (b):** a player keeps it at their base until seen; Cover lets its reach grow with time,
  covering 4900 elmos by minute 3.
- **Their extractor count by clock and map (b):** a player counts their spots; the claim estimate equals our income or swings
  2x either way, because the spot set changes with what was scouted.
- **Hidden from players too (c):** BARb's metal bank (1295-1598) and the army out of sight - not gaps.
