# Spectator summary: swe186-190 - Anarvā (Armada) vs BARb hard (Cortex), Comet Catcher Remake 1.8

Code 768acdc against the swe181-185 baseline (8ffb5e2). Two changes:
1. The unseen enemy army counts at a raid spot only for the part of the fight it can reach from their base, at their raider's
   speed (brain.as:6179-6182).
2. FightGain for the stronger side returns `max(value, defMetal) - metal*r*r` (5854-5862).

Per-game notes: [swe186](swe186.md), [swe187](swe187.md), [swe188](swe188.md), [swe189](swe189.md), [swe190](swe190.md).
Line refs are to brain.as at 768acdc.

## Stops
| run | stop | stat | BARb lab | our lab | energy stall | army 3:00 | m_inc 3:00 | mex 3:00 |
|---|---|---|---|---|---|---|---|---|
| swe186 | 3:00 | army 186 vs 386 | vehicle plant | 58 s | no | 186 / 386 | **15.8 / 11.2** | 6 / 5 |
| swe187 | 3:00 | metal income 8.9 vs 13.5 | bot lab | 58 s | 2:00 (111/s) | 220 / 258 | 8.9 / 13.5 | 3 / 5 |
| swe188 | 3:00 | metal income 10.0 vs 11.2 | bot lab | 58 s | 2:00, 3:00 | **361 / 215** | 10.0 / 11.2 | 4 / 4 |
| swe189 | **4:00** | damage share 0.25 (one Grunt: radar + extractor) | bot lab | 57 s | no | **361 / 172** | **18.1 / 13.5** | 7 / 5 |
| swe190 | 3:00 | army 124 vs 386 | vehicle plant | 58 s | 2:00 (e 1) | 124 / 386 | 8.9 / 13.5 | 3 / 5 |

The opener is identical in all five: start (1307,3328), M M E L, lab 57-58 s. No `ERR  :` line.

The results split by BARb's lab:
- **Against the vehicle plant** (swe186, swe190) our army was 186 and 124 vs 386, Rovers only.
- **Against the bot lab** our army was level or ahead (220/258, 361/215, 361/172). There the losses came from economy (energy
  stalls, 3 extractors) or from one raider.

## Mechanism verdicts
**Did raids go out more often?** Hardly.
- swe181-185: 2 raid ops in 5 games.
- swe186-190: **2 raid ops, both in swe188**:
  - f=4620 `op raid spot at (6800,752) value 110 defence 1.4 strength 1.6`, recalled at f=4710 to meet a Grunt;
  - f=4950 `op raid spot at (5664,768) value 41 defence 1.1 strength 1.8`, reinforced to 3 units.
- **What the raids killed and lost:** nothing either way by the stop (killed_m 0, lost only the Rover).
- `stay home` lines: 409 / 144 / 35 / ~70 / ~280.

**Change 1 (the unseen army only where it gets in time): inert.** `there = (t + tFight - tArr) / tFight` (6181), where t is our
whole walk from the army's centre and tArr is their raider's walk from their base. Every spot `!OnOurSide` is nearer their
base than our army, so tArr < t and `there` = 1 at every spot. The unseen army still counts whole.
- swe189 f=5550: defence **6.2** against strength 1.6, with only 2 Grunts seen (enemyMob 2.2).
- swe189 f=7500: `strength 3.2 vs defence 11.4`. The defence rises with our own army because the bound is
  `max(lastEnemySeen, OurPower())` (6137).
- The fraction can only bite when our squad is already near the spot. A player would instead place the unseen army at one
  place (their base or the front) and count how long it takes to reach the spot after the raid is seen.

**Change 2 (the win branch keeps the defenders' metal): acts, but almost never reached.**
- **No `stay home` line in the batch has strength > defence** (count 0 in all five; swe183 had 85). The rule passes.
- But that is because S < D everywhere, not because the stronger side now raids. The two swe188 raids are the only win-branch
  cases.

**Is a lone raider at our extractors attacked now? Yes, at once.**
- swe187 f=5700: `op enemy 14603 at (1417,3245) value 5475 defence 1.1 strength 1.6`.
- swe189 f=5640: `op enemy 7526 at (2214,3090) value 192 defence 1.1 strength 1.6`, reinforced to 5 units.
- **But in swe189 the chase failed:** `[ANV-FIGHT] ... ended after 44 s: target gone, metal sent 550 ... killed 43`. There was no
  micro contact during the op, and the Grunt killed the radar (228 s) and the extractor (229 s) at (2464,3800). That decided the
  4:00 stop while our army was 581 vs 258.

## Top problems (ranked)
1. **A last-seen enemy blocks every raid spot** (`Cover`, 5717-5727; used at 6168).
   - What it does: a mobile enemy's reach is `range + speed * t`, with t our whole walk. Their commander, seen once at their base
     at ~100-106 s, covers all their spots for the rest of the game.
   - swe186 and swe190: `enemyMob 6.9` (corcom + corfav) frozen from 2:00. 409 and ~280 `stay home` lines at defence 6.9 / 9.5,
     0 ops.
   - What a player does: discounts a sighting by its age and by the one place the unit can be. One commander cannot be on five
     spots.
2. **The unseen army is still floored at our own power** (6137), and change 1 cannot cut it (6181).
   - swe189: the defence went 6.2 -> 8.2 -> 11.4 as our army grew; check_game shows the army idle while stronger in minutes 3-4
     (ratio 2.9 and 9.2).
   - The fix: bound it by what they can have paid for (their spots and the clock less what we have seen).
3. **The chase of a raider goes for its position, not its target** (op update 5925-5940, `OursThreatened`).
   - swe189: 5 Flashes and 550 metal for 44 s, never in contact. The Grunt took a 60 radar and a 50 extractor.
   - What a player does: stands on the building the raider walks to (its heading and the nearest undefended building).
4. **Energy stalls from Flash production** (swe187 2:00 `STALL 111.2/s`, swe188 2:00-3:00, swe190 e=1 at 2:00).
   - The lab draws 72 E/s on 100-110 E/s of income. No plant comes in time: in swe188 none was built between 95 s and 180 s.
   - Then energy overflows at 3:00 (1376-1434 of 1400-1450) while metal is at 0. These are problems 3 and 6 of swe181-185, still
     open.
5. **The lab answers Rascals with Rovers** (swe186, swe190: Rover fighter value per metal 221 -> 20). Army 124-186 vs 386 at
   3:00. This is problem 4 of swe181-185.
6. **3 extractors at 3:00 in swe187 and swe190**: one Construction Vehicle until 184 s, and a nano tower before extractors at
   185 s. Constructors are 3 vs the winners' 4.5-5.5.
7. **No rescout after the first Rover dies** (98-183 s, all five games).

## vs the winners (`runs/vs_winners_186-190.txt`, 106 1v1 winners)
- **`1:00 army 31 vs 0` is listed with a gap of 31000000.** The winners' spread is 0 there: a division guard in vs_winners.py,
  not a real gap. The tool should skip or floor a zero spread.
- **The real top gaps:**
  - **1:00 e_inc 50 vs 78 (1.65)**;
  - 4:00 m_bank 461 vs 116 (1.37, swe189 only);
  - 2:00 m_inc 6.6 vs 8.0 (1.17);
  - 1:00 m_inc 6.6 vs 7.7;
  - mex_before_lab 2 vs 3;
  - energy_before_lab 1 vs 3;
  - 4:00 builders 3 vs 6 (each 1.00).
- **Unchanged from swe181-185:** the opener (2 extractors and 1 plant before the lab, against the winners' MMMEE) is still the top
  gap.
- At 3:00: m_inc median 10 vs 12.6, mex 4 vs 6, builders 3 vs 5, army 220 vs 364.

## Sight gaps (all five)
- **Unseen enemy army.** Truth 172-386 at 3:00; known 26-86.
  - **Inferable** from the clock, the lab type and their spots.
  - Anarvā reads our own power instead (problem 2), so it is not blind. The inputs exist; the model does not use them.
- **Stale sightings.** Their commander is held at its 100 s place with full reach (problem 1).
  - **Inferable:** a player knows the sighting's age.
  - Not a script blindness: the bridge gives the last-seen position; the model ignores its age. Check whether the age is exposed
    per enemy, and add it to SCRIPT_SIGHT.md if not.
- **Towers** (defM 90 in swe186/190; 180 in swe188). **In sight or radar only**: the raid target in swe188 read defence 1.1 with
  towers about.
- **A raider's target** (swe189). **Inferable** from its heading.
- **Their extractors and constructors.** **Inferable** from the clock; no rescout.

No new script-blind fact confirmed in this batch; the enemy sighting age is the one to check.
