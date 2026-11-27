# Spectator summary: swe211-215 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Notes: [swe211](swe211.md), [swe212](swe212.md), [swe213](swe213.md), [swe214](swe214.md), [swe215](swe215.md).
The script compiled in all 5 games. Vs winners: `runs/vs_winners_211-215.txt`.

## Stops
| game | BARb lab | stop | reason | m_inc ours/BARb | army ours/BARb | mex at stop |
|---|---|---|---|---|---|---|
| swe211 | corvp | 5:00 | metal income | 15.8 / 24.9 | 1021 / 940 | 6 |
| swe212 | corvp | 6:00 | damage share 0.45/0.54 | 22.7 / 22.7 | 1461 / 1040 | 9 |
| swe213 | corlab | 3:00 | metal income | 6.6 / 12.3 | 220 / 258 | **2** |
| swe214 | corlab | 3:00 | damage share 0.20/0.80 | 15.8 / 13.5 | 251 / 215 | 6 |
| swe215 | corvp | 3:00 | army | 6.6 / 13.5 | 93 / 386 | **2** |

The opening was the same in all 5 games:
- start (1306,3328);
- extractors 9/25 s, solar 36 s, lab ordered at 37 s and built at 57-58 s;
- 2 extractors and 1 solar before the lab;
- **e_inc 50 at 1:00** (BARb 70, winners 78).

## Mechanism verdict
1. **TailGrowth energy pacing: it acts, the wrong way.** At t=37 s `best first: armsolar` fell from -75 to -998, and the
   lab-now V rose from 6983 to 7902 (nearest spot first stayed at 6745). Slower constructors leave more of the lab's
   metal for the army and charge fewer constructors, so lab-first looks better at 50 E/s. Nothing charges the
   slowdown to that plan. The opening did not change.
2. **Committed energy without started jobs: partly fixed.**
   - need=0 on full banks in swe211.
   - swe212 f=8152 still had need=1 at bank 1589/1600 (committed 1680, all unstarted). That led to a 547 s-payback
     solar and BOOST to energy.
   - pE still sits at 0.0692 on full banks in most picks: 124/133, 599/629, 26/38, 31/49, 29/92. The cause is the
     metalFloats term (`BuilderManager.cpp:411-419`): smooth pull below income with an empty metal bank reads as
     floating metal.
3. **Candidate energy against the bank net and the full demand: not fixed.**
   - The nano was the first Construction Vehicle's pick at 98-104 s in 3 of 5 games (213, 214, 215). It was built in
     213 and 215.
   - In those two games the metal bank was 0 at 2:00-3:00, and the energy bank was 1/1350 at 2:00 in 215.
   - The short energy is priced at `pLose = max(pE, pullM/pullE)`. That equals pE when pE already is the production
     ratio or the metal pull is ~0, so covered vs short makes no difference (`BuilderManager.cpp:598-607`).

## Ranked problems
1. **e_inc 50 at 1:00, unchanged (31 games running).** Energy at minute 1 is -1.9 spreads, the top gap in every check_game.
   Change (1) needs its effect charged to the lab-first plan, for example the lab's army made at 50 E/s against a plan
   with the plants first.
2. **The nano at 98-104 s** (213, 214, 215). It starves metal and energy; in 213 no pick was made for 44 s. Fix the pLose
   price: the short energy costs what it takes from the jobs it delays.
3. **CommRedirect blocks the commander's extractors** (213: risk 4750 vs gain 1404 at danger 1.1 and cover 8.5 against
   one corak; 215: 18 redirects at danger 0.0, where the unwatched-ground raider model ignores seen raiders 5067 out).
   Both games had 2 extractors at 3:00 (winners 6.3).
4. **pE 0.0692 on full banks** (the metalFloats term), and ENEED need=1 on a full bank from a large unstarted queue (212).
5. **The commander walks far:** spot 54 at 866-926 in all games, and 1159-1756 from base at 150-360 s (211, 212, 214).
   The 1v1 winners' median at 3-6 min is 276.
6. **Builders 3 vs 5 at 3:00, extractors 7 vs 12 at 5:00.**
7. **The army idles while stronger** (211 ratio 8.6, 212 ratio 4.1) and outer extractors are lost to raiders (211: 1; 212: 3).
   In 214 there was outranged micro, and the Fox died early in 213-215.
8. **The 75-80 s dry spell** in every game: the lab's draw on 50 E/s (EDEMAND demand 161 vs income 70). It goes away with (1).
9. **A Construction Vehicle reissue loop** to spot 30 (~1200 out), about 20 times at f=7159-7991 and 9007-9617 (212).

## Vs winners (medians, ours vs winners)
- Opener: mex before lab 2 vs 3, energy before lab 1 vs 3, lab 58 vs 64 s, first armed unit 58.7 vs 96 s.
- 1:00: e_inc **50 vs 78** (gap 1.65 spreads; the largest real gap). The army-at-1:00 gap of 31 vs 0 is an artifact,
  since the winners' spread is 0.
- 2:00: m_inc 6.6 vs 8.0 (1.17), mex 2 vs 3, builders 2 vs 3, m_bank 66 vs 245.
- 3:00: builders 3 vs 5. 4:00: mex 6 vs 9. 5:00: mex 7 vs 12, builders 4 vs 7.
- Army at 4-5 min is above the winners' (636 vs 602, 1021 vs 826): the lead is in army, the gap in economy.

## Sight gaps
- **Inferable, not used:** the enemy army at 2:00-5:00 read as 0 or as one or two raiders (enemyArmyKnown 0-43 while
  BARb had 129-386). A player infers it from the clock, the lab type and BARb's income. The ratio is overstated
  (8.6 at 5:00 in 211).
- **In sight or radar only:** BARb's extractor growth (4 -> 10 in 211) and towers (defM 540 in 212). We scouted
  0.12-0.19 of the map per minute.
- **Hidden from players too:** BARb's energy bank at 0-1 (213, 214 at 2:00; 212 at 6:00).
- No new script-blind fact. The CommRedirect issue is a model that ignores what is seen, not a missing input.
