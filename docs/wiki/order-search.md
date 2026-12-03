# The builder's job order

[Back to the tree](index.md)

A builder with more than one positive job does not simply take the best value per second. It orders its jobs by the value
they hold back, then plays the candidate orders forward in the [economy simulator](economy-sim.md), and takes the first
job of the best plan. In `weigh_builder` (econ.rs:3637-4307), called for one builder a frame by `pick_next`
([builders.md](builders.md), [frame-budget.md](frame-budget.md)).

Why: the winner on Hooked built the middle extractor at 0:14, two Tidal Generators, then the lab at 0:54; a per-job ranking
put the corner extractor first and the lab at 1:08-1:20 (rs133, rs137-rs142; replay 1415ee6a team 0).

```mermaid
flowchart TD
    jobs["Positive jobs from the job list"] --> live["One job per site"]
    live --> walks["Walk to each job and between jobs"]
    walks --> order["Order: least value held back, local moves"]
    order --> firsts["Each job first, lab where the order has it"]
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

## Step 1: the jobs in the search (econ.rs:3658-3709)

- Only jobs with value > 0, from the list sorted by value per second.
- One site holds one building: of jobs placed on overlapping footprints, only the most valuable stays (rs148: three labs
  and two energy buildings on one site in one order).
- `own[k]`: the builder's walk to job k (`travel_secs`). `walk[k][m]`: from job k to job m; a non-extractor job m is placed
  again where the builder then stands when that is closer and the ground takes it (`next()`, the engine's site search);
  an extractor's worth is its spot, so it is never moved (rs137, rs138).
- `build[k] = max(busy[k] - own[k], 0)`.

## Step 2: the order (econ.rs:3693-3759)

`held_back(order)` = the sum over steps of (walk + build of that step) x the value of every job not yet done, that step's
included. Every live job is ordered; there is no cut by time (owner, 2026-12-02: "i think the catch up actually ruins
your entire decision tree"). The exact subset search (2^n x n^2) froze the game at 1 fps and panicked once n passed the
bit set's width (owner's game, Comet Catcher Remake, 5:43), so the order is now polynomial:

- Start from the list's order, value per second (the exchange rule: without walks, the job with more value per second
  goes first).
- Move each job to the place in the order that holds back least, while any move gains. Each move lowers the value held
  back, so it ends.

Pairwise advantages summed are not that order (rs141).

**Log:** `[ANV-ORDER] f= u= n= best= ratio_first= order a@x,z(v= b= w=) > b@... > ...` (econ.rs:4335): the cost of the
best order and of the order by value per second alone (rs142). While we have no lab, the time the best order has the lab
done is kept as `plan_lab` (econ.rs:4337-4353), which the opponent model reads.

## Step 3: plan simulation (when n > 1; econ.rs:3855-4309)

Each job's time depends on the others (a Tidal first feeds the lab after it; a lab first drains the energy every later job
waits on; rs145). So candidate plans are played forward from `sim_state` (every job under way included) over H:

- **Plans:** `plan(f0, lab_at)`: job `f0` first, the lab `lab_at` steps after it, the rest in the order's sequence.
  Searched in turn (rs264: every first x every lab step was 530 ms a pick at 1:00 and the opening froze): each job first
  with the lab where the plan has it, then the lab at every step after the best first; again while the best plan still
  gains (rs146, rs150).
- **Energy copies:** on each first job's plan, a copy of an energy job is inserted after it while the plan gains, the best
  copy kept, tried once per run of the same job (rs151: the winner's second Tidal at 1:12, five by 5:00; rs264, rs266).
- **Builders:** `sim::Crew` (`run_crew`, econ.rs:4006). The builder weighed takes the plan's jobs; the plan's lab makes
  constructors for the jobs still waiting: the lab option that can build an extractor with the most build power per value
  (rs172); `power` = its build power over the builder's, `slow` = the builder's speed over the constructor's. A frame of
  ours already standing is resumed, only what is left of it (rs149).
- **Measure** (`got`): each job its value x the share of H it stands (`1 - min(max(done, from), H) / H`, `from` = when it
  begins to hold something, a tower from when a raid can be there); a lab, `stood x use_m` (the metal it spends producing,
  rs167); a second copy of a job, 0; plus what our standing labs make in the same plan (`mine`: a new lab's metal comes
  out of theirs when metal is short, rs207).
- **Expansion** (`x=`, econ.rs:4057-4133): the lab's constructors, one after another from when it is done, take the open
  extractor spots nearest the lab; each adds metal x pM x `spot_hold` for the time it gets there before the plan's own
  extractor does (rs172, rs174). The open spots are found once per pick, not once per plan (rs266).
- The plan with the most `got` wins; its first job leads.

**Cut short:** each plan played is a look of kind `PLAN` (`may_take(PLAN, n)`, one look a job of the order, econ.rs:4181). A plan already played for this
builder is taken from `plan_seen` (keyed by the jobs' kinds and sites, econ.rs:4161-4186). When the pick's share is
spent, the search stops (econ.rs:4278) and the builder resumes on the next frame with what it played kept
([frame-budget.md](frame-budget.md)).

**Log:** `[ANV-ORDER] f= u= sim h= what@x,z:got=N[e+K labL bB made=M x=X done,...] ... -> first | from <state line>`
(econ.rs:4304): the best plan for each first job, `e+K` its energy copies, `labL` the lab's step, `bB` the builders,
`done` each job's finish in seconds.

## Step 4: a plan is carried out (econ.rs:4356-4405)

The job the last plan put next (`plan_next`) goes next while the fresh search still has it in its best order: weighed
again each pick, one more cheap job went before the lab, and the lab that led every order from 0:17 came at 4:27 (rs176);
a plan the search dropped is a plan that changed (rs207). **Log:** `[ANV-ORDER] f= u= what@x,z next as planned`
(econ.rs:4379). The next job of this order is kept as the new `plan_next`; a late order taken back keeps it too
([orders.md](orders.md)). When the lead is not the list's first: `[ANV-ORDER] f= u= what@x,z first: the others wait
least after it` (econ.rs:4425).

After the search, a wreck can still go first, and the [pick](builders.md) is logged and ordered.

**Citations:** rs133, rs137, rs138, rs139, rs140, rs141, rs142, rs145, rs146, rs148, rs149, rs150, rs151, rs167, rs172,
rs174, rs176, rs207, rs264, rs266; replay 1415ee6a team 0 (Hooked; TM_SlickLikeVik).
