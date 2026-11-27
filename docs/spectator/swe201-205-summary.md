# Spectator summary: swe201-205 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Core change: the energy demand in the builders' energy price counts our plants' draw (standing or being built) from their
unit defs: build power x the mean energy per build-second of the mobile units each can make
(`ref/circuitai/src/circuit/module/BuilderManager.cpp:418-446`, `[ANV-EDEMAND]` at 439).

Per-game notes: [swe201](swe201.md), [swe202](swe202.md), [swe203](swe203.md), [swe204](swe204.md), [swe205](swe205.md).

## Stops
| run | BARb raiders | stop | stat | army at stop | mex 1:00/2:00/3:00 | e_inc 1:00/2:00/3:00 | e bank 2:00 | commander's far walks (spot, dist, time) |
|---|---|---|---|---|---|---|---|---|
| swe201 | corak | 4:00 | damage share 0.30 | **691 / 551** | 2 / 2 / 5 | 50 / 100 / 130 | 550 | 54 refused at 59 s; 43 at 774, 98 s; 36 at 702, 122 s |
| swe202 | Gator, corfav | 5:00 | m_inc 11.2 / 22.7 | **1114 / 840** | 2 / 2 / **6** | 50 / 120 / 150 | 1075 | 54 at 827, 131 s; 62 at 605, 161 s |
| swe203 | Gator, corfav | 4:00 | damage share 0.24 | **911 / 506** | 2 / 2 / **6** | 50 / 120 / 130 | 733 | 54 at 642, 94 s; 62 at 550, 129 s |
| swe204 | Gator | 3:00 | army 110 / 386 | 110 / 386 | 2 / 2 / 3 | 50 / 120 / 150 | **0** | 54 at 665, 111 s |
| swe205 | corak | 3:00 | army 110 / 258 | 110 / 258 | 2 / 2 / **2** | 50 / 120 / 150 | **0** | 54 at 837, 148 s |

- **Extractors at 3:00:** median 5 (2-6). swe196-200 had median 4; the winners have 6.
- **Energy at 1:00 is still 50 in all five** (winners 78). The lab is placed at ~40 s and the draw only exists from then on.
- Three of five led on army at the stop and lost on damage or income: raids on our extractors in swe201-203.

## Mechanism verdict: it acts in the opening, as meant; it does not reach the two places energy is lost
- **It acts.** plantDraw reads 83 E/s (the vehicle plant) from 59-61 s in every game. At 59-84 s, with the bank at 1-17
  E, `pE` is 0.0692 (not the floor 0.0143) and the solar wins clearly on the commander's list: `armsolar 15-33 vs armmex
  470-880` builder-ms per metal (all five games).
  - **The spot 54 walk at 73-108 s of swe196-200 is gone.** swe201 f=1781: spot 54 chosen with only mex listed, then
    refused the same second when the solar appeared (engage=0).
  - Far walks now come at 94-148 s. In swe202 and swe205 the bank was full (1375-1450): then the extractor was the right
    job, and the walk shows only that no constructor was taking those spots.
- **It lets go on the plan step once the lab produces.** After the first unit `drawE = max(pull, plantDraw)` (line 436), so
  the draw reads 83 against income 92-100, and the demand is the plan again.
  - swe203 f=2814 -> 2910: `ePlanned 109 -> 113` against eInc 100 moves `pE 0.0143 -> 0.0692`. At 0.0143 the extractor beat
    the solar by 2% and the commander walked to spot 54; at 0.0692 it built solars where it stood, 712 from base (lost to a
    corfav at 225 s).
  - swe201 f=2921: the same, spot 43 at 774.
- **Energy still stalled at 2:00 in swe204 and swe205** (0/1350), from a **nano** the first constructor chose at 92 s
  (below). The price was at the floor in swe204 (`E 171-206, eInc 92, ePlanned 104`: bank lasts 14 s, judged enough) and up
  in swe205. In both, the nano's own energy cost is not in the price's demand, and the nano is not valued against energy.
- **It cannot act when no plant job exists.** swe202, 4:03-4:54: bank 0-4, pull 229-297 against income 150, `pE 0.0692`
  on every pick, and **no solar or wind on any list**; `[ANV-PLANT]` silent from f=2287 to f=8918. Energy income stayed at
  150 from 3:00 to 5:00 (winners 190 -> 256).

## Top problems (ranked)
1. **No energy plant job while the bank is empty** (swe202 4:03-4:54; swe203 also has only 3 PLANT bursts in 4 minutes).
   - The plant job is queued in `EconomyManager::UpdateEnergyTasks` (EconomyManager.cpp:1470-1570), reached only through
     `UpdateMetalTasks` (998).
   - Its need test `gap = max(pull, planned) - firmIncome - queued` (1527) should have said "need" at bank 0 and planned
     210 vs 150. It did not produce a job.
   - Read next: the `CanEnqueueTask(16)` (991) and `CanEnqueueTask(32)` (1475) early returns and the `CanBeBuiltAtSafe`
     filter (1604). The new plantDraw is not in this test either, so the price and the plant job read different demands.
2. **The first constructor builds a nano at 92 s** (swe204, swe205). These are the two games with 2-3 extractors at 3:00,
   0 energy at 2:00, a 49-50 s second constructor, and a stop at 3:00 on army.
   - swe204 f=2749 `armnanotc=40.86 armmex=76.63` while `[ANV-BPVAL] f=2745 armnanotc ... V -221`: picked at a negative
     value.
   - In swe201-203 the same constructor read the nano at 1e12 and took spot 43 (dist ~595).
   - The price's bank test (BuilderManager.cpp:441) uses the raw bank. The plant test nets the energy our builders' jobs
     will still draw (`committedE`, EconomyManager.cpp:1556-1568); the price test does not.
3. **pE is still a step**, now on the plan once the lab produces (swe201 f=2921, swe203 f=2814-2910). Line 436 drops the
   plant draw to `max(pull, plantDraw)` when it should keep it in the demand while the lab is between units.
4. **Raiders take the same extractors and the army does not answer.**
   - The spots lost: (2480,2880), (576,4608), (624,4160), (2032,3360), (1408,2800). The same ones as swe192, swe196, swe200.
   - Every chase ended `target gone` (8 ops, 2 with any kill).
   - The army stayed home with a lead: swe202 1114 vs 840 with attack 0, raid 0, defend 12; swe203 ratio 38.9 from 26 metal
     known.
5. **BARb's expansion is unseen.** swe202: BARb went from 4 to 9 extractors in 3:00-5:00, and we lost 2 of ours. `seen last
   minute 0.08-0.12 of the map`, one radar at base.
6. **check_game.py misses a stall between minute samples.** swe202's 51 s at 0 energy passes "energy stall". The
   `[ANV-EDEMAND]` line every 10 s shows it.
7. **1:00 energy 50 vs 78 and energy_before_lab 1 vs 3** are unchanged and remain the first gap.

## vs the winners (`runs/vs_winners_201-205.txt`)
- **Top gaps:**
  - 1:00 e_inc 50 vs 78 (1.65);
  - 5:00 mex 4 vs 12 (1.60);
  - 5:00 m_inc 11.2 vs 24.8 (1.58);
  - 2:00 m_inc 6.6 vs 8.0 (1.17);
  - 2:00 m_bank 34 vs 245 (1.10);
  - 4:00 m_inc 13.5 vs 19.1 (1.10);
  - 1:00 m_inc and mex_before_lab 2 vs 3 (1.00).
- **3:00:** m_inc 13.5 vs 12.6 (above the winners' median for the first time), mex 5 vs 6, army 330 vs 364, e_inc 150 vs
  190.
- **4:00:** army 801 vs 602 (above the winners' q3), but mex 5 vs 9 and e_inc 150 vs 221.

## Sight gaps (all five)
- **Unseen army.** It is read as nothing: known 0 at 2:00 against 86-266, and 26 at 4:00 against 506 in swe203.
  **Inferable** by a player from the clock and the lab.
- **Raiders on our extractors.** Seen only when they hit. **In sight or radar only.** The first radar came at 192-233 s
  (none in swe204 and swe205).
- **BARb's new extractors and towers** (defM 90-450). **In sight only.** A player scouts them; our scouting covered 8-23%
  of the map per minute.
- **BARb's own energy stall** (bank 5-13 at 2:00-3:00 in swe201). **Hidden from players too.**
- No new script-blind fact. The nano and committed-energy gap in problem 2 is our own bookkeeping, not sight.
