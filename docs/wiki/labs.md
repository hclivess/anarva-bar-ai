# Labs: building one, and what each makes

[Back to the tree](index.md)

## Building a lab

A lab is a builder job in `jobs()` (jobs/lab.rs:16-294), ranked with every other job ([builders.md](builders.md)).

### Sites (jobs/lab.rs:60-76; site.rs)

- **Where:** a frame of this lab we already started is the one site, and so is one another builder is walking to
  place (its claim): the job is what is left of it (jobs/lab.rs:24-76; rs087: 53 Bot Lab frames left to decay when each
  site priced a whole lab; rs259: two builders each priced a new lab while the first was still on its way). Otherwise two
  sites are searched by `lab_site` (site.rs:803), each within `build_distance x 4` (jobs/lab.rs:71): about `place` (the
  builder moved toward `enemy_home` by its build distance) and about `at_home` (home moved the same way). rs163:
  searched about the builder alone, the Bot Lab went up by the corner extractor 1150 from home and died at 2:32. Both
  are priced; one is kept later.
- **Off the spots.** A facing whose body or door lane covers ground an extractor would take about a metal spot is
  dropped (`spot_ground`: the largest extractor's body about each spot), and `mex_place` never puts an extractor on a
  kept lab site's body or lane (it falls back to the spot's centre).
- **`lab_site`** (site.rs) tries the four facings. For each, the key (`door_key`) is (its door opens on a step its least
  climbing unit can't take, `build::Sites::door_slope`: the plant levels the ground under itself, so on a hillside its door
  ends in a step that is in no slope map we read; blocked squares in the door lane +
  buildings in the lane, path length from the door to `enemy_home`). The door lane runs one lab depth out of the door
  (`body` site.rs:327, `lane` site.rs:344); a square is blocked when steeper than the least `max_slope` among the lab's
  ground units (`steep`, site.rs:382, SQ=16 elmos; the slope map from [init.md](init.md)). The lexicographic minimum wins
  (fewest blocked squares, then the shortest path to them). rs098. **Note:** `face=F f0:b/path f1:... `.
- **Allies count.** What stands is ours and our allies' (`standing`), so an ally's Guard in the lane is in the way, an
  ally's lab keeps its own doorway free of our buildings (`door_lanes`), and a site held for a lab of ours is let go when
  an ally begins a building on its body or lane (`drop_lab_sites`, `World::ally_new`). The owner's Angel Crossing game
  (2026-12-24, three Anarvas, "AGAIN YOUR T2 LAB IS BLOCKED"): an Advanced Vehicle Plant finished at 9:06 with an ally's
  Solar Collector ordered in its lane at 6:12, three Guards of another ally finished there after 10:28; its longest wait
  between units went from under 3 s to 40 and 49 s. Told by the gate `door` (`[ANV-DOOR]`). Not covered: the way out
  beyond that first lab depth, and the walling test (`walls_in`), which still sees only our own buildings.
- **`site`/`site_in`** (site.rs) keep every other building off the ground that is spoken for: lab door lanes, the
  ground a lab's chosen site holds (`lab_sites`, body and lane), our mobile builders' bodies, and (for all but an
  extractor) the largest extractor's footprint at every metal spot. The engine's search (`ClosestBuildPos`) tests only the
  ground and the buildings, so it puts a Solar under the commander (gate07 f=1, the frame up at f=226) or a lab on a
  metal spot (sim op_x f=271). A site on such ground is tried again beside each piece it overlaps: each side's own square
  first (`can_build_at`, one test), the site search from the sides only when none passes. The pieces
  stay apart: one rectangle round all of them put the sides past it, and the Solars and the lab lost the near ground
  (sim op_z: 8.9 metal/s from 1:00 to 4:00, 18.1 at 4:00 with the pieces apart). A miss is counted in `nosite=`.
- **No building walls ground in** (`walls_in`, site.rs; vs96: pockets about the base from 8:00, the commander stood at
  speed 0 from 11:08 to 15:12). A site is refused when it would leave ground any of our walkers can stand on but not
  leave, tested at every width they come in (`walker_widths`, `walls_any`: the labs' ground products and our builders;
  tested at the Fatboy's 7 squares alone, a Construction Turret shut 48 squares a 6-wide walker stood on, sim self143).
  Cliffs, water a walker can't enter, the map's edge and allies' buildings close ground as our own buildings do
  (`walls_read`; the owner's Pinewood Derby game, 2026-12-24: our buildings and a cliff shut constructors in from 11:14 to
  the end, and 22 of the 24 sites given up as out of reach were). The ground is followed until its sides meet or one of
  them runs out: first 512 elmos beyond the buildings; for the walkers that cannot be told there (two sides
  got that far without meeting) once more over the whole map, all sides outward in turn (`sides`). A
  side that got 512 elmos away read as open until 2026-12-27, and T1's start on Angel Crossing is a pocket about 1,000
  deep (v1a195: 57 units locked in from 7:00). A way out has to be a square wider than the unit (`Walker::with_room`;
  v1a198: 64 elmos left for Bulls of 64, 51 units worth 37,170 metal never left). `shut_in`, which tells a builder shut
  in already, still looks 512 elmos only.
  Only a building that touches two buildings of one joined group can close a ring (`wall_groups`/`may_wall`: bodies
  joined when, each grown by the walker, they overlap), and the test runs over that chain's window alone, so it costs
  what is near the site. One grid and one summed table serve every width; per width, the corners the new body takes are
  found, and from the ground beside them each region is searched best-first toward the window's nearest edge: open
  ground meets it in a few steps, a pocket runs out. A region shut now that the taken corners joined to open ground is a
  pocket (flooding the whole window from its edge read every square of the base per width: vs99 replayed 16:00,
  106 x 126 squares, 5 widths, `walls=18/45` of a 35 ms frame; tested equal to that flood on 400 generated bases,
  `search_matches_flood`). The answers are kept (`walls_kept`, `wall_seen`) per widths and footprint with the ground
  they read, asked again only when a ground within that reach came or went (vs99 replayed 15:00: one Turret site
  flooded 15 times a search, 20-odd searches with the base unchanged, 1,026 ms). The widths are per lab
  (`walker_widths_for`): our walkers and the ground units that lab makes (vs99 f=21607: the Advanced Bot Lab at
  (1576,3960) tested at [3,4,5,6], walling a 7-wide walker once it stood). Our bodies (`own_bodies`) are the buildings and frames standing, factories as
  they face, and every lab's reserved site. The same test runs on a plan's re-site (`walls_at`), on the lab's own site
  search, and on Construction Turrets (they go through `site` now; self128 team 1: one closed 35 squares). It replaces
  a halo of free ground about each building, which starved the opening of sites (self122: the lab at 2:07). The spacing
  (`spacing`) stays half the widest lab product. In-memory self131/132: no pocket before 12:10-13:00 (was 1:20 and
  3:00). `tools/walled.py` counts the pockets in any game.
  - Our bodies also hold the sites builders are on their way to (`claims`): two sites each clear alone closed a ring
    between them (vs98 21:00, 8 pockets from 1). Blocks whose centre lies on the new body are left out of the test (a stale
    plan for the same ground was "ground already shut" and excused it; self136: three lab sites at (1600,3664)). Only
    those: a neighbour whose body meets the new one at an edge stays in. Our bodies are the def's footprint, and the
    engine set two Solars 64 apart whose 80-elmo bodies overlap 16 at a corner. Dropped for any overlap, that Solar left
    the ring, and the commander was walled in by its own four Solars from 0:56 to 7:26 (v1a07, the pocket of 7 squares
    about (1356,2644); `site::walls_tests::v1a07_corner_neighbour_walls`).
  - A held lab site that walls ground in once a building goes up is dropped (`[ANV-LABSITE] ... dropped`), a plan whose
    next job is a lab on a walling site is dropped and planned again, and a lab facing that walls is no candidate in
    the lab search (if none is clear, the lab is searched as any building is, `site`). Counted only as one blocked lane,
    the Bot Lab went up on a site dropped three times as walling (self145 f=24424).
  - Every building of ours that goes up walling ground in among what stands is logged `[ANV-WALL]` with its builder,
    job, whether a plan held it, and what is shut in (`shut=<walker's width>:<squares>,...`), whether the quick wall test sees it
    (`quick=`) and the frame its builder got the job (`given=`). A Tidal Generator takes the nearest free stand in the
    water that shuts nothing in (`water_stand`); an extractor stands on its spot and is not tested. In-memory self146: no pocket at any minute to 15:00 in either team (self142: 7 at
    12:00).
- The labs are weighed before every other option in `jobs()`, so a lab's site is chosen first and the rest stay off it
  (sim op_site: a Solar on the lab's ground, and the order kept only the one worth more; every plan without a lab).
  A lab's site is never searched again from where its builder stands (the stand re-site and the order's `next`): that
  moved the Bot Lab onto a metal spot (sim op_x f=271 -> 781).
- **`build_site`** (site.rs:419) is cached per frame and timed in `[ANV-TIME] jobs: site=`
  ([frame-budget.md](frame-budget.md)); it spaces buildings by `spacing` (econ.rs:1104).

**A team whose labs fell** (`Brain::lab_homes`): once a finished lab of ours was lost and none is left, sites about each
ally's home are weighed beside our own home's, out to the same four build distances, and the price picks. A team with a lab,
or before its first, looks at home alone. `lab_held` counts allied fighters (told each world read, `team::fighters_are`) and
allied towers in reach. v1a121 T3 weighed labs only on the ground it had just lost, 10:50 to 24:01, all told 0.00 to stand.

### Facing (`facing_for`, site.rs:972)

The facing chosen by `lab_site` for that site (remembered in `lab_facing`); for any other building, toward the enemy
(`facing_to`, econ.rs:1083).

### Value (jobs/lab.rs:97-304)

```
cost_left = cost x (1 - share already built)
build     = build time at this builder's power plus that of every builder with no job or assisting (they help the
            nearest unfinished building, rs078), x (1 - done)
left      = H - travel - build                 (none left: no value)
owed      = metal still owed to our unfinished buildings
free      = max(income + (store - owed) / left - spend, 0)
dm        = the lab's metal draw (`lab_draw`, econ.rs:250)
disp      = 0 for a twin (a lab of the same name we have, built or under way)
            else min(max(dm - free, 0), spend, income + store / left)   (metal moved from what we spend now, rs080)
flow      = min(dm, free + disp)
e_free    = max(e_inc + e_store / left - dem_e - e_walk, 0) + disp x (dem_e / dem_m)
made      = lab_output_value(lab, flow x left, e_free x left, travel + build, left)
kept      = what the moved metal makes in our best finished lab now (rs081, rs206), 0 when nothing is moved
v         = made - kept - cost_left
```

`e_walk` (`Eco::e_walk`) is the energy our builders still walking to their sites draw once there. Left out, two
builders one frame apart began an Advanced Vehicle Plant and an Advanced Aircraft Plant on `eFree=374` and `417`, and
the energy store ran from 3,647 to 45 in 31 s (sim gateS f=17056-18031; gateT: no stall in 30 min).

- **A twin is paid from unspent metal only.** Its metal would come from a lab like it that already makes the same
  units: crediting it the spending of the moment put up a second Bot Lab (rs242 f=8955 `free=2.9 disp=4.4`) and a
  second Advanced Vehicle Plant (`free=0.0 disp=19.7`) with income stuck at 41.9 and 4-5 of 6-7 labs idle; no Hooked
  winner built two of one lab before 8:49 (1415ee6a TM_SlickLikeVik: Bot Lab, Aircraft Plant, Bot Lab).
- **Any other second lab is credited only metal we can pay** over its time: the spend of the moment is the store going
  into the first lab and gone with it (rs249 f=1080: `spend=30.0 mInc=2.0`, a Hovercraft Platform at 0:37 credited
  `disp=9.1` a second, `v=1229`; begun, 74% paid, left to decay).

`face` is the same at a metal price of 1 (jobs/lab.rs:310-351, rs085). A lab that would be held back by metal sets
`lab_rate`, the price of one metal of flow in it, which reprices extractors (`price = max(pM, lab_rate)`,
econ.rs:2346-2360; [builders.md](builders.md)). Its draw becomes `planned` and `planned_e` (jobs/lab.rs:354-371), and its
energy draw is added to the energy jobs (econ.rs:2386-2417, rs120, rs132).

Then the post-adjustments (econ.rs:2346-2614, [builders.md](builders.md)) apply: frame risk with retake (rs075, rs083,
rs088, rs117, rs133, rs144), the standing lab's risk from `lab_held` (est/hold.rs:293, every non-tower job; rs163, rs164,
rs206), the commander's risk ([commander.md](commander.md)), and one site per lab, the other shown as
`[other_site@x,z v= note]` (rs164, rs165).

**One advanced lab for the team.** An ally's orders count in our lab's worth and in its frame's rank (`asked=`): for the lab
time our metal leaves idle, and past that in place of our own output where they are worth more a metal (`team::wished`). A
team that orders from an ally's lab, also one still being built, owes the constructor's price; that debt is ranked with its
own jobs (`team::debt`, `Brain::priorities`; to a lab still being built, with all that the work ranked above it leaves,
`team::paid_sooner`) and paid each second while it is among the work that runs first
(`Brain::pay_on`). v1a112: paid only from leftovers, 414, 29 and 430 metal, and no constructor came.
What the lab begins next is the one that brings most a second in the yard, an ally's order or its own best (`Brain::yard_pace`,
`team::taken`): what is left to pay comes at the lab's own rates plus what the buyer pays. By worth per cost alone v1a129's #5903
began a Telchine it couldn't pay, and three orders waited until it fell.
While an ally has or is building such a lab, theirs standing at the tier or metal
thrown away doesn't make ours due (`tier_due`), and a lab closes no metal or energy gap (`gap_answered`): a second one is built
only where its own price pays (v1a112: three teams decided on one each at -4,075 to -16,170).

**Note:** `[face=... frame= bp= free= owed= disp= kept= dm= left= eFree= made= stakes= us= en=]` (jobs/lab.rs:372).
**Citations:** rs028, rs078, rs080, rs081, rs082, rs083, rs085, rs087, rs088, rs098, rs163, rs206, rs242, rs249, rs259.

### Construction turret (jobs/nano.rs:14-126)

A Construction Turret in reach of a finished lab is valued like the lab's own extra build power: what the lab makes
faster with it, less what the metal it draws would make in our best lab now, less its cost (rs106, rs206).

**A lab frame is built by whatever is spare.** `job_lab` weighs a new lab at the build power of every builder with no
job and every turret in reach (`spare`), so that build power is put on the frame:
- a finished turret in reach of a new lab frame (`on_created`, mod.rs) builds it, then goes back to guarding its lab
  (`repair`, then `guard` with shift): `[ANV-NANO] #t builds lab frame #u <name> d=, then lab #l`;
- a turret that finishes with an unfinished lab in reach (`on_finished`) builds that first;
- a builder whose pick finds no job that pays goes to the nearest unfinished lab of ours (`Job::Assist`, econ.rs:6676):
  `[ANV-ASSIST] u= lab frame #id t=: no job pays`.

vs103 had weighed `bp=990` for the Advanced Bot Lab while one builder built it from 12:00 (81% at 21:00, no T2 in 21 min;
the same-map winners' median for their first T2 lab: 12.3 min). In memory (vs100 tape, 30 min): the Advanced Lab at about
12 min (self161) against about 19 before; self163, team 0 had 5 Moho extractors from the Advanced Vehicle Plant.

### What a lab is worth (`lab_output_value`, econ.rs:2754-2833)

Over the lab's options. Every unit made joins the army and fights for the rest of the game, so all `n` count by force
(until 2026-12-06 only the share made before the armies meet did, the rest at metal x pM: a unit of spilled metal was
worth nothing and a Hovercraft Platform read 2557 against a Bot Lab's 2245, gate23 sim f=16200; 0 of 3 same-map
winners built one):

- **constructor:** `constructor_value x min(n, 1)` (n = how many the metal and energy pay for);
- **fighter:** `force_value(d, n, ...) + (used - n x cost) x pM - kept`, `kept = min(used, store room)`:
  the fighters it makes at our metal and energy over the time, priced by the fight they change (below), plus the metal
  left over.

A lab with both is worth its best fighter plus its constructor when that is above 0 (rs228, 1272835: the best of the two
priced a Bot Lab as only an army and left its constructors out); with one kind only, that kind.

**The split, read from the map (`split_value`, army.rs; 2026-12-09).** Since bb18 a lab with constructors and fighters
is worth the best split of its metal, played as a game against the enemy's best reply.

- **Our side.** We put `s` constructors first, then fighter `d` with the rest. Each constructor's gains are the jobs'
  schedule less its energy (`js`).
- **Their side.** They put `t` constructors first, then their reply `r` with the rest. `r` is the fighter among
  theirs that holds the most against `d` at equal metal. Their metal is their own: `min(their_m_inc, r's draw) x span`.
  Mirrored from our lab's metal, the lab's worth did not grow with what it made, and the opening went to the lab
  before any extractor (bb24, bb25).
- **The map.** Each side's strength is `sqrt(dps x hp)` (the square law), counted by the share of its life it spends
  fighting: `reach x lasts / (lasts + secs)`.
  - `secs` and `reach` come from `map_reach` (start.rs, `[ANV-MAPREACH]`): the mean walk from our start to the map's
    spots, over its slopes and ground. A spot counts only if the kind can get to it from its own start
    (`Coarse::gets_at`); each side is walked from its own start (`theirs=`). Before n43 the walk began at the nearest
    ground leading to the spot, so every kind reached everything, and v1a85 filled a shore with Decurions.
  - A fast kind on a wide map loses little to the walk. A slow kind loses more on a big map.
- **The value.** For each `(s, t)`, `held` is our share of the fight and `kept = held x (js + jt)`.
  - We take the `s` whose worst `t` (by our lead, `held x js - (1 - held) x jt`) leaves the most.
  - The lab is worth that `kept`.
- **The log.** The lab line carries the split: `split=armvp 2xarmcv +armflash | them 1 +corgator`.
- **What it picks.** On Comet Catcher it picks the Vehicle Plant at about 1:08 after 4 Solars and an extractor
  (bb26, bb27). The same-map winners put up 3 extractors and 2 energy, then the lab at 70-82 s.

At the army's fronts a lab of ours yields `income / our labs x H`, the army it makes, beside its cost (army.rs:4897;
rs240: at its cost alone the only lab read `w=516` against the middle extractor's 8000+, the army stood 600 out while one
Incisor killed it at 3:30-3:40) ([army.md](army.md)).
- **A place in a killer's reach is no place** (`killed_site`): ground where a frame of ours died to something still there. An
  aircraft holds no ground (`gun_holds`): one bomber barred a whole base, the anti-air tower too (v1a189).
  The remembered place is passed over while it is held (`kept_serves`), the search leaves held ground out before it widens
  and goes on from outside the reach (`killed_grounds`), and a "no place" is asked again on that ground once the killer is
  gone. Answered with it all the same, v1a118's T3 had no lab from 9:09 to the end with a full metal store.

## What each lab makes (`factories`, econ.rs:7687-7941)

**When:** each slow update, for each finished lab with an empty queue and no build order still on its way
(`Game::build_on_way`: until it shows in the queue, or past twice the slowest arrival measured). Waited one slow update
only, an order slower than that read as none and queued a second unit (sim gateR, measured delay 30 frames: 4 of 13
Vehicle Plant orders before 5:20 sent twice; the plant tied 56 s to two Construction Vehicles while both stores filled).
**Chooses:** one of: a scout, constructors, a batch of one fighter kind, or nothing.

Common inputs: `rate` = the lab's highest fighter metal per build second; `metal(t) = min(bp x t x rate, store + income x t)`;
`m_first = metal(meet)`, `m_last = metal(max(H, meet))`; `meet` = seconds until the armies meet (`meet_secs`,
army.rs:842; [army.md](army.md)).

### Scout (#133, rs100, rs101)

Only while no scout is out (`army.scout` is None).

- `look` = `look_value()` (army.rs:810): what a look at their base is worth ([scouting.md](scouting.md)).
- Candidate: the option (mobile, not a builder, with sight) with the least `value x (build time + distance to enemy_home / speed)`.
- Picked when `look > its cost` and its value is under what sending an army member would cost (`member_look_cost`,
  army.rs:828). Pick value `(look - cost) / cost`.

### Constructor (rs048, rs049, rs050)

Unarmed builder options: `constructor_value` at a metal price of 1, over its cost.

### Constructor value (`constructor_value`, econ.rs:7522; `constructor_value_now`, econ.rs:7726)

A spot a raider reaches before its extractor stands is worth what its frame keeps (`frame_deal`), the same reading the
builder that would go there makes (v1a88 27814: 73 spots counted as jobs here, all refused by the builders).

Cached per frame by a hash of the economy (rs108). What one more constructor adds over H:

- **Metal worth** `worth(m, from, span)`: metal before the armies meet is put in the lab's best fighter (by
  (fighter value - cost) / cost) and priced by `force_value`; the rest is metal at `pM`; never under `m x pM`
  (rs046, rs054).
- **The jobs as a schedule** (2026-12-04, sim cvseq): each job (an energy job, each open spot) carries its value, the
  value it loses each second it waits (`rate`) and how long it holds its builder (`dur`). Our mobile builders outside the
  army come free at their own times (`frees`: a builder's remaining build, a lab's builder under way at its build
  time). The jobs, best first, go each to the builder free first, worth `v - rate x wait` while that is above 0 and the
  wait is inside H; a shared job (an energy job) to any builder, an extractor only to its own taker. The new
  constructor's worth is the schedule with it less the schedule without it. Valued by its first job only, the lab
  made one Construction Bot at 0:42 and Peewees after (`armck=8.2` against `armpw=31`; sim dying1, metal 9/s at 3-6
  min). The inputs go on the lab line after the constructor (`[best= jobs= frees= spare= power= unspent= want= room=
  life= cost= spot=x,z:v= tt= kept=/ held= m= worth= lost=]`).
  `life=` is how long our builders lived on jobs no farther out than the lab; each spot is weighed with its own, by how far
  out it lies (`builder_life`, team.rs), which the note does not show.
- **The map's reclaim** (2026-12-09, `reclaim_fills`, econ.rs:7594; owner: "flat map with a lot of metal spots =
  vehicles / varied terrain with a lot of reclaim = bots ... you need to read the map"): a constructor that can reclaim
  gets the map's rocks and trees as jobs beside the spots. The features are read once, from the first wreck list that
  covers the whole map, before the first lab is chosen (`read_wrecks`; `map_feats`, `[ANV-MAPFEATS] features= metal= energy=`), with the wrecks we know. They fall
  into cells the constructor reclaims from one stand (side build distance x sqrt 2), one walk each over the ground for
  its kind (`walk_len_read`; a cell it can't reach is out) at its speed, and from one stand on to the next (`rounds`, 2026-12-29:
  walked from the lab to each, a rez bot was worth 1,080 on Angel Crossing's 1,227 trees, and 2,578 on its round), the work at its reclaim speed; cells fill its
  horizon best value a second first, and each fill is a job (`reclaim=value/fills` on the lab line). So a fast, weak
  reclaimer (Construction Vehicle 90, 54/s; Minelayer 40) and a slow, strong one (Construction Bot 80; Rez Bot 200)
  are set against the same field by their own facts. Canis River (v1a29 replayed, 1,764 trees, 114,200 energy, 0
  metal): `armch reclaim=1969/47` (one tree a walk: 189 fills); Bot Lab v=6680 against Vehicle Plant v=1121-1166.
  Comet Catcher Remake 1.8 has no features (`n0`), so its labs are weighed on the spots alone, as before.
- **Spare builders:** builders that come free within the constructor's build time, plus constructors being made; the
  new one gets the (spare + 1)-th best job (rs037, rs047).
- **Life:** `(ages of the living + lifetimes of the dead) / deaths`; `lives(t) = exp(-t / life)` (rs047).
- **Prices:** `pe = max(dem_m / dem_e, e_floor)` while energy is short, else `e_floor` (rs034).
- **Energy jobs:** `lives x (useful x pe + (rate - useful) x e_floor) x left - cost - the constructor's value lost` (rs033).
- **Extractor jobs** (open spots from `cv_open_spots`, econ.rs:7125): spots in bound order with an early stop; upgrades
  over weaker extractors, an ally's too (`Extractors::to_upgrade`, the same rule as a builder's job; v1a134). The same raid terms as a builder's extractor (raid_first, spot_held, retake, kept, rebuild),
  the metal capped by `want x left + room`, the risk `constructor value x (1 - held) x raid_comes` (rs057, rs107, rs159).
  A spot is one job, of the kind worth most there (a Metal Extractor or a Twilight): a job of each kind, the schedule
  gave the new constructor the same spot twice (v1a02, 2026-12-08); a kind whose value at the straight line can't beat
  the spot's best is passed over without its walk. Both prices (face and the plan's) are worked out in the same pass.
- **Build power:** `over = max(m_inc - dem_m, m_inc + store / work - use)`, `unspent = over - spare x spend`,
  `power = lives(build) x min(unspent, spend) x (H - build)` (rs067, rs072).
- **Result:** the schedule's gain (0 if none, rs168) + power - the constructor's cost.
  Their energy is worth no more than our cheapest way of making it (`Eco::e_worth`): valued at the uncapped price of energy,
  a lab that lived off trees raised that price with its own worth, 0.017 to 289 in a minute (v1a163 T1).

### Fighter batch (rs081, rs082, rs087, rs092, rs093, rs202)

For each armed option: energy free over time `e_free(t)`, less the energy this lab's and the other labs' last orders
draw (from `fac_order`, rs202) and the builders walking to their sites (`e_walk`), limits how many can be made (`by_e`); `batch = min(metal / cost, by_e)`, at least 1. `n`
is doubled from the first batch to the last; for each `n` the return is
`(force_value(d, n, n x cost) - n x cost) / (n x cost)`, the best kept.

`force_value` (army.rs:1013) reads the frame's `force_ctx` (army.rs:1095, built once a frame, rs264):
`stakes x (share(ours + these, met) - share(ours, met)) + raid_value`, with the enemy answering by putting the same
metal into its best tier-1 fighter against us. `raid_value` (army.rs:1148, `raid_value_in` 984, `raid_ctx` 1001): the
stake of our buildings on the raid's side (value + make x H) x the change in our share against the raiders there, at the
raid's forecast home (rs048, rs050, rs052, rs053, rs078, rs184, rs186). Where our Commander is not, every fighter counts, slow
ones too (since 2026-12-30: counting only what outran the raid, v1a244's Bot Lab read its fighters at 0; gate `held0`). Their army is `enemy_ctx` (army.rs:619).

### Choice

All candidates are sorted by value; the first is produced if its value is > 0 (rs051); else the lab stays idle. The
order is recorded in `fac_order` (frame, def, value + 1). It is cleared on the lab's idle only when the lab's queue is
really empty when the event is handled: the update of the same frame may already have given it the next unit (self05
f=5550: the lab left the economy state 5700-6750 while the engine pulled 85 e/s more than the model).

**The forecast weighed by what the kind has done** (`did_rel`, army.rs; `Brain::did`, fed by `on_enemy_damaged` and
`on_destroyed`, events only). For each pairing (our kind, their kind) the Brain keeps the metal our kind destroyed of
theirs (damage landed x the victim's metal per hp) and the metal of ours that kind killed. A fighter's return in the lab
is `(did x force_value - paid) / cost`, `paid` being the batch's cost less the metal the store throws away while the lab
makes it: the store now plus the engine's measured income less draw (`Game::usage`) over the batch's build time, above the
store's size (sim gateR 14:00-16:30: priced at face, both plants idle beside a full store threw 4,060 metal; gateS 216).
`did` is, over their kinds weighed by the metal they field of each now
(`enemy_mix`, `m`): `sum m (destroyed + c) / sum m (lost + c)`, `c` being one unit of the kind (a pairing that never met
reads 1: the forecast stands). The ratio of the sums, not the mean of each pairing's ratio: averaged, the kinds that
can't shoot back outvoted the one that kills it (sim rc2a: 84 of 138 Banshees dead to Slashers, ~4k destroyed for 24k
lost, `armkam ... did=1.44`). Those of the kind lost to a killer never seen (every one lost, `World::lost_kinds`, less those a
known kind killed) are booked to their kinds that out-range it, by the metal they field of each, or to the whole mix
when none does: a shell from past our sight was never booked, so the kinds that killed most left no record (v1a45:
`armzeus ... did=1.03` to `1.09` with 20 of 20 Welders dead). The exchange itself, not the exchange over our whole army's (as it was until v1a37): over the army's,
a kind read above 1 whenever the rest lost worse, and no record could say a whole tier loses (v1a37 27:45: `armjanus
... did=1.19` with 50 of 51 Januses dead, the army at 10,272 destroyed for 57,220 lost, the unmet Bulldog at 1.00 beneath
it). By pairing, not in all: the Pawn's kills of Grunts say nothing
of it against a Sumo. v1a34: the lab made 39 Pawns at 25:00-30:00 into Sumos, Arbiters and Sheldons, which killed 57 of
the 86 Pawns lost and lost none to them; replayed, the Pawn's `did` falls to 0.60-0.77 from 23:00 and the Mace and
Rocketeer pass it.

**Log:** `[ANV-FAC] f= execute <name> kind v= face= pM= useM= over= room= raid= meet= lives= dead= held= en= <prior_note> |`
(econ.rs:8013), then the top 4 and every constructor and scout candidate `name=v(n= r= did= dps= hp= c= fight= raid=)`, and
`scout=` (rs160, rs258). An idle lab logs `[ANV-FAC] f= idle <lab> #id pM= m=+/s e=+/s build_e= | picks scout=`
(econ.rs:7986) once when it stops and again when its best pick changes (`fac_idle`, rs259).

**A yard under fire** (od86): once a frame of a lab's dies unfinished in its footprint (`yard_shot`, `on_destroyed`;
let go when the lab finishes a unit or dies), the lab refuses each kind whose frame the dps of their guns in reach of
the yard outgrows (health times build power over build time), before the energy check, so the idle fallback never takes
it either. The `scout=` note lists each one as `name:shotFIRE>GROW`. Before it, Canis River lost 2,397 metal a game of
mobile units where they were begun (sim canis_od84_10: the Experimental Gantry restarted 48 Razorbacks under
Karganeths); with it 1,634, and 270 against 1,196 on Comet Catcher (20 seeds each).

**Eaten when idle** (`[ANV-EAT]`): an idle lab, or a turret with no order left (its last order given more than
`order_delay` ago), is reclaimed into its metal when the store has room for it, our mobile builders can put it back up
within the horizon, and metal binds (`pM > 1`): at pM 1 its metal buys no more than it is, and the trade only gives
the building away (sim self120: Bot Labs eaten at `pM=1.00` from 12:09 and each rebuilt; 54 of 80 turrets eaten;
self121 with the gate: 11 turrets, none eaten, won at 13:21). A turret that eats goes back to the lab it guarded.
A lab is not eaten while what it makes, fed from the economy left after today's demand over the horizon (`fed_output`
less what it buys), is worth more than the lab: the same test that planned it (`lab.rs`, "pays fed in full"). Before
this, the Advanced Bot Lab was eaten the moment it stood with no unit worth its cost *now* (sim self152 f=37425 and
f=45900, `[ANV-EAT] armalab`, `armack` at -0.266), so no advanced constructor and no Moho came all game; self153-155
with the test: the lab stays, three Advanced Constructors, a Fusion and two Mohos by 30:00.

```mermaid
flowchart TD
    Eco["income, store, owed, spend"] --> Free["free metal and disp"]
    Twin["twin: a lab of that name we have"] --> Free
    Site["lab_site: door lane and path to enemy_home"] --> Job["lab job in jobs"]
    Free --> Made["made: lab_output_value over left"]
    Made --> Job
    Kept["kept: moved metal in our best lab"] --> Job
    Job --> Adj["adjustments: frame risk, lab_held, com_risk, one site"]
    Adj --> Pick["builder pick"]
    Pick --> Note["note face frame free disp made"]
    Pick --> Lab["finished lab"]
    Lab --> Fac["factories each slow update"]
    Look["look_value and member_look_cost"] --> Fac
    Cv["constructor_value"] --> Fac
    Force["force_value and raid_value"] --> Fac
    Force --> Made
    Fac --> Produce["produce the best above 0"]
    Produce --> LogFac["log ANV-FAC execute or idle"]
    Produce --> Order["fac_order feeds the next energy check"]
    Order --> Fac
    click Site "#init"
    click Adj "#builders"
    click Pick "#builders"
    click Look "#scouting"
    click Force "#army"
```

## An advanced lab counts what allies would order

Each team tells its allies what advanced constructors would be worth to it (`Brain::tell_wish`, `[ANV-TEAM] wish`). A team
weighing a lab of a higher tier than any it has adds the best of those orders, worth per metal first, as far as the lab has
build time left over its own flow (`Brain::asked_of`, `asked=` in the lab's note), later the longer the lab takes to stand. It
adds nothing where an ally has or builds such a lab: orders go to that one (`buy`, `pay`). The wish is told until such a
lab stands (`team::still_wished`): ended when the lab was only ordered, it took itself out of the price the holder weighs again
on the way, and v1a115's lab was dropped at 7:44. A lab short of energy is weighed
with the energy buildings it needs and not struck out beforehand (`tier_options`).
Nor does it add to a lab of ours where another kind of that tier we are building is done sooner (`serves`, jobs/lab.rs):
that one serves the orders (v1a153: a second advanced lab begun for orders its own frame was due to serve 461 s sooner).

A lab is **coming** while it is a builder's job, on the way to it or at its frame (`labs_ordered`). Until 2026-12-26 it was
read from the claims, which end as the frame is placed: v1a117's T1 told of its lab for nine seconds, then never again, and
two allies ordered their own. A frame that is nobody's job is not told. The seconds told are at full pace, too few for a
frame short of metal or energy.

An ally's coming lab stays on our list while its time told runs, and after that for as long as we see its frame rise, with the wait
at the pace the frame has kept (`team::coming_in`). Until v1a136 the forecast alone decided: v1a135's shared lab was struck
off with most of it up, and two more were begun.

## A lab's rank for metal, and what a fighter's fire is worth

- **Rank** (`lab_cost`, `lab_face`, jobs/lab.rs): the job's `face` is its value with metal at 1. Output, output kept from
  other labs, the best alternative, sight and cost are all put at that price. `issue_job_as` turns it into value per metal, which
  `priorities` and `work_target` (command.rs) rank by.
- **Useful fire** (`useful_share`, army.rs, read by `force_value_t`): a kind that can't hurt all of theirs deals no more than the
  health of what it can hurt, those we already have included. A Noctua keeps its worth against aircraft and has none against
  ground units alone. A kind that hits everything is unchanged.

**A unit's energy and its pace** (`Brain::e_unit`, `paid_secs`). A lab's unit is begun only where the forecast's energy pays it. It is asked
first with every helper on it; short, the running work worth less gives up its energy (`gives_way`); still short, it is asked at a slower pace,
down to the power the high/low switch can't hold back (`slowest`): the lab's Construction Turrets, which are never switched. Below the lab's
own power the lab itself goes on low until its next unit (`Brain::paced`, `[ANV-PACED]`): the game then gives it only what the other work
leaves, and the forecast (`sim_state`) draws it at that pace. Never slower than the horizon. Until later that day the lab's own power was the floor, and an
advanced lab (600) without helpers had no slower pace: v1a117's built nothing from 13:53 to 23:51.
The building of a team's only lab is asked the same way (`Brain::e_frame`, `frame_pace`): while the team has no lab, not even a frame, its
builder may go slower and on low; a second lab waits as any building does. v1a119's T3 had no lab for 25 minutes, 78 of 97 looks held by energy alone.
Refused even then, the unit waits (`[ANV-EWAIT]`). Until 2026-12-26 only full help was asked, and sim lab5's shared advanced
lab stood idle for ten minutes.

A held plan with an advanced lab is weighed again once an ally tells of its own (`ally_lab_new`): v1a122's T0 and T1 each
built one "as planned" after T3 had told of its lab. A team without a finished lab is left out (`ally_outdoes`).
