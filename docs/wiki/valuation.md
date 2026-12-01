# Valuation: the common currency

[Back to the tree](index.md)

Every option in every decision is priced in **metal-equivalent over the horizon H**, and options are compared on value
(builders: value per second of their time, labs: value per metal). These are the shared terms.

## Horizon H (`horizon`, mod.rs:524)

Recomputed each slow update (`self.h`).

```
H = value of everything we own / metal income (at least the commander's metal make)
  + map diagonal / speed of their fastest tier-1 armed ground non-commander unit (at least the commander's speed)
```

In words: how long our economy takes to earn what it already holds, plus how long their fastest raider takes to cross
the map. A job that is not done within H earns nothing.

Before the game (start choice) H is the commander's value over its make plus the map diagonal over their commander's
speed (start.rs:95).

## Prices (`eco`, econ.rs:161; the `Eco` struct)

| Field | Meaning |
|---|---|
| `m_inc`, `e_inc`, `m_cur`, `e_cur`, `m_sto`, `e_sto` | the engine's income, store, storage |
| `dem_m`, `dem_e` | what every job under way and every producing lab would draw fully supplied (build power x cost / build time) |
| `spend_m` | what is drawn now (the pull while the store is dry, else the use) plus what walking builders will draw |
| `use_m` | what one metal of our spending turns into: the jobs' own values over their costs (`worth / drawn`, at least 1) |
| `p_m` | the price of one metal: `use_m` while metal holds our spending back, else 1 |
| `p_e` | the price of one energy: `max((dem_m x use_m + lost_m) / dem_e, e_floor)` while energy income is under its demand, else `e_floor` |
| `e_floor` | `1 / e_per_m` when we own a converter, or a builder that can build one; else 0 |
| `e_upkeep`, `e_build` | energy drawn by standing units (extractors, radar); energy drawn by building |
| `m_full` | the metal our extractors would make with full energy; `lost_m = m_full - m_inc` |
| `e_coming` | energy buildings under way and when they stand |

**When metal holds spending back** (`bound`): the jobs' draw, slowed by the energy that covers it
(`e_cover`), is above income, and the store will be empty before the jobs under way (`owed`) are paid. Metal that would
only pile up is worth itself (rs043: a 20 s job read `pM=4.10` with the store at 1146/1150). Metal is spent no faster than
energy lets the jobs run (rs047: `pM=4.84` against `pE=0.51` while energy stalled 9:00-15:00).

**Energy price:** short of energy, each energy lets `dem_m / dem_e` metal be spent, and that metal turns into what the
jobs are worth; the metal our extractors fail to make for want of upkeep counts too (rs052). Otherwise energy is worth
what a converter makes of it, or nothing without one (rs113: no converter and no reason to build one on Hooked).

**Value of a unit** (`Def::value(e_per_m)`): metal cost + energy cost / `e_per_m`.

## Energy shortage (`e_short`, econ.rs:95; `e_short_with`, econ.rs:100)

`e_short(after, left)`: the energy per second we will be short over `left` seconds starting `after` seconds from now.
It plays the stores forward: metal drains at the net demand, the jobs run at the share metal covers, energy drains at
build draw x run + upkeep - income (+ an `extra` draw for `e_short_with`), and energy buildings in `e_coming` add their
rate when they stand. The energy job ([builders.md](builders.md#energy-econrs-1960-2010)) reads it.

## Build and travel time

- `build_secs(eco, bp, d)` (econ.rs:516): `d.build_time / bp`, slowed by the share of the draw the economy covers.
- `travel_secs(g, b, from, to)` (econ.rs:530): the engine path length (`path_len`, econ.rs:551, cached) minus the
  builder's reach, over its speed; a straight line for units without a path type.
- `job_flow` (econ.rs:466): one job as a simulator flow ([economy-sim.md](economy-sim.md)).
- `lab_draw(lab)` (econ.rs:145): the mean metal and energy per second over what the lab can make.

## Exposure (`exposure`, econ.rs:11)

The share of a stay of `t` seconds that comes after an enemy can be there at `reach`: `max(t - reach, 0) / t`. Used to
price risk at a site ([raid-model.md](raid-model.md)).

## The square law (army.rs)

The fight model used by every decision that weighs a fight:

- `Force { dps, hp }`, `strength = sqrt(dps x hp)`.
- `share(a, b) = a^2 / (a^2 + b^2)`, the share of the fight `a` wins; `0.5` when both are 0 (army.rs:83).
- Survivors of a won fight: `1 - sqrt(1 - (b/a)^2)` of the winner is lost.
- `dps_vs` weighs each weapon's damage by the target mix's hp, and by `in_reach`: when outranged, the share of its
  life a unit spends closing (`(life - close) / life`, army.rs:213).
- `stakes_of = 2 x max(metal income, commander's make) x H` (army.rs:94): what a fight decides, both sides' income over H.

See [army.md](army.md) for how forces are built from what we see and what we infer.
