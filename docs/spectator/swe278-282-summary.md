# Summary: swe278-282 - tower reach, front radar, raid score (defence/strength)^2, builder re-pick, CPU

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, start (1284,3720) in every game.
- Working tree on 611c885, `brain.as` modified.
- Notes: [swe278](swe278.md), [swe279](swe279.md), [swe280](swe280.md), [swe281](swe281.md), [swe282](swe282.md).
  Against the winners: `runs/vs_winners_278-282.txt`.
- No crash. Only the load-time `Stacktrace (load)` at f=-1 appears, as in swe273.

## Stops
| game | stop | stat | metal income | army | extractors | note |
|---|---|---|---|---|---|---|
| swe278 | 3:00 | damage share 0.00 vs 1.00 | 15.8 vs 13.5 | 440 vs 258 | 6 vs 5 | 98 damage in all: the scout Rover |
| swe279 | 5:00 | metal income | **13.5 vs 20.4** | 1131 vs 680 | **5 vs 8** | 4 extractors lost to 2 Incisors at 216-249 s |
| swe280 | 3:00 | damage share 0.26 vs 0.74 | 13.5 vs 11.2 | 274 vs 258 | 5 vs 4 | **Rovers and a Whistler, no Flash**; 1 extractor lost |
| swe281 | 3:00 | metal income | 11.2 vs 13.5 | 361 vs 258 | 4 vs 5 | constructor-first lab; 2 extractors lost to Grunts |
| swe282 | 3:00 | damage share 0.14 vs 0.86 | **18.1 vs 11.2** | **440 vs 172** | **7 vs 4** | 131 damage in all; ahead on everything else |

Four of five games stopped at 3:00 and one at 5:00. Three of the 3:00 stops (278, 280, 282) were on damage share over
98-231 total damage, in games where income and army were even or ours. **The damage-share stop fires on the scout's
death.** A Rover lost at 94-128 s 5100-5600 out (all five games) is enough to tip it when nothing else has fought.

Against the winners (`vs_winners.py`):
- energy before the lab 1 vs 2-4;
- energy 50 vs 78 at 1:00;
- army 0-31 vs 86 at 2:00;
- extractors 5 vs 9 at 4:00 (one game);
- the metal bank 546 vs 116 at 4:00.

## Which changes visibly acted
| change | 278 | 279 | 280 | 281 | 282 | verdict |
|---|---|---|---|---|---|---|
| 1. BestTurret reach share | no tower | LLT 215 s | no tower | no tower | no tower | **not tested**: only Grunts and Incisors seen, both outranged by the LLT; armbeamer/armhlt never picked |
| 2. front-unit radar site | at armsolar | at armsolar | at armmex | at armmex | at armmex | **not seen acting**: each game has one Radar decision (f=4380-5130), always at a building; one radar per game (181-231 s) |
| 2b. hidden strength from income | share 0.72 | 0.23 | 0.62 | 0.72 | 0.72 | acts in the radar value; `[ANV-CHECK] enemyArmyKnown` still reads 0 once units leave sight |
| 3. raid score | raid + recall | ops, attack at 4:47 (11.8 vs 6.5) | skip x4, pull back | raid + recall | defence op | **acts**: only raids where defence 1.1 < strength; skips at strength 1.2 vs defence 2.2; no losses to towers |
| 4. builder re-pick | 2 | 0 | 1 | 0 | 3 | **acts, no loop**: each line a different unit or moment (in the test game before the fix, 54 on one unit) |
| 5a. energy join | - | - | - | - | - | no log line to check it |
| 5b. MohoConTask | - | - | - | - | - | no T2 by 5:00 (`MEXUP rejected ... no-extractor`) |
| 5c. T2 lab | not yet | **"building armavp" at 3:37, never taken** | not yet | not yet | not yet | swe279: every builder pick reads `0:armavp=1000000000000.00` after the decision; lab=1/0/0 at 5:00 |
| 5d. CPU (Command::Update) | 59 ms/min | 128 ms/min at 5:00 | 100 | 40 | 65 | **acts**: swe273 had 1639 ms/min at 5:00. The start-up max is 220-380 ms at f=1800; it is 12-64 ms after that |

## Findings, ranked
1. **The damage-share swing stops games we lead, on the scout's death.** In swe278 and swe282 we were ahead on income,
   army and extractors (282: 18.1 vs 11.2, 440 vs 172, 7 vs 4) when the game was ended on 98-131 damage.
2. **Far extractors fall to one or two raiders before the army gets there.** We lost extractors in 4 of 5 games, all
   1484-1871 out:
   - 279: 4 lost to 2 Incisors while our army was 911 vs 580 ("target gone" twice);
   - 280, 281, 282: Grunts, with the defence op forming within 3-12 s of the loss.
3. **The unit choice against Grunts picks Rovers** (swe280: `armfav=52.75` vs `armflash=52.65 (hits 0.66)`). They then
   traded 0.56-0.60 and could not take on one Grunt (`skip ... strength 1.2 vs defence 2.2`).
4. **The radar change does not reach the front.** The single Radar decision per game comes before the army exists
   (f=4380-5130), and no second one is valued later, even in swe279 where 10 Flashes stood at the front at 5:00.
5. **The opener is unchanged** (lab 55-57 s, 3rd extractor 120-136 s against the winners' 31-52 s). The army at 2:00 is
   0-31 against 86-120.
