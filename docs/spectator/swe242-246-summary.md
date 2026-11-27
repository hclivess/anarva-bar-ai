# Spectator summary: swe242-246 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Notes: [swe242](swe242.md), [swe243](swe243.md), [swe244](swe244.md), [swe245](swe245.md), [swe246](swe246.md).
vs winners: `runs/vs_winners_242-246.txt`. All five compiled (no `ERR  :`), all five stopped by swing.py, none won.

Change under test (core 20260c83): while the energy bank runs dry before a plant could be built, the builders' energy
price `pE` is the smoothed pull ratio (all spending's metal per energy), uncapped. Before, it was capped at 0.0692.

## Stops
| game | BARb lab | stop | reason | army ours/BARb | m_inc ours/BARb | lost (ours) | win chance at stop |
|---|---|---|---|---|---|---|---|
| swe242 | corlab | 3:00 | army 220 vs 258 | 220/258 | 13.5/13.5 | 1 Rover | 43% |
| swe243 | corlab | **5:00** | damage share 0.38 | **911/637** | 13.5/18.1 | 2 extractors | 33% |
| swe244 | corvp | 4:00 | army+buildings 2550 vs 3106 | 440/626 | 15.8/22.7 | 2 Rovers, Flash, 2 extractors, radar | 35% |
| swe245 | corvp | 4:00 | metal income 15.8 vs 18.1 | 581/626 | 15.8/18.1 | nothing (kill share 1.00) | 52% |
| swe246 | corvp | 3:00 | metal income 11.2 vs 13.5 | 330/386 | 11.2/13.5 | 1 Rover | - |

Stops at 3:00, 5:00, 4:00, 4:00 and 3:00. That is a little longer than swe236-240 (3:00 x4, 4:00) and about the same as
swe231-235 (3:00-6:00).

## vs winners (runs/vs_winners_242-246.txt, 106 1v1 winners)
Largest gaps, in winners' spreads:
1. **1:00 energy 50 vs 78 (1.65)**;
2. **5:00 metal income 13.5 vs 24.8 (1.31)**;
3. 2:00 metal income 6.6 vs 8.0 (1.17);
4. 4:00 metal bank 383 vs 116 (1.06);
5. 1:00 metal income 6.6 vs 7.7 (1.00);
6. extractors before the lab 2 vs 3 (1.00);
7. energy buildings before the lab 1 vs 3 (1.00);
8. 5:00 extractors 7 vs 12 (1.00).

Also: builders 3 vs 5 at 3:00, 4 vs 6 at 4:00 and 4 vs 7 at 5:00; 2:00 energy 80-120 vs 164; 4:00 energy 160 vs 221.
The top gap is the same as in swe226-230 and swe231-235, to the digit. The change acts after 68 s, and the 1:00 gap is
set before then.

## Verdict on the change: it acts, but it does not move the opener; it has one defect
**It acts.** In all five games, at 68-70 s, pE went from 0.0692 to **0.353-0.354**, with E 372-399/1150 and demand
129-170 against income 50. The commander abandoned its extractor walk for a solar every time:
- `ANV-BOOST` / `ANV-SWITCH ... 13->4`, left 591-783;
- swe242 f=2107: `armsolar=3.92 13:armmex=763.33`.

In swe236 the same moment read pE 0.0692 with armmex picked.

**It does not change the outcome.** Opener metrics, from the build logs and the harness:

| set | 3rd extractor | solars by 2:00 | lowest E bank before 3:00 | E bank at 2:00 (dry games) |
|---|---|---|---|---|
| swe231-240 (before) | 114-153 s, median 139 | 4 (2 in the Rover-first games 235, 237) | 1-89; <=20 in 8 of 10 | dry in 235, 237 |
| swe242-246 (after) | 112-140 s, median 134 | 4, 4, 4, 2, 2 | **1-10 in all 5** | dry in 245, 246 |

Winners: 3rd extractor 31-52 s, 2:00 energy 164.

- Energy still runs to near 0 between 85 and 125 s in every game: swe242 bank 1 at 87 s, 243 6 at 89 s, 244 1 at
  86 s, 245 6 at 111 s, 246 2 at 122 s.
- At 70 s the bank holds about 5 s of reserve (390 against an 80 E/s deficit), and a solar takes about 16 s. The
  price rises too late to prevent the dip. The dip is set earlier, by ordering the vehicle plant (83 E/s) at 50 E/s
  income with one solar (energy buildings before the lab 1 vs the winners' 3). The change doesn't touch that.
- What decides the branch is the lab's first unit, not the price:
  - Construction Vehicle first (242-244): the dip at 86-89 s, 4 solars, 3rd extractor 134-140 s.
  - Rover first (245-246): a later and longer dip (bank 0-1 at 2:00, e_inc 80), 2 solars, 3rd extractor 112-119 s.
  - The same split was in the old batches (235 and 237 were Rover-first).

**Defect: the price falls while the bank drains** (swe245, swe246). After the 87-89 s solar the commander walked to
the 3rd extractor. Metal pull dropped to 5.0 while the plant kept energy pull at 78, so the smoothed ratio decayed
toward 5/78:
- swe245: pE 0.176 -> 0.076 (f=2641-3040), E 291 -> 179 -> 6;
- swe246: pE 0.187 -> 0.073 (f=2713-3203), E 271 -> 148 -> 2.

The pull ratio measures what is being spent, and spending falls when the spender walks or the plant stalls. So the
price drops just as the deficit grows. A price for "energy is short" has to come from what the shortfall costs: the
plant's metal per second lost while the bank is empty. The current spend mix gets smaller exactly then.

**Opposite failure (solars into a full bank): none in the opener.** 0 of 25-31 solar picks before 3:00 were at
>=95% bank, and no solar was built after 129-171 s in any game.

But the uncapped price also fires **later, with a full bank**, whenever the planned demand runs ahead of income. The
cause is planned demand, not actual pull:
- swe243 pE 0.134 at E 1380-1420/1500 (`EDEMAND planned 248-291 income 150-160`);
- swe244 pE 0.098 at E 1394/1400 (`planned 223-406, pull 43-188`).

In swe244 that planned demand was never spent, so it was harmless. In swe243 it was right: the bank fell to 5/1500 at
5:00. But the energy pick it bought was an **Advanced Solar** (`ANV-PLANT f=6610 armadvsol ... payback 542s`), which
the commander alternated with armlab, armllt and armnanotc for 50 s (f=7433-8225). It was unfinished at the stop.

**Pick oscillation:** no solar <-> extractor flip-flopping without finishing in the opener (one switch per game at
68-70 s). There is fast flipping between near-equal non-energy options with a full bank: armrad <-> armllt every ~1 s
(swe244 f=4801-5649, swe245 f=6076-6751), and armadvsol / armlab / armllt (swe243).

Net: neutral on results (opener unchanged within noise), one real defect (the decay), one side effect (firing at a
full bank on planned demand). Not a step toward the winners.

## Top issues, ranked by what they cost
1. **The opener: energy 50 vs 78 at 1:00, 1 energy building before the lab (winners 3), the 3rd extractor at
   112-140 s (winners 31-52 s), energy dry at 86-122 s in all five.** It is the vs_winners top gap, and it set the
   3:00 stops (242, 246: metal income or army behind by 3:00). The lab is ordered at 50 E/s with one solar. The
   winners take the 3rd extractor and 2-3 energy buildings before or around the lab (69-82 s), and the commander
   builds solars at base 79-102 s. This should be designed as one opening (CLAUDE.md "what did not help": the opener
   patched one term at a time), not priced after the dip.
2. **Constructors stuck at 3-4** (winners 5 at 3:00, 6 at 4:00, 7 at 5:00), and so extractors 6-7 vs 9-12 from 4:00.
   It decided swe245 (stopped on metal income while winning every exchange, kill share 1.00) and the 5:00 gap
   (13.5 vs 24.8).
3. **The bigger army never attacks.**
   - swe243: 911 vs 637 at 5:00, `attack=0`, `stay home: raid spot (5664,768) worth 161 gain -223 (strength 4.8 vs
     defence 15.1) <= home 0 (3.0 raiders due, 10 fighters)`, while lone Grunts killed 2 extractors 838-1494 out.
   - swe245: 581 vs 626, none=6.
   - check_game "army idle while stronger" at 3, 4 and 5 min in swe243.
4. **Lone raiders kill unopposed until an op catches them.** In swe244, Incisor 2248 killed 2 Rovers, an extractor and
   a Flash (141-214 s). The op caught it at ~203 s and lost it after 30 s (`target gone ... killed 120`). Then a Rascal
   took the radar and an extractor.
5. **Rovers lost as deep scouts:** swe242 (4941 out), swe244 (5219 and 1521 out), swe246 (5811 out, to a tower). In
   swe242 and swe246 that single Rover was the whole damage or kill ledger at the stop.
6. **The enemy picture is lost:** `enemyArmyKnown` fell to 26 at 4:00 in swe244 and swe245 (truth 626), and stood at
   172 vs 637 in swe243. The ratios that resulted (18.9, 3.7) were wrong by 3-27x. They didn't trigger attacks either.
7. **Mid-game energy flat at 130-170** from 3:00 (winners 190-256); swe243 stalled at 5:00 on an unfinished Advanced
   Solar.

## Sight gaps
No new script-blind fact. BARb's energy stalls (bank 0-160 at 2:00 in all five) are hidden from players too. The
repeated gaps are ours: memory (an Incisor seen at 3:00 forgotten by 4:00: `enemyArmyKnown` 120 -> 26) and inference
(the lab's or plant's output from the clock). Both are already listed in SCRIPT_SIGHT.md as model gaps.
