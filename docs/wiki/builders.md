# Builders: who picks, and the job list

[Back to the tree](index.md)

Every mobile builder (the commander and every constructor) uses the same job search. It runs in `builders(g)`
(econ.rs:3159), once each slow update (0.5 s), after [safety](safety-retreat.md) and the [D-gun](commander.md#the-d-gun-dgun-modrs1127).

## Who picks (econ.rs:3159-3225)

A builder picks this update when all hold:

- it is finished, mobile and not a factory, and not an army member;
- it is not under fire (`under_fire`, hits in the last 2 slow updates; rs040, rs042). Safety decides for it instead;
- its job is free: `None`, or `Assist` older than one slow update, or a `Build` with no orders left that is not in
  flight on the [order watch](orders.md).

Before picking, builds that were dropped (the order gone, nothing standing) are cleared and their claims removed:
`[ANV-DROP]` when it was never built (rs043, rs079). A builder's claim on a site is released once it no longer works
on it, and when the building is created (`on_created`, mod.rs:1020).

## The pick (econ.rs:3225-3755)

1. `jobs(g, eco, bid)` (econ.rs:1328) values every option of this builder (below), minus the sites in the refused
   list ([orders.md](orders.md#refused)).
2. The jobs are sorted by `value / busy` (value per second of the builder's time; `busy` = travel + build).
3. If more than one job has a positive value, the [order search](order-search.md) decides which goes first.
4. If no job has a positive value: `help()` (below). A builder already helping and with no positive job keeps helping.
5. Otherwise the first job is ordered: `g.build(builder, def, pos, facing)` (facing from `facing_for`,
   [labs.md](labs.md)). A non-zero return is logged `[ANV-ORDER] build ... ret=`. The order goes on the watch,
   the site is claimed, and the builder records `spend = cost / busy` and `vpm = (face + worth) / worth`.

**Log:** `[ANV-PICK] f= u= H= pM= pE= dem= upkeep= mInc= mFull= spend= room= nosite= | what:name@x,z v= t= note`,
listing the top three jobs and then the best of each other kind. `nosite=` counts options with no site found.

**Tie-break:** sort order; among equal values, the order `jobs()` produced them (the builder's option order).

## The job kinds (`jobs`, econ.rs:1328)

Options are classed (econ.rs:1356-1370) as: extractor, lab, nano (immobile builder), tower (armed), converter
(`energyconv_capacity`), radar, energy (energy rate > 0, unarmed, not a factory), other. Mobile options and those at
their `max_this` are skipped. Each job is a `Pick { def, pos, value, face, busy, what, note, from }`; `face` is the value
at a metal price of 1 (what the job is worth before scarcity).

`h` is the [horizon](valuation.md#horizon-h-horizon-modrs524); `left = max(H - travel - build, 0)` is the time the job
stands within H.

### Extractor (econ.rs ~1356-1505)

**Options:** every metal spot that is open (`spot_open`, econ.rs:580: no extractor of ours or remembered of theirs, no
claim), or that holds a weaker extractor of ours (an upgrade).
**Inputs:** travel and build time, metal of the spot x (extracts - the old extractor's), [raid model](raid-model.md)
(`raid_first`, `spot_held`, `retake`, `raid_by`), whether a seen tower of theirs reaches the spot (`tower_covers`,
econ.rs:671), whether anything of theirs besides a raid fights for it (`defenders`, econ.rs:698: their towers, their
armed units on their side in time, their commander), `at_stake` of the builder.
**Value** (econ.rs ~1420-1490):

```
gm, ge = metal/s and energy/s gained (an upgrade: the difference with the old extractor)
safe   = seconds of the stay before their first raider can arrive: ready + distance to enemy_home / raider speed
         - travel - build, clamped to [0, left]; 0 when their tower covers it or a defender of theirs is there
held   = share of the first raid we win there (spot_held); 0 under their tower
back, won = retake: when our fighters are back, and the share they win against the raid grown by then (rs070, rs159);
         under their tower: back = left, won = 0
again  = max(left - safe - back - build, 0)      (time after a retake, the extractor rebuilt)
kept   = safe + (left - safe) x held + (1 - held) x won x again
rebuild = cost x (1 - held) x won   (only when again > 0)
reach  = min(their raider's arrival, foe_reach)
held_b = the builder's own share there (spot_held for the builder); for the commander at most the army's whole share (rs075)
risk   = at_stake(builder) x (1 - held_b) x exposure(reach, travel + build)      (rs038, rs111)
idle   = an upgrade's lost output while the old one is replaced (metal x old extracts x pM x build)
first:  v = (gm x pM + ge x pE) x kept - cost - rebuild - risk - idle
then (econ.rs:2362):
        v = (min(gm x kept, want x left + room) - (cost + rebuild + risk + idle/pM)) x price + ge x pE x kept
price  = max(pM, lab_rate)     want = max(dem_m + planned lab draw - m_inc, 0)    room = metal store room
```

Metal nothing will spend is worth nothing: the extractor's metal is capped by what our spenders, the best lab worth
building included, draw beyond income, plus store room (rs112: `pM=14` flipped spot choices; rs138).
**Note:** `[up= gm= kept=/left safe= held= back= won= tw= risk= arr= raid=]`.
**Citations:** rs057, rs066, rs073, rs107, rs112, rs138, rs159.

### Energy (econ.rs ~1960-2010)

**Options:** each energy building. A tidal generator only at the nearest tidal site to the builder; any other within
`max(build distance, speed x (H - build))` of home.
**Value:** `short = e_short(travel + build, left)`, `useful = min(rate, short)`,
`v = (useful x pE + (rate - useful) x e_floor) x left - cost`.
Then (econ.rs ~2390): when a lab is planned, its energy draw at the share metal can feed it joins the shortage
(`e_short_with`); the extra useful energy adds `more x (per_e x price - e_floor) x left` (rs120, rs132; Hooked winners
1415ee.. Tidal 46 s, lab 54 s; f2b2c4.. Tidal 27 s, lab 38 s).
**Note:** `[er= short=]`, `[lab_e= of fed= short_lab=]`.

### Converter (econ.rs ~1902-1960)

**Options:** each converter (`energyconv_capacity`, `energyconv_efficiency`), within reach of home as energy.
**Value:**

```
room  = energy store room / left
m_run = share of metal demand income and store cover (1 with no demand)
asked = (dem_e - upkeep) x m_run + upkeep
over  = max(e_inc - max(use, pull, asked) - room, 0)
m     = min(over, capacity) x efficiency
v     = m x pM x left - cost
```

**Note:** `[over= asked= m_run= have= cap= m=]`.

### Radar (econ.rs ~1809-1902)

**Options:** each radar building. The site is near the building of ours that was hit most by unseen shooters (not under
radar), else our front-most building (nearest `enemy_home`); search radius radar range / 2.
**Value:** `lost / secs x left x answered + info - cost`, where `lost` is the value of hits by unseen shooters at that
building, `secs` the game time so far, `answered` our share against their force, and
`info = unknown_m x cover x left / H` (`cover` = the new share of the line home-enemy_home under radar).
**Note:** `[lost= secs= answered= unknown_m= covered=/way cover= info=]`.

### Tower

See [towers.md](towers.md).

### Nano turret (econ.rs ~2010-2117)

**Options:** each immobile builder, at a site in its build distance of one of our labs.
**Value:** what the lab makes more with this build power (`lab_output_value` on the free or moved metal over `left`),
minus what the moved metal would make in our best lab now, minus cost.
**Finished:** guards the nearest lab (`on_finished`, `[ANV-NANO] #u guards lab #l d=`). This is fixed, not valued.

### Lab

See [labs.md](labs.md#building-a-lab).

## Adjustments after the list (econ.rs:2362-2600)

1. Extractor and tower values are priced at `price` (above).
2. Energy gets the planned lab's draw (above).
3. **Risk to the frame** (econ.rs ~2420): what goes up where an enemy is before it is done is lost at the share of a raid
   there we do not win; a frame under a tower of theirs is lost at once (rs083, rs088, rs117, rs133, rs143, rs144).
4. **The commander's risk** for every other job (`com_risk`): the part of the trip and build an enemy can be there before
   the commander is back at cover, at its `at_stake` (rs075, rs077). See [commander.md](commander.md#what-its-life-is-worth-at_stake-econrs1154).
5. **The builder's own risk** at the site (rs140).
6. **Lab risks** (econ.rs ~2490): a lab done before the raid comes is kept at the share of the fight won by what is there
   in time (rs163, rs164).
7. **Fire on the way** (`route_fire`, econ.rs:2605): a builder walking through a tower's reach is shot for the time it is
   in it (rs111).
8. **One site per lab** (econ.rs:2578): the better of two sites of one lab is kept; the other goes in its note
   (rs164, rs165).

## Help (`help`, econ.rs:3756)

When no job is worth doing: repair the nearest unfinished building of ours; else guard the nearest lab (finished labs
are counted as one map width farther, so an unfinished one is preferred). The job becomes `Assist`. There is no value
check here ([open-gaps.md](open-gaps.md)).

## Builder events

- `on_idle` (mod.rs:1087): the job is reset to `None` (and `[ANV-ORDER] ... idle after N frames` when the build was not
  standing), so the builder picks again on the next slow update.
- `on_destroyed` (mod.rs:1117): the unit leaves the army, its claims and lab order are dropped; builder lifetimes feed the
  constructor's life expectancy ([labs.md](labs.md)).
