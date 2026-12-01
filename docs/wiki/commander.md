# The commander

[Back to the tree](index.md)

The commander is a builder: it picks jobs by the same search as every constructor ([builders.md](builders.md),
[order-search.md](order-search.md)) and is protected by the same [safety](safety-retreat.md) check. What is specific to it
is on this page.

## Where it starts

Chosen before the game by `choose_start` ([start.md](start.md)).

## The D-gun (`dgun`, mod.rs:1127)

**When:** every slow update, after safety and before the builders. Only when our commander is finished, its D-gun has
reloaded since the last shot (`dgun_at`), and the energy store holds the shot's cost.
**Chooses:** which enemy in sight to fire at, or none.
**Options:** every enemy in sight within the weapon's range.

```
took(unit) = min(D-gun damage on its armour / its hp, 1) x its value      (the part of it one shot takes)
the shot runs along the line from the commander to the target, to the weapon's range, and hits everything within its
area of that line (rs135: four Energy Converters, two Solars and a Radar Tower of ours died in the same second)
gain = sum of took() over enemies in sight within the area of that line
ours = sum of took() over our units within it, now or where their velocity has them when the shot passes
       (rs140: Construction Bot #167 died to our commander 19 frames after the shot)
cost = energy cost / energy per metal
v    = gain - ours - cost
```

**Tie-break:** the best `v > 0`, first strictly better in the order enemies are iterated.
**Action:** `manual_fire` at the target; `dgun_at` = now.
**Log:** `[ANV-DGUN] f= at <name>#id v= gain= ours= cost=` (mod.rs:1217).
**Not seen by it:** enemies on radar only, and enemies out of sight on the line (see [open-gaps.md](open-gaps.md)).

## What its life is worth (`at_stake`, econ.rs:1154)

Under deathmode `com` (the default), the commander's death ends the game. Its stake is
`max(its value, everything we own + our metal income x H)` (rs073: it went 1700 out for an extractor on `risk=0`,
priced at its own 2500 metal, and its death lost the game at 17:21). Under any other deathmode it is its own value.

The stake is used in:

- **Its jobs** (`com_risk`, econ.rs ~2530): for every non-extractor job,
  ```
  reach  = min(ready + distance from enemy_home / raider speed, foe_reach(site))
  back   = distance from the site to the nearest cover (an army member or home) / its speed
  caught = min(back / max(reach, back), 1)
  risk   = stake x (1 - whole) x exposure(reach, busy) x caught
  ```
  where `whole` is the share of the fight our army plus commander hold ([raid-model.md](raid-model.md)), and `exposure`
  is the share of the job's time spent after the enemy can be there. Note `[com_risk=]` (rs075, rs077: a lab 460 from
  home read `com_risk=4821` with no enemy within 2570). Extractor jobs carry their own risk term with the same stake
  ([builders.md](builders.md)).
- **`foe_reach(p)`** (econ.rs:1178): seconds before an armed mobile enemy in sight or on radar now (their commander
  included) can have `p` in reach, less its position uncertainty. Only those seen now: one remembered long ago may be
  anywhere and soon covers the base itself (rs076: every commander job read `com_risk=23379` from 10:55).
- **Fire on the way** (`route_fire`, econ.rs:2605): a job whose walk crosses an enemy tower's reach loses the stake when
  the damage on the way reaches its health, else its value x damage / health (rs111: sent to a Tidal Generator past a
  Guard, it died at 5:01).
- **The cloak on a leave**: worth everything we own x the share lost on the walk ([safety-retreat.md](safety-retreat.md#cloak-on-a-leave-econrs3083)).
- **The army's intercept**: a raider on it is worth all we own ([army.md](army.md#the-options-the-best-value-per-second-wins)).

## In the fight models

- `spot_hold` and `fighters_in_time` count our commander with the army ([raid-model.md](raid-model.md)); `lab_held`
  counts it walking from home.
- Safety: it fights when it wins and holds when nothing outranges it, otherwise it leaves for cover
  ([safety-retreat.md](safety-retreat.md)).

## Their commander

- Learned from the lobby's faction (`their_com`), or when seen (`learn_commander`, mod.rs:202).
- Its start: from the best-reply chain over their box ([start.md](start.md)); its memory is reset when the spot is seen
  empty ([sight.md](sight.md)).
- In `raid_by` it walks from their start from the time it is never seen (rs167) ([raid-model.md](raid-model.md)).
- In the army: part of every guard, and an attack target worth all they own under deathmode com, taken at their start
  while unseen (rs117, rs142; [army.md](army.md)).
- Its clock sets when their first lab and fighter can be out (`their_first`, [raid-model.md](raid-model.md)).

**Citations:** rs073, rs075, rs076, rs077, rs111, rs117, rs135, rs140, rs142, rs144, rs167; owner 2026-11-30 (cloak).
