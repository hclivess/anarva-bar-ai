# Safety: a builder under fire

[Back to the tree](index.md)

`safety(g)` (econ.rs:2752) runs every slow update (0.5 s), before the D-gun and the builders. For every finished
mobile builder that is not an army member (the commander and every constructor), it decides: **nothing**, **hold**,
**fight**, or **leave**, and on a leave whether to **cloak**. A builder it acts on is left out of the job search that
tick (`builders()` skips a builder `under_fire`).

Why: rs065 (the commander stood 18 s on a lab while one Grunt took it from 3724 hp to 0); rs061 (a Leveler killed it at
base on a build, and nothing read that it was hit).

## Inputs

- **Fire on it** (`fire_on`, econ.rs:2726): the damage of the hits recorded by `on_damaged` within the last `2 x SLOW`
  frames (1 s), divided by that window, gives `dps_in`; the attackers are the known enemies among the hits.
- **Coming fire**, when nothing hit it yet (rs077): every armed mobile ground enemy in sight or on radar that is closing
  (its velocity points at the builder) and has it in reach before the builder can reach cover (`t_arrive <= t_safe`,
  where `t_safe` = distance to the nearest of our army members or home / the builder's speed) adds its dps on the builder.
  rs077: 45 of 47 constructors died within 60 s of a leave that began at `t_die=0.2-6`.
- **hp**: its health now (its def health if unknown).

## The fight read

```
run     = the walk into its own reach of the farthest attacker / its speed        (rs071)
t_kill  = run + their hp / its mean dps on them
joiners = every armed ground enemy in sight or on radar not among the attackers that joins before t_kill:
          a mobile one when its walk into reach <= t_kill; a tower when it covers the builder, or the nearest
          attacker within the tower's reach plus ours                              (rs073, rs119)
          (their hp, their dps on us and our dps on them are added; t_kill is recomputed)
t_die   = hp / dps_in
taken   = the damage it takes killing them in turn: sorted by (their dps on us x seconds to kill), each one fires
          until it dies, starting after `run`                                      (rs083)
wins    = taken < hp
```

rs083: the commander left two Instigators 9 times of 12 on `t_die=29.5 t_kill=39.4 foes=2` while they killed a Solar and
two extractors; fought in turn it takes about three quarters of that.

## The choice (in this order)

1. **Help comes in time** (rs079): if it does not win, and some armed mobile unit of ours (not this one) can walk into
   reach of the nearest attacker and kill them all before `t_die`, the builder stays at its post: nothing is done.
   rs079: four Construction Bots fled a Rover at `t_die=23.9` while the commander fought it at `t_kill=13.8`.
2. **Hold** (rs117, rs119): it wins and no attacker outranges it. An idle builder is stopped where it stands (an earlier
   fight order would walk it on); a builder with a job keeps building and fires from where it is. rs117: the commander
   followed one Grunt from minute 2 to 9 onto BARb's half while the Solar it rated v=10296 waited.
3. **Fight**: it wins and either no outranging foe is at least as fast (not `kited`), or it is `chased`:
   `kited` = some attacker outranges it and every outranging attacker is at least as fast as it;
   `chased` = `dps_in x (distance to the nearest cover) / speed >= taken`, so the walk out costs more than the fight
   (rs155: the commander left one Brute 105 times in a row at `t_die=33.7 t_kill=5.0 taken=405` and fell from 2723 hp to
   1711, the Brute following it). The fight order goes to the nearest outranging attacker, else the nearest attacker.
4. **Leave**, in every other case. The destination is the nearest of our army members and home that:
   - stands farther from the threat than the builder (rs068: left "to" the army, which was the fight);
   - is out of reach of every armed ground enemy in sight or on radar (rs074: left for 108 s to a Pawn inside the
     Aggravators' 475 reach);
   - is reached moving away from the threat, not past it (rs076, rs079);
   - home passes the same tests (rs162: the commander walked "home" through a Leveler, an Instigator and a Brute and died).
   With none passing, it walks straight away from the threat until out of every attacker's reach, plus its speed x
   `t_die` (floored at one frame), clamped to the map.

The order is given at most once per slow update while the builder has no job; the builder's job is cleared, so it picks
again once the fire stops.

## Cloak on a leave (econ.rs:3083)

Only for a unit that can cloak (the commander), when leaving (owner, 2026-11-30: "also use the fucking cloak"; rs144:
the commander left at hp=424 with three Grunts on it, faster than it, and died 2 s later).

```
t_go  = distance to the destination / speed
need  = cloak_cost_moving x t_go                     (energy for the whole walk)
worth = (everything we own, when it is the commander and deathmode is com; else its own value)
        x min(dps_in x t_go / hp, 1)                 (the share of it lost on the walk)
cost  = need x p_e
cloak when: no attacker within its decloak distance, the energy store holds `need`, and worth > cost
```

Every unit cloaked last tick and not chosen this tick is decloaked.

## Logs

- `[ANV-SAFE] f= <name> #id hold at (x,z) hp= dps_in= t_die= t_kill= taken= range= foes=` (econ.rs:2992), at most once
  per slow update per unit.
- `[ANV-SAFE] f= <name> #id fight|leave at (x,z) to (x,z) hp= dps_in= t_die= t_kill= taken= foes= [name#id:dps ...]`
  (econ.rs:3127); the bracket lists each attacker with our dps on it (0: we cannot hit it).
- `[ANV-CLOAK] f= <name> #id on at (x,z) to (x,z) t_go= need_e= e= worth= cost=` (econ.rs:3098);
  `[ANV-CLOAK] f= #id off at (x,z)` (econ.rs:3141).

## Fixed numbers here

The hit window `2 x SLOW` (1 s) for `dps_in` and for forgetting hits; the floor of one frame on `t_die` in the
straight-off step. See [open-gaps.md](open-gaps.md).

**Citations:** rs061, rs065, rs068, rs071, rs073, rs074, rs076, rs077, rs079, rs083, rs117, rs119, rs144, rs155, rs162;
owner 2026-11-30.
