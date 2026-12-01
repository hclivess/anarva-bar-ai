# Spectator summary: swe298-302 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

The code: the swe293-297 pickets and ledger term, plus:
- (a) a raid/op target on their half counts their unseen army (`unseenArmy * there`) whether it is a spot or a seen unit;
- (b) the stay-home "raiders due" is at least `Production::RaidExists(t) / Opening::raidStrength`.

Notes: [swe298](swe298.md), [swe299](swe299.md), [swe300](swe300.md), [swe301](swe301.md), [swe302](swe302.md).

No script error and no crash in any game; the only stacktrace is the load-time `Stacktrace (load)` at f=-1.

## Results
| game | stop | stat at the stop | m_inc ours/BARb | army ours/BARb | extractors ours/BARb | lost before the stop |
|---|---|---|---|---|---|---|
| swe298 | 3:00 | metal income 11.2 / 13.5 | 11.2 / 13.5 | 361 / 172 | 4 / 5 | Rover, (1376,5344) 173 s, (2480,2880) 177 s |
| swe299 | 3:00 | kill share 0.00 (one Rover) | **15.8 / 6.6** | 440 / 129 | 6 / 4 | Rover; (2480,2880) at 194 s, after the sample |
| swe300 | 4:00 | damage 0.15 (738 / 4252) | 11.2 / 18.1 | 550 / 215 | 4 / 7 | 2 Rovers, (1376,5344) 173 s, radar, constructor, (2032,3360) - one Grunt in the base |
| swe301 | 4:00 | damage 0.32 (739 / 1593) | 13.5 / 15.8 | 581 / 387 | 5 / 6 | Rover, (1376,5344) 176 s, a frame 217 s, (2480,2880) 224 s |
| swe302 | 3:00 | damage 0.36 (56 / 101) | **15.8 / 11.2** | 330 / 215 | 6 / 4 | Rover only |

Against the earlier batches (same map, same factions):
| batch | stops | extractors at the stop (ours) | incomes at the stop (ours/BARb) | armies at the stop |
|---|---|---|---|---|
| swe288-292 | 3:00, 3:00, 3:00, 3:00, 5:00 | 5, 6, 5, 6, 5 (BARb 5, 4, 5, 4, 7) | 13.5/13.5, 15.8/11.2, 13.5/13.5, 15.8/11.2, 13.5/18.1 | 220/172, 220/172, 186/386, 220/215, 990/430 |
| swe293-297 | 3:00, 5:00, 3:00, 4:00, 5:00 | 5, 6, 6, 7, 8 (BARb 4, 7, 3, 6, 9) | 13.5/8.9, 15.8/18.1, 15.8/8.9, 22.0/15.8, 20.4/22.7 | 330/258, 942/820, 220/386, 581/746, 1131/600 |
| **swe298-302** | 3:00, 3:00, 4:00, 4:00, 3:00 | 4, 6, 4, 5, 6 (BARb 5, 4, 7, 6, 4) | 11.2/13.5, 15.8/6.6, 11.2/18.1, 13.5/15.8, 15.8/11.2 | 361/172, 440/129, 550/215, 581/387, 330/215 |

- Mean stop time: 3:24 (swe298-302), 3:36 (swe293-297), 3:24 (swe288-292).
- **The army led at the stop in all 5 games** (1.5-3.4x); the income led in 2 of 5.
- **Two stops are on tiny totals while we led everything else**:
  - swe299: kill share on one scout Rover, with income 15.8 vs 6.6 and army 440 vs 129;
  - swe302: damage share on 157 damage in total.

  The swing rule reads one lost scout as "outplayed". This is worth a look in `tools/swing.py`: a share of a total smaller
  than one unit's cost says nothing.
- Every game is still a loss by the swing rule.

`vs_winners.py` over the batch (`runs/vs_winners_298-302.txt`). The largest gaps:
- energy income at 1:00: 50 vs 78 (gap 1.65);
- **metal income at 4:00: 12.35 vs 19.1 (1.32)**;
- metal income at 2:00: 6.6 vs 8.0 (1.17);
- **extractors at 4:00: 4.5 vs 9 (1.12)**;
- extractors and energy before the lab: 2 vs 3 and 1 vs 3;
- constructors at 3:00: 3 vs 5.

## Did the changes act?
- **(a) Acted once, with no outcome to judge.** Only one op went for a target on their half, in swe301 at 242 s, after
  the 4:00 sample: `op enemy 23854 at (5664,768) value 4342 defence 6.5 strength 9.8 units 5`. That is 6.5 where swe294's
  op read 1.1. BARb had 8 Grunts (armyM 344, ~8.8 at 1.1 each) plus the commander. The game closed 3 s later.
  - The other far-side op was swe302's 1-Flash raid at 119 s, which read `defence 1.1`. This early, `unseenArmy` (our
    power 110 minus known 43) times `there` adds nearly nothing.
  - No deep op lost metal in this batch, but no game reached the 4:00-5:00 window where swe294's did.
- **(b) Acts, but the number is 3-10x too high.** "Raiders due" read:
  - `10.1-12.4` at 141-159 s (swe298-301);
  - `6.5-7.3` at 111-118 s (swe302).

  BARb had 1-3 Grunts then (armyM 43-129 at 2:00, 172 at 3:00).
  - `RaidExists = ((t - t0) x min(lab rate, OUR income / raider cost) + 1) x raidStrength` assumes all their income goes
    into raiders from the lab's first unit, about one Grunt per 6.5 s. BARb made one per ~25-30 s: it also built
    constructors, extractors and energy, and was energy-stalled at 2:00 in 4 of 5 games (`e=1..135`).
  - Because of the overcount, all far raids were refused in swe298-301.
  - **The home value still jumps** `284, 718, 898, 565, 195, 336, 909, 409` from one second to the next (swe302,
    f=3330-3540). The raid left on a low at 119 s and was reinforced twice while a Grunt walked to 190 from (2480,2880).
    It was recalled at 183 s, having dealt 0 damage in 64 s.
- **The same overcount sits in the pickets' ledger term `eL`** (since swe293). A raid modelled at 7-12 Grunts beats any
  Flash post, so `PicketHolds` is 0 and the ledger term never posts. There were 0, 1, 0, 0 and 1 pickets, both posts after
  measured losses.
- **The far extractors still die in the window**:
  - (1376,5344) at 173, 173 and 176 s;
  - (2480,2880) at 177, 194 and 224 s.
- **The army answers as a group, 1-11 s late**, and the chases end "target gone" with one Grunt killed or none:
  - swe300: 3 Flashes chased Grunt 8470 for 41 s to (292,4402), 2000 out. Meanwhile Grunt 21675 killed the radar, a
    constructor and the hold-point extractor in our base (193-229 s). The op on that Grunt then killed nothing:
    `idleInRange=1 fired=0` in most lines at f=6420-6630.
- **Squads:**
  - 2-3 squads of 1-2 Flashes in every game at 180 s;
  - swe301 at 240 s: `units=6 squads=5 sizes=2,1,1,1,1`.
- **Ratio:** `enemyArmyKnown` forgets units out of sight. swe301 at 4:00 read `enemyArmyKnown=0 ratio=1.0` with 8 Grunts
  alive.
- **Attack/raid while leading:** `attack=0 raid=0` in 4 of 5 games at ratio 2.1-7.1; the one raid (swe302) killed nothing.
- **Builder loops and CPU:** 0-2 `picks again`, no loop. CPU mean 0.45-0.82 ms, max 36-66 ms.

## Main finding for the next change
**One enemy-army estimate that is right in size.** The new "raiders due" and the ledger term share `RaidExists`, which
reads 7-12 Grunts where BARb has 1-3. Its rate is our whole income turned into raiders.
- **What a player does:** a player counts the lab's output from the clock *and* from what the enemy is visibly
  spending on: extractors and constructors seen, the income shown, and the Grunts already met.
- **The fix:** scale the rate by the share of their spending that goes to the army, taken from the live game, e.g. their
  seen army against the model at each sighting. That gives:
  - pickets that can pay against the true 2-4 Grunts (a Flash beats a Grunt one on one);
  - a stay-home value that does not flip 195-909 between seconds.
- **The same estimate should replace `enemyArmyKnown`** (0 with 8 Grunts alive in swe301), so that a 1.5-3.4x army lead
  converts into attacks.

Separately, the 4:00 income and extractor gaps (12.35 vs 19.1, 4.5 vs 9) stay the winners' top economic gap.
