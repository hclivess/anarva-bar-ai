# The builder's job order

[Back to the tree](index.md)

A builder with more than one positive job does not simply take the best value per second. It searches the order of
its jobs, then plays the candidate orders forward in the [economy simulator](economy-sim.md), and takes the first job of
the best plan. In `builders(g)` (econ.rs ~3280-3730).

Why: the winner on Hooked built the middle extractor at 0:14, two Tidal Generators, then the lab at 0:54; a per-job ranking
put the corner extractor first and the lab at 1:08-1:20 (rs133, rs137-rs142; replay 1415ee6a team 0).

## Step 1: the jobs in the search

- Only jobs with value > 0.
- One site holds one building: of jobs placed on overlapping footprints, only the most valuable stays (rs148: three labs
  and two energy buildings on one site in one order).
- `own[k]`: the builder's walk to job k. `walk[k][m]`: from job k to job m; a non-extractor job m is placed again where the
  builder then stands when that is closer and the ground takes it (`next()`); an extractor's worth is its spot, so it is
  never moved (rs137, rs138).
- `build[k] = busy[k] - own[k]`.

## Step 2: the subset search (bitmask DP)

`cost[set][last]` = the value held back so far by an order through `set` ending at `last`: each step (walk + build) holds
back the value of every job not yet done. The full order with the least cost is the best; its first job is the lead.
Pairwise comparisons were not the same order (rs141).

**Log:** `[ANV-ORDER] f= u= n= best= ratio_first= order a@x,z(v= b= w=) > b@... > ...` (econ.rs:3650), with the cost of
the best order and of the best order starting with the value-per-second leader (rs142).

The search is exact and exponential in the number of positive jobs (2^n states); see [open-gaps.md](open-gaps.md).

## Step 3: plan simulation (when n > 1)

Each job's time depends on the others (a Tidal first feeds the lab after it; a lab first drains the energy every later
job waits on; rs145). So:

- **Plans:** every job is tried first, the rest in the search's best order (rs146). The lab, while we have none, is
  inserted at every position after the first (rs150).
- **Builders:** `sim::Crew`. The commander takes the first job; constructors the plan's lab makes take the jobs still
  waiting. The constructor is the lab option with the most build power per value; `power` = its build power over the
  builder's, `slow` = the builder's speed over the constructor's. A frame of ours already standing is resumed (only what
  is left of it, rs149).
- **Measure** (`got`): each job its value x the share of H it stands (`1 - max(done, from) / H`, `from` = when it begins
  to hold something, a tower from when a raid can be there); a lab, `stood x use_m` (the metal it spends producing, each
  for the share of H it stands, at what our spending makes of a metal, rs167); a duplicate, 0.
- **Energy copies:** after each energy job a copy is inserted while the plan gains by it, the best kept, until none gains
  (rs151: the winner's second Tidal at 1:12, five by 5:00).
- The plan with the most `got` wins; its first job is ordered.

**Log:** `[ANV-ORDER] f= u= sim h= what@x,z:got=[e+N labK bB made=M done,...] -> first | from <state line>`
(econ.rs:3616), then `[ANV-ORDER] f= u= what@x,z first: the others wait least after it` (econ.rs:3667).

**Citations:** rs133, rs137, rs138, rs139, rs140, rs141, rs142, rs145, rs146, rs148, rs149, rs150, rs151, rs167;
replay 1415ee6a team 0 (Hooked; TM_SlickLikeVik).
