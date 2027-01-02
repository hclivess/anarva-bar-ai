# The army

[Back to the tree](index.md)

Every armed mobile non-builder that finishes joins the army (`on_finished`, mod.rs:2979 -> `Army::join`, army.rs:111). The
army is commanded by `army_tick` (army.rs:2942), once a second, on its own frame (`f % 30 == 7`, mod.rs:1915), with its
work spread over the frames to the next tick (`ArmyRun`, below and [frame-budget.md](frame-budget.md)). The force model it
reads also values every fighter a lab makes ([labs.md](labs.md#fighter-batch-rs081-rs082-rs087-rs092-rs093-rs202)) and the stakes
of every extractor and tower. How each member fires once it is at its place is the micro (below, mod.rs:3596).

The tick decides again only when something happened since its last decision (`army_dirty`, set in `engine.rs`): one of
our fighters finished, idle or lost, any unit of ours hit or lost, an enemy seen, heard on radar, gone or killed. An enemy
it already knows wakes it only by walking out of what the last decision weighed: farther from where it stood then than
its own reach, or one tick's walk if more (`Brain::army_moved`). Our own shots and their hits, a frame begun, a building
or builder finished, and the clock wake it no more. Otherwise the tick is held and the orders stand; the next decision
logs the ticks held and what woke it: `[ANV-HOLD] f= held=n since f= why=event <topic> | #id walked d (over allowance)`,
and `army.held` counts the held ticks in `[ANV-TIME] jobs`. Before it, any enemy moving in sight woke the army every
tick: on v1a12's real tape it now holds 356 of about 1,080 ticks (`army.attack` 863 -> 798 calls in its 17th minute);
in memory on the same tape 259 of about 1,465.

```mermaid
flowchart TD
  World["world refresh: ours, enemies, hits"] --> Start["army_start: wedged, spacing"]
  Start --> Hunt["hunt: fast members run raiders down"]
  Start --> Scout["scout: one member looks at their base"]
  Start --> Groups["their armed units in groups"]
  Groups --> Guard["guard_in: lens share, react time, unseen part"]
  Guard --> Posts["carried posts: kept or dropped"]
  Posts --> Cut{"passes left this frame?"}
  Cut -->|"no"| Run["store ArmyRun, go on next frame"]
  Cut -->|"yes"| Opts["attack, intercept, raid: value per second"]
  Opts --> Here{"force here beats ours?"}
  Here -->|"yes"| Retreat["retreat home"]
  Here -->|"no, a value above 0"| Det{"intercept: post, skip or all?"}
  Here -->|"nothing pays"| Front["defend the front of most worth x gain"]
  Det -->|"post or skip"| Cut
  Det -->|"all, or attack or raid"| Form["form_up: ring or line, the wave"]
  Front --> Form
  Form --> Orders["move_to places and posts, set_target aims"]
  Retreat --> Orders
  Orders --> Log["ANV-FORM, ANV-ARMY, ANV-POST lines"]
  Orders --> Micro["micro: steps to a clear shot"]
  Micro --> World
  Log --> World
  Model["force model: mixes, budget, meet"] --> Value["fighter_value for the labs"]
  Model --> Guard
  click World "#sight"
  click Scout "#scouting"
  click Run "#frame-budget"
  click Value "#labs"
```

## The force model (army.rs:128-1129)

### Strength and share

- `Force { dps, hp }`; `strength = sqrt(dps x hp)` (army.rs:191-200).
- `share(a, b) = a^2 / (a^2 + b^2)`, and 0.5 when both are 0 (army.rs:204). A force twice as strong ends the fight with
  sqrt(3)/2 of itself.
- `stakes_of` (army.rs:215): `2 x inc x H`, `inc` = max(our metal income, our commander's make): both economies' income over
  the horizon, theirs taken as ours while unseen.
- `dps_vs(a, mix)` (army.rs:335, cached per mix; `dps_vs_now`, army.rs:357): a's dps against a mix, each target weighted by
  its health, times `in_reach`.
- `in_reach(a, t)`: the share of a fight `a` fires at `t`, (own reach / their reach) squared where `t` outranges it and can hurt it, else 1 (`reach_share`). It took the place of a walk under fire worked out from speed, turn rate, health and the number walking
  (2026-12-30): that model called 51 % of real players' fights near even in metal, this one 65 % (4v4) and 76 % (1v1, held out). Unmodelled: that many cheap units close on a few slow guns together; only the shots a slow gun has are capped (`dps_n`).
- `group_spacing` (army.rs:437): the median distance from each mobile unit to its nearest mobile neighbour, ours and theirs
  in sight, squared (rs180); area damage over a group uses it (`defs.spacing`).
  A kind's spacing is kept from the look that saw the most of it (`Brain::spacing_kept`, set in `army_start`): a
  look takes its place when it sees as many of the kind, or all of it we still know of. Read from each look alone, a
  kind out of sight took the overall median and came back with whatever two of it showed: the same 23 of ours read dps
  1,057-1,408 on seven looks running, and the attack on their commander was begun and called off 13 times in a minute
  (the gate's game in memory, f=22177-22747).

### The two mixes

- `their_options` (army.rs:245): what the labs of theirs we have seen make; before one is seen, their faction's tier 1
  (rs187: the scout saw a Vehicle Plant, the mix stayed every unit of tier 1 while a Gator burnt the base).
- `enemy_mix` (army.rs:263): the armed mobile non-builders of theirs we know of, by kind and count. Before any is seen:
  every fighter of `their_options` that flies or can reach us by ground, **once each**. Towers are counted where they
  stand, not in the mix (rs091).
- `our_mix` (army.rs:289): our army members; with none, each fighter our labs can make once; with no lab, each fighter
  the labs our commander can build would make (rs030-032: with no army, share(0,0) made no lab worth building).

### Their army (`enemy_ctx`, army.rs:619)

Taken once per frame (rs099: rebuilt per spot it slowed the game until the engine stopped the AI).

```
shown    = metal of their fighters seen and still remembered
dead     = metal of their army we killed
up       = their quickest lab's build time at their commander's power
cap      = labs seen (at least 1) x lab build power x the best metal per build second of their fighters
made     = cap x max(now + meet - up, 0)
rate     = (shown + dead) / (now - up)     when anything was seen, else cap      (rs124: 43 metal of fighters by 7:00)
budget   = min(shown + rate x meet, max(made - dead, shown))
scaled   = enemy_mix scaled so its metal is the budget
unplaced = max(start metal + their income so far - their buildings seen - their builders seen or killed - shown - dead, 0)
bound_m  = max(budget, min(unplaced + shown, max(made - dead, shown)))     (rs243, rs244)
unknown_m = max(max(budget, seen metal) - metal of their fighters in sight or on radar now, 0)
```

- The enemy force is the stronger of the seen units and the scaled budget (`enemy_force_vs`, army.rs:579). Each of their
  units fires on our army when it can hurt it, else on our buildings (`force_on`, army.rs:596; rs087: Thunderbirds read
  Cortex vehicles as no force). Not mirrored from our own spending (rs124: the mirror read 1129 at 7:00 against a real 43;
  rs125).
- `bound_m` is the army we cannot rule out: all metal we cannot place may be army, as much as their lab could make. Only
  the commander's jobs read it (`enemy_force_bound`, army.rs:561); the army's fights take the budget (rs124).

**Their income** (`Brain::update`, mod.rs): the largest of their extractors seen, their builders' chain (`com=`) and
our peak capped by the spots free (`floor=`). The chain walks their commander and every constructor known to the spot each
reaches soonest, an extractor and its upkeep energy each; a spot we looked at after the chain would have claimed it, empty,
cost the walk its time and yields nothing. Every building of theirs we know (standing or killed, `World::killed_static`)
took its build time off the walk no later than we first saw it (`spent=` walker seconds); the energy the claims' upkeep
paid is not spent twice. Until 2026-12-11 the walk dropped spots seen empty for the next `claim` seconds and paced every
claim at today's share of their build time on extractors: their income read 20.4, 8.9, 11.2, 6.6 inside minute 6 and
2.0-4.3 from 7:00, against 15.8 true (sim es25). It reads high where we never looked (29.5-45.6 at 7:00-11:00 against
20.4-25.0, sim es27): what we can't rule out.

**What we met is carried on** (`Stood`, `reckoned_on`, army.rs): each crossing's estimate starts from what stood after the last
one, with what they made since and without what died since, and no longer from all they could have made. `carried=` in the
note is that start. Closed by `tools/unseen_close.py`.

**Note** (`prior_note`, army.rs:629, in `[ANV-ARMY]` and `[ANV-FAC]`): `[inc=(seen= com= floor= spent=) earned= static= builders= shown= dead= rate= sofar= carried= newm=
cap= made= budget= unplaced= bound= fs= fe= mix=name xN(dps= hp= c=),...]`.

### Meeting and our army then

- `meet_secs` (army.rs:842): distance home-enemy_home / their fastest ground fighter's speed; with no ground fighter among
  their options, their planes; with none, their commander (rs226: a lone Aircraft Plant left made the distance divide by
  zero and read their army as 8.8e10 metal).
- `our_force_met` (army.rs:889, `our_force_met_now` army.rs:901): our army now plus what our labs add by `meet`, at the rate
  our labs have made fighters so far (fighter metal out, alive or dead, over the time since our first lab), capped by our
  income x meet, spread over our mix (rs048, rs050). Cached per frame.

### What fighters are worth

- `force_value(d, n, their_metal)` (army.rs:1013): `stakes x (share(ours_met + n of d, met) - share(ours_met, base)) +
  raid_value(d, n)`. The enemy answers with the same metal: it goes into whichever of their fighters (`their_fighters`,
  army.rs:1250) makes them strongest against our army with or without the new units; their existing force is taken against
  the army with the new units in it (rs078: area damage on a bigger clump).
- `ally_mix`, `side_mix`: in a team game `force_ctx` adds the allies' standing fighters to our mix and force, as the enemy's
  mix holds all their teams. While we have no fighter, theirs replace the guess of `our_mix`.
- `force_ctx` (army.rs:1095): everything `force_value` reads that does not depend on the unit valued (both mixes, our force
  met, theirs, their fighters, the raid), once a frame. Each kind's dps against our mix is kept as two sums (`MixSum`,
  army.rs:175), so adding n of one kind changes one term (rs264: 950k calls a game minute froze the game).
- `fighter_value(d)` (army.rs:998): `force_value(d, 1, its own value)`, cached per epoch (rs266).
- `raid_value(d, n)` (army.rs:1148, `raid_value_in` army.rs:1152): with raiders of theirs on our side, the stake of our
  standing buildings (value + what they make over H, an extractor at its spot's metal) x the change in our share against
  those raiders when n of d join the army (rs052, rs053). The raid is the raiders in sight or on radar on our side, at
  least the raid forecast to stand at home (`raid_ctx`, army.rs:1169; rs184, rs186; [raid-model.md](raid-model.md)).
- `stand_at(at, rd)` (army.rs:964): our armed buildings and commander that fight raider kind `rd` at `at` for sure: within
  their reach of it less the raider's own reach of them, so it cannot hit the building from outside them (rs218).

## The army tick

### Spread over frames (`army_share`, army.rs:2878; `ArmyRun`, army.rs:15)

A tick's passes run on the tick's frame and, if cut, on the frames after it up to the next tick (mod.rs:1681), never on a
slow update's frame. Each frame takes `army_share`: its share of the last tick's passes over the frames left, or, once
this tick has taken more than the whole last one, as many as it has taken so far; at least 1. Counted, never timed: the
same game decides the same on any machine (rs266: 76 passes on one frame took 40 ms). When the share is spent the loop
stores an `ArmyRun` (the members still to decide, the raiders covered, the posts so far, the post groups, whether the
carried posts were judged, the notes) (army.rs:3181-3191). Posts are given and notes logged
only when the run ends. See [frame-budget.md](frame-budget.md).

### The start (`army_start`, army.rs:2973)

- Prune the dead.
- **Wedged** members (`army.stuck`, set by the scout, rs213) that moved more than their speed x the order delay are free
  again: `[ANV-WEDGED] f= #u free` (army.rs:3017). A wedged member gets the body's orders but adds no strength or place to
  it (army.rs:3195-3201).
- Spacing: when it changes, the force caches are cleared (rs264: a cached `held=39` against 32 fresh).
- [Hunt](#hunt-detachments-armyrs1095), then [scout](scouting.md). The members not away (hunting or scouting) decide.

### Their army in groups (army.rs:3103)

Their armed units (their commander included) are read as a player reads them, in groups: units of one kind within one
ground range of the group's first and with uncertainties within that range of each other form a group at their centre,
whose disc `u` holds where every member may be (max of member uncertainty + distance to the centre). Every guard below
walks the groups, not the units (rs259: unit by unit the army took 331 of 364 s a minute with 182 of theirs remembered).
Their commander not remembered is a group of one at their start (`u=0`), where the attack targets it: left out, the
waves into their base read it absent (sim self118 f=9007 `corcom#-1 meet=47`, 5 Pawns dead beside it at 5:24).

### Inputs per pass (army.rs:3196-3311)

- `body` = the members not wedged; `c` = its centre; `speed` = its slowest member; `ours` = its force against `enemy_mix`;
  `army_m` = its metal; `our_range` = its shortest ground range; `walker` = the move type of its slowest kind (the route
  the army walks).
- `home_force` (army.rs:3291): what stays home while the body is out: members posted or hunting, our armed buildings, and
  our commander while it stands nearer our base than theirs (rs227).
- `unseen` = the enemy force less the fighters seen.
- `same`: the body is the one the last pass worked on (only a raider was skipped); the attack values, each raider's best
  hunt and the raids are then taken from the memo, not worked out again (rs266: once per skip, the square of the
  raiders).

### What can be there: `guard_in` (army.rs:3360)

`guard_in(p, t_arrive, react, from, army, mine, unseen_here)`: what can be at `p` when we arrive.

- Each group counted by `mine` (all, or for a front only those whose nearest front is `p`) counts for `n x
  disc_within(dist, u, reach + speed x (t_arrive - react))` (army.rs:5675): the share of the disc where it may be that lies
  within its reach of `p`, as the lens of the two circles (rs041; rs258: a disc 1828 off grazing a reach of 1532 counted
  whole).
- `react`: the seconds before they can know of the fight; their units walk toward it only from then (rs258).
- The unseen part of their army comes from `enemy_home`: each kind of their mix by its share of their army's value, if
  its speed x (t_arrive - react) covers the distance (rs033, rs072). With `from`, only what reaches `p` and not `from`
  is added. `army` leaves out towers and their commander (rs210).
- Shorthands: `guard_kind(p, t, from, army)`, `guard_from(p, t, from)`, `guard(p, t)`
  (army.rs:3430-3438).
- **A post** (sent, kept, trimmed, and the raider's worth at a building) uses `guard_post(p, t, react)` instead: a foe
  counts when its held course brings `p` into its reach within `t` (`comes`), or when it can walk in and shoot between
  `react` and the next time the post may be weighed (`REDECIDE_FRAMES`). Their unseen army is not counted there. Before
  2026-12-26 every foe that could walk there in time counted: v1a146's refused defences were told 5,451, 479 came.
- **How sure a raider is to come** (`come=`, 2026-12-27). What a post saves counts by the share of the raider that really
  comes to the building: it is in reach of it now, or its course brings it there on its walk, until our next look. Foes
  leave a course, so the circle round it grows by `Courses::stray` (world.rs): speed times the seconds it is expected to
  be off its course by then, from how long all foes seen this game held theirs (nothing fixed; 13 s on the mean in
  v1a194-198). The raider's own metal still counts by `w`: one we can run down is caught wherever it goes.
- **Posts and hunts share the fighters by worth.** One at a standing post is not free for a hunt. A post the free fighters
  can't win takes hunters (`called_off`) from hunts told to gain less than it saves, the least given up for their metal
  first; the first taken costs the hunt's whole gain (`Army::hunt_gain`), and that hunt ends for all its hunters (v1a149
  f=58657: a save of 8,078 refused with 2 weighed, a hunt gaining 235 went on).
- **A goal's price follows parties of its size** (`party_does`: by all parties, then those sent at the like, then those as strong as it too): what the side's ended parties took and lost of what they were told,
  each by its likeness in worth, those sent on a guess apart. The front they leave is charged for what can still come at it: who
  of theirs is in the goal's fight can't (`tied_part`).
- **The largest target we can't take yet is the labs' order** (`Army::siege`): a unit is worth how much nearer it brings that
  fight (`siege_in`), where that is more than its worth on a raid. It ends when a party goes, a goal has the target, or it falls.
- **A hunt's price follows the hunts' own record.** The raider counts at the share caught by its own hunters (`catch_share`).
  Its companions count at the share hunts of packs like them killed (`pack_share`: like in walk, strength and size, beside one
  that kills all), and the fight's cost at the same two, each for its part of what is fought. Small chases (v1a193: 1,016 told,
  107 killed) keep small packs cheap and say little of an army: weighed alike until v1a211, they put a group worth 7,868 in our
  half at 5% of its worth, and it was let be.
- **A hunt fights what its way passes.** Its price counts the raider's pack and every known armed foe whose guns cover the
  straight way of any hunter to the raider (`way_gap`), walking or built, on either half; one out of sight counts by its
  share (`in_pack`). A foe that could only come there is not counted.
- The intercept's choice of a save counts the guard at the building with `guard_post(o, t, react)`, `react` =
  our walk there less the raider kind's sight (they walk toward it only once the raider sees ours coming, as the posts
  count it), kept per building and raider kind for the pass. With `react` 0 their whole estimated army read as arriving
  at every extractor of ours and no save paid: v1a01 12:00-19:00, 16 extractors killed by single Grunts and Blitzes in
  our sight, 248 `defend` ticks and no intercept (their army 4,675 metal, ours 4,608, estimated 7,110 in strength). The
  guard is worked out only for a pair whose worth at a full keep passes the raider's runner-up (exact: no other pair can
  change its best or runner-up).

### Posts carried from the last tick (army.rs:3463-3636)

The posts already out are judged first, each on the members at it and what stands there (rs191: re-picked from the body
each tick, a post came and went every tick). Each post ends, and says why:

- Sending a post and keeping it read one place for the raider (`raider_at`): where it is seen, else where it was last
  seen, carried on by its speed for the time unseen.
- Unseen fire on ours is kept for the look's span plus the shooter's reload (`world.unseen_keep`): a slow-reloading
  shooter is still there between its shots.
- `[ANV-POST] f= #raider ended n= raider gone` (army.rs:3509), `raider unseen` (army.rs:3561; one unseen that hit ours
  within 2 slow updates inside its disc plus reach is where it hit, rs218; a post at a unit of ours is not ended
  unseen but judged on the raider's disc about that unit, as the posting rule sends it: ended, it was sent again the
  same tick, 340 such pairs in gate19, self34: 0), `raider home` (army.rs:3473; rs203: a post held
  8 units 4.5 min on a Brute parked at their base), `guarded #o gone` (army.rs:3593).
- A post guarding a unit of ours stands out from it toward the raider, past its footprint, our builders' reach and the
  member's radius (capped by the raider's distance): stood on the unit, the posted units blocked its builders (vs100
  f=31027-33315: 14 units at (1760,3568) on our lab's site, builders at `best=332-363` unable to reach it).
- A member's move to its post is sent again only when the post moved farther than its weapon's range or a tick's walk,
  whichever is more, or when its order ran out beyond that from the post (a member at p fires on all within its range
  of p; gate19 21:00-23:00: `command move@army.post` 1,884 by the tick's walk alone).
- Otherwise judged with the stand there (`stand_at`, rs218): `a` = members + stand against their mix, `gs` =
  `guard_post(at, min(max(t_u, t_raider) + t_fight, end - now), react - now)` (the fight starts when both are
  there, gate07), judged by the rule it was sent with: `react` and `end` are the moments kept as it was sent
  (`post_when`: when their army learns of it, the end of the window it was valued over). Judged from now with neither, a
  post sent on `gs=284` was dropped the next tick on `gs=3561`, a move a second to its members (gate18 f=25207; self33
  against self32: 1 drop against 125). `t_raider` = the raider's time into reach of the post. Dropped when `a <= gs` or
  `t_raider > H`: `[ANV-POST] f= #raider dropped at (x,z) n= a= gs= t_raider= t_back=` (army.rs:3664); else kept, the
  members stay posted and the raider is covered: `[ANV-POST] f= #raider kept at (x,z) n= a= gs= t_fight= t_raider= t_back=`
  (army.rs:3588; rs089, rs191). The line ends `on=hit|chase|guard|hunt seen=los|radar|no pace=<slowest member>/<raider> age=<s since seen>`:
  a raider in sight is met where it is by members all faster than it (`chase`), a slower post waits at the unit it guards
  (`guard`); and a new post takes the members faster than the raider first, then the nearest (v1a32: a unit of speed 75
  trailed Grunt #19409, speed 81, for 2:18 while it killed 10 of ours). The raiders that guard counted in full there (`fought_at`) are covered too, and their
  own posts join this one: `[ANV-POST] f= #raider joined #raider at (x,z) n=` (gate07: one post per raider split the army
  at one spot into posts of one unit, 15,922 of 25,208 `n=1`).
- **Still worth it** (vs106 f=21607: 30 units held at (4944,4466) on `a=6797` against `gs=6440`, while the body held
  1-12 units of a 7-10.7k army): a kept post is weighed as it was sent. `save` (kept in `post_when` from the posting)
  against the square-law loss there, `m x (1 - sqrt(1 - (gs/a)^2))` with `m` the stand and the members, plus the members'
  time, `held = sum(fighter_value / H) x t_meet`. When `save <= loss + held`: `[ANV-POST] ... dropped at (x,z) save= loss=
  held= a= gs=: not worth it`, and its members go back to the body.
- **Only as many as win** (vs106 f=33007: 43 units at (968,3469) on `a=10674` against `gs=15` while Pyros burnt 10
  Construction Turrets): the members are taken nearest first by walk time on top of the stand, each added while the loss
  it saves is more than its own time there (`loss_k - l > per_u x t_m`). The rest go back to the body: `freed=` on the kept
  line.

### Base loss (army.rs:3770-3813)

```
m_per_hp    = metal of our standing buildings / their hp                     (rs216: read as 1, 19 s razed the base)
base_loss(t) = min(their dps x max(2t - meet, 0) x m_per_hp, standing_m)
their_army_m = max(budget metal, seen metal)
```

### The options, the best value per second wins

All are compared on one scale: metal per second of the trip. The first strictly better candidate replaces the best.

1. **Attack** (army.rs:3843-3959; rs045, rs076, rs115, rs117, rs142, rs208-rs217, rs236, rs252, rs255). Candidates: every
   enemy that is not an armed mobile unit, and their commander when deathmode is com.
   - **Their commander** stands where last seen, else at `enemy_home`; unseen, its own force is added to the guard.
     `search` = the ground it may be on: its uncertainty, at most the farthest of their buildings; never seen, the
     farthest of their buildings (rs210, rs216). `t = (distance + search) / speed`.
   - **Towers on the walked route** (army.rs:4004-4043; rs076, rs252): a path of length `l` keeps every point within the
     ellipse `|c-p| + |p-at| <= l`, so only towers whose reach touches the straight line's ellipse can be on it, and the
     engine's path (`path_len`, `path_points` by `walker`) is asked only when one lies past it (rs266: 25484 of 44061
     path queries were this). Each route segment within a tower's reach puts it in `way`.
   - **Two cases** (rs210): their army comes home to guard (`home`: the guard as it can gather, the rest raids) or stays
     out (`out`: only what stands there now guards, the rest raids). The attack is worth the lesser.
   - **`eval(g, rest)`** (army.rs:4134):
     ```
     t_fight  = (guard hp + way hp) / our dps
     reinf    = their income x t_fight as a share of their army        (rs208: their lab kept making Levelers)
     gs       = strength of guard + way + reinf
     keep     = 1 - (gs / ours)^2;  none if n x sqrt(keep) < 1        (rs217: units are whole)
     t_hold   = (ours x sqrt(keep) - rest) / their growth              (rs209)
                rest = what our allies' armies leave of theirs, sqrt(rest^2 - allies^2)   (`unheld`, v1a165)
     razed    = min(our dps on the target x sqrt(keep) x min(t_hold, H) / hp of what the tower covers, 1)   (rs208)
     taken    = kill_worth of their buildings under the target's covering tower x razed
                their commander: all they own + it, only if razed >= 1                                     (rs255)
                  + all we hold (standing_m + army_m) when its death ends the game: nothing is lost after it  (self115)
     approach = sum over towers on the line or at the target of dps x (their range - our range) / speed
     loss     = army_m x (1 - sqrt(keep)) + army_m x min(approach x (2 - razed) / our hp, 1)   (rs236: the way back)
     killed   = their_army_m x their army's hp share of the guard (`mob`; no towers, no commander)     (vs105)
     guard at their unseen commander (their start) + base_t: what they built that we have not seen, as towers:
                (unplaced - (budget - shown) - the economy their income shows) x armed share of the static metal seen
                x the seen towers' force a metal (vs105). The economy their income shows (`their_eco_unseen_m`): the extractors behind it with their upkeep energy, less those seen, their
                lab while none is seen, and the energy their spending burns (at the energy-to-metal of what we have
                seen them build) beyond the energy seen. Without it the towers we happen to see at the front set the
                share for all of it: 17,963-18,091 strength at their base at 9:29 against 1,190 metal of defence
                (v1a12 f=17017)
     away     = t + t_fight for their commander when its death ends the game, else 2t                      (rs213)
     raid_t, raid_dead = home_force.raided(rest, max(away - meet, 0)): the square law solved exactly
                (`Force::raided`): their share left y(t) = cosh(kt) - r sinh(kt), k = sqrt(home dps / rest hp x
                rest dps / home hp), r = home / rest strength; raid_t is the integral of y until they die
                (r > 1) or the home falls (r < 1; then sqrt(1 - r^2) of them raze on), raid_dead = 1 - y at the
                end. The rule before it (at most rest hp / home dps when home is stronger, else the whole trip)
                jumped at r = 1: home_lost 7970 then 979 with their army 1418 and 1430, the army turned between
                raid and attack 10 times in a minute (sim es29 f=17257-17287)                     (rs227, es29)
     home_lost = min(rest dps x raid_t x m_per_hp, standing_m)
     raiders  = their_army_m x rest hp share x raid_dead: the raid is a fight both ways             (v1a10)
                both less what the same raid does with the body at home (`stay` = home_force + ours): the
                attack owns only what its absence changes. As a lump the same for every target and divided
                by t, the nearest target won whatever it was worth (v1a33 f=31657: a Guard at v=80 with
                taken=0 killed=32 loss=449)                                                                 (v1a33)
     guards   : what of theirs comes to the defence is what can be there between our being seen (`react`)
                and one redecide later, and while we fight (`gathers`), not in our whole walk
                (v1a164: `gs_min=81266` at a corner held by 5-7 fighters; of 66 times our army stood at
                their buildings in 7 games, half of what the old rule expected came in 1)                (v1a164)
     field    = wreck_share x (loss + killed) x (2 x hold - 1),  hold = min(t_hold / H, 1)                 (rs208)
     v        = (taken + killed + raiders - loss - home_lost + field) / t
     walks    : with towers on the shortest walk, the target is weighed a second time by the walk of least
                tower fire (`ground::Coarse::clear_field`: Dijkstra from the target on (fire, length);
                `start::clear_way`, kept by move type, target and the set of towers seen), its own t, on_way
                and approach; the better is the attack (`walk=round|short`), and a round walk is marched
                leg by leg (`via=`: the farthest point reached in a straight line under no tower)          (v1a33)
     t        : a unit of theirs runs once the body is within its sight (its def's los): the walk to there
                at full speed, the rest at speed - its speed; not chased at all inside our range          (v1a33)
     ```

`kill_worth` (army.rs) is what a unit's death takes from them, in metal: its cost, and what it makes until their income
buys it back (its cost over their income, at most the horizon). What it makes: its metal and energy (energy at the
converter's rate), a converter's metal, an extractor's at its spot, and a builder's share of their income, its build
power over all their known build power (a Construction Turret, a constructor, a lab). At cost alone a Construction Turret
spending a sixth of their income stood level with a wall. The candidates are ranked by it (the place's best building
stands for the place), once a pass for every unit of theirs.
   - `att` keeps the best attack value whether taken or not (rs055), `best_att` its terms (shown on defend, rs216), and
     `gs_min` the least guarded target (rs200).
2. **Intercept** (army.rs:4325-4604; rs041, rs044, rs045, rs051, rs056, rs123, rs144, rs174, rs219). For each armed mobile
   ground enemy on our side, not covered this tick, for each of our buildings, unarmed builders and our commander (deathmode
   com) it can hurt: skip if we arrive after it kills it (`t >= t_kill`, `t_kill` = its walk into reach + hp / its dps).
   ```
   w     = 1, or (reach / u)^2 for an unseen raider
   keep  = 1 - (guard(o, t) / ours)^2             (the guard cached per building for the pass)
   skip the building when our towers and commander there (stand_at) beat that guard             (rs219)
   catch = the raider's value when it is slower than the body, else 0
   lost  = the building's worth (`building_worth`: its value, an extractor's metal over H too, as the fronts weigh it;
           vs110); our commander: the hp it spends winning, or all we own if what meets it wins (rs174)
   v     = (lost + catch) x w x keep / t_kill
   ```
   Each raider keeps its best place and its runner-up (`rd_best`). For the chosen one, the `save`: a raider slower than us
   and in sight is hunted where it is, for what it kills at its rate over H (at least the building, at most all we have
   standing; rs063, rs065, rs089); a faster or unseen one is met at the building, for the buildings it reaches around it
   (rs071); our commander is met where it stands, and the save is `lost`. `t_save` adds the rest of the save at the
   raider's rate (rs188). Every building in the save is priced at `building_worth`: at its cost alone, an extractor's save
   (124) lost to one Pawn's hold weighed over H (283), and the Pawn skipped the Grunt on it six times and went raiding
   (vs110 f=4387-4567); priced alike, it posts there (`decide` on vs110: `save=5811 loss=0 held=205`).
3. **Raid an unseen spot** (army.rs:4650-4717; rs057). For each metal spot nearer `enemy_home` than `home` with no known
   building of theirs:
   ```
   share = our extractors / their side's spots (at most 1)     (they expand as we do)
   t_c   = their best constructor's walk from their base + their cheapest extractor's build time
   worth = share x min(seconds since we looked / t_c, 1) x the extractor's value
   loss  = army_m x (1 - sqrt(keep)) + base_loss(t)
   v     = (worth - loss) / t
   ```
4. **Retreat** comes first if the force here beats ours (army.rs:4725-4768): `here` = guard(c, 0) plus the **hidden**
   shooter: the unseen damage taken in the last 2 slow updates within the body's spread, as that many of their ground
   fighter that outranges our shortest sight (else their longest range) (rs058). `here > ours`: move home.
5. **Defend** when nothing is worth going for (army.rs:4772-4999; rs068, rs078, rs123, rs187, rs238-rs241). The fronts are
   our extractors, the extractors our constructors are going to build (and claims left while the builder is idle or
   fighting), and home. A front under an enemy tower's reach is out (`tower_covers`, est/raid.rs:78; rs068). One span for all:
   the walk from home to the farthest front (rs238).
   ```
   worth  = each building of ours at its nearest front: value + yield x H
            (an extractor: its spot's metal; a lab: our metal income / labs, rs240; the commander is not a front's worth)
            + at a claimed spot, the extractor going up there (v1a05 f=19837: the claim their Maces walked to read
              w=0/g=0.98, every other front g=0, and the army of 5214 stood at home)
   threat = guard_in(front, span), each enemy counted at the front of our building nearest it (rs241),
            the unseen part only at the front nearest their base (rs239)
   gain   = share(our army + our towers there, threat) - share(our towers there, threat)
   the team's line: each stretch of it is weighed the same way, its worth all that lies behind it for the four teams, and
            the allies who can be there as soon as we counted with the towers ([front-line.md](front-line.md))
   worth is capped by what the foe's fire razes, and what it walks on to is counted, within one time for every place: the mean of
            the body's walks to them (`answer_time`; [front-line.md](front-line.md))
   front  = the largest worth x gain above 0, else home
   ```
   Logs `[front ours= x,z:all(army= seen=) ...]` and `[held x,z:w=worth(top building=v)/g=gain/c=cost/m=met/k=killable[/o=onward/s=stay] ...]` (`o` and `s` where the front was walked to: one that could not be the best is not).
   The cost of a front is the share of the army lost against what meets it there (`m=`: the guard at that front by the
   time we walk to it, never less than the threat shared out to it), by the square law. Priced against its share of
   the threat alone, the army walked to a front and retreated from all that reached it, 11 times in a minute (the
   gate's game in memory, 20:00).
   A front's stake is its own worth, or with it what those there go on to (`o`: every other front's worth, less by the
   walk to it at their slowest's pace over the horizon), up to what they can kill while the body walks its span (`k`:
   their dps x the walk from home to the farthest front x our metal per hp): v1a45 26:40, their 12,300 army at the
   labs read `w=1986`, level with a corner extractor and one raider, and the place changed with every look. `s` is the
   share of the horizon left after the body's walk there. `Army::front` keeps the chosen front's stake and threat, and
   a post prices each member it takes by what the body holds less of that front without it (`[ANV-POST] held=`), so
   the posts no longer drain the body to 1 (v1a45: n=29, 12, 26, 5, 18, 7).

### Escorts: fighters ahead of a constructor (`brain/escort.rs`)

Decided once a trip, when a constructor that walks sets out (`sets_out`), on the army's next frame. It draws on the
body's free fighters alone: nobody on a hunt, a post or a raid is taken.

- **Danger** (`trip_danger`): the walk left by the way's record (`WayDeaths`), the work by how long builders lived that
  far out (`builder_life`). `builder_life` has no end where nobody has died yet, so it can't price the walk.
- **Worth** (`net`): danger x (what dies with the constructor x the share the escort beats - its own loss) - what the
  fighters are worth in the body and the front's hold without them. The raider is one of the kinds seen that can hit
  the constructor, by their shares. Sizes are tried by doubling (`best_size`).
- **Place** (`ahead`): on the nearest foe's own way to the job, as far out as those kinds shoot. The foe is a fighter
  known or one from their base. With no way known: at the job.
- **On the walk** (`with`, `before`, `escorts_on`): each round of the army takes the escort on to a place ahead of its
  constructor's own course, where the foe's way comes nearest to it. The place is at least one order's hold (10 s) ahead and
  the first one the fighter reaches before the constructor does. An order that stands and a step within its guns' reach
  aren't given again. Sent straight to the job, it stood between constructor and foe in 68 of 660 looks (v1a142).
- **End**: the constructor's next job or its death (`escorts_over`); then the fighters are the body's again.

Not modelled: more than one raider at once, a foe from a second side, and constructors that
fly.

### Detachments: post or skip (army.rs:5001-5133)

On an intercept, the members that arrive before `t_kill` are added nearest first; the stand at the building
(`stand_at`) counts first. `react` = the time until the raider's sight meets our first unit, 0 when a stand is there
(rs258). Each added unit lowers the loss `l = metal x (1 - sqrt(1 - (gs/a)^2))`, `gs = guard_post(at, min(max(t_u, t_raider) +
t_fight, t_kill), react)` (rs094, rs174; `t_raider` the raider's walk into reach of the building, gate07: counted to our
arrival alone, three raiders 220 s off each got one Pawn on `gs=28`); adding stops when one more cuts the loss by less than it is worth in the body over the
hold (`fighter_value / H x t_kill`, summed as `held`).

- **Post** when the loss is finite, `save > loss + held`, and not all members are needed: the picked go to the post, the
  raider is covered, and so is every raider the post's guard counted in full there (one post for a group, not one each),
  the rest decide again. `[ANV-POST] f= #raider at (x,z) n= of N save= loss= held= gs= t_kill= react= stand=`
  (army.rs:5139).
  - **A kind that beats the posts is answered with more** (`post_need`, `Brain::post_book`): the raider counts in `gs`
    as `(raiders of its kind posted against + 1) / (those of them killed + 1)` of itself, so the post that goes is the
    one that wins against what the kind has shown it takes, up to the whole body. Never less: weighing the save down
    would leave the better-handled raider alone (owner, 2026-12-09). v1a34: 4,001 posts against 148 raiders, each
    forecast a win, killed 4 of 31 Fiends, 0 of 6 Sumos, 0 of 3 Arbiters (49 of 55 Grunts); replayed, a post's mean
    size at 20:00-35:00 goes from 3.5-4.0 to 5.1-8.9.
  - **The attack is weighed once a look while posts are taken** (`sub`): a post is weighed against what the body it was
    taken from could do by going out; when no post wins against that, the pass runs again for the body that is left.
    Weighed afresh after every post it ran 421-922 times a minute (v1a34 `att.path` 19,410 at 34:00; replayed 6,607).
- **Skip** when no member reaches in time or the save does not pay: the raider is covered (left to the base) and the body
  decides again (rs061, rs067). `[ANV-SKIP] f= #raider at (x,z) n= of N save= loss= held= gs= t_kill= react= stand=`
  (army.rs:5158).
- A raider answered in this look (skipped, met by a post or a hunt, awaited at home) also ends the body's held intercept of it
  (`still_held`, `let_go=answered`): the hold put a refused intercept straight back, 25 of 25 in v1a167-178.
- Otherwise all are needed and pay: the whole body intercepts.

### Formation (`form_up`, army.rs:2524)

Owner: "army moves one by one", "your formations are shit" (rs228: more members idle with a target in reach than firing).

- **Places:** each member stands at its own range from the target, so all fire at once, in a half ring facing the body;
  for `defend` on a line through the front, across the way from their base. Members are ordered across the approach so
  no paths cross. Neighbours stand `max(radius sum, widest enemy blast + radius)` apart; `rows = ceil(width / (pi x
  shortest reach))`, each row a blast further back. The blast is `their_blast`: the widest of the enemies known (army and
  towers), never of the stand-in mix of every unit their labs could make (sim self92: with their army dead that set ~40
  rows, the back rows in our corner, and the army walked home under `attack kept`; `group_spacing` reads the same).
- **Rows by what they hold** (vs107): a row further back is a wider ring, so each row holds what its half circle holds
  (`pi x r / gap + 1`), not an equal share. Split equally, 100 members made 18 rows and the last stood 1,000-1,800
  behind the target.
- **Spread over what stands about the target** (vs107 16:30-18:40 at (4643,1864): 96 of 102 stood beyond their reach
  of the target while the front fought, 8 of our 97 dead there): a body larger than the target's first ring spreads over
  the enemies within the depth its rows would take (seen, on radar, or a known building; not flying), nearest the
  target first, each taking the members nearest it on its own half circle. The rest form rows on the target. The log's
  `rows= spread= behind=`: rows on the target, members spread over the enemies about it, members on the target's rows
  standing beyond their reach (vs107 replayed: `behind` 96 -> 0-48).
- **Waited for:** only members getting nearer their place and not wedged (rs229: a Pawn parked in their base held three
  others 31 s), and the members already holding (they stand still by order, so "getting nearer" never held for them:
  vs100 18:00-22:30, `waiting=58 wave=34/34` of 60, the attack's `t` held at 218 s, `killed=0`).
- **The wave:** the first to arrive, until together they beat `need(t)`, the foes the choice of front
  counted there (`line::headed`: no other place chosen from is nearer to them) that can walk into range by `t`
  (`line::gets_to`); then every member arriving
  before that fight is over (`fight_end` = arrival + guard hp / wave dps) joins it (rs230, rs236). The rest stream in.
- **Hold:** a member that would arrive a tick or more before the fight can start (the first arrival at which those come
  so far beat `need`; `slowest=` in the log) holds; the wave's later members join the fight as they arrive (`wave_t=`, the
  wave's last arrival). Held for the wave's last member, the whole front waited 74-107 s for a Hammer walking out from our
  lab (vs100 replayed: `wave=55/55 slowest=74s`); held for the start, half or more waited on a 60 s+ straggler in 79 of
  403 attack lines against 256 (median wait 28 s against 66). One already holding keeps its first hold (rs229), unless
  that spot is in reach of their armed buildings: `hold_at` steps it out of each tower's ground range plus its own radius
  (vs100 16:27-21:30: 60 held at the LLT/HLLT belt, 59 dead, `killed=0`); `out_of_reach=` counts those stepped.
- **With the allies who come** (`joint_wave`): where all of ours together lose, the allies' fighters ordered to the same
  fight (`team::aims_of_allies`) are counted with ours, each from when it gets there, and the start is when the two win it
  together. The start told is kept (`army.joint_by`): once it is past, only the allies already there count, so an ally that
  doesn't come holds nobody. By our own alone T1's 16 waited 175 s for a wave of 6,487 against 50,118 (v1a207 25:13).
  Where all lose it together too, everybody still waits for the last of ours: open.
- **Into a tower's reach together:** a member whose place is in the reach of a known armed building that outranges it
  holds at the edge until the last member so bound is within a tick of its own edge (`together=`). All towers are one
  front, each member timed to the first reach it enters: held by tower, a member last for one tower and not for another
  held at the second's edge, and the first waited for it forever (sim rc0b 23:00-30:00: 777 of 999 big-army ticks with
  70% holding, a Rocketeer standing at the wave's start for over a minute).
- **A place is recorded as sent only when the unit carries it:** `army_move` may hold a repeat inside the unit's 10 s
  and says so; recorded anyway, the wave's slowest member was never sent again (sim rb8a f=26947-27037, `d=3123
  was=3123 sent=0`).
- **Tumbleweeds** (a unit whose weapon is its death) stand out of their blast's reach of our commander (army.rs:5205-5246;
  rs241: our own Tumbleweeds' chain of blasts killed the commander at full health).
- A retreat has no formation: every member moves home at its own speed.
- A hurt fighter is mended by a builder that found nothing better (`repair_pick`, econ.rs), where it stands and only while
  it stays in the builder's reach. No fighter is pulled back to a repairer yet: allowed (owner, 2026-12-26), not coded.

### Giving the order (army.rs:5185-5329)

- `changed` = the target moved by more than the body's walk in 2 slow updates, or the mode changed.
- A member is sent (`move_to`, a MOVE order, so it fires at whatever it passes: players moved Hammers and Maces with MOVE
  in 2825 of 2884 orders and fired in 258 of 330 contacts; ours under fight orders fired in 52 of 555, rs248) when
  `changed` or its place moved more than it walks in a tick.
- While unchanged, a member with an empty queue gets `move_to` the target. Posted members get `move_to` their post; a
  member leaving a post rejoins the body's target. No member ever gets a FIGHT (attack-move) order: what it shoots is
  picked by the micro (`[ANV-AIM]`, `CMD_UNIT_SET_TARGET`), never left to the engine (owner, 2026-12-04: "army should
  not use attack move, thats very noob").
- Logs: `[ANV-FORM] f= <mode> n= sent= why=new/tgt/form/go waiting= slowest=<s>s <name>#id@x,z d= was= wave=a/b wave_t=<s>s off_ground=[ out_of_reach=]` (army.rs:5358), then every tick,
  kept or changed (rs091): `[ANV-ARMY] f= <mode>[ kept] (x,z) n= spacing= ours= enemy= unseen= unknown_m= here= hit=
  <prior_note> meet= <why>`. `why`: intercept `[raider= seen= v= save= t= t_kill= w= come= keep= second=]`, defend
  `[front ...] [held ...]`. Until 2026-12-28 the body also had modes `attack` and `raid` (`att= n_att= gs_min=`,
  `best_att=`, `[ANV-ATT]`, `[ANV-ATTB]`, `[ANV-WHOLE]`): older games' logs hold them. Attacks are goals only now:
  *Raiding party (`raid_party`, army.rs:1662)*, below.

## The micro: each member to a clear shot (`micro`, mod.rs:3596)

Every slow update (mod.rs:2024), for each member:

- **In reach**: any enemy in sight or on radar it can hurt, within its flat range, with a clear line over the ground
  (`path_clear`, defs.rs:368) and within the reach at the target's height (`reach_at`, defs.rs:327; rs248: Hammers 100-190
  below Thugs counted in reach and stood idle). One is enough (rs266).
- **Target** (owner, 2026-12-04: "targeting should absolutely not be automatic"): the candidates are ranked before any
  trace, and the first with a clear shot is the unit's target. Worth = threat x rate / left (the square law: the fire an
  enemy takes off our army for each second of ours spent on it):
  - threat: the value a second it takes off us, once a look: its guns' damage a second on each member within their reach
    times that member's value a hit point; and for a resurrector in sight that a member can hit (a Graverobber), the value
    it raises a second at the best wreck within its build distance plus one look's walk (`features_in`, each feature's
    facts and what it raises into read once): its resurrect speed (`UnitDef_getResurrectSpeed`, `Def::rez_speed`) over
    that unit's build time. vs108: 19 Graverobbers raised 44 of our units, which killed 97 of ours; with a gun's threat
    alone theirs was 0, and 15 of the 19 died after 12:00;
  - rate: this unit's damage a second on it, times the flanking bonus of the side it would hit (`World::flank_k`, its side
    followed from our hits, `World::flank_hit`);
  - left: its health (`World::enemy_hp`, asked once a look) less the fire already given to it this look over one of this
    unit's reloads. One that dies before this unit's next shot lands is ranked last.
  Ties (what deals us nothing) go by value x rate / left, then the nearest. The pick goes to BAR's set-target
  (`Game::set_target`, `CMD_UNIT_SET_TARGET`), which holds through move and fight orders and which the game drops when the
  target dies or leaves sight and radar (`unit_target_on_the_move.lua`). It is sent only when the pick changes:
  `[ANV-AIM] f= u= <name> #eid <name> threat= rate= left= worth= value= of=<candidates> was=<#old|->`.
- **Fired**: a shot within its slowest reload (or one slow update) (rs208).
- **Step**: one neither in reach nor firing walks toward the nearest target, from its distance in, 8 elmos at a time, to
  the first place with a clear shot, and is sent there (`move_to`): `[ANV-STEP] f= u= <name> at (x,z) #target dist= dy=
  reach= -> (x,z)` (mod.rs:4049). Not while the army retreats or the member is away, and not while a step is under way:
  ordered again toward a moving target the step never ended (rs253), nor at another target (rs257).
- **Its own range kept** (owner, 2026-12-08: "are you still handling attack range wisely?"): a member inside what its
  target reaches by the next look (the target's reach on it plus its walk in one look), whose own reach still covers the
  target from beyond that, steps back along the line to its own range's edge when less fire of every enemy seen (each by
  its reach plus one look's walk) reaches it there, and the shot from there is clear. Weighed only in that case. Before,
  nothing stepped a unit back: it stood where the army's order left it, often inside a shorter gun's reach.
  (The edge is the farthest place beyond the target's reach the shot clears from, not the full flat range: v1a171.)
  `[ANV-KITE] f= u= <name> at (x,z) #eid <name> dist= theirs= ours= fire=<here>-><there> -> (x,z)`. In memory on v1a12's
  tape (25 min, both teams): 218 steps, Warriors off Halberds (325 against 300), Fatboys off Arrows (700 against 575),
  each from 360-440 dps of their fire to none.
- **Circling** (owner, 2026-12-08: "with boats + heavy non atrillery vehicles the movement should be circular to avoid
  projectiles and rotate bodies"): when every recent hitter is seen and every gun of theirs that can hit the unit is
  dodgeable (`speed x flight time > radius + blast`, not `always_hits`), and every mount of the unit can fire square to
  its motion (`Weapon::arc`, `main_dir`: `UnitDef_WeaponMount_getMaxAngleDif`/`getMainDir`, read once), it walks one
  look's way round its target, at its own range's edge when that is beyond the target's reach, otherwise where it
  stands, the side with less of their fire on it (equal: the side it took last, `Brain::strafe`). Not when it kept its
  range this look, nor in a pull-back or away: `[ANV-STRAFE] f= u= <name> at (x,z) #eid <name> r= side= fire= shooters=
  -> (x,z)`.
- **Out of aim**: a step is due by its walk plus one reload, and on reaching the place one reload more (rs255). It ends on a
  shot or the target gone. No shot by then: `[ANV-NOREACH] f= u= <name> at (x,z) #target: no shot from its step`
  (mod.rs:3787), and (our kind, their unit) goes into `out_of_aim` (mod.rs:175): a unit's script limits how high its gun
  aims, which the AI interface does not show (rs251: 53 of 55 steps at Thugs on a plateau ended without a shot).
  ([SCRIPT_SIGHT.md](../../SCRIPT_SIGHT.md)).
- **Counters**, per minute in `[ANV-CHECK]` (army.rs:5573): `microContact microFired microNoReply microOutranged
  microIdleInRange microStillHit microShort microStepped microAimed`.

## Hunt: detachments (army.rs:1263)

Raiders are hunted by members of the body (rs046: one Grunt killed 4 extractors alone).

- **Hunters go for the raider itself** (`hunter_goes`), faster than it or not, for as long as it is in sight or on radar.
  Without sight they go to where it was heard hitting us, an ally's hunters to where it was last seen, and the others guard our
  building nearest to that place. Until v1a204 a slower hunter was sent to the building the raider was foreseen to come to
  next; it came to 11-19% of them.
- **How soon they are on it** (`on_it`): the hunter's walk to where the raider is, while it stays (a raider on our side, a
  worker until its work is done). One that runs home counts only for a faster hunter that has it before it is there.

- **Ends** when the hunter or raider is gone, the raider leaves sight and radar, or it is back on their side:
  `[ANV-HUNT] f= end #hunter on #raider <hunter dead|raider dead|raider gone from sight|raider lost|raider home>`
  (`raider home` doesn't end a hunt on their Commander: `stays_prey`, v1a173; its re-weighing does)
  (army.rs:1291; rs054).
  What a raider would raze counts at the share raiders have razed of their told tours this game (`Razes::share`; v1a131: 857,608 told,
  18,868 metal razed).
  A hunted raider's death is an event: `on_enemy_destroyed` sets `raid_new`, so the hunt is weighed again at the next
  army frame (`army_parts`), not at the round 10 s on (sim seed_od54c_8: hunters walked past a dead Banisher into two
  Goliaths for 9 s, four Lunkheads lost; od62 over seeds 0-9: trade 0.73 against 0.65, Goliath kills of ours 360
  against 474).
- **Held for its own time:** a foe that crosses our line elsewhere opens a hunt only when the time the hunt was told to take is
  over, never under ten seconds (`hunt_stands`; v1a194-196: 169 of the 189 hunts opened so were still on their way).
- **A newcomer in its fight** ends a hunt only when its own hunters no longer beat the raider with all that is there now
  (`hunt_stands`, `wins`; since v1a203). Let go for any newcomer, 840 of 1,207 such hunts (v1a198-202) got no work instead.
- **No other work, no end** (`stays_on`): hunters a new weighing gives nothing stay on their raider while they still beat all
  that is there (`beats_there`); logged as `stay`. Let go when the rest of the chase read `not worth it`, 71 of the 94 whose
  hunt far news had opened stood without work (v1a202 and v1a203 replayed). A larger raid is weighed first, with them free.
- **The first look** sends the fewest that win; where those don't pay it asks the count worth most (`first_sent`).
- **Weighed again** (news in its fight, `hunt_stands`): it has the first claim on its own hunters (`claimed`). Another
  raider takes them only if what came to its pack on our side since that hunt was weighed (`came_since`) is worth more
  than the pack they hunt, or if both stand in one fight (`one_fight`). Before, raiders went by the armed worth around
  them, and hunters changed raider every 4-10 s, 600-1,050 short of the old one, for one worth the same (v1a144, v1a145).
- **Targets:** every armed or builder mobile ground enemy in sight or on radar on our side, not already hunted (rs090: a
  Rezzer raising our dead).
- **How many** (`hunters_sent`): the count worth most, what the front loses with each gone in it (v1a126: the fewest that win by a
  hair went and died). The older check, that the rest at home still beat their whole army, is deleted: with the front's
  price in, it changed 4 of 416 hunters of v1a193 replayed to 22:00, and none of v1a194 to 10:00.
- **Hunters:** free members (not away) faster than the raider, nearest first; the fewest that pass the time test and
  beat what can reach the raider are found by halving over the counts (the force model asked log2(n) times, not once per
  count: v1a12 at 17:00 asked `hunt.force` 14,239 times a minute with 38 members at home; replayed with halving, 1,316),
  and that set is weighed:
  ```
  t     = the last hunter's seconds until it is on the raider (`on_it`)
  skip if the raider is home first                      (rs050: t=689 s after an Instigator)
  them  = what of theirs can reach the raider by t (unseen: share of its disc)
  skip if our strength <= theirs
  loss  = hunters' metal x (1 - sqrt(1 - (b/a)^2)) + our units hurt by the hunters' blasts until it dies (rs084)
          + a lent hunter's time away at what our fighters really earned a second (`time_away`), + the front and posts ours leave
  saved = the raider's value + our buildings it would kill in t, nearest first (run + hp/dps each)
          + spots it denies: the metal each spot without an extractor in its reach (range + its run while our slowest builder raises one) would make x the time it has stayed (rs108)
  hunt when saved > loss
  ```
  `[ANV-HUNT] f= <name> #raider at (x,z) n= saved= loss= t= us= them= stayed=` (army.rs:1588). Each hunter gets one
  attack order on the raider (`chase_unit`, mod.rs), which follows it while it is in sight or on radar. Moved to where the
  raider stood, three Pawns took seven orders each after one Grunt (sim idle20 f=15277-15997, the churn stop at 8:53).

**Going in together** (`go_in_together`, `waits_for`; one hunt whoever's its hunters are: each player tells its own as `Anv_allyOn`, and all ask the same rule of the same list). Hunters of a raider with armed company, or one that beats each of them alone, wait
for the one with the longest walk by guarding it (`[ANV-REST] ... the last of the hunt`). Only those the foes' fire
reaches within an order's hold (10 s) wait; farther off they walk on, and nobody waits for a hunter itself held on a
guard (v1a139 T1 stood two minutes while two allies' bases fell).

## Raiding party (`raid_party`, army.rs:1662)

A few fast members raid their extractors while the body holds, as a player does. Before, a raid was the whole army or
none, so raids stopped once the army was needed at home: vs103 had 38 raid lines, all at 2:33-9:23 and each the whole
army, and after that the only goals were their base and the middle (owner, 2026-12-07: "you seem to be focused on raiding
his main base only").

```
spots = the extractors of theirs we know (seen, or on radar), each matched to the spot within its footprint
        (BARb stands them ~82 off the spot centre; vs104: none of the 7 known had been a target)
t_c   = their quickest constructor's walk from their base to the spot + its build time of their cheapest extractor
worth = extractor's value + spot metal x extraction x t_c
        and every other unarmed building of theirs (no lab): worth = kill_worth (above), a Construction Turret, a
        converter, a Fusion (owner, 2026-12-08: "the high value targets are enemy construction turrets, converters,
        advanced fusions, fusions, constructors")
walk  = from where the members are, step by step round every tower of theirs whose reach the line crosses, just out
        of its reach (a tower over the spot itself is fought there); the fire still taken on it, as metal
free  = an army member not away and with no enemy seen or on radar in reach of it this tick (one in a fight at home
        is the army's: v1a11 sent and ended 54 parties from the fight in our base, each `beaten where it stands`)
party = the fewest free members, fastest first, that beat what of theirs can bring fire on the spot while the party
        shoots the extractor down, what meets them where they gather, and what meets them on the way at each tick's
        place along the walk, as the end check reads it there (found by halving; square law)
loss  = the party's metal x (1 - sqrt(1 - (them/us)^2)) + the towers' fire on the walk
book  = the parties ended so far: worth forecast W, worth taken K (the target gone), loss forecast P, members dead L
worth = worth x (K + worth) / (W + worth);  loss = loss x (L + loss) / (P + loss), at most the party's metal
held  = sum of the members' worth a second in the body (`in_body`, as a post is charged) x the trip
v     = (worth - loss - held) / the slowest member's trip
```

The book is the forecast set against what happened: this party's forecast counts as one more outcome beside the ended
parties' of the whole side (`team::raids_ended`), so with none ended it stands as it is. Each end logs `[ANV-RAIDB] f= party of n weighed worth= loss= spot=: took= lost=;
all so far worth= took= loss= lost=`. A raid took its worth where the building it was sent at, or found at a guessed spot,
is gone from what we know of theirs (`Army::raid_took`), whatever ended it. A party that died to the last unit is closed by its
open forecast (until 2026-12-26 neither held: 51 of 178 never ended in the book, 31 of 46 kills counted as nothing taken, sims cor_n59_0-7). The fix of both lost games: raid-model.md. The sent line shows both (`worth=weighed/forecast loss=weighed/forecast held=`).
Before the book and `held`: 15 parties in v1a32, 13 beaten where they stood, 51% of the army away at the mean; replayed
with them, 2 parties.

Spots are taken in order of an upper bound (worth / the quickest trip) and the search stops once no spot left can beat
the best found. The best spot with v > 0 gets the party: `[ANV-RAIDP] f= sent n= of <free> to (x,z) v=`; with none,
`[ANV-RAIDP] none` says why (no free member, extractors known, those no party wins at, those worth under the loss).

After a search that found no party, a spot is weighed again only when what it was weighed on changed (`raid_key`,
`raid_weighed`, `raid_free`), and the `none` line names it (`why: freed= gone= new=`):

- **new:** the building is new to us.
- **gone:** an armed one of theirs that can shoot one of ours is gone, and its reach covered the spot or the straight way
  there from a free member.
- **freed:** a member is free that wasn't in that search, and its own trip is short enough for the spot to pay.

Before, one armed unit of theirs dead anywhere (of about 540) weighed all 534 spots again, and one dead while another
came into sight asked nothing, as only their count was kept. g8v8b t0 replayed, 21:00-22:00: 9,017 spots weighed, then
2,982, every order the same.

Members walk the steps round the towers together: each is given the first leg only, and the next once every living member stands
idle at this one, or once those there are enough (`enough_there`, below; `raid_gather`, on the engine's idle event and on a member's death, nothing per tick): `[ANV-GATHER] f=
n= at (x,z) -> <next leg|the spot> legs left=`. A player sends a party with a gather wait at each waypoint ("P" mode);
the engine's gather wait reads the player's selection (Recoil `CWaitCommandsAI::GatherWait`), which an AI has none of,
so the waiting is ours. One whose order was held when the party left is told the
leg once its hold is over (sim idle22: a Grunt stood at its old place while the other raider went alone). Given the whole way queued, each walked it at its own speed and they came strung out. Ctrl-move
(group speed) is in `SelectedUnitsAI` too and is not open to an AI either. Members and, in reach of the extractor, get it as their target; never an attack-move
(owner, 2026-12-07: "YOU STILL DONT SEEM TO AVOID SENTRIES WHEN RAIDING, THERE ARE A LOT OF OPEN SPOTS"). The party stays
until its target is gone from what we know of theirs (`the target is gone`, `the extractor is gone` before 2026-12-08; a spot counted done once inside a
member's sight ended parties with the extractor standing behind a rise: vs104, 48 parties, none killed), then weighs
again from there with the same members. It comes back to the body when what may reach it is likely enough to
beat it (`beaten where it stands`): a kind expected once or more is there, less than once is a chance (`beaten_odds`). It
turns back when that chance of what the party is worth is no less than the chance left of what its spot is worth
(`turns_back`). Until 2026-12-23 a Commander 2% likely to be there turned a raider back for certain. A building of theirs killed while a party is out logs `[ANV-RAIDP] killed` with the nearest member's distance.
**When a base of ours needs the party (2026-12-28, after v1a205 10:17: 25 fighters bound to a goal across the map for 379 s while
two bases fell).** `home_calls` asks, for each place of ours under attack, whether the party could win there, when it could be there,
and what falls between that second and the second it would be back from its goal. More than the goal still has to take: the goal
ends (`a base of ours needs them`), or is not begun. What falls before the party could come is lost either way and not counted
(`home_first`).

**Who is worth a call (2026-12-31).** Three things were wrong, each measured on real 4v4s (PROGRESS.md):
- The group was counted as dead with every call: 621 calls told to kill 2,106,000 worth for 1,138,000 killed 287,000 for 535,000. A call now pays by
  what it saves alone (`home_first`).
- Most groups raze nothing. Only one that hit a building of ours within the last decision is asked about, and what it saves is bounded by what a worth
  of those who hit us took so far (`Hitters`), not of all who ever came.
- Help that would come later was counted as there. At hand is a gun that reaches the group now, or who is called there already (`at_hand`); one whose
  order would end there can be called instead. Until then "those at hand win" was said at 19:23 of v1a255 for 20 fighters due within 81 s, and the
  base was gone in 40.

An ally in reach counts once (`beyond`). Why nobody is called is logged (`stay`).
A goal can also be a factory or a Commander, whose worth holds the side or game its fall ends (`com_prize`).
**What a goal is worth (2026-12-28).** Its gain is the buildings razed and the armed units and towers of theirs that come to
hold the field (`felled_worth`, by the share of each that can be there), against what the party loses (`loss`) and would have
earned meanwhile (`held`); a field the party loses at is refused whatever it holds (`goal_pays`). What it took is booked the
same way: a building as it falls (`raid_fell`), an armed unit that falls within a member's reach (`raid_killed`; an ally's
members count, whoever fired). A still radar dot on a metal spot is priced as an extractor of their kind (`dot_on_spot`).

**The side's goal (2026-12-28).** What a party is sent at is a field, not one extractor: from each building the search goes on to
the next while that raises the worth taken a second (`field_from`). One goal is out at a time for the whole side: the free
fighters of every allied army can be called to it (`Army::calls`, a goal told by `goal_mark`; the ally's side is `lent`), they
gather first and wait no longer than `raid_until`. A field held too strongly is taken in part, halved while all lose. When a
building falls they go on to the next (`raid_next`); the goal ends only when the field is razed or empty, when what stands
there beats them, or when they are dead. As many go as make the most of it, from the fewest that win up. Two prices were
wrong and are read from this game's record now:
- `book_of`: raids at buildings we saw took 62% of the worth they were sent for, raids at guessed spots 2% (v1a190, 193,
  196-199); one book priced both, so what we saw read worthless. Each has its own.
- What a goal's party is charged for being away (`fronts_lost`, logged `held=`): what each front of the side loses without
  the fighters taken from it, our own front and each ally's (`Anv_allyFronts`: what is at stake, what comes, the towers, and
  who holds it). Nothing else: until v1a210 each member was also charged what our fighters earned a second (`away_rate`,
  deleted), which refused 272 of the 282 priced goals of v1a209 that gained more than they lost. A party may be every free
  fighter of the side, and `home_calls` weighs the whole party, the allies lent too, against each base that falls

A building of theirs is no goal when our own guns kill it before a party could walk there (`falls_first`: its health over the
damage a second of those that reach it). Until v1a210 being in reach was enough, and a Juno, which reaches the whole map and
harms no building, left its player with no goal from the second it stood.

**One attack for the whole side (2026-12-31;** owner: "merge the attacks into one big attack - simplify the code, test that" / "please
think about how you organize the attack"**).** One of our players leads it, by a book our AIs share (`team::leads_attack`: taken, kept, let go when it finds
nothing worth attacking, lapsed after `REDECIDE_FRAMES` without a word), and the free fighters of all four go with it (`Army::goal`, a `Party`; `raid_parties`).
Each look follows it, then weighs a larger one for its place (`Army::out` holds it meanwhile, `goal_cost`). Until then every player held as many as paid: five or
more were out at once most of the time in six 4v4s, 17 fighters (median) in the largest.
- *Who is free.* A fighter is left out where ours who can fire at its place lose to theirs who can (`fires_at`, once for each piece of ground). Until then each
  was held alone against all of theirs: 63 % of all fighters were left out from 50:00 on in v1a264, 43 % from 40:00 in v1a256, more the larger both armies were.
- *Lining up.* The last stop before the target lies where the first gun of theirs we know the place of begins to reach the way (`line_up`), and the party goes on
  from there once it is together (`raid_gather`).
- *The order.* Each stops its own reach short of a stop (`stands_off`): short guns in front, long ones behind, all of them firing at one place together. No pace is
  kept on the way to the line and from it.
- *Joining.* A party beaten where it stands first asks who of ours beside it would win it (`joiners`).

Raiding members count as away for the body's posts (`leave`, `away`). Before (guessed spots): `present` = the share of
their spots they hold sent 46 of 48 vs104 parties to ground with nothing on it.

## Bomber runs (`brain/bomb.rs`)

One place decides which building is bombed, by which kind, by how many, and what a lab's next bomber is worth.

- **A run is priced for every size**: the fire on the way in and out is the run's one total, shared by the bombers, so a
  bigger wing loses no more metal and drops more. The size taken is the one whose kill, less the bombers lost both ways, is
  worth most.
- **Every run is closed** against what happened. Damage the known guns don't account for goes into the book and is added to
  every later run's forecast per second of flight. Runs that come home whole wash it out.
- **What follows from it:** more bombers where that pays, another target, or none. A lab buys no bomber when no run pays.
- **Not done:** fighters or gunships flying along; the book is one number for the whole map, not one per place; allies'
  Anarvās don't share it.

## Their commander and ours in the army

- Their commander is in every guard (it builds, but it is armed; rs117) and is an attack target worth all they own under
  deathmode com, once our survivors can kill it (rs142, rs255), at the game's worth only as the last Commander of the last
  side, else at its own and its side's (`their_com_takes`). Unseen, it is searched for among their buildings (rs210,
  rs216).
- **The commander hunt** (`com_hunting`, `com_hunt`, `look_at`, army.rs): once they have no building left and the
  commander was never or no longer seen, the army's members' sight is kept as looks `(place, sight, frame)`. A look rules
  a building out for good. For the commander the map is cut into cells a look holds whole (side sight x sqrt 2). Each
  cell gets the earliest frame it can hold the commander: spread from its last place and frame seen (`World::com_seen`,
  kept after it leaves sight, dropped when it dies; never seen, their start at frame 0), a cell's walk at its speed a
  step, and never before its own look's frame plus the walk in from that look's edge. The candidate is the open cell it
  could have reached soonest, equals by the least walk for ours, so the search goes out ring by ring from the sighting;
  worked out once per frame and sight for every asker (`army.hunt_cells`). The scout goes to the same point when no box
  spot is left. Spread from every unlooked cell, or taking the open cell nearest ours, the army drifted over the middle
  (hu25, hw30_1: 260 of ours from (3967,3500) to (6300,2567) while he stood at (8,9)); from the sighting, the 4 Liduric
  seeds end 15:05, 18:57, 16:04, 11:25 (hx30, was 2 of 4). Until 2026-12-20 each look ruled the
  commander out of a disk shrinking at its speed alone, every look was open again within ~10 s, and the army flipped
  between three empty spots every 5 s from 20:00 to 25:00 while Liduric's commander stood in the map's corner (8,9)
  (sim sd25_1). Before, with every building dead the army
  stood at their start box while the commander walked away: the in-memory 1v1 on v1a02 ran to 40:00 unfinished
  (m1v1n); with the hunt it ends at 17:33 (m1v1o), and v1a01 at 13:09 (m1v1p, was 30:42).
- Our commander is not an army member. It is a place the army intercepts for (rs144, rs174), part of `home_force` while it
  stands on our side (rs227), and the army is cover for it in [safety](safety-retreat.md) and
  [commander.md](commander.md).

**Citations:** rs030-rs033, rs041, rs044-rs046, rs048, rs050-rs058, rs061, rs063-rs065, rs067, rs068, rs071, rs072, rs076,
rs078, rs084, rs087, rs089-rs091, rs094, rs099, rs108, rs115, rs117, rs123-rs125, rs142, rs144, rs174, rs180, rs184,
rs186-rs188, rs191, rs200, rs203, rs208-rs210, rs213, rs216-rs219, rs226-rs230, rs236, rs238-rs241, rs243, rs244, rs248,
rs251-rs253, rs255, rs257-rs259, rs264, rs266.

## A walk to a front is ended

A body sent to defend a front goes on to it (`kept_front`, `Army::front_to`) while that front still pays, unless more of theirs is
met at the front worth the most now than could come to the one it walks to: a gap nobody has reached yet is what it goes to hold. A
front redrawn a little further on is still the same front. It chooses anew once it is there (within its reach), when the front is
gone or pays no more, and after a retreat. A few of its units sent after a raider don't end the walk of the rest (`walk_after`):
those are picked first and the rest choose again in the same look, and until 2026-12-28 that first choice wiped the walk of them all.
The log says why a walk goes on or ends (`walk=`, [logs.md](logs.md)). Before, each look's sightings changed the best front, and the teams' bodies turned round
on the way: v1a162's four teams moved their place to defend more than 1,000 away 41 to 64 times each from 5:00 to 30:00.

## A post held together with allies

Where our own free fighters and then our own hunters can't win a post, the allies' free fighters are asked for (`called_to_post`):
those in their team's body, in no other call of ours, that are there before the raider has razed what the post saves, nearest
first. The post is priced once more with them, by the same fight as before; what they leave behind costs their side, not our front.
It is sent only when one of ours is in it and it saves more than it loses. The call is told as a joint hunt's (`Army::calls`), and
the ally decides whether its unit answers (`answers`). A refused one isn't asked again within a round (`post_no`). Shown by v1a160:
652 of 1,352 refused posts were ones all four teams together would have won. `[ANV-TEAM] joint post`.

## A raider is answered by one force

`Brain::hunt` chooses a raider's hunters from one list, nearest first: our free fighters, ours at posts, and our allies' that are
free, on this raider already or posted against its group (`team::answers_to`). The fewest that win are found on that list, and the
set has one of ours in it (`with_ours`); one that is all allies' is led by the ally nearest to the raider. Where theirs come first,
we answer with ours alone when those win.
- A fighter at a post against the same group costs the hunt nothing: that raider is what it was posted for. One at another post
  costs what that post was sent to save, once a post (`posts_left`), so a lone scout empties none.
- Until 2026-12-27 posted fighters were left out and allies asked only after no set of ours won, then not again for 10 s. In v1a195
  that left 45 of 63 raiders for want of a free fighter, 49 of 75 in v1a194 (2:00 to 10:00); their price refused 0 and 2.

## What a hunt costs the army at home

`Brain::hunt` refuses a raider when what stopping it saves is less than the hunt's fight and the hunters' time away (`away=`).
Its hunters are only fighters that can hurt the raider (`that_hurt`). A hunter's time away is its walk out, the kill and the
walk back, never longer than the walk out (`way_back`). It is charged only to fighters an
ally lends; ours pay what the front loses without them (`front_less`). Until v1a211 ours paid both for one absence.

## One price for a fighter off the line

A new post, a hunt and an escort all pay the same for each fighter they take (`Brain::front_less`, `front_lost`): what the front
is worth, times the part of its chance to hold that goes with the fighter, for the time it is away. Each had its own copy, and
hunts paid nothing. Standing posts and raids are not on it yet. The
log shows it as `front=` in a hunt's `loss_parts` and `held=` for an escort.

A post saves the first building whole and the rest at the part of their told razing raiders have carried out this game
(`Razes::post_save`); a Commander counts whole.

## A hurt fighter goes to be mended (`brain/mend.rs`)

Before the hunts are chosen, each hurt fighter of the army is weighed (`mend_send`): the worth of the health it lacks, less what it would earn until it is back, or until it dies where it is (`mend_gain`). In a fight it earns what its fire takes off its target, out of one what our fighters earned a second of this game. The repairer is the turret, or the builder at a frame that keeps it there long enough, that has it whole soonest, those before it counted. One that would die within their guns' reach on the way stays.

It is then commanded by "mend" (`Brain::commander`): no hunt, post, micro or charge has it. In reach, the repairer is told to mend it before its own queue (`mend_serve`), told again when the time is over, and the trip is given up at twice the time it was told. Its health is read while it is there: worked out from its own healing, a repair of two seconds was never seen.

Its life is not counted as a gain: counted, fighters with 97 to 99% of their health ran from whatever outranged them. Not yet: allies' turrets, who follows it out, and turrets built near the front for it.

Nobody leaves an attack of ours, an ally's attack or a call to a base for it (`Army::may_mend`): each priced alone, over half the metal of v1a238's three large attacks went off to repairers in the middle of their fights.

## An attack is over when nobody is left on it

The goal keeps its target itself (`Party::raid_at`), and lives while any unit of ours or of an ally's is on it (`Party::manned`). With none of the planner's own left, the allies' are still told where to go (`Army::calls`) and walk on leg by leg (`raid_gather`). Before, it ended with the planner's last own unit: v1a238 sent 106 allied units home so.

## When an attack goes on from its stop, and what may take its place

- **It goes once those there are enough** (`enough_there`): they win alone, and what they lose more than all of them together would (the square law) is less than the party's time until the last one comes is worth. The rest
  go straight to the next stop. An even fight waits for everyone. Until then it waited for the last one: 282 units of four players stood for him until the attack was called off (v1a273 25:30-29:35).
- **Where it gathers** (`musters`): at the spot on its way where most of it, by worth, stands already and the fewest known guns reach.
- **What another attack must beat** (`goal_cost`): what the one out would still bring a second; one done later, a smaller one, and one that wins only with the same units never take its place. One over its time bars
  nothing. Who joins an attack doesn't put off when it is due (`joined_by`).
- **A nuke launcher of theirs** is a goal for what it still kills (`raid_goal`), and one we can't see but must be there stands on the map in the dark ground nearest their base (`dark_cells`).

## What a shot lands

- **Flight** (`Weapon::flight`): a rocket starts slow and speeds up; what its target walks meanwhile is what it can dodge by. A gun's scatter is counted beside it.
- **Blast** (`Crowd`, `group_crowd`): how many stand within a blast is counted from where our units stand (each distance's own number), no longer guessed from the nearest gap, which overpriced wide blasts most.
  `[ANV-ARMY] crowd=` tells it, `[ANV-LAND] told=` what a shot was told to land beside what it did.

## Hurt units in a fight's price

A foe out of sight keeps the health last read of it, healed forward by what its kind heals (`foe_hp` in `world.rs`); one
never read, or last seen unfinished, counts whole. The missing health (`Group.lacks`) comes off the force expected at a
place, and our own body's off ours. Damage output stays whole on both sides: a hurt unit fires in full until it dies.
Not covered yet: a raider's price at our buildings, foes met on the way, and the length of a D-gun fight.

## A wounded unit counts for what it still fights as

In a hunt each foe, and each hunter, counts as the root of its share of health (`stands_for`): it deals the same until it dies and dies that much sooner, and strength is the root of
damage times health. Goals, calls to a base and the hunt's price still count whole units.

## A gun out of their way doesn't hold a base

Whether those at hand hold a base (`home_calls`) counts every gun of ours that reaches the attackers with its damage, but its health only if they get to it before help would be there (`meets`).

## A larger goal takes the fighters of smaller ones

A search for a goal counts our fighters on the body, on hunts and on the attack out (`may_go`), and the allies' on it. Taking them calls those hunts and that attack off, and the
new one pays for them: `hunts_cost`, and `goal_cost` (what it would still bring a second, `raid_pays`, for as long as the new one takes). A goal about to arrive costs
too much and is finished first. A party made up for the most part of one already out is no larger goal and never goes: it is the same fighters turning round (v1a258: 120 of 143
called off so). Those on their way to be mended, on escort or lent to an ally's goal are not counted.
