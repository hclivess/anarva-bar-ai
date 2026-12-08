# Open gaps

[Back to the tree](index.md)

This page lists every fixed constant, threshold, assumed default or BARb fallback still in the decision tree, as read
from the code on 2026-12-02 (HEAD 800fce3). CLAUDE.md §2: each is a frozen decision to be replaced by a computed value,
and this list may only shrink. The full inventory of the C++ and script side is [AUDIT.md](../../AUDIT.md); this page
covers the Rust brain.

The gaps are ranked by how many decisions read them.

```mermaid
flowchart TD
    CODE["Code read at HEAD"] --> FIND["A literal, prior or fixed rule"]
    FIND --> LIST["Listed here with file and line"]
    LIST --> RANK["Ranked by the decisions that read it"]
    RANK --> REPLAY["Replay view: why the players decide it"]
    REPLAY --> MODEL["Computed value from the live game"]
    MODEL --> LOGLINE["Its inputs in an ANV line"]
    LOGLINE --> OFF["Checked offline: decide, sim_check"]
    OFF --> GONE["Removed from this list"]
    GONE --> CODE
    click LOGLINE "#logs"
    click OFF "#economy-sim"
    click MODEL "#valuation"
```

## 1. Assumed positions

| Gap | Where | What reads it |
|---|---|---|
| `enemy_home` falls back to the **map centre** when no enemy start box is set | mod.rs:657 | every distance to their base: `meet_secs`, `raid_by`, raid paths, the extractor and tower risk, lab facing and lab sites, attack and raid travel, the scout, the midline |
| An **unseen commander is assumed at their start** (`enemy_home`), and is put back there when its remembered spot is seen empty | mod.rs:1550-1569 | the attack on their commander, `raid_by` (their commander's walk), guards |
| Our start is the **engine's position unless start_type == 2** (choose in game) | start.rs:12 | every start decision; under fixed or random starts no start is chosen |
| `enemy_home` before refinement is the best-reply start in their box: a model of their choice, not a sighting | mod.rs:870-904 | as `enemy_home` |

## 2. The midline as "their side"

The point halfway between `home` and `enemy_home` is taken as the edge of our half:

- hunts end there, and a chase longer than the raider's run to it is refused (army.rs:1282-1289);
- intercepts take only raiders nearer `home` (army.rs:1009, 1099);
- unseen spots on their side are raid targets on "they hold as many as we do" (army.rs:3266);
- `[ANV-RAID]` measures the raid there.

Where their army really stands, or where their territory ends, is not computed.

## 3. Priors and default shares

| Gap | Where |
|---|---|
| `share(0, 0) = 0.5`: with no force on either side a fight is even (towers with nothing there, the first jobs) | army.rs:164 |
| `stakes = 2 x inc x H`: **their income taken as ours** while unseen (a worst case, not an estimate) | army.rs:175 |
| `enemy_mix` before anything is seen: **each fighter they can make, once**, a uniform prior | army.rs:223 |
| `our_mix` before we have a lab: each fighter our labs could make, once | army.rs:249 |
| Unseen extractors: they hold **as many of their side's spots as we hold extractors** | army.rs:3266 |
| `spot_hold` `ready = 0` once **any** armed mobile non-builder of theirs has been seen, wherever it is | est/hold.rs:385-390 |
| Their lab **takes turns**: one build of its own choice, then a fighter (`turns = 2.0`), for the clock of their first fighters | est/raid.rs:408 |
| `e_floor = 0` when we neither own nor can build a converter: surplus energy is worth nothing | econ.rs:387 |
| A heard shot from a building weapon is put on **the most valuable carrier** of that weapon; no ghost when any carrier is mobile | mod.rs:2860-2870 |
| `raid_by` makes unseen fighters as **the fastest kind** while no fighter of theirs has been seen | est/raid.rs:243 |
| `their_first` takes **our own commander** as theirs when theirs is unknown | est/raid.rs:184 |
| The hidden shooter in the army's retreat is taken as the fighter they can make whose reach beats our sight most | army.rs:3366-3375 |
| The enemy's manual-fire energy is our energy income scaled by their metal income over ours, and their stores are read as full | mod.rs:1765-1776 |

## 4. Fixed search radii and grids

| Gap | Where |
|---|---|
| Lab sites searched within **build_distance x 4** of two fixed centres (the builder, and home moved toward the enemy by one build distance) | jobs/lab.rs:54-61 |
| Tower candidate points kept **range / 2** apart; site radius **range / 2** | jobs/tower.rs:76, 2575, 2899 |
| Radar site radius **radar / 2** | jobs/radar.rs:108 |
| Building spacing **(biggest + 1) / 2** footprint | econ.rs:809-821 |
| Scout grid step **2 x los**; death-road tolerance **2 x los** | army.rs:1611, 1569 |
| Lab door lane one lab depth out; slope squares of 16 elmos | site.rs |

## 5. Fixed time windows and steps

| Gap | Where |
|---|---|
| Hit window **2 x SLOW** (1 s) for `dps_in` in safety, and for the unseen hits in the army's retreat | econ.rs:1897-1901, 5012; army.rs:3356, 2278 |
| `t_die` floored at **one frame** in the step of the straight-off leave | econ.rs:2602 |
| An order is "never held" at **2 x the slowest delay** seen, after one resend | mod.rs:1424 |
| An attack away from home counts the way out and back as **2 x t** (except a kill of their commander that ends the game) | army.rs:2911 |
| Simulator **STEP = 1 s** | sim.rs:110 |
| `[ANV-SIM]` every **5 s** with a **30 s** forecast; `[ANV-RAID]` every **30 s** at **0/30/60/120 s**; `[ANV-CHECK]` every **60 s** (logs only; the harness samples at the same rate) | mod.rs:1791, 1511, 1546 |
| The slow update **SLOW = 15 frames** (the engine's unit slow-update rate) and the army tick every **2 x SLOW** | mod.rs:57, 1170 |

## 6. Search shortcuts

| Gap | Where |
|---|---|
| The fighter batch size `n` is **doubled** from the first batch to the last, not searched | econ.rs:5455-5496 |
| The order search is a **local search**: each job moved to the place that holds back least, until no move gains. It finds a local best, not the best order | econ.rs:3779-3808 |
| The plan search takes **its two choices in turn** (each first job with the lab where the plan has it, then the lab at each step after the best first), not jointly | econ.rs:4228-4243 |
| Ties go to the **first strictly better** in iteration order (jobs, labs, targets, D-gun) | throughout |
| `[ANV-PICK]` shows the top 3, `[ANV-FAC]` the top 4, `[ANV-THEIRSTART]` the top 8 (logs only) | econ.rs:4542, 4890; mod.rs:923 |

The cache-miss and plan budget per frame is not a fixed number: each frame takes its share of what the last update
used ([frame-budget.md](frame-budget.md)).

## 7. Not valued, or decided by a fixed rule

| Gap | Where |
|---|---|
| ~~`help()`~~ removed 2026-12-06: a builder assists a lab only when `assist_lab` values it over its lead job (`[ANV-ASSIST]`); with nothing worth doing it waits | jobs/nano.rs |
| A nano turret **guards the nearest lab** in its reach when it finishes, for good | mod.rs:2097-2112 |
| The D-gun counts **only enemies in sight**; units on radar on the line are ignored | mod.rs:2201 and on |
| The army moves as **one body at its slowest member's speed**; only detachments (post, hunt, scout) split off | army.rs:1720 (`form_up`) |
| Weapons fire, targeting, formation and pathing are the **engine's** (`fight`/`move` orders) | engine |
| Air, sea and tier 2 have no decisions of their own beyond what the same value formulas give | |
| **Raising wrecks** (owner, 2026-12-08: "you are not reviving anything"; 79 of 110 1v1 winners make a resurrector, the Comet Catcher winner ea25036b three Lazarus from 11:00): valued since 2026-12-08 by `reclaim_best` (the unit's worth against its energy x the factor at the energy price), but the price stays at the converter floor while energy stalls, so the raise is still cheap when it isn't (rez08: 7 Lazarus, 34 raised, both stores full from 15:00) | econ.rs (`raise_draw`, `reclaim_best`) |

Removed since 2026-12-01: the `[ANV-CHECK]` micro counts written as 0 (they are now counted, mod.rs:2725-2743), and the
exact 2^n order DP (now the local search in §6).

## The five that matter most

1. **Assumed positions** (§1): `enemy_home` falls back to the map centre, and an unseen commander is put at their start.
   Every distance-based decision rests on them. Our start falls back to the engine's position when start_type is not 2.
2. **Fixed search radii** (§4): lab sites within `build_distance x 4` of two fixed centres, and towers and radars within
   half their range. A site outside the radius is never valued.
3. **The midline as their side** (§2): it decides hunts, intercepts and raids. Where their army or territory really is
   is not computed.
4. **The priors** (§3): the uniform mix before sighting, stakes with their income taken as ours, their lab taking turns,
   and `share(0,0) = 0.5`. These shape every early fighter, tower and lab value.
5. **Coarse searches and fixed windows** (§5-§7): batch doubling, the local order search, the 1 s hit window and the
   1 s simulator step; the nano guard is not valued at all.
