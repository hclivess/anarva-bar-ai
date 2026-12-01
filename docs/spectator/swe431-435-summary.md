# Batch swe431-435: summary - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

The changes: (1) wreck reclaim priced by the delay of the constructor's job (rate x detour + risk), (2) ground aim for ballistic
shooters (#130). Every game had a spectator and the swing stop (damage share now in metal, with an exchange floor of a tenth of
the smaller side's holdings). No `ERR  :`, no crash, no lab death in any game.

## Results
| game | BARb lab | result | at the stop: m_inc | army | army+bldg | damage share | verdict |
|---|---|---|---|---|---|---|---|
| swe431 | bots | **WIN 6:41** (their commander died at their base) | 30.6 / dead | 1488 / 239 at 6:00 | - | 0.20 at 5:00-6:00 (not stopped: exchange 551 < floor 568) | win |
| swe432 | bots | SWING 5:00 | 22.7 / 22.7 | 911 / 368 | 4806 / 4128 | 0.29 | false on stocks, real on raids |
| swe433 | vehicles | SWING 6:00 | 24.9 / 22.7 | 1461 / 1070 | 5396 / 5380 | 0.35 | half real (even stocks; Incisors + all constructors on reclaim) |
| swe434 | bots | SWING 5:00 | 22.7 / 20.4 | 770 / 258 | 4065 / 3408 | 0.24 | false on stocks, real on raids |
| swe435 | bots | SWING 5:00 | 20.4 / 15.8 | 801 / 86 | 4501 / 4006 | 0.21 | false on stocks, real on raids |

1 win, 4 stops. In every stopped game we led on army (1.4x-9.3x) and on army+buildings (0 to +19%) and lost the damage share to
1-2 raiders killing extractors, radars and solars, and hurting constructors, that our 1-unit ops didn't stop.

## Do the changes act?
### 1. Wreck reclaim priced by the delay - acts (44 orders vs 0-1 per game before), but with two faults
| game | `wreck field` orders | at home, right | double-claims (builders on one field) | bad detours |
|---|---|---|---|---|
| swe431 | 14 | 3 (25-30 metal) | **7 on 1430, 4 on 423** (f=11730-11850, their base) | 166-247-s walks, risk 0-1 beside their commander |
| swe432 | 4 | 2 | 2 on 36 | 66 metal, 55 s to a Blitz wreck, risk 0 (f=7680) |
| swe433 | 16 | 4 on one 72 field | **4 on 72; 6 on 123** (f=10500-11220); 2 on 81 | 81 metal where a constructor died 4-7 s before (f=10290, f=10380; death f=10187); **`reclaim:7` at 6:00** |
| swe434 | 3 | 2 | 2 on 30 (Grunt still there) | none |
| swe435 | 7 | 4 | 2 on 30 | 30 metal 217 from their commander (f=8430-8520) |

- The price works where it is weighed: 22 `[ANV-RECL]` lines, every far field at their base (7-144 metal, detour 184-227 s) was
  kept off, and small home fields (30 metal, 4-28 s) were taken. swe434 shows the first non-zero risk (7-8).
- **Fault 1: the metal claimed by builders already on the way is not taken off the field**, so every round the next builder sees
  it whole: up to 7 constructors on one field (swe431), all 7 on reclaim at 6:00 in swe433 (metal pull 5.9 of income 25.4,
  energy waste 223/s).
- **Fault 2: risk reads 0-1 at wrecks made by a raider seconds earlier** (swe433 f=10290, f=10500; swe435 f=8430).
- Metal back: about 55-470 per game, much of the late orders never collected.

### 2. Ground aim (#130) - hardly acts
| game | aims | engine's aim kept | judged / hit |
|---|---|---|---|
| swe431 | 2 | 24 | 2 / 1 |
| swe432 | 9 | 32 | 9 / 7 |
| swe433 | 5 | 105 | 2 / 2 |
| swe434 | 2 | 30 | 2 / 1 |
| swe435 | 1 | 44 | 1 / 0 |
| **total** | **19** | **235** | **16 / 11 (69 %)** |

- 19 of 254 shots in contact were ground-aimed (7.5 %). They hit 69 % of the time. After one miss our measured hit (0.5 or
  0) is under the engine's expected hit, and the engine's aim is kept for the rest of the game (swe431, swe434, swe435). The kept
  count doesn't say whether it was the hit comparison or an out-of-range intercept.
- **No aim was given while a unit was retreating or kiting** (`kited=0` in every game; moved units are skipped).
- The aim line is per minute and not flushed at the end: the fight that won swe431 (6:18-6:34) has no aim numbers.
- Damage share at the swing: **0.29, 0.35, 0.24, 0.21** (0.20 in the win) against 0.18-0.36 in swe426-430. **No change**: the
  share is lost to raiders on buildings and constructors, not in shooting. Blitz trades were 0.88-2.31.

### CPU
Max per update after start-up: 64.5 (swe431, 5:00), 33.3, **41.9** (swe433, 6:00), 29.2, 33.8 ms against the 33.3-ms budget;
start-up 238-387 ms. Means 0.3-0.8 ms.

## Top 3 problems
1. **One-unit answers to lone raiders on our extractors** (all five games; most of the damage share lost):
   - swe435 f=5700 `op enemy 31188 ... units 1`, engage with 2, and the extractor (656,5392) had already died; (576,4608) died
     f=6780 with it on; (1408,2800) died f=6690 with no op.
   - swe434 3:17 op units 1 (extractor (2032,3360) died 3:22); f=7650 two raids recalled to answer one Grunt with 1 unit, and the
     rebuilt extractor died the same second.
   - swe432 3:17 op on Grunt 15061 with 1 unit while an extractor, a solar and the radar died (3:17-3:29); swe431 3:50 and 4:06.
   - swe433: an Incisor killed a constructor (f=10187), a solar (f=10476) and an extractor (f=10659) with a 7-10-unit op on it.
2. **Reclaim takes every constructor to one field and into raided ground** (fault 1 and fault 2 above): swe433 f=10500-11220 six
   constructors to (1784,1832) while Incisor 26530 killed the extractor 150 away (f=10659); swe433 f=10290/10380 two to where a
   constructor died at f=10187; swe431 f=11850 seven to the 1430 field beside their commander.
3. **The army is never one squad and is held back by an inflated threat**: `[ANV-SQUAD] sizes=1,1,1,...` in swe432, swe434 and
   swe435 at 4:00-5:15; raid spots of 1 unit pulled back (swe434 f=9030 four in one second; swe435 4:41); swe435 5:00 `hold at
   (1184,1776)` with 801 against 86. H (held to) ran **1.9x-9.8x over the truth** (swe435 5:00: 840 vs 86; swe431 6:00: 1322 vs
   239), because H follows our own fighter share and BARb spent on 8-14 constructors and towers.

Also: `[ANV-TRADE]` counts overkill (swe435 Blitz "got 42134" from a D-gun); 2:00-3:00 metal stall in every game; one lab in
every game until 5:00-6:00 with 700+ banked.

## Sight gaps (batch)
- **Their spending split** (b, inferable): BARb made 8-14 constructors and 270-630 of towers with an army of 86-368. A player
  who has fought only 1-2 Grunts knows their army is small; H multiplies their lab ceiling by our fighter share and overshoots
  1.9x-9.8x. The constructors themselves are hidden (c), the towers are in sight once a raid arrives (a) but are not counted.
- **Seen enemies are forgotten** (b): `seen 0` at 4:00-5:00 in swe434 and swe435 right after fights with Grunts at our extractors.
- Their income set stays `8.0 dark of 8` all game (b).
- In swe433 (vehicles) H was close (1246 vs 1070 at 6:00) and Levelers were seen (a).

## vs_winners (end of runs/batch431.log)
largest gaps (|ours - winners| / winners spread):
| when | measure | ours | winners | gap |
|---|---|---|---|---|
| 1:00 | e_inc | 50 | 78.0 | 1.65 |
| 2:00 | m_bank | 12 | 245.0 | 1.22 |
| 2:00 | m_inc | 6.6 | 8.0 | 1.17 |
| 1:00 | m_inc | 6.6 | 7.7 | 1.00 |
| opener | mex_before_lab | 2 | 3.0 | 1.00 |
| opener | energy_before_lab | 1 | 3.0 | 1.00 |
| 2:00 | mex | 2 | 3.0 | 1.00 |
| 2:00 | builders | 2 | 3.0 | 1.00 |

The top gap is unchanged from swe426-430: energy at 1:00 (50 vs 78) and the opener (2 extractors and 1 energy before the lab vs
3 and 3). Neither change touches the opener.
