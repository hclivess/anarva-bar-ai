# The economy simulator

[Back to the tree](index.md)

`core-rs/src/brain/sim.rs`. Our economy played forward second by second by the engine's rules, the way a player works
out "start the lab now and energy runs dry in 20 s". It replaced forecasts that folded time into averages (rs119,
rs120, rs122: each wrong average took a game to find).

## The model

- **State:** stores (`m`, `e`, `m_sto`, `e_sto`), what stands makes (`m_make`, `e_make`), energy upkeep, converter
  capacity and metal per energy, converter level (`mmLevel`, the share of the energy store above which BAR's converter
  gadget runs them; rs122 energy bias -774 when it was ignored), and the flows.
- **Flow:** one builder's job or one lab producing: `start` (seconds until its builder arrives), metal and energy
  per second at full supply, `left` build seconds, what it adds once it stands (`gives_m`, `gives_e`), and what it draws
  itself from then on (`then_m`, `then_e`: a lab we build starts producing; rs122).
- **Rules** (engine, Spring/Recoil): a job draws build power x cost / build time; short of a resource every consumer
  gets the same share that income and stock cover (a stall slows all, stops none); upkeep is paid first; a store keeps at
  most its capacity, the rest is lost; converters run on energy stock above the level.
- **Step:** `STEP = 1.0` s (sim.rs:110).
- **Out:** final stores, spent and wasted metal and energy, missing energy and metal per second, when each flow was
  done, metal each lab flow spent producing (`made`), `stood` (each made metal weighted by the share of the run it
  stands after it is made, rs167), constructors made, and the store paths.

## Ways to run it

- `run(secs)`: every flow at its own start.
- `run_after(secs, after)`: flow i starts `walk` seconds after flow j is done (one builder going job to job; rs145).
- `run_crew(secs, crew)`: the plan's builders take the pool's jobs as they come free; the commander takes the first;
  the plan's lab makes a constructor while a job waits untaken, else the army (rs149, winner 1415ee6a team 0: a
  Construction Bot built the corner extractor at 2:31). Used by the [order search](order-search.md#step-3-plan-simulation-when-n--1).

## Filling it from the game (`sim_state`, econ.rs:359)

Every own unit that builds becomes a flow: a builder's job (walk = straight line minus reach and half the footprint
over its speed; progress already done is taken off; build power summed over all builders on that site); a lab
producing a flow with `left` infinite at the draw of what it is making. What stands makes is the engine's measure, or
the sum from unit facts at frame 0 (rs147).

## Feedback

Every 5 game seconds `on_frame` (mod.rs:913) runs the live state 30 s ahead and logs:

```
[ANV-SIM] f= <state line> | in30 m= e= wasteM= missE= | now flows=M/E use=M/E pull=M/E
```

`flows` is the sum of the running flows' draw in the model, `use` and `pull` the engine's measure. A flow that draws
nothing in truth shows as model > use (rs122 4:30).

Offline check: `cd core-rs && cargo run --release --example sim_check -- ../runs/<run>/g00 [secs] [level]` replays every
logged state through the same code and sets it against the harness truth.
