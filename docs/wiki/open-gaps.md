# Open gaps

[Back to the tree](index.md)

Every fixed constant, threshold, assumed default or BARb fallback still in the decision tree, as read from the code on
2026-12-01. CLAUDE.md §2: each is a frozen decision to be replaced by a computed value; this list may only shrink. The
full inventory of the C++ and script side is [AUDIT.md](../../AUDIT.md); this page covers the Rust brain.

Ranked by how many decisions read them.

## 1. Assumed positions

| Gap | Where | What reads it |
|---|---|---|
| `enemy_home` falls back to the **map centre** when no enemy start box is set | mod.rs:351 | every distance to their base: `meet_secs`, `raid_by`, raid paths, the extractor and tower risk, lab facing and lab sites, attack and raid travel, the scout, the midline |
| An **unseen commander is assumed at their start** (`enemy_home`), and is reset there when its remembered spot is seen empty | mod.rs:718; army.rs ~1453 | attack on their commander, `raid_by` (their commander's walk), guards |
| Our start is the **engine's position unless start_type == 2** (choose in game) | start.rs:12 | every start decision; under fixed or random starts no start is chosen |
| `enemy_home` before refinement is the best-reply start in their box, a model of their choice, not a sighting | mod.rs:502-513 | as `enemy_home` |

## 2. The midline as "their side"

The point halfway between `home` and `enemy_home` is the edge of our half: hunts end there and a chase longer than the
raider's run to it is refused (army.rs:880); intercepts take only raiders nearer `home` (army.rs:1606); unseen spots
nearer `enemy_home` are raid targets with "they hold as many as we do" (army.rs:1744); `[ANV-RAID]` measures there.
Where their army really stands, or where their territory ends, is not computed.

## 3. Priors and default shares

| Gap | Where |
|---|---|
| `share(0, 0) = 0.5`: with no force on either side a fight is even (towers with nothing there, the first jobs) | army.rs:83 |
| `stakes = 2 x inc x H`: **their income taken as ours** while unseen (a worst case, not an estimate) | army.rs:94 |
| `enemy_mix` before anything is seen: **each tier-1 fighter once**, a uniform prior | army.rs:121 |
| `our_mix` before we have a lab: each fighter our labs could make, once | army.rs:147 |
| Unseen extractors: they hold **as many of their side's spots as we hold extractors** | army.rs:1744 |
| `spot_hold` `ready = 0` once **any** armed mobile non-builder of theirs has been seen, wherever it is | econ.rs:1273 |
| `e_floor = 0` when we neither own nor can build a converter: surplus energy is worth nothing | econ.rs:161 |
| A heard shot is assumed to come from **the most valuable carrier** of that weapon; ghost cells only when every carrier is a building | mod.rs:1298 |
| `raid_by` makes unseen fighters as **the fastest kind** while no fighter of theirs has been seen | econ.rs:830 |
| `their_first` takes **our own commander** as theirs when theirs is unknown | econ.rs:767 |
| The hidden shooter in the army's retreat is taken as their tier-1 fighter that outranges our sight most | army.rs:1830 |

## 4. Fixed search radii and grids

| Gap | Where |
|---|---|
| Lab sites searched within **build_distance x 4** of two fixed centres (the builder and home moved toward the enemy by one build distance) | econ.rs:2158 |
| Tower candidate points every **range / 2** along raid paths; site radius **range / 2** | econ.rs:1561, 1774 |
| Radar site radius **radar / 2** | econ.rs:1889 |
| Building spacing **(biggest + 1) / 2** footprint | econ.rs:654 |
| Scout grid step **2 x los**; death-road tolerance **2 x los** | army.rs:1173, 1221 |
| Lab door lane one lab depth out; slope squares of 16 elmos | site.rs |

## 5. Fixed time windows and steps

| Gap | Where |
|---|---|
| Hit window **2 x SLOW** (1 s) for `dps_in` in safety and the unseen hits in the army's retreat | econ.rs:2726; army.rs ~1810 |
| `t_die` floored at **one frame** in the straight-off leave | econ.rs:3060 |
| Order "lost" at **2 x the slowest delay** seen | mod.rs ~640 |
| The army reorders when the target moves more than its travel in **2 x SLOW** | army.rs ~1960 |
| Simulator **STEP = 1 s** | sim.rs:110 |
| `[ANV-SIM]` every **5 s** with a **30 s** forecast; `[ANV-RAID]` every **30 s** at **0/30/60/120 s**; `[ANV-CHECK]` every **60 s** (logs only; the harness samples at the same rate) | mod.rs:913, 933, 963 |
| The slow update **SLOW = 15 frames** and the army tick every **2 x SLOW** | mod.rs |

## 6. Search shortcuts

| Gap | Where |
|---|---|
| The fighter batch size `n` is **doubled** from the first batch to the last, not searched | econ.rs:4226 |
| The order search is an **exact bitmask DP, 2^n states, no cap** on n | econ.rs:3320 |
| Ties go to the **first strictly better** in iteration order (jobs, labs, targets, D-gun) | throughout |
| `[ANV-PICK]` shows the top 3, `[ANV-FAC]` the top 4, `[ANV-THEIRSTART]` the top 8 (logs only) | econ.rs:3702, 4289; mod.rs:512 |

## 7. Not valued, or decided by a fixed rule

| Gap | Where |
|---|---|
| `help()`: a builder with no positive job **assists the nearest unfinished building, else a lab** (labs pushed back by the map width); no value check | econ.rs:3756 |
| A nano turret **guards the nearest lab** when it finishes, for good | mod.rs:1060-1080 |
| The D-gun counts **only enemies in sight**; units on radar on the line are ignored | mod.rs:1127 |
| The army moves as **one body at its slowest member's speed**; only detachments (post, hunt, scout) split off | army.rs:1252 |
| Weapons fire, targeting, formation and pathing are the **engine's** (`fight`/`move` orders) | engine |
| `[ANV-CHECK]` `microNoReply`, `microOutranged`, `microIdleInRange` and `microStillHit` are **written as 0** | army.rs:2105 |
| Air, sea and tier 2 have no decisions of their own beyond what the same value formulas give | |

## The five that matter most

1. **Assumed positions** (§1): `enemy_home` falls back to the map centre, and an unseen commander is put at their start.
   Every distance-based decision rests on them. Our start falls back to the engine's position when start_type is not 2.
2. **Fixed search radii** (§4): lab sites within `build_distance x 4` of two fixed centres, and towers and radars within half
   their range. A site outside the radius is never valued.
3. **The midline as their side** (§2): it decides hunts, intercepts and raids. Where their army or territory really is
   is not computed.
4. **The priors** (§3): the uniform mix before sighting, stakes with their income taken as ours, and `share(0,0) = 0.5`.
   These shape every early fighter, tower and lab value.
5. **Coarse searches and fixed windows** (§5-§7): batch doubling, the 1 s hit window, the uncapped exponential order DP
   and the 1 s simulator step; `help()` and the nano guard are not valued at all.
