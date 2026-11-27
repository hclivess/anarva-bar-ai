# Spectator summary: swe221-225 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Per-game notes: [swe221](swe221.md), [swe222](swe222.md), [swe223](swe223.md), [swe224](swe224.md), [swe225](swe225.md).
Previous batch: [swe216-220](swe216-220-summary.md). Winners' yardstick: `runs/vs_winners_221-225.txt` (106 1v1 winners
in `runs/replays.db`).

Changes under test (core only; the opening script is the same as swe216-220):
1. `[ANV-BPVAL]`: the metal rate build power can put through is capped by spare energy, `income - max(pull, demand incl.
   plants' draw)`, divided by the factories' energy per metal;
2. energy price: the "metal floats -> pE = factory metal/energy (0.0692)" term is dropped while energy would overflow
   within one job window.

## Mechanism verdicts

### (1) BPVAL energy cap: acts as meant while energy is short; too hard once the bank is full
- No nano was picked or built in any game:

  | game | BPVAL lines | gain | V |
  |---|---|---|---|
  | swe222 | 114 s, 124 s | 0.0 | -588, -616 |
  | swe224 | 126 s on | 0.0 | ... |
  | swe225 | 126 s | 0.0 | -578 |
  | swe221, swe223 | second lab only | 0.0 | |

  The nano shows as `armnanotc=1e12` in the Construction Vehicle's candidates, or does not show at all.
- swe216/218/220 had picked it at 113-127 s with E 37-372 and gain 2.8-4.4. That is fixed.
- **Too hard in swe224.** From 183 s the energy bank was full (1490-1500/1500, 1536/1550 at 4:00), the real pull was
  51-145 against income 160-170, and the gain stayed 0.0.
  - The cause is `demand = planned 170-182 incl. plantDraw 83` (the lab's full-production draw) against income 170
    (EDEMAND f=6068).
  - A full bank shows the plan is not drawing that energy. The cap should count the energy that would overflow as spare
    (bank at cap, or bank / time to full).
  - The first non-zero value was at 235 s (V -132).
- Energy dry spells still come after the lab, without a nano:
  - 133 s at bank 4 (221);
  - 133 s and 141 s at banks 17-20 (223);
  - 125 s at bank 57 (224);
  - 122 s at bank 42 (225).

  The lab (72 E/s) plus one Construction Vehicle runs on 70-80 E/s from 2 solars. That is the opening, not change (1).

### (2) Energy price at a full bank: acts in part; untested in 4 of 5 games
- Four games stopped at 2:00 with no pick at an energy bank of 90% or more. Their picks start at ~82 s, when the
  commander leaves the opening script, and the bank was under 90% from then on.
- swe224: **124 of 162 full-bank picks at pE 0.0143, 38 at 0.0692.**

  | batch | full-bank picks at 0.0692 |
  |---|---|
  | swe216-220 | 17/28, 59/59, 47/64, 64/87, 17/27 |
  | swe224 | **38/162** |

  The 38 fall in two windows:
  - 97-102 s, bank 93-97% but draining (pull 78 > income 70): right.
  - **185-213 s, bank 99.9%, real pull 15-82 vs income 160-170, ePlanned 175-182**: wrong. The overflow test uses the
    same planned demand (with plantDraw) as change (1).
- **New: pE stays at 0.0692 with an empty bank.** Examples:
  - swe221 f=3715-3745: E 19, 13, 1 of 1250;
  - 223 and 225 likewise.

  When energy is dry, "metal floats" is wrong as an energy price. The shortfall (stalled-income) price should apply.
- **Solar over extractor at full energy and low metal: once.** swe224 f=6425 (214 s): E 1402/1500, M 192,
  `armsolar=57 armllt=74 armmex=1303`. The solar was built at 229 s into a bank that was full at 4:00.
  - The extractor lost on the commander's travel: the near spots were taken, and the next were 1066-1187 out.
  - The solar's yield into a full bank was still valued above zero.

## Per game

| game | BARb lab | stop | reason | m_inc ours/BARb | army ours/BARb | lab | lab's 1st unit | mex 1:00/2:00 | e_inc 1:00/2:00 | m bank 1:00 | nano | energy dry |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 221 | corvp | 2:00 | army+bld 1266/1501 | 8.9/6.6 | 31/146 | 81 s | Rover | 2/3 | 50/70 | 866 | no | 133 s (4) |
| 222 | ? (no contact) | 2:00 | army+bld 1371/1675 | 8.9/8.9 | 31/120 | 81 s | **Construction Vehicle** | 2/3 | 50/**100** | 885 | no (V -588/-616) | none |
| 223 | corlab | 2:00 | army+bld 1266/1546 | 8.9/8.9 | 31/86 | 82 s | Rover | 2/3 | 50/70 | 870 | no | 133 s, 141 s |
| 224 | corlab | **4:00** | **damage share 0.07/0.93** | 13.5/13.5 | **691/301** | 84 s | Rover | 2/3 (5 at 3-4 min) | 50/70 (140, 190) | 906 | no (gain 0 at full E) | 125 s; then full from 183 s |
| 225 | corvp | 2:00 | army+bld 1266/1551 | 8.9/6.6 | 31/146 | 82 s | Rover | 2/3 | 50/70 | 880 | no (V -578) | 122 s |

### Opening (all five, ±3 s)
- Start (1408,2800): forward 0.86, 3rd-nearest spot 638.
- The build: mex 13 s, mex 32 s, solar 43 s, solar 60 s, armvp ordered 60-63 s and done 81-84 s, then Rover 91 s,
  mex ~98 s, Construction Vehicle ~120 s, mex ~125 s.
- `best first: armsolar -63..-65`.
- Energy waste 44/s at 1:00 in 222, 223 and 225 (bank 1050/1050).

### Commander ([ANV-MEXEXEC] after 55 s)
- 221, 222, 223, 225: spot 50 at 407-438 (82-85 s), then spot 43 at **790-792** (99-100 s); 222 is the exception,
  where the Construction Vehicle took spot 43.
- 224: spot 28 at **780** (85 s), then spot 30 at 304.
- Distance from base at 2:00: 633-784.

### Army idle while stronger
- swe224 only, 3:00 and 4:00: army 251 then 691 against enemyArmyKnown 43, a real 172 then 301. Ratio 11.0 at 4:00.
- Seven Flashes stood at forward 0.11 while one or two Grunts hit our Construction Vehicle (251 taken) and killed an
  extractor being built, 1074 from base.
- Dealt 30, killed 0 in four minutes.

## vs winners (`runs/vs_winners_221-225.txt`)
| measure | ours (med) | winners (med) | gap (spreads) |
|---|---|---|---|
| 2:00 builders | 1 | 3 | **2.00** |
| 1:00 e_inc | 50 | 78 | 1.65 |
| 3:00 builders | 2 | 5 | 1.50 |
| 2:00 e_inc | 70 | 164 | 1.47 |
| 2:00 m_bank | 490 | 245 | 1.28 |
| lab_s | 82 | 64 | 1.15 |
| 1:00 m_bank | 880 | 557 | 1.15 |
| 4:00 m_inc | 13.5 | 19.1 | 1.10 |

- mex_before_lab 2 vs 3, energy_before_lab 2 vs 3.
- 4:00 mex 5 vs 9.
- 3:00 army 251 vs 364; 4:00 army 691 vs 602.

check_game's top gap is the same in all five: minute 1 factories 0 vs 0.9 (-3.7 spreads), then energy -1.9 and
extractors -1.2 at minute 1, and constructors -1.4 at minute 2.

## Sight gaps
- At 2:00 the enemy army reads 0 in 4 of 5 games against a real 86-146. In 225 the Rover saw a corgator: 120 of 146.
  - The army is **inferable** by a player from the clock, the lab type (seen when the Rover dies, 123-129 s) and the
    income shown.
  - At 3-4 min (224) it stays at 43 against 172-301, and that drives the idle army.
- BARb's energy bank (0-87 at 2:00 in 223/224/225) is **hidden from players too**.
- Towers (defM 90-180) are in radar/LOS only. Our first radar came at 213 s (224); there was none in the others by the
  stop.
- No new script-blind fact.

## Top issues, ranked
1. **The opening is unchanged and is what loses the 2:00 swing in 4 of 5 games.**
   - The lab is at 82 s on 2 extractors + 2 solars, with 870-906 metal idle at 1:00 and energy wasted at 1:00.
   - There is 1 builder at 2:00 against the winners' 3 (top vs-winners gap, 2.0 spreads). The lab's first unit is a
     Rover; only swe222 made the Construction Vehicle first, and it is the only game with e_inc 100 at 2:00 and no
     dry spell.
   - This is issue #1 of swe216-220, still open. Design start + extractors + energy + lab + first constructors as one
     plan.
2. **The planned energy demand (with the lab's plantDraw) is used as if it were the draw.** It now blocks both changes
   once energy is full:
   - BPVAL gain 0 at a 99.9% bank (224, 183-235 s);
   - pE 0.0692 at a 99.9% bank (224, 185-213 s).

   Use the bank's trend (time to full or empty at the real pull) for "would overflow" and for spare energy.
3. **pE 0.0692 on an empty energy bank** (221/223/225, E 1-60). The metal-floats price ignores the energy shortage. When
   energy is short, the shortfall price should win.
4. **Enemy army underestimated, so the army idles while stronger** (224: ratio 11.0, real ratio ~2.3; dealt 30, took 390,
   swing on damage share). This is issue #4 of swe216-220. Raiders on our expansion go unanswered.
5. **Extractors stall at 5 from 2:41 to 4:00** (winners 9). The commander's far trips are 780-792 after 55 s, and the
   Construction Vehicles' at 1066-1187. A solar won over a far extractor at a full bank (224, 214 s).
