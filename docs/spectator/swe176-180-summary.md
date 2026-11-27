# Spectator summary: swe176-180 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code: ac05afb (opener sim walks to build reach, plant placed where the commander stands, simulated bank capped at storage;
pickets priced marginally and join home fights) + 083cd6d (home value is the group's marginal). Line refs are to brain.as at
ac05afb. Per-game notes: [swe176](swe176.md), [swe177](swe177.md), [swe178](swe178.md), [swe179](swe179.md), [swe180](swe180.md).

## Stops
| run | stop | stat | BARb lab | our lab built | mex 2:00 | army 3:00 |
|---|---|---|---|---|---|---|
| swe176 | 2:00 | army+buildings 1225 vs 1546 | bot lab | 95 s | 2 / 3 | - |
| swe177 | 3:00 | army 54 vs 240 (our m_inc led 11.2 vs 8.9) | vehicle plant | 96 s | 2 / 2 | 54 / 240 |
| swe178 | 3:00 | metal income 6.6 vs 12.3 (energy stall) | bot lab | 95 s | 2 / 3 | 129 / 452 |
| swe179 | 2:00 | army+buildings 1356 vs 1546 | bot lab | 83 s | 3 / 3 | - |
| swe180 | 3:00 | army 183 vs 386 | vehicle plant | 85 s | 3 / 2 | 183 / 386 |

Previous batch (swe171-175): stops at 3:00 x4 and 4:00, lab (vehicle plant) at 59 s in all five. This batch stops earlier
(two at 2:00). No `ERR  :` line in any game.

## Mechanism verdicts
1. **Opener simulator - acted, made the opener worse.** Every game: start moved to (1296,3776) (candidate value 28048 in swe175
   -> 47917 with walking to reach), lab switched to the bot lab, order **M E E M E L**, lab built **83-96 s** (swe171-175: M E M L,
   59 s; winners lab 56/64/72 s, MMMEE). Energy before the lab now matches the winners (3), extractors before it don't (2 vs 3).
   The `steps` trace works and shows short walks (`armlab[w5..w10 b16]`), but the lab waited for income to cover its draw.
2. **Marginal home value - acts.** Home reads 33-819 for 1-5 Pawns (swe166: 11731 for 24 Flashes); the 2nd defender adds less
   than the 1st (`home 371 ... 1 fighters` -> `home 73 ... 2 fighters`, swe177). It spikes to 3534-36219 after a loss (problem 2).
3. **Pickets join - acted twice.** swe178: after the extractor had died (`skip ... gain 0` x6 before it); swe180: 4 s before the
   extractor died, fight won (Incisor 120 M killed, no Pawn lost) but the extractor and a solar died anyway. The home raid was
   fought by combined units in both; extractors near our army still died in both (swe178 195 s, swe180 180 s).

## Top problems (ranked)
1. **The bank cap turns the lab's gap test into "income first"** - lab 83-96 s, 2 extractors at 2:00, army 0-21 at 2:00.
   `Apply` (brain.as:4735-4736) does `s.E = AiMin(capE, s.E + s.eInc * dur) - o.def.costE`: all walk+build inflow capped, then
   the whole cost taken. In the game the cost drains during the build, so only the walk's inflow overflows. At 24 s and 37 s the
   planned lab was the vehicle plant (`armvp=10151`, `armvp=11197`), energy cost 1550 > store 1100: the sim's bank after it is
   1100 - 1550 = -450, so `carried` (brain.as:5183-5184) fails on a 2 E/s gap (`t=37s ... energy 70/s short of 72`). swe175,
   before the cap: carried with a 22 E/s gap, lab 59 s. The comment at brain.as:5182 records the same failure ("a strict 'income
   first' held the lab all game", swe23). Fix: cap the bank only over the walk and any wait (when nothing is spent); during
   the build, run the bank as inflow minus the cost's drain rate and cap that path, so a cost above the store is paid from income.
2. **`SpotRaids`' measured raid rate explodes right after a loss.** brain.as:423-424: `since = AiMax(1, tNow - lossT[0])`,
   `measured = nNear / since * Hr`. One loss 1 s ago reads as one raid per second over the whole horizon (~530 s). swe178:
   `stay home ... home 21509 (3.0 raiders due, 4 fighters)`, picket `= 36219 > its value in the army 0`; swe180: picket `losses
   there 0 over 183 s ... = 27042` 3 s after the loss, home 3534. Every value built on `DefenceGainOf` (Command's home, the
   plant's fighter value, pickets) is inflated for tens of seconds after a first loss. The rate's window should be the time
   raids could have happened (since the first raid could arrive, `Opening::raidArrive`), not the time since the first loss.
3. **A parity fight at our own extractor reads as `gain 0`.** swe178 f=5700-5850: `skip enemy 29241 at (1354,3300) value 780 ...
   strength 1.1 vs defence 1.1 (trade 1.00) gain 0` six times while a Grunt killed the extractor (dead f=5863). `FightGain`
   (brain.as:5803-5816) below/at parity returns `defMetal * k^2 - metal`: at k=1 exactly 0, and the `value` argument (the target
   and what it is killing) is not used at all in that branch. A defence fight should count what the raider destroys if left
   alone (the extractor's metal + yield until rebuilt, `MexPorc::RaidLoss`) on top of the trade.
4. **Units in reach not firing in the home fight.** swe180 f=5370-5460: `[ANV-MICRO] contact=1 ... fired=0 ... idleInRange=1` four
   samples running while 2 Pawns engaged one Incisor; check_game `micro: more units idle with a target in reach than firing:
   minutes 3`. The kill took 17 s; extractor and solar died meanwhile.
5. **Start with a far 2nd extractor.** `start (chosen): ... 3rd-nearest spot 774 (winners 188-381)` in all five; the start plan
   itself walks `armmex[w22 b6]`. The walk change raised this candidate's value 28048 -> 47917; worth re-reading the start value
   once problem 1 is fixed (the start's plan and the live opener should agree).
6. **Energy after the lab.** swe178 built no plant between 95 s and 3:00 (`energy=STALL 171.8/s short`, e 0/1350, extractors
   need 3 E/s each, `upkeepE=3.0`): 4 extractors at m_inc 6.6. swe180 also stalled at 3:00 (20.1/s short).
7. **Logs.** `stay home: raid spot ... worth 221 <= home 70` (brain.as:6271) prints `cv` but the test (6270) is
   `FightGain(cv, ...)`; print the gain. The lab pick flips vehicle plant / bot lab on 1-2% (`armlab=7299 armvp=7196`).

## vs_winners (`python tools/vs_winners.py runs/swe176 ... runs/swe180`)
```
measure                ours q1/med/q3         winners q1/med/q3
mex_before_lab         2/2/2                  2/3/3
energy_before_lab      3/3/3                  2/3/4
lab_s                  85/95/95               56/64/72
first_armed_s          111.1/121.767/121.767  76/96/120
2:00 builders          1/1/2                  3.0/3.0/4.0
3:00 army              54/129/183             234.0/364.0/430.0
largest gaps (|ours - winners| / winners spread):
  2:00 builders      ours 1        winners 3.0      gap 2.00
  lab_s              ours 95       winners 63.6     gap 1.96
  3:00 army          ours 129      winners 364.0    gap 1.20
  2:00 m_inc         ours 6.6      winners 8.0      gap 1.17
  2:00 e_inc         ours 90       winners 164.0    gap 1.16
  2:00 m_bank        ours 450      winners 245.0    gap 1.07
  1:00 m_inc         ours 6.6      winners 7.7      gap 1.00
  mex_before_lab     ours 2        winners 3.0      gap 1.00
```
The top two gaps (constructors at 2:00, lab time) are both problem 1: the lab stands 30 s late, so its constructors do too.
swe171-175's top gap was 4:00 m_bank (581 vs 116); this batch's banks are high too (1:00 m_bank 810 vs 557).

## Sight gaps (all five)
- Before ~2:10 Anarvā sees nothing of BARb (`seen: none`, `enemyArmyKnown=0`) while BARb has its lab and 86-146 M of raiders: not in
  sight, inferable from the clock - the opener's own model knows (`earliest raid: corak from corlab at 117-121 s`), Command doesn't.
- At 3:00 known army 120-240 vs truth 240-452; `theirs seen` 1-2 extractors vs 5; BARb's tower (defM 90, swe177/180) seen only in
  swe177. Army and extractor counts are inferable from BARb's income (shown in the score) x time.
- The Tick (first scout) leaves at 117-129 s and dies at 145-176 s; nothing rescouts before the stop.
