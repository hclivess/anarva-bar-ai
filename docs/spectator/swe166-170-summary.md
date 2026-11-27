# Spectator summary: swe166-170 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Changes under test: (1) joint attack (#124): an attack task counts the power of other attack tasks free or going for the same
enemy group (`[ANV-JOIN]`); (2) the opener's plan value charges the time an energy shortfall slows the lab.
Per-game notes: [swe166](swe166.md), [swe167](swe167.md), [swe168](swe168.md), [swe169](swe169.md), [swe170](swe170.md).
No `ERR  :` line in any game. Start (1216, 3408) and the opener (extractor, solar, extractor, vehicle plant ordered 38-39 s, up
59-61 s) are identical in all five and to swe161-165. BARb vehicle plant in 4, bot lab in swe167.

| game | stop | stat (ours vs BARb) | mex 2:00 | mex 3:00 | m_inc 3:00 | army 2:00 | army 3:00 | e bank 2:00 | kills | JOIN lines | stay home |
|---|---|---|---|---|---|---|---|---|---|---|---|
| swe166 | **6:00** | metal income 18.1 vs 22.7 | 2 / 2 | 3 / 4 | 8.9 / 8.9 | 31 / 26 | 220 / 386 | **0** | 2 (army 1582 vs 1210 at 6:00) | 0 | 802 |
| swe167 | 3:00 | metal income 8.9 vs 11.2 | 2 / 3 | 3 / 4 | 8.9 / 11.2 | 31 / 86 | 220 / 172 | **1** | 0 | 0 | 0 |
| swe168 | 3:00 | army 282 vs 386 | 2 / 2 | 4 / 5 | 10.0 / 11.2 | 31 / 146 | 282 / 386 | 614 (0 at 3:00) | 0 | 0 | 166 |
| swe169 | 3:00 | metal income 8.9 vs 15.8 | 2 / 3 | **3 / 6** | 8.9 / 15.8 | 31 / 120 | 251 / 240 | **0** | 0 | 0 | 33 |
| swe170 | 3:00 | army 220 vs 386 | 2 / 2 | 3 / 4 | 8.9 / 11.2 | 31 / 146 | 220 / 386 | 24 | 0 | 0 | 29 |

## Did the changes act?
- **Joint attack: never ran.** 0 `[ANV-JOIN]` in 5 games; `[ANV-CHECK]` reads `attack=0` at every minute of every game
  (swe166 `t=6m army=1582 ratio=3.2 moving=11/23 attack=0 raid=0 defend=0 none=23`). The join is computed only in
  `CAttackTask::FindTarget` (ref/circuitai/src/circuit/task/fighter/AttackTask.cpp ~283-372). Our fighters (Flash, Rover) are raider
  role and the army is run by the script's Command ops (brain.as `namespace Command`, 5329-6409), so no unit is ever in an attack task.
  The split #124 targets is real, in Command: swe170 `skip enemy 1393 at (1379,3345) ... strength 1.7 vs defence 2.2` for 300 frames
  while the second Flash was on a cross-map raid (`f=5310 op raid spot at (7488,3728) ... units 1`); the Incisor killed the start
  extractor at 187 s. swe166 4:00: `op enemy ... units 1` -> `pull back` -> re-op with 2.
- **Opener energy charge: no change in behaviour.** All five built the same order with 1 solar before the lab; e_inc 50 at 1:00
  (winners 78, still the top gap at 1.65); energy bank 0-24 at 2:00 in 4 of 5. Only swe168 logged a plant-first plan (`best first:
  armsolar -98`). The charge (brain.as ~4598, `oneOff += labRate * short * dur / 2`) is applied to the lab-now plan and the
  extractor-first plan alike; no plan with 2-3 plants before the lab is compared, so the order can't change. The log says
  `50 E/s covers its production (... 72 E/s)` while it doesn't.

## Top problems, ranked
1. **Extractors and metal income** (3 of 5 stops on metal income): 3 vs 4-6 at 3:00 (winners 6), 6 vs 12 at 5:00 (gap 1.20);
   metal bank 0 at 3:00 in all five (`metal=STALL 4.7-23.7/s short`). BARb's 3rd extractor at 2:00 in 167/169.
2. **The army at home is valued as a sum**: Command's `home` = sum of `EcoPos::DefenceGain` over every picked unit
   (brain.as ~6189-6197), each valued as the only defender: `f=10920 ... worth 144 <= home 11731 (2.0 raiders due, 24 fighters)`.
   It needs the marginal gain of the units sent (home with them minus home without). That kept a 1582 vs 1210 army home in swe166.
3. **Units split across ops/pickets don't add up against a raider at home**: `Pickets()` removes picket units from `freeUnits` before
   targets are chosen (brain.as 5449, 5947), and a raid op's units only join if they arrive in time. The start extractor fell next to our
   army in swe168 (202 s) and swe170 (187 s).
4. **Energy before the lab**: one solar; bank 0 at 2:00 (see above).
5. **Late lab**: swe166 built 12 Rovers as fighters at falling value (234 -> 9 per metal) during a metal stall.
6. Smaller: `stay home ... home 0` (swe169) logs a raid not worth it as "stay home"; `[ANV-PICKET] ... = 135415 > ... 5169` (swe170)
   is ~100x the usual; the scout's `info` term present at f=1793/1821, absent at f=1805 (not explained by the f=1800 update).

## Sight gaps (all five)
- `enemyArmyKnown` follows only what is in sight now: 120 -> 0 -> 120 in swe166 while BARb's army went 386 -> 1210; our `ratio` 1.8-3.5
  vs a true 0.57-1.3. A player remembers what was seen and infers the rest from their lab time - inferable, missing.
- Their extractors: `1-2 theirs seen` vs 4-9; scouts died at their base edge at 109-137 s in 4 of 5 and were never replaced. Their
  income is shown to players in the score - inferable, missing.
- Their towers (defM 90 by 2:00 in 4 games) never logged.

## vs the 1v1 winners (`runs/vs_winners_166-170.txt`)
`1:00 e_inc 50 vs 78 (1.65)`, `5:00 mex 6 vs 12 (1.20)`, `2:00 m_inc 6.6 vs 8.0 (1.17)`, `5:00 m_inc 15.8 vs 24.8 (1.05)`,
`mex_before_lab 2 vs 3`, `energy_before_lab 1 vs 3`, `4:00 builders 3 vs 6`. 2:00 army 31 (winners 26/86/150); 4:00-5:00 army above
the winners' q3 (660, 1131; n 1).
