# Builders: who picks, and the job list

[Back to the tree](index.md)

Every mobile builder (the commander and every constructor) uses the same job search. `builders(g)` (econ.rs:4510) runs
once each slow update (every 15 frames, 0.5 s), after [safety](safety-retreat.md) and the [D-gun](commander.md)
(mod.rs:2292-2317). It does not weigh the builders itself: it queues them, and `pick_next` (econ.rs:4743) weighs one
builder a frame over the frames up to the next slow update ([frame-budget.md](frame-budget.md)).

```mermaid
flowchart TD
    slow["Slow update every 15 frames"] --> stuck["Stuck walk check"]
    stuck --> idle["Idle builders, no threat, not engaged"]
    idle --> queue["Pick queue, free builders first, one helper"]
    queue --> next["pick_next: one builder a frame"]
    next --> weigh["weigh_builder"]
    weigh --> dropped["Dropped build cleared, ANV-DROP"]
    dropped --> jobs["jobs: every option valued"]
    raid["Raid model"] --> jobs
    jobs --> towers["Tower jobs"]
    jobs --> labs["Lab jobs"]
    jobs --> adjust["Frame risk, builder risk, route fire"]
    adjust --> search["Order search"]
    search --> wreck["Wreck worth more a second"]
    wreck -->|"yes"| reclaim["Reclaim order, ANV-RECLAIM"]
    wreck -->|"no"| pick["ANV-PICK log"]
    pick -->|"positive job"| build["Build order, claim"]
    pick -->|"nothing pays"| help["Help or found nothing"]
    build --> watch["Order watch"]
    watch --> idle
    help --> idle
    next -->|"cut short"| queue
    click next "#frame-budget"
    click queue "#frame-budget"
    click raid "#raid-model"
    click towers "#towers"
    click labs "#labs"
    click search "#order-search"
    click watch "#orders"
```

## No fixed opening; the enemy's tier (`decided`, econ.rs; `choose_start`, start.rs)

There is no opening table (owner, 2026-12-08: "remove static openings"; `opening_gen.rs` and `tools/gen_opening.py`
are gone). The start is the box point whose reachable spots are worth most (`choose_start`), with a start an ally sent
before us left to it; every building from the first is the same live decision as later on (`decided`: what is short,
energy, metal or both, and what spends it).

**Paid back sooner than waiting.** An energy producer is held only where its own price makes a shortage deeper. One that is
built and has given its energy back before any other producer could stand is never held (`repaid_first`, in
`Brain::e_decide`): a Tidal Generator's 200-250 energy comes back 3 s after it stands. A Fusion Reactor draws for a minute
first and is still weighed by the shortage. Each hold is logged with the kind's name (`[ANV-EHOLD] ... kind=`).

**Both short.** With energy and metal both short the options are both: energy producers and extractors, weighed against
each other by the plan search, instead of whichever gap is larger alone (sim t2f: the commander's lab then extractor after
extractor at 0 energy).

**What pays the spend, and the first lab.** Nothing short (the store thrown away) offers what spends it and the
energy that pays it, never extractors or converters: spending alone put the Vehicle Plant up at 0:19 with no extractor
and no energy (sim m1v1a, first armed unit 3:46). With no lab of ours, done or under way, the labs of our tier join every
short decision: without them the commander planned Solars and extractors alone to 5:00 (sim m1v1g). The plan search
orders them; in memory on vs115's tape the commander now puts up 3 extractors and 2 energy before its lab (done 81 s)
and its first armed unit at 82 s, where the same-map 1v1 winners have 2-3 and 2-3, 56-71 s and 77-120 s (sim m1v1h).

**The enemy's tier** (owner: "enemy going t2 and t3 are your greatest worries and should influence your build order").
Their tier is the floor of the `techlevel` of what we have seen of theirs (the Air Plant's 1.5 is tier 1). We go up a tier
once theirs is seen above ours: ours stands in its build time at every builder's power, well inside theirs at their own,
so an answer on sight keeps ours level.

Until 2026-12-11 we also went up once what they *could* have spent unseen (their unseen buildings less what their income
shows, plus their income while ours stands) reached their next lab's cost. That forecast never closed: in 30 real games
against BARb it fired at 4:10-11:00 while their tier 2 was first seen at 12:30-25:00, or never in 7 (v1a01-v1a32); the
metal was Air Plants, labs and towers. Our tier-2 lab at 6:52 took the metal of the army and towers the Comet Catcher
winners built (none of the three built tier 2 by 18:00), and its Platypus broke the composition gate (sim es23). Tier 2
for its economy (advanced extractors) is the metal-short decision's. Log: `[ANV-DECIDE] ... tier {ours} against
theirs {theirs}: ours stands in ... s`.

**Metal thrown while energy is short** (`decided`): the energy makers are paid in metal and put up at the builders'
pace, so the metal thrown is free build power. The energy-short decision then weighs the Construction Turret too
(`jobs/nano.rs` values the power it adds). With energy alone, 42 Solars went up and 1,029 metal was thrown 9:00-10:00
(sim es27, the `spill` stop); with it, 714 (es28: the first turret stood at 9:49). Log: `energy short (gap ...,
metal thrown N)`.

**Energy thrown, bounded**: the energy the plan throws away counts only over the time it is run (`run_plan`, `run_now`),
not its unseen tail.

**A refused site falls through** (`jobs`, econ.rs). The decision's one site (the job nearest the player's place) is
checked against the engine-refused list (`refused`: builder, def, site, pushed when an order was "never held") inside
`jobs`, so a refused site leaves the decision to its other sites, or to the next decision. Before, the pick dropped it
after `jobs` and was left with nothing, every pick of the game: v2a01 (2v1, Comet Catcher), team 1's commander lost its
Solar at f=1156 (`can_build=true`) and stood idle 0:38-3:04 (its lab at 323 s, winners 70-82 s); team 0 had 51 of 56
picks empty and one extractor all game.

**Allies' extractors are taken** (`extractors`, econ.rs; `World::ally_bld`, world.rs). With an ally on our side, every
friendly unit not ours is read (`getFriendlyUnits`, its def once, a building's place once) and pruned to those still
listed; an ally's extractor joins `theirs`, so its patch is no open spot for us, and a spot nearer an ally commander's first place (its start,
`World::ally_home`) than ours is left to it. Before, v2a01's team 0 ordered an
extractor at (1952,1760) next to its ally's at (1872,1776), refused by BAR's `cmd_mex_denier` gadget, the start of its
freeze.

## Who picks (`builders`, econ.rs:4510-4688)

**Stuck walks first** (econ.rs:4516-4583). A builder walking to a build site whose path length to it has not shrunk for
longer than the rest of the walk at its speed plus `order_delay` (and that has not been hit or engaged meanwhile, and whose clock is not older than its job: a walk is timed from its
order, so a builder sent back to a site after the safety check sent it off starts afresh) is
stopped, and so is one standing still with way left, unless an unfinished frame of ours stands within 64 elmos of its
site (64 is the distance; until 2026-12-08 the test read `64 x 64`, any frame within 4,096), and one within its reach
of such a frame is never stopped, standing or shuffling (v1a11 f=2310: the commander's extractor frame dropped as out of
reach while built from 161 off; a builder builds from beyond the computed reach, rs189: without that, sim self124 had 81 false stucks; vs96: the
walled commander stood 80 s and was never called stuck, since its path length could not shrink while it stood). Either is
stopped, its claim released and its job cleared; the site goes on `no_reach` for its path type, so `jobs()` leaves it
out (econ.rs:2678). **Log:** `[ANV-STUCK] f= #u site (x,z) best= for N s: out of reach` (econ.rs:4570).

Since 2026-12-24 a late walk has three answers (`late_walk`), not two. The engine's course gets there: it walks on
(`[ANV-ROUND]`). The course falls short, but our own ground, every building on it, has a way: the builder is caught on
something, so the same order is given again and nothing is barred (`[ANV-CAUGHT]`); caught again with no gain, or with no
way on our ground either, the site is barred as above. Read as "no way" every time, 7 of the 9 sites barred on Salt Reef
(2026-12-24) could be reached.

A builder is queued this update (econ.rs:4587-4631) when all hold:

- it is finished, a builder, mobile and not a factory, and not an army member;
- its job is free: `None`; an `Assist` older than one slow update (a guard never ends, so the engine never calls it idle,
  rs040); a `Reclaim` with no orders left once `order_delay` has passed; or a `Build` with no orders left that is not in
  flight on the [order watch](orders.md) (rs042);
- nothing threatens it: `threat(g, o, army)` (econ.rs:1968) is the fire it takes, or, not hit yet, an armed enemy whose
  line of travel passes within its reach of the builder and that gets there before the builder reaches cover (rs077,
  rs173). Such a builder is the safety check's ([safety-retreat.md](safety-retreat.md));
- it is not in a fight it took on (`engaged`; rs183).

**The queue** (econ.rs:4664-4707). The builders are sorted by (waits, last weighed): builders with nothing to do first,
then the ones that wait, the longest unweighed first. A builder waits when it is helping (`Assist`), or when its last
weighing found nothing it could take or help (`found_nothing`; rs266: two such builders headed all 120 queues of a
minute). Only one waiting builder is queued per update: a helper is building already, so weighing it again only asks
whether a better job came up (rs228: 40 helpers weighed every update took 170 s of compute per game minute). A pick cut
short in the last update goes first (`pick_cut`). A waiting builder is weighed again only when its inputs changed: the
weighing keeps its key (`PickKey`: the wrecks, our base (a building or a non-fighter made, finished or lost), the
enemies known, the claims and the economy's class), and the same key ends the search as `unchanged` (gate14 replayed,
minute 22: 120 weighings, 118 of them on unchanged inputs). A claim taken by another builder since counts as unchanged:
it only takes a site away, and a helper with no job worth taking keeps helping. Only a claim it saw let go is news (gate14
replayed: 107 claim-only re-weighings, 64 after). Each re-weighing logs what moved: `[ANV-PLAN] f= u= weighed again:
wrecks+base+enemies+claims+economy`. Claims of builders no longer building that def are released
(econ.rs:4723).

One builder is weighed a frame, by frame number, never by the clock: weighed all on the slow update's frame, ~7 builders
at ~40 ms each made that frame 300 ms (rs266 replayed, team 1 at 30:00), and a cut by wall time made the same game choose
differently on another machine (rs264; owner, 2026-12-02: "i think the catch up actually ruins your entire decision
tree"). How a pick is cut and resumed: [frame-budget.md](frame-budget.md).

## The pick (`pick_next` econ.rs:4743, `weigh_builder` econ.rs:4875)

`pick_next` pops the queue, skips a builder that died, joined the army, engaged, or was given a new job since it was
queued (`job_frame` changed), refreshes its position and health, and calls `weigh_builder`. If the pick ran out of its
share of cache misses (`miss_over`), the builder goes back to the head of the queue and resumes on the next frame with
its job list (`pick_jobs`) and the plans already played (`plan_seen`) kept; otherwise both are cleared
([frame-budget.md](frame-budget.md)).

`weigh_builder`:

1. **Dropped build** (econ.rs:4877-4918): a `Build` job with no order left and not in flight is cleared and its claim
   removed; `[ANV-DROP] f= u= <name> at (x,z) after N frames, builder at (x,z) can_build=` (econ.rs:4909) when nothing
   stands there (rs043, rs079). See [orders.md](orders.md#dropped-jobs).
2. `jobs(g, eco, bid)` (econ.rs:2027) values every option of this builder (below), unless a cut pick left its list in
   `pick_jobs`. Sites in the refused list are removed ([orders.md](orders.md#refused)).
3. Sorted by `value / busy` (value per second of the builder's time; `busy` = travel + build) (econ.rs:4959).
4. More than one positive job: the [order search](order-search.md) picks the first (econ.rs:4971-5641).
5. **A wreck first** (econ.rs:5777-6081): `reclaim_best` (econ.rs:6688) gives the wreck or rock most worth the builder's
   time (metal at pM, energy at pE, over the walk and the reclaim; only where no seen fighter of theirs reaches it before
   the builder is done, and never under a tower's guns: `foe_reach` reads an armed building as reach 0 inside its
   range and none outside, a building seen once kept where it was after it leaves sight (sim self92: a Sentry sited in a
   remembered Exploiter's reach, rebuilt 2,272 times); rs192, Hooked winner 1415ee6a reclaimed Solar wrecks 2:52-3:55).
   A wreck their resurrector can reach within the horizon (`their_rez_reach`: a seen one walks from where it is, an
   unseen kind seen before from their start; `t_rez=` in the log) is worth at least the unit it would raise
   (`Feature_getResurrectDef`, read once per wreck): left, it comes back as their army (vs106: 26 Graverobbers raised 113
   units, 107 of them our losses, while every wreck read `deny=0`).
   A builder that can resurrect raises the wreck (`raise=worth/seconds`) where the unit is worth more than the scrap by more
   than the extra seconds would earn (`raise_pays`, 2026-12-29): its other work, or, while more wrecks pay than there is time
   for, what those give, and no more than this trip does. By worth a second scrap always won. The builder's risk (`risk=`, its chance `dies=` and
   parts `at= way= fire= unseen=`: at the wreck, on the walk, their towers, foes nobody saw) is its death's share of its stake.
   A raider we see comes as often as such did this game, one we don't at this game's rate (`killed_there`, the buildings' rule).
   The wreck's yield counts for the chance it lives, plus what it brought in before the foe came (`wreck_worth`): taken whole, 77 of 83 Farks were sent past their
   Goliaths at `way=0.92` and shot on the walk (sims seed_od46_1, seed_od47_1). When its value per second beats
   the leading job's: `[ANV-RECLAIM] f= u= feature F at (x,z) v= t= rate= over <kind> rate=` (econ.rs:6471), a reclaim
   order, job `Reclaim`, one wreck at a time: the next wreck from where this one lies is weighed once for its rate (kept as
   the plan's `wreck_rate`) and ordered at the builder's idle, on the wrecks as they are then. The whole field queued at once
   searched it in one frame, each search against the ones queued before it (v1a29 10:02: 220 wrecks, 496 s of work, a 445 ms
   frame). The wreck ordered (`reclaim_queue`) is taken for the other builders and let go at the builder's next pick. The order the pick searched is kept as the builder's plan, to begin when the wrecks are in (its forecast's clock held for the queue's seconds); a wreck worth more found while following a plan is reclaimed the same way, the plan kept. Thrown away, the same builder searched everything again after each wreck (gate06 24:00: four searches of 237-431 economy runs in 120 frames).
6. A builder already on an order (helping, or a guard or walk of no job of ours) with no positive job keeps it; a helper's
   `job_frame` is reset (it waits its turn again), any other is marked `found_nothing` (econ.rs:6488-6498).
7. **Log:** `[ANV-PICK] f= u= H= pM= pE= dem=m/e upkeep= mInc= mFull= spend= room= nosite= | what:name@x,z v= t= note`
   (econ.rs:6539): the top three jobs, then the best of each other kind. `nosite=` names the options with no site found
   this pick (`site_miss`).
8. A producing lab worth more than the lead job takes the builder (`assist_lab`, [Lab assist](#lab-assist-assist_lab-jobsnanors)). No positive job and no lab to help: the builder repairs the hurt unit of ours that gives back the most worth a second (`repair_pick`: value x missing health share, less what the builder risks on the way and there, `mend_risk`, over the walk and the engine's repair time; free in BAR; `Job::Repair` then waits as a helper does), else it waits (`found_nothing`). Otherwise the first job is ordered (econ.rs:5529-5570): `g.build(builder, def,
   pos, facing)` (facing from `facing_for`, [labs.md](labs.md)); a non-zero return is logged `[ANV-ORDER] f= u= build
   <name> at (x,y,z) ret=` (econ.rs:6587). The builder's older watch and late entries are dropped, the new order goes on
   the [order watch](orders.md), the site is claimed, and the builder records `spend = cost / busy` and
   `vpm = (face + worth) / worth` (face value, so a job priced by pM or pE does not feed its own price). What a job may lose is
   taken off the face at the face's own prices (`Pick::lose`, `Eco::at_face`): v1a180's extractor ranked last at pM=14.

**Tie-break:** sort order; among equal values, the order `jobs()` produced them (the builder's option order).

## The job kinds (`jobs`, econ.rs:2027-3725)

Options are classed (econ.rs:2065-2079) as extractor, lab, nano (immobile builder), tower (armed), converter
(`energyconv_capacity`), radar, energy, other. Mobile options and those at their `max_this` are skipped. Each job is a
`Pick { def, pos, value, face, busy, what, note, from }` (econ.rs:207); `face` is the value at a metal price of 1 (what
the job is worth before scarcity), `from` when it begins to hold something (a tower: when a raid can be there).

`h` is the [horizon](valuation.md); `left = max(H - travel - build, 0)` is the time the job stands within H. A site out of
reach (`travel_secs` infinite, see `[ANV-STUCK]`) is no job (econ.rs:2678).

### Extractor (jobs/mex.rs:15-303)

**Where:** a spot stands on the middle of its metal patch (the map's metal layer, `metal.rs`, read once), and an open
spot's extractor goes to the patch's edge nearest the builder (or the player's place) that still takes every square
(`Brain::mex_place`, `Patch::near_edge`): the engine takes a square whose centre is strictly inside the range, so the
whole patch is had from ~90 elmos out, and the walk is that much shorter. Same-map players do this: of 173 places, 31
on the middle, the rest ~86-93 out toward their base (`tools/map_metal.py`, 2026-12-07). Without the layer (older
tapes) the spot is the engine's.

**Options:** every open metal spot and every spot of ours whose extractor extracts less than this one, not claimed (an
upgrade); found once a frame per extractor def (`cv_open_spots`, econ.rs:5551). An open spot behind a
nearer one worth taking waits (`in_line`); an upgrade never does: a bare spot among foes hid them all (v1a200, 130 of 389 picks;
`[ANV-UPS]`). An upgrade is ordered at the old
extractor's exact position: BAR's `cmd_mex_denier` refuses an extractor order with an allied extractor within the
spot's radius unless the order stands exactly on it, and the old extractor is rarely at the spot's centre (vs100: 58 of
58 Moho orders `[ANV-DROP]`; vs101: 6 Moho frames in 41 minutes). Players' Mohos stand at distance 0 from the
extractor they replace in 1,108 of 1,351 cases (`built`, `runs/replays.db`). On finish BAR destroys the old one and
refunds its metal (`unit_mex_upgrade_reclaimer`). That removal (no attacker, an extractor of ours that extracts more
within 10) is not a building lost: it is counted with the eaten (`on_destroyed`, mod.rs) and lets go no plan (vs102: each
finished Moho sent its builders to a full search, `replanned (a building lost on its ground ...)`).

**A job is done when its building is, not when its order is.** The plan keeps the job it last sent (`Plan::issued`); when
the builder comes free again and our unfinished frame of that job still stands, the job goes back to the plan's front and
the builder returns to it (`[ANV-PLAN] f= u= back to its frame: name@x,z`). Before, a safety retreat or an order cut
freed the builder, the plan popped the next job and the frame was left to decay (vs102: 16 Mohos begun, 5 finished). In
memory (vs100 tape, 30 min): self155 left 23% / 69% of the buildings begun unfinished, self160 15% / 52% (241 returns).
**Inputs:** travel and build time, metal of the spot x (extracts - the old extractor's), the
[raid model](raid-model.md) (`raid_first_memo` est/raid.rs:546, `spot_held_memo` est/hold.rs:17, `retake` est/hold.rs:143,
`raid_by` est/raid.rs:276), the spot's own record (`spot_life` econ.rs:4161, `spot_odds` econ.rs:4180), whether a seen tower
of theirs reaches the spot (`tower_covers`, est/raid.rs:78), whether anything of theirs besides a raid fights for it
(`defenders`, est/raid.rs:105), and `at_stake` of the builder (econ.rs:1178).
**Value:**

```
gm, ge = metal/s and energy/s gained (an upgrade: the difference with the old extractor)
safe   = seconds of the stay before their first raider can arrive, clamped to [0, left];
         0 when their tower covers it or a defender of theirs is there
held   = share of the first raid we win there (spot_held); 0 under their tower
back, won = retake: when our fighters are back, and the share they win against the raid grown by then (rs070, rs159)
again  = max(left - safe - back - build, 0)      (time after a retake, the extractor rebuilt)
spot_kept, met = the spot's record: the stay it is kept, and the share of builds there a raid met within a build
kept   = min(safe + (left - safe) x held + (1 - held) x won x again, spot_kept)
pair   = the best tower of this builder beside it (below); kept becomes kept_t, guard_m its cost
share  = kept / left
commander, when a constructor could take it: kept = min(kept x lead / left + saved x rest x share, kept), paid = 0
         (lead = the other builder's time there - travel - build; saved = a constructor's build of it; rest = the other
          open metal over this one's; rs171, rs172); otherwise paid = the extractor's value
rebuild = value x (1 - share) x won   (only when again > 0)
reach  = min(their raider's arrival, foe_reach)
held_b = constructor: its own hold at the spot (a hidden extractor, its builder seen, rs111);
         commander: the hold against whatever of theirs reaches the spot before it is home again (raid_by over the walk
         out, the build and the walk back; rs075, rs249)
risk   = at_stake(builder) x max((1 - held_b) x raid_comes(reach, travel + build), met)    (rs038, rs182, v1a108)
idle   = an upgrade's lost output while the old one is replaced
ge     = energy_flow: the upkeep is met by building energy, priced only until that producer stands (rs179)
cost   = paid + rebuild + (risk + idle) / pM + guard_m   (risk is priced in metal once, rs269)
then (econ.rs:1453-1455):
v      = (min(gm x kept, want x left + room) - cost) x price + ge
price  = max(pM, lab_rate)    want = max(dem_m + planned lab draw - m_inc, 0)    room = metal store room
```

**The pair** (est/hold.rs:96-138): a player who takes a spot the raid comes to puts a tower by it within seconds (Hooked
winner 1415ee6a: extractor (1104,688) at 3:50, Sentries at 4:10 and 4:28; rs262 held one extractor for 20 of 29
minutes). For each armed building the builder can make, the spot is held at `held` until the tower stands and at the
tower's `held_t` after; `extra = gain x (kept_t - kept) - cost`, `cost = tower value x (1 + (1 - held_t))`. The best
positive pair is kept and its tower's build added to `busy`. The share that follows reads the paired `kept` (rs268).

Metal nothing will spend is worth nothing: the extractor's metal is capped by what our spenders, the best lab worth
building included, draw beyond income, plus store room (rs112, rs138). Its cost is metal at the same price (rs112).
The pair is an order, not only a price (`Pick.pair`, `pair_job`, econ.rs): the builder that takes the extractor has the
tower as its next job, put on the side of the spot toward their start, within the tower's range of it, unless an armed
building of ours already reaches the spot. `[ANV-PAIR] f= <tower>@x,z after mex@x,z v= t=`, or `... no site for ...`.
Before, the extractor was valued as held by a Sentry nobody ordered (v1a30-32: `pair=armllt` chosen 8, 11 and 2 times,
no Sentry built; the three Comet Catcher 1v1 winners in `runs/replays.db`, 18a2046b, 57d1df6a, ea25036b, have a Sentry
within about 300 of nearly every extractor 1,100-3,400 from their start, 25, 13 and 10 of them by 10:00).
The pair is checked again when the builder comes to it (`pair_job`): a tower whose hold no longer adds (`held_t`
carried on `Pick.pair`) is not built. The hold an extractor is valued at is the larger of the spot's remembered hold
and that of the fighters still to come (`plan_held`, est/hold.rs: at the labs' pace today, less the constructors in hand): an army going to the spot holds it as a tower would. The pick's spot
news (`spot_news_key`) mixes in every builder's kept plan, and the labs' pick reads the same news (`read_news`) before
weighing a constructor, so the plant no longer values one on a stream kept from before the commander's plan.

**Note:** `[up= gm= kept=/left safe= held= back= won= met= tw= risk= arr= raid= pair= held_t=]` (jobs/mex.rs:232).
**Citations:** rs038, rs057, rs066, rs070, rs073, rs075, rs107, rs111, rs112, rs138, rs159, rs171, rs172, rs179, rs182,
rs249, rs262, rs268, rs269.

### Tower (jobs/tower.rs:16-437)

See [towers.md](towers.md).

### Radar (jobs/radar.rs:15-134)

**Options:** each radar building. The site is near the building of ours that was hit most by unseen shooters (not under
radar), else our front-most building (nearest `enemy_home`); searched within radar range / 2. Radars standing and the
radars other builders are walking to build both count (owner, 2026-12-02, Comet Catcher: two radars ordered at once).
**Value:** `lost / secs x left x answered + info - cost`: `lost` the value of hits by unseen shooters around the site,
`secs` the game time so far, `answered` our share against their force, and `info = unknown_m x cover x left / H`
(`cover` = the new share of the line home-enemy_home under radar, the union of the radars' spans; rs055, rs056, rs259).
**Note:** `[lost= secs= answered= unknown_m= covered=/way cover= info=]`.

### Converter (jobs/converter.rs)

**When it is weighed:** metal is short, alone or with energy, and the forecast throws energy away while the jobs under way
run (`weighs_converter`, econ.rs). Until 2026-12-27 it was left out whenever energy ran short too, however late in the
forecast (v1a165, PROGRESS.md 2026-12-27).

**Options:** each converter (`energyconv_capacity`, `energyconv_efficiency`), at a site within
`max(build distance, speed x (H - build))` of home (rs116).
**Value:**

```
over  = mean energy the baseline forecast throws away (Out::e_spill), over the run of the jobs under way (Eco::run_now)
spill = metal the forecast already throws away / H                 (self47: 62 converters with the metal store full)
m     = max(min(over, capacity) x efficiency - spill, 0)
v     = m x pM x left - cost
```

`over` is read off the forecast, not this moment's flows: a Bot Lab between two orders left its 83 e/s out and a
converter at 1:14 emptied the store (self80). It stops where the jobs under way end: past them the forecast holds only
the builders' planned jobs, then none, and throws away all it makes (`over=30.0` averaged to H, `over=18.5` to the
planned jobs' end, both with the store empty in 30 s, sim self81/84; `over=0.0` over the jobs under way, self82/88).
**Note:** `[over= spill= have= cap= m=]`.

### Energy (jobs/energy.rs:14-96)

**Options:** each energy building (energy rate > 0, unarmed, not a factory). A Tidal Generator stands at the nearest
stand of the map's tide sites the ground takes now (`can_build_at`); the stand itself is the site, with no
engine site search (rs259, rs261). With none buildable: `[ANV-TIDE] f= u= <name> no stand of N buildable now` and it
joins `nosite=`. Any other energy building within `max(build distance, speed x (H - build))` of home.
**Value:** `short = e_short(travel + build, left)`, `useful = min(rate, short)`,
`v = (useful x pE + (rate - useful) x e_floor) x left - cost`, with `cost = Eco::cost(d)`: the metal at pM (less the
metal the store would throw away anyway, `spill_m`) plus the energy at pE.
The shortage and both prices are read from one count, the economy model's own forecast (`sim::Out::e_gap`, `m_gap`,
`m_spill`; recorded only on a state with `gaps`). Per second it records what the binding input lacked. In the engine a
job takes a build step only when the team holds both resources for it (Recoil `CUnit::AddBuildPower`, Unit.cpp ~2008-2030;
`CTeam::UseResources`, Team.cpp:148), so the pace is `min(metal held / metal wanted, energy held / energy wanted)`, and
an input is short only while it binds. pE is above the converter floor only while energy binds over the jobs under way,
and pM is above 1 only while metal does. With metal the scarcer input, more energy buys nothing (sim ord1: metal 0 and
energy full 2:30-6:30, a Geothermal at 1:35 under pE=2.14). The forecast is made once a frame (`Brain::eco`, cached by
frame).
Then: when a lab is planned, its draw joins the forecast as a flow and the shortage with it is read again (`gap_e_with`); the
extra useful energy adds `more x (per_e x price - e_floor) x left` (rs120, rs132; Hooked winners 1415ee6a Tidal 46 s, lab
54 s; f2b2c46a Tidal 27 s, lab 38 s).
**Note:** `[er= short=]`, `[lab_e= of fed= short_lab=]`.

**How far a site is sought:** as far as the builder walks in the time the horizon leaves after the build with all its help (`crew_secs`) and the time to pay.

**Old generators** (owner, 2026-12-31: "why dont you reclaim old solars??? why do you not know how to scale????"): beside the free site, the ground of smaller
finished generators of ours is weighed (`over_old`, site.rs: where the least energy is given up). `given_up` adds their metal and takes off what their energy costs to make again
in the new kind and what it would bring until the new one stands. If that ground wins, `clears` (econ.rs) sends the reclaims, and `weigh_builder`
orders the kept job (`clearing`) as soon as the ground is clear, its energy forecast from then (`begins_in`). Closed by `tools/clear_close.py`.

**Inefficient generators** (owner, 2026-12-31: "learn to scale, learn to reclaim inefficient buildings"; `outdated`, econ.rs): a builder with no job that brings more a second reclaims
a generator of a smaller kind than our largest whose energy is not missed to the end of the forecast: giving it up is a draw put to the one energy decision (`outgrown`,
`e_decide`), and none goes while that decision turned anything down in the last round (`waited`), with what others reclaim and what allies lack beside it. Until v1a258 its energy was priced as made again in a larger kind: 93 of 96 went while small ones were
going up. Players do it 1.2 minutes after their
first Fusion Reactor, 9 of 10 Solar Collectors (`runs/kept/scale_2026-12-31`). Not built: converters, factories (only labs are eaten, `eat`), Construction Turrets, and turrets that reclaim.

**A larger generator a little short of energy** is built as slowly as the energy pays, its builder on low (`slowed`, `frame_pace`), and running work worth less per metal gives
way to it (`gives_way`). It waits behind another job (`e_late`) only where even that doesn't pay. `tools/scale_close.py` closes it per player: first Fusion Reactor, small ones
before it, churn, metal lying.

### Nano turret (jobs/nano.rs:14-127)

**Options:** each immobile builder, at a site in its build distance of one of our labs (rs106).
**Value:** what the lab makes more with this build power (`lab_output_value` on the free or moved metal over `left`),
minus what the moved metal would make in our best lab now, minus cost (rs206), minus the energy it buys
(`fed_output`, below). **Note** gains `eBought=`. Its free metal is never less than what the forecast throws away
while the builders' planned jobs run (`Eco::spill_m_plan`), spread over its life: no plan of ours spends that (sim
self88 f=7681: `free=0.0` with 1153 banked and 13400 thrown away). Counted only up to the first builder whose plan
chain ends: past it the forecast holds that builder idle, and its overflow is the forecast's blind tail (sim self119
f=3391: up to the last chain's end, `free=27.1` against 11.2 income; the turret came at 2:34 and both stores ran empty
at 4:10). A lab does not take this floor: on it a Vehicle Plant
and a second Bot Lab went up at 2:31-3:55 and the extractors fell from 13 to 8 (self89).
**Assisting a lab** (`assist_lab`, jobs/nano.rs) is valued by what the builder adds to the lab's own output
(`constructor_gain_own`), as far as the energy free for building pays its share; a refused assist logs
`[ANV-ASSIST] ... under the lead v=` with the lead job it lost to.
**In the forecast** a planned turret, once up, draws the nearest lab in its reach at its own build power
(`job_flow`'s `then_m/then_e` = lab draw x turret bp / lab bp, as the world model's `Order::Guard`). Left out, every
next turret saw the same free metal: 274 turrets in 30 min (self90), about 45 with it (self91).
**Against a new lab** the turret is the other way to the same output (`alt` on the lab's line, `tur=` its metal a unit
of build power): priced from any builder of ours, done or under way, or one our finished labs make. Priced from
finished builders alone, the commander (no turret among its options) and a Construction Vehicle still in the lab read
`alt=inf tur=inf`, and the real 2v1 v2a03 put up a second Bot Lab at 3:10 on 11.2 metal/s (replayed now: `v=-374`, a
Solar taken) and a Hovercraft Platform at 4:41 on one extractor. A miss at one lab is no miss when another lab has a
site: `nosite=armnanotc` is logged only when no lab had one (it read beside the turret taken, v2a03 team 1, 20-30 min).

**Fed output** (`Brain::fed_output`, jobs/lab.rs, used by the lab and the turret): a lab short of the energy its
units draw (`lab_draw`: flow x energy/metal) makes less than its metal can. Fed, it makes the output at the full
energy, less the energy a second it lacks bought once, at the cheapest producer our builders can make (cost / energy
a second). The fed value is taken only when it beats the unfed one (sim self79: Brier 0.160, opening unchanged).
**Finished:** guards the nearest lab (`on_finished`, `[ANV-NANO] #u guards lab #l d=`, mod.rs:2971). This is fixed, not
valued.

### Lab (jobs/lab.rs:16-294)

See [labs.md](labs.md). A lab frame counts as a frame of ours when it stands, and when another builder is walking to place
it (its claim): priced afresh, the walked-to lab was dropped for another job (rs259 f=30960). A second lab of a kind we
have already moves no metal (rs242); what a lab moves is capped by income and store (rs249).

## Adjustments after the list (econ.rs:2346-2614)

1. Extractor and tower values are priced at `price` (econ.rs:2352-2368).
2. Energy gets the planned lab's draw (econ.rs:2386-2417).
3. **Risk to the frame** (econ.rs:2469-2532): what goes up where an enemy is before it is done is lost at the share of a
   raid there we do not win; a frame under a tower of theirs is lost at once (rs083, rs088, rs117, rs133, rs143, rs144).
   Note `[frame_risk= won= back= again= tw=]`.
4. **A lab's standing risk** (econ.rs:2541-2553): a lab done before the raid comes is kept at the share of the fight won
   by what is there in time (`lab_held` est/hold.rs:293; rs163, rs164). Note `[up_risk= up= fight=]`:
   `fight` is that share, `up` the chance that it stands, by how often raids took the side's buildings (`Raids`, est/hold.rs).
5. **The builder's own risk** at the site, constructors (econ.rs:2559-2570; rs140). Note `[b_risk= b_won=]`.
6. **The commander's risk** for every other job (`com_risk`, econ.rs:1221; applied econ.rs:2592-2612): the part of the
   trip and build an enemy can be there before the commander is back at cover, along the engine's path, at its
   `at_stake` (rs075, rs077, rs243, rs244, rs247). Note `[com_risk= way= pts=]`. See [commander.md](commander.md).
7. **Fire on the way** (`route_fire`, econ.rs:2689; applied econ.rs:2617-2642): a builder walking through a tower's reach
   is shot for the time it is in it (rs111). Note `[route_fire= secs= dmg= pts=]`.
8. **One site per lab** (econ.rs:2275-2317): the better of two sites of one lab is kept; the other goes in its note
   `[other_site@x,z ...]` (rs164, rs165).

## Lab assist (`assist_lab`, jobs/nano.rs)

After the jobs are weighed, the builder's time at each producing lab of ours (one with an order queued) is priced over
the same seconds as the lead job: its build power adds `dm = lab draw x bp / lab bp` metal a second, from what nothing
else spends (income, the store over the time left, less the spending; never less than the forecast's spill),
valued as the lab's output (`lab_output_value`). The share of the metal it would pull from our other jobs (`free` in the
log counts it) brings a constructor out sooner, and is worth only that: it makes no fighter more. Counted as one, three
builders guarded a Bot Lab on an empty store from 5:22 and no lost extractor was raised again (sim vu1, lost at 13:32). Worth more than the lead job (or with no job paying, over the
horizon), the builder guards the lab and its job becomes `Assist`. A player puts spare constructors on the lab when the
store fills: winners' openers have 2-3 lab-boosting constructors (owner, 2026-12-06), and the old fallback (`help()`:
nearest unfinished building, then a lab, unvalued) sent them only when nothing paid (self59-62: the metal store full
from 6:00 to the end, the Bot Lab at its own 150 build power). `help()` is gone: no fallback, a builder with nothing
worth doing waits. **Log:** `[ANV-ASSIST] f= u= lab #id v= over the lead v= t=|none [lab=name#id bp=/ dm= free= eFree= t=walk+left]`.

## Builder events

- `on_created` (mod.rs:2606): the builder's claim on that def becomes the unit; a new building clears the raid paths and
  `behind` caches (`forget_ground`).
- `on_idle` (mod.rs:3005): the job is reset to `None` (`[ANV-ORDER] f= u= build <name> at (x,z) idle after N frames,
  builder at (x,z)` when nothing of it stands there, mod.rs:3024), and the lab order is dropped; a builder on a rescue
  stays the rescue's ([safety-retreat.md](safety-retreat.md)).
- an idle told while an order still counts as on its way may be the order before's: it is set aside with its event
  (`idle_kept`) and told apart once the wait is over (`idle_late`). That event wakes the pass itself (`on_frame_in`): left
  to the next one, a Construction Bot whose reclaim ended within the wait stood 73 frames (sim vu6, the idle stop at 7:23).
- a fight or rescue `stay` gave back to the jobs is not stopped by safety as well: the order would come from a part that
  no longer commands the builder (sims vu3 and vu8, the insub stops at 12:29 and 27:59).
- a rescue walk to a place the unit was once sent to is a new walk when other orders came between (`army_go`, `walks`):
  read as still under way, the commander never set out (sim vu8 f=49920-50355).
- `on_destroyed` (mod.rs:3056): the unit leaves the army, its claims and lab order are dropped; builder lifetimes feed the
  constructor's life expectancy ([labs.md](labs.md)).

**A decided job that doesn't pay even at face is no job.** The decision names a kind (an extractor, energy); with no
site paying at the live prices, its nearest site is taken, as a player sent for an extractor takes the closest open
spot. A site whose value at face (`face`: its own metal against its cost, the builder's risk counted) is below zero is
now dropped there, and the decision passes to the next (`[ANV-DECIDE] ... no job for it: the next`). What it dropped is named first (`[ANV-BELOW] ... below nothing: <kind>@x,z v= face= <note>`, its own tag since 2026-12-10: a decision's second line under `[ANV-DECIDE]` read as the builder going back and forth); a building's death is charged at what it cost us (`Eco::cost`: thrown-away metal costs nothing) and a builder only the risk a job adds over its own place (v1a35: no lab for ten minutes with the store full). With every near
spot taken, the nearest left was in BARb's half: v2a04 team 0's Construction Vehicle took `armmex@7456,800 v=-55112
kept=63 risk=55251` (573 picks below zero) and the commander died out there at 23:27. Dropped at the pick instead, the
builder stood idle and was weighed again at every building (m1v1k: picks 443 -> 1705); in the decision, 776 (m1v1l).
