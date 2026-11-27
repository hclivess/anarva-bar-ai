# Summary: swe252-256 - lab-now vs one-more-producer by plan value, the bank charged for a dry lab (scripts 77f9ccc + 40ff1a1 + 7459c47)

Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8, 1v1, one game at a time with swing.py and a spectator.
Game notes: [swe252x](swe252x.md) (77f9ccc alone, aborted batch), [swe252](swe252.md), [swe253](swe253.md),
[swe254](swe254.md), [swe255](swe255.md), [swe256](swe256.md).

## Stops
| game | stop | on | at the stop |
|---|---|---|---|
| swe252x (77f9ccc only) | 5:00 | damage share 0.29 vs 0.71 | metal income **23.8 vs 20.4**, army 1131 vs 258 |
| swe252 | **3:00** | army 330 vs 386 | metal income 11.2 vs 13.5, extractors 4 vs 5 |
| swe253 | 4:00 | damage share 0.12 vs 0.88 | metal income 18.1 vs 20.4, army 440 vs 360 |
| swe254 | 4:00 | damage share 0.31 vs 0.68 | metal income 15.8 vs 13.5, army 635 vs 441 |
| swe255 | **3:00** | army 322 vs 386 | metal income 8.9 vs 11.2, extractors 3 vs 4 |
| swe256 | **3:00** | army 220 vs 312 | metal income 11.2 vs 11.2, army 0 vs 86 at 2:00 |

- The mean stop is 3.4 min, against 3.4 for swe247-251, 3.8 for swe242-246 and 3.2 for swe236-240. No change in results.
- The extractor at **(2480,2880), 1074 out, was lost to a single raider in swe252, 253, 255 and 256** (corgator / corak,
  165-234 s). The army was at home each time.

## vs_winners (all five; `runs/vs_winners_252-256.txt`)
| measure | ours | winners | gap (spreads) |
|---|---|---|---|
| 1:00 e_inc | 50 | 78 | **1.65** |
| 2:00 m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 m_inc | 6.6 | 7.7 | 1.00 |
| mex_before_lab | 2 | 3 | 1.00 |
| energy_before_lab | 1 | 3 | 1.00 |
| 3:00 builders | 3 | 5 | 1.00 |
| 2:00 mex | 2 | 3 | 1.00 |
| 2:00 e_inc | 100 | 164 | 1.00 |

- Further down the table:
  - `lab_s` 70/71/71 against winners 56/64/72: inside their range now (swe247-251: 80, q1 70, q3 81);
  - 1:00 m_bank 772 vs 557: below one spread (swe247-251: 865, gap 1.09);
  - 4:00 mex 6.5 vs 9, m_inc 17.0 vs 19.1.
- `1:00 e_inc 50 vs 78` is the top gap again, unchanged. It is the one solar before the lab, ordered at 34 s.

## Verdict: the decision is now stable and the lab is on time, but the opener's shape is unchanged
**Mechanism.**
- The start (1408,2800) and every choice up to the lab were the **same in all five games**, within ±1 s:
  - extractors at 13 s and 33 s;
  - solar ordered at 34 s;
  - lab ordered at 45-51 s, standing at 70-72 s.
- The 45-vs-51 s difference is only when the solar stood (44-45 s vs 50 s). The old gate's flip (swe247-249 waited, 250-251
  didn't) is gone: `lab now` beat `nearest spot first` by 34-41 in every game.
- swe252x showed the first fix was needed. With 77f9ccc alone the start plans led with `min(gain, diff)`, the commander
  walked 786 to its first extractor (27 s), and 7459c47 fixed it (`dist=3`, 13 s, in all five).

| | swe247-249 (waited) | swe250-251 (lab with 1 solar) | **swe252-256** |
|---|---|---|---|
| lab ordered / stands | 59-61 / 80-81 s | 44-50 / 70 s | **45-51 / 70-72 s** |
| before the lab | 2 extractors, 2 solars | 2 extractors, 1 solar | 2 extractors, 1 solar (planned: 3 and 1) |
| lowest energy bank 70-150 s | 186, 186, 282 | 176, 8 | 164, **22**, **8**, 283, 151 |
| full bank before the lab order | ~1090-1190 E | ~350-515 E | **~0-100 E** |
| commander solars after the lab, before the 3rd extractor | 1-3 | 2-4 | **4 in every game** |
| 3rd extractor | 98-100 s | 133-141 s | **134-141 s** |
| stop | 2:00, 2:00, 3:00 | 5:00, 5:00 | 3:00, 4:00, 4:00, 3:00, 3:00 |

**What improved.**
- The full-bank waste before the lab is gone: harness 1:00 752-789/1050 in all five, against 1050-1100 in the waiting
  games.
- The lab stands inside the winners' range.

**What did not.**
- **The 3rd extractor before the lab: never.** The start plan has it (`armmex[w0] armmex[w12] armmex[w1] armsolar
  armvp@59`, the winners' MMM-E-L).
  - Live at 34 s the commander takes the solar every time: `lab not affordable yet; metal 6.6/s short of 6.8 ... best
    producer per second of commander time: armsolar 0.27-0.29 (lab share: metal 0.97, energy 0.36)`.
  - Cause (brain.as 5456-5462): while both gaps are open, a producer is worth `min(yield, gap) × span`.
  - The live 2nd extractor gives 6.6 M/s against the lab's draw of 6.8, so a 3rd extractor is capped at 0.2 M/s of
    value, as if metal beyond the lab's draw were worth nothing after it stands.
  - The winners use that metal for the 2-3 Construction Vehicles and the first raiders. The plan, with its 5.4 M/s 2nd
    extractor, never meets the cap.
- **Dry spell: in 2 of 5 games** (swe253 bank 22 at 88 s, swe254 bank 8 at 91 s), as in 1 of 2 in swe250-251.
  - The charge for the lab's production while the bank is dry does not stop it. The margin by which the lab won (34-41 out
    of ~6800) is smaller than what the dry spell costs.
  - The dry spell's real cost is not the lab's lost seconds but what follows. `ANV-SWITCH armcom 13->4` fires 1-3 times
    per game, with the bank still at 232-494, and sends the commander to 4 solars.
- **Overbuilt energy after the lab.** The bank is at the store from ~146-167 s on in every game (1446-1450), with 1383-1426
  at 3:00. The 4th solar (124-166 s) always goes into a bank near the store. 40ff1a1 charges those solars to the lab-now
  plan, but they are built anyway, by the ordinary picks and the SWITCH.
- **Keep or revert:** keep. The flip is gone, the walk fix is necessary and there is no waste before the lab. The
  remaining gaps are outside the lab decision: the live 34 s comparison and the post-lab energy picks.

## Top issues, ranked by cost (log evidence)
1. **Expansion: the 3rd extractor at 134-141 s (winners 31-52 s); 4:00 mex 6.5 vs 9, 2:00 m_inc 6.6 vs 8.0.**
   - Two causes:
     - (a) The 34 s choice caps an extractor's value at the lab's metal gap (`min(yieldM, gapM) × span`, brain.as 5459).
       The cap needs to value metal beyond the lab's draw by what it buys after the lab: constructors and units at the
       lab's rate.
     - (b) After the lab the commander builds 4 solars before any extractor. `ANV-SWITCH armcom 13->4` fired at
       bank 370-494 (swe253 f=2139, swe254 f=2197, swe255 f=2661/3334, swe256 f=2155/3272/4144), and the bank was at the
       store by ~150 s.
   - Winners: commander solars 79-102 s, but 3 extractors already before the lab.
2. **No army at 2:00 and no defence of near extractors.** Army 0-31 at 2:00 vs winners 86 median (BARb 86-146).
   - Three of five games stopped on army at 3:00.
   - The first products are a Construction Vehicle and a Rover scout (swe255/256: the Rover first; it died at 113-205 s
     every game, `ANV-TRADE armfav dealt 0-67 got 47-244`).
   - The spot (2480,2880) 1074 out was lost to one raider in four games while `none=` units stood at home.
   - On this map the winners have ~10.7 Rovers by 3:00 (check_game opening line); we have 0 as fighters.
3. **Energy at 1:00 50 vs 78** (top vs_winners gap). One solar before the lab against the winners' 2-3 (energy_before_lab
   1 vs 3).
   - This interacts with issue 1: the winners build 3 extractors *and* 2-3 solars before a plant at 64 s because their
     extractors come at 10/16/31 s.
   - Ours come at 13/33 s: the 2nd extractor is 17 s later. That is the walk to spot 45 (`armmex[w12]`) and the build
     rate; the replay view would need the winners' 2nd-spot distance to say more.
4. **The known enemy army is frozen at the last sighting** (sight gaps, all five games).
   - swe254 4:00: ratio **10.4** with 43 known against a true 441.
   - swe255: 146 known at 2:00 (exactly right), still 146 at 3:00 against 386.
   - This is inferable to a player (production since the last sighting). It is script memory, not sight, but it decides
     whether a fight or a raid pays.
5. **Energy waste at 4-5:00** (swe252x `WASTE 34.9/s`; bank at store in every game after ~150 s). It follows from issue 1(b).

No new script-blind fact in this batch; SCRIPT_SIGHT.md needs no entry.
