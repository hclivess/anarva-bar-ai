# The economy simulator

[Back to the tree](index.md)

`core-rs/src/brain/sim.rs` plays our economy forward second by second by the engine's rules. It is the way a player
works out "start the lab now and energy runs dry in 20 s". It replaced forecasts that folded time into averages (rs119,
rs120, rs122: each wrong average took a game to find).

```mermaid
flowchart TD
    GS["Engine: order queues, stores, make"] --> SS["sim_state: state and flows"]
    SS --> RUN["run: every flow at its start"]
    SS --> RA["run_after: one builder, job to job"]
    SS --> RC["run_crew: plan builders and the lab"]
    RA --> OS["Order search"]
    RC --> OS
    OS --> PICK["Builder order sent"]
    RUN --> FC["30 s forecast"]
    FC --> LOG["ANV-SIM line every 5 s"]
    LOG --> CHK["sim_check against the harness truth"]
    CHK --> FIX["Extend the model"]
    FIX --> SS
    click OS "#order-search"
    click PICK "#builders"
    click LOG "#logs"
    click RA "#frame-budget"
```

## The model

- **State:**
  - the stores (`m`, `e`, `m_sto`, `e_sto`), and what stands makes (`m_make`, `e_make`);
  - energy upkeep, converter capacity and metal per energy;
  - the converter level (`mmLevel`): the share of the energy store above which BAR's converter gadget runs them
    (rs122: energy bias -774 when it was ignored);
  - the flows.
- **Flow:** one builder's job, or one lab producing:
  - `start`: seconds until its builder arrives;
  - metal and energy per second at full supply, and `left` build seconds;
  - what it adds once it stands (`gives_m`, `gives_e`); an extractor's metal is the spots within the engine's
    extraction radius of where it stands, not under its footprint: on Comet Catcher Remake a spot's centre lies 80-93 off
    the placed extractor, and read under the footprint (64) every planned extractor made nothing, so the plans saw their lab
    starve for metal with energy full while the game starved for energy with metal banked (v1a06, 2026-12-08);
  - what it draws itself from then on (`then_m`, `then_e`: a lab we build starts producing; rs122).
- **Rules** (engine, Spring/Recoil):
  - a job draws build power x cost / build time;
  - short of a resource, the builders take their steps in rounds: the income arrives in a lump each half second (the
    slow update) and every frame each builder that can pay a whole step of both its inputs takes one, in creation
    order, until the lump is spent (Recoil `CUnit::AddBuildPower`: `HaveResources` or only `resPull`; `CUnitHandler`
    walks `activeUnits` in creation order). A stall is shared by the count of steps, the remainder going to the
    oldest; it does not stop the youngest outright (read so until 2026-12-10: v1a42 0:25, 224 metal forecast 30 s on
    against 429 in the game; with rounds 429. `sim_check` 30 s ahead, metal |err| before/after: v1a42 117/108, v1a41
    92/88, v1a37 242/202, v1a35 91/84; energy 421/369, 326/300, 414/395, 173/161). When every running job is in the last round, that round is counted by its part, so the short store ends at exactly 0 and a stall that does not change is one jump to the horizon (the `steady` shortcut; whole rounds left a remainder that moved each step: 0.137 ms a run, 0.076 with the part; `sim_check` after: metal 108/88/199/84, energy 368/303/393/162). Each flow carries its builder's
    age (`Flow::rank`, the unit's `born` frame; `new` for a builder made after the state, the 11th field of
    `[ANV-SIM] flows=`);
  - upkeep asks beside the builders, not first (Recoil `CUnit::SlowUpdate`): a shortage cuts it by the same share, and
    an extractor's metal with its unpaid upkeep (`[ANV-SIM] upkept=`); a planned job's negative yield is upkeep too
    when it is done (`e_upkeep`, `m_upkept`), never income;
  - a step that repeats the one before jumps ahead, never past the next job's start;
  - a store keeps at most its capacity, and the rest is lost;
  - converters run on the energy stock above the level.
  - a lab draws only while its queue holds an order (Recoil `CFactory`), and a builder guarding an empty lab draws
    nothing (self48 f=42000: 185 m/s forecast against 37 spent). An order of ours still on its way to the engine (up
    to 30 frames) counts as held (`lab_queued`): read by the queue alone, the lab left the forecast after each order
    and v1a09 read `nothing short` at f=3166 with the store emptying;
- **Step:** `STEP = 1.0` s (sim.rs:233).
- **Out:**
  - final stores, spent and wasted metal and energy, missing energy and metal per second;
  - `m_spill`, `e_spill`: metal over a full store, and energy over a full store or turned into metal a full metal store
    throws away (the gadget converts with no look at the metal store, `game_energy_conversion.lua`:295-317): free to
    whatever would draw it (`Eco::spill_m`, `Eco::spill_e`, both totals over the jobs' run, read by the lab, turret and
    converter jobs); `e_gap` set second by second against `e_spill` gives the share of the run energy binds, which scales
    its price (`Eco::p_e`; gate23 9:22);
  - when each flow was done;
  - the metal each lab flow spent producing (`made`);
  - `stood`: each made metal weighted by the share of the run it stands after it is made (rs167);
  - the constructors made, and the store paths.

## Ways to run it

- `run(secs)`: every flow at its own start, the planned jobs (`State::after`) behind their builders' current ones.
- `run_after(secs, after)` (sim.rs:244): flow i starts `walk` seconds after flow j is done (one builder going job to
  job; rs145).
- `run_crew(secs, crew)` (sim.rs:249): the plan's builders take the pool's jobs as they come free. The commander takes
  the first. The plan's lab makes a constructor while a job waits untaken, else the army (rs149, winner 1415ee6a team 0:
  a Construction Bot built the corner extractor at 2:31) only while the lab's own pick (`lab_picks`) is a constructor
and until the army's turn (`Crew::turn`): the forecast raid's arrival (`army_from`) or the lab's start plus the
enemy's first unit and its walk here (`army_after`), whichever comes first (self27: the plan's lab made constructors
all game while the real lab made Fleas from 2:03; same-map winners 18a2046b, ea25036b, 57d1df6a: one constructor,
then a Rover every ~5 s). Used by the
  [order search](order-search.md) (step 3).

Each plan played in a pick counts as one `PLAN` look. A pick takes no more than its share of looks a frame, and a pick
cut short goes on in the next frame ([frame-budget.md](frame-budget.md)).

## Filling it from the game (`sim_state`, econ.rs:290)

- **The builder's job comes from the engine's queue.** Each builder's job is read from its first queued order: a build
  becomes a build job, and a repair or guard becomes an assist. Only when the queue is empty is the recorded job used.
  The record drifts from the queue (rs262 19:05: a Construction Bot recorded on one building was putting up the Advanced
  Bot Lab ordered at 17:44, 14.5 metal/s the model never saw).
- **Build jobs:** the walk is the straight line minus reach and half the footprint, over the builder's speed. Progress
  already done is taken off. Build power is summed per frame over every builder on that site, walking or there, so they
  finish it together.
- **Assisting builders are flows too.** A builder on a lab's unit draws its own build power at that unit's rate all
  along. A builder on a building another builder puts up draws at that job's rate once there, and adds nothing when it
  is done (the builder that put it up gives the income). Left out, the model drew 8.9 metal/s against an engine pull of
  47.9 (rs262 10:25), and 43% of the metal pull over the game (rs262).
- **Labs:** a lab producing is a flow with `left` infinite, at the draw of what it is making (`fac_order`), and past
  the units it is known to make at what its units have drawn on average, by build second (`lab_made`). Split by role
  (od52), the opening fixed in hunt_od52 but seeds 2-4 lost economy and the gate's game was lost at 27:16: reverted.
- **The builders' planned jobs** (`sim_state_planned`, econ.rs): the jobs each builder's plan holds after the one it
  is on (`Plan::jobs`) follow it, one after another, each `walk` seconds after the last is done (`State::after`, played
  by `run`). The economy's prices and the 30 s forecast use it; the order search's own base leaves them out, as it is
  choosing them. Stopped at their current jobs, the forecast read the energy store 75-230 above the world's at 3:00-9:00
  and a Solar `short=0.0` with the store at 0 (sim self68 f=7351).
- **What stands makes:** the engine's measure, or the sum from unit facts at frame 0 (rs147).
- **The converter level:** the team's `mmLevel`.

## Feedback

Every 5 game seconds, `on_frame` (mod.rs:1683, logged at mod.rs:1681) runs the live state 30 s ahead and logs:

```
[ANV-SIM] f= <state line> | in30 m= e= wasteM= missE= | now flows=M/E use=M/E pull=M/E
```

Each flow in the state line is `start:m:e:left:gives_m:gives_e:then_m:then_e:sto_m:sto_e:rank`; `sto_m:sto_e` (the
storage it adds once it stands) since gate08, older logs read them as 0. A planned job ends in `:>j` (since
2026-12-06): it starts after flow j is done, and its first field is the walk. `now flows=` sums only the flows running
now, not the planned ones.

```
```

`flows` is the summed draw of the running flows in the model. `use` and `pull` are the engine's measure. A flow that
draws nothing in truth shows as model > use (rs122 4:30). The model drawing less than the pull is a builder or a draw it
does not see (the assist flows above).

Offline check: `cd core-rs && cargo run --release --example sim_check -- ../runs/<run>/g00 [secs] [level]` replays every
logged state through the same code and sets it against the harness truth. `examples/decide.rs` replays the decisions
that read the model on the same game's tape.
