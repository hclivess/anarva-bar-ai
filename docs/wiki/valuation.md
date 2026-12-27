# Valuation: the common currency

[Back to the tree](index.md)

Every option in every decision is priced in **metal-equivalent over the horizon H**. Options are compared on value:
builders on value per second of their time, labs on value per metal. These are the shared terms.

```mermaid
flowchart TD
    GS["Live game state"] --> MF["metal_flow: our metal income"]
    GS --> H["Horizon H"]
    MF --> ECO["eco: prices pM and pE"]
    H --> ECO
    GS --> SQ["Square law: share, dps_vs, in_reach"]
    GS --> EN["Manual-fire energy: e_ours, e_inc"]
    EN --> SQ
    ECO --> JV["Job and unit values in metal over H"]
    SQ --> JV
    WR["wreck_share"] --> JV
    JV --> PICK["Builder pick"]
    JV --> FAC["Lab pick"]
    JV --> ARMY["Army mode"]
    PICK --> LOG["ANV-PICK and ANV-FAC lines"]
    FAC --> LOG
    LOG --> FB["Offline replay: decide, sim_check"]
    FB --> ECO
    click PICK "#builders"
    click FAC "#labs"
    click ARMY "#army"
    click SQ "#army"
    click LOG "#logs"
    click FB "#economy-sim"
```

## Horizon H (`horizon`, mod.rs:1421)

H is recomputed on each slow update (`self.h`).

```
H = value of everything we own / metal income (at least the commander's metal make)
  + map diagonal / speed of their fastest armed ground non-commander unit (at least our commander's speed)
```

In words: how long our economy takes to earn what it already holds, plus how long their fastest raider takes to cross
the map. A job that is not done within H earns nothing. The income here is the engine's metal income.

Before the game (the start choice), H is our commander's value over its make plus the map diagonal over their
commander's speed (start.rs:236).

## Metal income (`metal_flow`, mod.rs:1260)

`eco.m_inc` is the metal income summed per unit from the engine's `unit_resource_make`. A mobile builder adds only its
own make, capped at its def's `make_m`, so reclaim does not count as income: a field of wrecks is a stock picked up
once (rs209 17:07-19:13: read as income, `mInc=38.9-52.7` against 11-15 from the extractors planned 13 labs and plants
in 2 minutes, all of them lost unfinished). With no unit of ours done, it is the engine's income.

A make is kept once two reads a slow update apart agree. The engine answers the last two slow updates' make
(`CUnit::UpdateResources`), so a new extractor answers 0, then half, then its make; until its answer settles, a paid
extractor counts its spot's metal x its extraction. Its first 0 kept as a fact, vs112 read `mInc=2.0` (the commander's
make) from the 0:09 extractor to 33:00 against the harness's 4.3, and the opening put five Solars and the lab before a
second extractor (sim op119 on vs112's tape did the same; with the fix, sim op120: extractors 0:06 and 0:18).

## Prices (`eco`, econ.rs:267; the `Eco` struct, econ.rs:76)

| Field | Meaning |
|---|---|
| `m_inc`, `e_inc`, `m_cur`, `e_cur`, `m_sto`, `e_sto` | income (metal from `metal_flow`), store, storage |
| `dem_m`, `dem_e` | what every job under way and every producing lab would draw at full supply (build power x cost / build time) |
| `spend_m` | what is drawn now (the pull while the store is dry, else the use), plus what walking builders will draw |
| `use_m` | what one metal of our spending turns into: the jobs' own values over their costs (`worth / drawn`, at least 1) |
| `p_m` | the price of one metal: `use_m` while metal holds our spending back, else 1 |
| `p_e` | the price of one energy: `max((dem_m x use_m + lost_m) / dem_e, e_floor)` while energy income is under its demand, else `e_floor` |
| `e_make` | metal per energy to make it: the cheapest energy producer our finished builders can build, `cost_m / (energy over H - cost_e)` (`energy_make_price`). What a draw pays for energy is `min(p_e, e_make)` (`Eco::cost`): a lab's unit priced at `p_e` read the Rocketeer at 2554 with the energy store full (self65: 123 idle lab reads, 152 units in 30 min from 12 labs). `p_e` itself stays the producers' price; capped there too, producers lost their worth and team 0 stopped at 111 e/s (self66) |
| `e_floor` | `1 / e_per_m` when we own a converter, or a builder that can build one; else 0 |
| `e_upkeep`, `e_build` | energy drawn by standing units (extractors, radar), and energy drawn by building |
| `m_full` | the metal our extractors would make with full energy; `lost_m = m_full - m_inc` |
| `e_coming` | the energy buildings under way, and when they stand |

**When metal holds spending back** (`bound`): the jobs' draw, slowed by the energy that covers it (`e_cover`), is above
income, and the store will be empty before the jobs under way (`owed`) are paid. Metal that would only pile up is worth
itself (rs043: a 20 s job read `pM=4.10` with the store at 1146/1150). Metal is spent no faster than energy lets the
jobs run (rs047: `pM=4.84` against `pE=0.51` while energy stalled 9:00-15:00).

**Energy price:** when we are short of energy, each energy lets `dem_m / dem_e` metal be spent, and that metal turns
into what the jobs are worth. The metal our extractors fail to make for want of upkeep counts too (rs052). Otherwise
energy is worth what a converter makes of it, or nothing without one (rs113: no converter and no reason to build one on
Hooked).

**Value of a unit** (`Def::value(e_per_m)`, defs.rs:181): metal cost + energy cost / `e_per_m`.

**Priced value** (`priced`, econ.rs:1171): `cost_m x pM + cost_e x pE`, a unit at today's prices.

**What a builder risks** (`at_stake`, econ.rs:1178): its priced value. For the commander under `deathmode=com`, it is
the larger of that and everything we own, priced, plus our income at today's prices over H: losing it is the game
(rs244 f=3090).

A builder's risk and its idle time are in priced value, while an extractor's other terms are in metal. So both are
divided by `pM` before the extractor's value is priced (jobs/mex.rs:220-237). Counted at `pM` twice, a Construction Bot's
walk read `risk=2058` against 1352 metal kept, and every free middle spot read below zero at `pM=13.77` (rs269 f=6285).

## Energy shortage (`e_short`, econ.rs:154; `e_short_with`, econ.rs:124)

`e_short(after, left)` is the energy per second we will be short over `left` seconds, starting `after` seconds from
now. It plays the stores forward:

- metal drains at the net demand;
- the jobs run at the share metal covers;
- energy drains at build draw x run + upkeep - income (+ an `extra` draw for `e_short_with`);
- the energy buildings in `e_coming` add their rate when they stand.

The energy job ([builders.md](builders.md)) reads it.

## Build and travel time

- `build_secs(eco, bp, d)` (econ.rs:1007): `d.build_time / bp`, slowed by the share of the draw the economy covers.
- `travel_secs(g, b, from, to)` (est/walk.rs:10): the engine path length (`path_len`, est/walk.rs:59, cached) minus the
  builder's reach, over its speed. A straight line for units without a path type.
- `job_flow` (econ.rs:623): one job as a simulator flow ([economy-sim.md](economy-sim.md)).
- `lab_draw(lab)` (econ.rs:250): the mean metal and energy per second over what the lab can make.

## Exposure (`exposure`, econ.rs:11)

The share of a stay of `t` seconds that comes after an enemy can be there at `reach`: `max(t - reach, 0) / t`. It is
used to price risk at a site ([raid-model.md](raid-model.md)).

## The square law (army.rs)

The fight model used by every decision that weighs a fight:

- `Force { dps, hp }`, `strength = sqrt(dps x hp)`.
- `share(a, b) = a^2 / (a^2 + b^2)` (army.rs:204): the share of the fight `a` wins. It is `0.5` when both are 0.
- Survivors of a won fight: `1 - sqrt(1 - (b/a)^2)` of the winner is lost.
- `dps_vs` (army.rs:335, cached per update) weighs each weapon's damage by the target mix's hp, and by `in_reach`
  (army.rs:377). When outranged, a unit fires for the share of its life left after closing: `(life - close) / life`,
  with `life` under all of their shooters' fire shared by ours walking in, and `close` at the speed it has over the
  target (`in_reach_n`; 0 against one as fast that out-ranges it).
- `stakes_of = 2 x max(metal income, commander's make) x H` (army.rs:215): what a fight decides, both sides' income
  over H.

See [army.md](army.md) for how forces are built from what we see and what we infer.

## Manual-fire energy (defs.rs:216-228, set at mod.rs:1680-1683)

A D-gun shot costs energy, so a commander's dps depends on what pays for it. These terms are set on each slow update:

| Field | Value | Read by |
|---|---|---|
| `e_inc` | our free energy (`e_ours`: income less what our other draws take) x their metal income / ours: they spend as we do, so only what their draws leave pays a shot (their whole income read as free paid the D-gun every reload: vs99 9:34 `e_inc=921`, their commander 1237 dps against their army's 1004, every attack `None`) | `dps_n`: their shots |
| `e_sto_theirs` | the store every team has by the setup (`e_sto_base`: ours less our units' storages, read once) plus every enemy unit seen's, read as full (the seen storages alone were 100 at vs99 9:34, under one 500-energy shot) | `dps_n`: their shots |
| `e_ours` | our energy income less the engine's measured use | `dps_ours_at`: our shots |
| `e_sto_ours` | our energy store now, spent over one reload | `dps_ours_at`: our shots |

`dps_ours_at` (defs.rs) counts only our weapons that can land. A mobile foe at least as fast as us chooses the
distance, so a weapon of ours shorter than its reach fires only while it stands inside that weapon's reach. Against `n` foes, a manual weapon's store is spread over
the whole fight. `dps_paid` (defs.rs:863) pays the shots from a given income and store. A kamikaze unit (the
Tumbleweed) fires once a life (rs233). The Tumbleweed has no `kamikaze` tag: its weapons are BAR stand-ins
(`customParams.bogus`, armvader.lua), so a unit armed only with stand-ins is read as one (self49 f=45007: per reload, 13
of them read 40,524 against 6,697). Its blast is spread over the time it lives through its approach to our guns.

## Wrecks (`wreck_share`, mod.rs:1680)

The metal a wreck holds as a share of its unit's cost. It is measured from the first wreck seen of each kind and kept
at the largest seen (`[ANV-WRECK]`). In an attack's value (army.rs:4261-4270), the fight's dead on both sides leave
`wreck_share x (loss + killed)` metal on the field. Whoever holds it reclaims it: we hold it for the share of H our
survivors outlast their new units (`t_hold / H`). So a won fight we walk away from feeds them (rs208: 7052 metal of
wrecks on their side, 3692 of it ours).

**Known wrong (2026-12-24, not fixed).** An attack's value adds the wrecks on its field by the chance that we hold the ground
after it (`army.rs`, `field`). Deep in their land nobody of ours comes to collect them, so attacks that killed nothing were
valued up: v1a94 sent strikes at an own gain of -450 and -715.
