# Towers

[Back to the tree](index.md)

Towers (Sentry, Guard, Twin Guard, Dragon's Claw and other armed buildings) make no decisions of their own: the engine
aims and fires them. Whether and where to build one is a builder job in `jobs()` (econ.rs ~1505-1808), valued like any
other job and ranked in the same list ([builders.md](builders.md)).

## Options

Each armed building the builder can make, at candidate points:

- at each extractor of ours;
- on the ground their raiders cross to reach our buildings: points along each `raid_paths` path (their raider's engine
  path from their base to each building), on our side, every tower range / 2 (econ.rs:1565);
- at frames of this tower already started (the job there is what is left of it; rs087, rs140).

The site is searched within tower range / 2 of the chosen point (econ.rs:1770).

**Citations:** owner 2026-11-30 ("an impenetrable line of combined llts and units ... catch the fish in a net"); Hooked
winners 1415ee6a (a Sentry at (1696,1104) at 0:31, standing all game), f2b2c46a (three at the base mouth by 3:11, a Guard
and a Twin Guard at the middle by 3:02); rs135, rs136 (Incisors and their commander walked that ground unopposed).

## Value (per candidate point; the best point is kept)

```
raid    = the first raid that can stand there (raid_first), or the raid standing there once the tower is up if later;
          before any raider is known, their mix (rs060: valued against their whole army, no Sentry ever built)
worth   = sum over our buildings in the tower's reach of (value + metal they make x left)
have    = our towers already in reach there, as a force;  hp = health of what it covers
t_kill  = hp / raid dps         (how long what stands there lasts)
fighters = ours that arrive within t_kill (they hold it as a tower does; rs062)
held    = share(have + fighters in time, raid)             (with nothing there: share(0,0) = 0.5, see open-gaps)
gain    = max(share(have + this tower + fighters, raid) - held, 0)
v       = worth x gain - cost x (1 - share of an own frame already built)
then:   v = v - guards x exposure - cost x (1 - held) x exposure     (exposure to foe_reach during travel + build)
        x price (the extractor's metal price, econ.rs:2362)
```

A tower that another builder already framed or ordered in reach counts as guarding (`guard=`). Our lab's first fighters,
while we have none, count via `guards_by` (rs170: counting only the first, a Sentry outranked the lab at 0:49).

**Note:** `[worth= have= with= en= bare= guard= covers= frame= at=x,z exp= lost= from=]`.
**Citations:** rs060, rs062, rs087, rs137, rs138, rs140, rs170.

## Towers in other decisions

- `tower_covers(p, b)` (econ.rs:671): whether a seen tower of theirs reaches `p`. An extractor job there is read as lost
  at once and until that tower dies (`tw=1`, `held=0`, `won=0`).
- Safety counts our towers covering a builder or the nearest foe (rs073, rs119; [safety-retreat.md](safety-retreat.md)).
- The army's attack counts their towers on the way and around a target ([army.md](army.md#the-options-the-best-value-per-second-wins)).
- Their towers: a site under one is lost at once (rs133, rs144); a builder's walk through one is priced (`route_fire`, rs111).
- An unseen tower that shoots us is placed as a ghost ([sight.md](sight.md#hearing-an-unseen-shooter-on_damaged-modrs1221-hear_shot-modrs1298)).
