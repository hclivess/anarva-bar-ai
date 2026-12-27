# Safety: a builder under fire

[Back to the tree](index.md)

`safety(g)` (econ.rs:3117) runs every slow update (0.5 s, see [frame-budget.md](frame-budget.md)), before the D-gun and
the builders. For every finished mobile builder that is not an army member (the commander and every constructor), it
decides: **nothing**, **hold**, **fight**, or **leave**, and on a leave whether to **cloak**. An armed builder with no
threat on itself may instead go to **rescue** a building of ours under fire. A builder with a threat on it is left out
of the job search (`builders()` keeps only builders whose `threat` is 0 and that are not `engaged` in a fight,
econ.rs:4644).

**Since 2026-12-17** (the owner, after his 3v3 on Lavender Bender where every builder stood under fire till dead: "the
fleeing rule is FUCKED", choosing "retreat to cover"): a builder that neither fights nor stays for its work leaves only to
**cover** - the nearest of our fighters or towers (army members and armed buildings) whose fire reaches the place - and
only when it gets there alive (`t_go` short of `t_die`). With no such cover it stays at its work (the 2026-12-10 rule:
never run anywhere). The commander keeps its own rule; its cover is our fighters, home, and our allies' fighters it can
reach alive (`in_time`, 2026-12-26). The leave line carries `to_cover=1 t_go=`, and the `flee` gate
passes only those.

The commander has one more way out (2026-12-27): when every gun on it outranges it from beyond its own reach, the nearest
place out of all their reaches (`out_of_reach`), a few steps and not a run. Its line carries `step_out=1`, never
`to_cover=1`, also while that walk is kept (the third field of `leave_to`), so the `flee` gate counts it. A foe within the
commander's reach, or one that doesn't outrange it, gives no step. A gun only heard fires at its weapon's own rate and is
remembered for its reload (`Own::heard`, `heard_gap`). v1a175: shot dead by one Wolverine, 7 inside its reach of 710.

Why: rs065 (the commander stood 18 s on a lab while one Grunt took it from 3724 hp to 0); rs061 (a Leveler killed it at
base on a build, and nothing read that it was hit).

```mermaid
flowchart TD
  Hits["on_damaged hits, last 1 s"] --> Threat["threat: fire on it or foes coming"]
  Sight["enemies in sight or radar"] --> Threat
  Threat -->|"none"| Engaged{"in a fight it took?"}
  Engaged -->|"foe still there"| Keep["keep fighting"]
  Engaged -->|"foe gone"| Over["fight over: stop, job cleared"]
  Engaged -->|"no fight, armed"| Rescue["rescue_target: save a building"]
  Threat -->|"dps_in above 0"| Read["fight read: t_kill, joiners, taken"]
  Read --> Help{"help kills them before t_die?"}
  Help -->|"yes"| Stay["stay at its post"]
  Help -->|"no"| Hold{"has a job, wins, nothing outranges, foe near?"}
  Hold -->|"yes"| HoldO["hold: keep the job, fire from where it stands"]
  Hold -->|"no"| Fight{"wins, pays, not kited or chased?"}
  Fight -->|"yes"| FightO["fight order, engaged"]
  Fight -->|"no"| Leave["leave: cheapest cover by fire on the walk"]
  Leave --> Cloak["cloak if the walk's loss beats its energy"]
  HoldO --> Log["ANV-SAFE line"]
  FightO --> Log
  Leave --> Log
  Log --> Hits
  Rescue --> Hits
  click Cloak "#commander"
  click Sight "#sight"
```

## Inputs

- **Fire on it** (`fire_on`, econ.rs:2943): the damage of the hits recorded by `on_damaged` within the last `2 x SLOW`
  frames (1 s), divided by that window, gives `dps_in`; the attackers are the known enemies among the hits.
- **Coming fire** (`threat`, econ.rs:1968), when nothing hit it yet (rs077): every armed mobile ground enemy in sight or
  on radar whose line of travel passes within its reach of the builder ahead of it, and whose arrival there
  (`t_arrive`, from where its reach first touches the builder on that line) comes before the builder can reach cover
  (`t_safe` = distance to the nearest army member or home / the builder's speed), adds its dps. A builder standing at a
  frame that finishes before the raider arrives (`frame_left`, econ.rs:3002: the build time left at its own build power)
  does not count that raider (rs183: three Construction Bots left frames 82-91% built for one Gator). rs173: any heading
  with a part toward the builder read as coming, and two Construction Bots left a Grunt 1400-2300 off 31 times.
- **hp**: its health now (its def health if unknown).
- **At ours** (`at_ours`, econ.rs:3139): an armed mobile enemy with finished buildings or constructors of ours in its
  reach (its range plus what it moves between two shots), while the builder reaches it before their lives under its fire
  (summed hp over its dps against each) run out. Asked only of what it fired on now, a Grunt chasing a constructor
  out of reach read `on_ours=0` and the commander held 760 off while it took the extractors (v1a31 f=5505-7125, v1a32
  f=13680-14760). It stands
  at what it fires on, so the fight comes to us at any speed and every weapon lands (rs203, rs204, rs205, rs214, rs215).
- **Fire share** (`fire_share`, econ.rs:2983): a joiner busy at our buildings spreads its shots over what of ours stands
  in its reach (rs217: three Thuds razing our lab read `dps_in=656` against the 30 a second the commander lost).

## The fight read

```
land(e) = our dps on it; for a mobile foe at least as fast as us, read at the distance it stands now
          (min of its reach and its distance), else at our full reach               (rs263 f=12330-12570)
          a foe `at_ours` is closed on: every weapon, the D-gun too                   (rs205)
stand   = the one place the fight is fought from (`fights_from`, `closes_to`): in reach of every weapon for a foe
          `at_ours`, else of the longest. Towers are counted there and the fight's walk ends there (v1a178 f=18375)
run     = the walk into our reach of the farthest attacker (from where its reach begins, or nearer) / speed  (rs071, rs171)
t_kill  = run + their hp / our mean dps on them
joiners = every armed ground enemy in sight or on radar not among the attackers that joins before t_kill:
          a mobile one when its walk into reach <= t_kill; a tower when it covers the builder, or the place it
          would shoot the nearest attacker from (`stand`, v1a177 f=11385)                              (rs073, rs119)
          (their hp, their dps x fire share on us and our dps on them are added; t_kill is recomputed)
          a mobile one out of sight counts too, where we last saw it (one proven gone is dropped from memory):
          vs103 f=38550, the commander fought a Mauser 900 off with a Goliath and a Banisher 400-600 away out of
          sight, 3,737 hp to 449 in 7 s
t_die   = hp / dps_in
taken   = the damage it takes killing them in turn: sorted by (their dps on us x seconds to kill), each one fires
          until it dies, starting after `run`; one it cannot hurt fires until the last killable one is dead;
          none killable: infinite. Our damage is the same measure as in t_kill, where the foe stands
          (`dps_ours_at`, v1a177 f=11385); the D-gun's store is shared over all foes   (rs083, rs217, rs243)
wins    = taken < hp
```

rs263: a Leveler with 213 hp left, 293 off and inside the commander's 300 laser, read `dps=0 t_kill=inf` at its own
reach alone, and the commander took its fire from 1887 hp to death without a shot.

A slower foe fires on the walk while it is in its reach and, when the end is no cover (home under fire, the walk off)
and still in its reach, on past it for `t_die`: counted on the walk alone, home 10 off under a Sumo and three Thuds read
`18346` against `957666` for the next cover (vs106 f=59400-60660).

## The choice (in this order)

1. **Help comes in time** (rs079): if it does not win, and some armed mobile unit of ours (not this one) can walk into
   reach of the nearest attacker and kill them all before `t_die`, the builder stays at its post: nothing is done.
2. **Hold** (rs117, rs119, rs179, rs186, rs197): it wins, nothing outranges it, and the nearest foe is in its reach, or
   fleeing (at least as fast, moving off, not at ours), or coming at it, or outpacing it now (moving faster than it, not
   at ours). An idle or fighting builder is stopped where it stands; a builder with a job keeps building and fires from
   where it is. A foe outside its reach shooting a building of ours is not held against (rs179).
3. **Fight**: it wins, the fight **pays**, and it is not `kited` or it is `chased`:
   - `kited` = some attacker outranges it, and every outranging attacker is at least as fast, not at ours, and moving off
     (rs177: Thuds shelling our labs are walked to);
   - `chased` = `dps_in x (distance to the nearest cover) / speed >= taken` (rs155);
   - `pays`: a fight nothing of ours needs (no foe at ours) by the commander when its death ends the game is its own
     choice: the price of what it kills (`priced`) must beat `taken / hp x at_stake` (rs246: `taken=1630` of 2931 for one
     tower in their half). Logged as `chose=kill/give`.
   The fight order goes to the nearest outranging attacker, else the nearest attacker; the builder is `engaged` with
   those foes and their distances.
4. **Leave**, in every other case. The candidates are every army member and home that is out of reach of every armed
   ground enemy in sight or on radar (rs074), the straight-off point (away from the foes' dps-weighted centre, out of the
   longest reach plus `speed x t_die`, clamped to the map; rs243), and, for the commander, home even when under fire (as
   no cover; rs246). Each is priced by the fire taken on the walk (`walk_fire`):
   - a foe at least as fast fires the whole walk and after it, until what stands at the place kills it (`after`: our
     armed fighters whose reach covers the place, each chaser in turn, at most `t_die`); a place with nothing armed
     ends no chase (rs263: the commander "left" 9 off to home with nothing armed left there, a Leveler kept firing, dead
     at 6:59);
   - a slower foe fires while the walk is in its reach, sampled every shortest reach along it (rs076);
   - a remembered foe out of sight fires from when it has walked into reach and turned (its walk counts like its turn),
     a tower from when our walk enters its reach: counted from the first second, the commander read `dps_in=1169
     t_die=3.2` at full hp with one Gator 742 off and the rest 73-108 s away, and stood till dead (vs104 f=41460);
   - the straight-off point is not the only way off: the ways within a right angle of straight, a shortest reach of
     theirs apart, each ending as far out of their reach as it can. Clamped to the map, the one straight walk slid into
     the map's corner with its back to the wall (vs104 f=41460 `cover=[... (0,6144)]`);
   - for the commander when its death ends the game: that fire as a share of hp times `at_stake`, plus `com_risk` along
     the way (rs246: a Pawn deep in their half read as the cover).
   The cheapest wins, ties to the nearer; the first four are logged as `cover=[...:price/fire]`. A price that is the
   commander's whole stake reads the same for every cover past its hp, so the fire taken ranks those covers next:
   otherwise the nearest won, and it changed each tick as the commander walked (vs103 f=38655-38865: four covers at
   `47485`, 180 elmos in 14 s, dead at (2039,3577)).

The order is given at most once per slow update while the builder has no job (or fights); a fight keeps the job
`Fight(to)`, a leave clears the job, so it picks again once the threat passes. A constructor leaving an extractor keeps
its claim (`leave_claim`, rs187). A leave keeps its end (`leave_to`) while that end is still out of every foe's reach:
an army cover slides with the army, and re-picked each tick it was a new move every 15 frames, each one a queue read
again (gate02 replayed, 18:00-18:10: `armck #3333` from one Bandit, its queue asked 81 times in 300 frames). A kept
end now under their reach is kept too while no other cover ranks better: the walk out is still the best walk.

**A fight that ends.** With no threat on it, an `engaged` builder keeps its fight while one of its foes is still in sight
or radar no farther off than when the fight began; once none is, the fight is over: it is stopped and picks again (rs180).

## Rescue: a building of ours under fire (econ.rs:4199)

An armed builder with no threat on itself (in practice the commander) weighs every building of ours, frames included,
under fire (`rescue_target`), as a player sends the commander at the raider on the lab (rs174):

- the attackers, plus (for the building it is already going to) every armed enemy in sight in reach of it and the
  raiders it came for while unseen;
- the fight line as in safety, with everything in sight or radar that reaches the building before the fight ends
  joining it (rs245), each at the pace it closes on the building, a standing or leaving one never (`later_by`, v1a187:
  of those closing 47 in 100 came in time, of those standing 7); a foe it can't hurt: refused (`unhurtable`); `taken >= hp`: refused (`dies`);
- `worth = here + raid + kill`: the building and its rebuild time if reached before it falls (`t_go < t_b`), the raid it
  stops (their dps on our buildings x metal per hp until another armed unit already answering would kill them, capped at
  what stands; rs216, rs218), and the raiders' value when we kill them first;
- `cost = rate x (2 t_go + t_fight) + hp spent x value per hp`, `rate` the value a second of its job made.

The best positive net is taken: `attack #id` on the first foe in kill order when it is seen and no faster than us
(rs176: a Rover at 146 is not chased), else a move to the building. A threat on the rescuer ends the rescue with a stop
(rs176).

## Cloak on a leave (econ.rs:3961)

Only for a unit that can cloak (the commander, a Spy), when leaving (owner, 2026-11-30: "also use the fucking cloak"; rs144:
the commander left at hp=424 with three Grunts on it, faster than it, and died 2 s later).

```
t_go  = distance to the destination / speed
need  = cloak_cost_moving x t_go                     (energy for the whole walk)
worth = (everything we own, when it is the commander and deathmode is com; else its own value)
        x min(dps_in x t_go / hp, 1)                 (the share of it lost on the walk)
cost  = need x p_e
cloak when: no attacker within its decloak distance, the energy store holds `need`, and worth > cost
```

A cloak put on is kept (`safety`, the end of the pass):

- for the walk it was weighed for, until the unit is within one look's walk of where it was going;
- at a stand (`stay`), while the same weighing holds at the standing cost: `cloak_cost x t_die` in the store and worth
  less than the unit as often as a forecast that far ahead came true (`threat_came`);
- on a look where nothing is heading for it, while one of theirs (armed, mobile, on the ground, in sight or on radar,
  with damage on it) can have it in range before it could walk to cover: `distance <= reach + its speed x t_safe`,
  `t_safe` the walk to the army or home, the horizon `threat` itself reads. Weighed at one look's standing cost
  (`cloak_cost x (SLOW + order_delay)`) against the unit's value x `threat_came(time that one needs)`.

The threat counts who is heading for the unit, and an army passing through our base heads for it on one look and past
it on the next: taken off at each quiet look and at each walk's end, a Spy cloaked and uncloaked 17 times in a minute in
their sight (the gate's game in memory, 17:00, `#3429`). The `off` line says why: `near=-` (none of theirs can reach it
before cover), else the one that can, how far it is against how far it reaches, the chance, and the store.

## The verdict of a walk out is kept by the rescue

`safety` and the rescue (`rescue_target`) each forecast the same fight. When safety sends an armed builder out of a
fight (`leave`), the foes it left are kept with their health then (`Brain::left_foes`); while every one of them still
stands with no less health, the rescue does not send the builder back to a building those foes are on
(`[ANV-RESCUE] none: ... left ...: the fight it walked out of stands`). The entry ends on a `fight` or a `stay` (a
verdict of safety's own), or when one of them dies or is hurt. Before it, the commander walked out of one Sumo and back
to the building under it ten times in a minute (the gate's game in memory, 21:00).

## Logs

- `[ANV-SAFE] f= <name> #id hold at (x,z) hp= dps_in= t_die= t_kill= taken= range= foes= near= reach= fleeing=
  coming= outpaces= on_ours=` (econ.rs:3654), at most once per slow update per unit.
- `[ANV-SAFE] f= <name> #id fight|leave at (x,z) to (x,z) hp= dps_in= t_die= t_kill= taken= fin= e_free= dps= foes=
  [name#id:dps@dist ...] line=[ #id:fire/secs ...] chose=kill/give cover=[home:shot (x,z):price ...]` (econ.rs:4044);
  `fin` is the frame's seconds left (`-`: none).
- `[ANV-SAFE] f= <name> #id stay at (x,z) dps_in= t_die= foes= fire= hp= t_go= work= worth= job= cover=[...]`: a builder
  with work where it stands (`job=` build, assist or reclaim) that would leave stays at its job instead when the walk to its best cover takes longer than it has left to live
  (`t_go >= t_die`: it dies on the way anyway) or costs more work, there and back at its job's rate, than the builder is
  worth. A walking builder builds nothing (owner, 2026-12-08). One already walking out is stopped so the pick gives it its
  work back. The commander keeps its own pricing (its death ends the game). v1a19: 5 of 7 builders lost died within a
  second of a leave, each sent off 16-132 times. A builder with no job there leaves: standing it builds nothing and dies
  for nothing, walking it draws the raider off our buildings (v1a20 replayed to 20:00: 399 of 711 stays had no job; 30 of
  38 builders lost died within 0.6 s of a stay).
- `[ANV-SAFE] f= <name> #id fight over at (x,z)` (econ.rs:3182).
- `[ANV-RESCUE] ... to (x,z) attack #id|move rate= [save=... walk=]` (`walk=`: for the commander when the stake ends the game, `com_risk`'s price of the walk and the site; sim rd11b: a rescue walked it into a Toaster's reach), `... done`, `... none: <building> <why>; ...`
  (econ.rs:3245, 4316, 5375).
- `[ANV-CLOAK] f= <name> #id on at (x,z) to (x,z) t_go= need_e= e= worth= cost=` (econ.rs:3981);
  `[ANV-CLOAK] f= #id off at (x,z)` (econ.rs:4112).

## Fixed numbers here

The hit window `2 x SLOW` (1 s) for `dps_in` and for forgetting hits; the floor of one frame on `t_die` in the
straight-off step. See [open-gaps.md](open-gaps.md).

**Citations:** rs061, rs065, rs068, rs071, rs073, rs074, rs076, rs077, rs079, rs083, rs117, rs119, rs144, rs155, rs171,
rs173, rs174, rs176, rs177, rs179, rs180, rs183, rs186, rs187, rs197, rs203-rs205, rs214-rs218, rs243, rs245, rs246,
rs263; owner 2026-11-30.

### A walk out of fire is always sent (v1a176)

`army_go` sends no new order for a place that is the same as the last (`same_place`: within our own gun's reach), and none
when the unit's ten orders of the minute are used up (`walk_waits`). Safety's walks differ in four ways:

- A place off a tower's reach is not the same as one inside it, however near (f=8805: 87 apart, the Sentry's reach between
  them, and the commander walked on into it).
- A leave goes though the minute is full (f=9015-9180: refused seven times, 1,081 health lost). The churn gate counts it.
- Once the unit stands at its last place, the next is the same only within a step (`same_within`): a fight's place is chosen
  at the edge of our reach (v1a185 f=26085-26590: 98 on, never sent, and the commander died where it stood).
- A fight waits for room in the minute only over an order still under way (`fight_waits`; v1a185 f=26130-26415).

### Time to die counts the raider's walk (v1a22)

`t_die = fire_at + hp / dps_in`. `fire_at` is the seconds before the first fire lands: 0 for fire already taken, else the
walk of the nearest raider read as coming by its heading (`threat`). Taken as firing at once, three Grunts 900-980 off
read `t_die=4.1` against ~14, and a Construction Bot stayed and left by turns as one Grunt came in and out of the count
(v1a21 #21254, 103 leaves; 731 leaves in the game, 13 of 16 builders lost within 1 s of one). Logged on the `hold`,
`stay` and `leave` lines as `fire_at=`.
