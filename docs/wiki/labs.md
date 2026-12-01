# Labs: building one, and what each makes

[Back to the tree](index.md)

## Building a lab

A lab is a builder job in `jobs()` (econ.rs ~2117-2352), ranked with every other job ([builders.md](builders.md)).

### Sites (econ.rs:2140-2170; site.rs)

- **Where:** the nearest frame of this lab we already started is the one site (the job is what is left of it; rs087:
  53 Bot Lab frames left to decay when each site priced a whole lab). Otherwise two sites are searched by `lab_site`
  (site.rs:199), each within `build_distance x 4` (econ.rs:2158): about `place` (the builder moved toward `enemy_home`
  by its build distance) and about `at_home` (home moved the same way). rs163: searched about the builder alone, the
  Bot Lab went up by the corner extractor 1150 from home and died at 2:32. Both are priced; one is kept later.
- **`lab_site`** tries the four facings. For each, the key is (blocked squares in the door lane + buildings in the lane,
  path length from the door to `enemy_home`). The door lane runs one lab depth out of the door (`body`/`lane`); a square
  is blocked when steeper than the least `max_slope` among the lab's ground units (`lab_ground`, `steep`, SQ=16 elmos).
  The lexicographic minimum wins (fewest blocked squares, then the shortest path to them). rs098.
  **Note:** `face=F f0:b/path f1:... `.
- **`site`/`site_in`** (site.rs) keep every other building out of lab door lanes: a site in a lane is searched again
  from the lane's four sides and the nearest clear one taken. A miss is counted in `nosite=`.
- **`build_site`** is cached per frame and timed in `[ANV-TIME] jobs: site=`; it spaces buildings by `spacing`
  (econ.rs:654).

### Facing (`facing_for`, site.rs:255)

The facing chosen by `lab_site` for that site (remembered in `lab_facing`); for any other building, toward the enemy
(`facing_to`, econ.rs:635).

### Value (econ.rs ~2190-2352)

```
cost_left = cost x (1 - share already built)
build     = build time at this builder's power plus that of every builder with no job or assisting (they help the
            nearest unfinished building, rs078), x (1 - done)
left      = H - travel - build                 (none left: no value)
owed      = metal still owed to our unfinished buildings
free      = max(income + (store - owed) / left - spend, 0)
disp      = min(max(lab draw - free, 0), spend)    (metal moved from what we spend now, rs080)
flow      = min(lab draw, free + disp)
e_free    = max(e_inc + e_store / left - dem_e, 0) + disp x (dem_e / dem_m)
made      = lab_output_value(lab, flow x left, e_free x left, travel + build, left)
kept      = what the moved metal makes in our best lab now (rs081), 0 when nothing is moved
v         = made - kept - cost_left
```

`face` is the same at a metal price of 1. A lab that would be held back by metal sets `lab_rate`, the price of one metal
of flow in it, which reprices extractors ([builders.md](builders.md#extractor-econrs-1356-1505)). Its draw becomes
`planned` (and its energy draw is added to the energy jobs, rs120, rs132).

Then the post-adjustments in [builders.md](builders.md#adjustments-after-the-list-econrs2362-2600) apply: frame risk,
the commander's risk, the standing lab's risk (rs163, rs164), and one site per lab (rs164, rs165).

**Note:** `[face=... frame= bp= free= owed= disp= kept= dm= left= eFree= made= stakes= us= en=]`.
**Citations:** rs028, rs080, rs081, rs082, rs083, rs087, rs088, rs098.

### What a lab is worth (`lab_output_value`, econ.rs:2669-2725)

The best over the lab's options of:

- **constructor:** `constructor_value x min(n, 1)` (n = how many the metal and energy pay for);
- **fighter:** `force_value(d, n x early, ...) + (used - n x cost) x pM - kept`, `kept = min(used, store room)`:
  the fighters it makes at our metal and energy over the time, priced by the fight they change (below), plus the metal
  left over.

## What each lab makes (`factories`, econ.rs:4087-4300)

**When:** each slow update, for each finished lab with an empty queue and no order given in the last slow update.
**Chooses:** one of: a scout, constructors, a batch of one fighter kind, or nothing.

Common inputs: `rate` = the lab's highest fighter metal per build second; `metal(t) = min(bp x t x rate, store + income x t)`;
`m_first = metal(meet)`, `m_last = metal(max(H, meet))`; `meet` = seconds until the armies meet
([army.md](army.md#their-army-enemy_ctx-armyrs331)).

### Scout (#133, rs100, rs101)

Only while no scout is out (`army.scout` is None).

- `look` = `look_value()`: what a look at their base is worth ([scouting.md](scouting.md)).
- Candidate: the option (mobile, not a builder, with sight) with the least `value x (build time + distance to enemy_home / speed)`.
- Picked when `look > its cost` and its value is under what sending an army member would cost (`member_look_cost`).
  Pick value `(look - cost) / cost`.

### Constructor (rs048, rs049, rs050)

Unarmed builder options: `constructor_value` at a metal price of 1, over its cost.

### Constructor value (`constructor_value`, econ.rs:3787; `constructor_value_now`, econ.rs:3824-4085)

Cached per frame by a hash of the economy (rs108). What one more constructor adds over H:

- **Metal worth** `worth(m, from, span)`: metal before the armies meet is put in the lab's best fighter (by
  (fighter value - cost) / cost) and priced by `force_value`; the rest is metal at `pM`; never under `m x pM`
  (rs046, rs054).
- **Spare builders:** builders that come free within the constructor's build time, plus constructors being made; the
  new one gets the (spare + 1)-th best job (rs037, rs047).
- **Life:** `(ages of the living + lifetimes of the dead) / deaths`; `lives(t) = exp(-t / life)` (rs047).
- **Prices:** `pe = max(dem_m / dem_e, e_floor)` while energy is short, else `e_floor` (rs034).
- **Energy jobs:** `lives x (useful x pe + (rate - useful) x e_floor) x left - cost - the constructor's value lost` (rs033).
- **Extractor jobs:** spots in bound order with an early stop; upgrades over weaker extractors. The same raid terms as a
  builder's extractor (raid_first, spot_held, retake, kept, rebuild), the metal capped by `want x left + room`, the risk
  `constructor value x (1 - held) x exposure` (rs057, rs107, rs159).
- **Build power:** `over = max(m_inc - dem_m, m_inc + store / work - use)`, `unspent = over - spare x spend`,
  `power = lives(build) x min(unspent, spend) x (H - build)` (rs067, rs072).
- **Result:** best job (0 if none, rs168) + power - the constructor's cost.

### Fighter batch (rs081, rs082, rs087, rs092, rs093)

For each armed option: energy free over time `e_free(t)` limits how many can be made (`by_e`); `batch = min(metal / cost,
by_e)`, at least 1. `n` is doubled from the first batch to the last; for each `n` the return is
`(force_value(d, n, n x cost) - n x cost) / (n x cost)`, the best kept.

`force_value` (army.rs:648): `stakes x (share(ours + these, met) - share(ours, met)) + raid_value`, with the enemy
answering by putting the same metal into its best tier-1 fighter against us (army.rs:749). `raid_value` (army.rs:677):
the stake of our buildings on the raid's side (value + make x H) x the change in our share against the raiders there
(rs052, rs053, rs048, rs050, rs078).

### Choice

All candidates are sorted by value; the first is produced if its value is > 0 (rs051); else the lab stays idle. The
order is recorded in `fac_order` (frame, def, value + 1).

**Log:** `[ANV-FAC] f= execute <name> kind v= face= pM= useM= over= room= raid= meet= lives= dead= held= en= <prior_note> |`
then the top 4 and every constructor and scout candidate `(n r dps hp c)`, and `scout=` (rs160).
