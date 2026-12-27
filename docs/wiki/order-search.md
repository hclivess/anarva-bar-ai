# The builder's job order

[Back to the tree](index.md)

A builder with more than one positive job does not simply take the best value per second. It orders its jobs by the value
they hold back, then plays the candidate orders forward in the [economy simulator](economy-sim.md), and takes the first
job of the best plan. In `weigh_builder` (econ.rs:4971-5641), called for one builder a frame by `pick_next`
([builders.md](builders.md), [frame-budget.md](frame-budget.md)).

Why: the winner on Hooked built the middle extractor at 0:14, two Tidal Generators, then the lab at 0:54; a per-job ranking
put the corner extractor first and the lab at 1:08-1:20 (rs133, rs137-rs142; replay 1415ee6a team 0).

```mermaid
flowchart TD
    jobs["Positive jobs from the job list"] --> live["One job per site"]
    live --> walks["Walk to each job and between jobs"]
    walks --> order["Order: least value held back, local moves"]
    order --> firsts["The best job of each building first, lab where the order has it"]
    firsts --> labat["Lab at every step after the best first"]
    labat --> copies["Energy copies while they gain"]
    copies --> sim["Economy simulator with crew"]
    sim --> seen["plan_seen: a plan played once"]
    seen --> budget["Cache miss share left"]
    budget -->|"cut short"| resume["Resume next frame"]
    budget -->|"done"| best["Best plan by got"]
    best --> planned["Plan next kept for the builder"]
    planned --> lead["First job ordered"]
    lead --> watch["Order watch"]
    watch --> planned
    click sim "#economy-sim"
    click budget "#frame-budget"
    click resume "#frame-budget"
    click jobs "#builders"
    click watch "#orders"
```

## Step 1: the jobs in the search (econ.rs:5055-5771)

- Only jobs with value > 0, from the list sorted by value per second.
- One site holds one building: of jobs placed on overlapping footprints, only the most valuable stays (rs148: three labs
  and two energy buildings on one site in one order). Most valuable by value, not by value per second: until 2026-12-07
  the first of them in value per second kept the site, so the Bot Lab (v=18686, built sooner) held the opening's lab site
  from the Vehicle Plant (v=19069) in vs108 at f=1. The labs left out are logged on the order line (`| shadowed: <lab>
  v= t= under <kept> v= <note>`).
- `own[k]`: the builder's walk to job k (`travel_secs`). `walk[k][m]`: from job k to job m; a non-extractor job m is placed
  again where the builder then stands when that is closer and the ground takes it (`next()`, the engine's site search);
  an extractor's worth is its spot, so it is never moved (rs137, rs138). That placement is asked only for the pairs the
  order puts one after the other (`place!`), as the walks are: placed within the builder's reach of where it stands, the
  walk there starts at none. Asked for every pair first, it was 105 engine searches in one frame (gate06 replayed,
  23:00: 148 -> 110 ms, the 716 picks to 25:00 unchanged).
- `build[k] = max(busy[k] - own[k], 0)`.

## Step 2: the order (econ.rs:5093-5159)

`held_back(order)` = the sum over steps of (walk + build of that step) x the value of every job not yet done, that step's
included. Every live job is ordered; there is no cut by time (owner, 2026-12-02: "i think the catch up actually ruins
your entire decision tree"). The exact subset search (2^n x n^2) froze the game at 1 fps and panicked once n passed the
bit set's width (owner's game, Comet Catcher Remake, 5:43), so the order is now polynomial:

- Start from the list's order, value per second (the exchange rule: without walks, the job with more value per second
  goes first).
- Move each job to the place in the order that holds back least, while any move gains. Each move lowers the value held
  back, so it ends.

Pairwise advantages summed are not that order (rs141).

**Log:** `[ANV-ORDER] f= u= n= best= ratio_first= order a@x,z(v= b= w=) > b@... > ... [| shadowed: ...]` (econ.rs): the cost of the
best order and of the order by value per second alone (rs142), and the labs whose site another job holds. Until our first lab is begun, the time the best order has the lab
done is kept as `plan_lab` (econ.rs:5331-6253), which the opponent model reads.

A pick cut by the frame budget goes on where it stopped (`Brain::pick_order`, `econ::PickOrder`): the walk rows found, the order reached and, once the search ended, its answer, keyed by the builder and its jobs. Before, each attempt searched the order afresh (self11: the commander's first pick ran it 95 times; order time a minute 59/0/0/36/230/1/15/83 ms, self13 36/0/0/0/1/45/6/2; perf_check rs275 to 25:00: heaviest minute 16.3 -> 6.2 s, replay 167 -> 106 s, PASS at 28 ms).

## Step 3: plan simulation (when n > 1; econ.rs:5287-5741)

Each job's time depends on the others (a Tidal first feeds the lab after it; a lab first drains the energy every later job
waits on; rs145). So candidate plans are played forward from `sim_state` (every job under way included) over H:

- **Plans:** `plan(f0, lab_at, near)`: job `f0` first, the lab `lab_at` steps after it, the rest in the order's sequence,
  and with `near` the first energy job right after `f0`. Each first is played both ways and keeps the better one for the lab's
  steps and the copies. Without it, an extractor first carried its Solar behind every near extractor and lost by 26%
  (gate19 f=1: `mex:got=420633[lab1` against `energy:got=530284`). The same run plays extractor, extractor, Solar x4, lab
  at 561235, the 3 same-map winners' opening (57d1df6a, 18a2046b, ea25036b: plant at 69-81 s).
  Searched in turn (rs264: every first x every lab step was 530 ms a pick at 1:00 and the opening froze): each job first
  with the lab where the plan has it, then the lab at every step after the best first; again while the best plan still
  gains (rs146, rs150). Only the best job of each building is tried first (its first in the order): two jobs of one
  building differ by place, value and walk, which the order search has weighed, and what a run adds (the draw, the make,
  the lab it feeds) is the building's (gate11 1:00: 484 runs and a 157 ms frame, 19 of 38 jobs extractors -> 94 runs,
  26 ms; the opening in memory unchanged, 2:00-5:00 metal income 8.9/13.5/18.1/18.1). Each building's best job by value
  per second of the builder's own time (the order before the walks between jobs were taken in) is run first too, where
  it is another job: the order search is a one-move climb, and which of two orders it ends on turned on walks under a
  second apart (v1a42's start in memory, 2026-12-10, a trial reading each walk off the field to the spot's middle: the
  extractor at 800,2432 first, a 10 s walk, `got=392234`; the one at 1024,2416, 3 s off, `got=427706` and the lab 12 s
  sooner). No run more when the two are the same job.
- **Energy copies:** on each first job's plan, climbed only while its economy run lacked what energy buys (energy, or metal with converters standing: `starved`; with neither a copy only delays the jobs after it). Bounded by the same plan with energy free (every job done no later, the converters full: no copies beat it; 4,124 of 4,125 climbs on gate06): when that run doesn't beat the best plan so far, the first isn't climbed. The firsts are climbed best first, each starting from the copies the best plan so far took when they beat none (gate06 24:00: 489 runs a search came down to 131-175). A round whose best copy gains grows that same run a copy at a time while each copy gains, before every place is tried again: the climb added one Solar a round and tried every energy run each time, the same run winning round after round (vs104 replayed f=23821: 666 runs in one search, 4 firsts, 16 jobs, frames of 40-60 ms of `plans`; after: 166 at most to 21:00, the same jobs chosen in 1,268 of 1,269 `[ANV-PLAN]` lines). A copy of an energy job is inserted after it while the plan gains, the best
  copy kept, tried once per run of the same job (rs151: the winner's second Tidal at 1:12, five by 5:00; rs264, rs266).
  A copy is also tried where the run first fell short of energy (`sim::Out::short_at`): before the first job done after
  that second, the first the shortage slowed. Inserted only after the job, an extractor-first order that held its one
  Solar 25th had every copy at 26, where none bought anything (gate13 f=1: extractor first and lab first `e+0`, the Solar
  first won with five, the lab at 2:21 and no extractor until 8:22; with the copy at the shortage the extractor first
  won with fourteen, `got=252140` against 169785).
- **What no builder reaches is not played twice** (`plan_reach`, `Out::taken`): a run takes its jobs strictly in order and
  stops at the horizon, so an order that begins with the jobs an earlier run reached, with more waiting in both, is that
  same run, and its result is taken. The last moves stop at the same job. v1a42 f=16936: the lab stood 47th of 48 jobs and
  12 were done by the horizon, 1,614 plans asked in a 64 ms frame; now 569, and the slowest frame of the tape is 29 ms,
  every order the same on both gate tapes.
- **The lab's step again:** after the copies, the lab is moved one step at a time through the best order, while each step
  gains. Its step was searched against one Solar, where the lab second wins, and the copies went after it. gate19 f=1:
  extractor, lab, Solar x3 `got=532935` became extractor, Solar x3, lab `547803`.
- **Builders:** `sim::Crew` (`run_crew`, econ.rs:5527). The builder weighed takes the plan's jobs; the plan's lab makes
  constructors for the jobs still waiting: the lab option that can build an extractor with the most build power per value
  (rs172); `power` = its build power over the builder's, `slow` = the builder's speed over the constructor's. A frame of
  ours already standing is resumed, only what is left of it (rs149).
- **Their raid** (`raid_at`, the same for every plan weighed): `army_from` once a raid of theirs is forecast, else the
  soonest the clock allows their first fighter (`their_first_physical`: their quickest lab and fighter, the energy of both
  beyond the start paid from the commander's make) and its walk to our home. The crew's lab turns to the army then. It
  was read as one build after each plan's own lab (`army_after`), so a plan that put our lab off put their raid off with
  it (vs109 f=1, constructors paced honestly: the lab 25th, at 8:00; in truth Grunts at our extractors from 2:39).
  The floor is what no player opens with (BARb's lab 0 at 1:00 in vs105-vs110): a plan made before their clock exists
  (`Plan::blind`, the first) is weighed once more when its own lab has set it (`their_first`: they face the same choice),
  `[ANV-PLAN] stale: their clock set by its own lab`. Their first raid walks at the pace of the fighter the clock times
  (`their_first_speed`), their fastest only once an armed unit of theirs is seen. On Comet Catcher (vs110's tape, sim
  op114) the clock's own lab at 0:41 puts their raid at 1:31 and the replan keeps the lab third: a fixed point of the
  model while their lab's pace was each plan's own: a plan with more extractors grew their army with ours, the economy
  fell out of the share and only the head start counted. Their pace is now our last plan's (`plan_pace`, the plan their
  clock was set by, fixed for every plan weighed as `raid_at` is), while no armed unit of theirs is seen; from vs110's
  tape (sim op117): extractors at 0:06 and 0:18, Solars to 1:12, the lab at 1:32 (the winners' plants 1:09-1:21).
- **Measure** (`got`): each job its value x the share of H it stands, held: before `raid_at` whole, after it at our
  share there (`army::share`, the square law) of the fighters our plan's lab has made by then (at the pace the plan pays
  it, `made` over the time from its turn to the army) against their first fighter and their lab after it at the same pace
  (theirs taken as ours, the horizon's premise). A tower stands whole from `from` (when a raid can be there). Counted
  whole whatever came, an extractor was worth the same with no army to meet the raid, and the plans that put the lab off
  read best (vs109: 7 extractors and 5 Solars lost 2:39-8:43). With their lab at its full draw instead, no extractor
  outlived the raid and the lab first won with six Solars. vs109 f=1 now: extractor, Solar x3, the plant done at 55 s
  (`got=229970` against the plant first `217092`); in memory (sim op109) the extractor at 0:06, Solars at 0:15/0:24/0:33,
  a second extractor at 0:46, the lab at 1:17; the 3 same-map winners' plants at 1:09-1:21. A lab, `stood x use_m` (the metal it spends producing,
  rs167); a second copy of a job, 0; plus what our standing labs make in the same plan (`mine`: a new lab's metal comes
  out of theirs when metal is short, rs207).
- **Expansion** (`x=`, econ.rs:5597-5673): the lab's constructors, one after another from when it is done, take the open
  extractor spots nearest the lab; each adds metal x pM x `spot_hold` for the time it gets there before the plan's own
  extractor does (rs172, rs174), one every constructor build time or as fast as the plan pays (`made` over the time
  after the lab, the constructor's metal at that pace: at build power alone, a plant on an empty energy store read a
  constructor every 18 s from 0:22, `x=33014`, and the plant first won; vs109's first came at 1:36), less what it costs: the constructor and its extractor (`value`), and the fighters the
  lab doesn't make while it builds the constructor (the lab's metal draw x its build time x `use_m`, over what is left of
  H). A spot counts only from when the constructors we have, and those our standing labs make one after another, would
  take it (`crew_done`, nearest home first, each from when it is free plus its walk and build): what a new lab's
  constructors add is how much sooner they are (sim cvseq f=3301: the Hovercraft Platform `x=187589` of `got=286574`,
  the second lab at 1:50 with 3 extractors at 2-4 min; with the crew, `x=7371` and one lab to 5:00). A constructor is counted only when that is above 0 (sim op_site4: free, the plan bought one per open spot,
  `b10 x=69667`, while the lab weighed the same constructor at 0.245 against a Pawn's 44.2). The open spots are found once per pick, not once per plan (rs266).
- **The site's lab kind:** labs searched on one site are one job in the order (one site holds one building), the one worth
  most kept; the plan then plays its best order again with each other lab of that site in the lab's place (`lab_as`),
  each climbing its own step through the order (`labsteps`), and keeps the better, logged as `e+K <lab>` in the plan's
  terms (`(lab kind)` when it won at the kept lab's step, followed by that plan's own `made=`, `x=` and `spill=`). Played only at the step the kept lab had climbed to, another
  kind lost where its own step was elsewhere (vs110 f=1: the Bot Lab 5th after one extractor). The lab's value has no clock (what its
  units and constructors make over the horizon); the plan has the commander's time it takes and the raid it meets.
  Kept by value alone, the Hovercraft Platform took the Comet Catcher site (sim op110 f=1006: `armvp v=7401 t=25 under
  armhp v=9460`, its constructor's build power 110 against 90, its Skater 77 against the Rover's 297); played in the plan,
  the Vehicle Plant won and stood at 1:07 (sim op111; the 3 same-map winners' plants at 1:09-1:21).
- The plan with the most `got` wins; its first job leads.

**Cut short:** each plan played is a look of kind `PLAN` (`may_take(PLAN, n)`, one look a job of the order, econ.rs:5864). A plan already played for this
builder is taken from `plan_seen` (keyed by the jobs' kinds and sites, econ.rs:5789-5814). When the pick's share is
spent, the search stops (econ.rs:6042) and the builder resumes on the next frame with what it played kept
([frame-budget.md](frame-budget.md)).

**Log:** `[ANV-ORDER] f= u= labsteps after what@x,z: step:got/made=M ...` the lab at each step after the best other first,
as scored (the curve its place is chosen on). `[ANV-ORDER] f= u= sim h= army_from=F/A raid_at=R what@x,z:got=N[e+K labL bB made=M x=X done,...] ... -> first | from <state line>`
(econ.rs:6095): the best plan for each first job, `e+K` its energy copies, `labL` the lab's step, `bB` the builders,
`done` each job's finish in seconds.

## Step 4: a plan is carried out (econ.rs:6256-6305)

The economy run's best order is the plan, in full with its energy copies; only the lead leaves it when the rest is
kept (gate12 f=1: every index equal to the lead's was dropped, the 5 Solars weighed became 1) (self08 f=815: Solar first with five copies
scored three times the best extractor first, but the plan kept was the value-over-wait order, 18 extractors, and the
energy store sat empty 1:00-5:00). The plan keeps the stores that run foresaw each second (`Plan::path`), and
`follow_plan` lets it go on the economy only where the class is found nowhere on the forecast within the seconds the
stores stand off it (their difference over the net flow, income less the engine's usage, the forecast held within
storage; gate14 replayed: economy re-plans 18 -> 7; self10 threw eight plans away on "metal 0 where it foresaw
31-118", an empty store spending all it earns either way; the seconds rounded up to whole forecast steps, and a store
moving toward the forecast's and there within one step read as on it: self29 f=541 threw away the winners' opener,
the lab at 53 s, on `e=1060 where it foresaw e=1100` 0.7 s behind, and built it at 3:29), or past the forecast's end; on a lab done only when the lab
was neither under way when the plan was made nor started by its own job (`Plan::labs_due`). Without an economy run this pick, the job the last plan put next (`plan_next`) goes next while the
fresh search still has it in its best order: weighed
again each pick, one more cheap job went before the lab, and the lab that led every order from 0:17 came at 4:27 (rs176);
a plan the search dropped is a plan that changed (rs207). **Log:** `[ANV-ORDER] f= u= what@x,z next as planned`
(econ.rs:6374). The next job of this order is kept as the new `plan_next`; a late order taken back keeps it too
([orders.md](orders.md)). When the lead is not the list's first: `[ANV-ORDER] f= u= what@x,z first: the others wait
least after it` (econ.rs:6447).

After the search, a wreck can still go first, and the [pick](builders.md) is logged and ordered.

**Citations:** rs133, rs137, rs138, rs139, rs140, rs141, rs142, rs145, rs146, rs148, rs149, rs150, rs151, rs167, rs172,
rs174, rs176, rs207, rs264, rs266; replay 1415ee6a team 0 (Hooked; TM_SlickLikeVik).
