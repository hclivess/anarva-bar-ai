# Spectator summary: swe206-210 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Changes under test:
- the builders' energy price subtracts committed energy (`AnarvaCommittedE`, `BuilderManager.cpp:77-91`, used at 134
  and 459);
- `[ANV-ENEED]` logs the plant need test (`EconomyManager.cpp:1568-1576`).

Per-game notes: [swe206](swe206.md), [swe207](swe207.md), [swe208](swe208.md), [swe209](swe209.md), [swe210](swe210.md).

## Stops
| run | BARb opener | stop | reason | army ours/BARb | m_inc ours/BARb | mex 1/2/3(/4) min | e_inc 1/2/3 | nano |
|---|---|---|---|---|---|---|---|---|
| swe206 | bot lab (corak) | 3:00 | metal income 8.9 vs 13.5 | 220/172 | 8.9/13.5 | 2/2/3 | 50/120/130 | picked 92 s at pE floor, built 178 s |
| swe207 | bot lab (corak) | 4:00 | damage share 0.25 | 801/691 | 13.5/18.1 | 2/2/6/5 | 50/120/150 | none |
| swe208 | vehicle plant (Gator) | 3:00 | army 330 vs 386 | 330/386 | 13.5/13.5 | 2/2/5 | 50/120/150 | none |
| swe209 | vehicle plant (corfav) | 3:00 | army 141 vs 360 | 141/360 | 8.9/13.5 | 2/2/3 | 50/120/150 | picked 99 s at pE 0.0692, unfinished at 3:00 |
| swe210 | vehicle plant (Gator) | 4:00 | kill share 0 vs 0.75 | 660/700 | 18.1/20.4 | 2/2/5/7 | 50/100/130 | picked 106 s at floor, dropped after 4 s |

All five were stopped by 4:00. Winners (vs_winners, 106 1v1 winners): extractors 3/3/6/9, e_inc 78/164/190/221.

## Mechanism verdict

### 1. Committed energy does not stop the nano pick
The nano wins before it is anyone's job, so its own energy is never in the price:
- swe206 f=2764: picked at pE 0.0143 (committed 0), via `[ANV-BOOST] armcv switches to energy -> type 1`;
- swe210 f=3188: picked at pE 0.0143 (committed 0);
- swe209 f=2985: picked even at pE 0.0692. The BPVAL value (`V 1154` from overflow 4.7) outweighs the price.

In swe206 and swe209 the nano drained the bank at 2:00 (33 and 97) and stalled metal at 3:00. pE leaves the floor only
once the nano is committed (swe206 f=3155, swe209 f=3305: committed 2604 / 2716).

### 2. The full bank reads as empty: a double count
The committed stock is subtracted whole from the bank, while the same jobs' draw is already in pull/demand.
- With the bank at 1350-1450/1450, pE sits at 0.0692 (swe206 to the end) or flips pick to pick (swe207-210).
- The plant test says need=1 on a full bank: swe207 f=6712 (1446/1450, committed 3200), swe209 f=5337 (1436, committed
  1421), swe210 f=6502 (1231, committed 965). Solars were then built with a 548 s payback.
- The cost was small here (extractors still won most lists). But it is a wrong input: the price should net either the
  stock or the draw, not both.

### 3. Key question: dry bank, pull above income, no plant job
**It never happened in this batch.** Every need=1 with a low bank produced an `[ANV-PLANT]` solar:
- swe206 f=2241 and f=3155;
- swe207 f=2301;
- swe208 f=2331 and f=2780;
- swe209 f=3305;
- swe210 f=2316 and f=4857.

But the solar was not always built soon. In swe206 the f=3155 solar was taken by the commander 11 s later and abandoned
at f=4020 for spot 54. In swe209 BOOST took the commander off spot 54 three times.

The test and its log run only when a builder asks for a job (`UpdateEnergyTasks` is reached via `UpdateMetalTasks`).
Gaps of 25-49 s with no line are normal, and both 2:00 dry spells (swe206, swe209) fell in such a gap. With every
builder busy a dry bank goes untested.

## Ranked problems
1. **Energy at 1:00 is 50 in all five games** (winners 78 +- 14, the top gap in vs_winners at 1.65 spreads). Only one
   solar before the lab (winners 3). `energy_before_lab 1 vs 3`, `mex_before_lab 2 vs 3`. It is the first wrong minute
   in every check_game.
2. **The nano is still picked in the opening** (3 of 5 games) at 92-106 s. Its own energy cost is not weighed against
   its value; committed energy cannot see it. When it is built, the bank empties at 2:00 and metal stalls at 3:00
   (swe206, swe209: the two lowest metal incomes, 8.9).
3. **The committed-energy double count** (above): a raised price and solars on a full bank.
4. **Outer extractors lost to single raiders, with chases ending "target gone"**:
   - (2480,2880) lost in swe207, swe208 and swe210;
   - (2032,3360), the hold point, lost in swe207 and swe208;
   - the chases killed 0-120 metal. The army sat at `defend`/`none`, idle while stronger (check_game in 4 of 5).
5. **The commander's long walks after 55 s**:
   - spot 54 at dist 720-936 in swe206-209 (refused at 60 s, then ordered again);
   - BOOST pulling it back to solars in swe209 (about 100 s for one extractor);
   - 1200 from base at 180-210 s in swe206, swe207 and swe210.
6. **Constructors 3 at 3:00-4:00** (winners 5-6), and the metal bank at 2:00 is 46 vs 245.
7. **The unseen army is read as zero.** enemyArmyKnown was 0 at 2:00 in 4 games against a real 86-129 (inferable from
   the clock and the lab). In swe209 it was 0 even after the Fox fought corfav at BARb's base: a possible bookkeeping
   loss of units seen in combat.

## vs the winners (runs/vs_winners_206-210.txt)
Largest gaps:
- 1:00 e_inc 50 vs 78 (1.65);
- 2:00 m_inc 6.6 vs 8.0 (1.17);
- 2:00 m_bank 46 vs 245 (1.04);
- 1:00 m_inc, mex_before_lab, energy_before_lab;
- builders at 3:00 and 4:00 (1.00 each).

Army at 4:00 (730 median) is above the winners' (602), but it neither trades nor holds the outer spots.

## Sight gaps (all games)
- **Inferable, not inferred:** the enemy army size at 2:00-4:00 from the clock, the lab type and BARb's income.
  Anarvā reads the unseen as 0.
- **In sight or radar only:** raiders walking into (2480,2880) and (2032,3360). Radar came late (161-217 s, or never in
  swe206/208/209 before the stop).
- **Hidden from players too:** BARb's energy bank (stalling at 0-14 in swe206, swe208 and swe210).
- **No new script-blind fact** in this batch.
