# Anarvā's decision tree

This wiki lays out every decision Anarvā makes, from the top: which engine event or frame runs it, in what order,
who decides (the commander, the builders, the labs, the army, the scout), what it chooses between, from which inputs,
and the log line where you can read it. It describes the code as it stands on 2026-12-02 (`core-rs/src/brain/`,
`core-rs/src/engine.rs`). File and line references are given as `file:line`. A line number points at the function or
at the statement, so it moves when the code is edited. The `rsNNN` and replay ids in the pages come from the code
comments that defend each decision.

One rule runs through all of it ([valuation.md](valuation.md)): every option is priced in **metal-equivalent over the
horizon H**, minus risk, and choices are compared per second of the actor's time. There are no dice and no tuned
weights. Ties go to the first strictly better candidate in iteration order, and that order is fixed: every hash map
is built with the same hash and fixed keys (`crate::det`), so two runs of one game take the same decisions line for
line (2026-12-02; before, maps were seeded at random per process and two runs of the rs267 tape differed in 318 log
lines). The work is spread over frames by count, never by the clock, for the same reason
([frame-budget.md](frame-budget.md)). The remaining fixed numbers and inherited fallbacks are listed in
[open-gaps.md](open-gaps.md).

## Pages

| Page | What it covers |
|---|---|
| [how-it-decides.md](how-it-decides.md) | The rules behind the decisions, and what they mean decision by decision |
| [live-page.md](live-page.md) | Watching a game: what the live page shows, how it is served, its API |
| [development.md](development.md) | The loop a change goes through, the lanes, real games |
| [gates.md](gates.md) | Every gate with its numbers and reasons, the decision gate, the install gate |
| [tools.md](tools.md) | Every tool, one section each |
| [models.md](models.md) | The models (economy, world, ground, wind, flanking, unit scripts), how each is checked, the decision replay |
| [replay-findings.md](replay-findings.md) | The replay analyzer, what it holds, and what top players' 1v1s say |
| [background.md](background.md) | The name, where the core came from, questions and answers, earlier status |
| [rules-history.md](rules-history.md) | The games, figures and quotes behind the working rules |
| [decision-chain.md](decision-chain.md) | The chain of command: who orders which unit |
| [stance.md](stance.md) | The army's stance |
| [architecture.md](architecture.md) | The brain's four layers (facts, estimators, decisions, scheduler), `Memo` and its reasons to forget, the `same.py` check a restructure passes |
| [init.md](init.md) | `Brain::new`: unit facts, metal spots, tidal sites, reachability, slope map, their likely start |
| [start.md](start.md) | Choosing the start position in the start box |
| [vritrasura-opening.md](vritrasura-opening.md) | Vritrasura's opening script against ours: what we do already, what we lack |
| [engine-questions.md](engine-questions.md) | What the AI asks the engine and when: the rule table, the walk rule, the offline checks (`decide --check`, `perf_check`), the builder's plan, the frame budget |
| [question-rework.md](question-rework.md) | The rework of 2026-12-24: every question out and back one by one, the results, what was disproved, what is left |
| [frame-budget.md](frame-budget.md) | How the work is spread over frames by count: the slow pass, the army tick's frame, one builder pick a frame, cut picks and army runs, the `perf_check` gate |
| [sight.md](sight.md) | What we know of the enemy: memory, sight and radar, hearing unseen shots, ghosts, their income, where their base is |
| [valuation.md](valuation.md) | Horizon H, prices of metal and energy (`eco`), energy shortage, build and travel time |
| [economy-sim.md](economy-sim.md) | The economy simulator (`sim.rs`) and the `[ANV-SIM]` line |
| [offline.md](offline.md) | The offline tools (`sim_check`, `decide`, `ground_check`, `perf_check`): how they replay a recorded game with no BAR process |
| [raid-model.md](raid-model.md) | When and with what the enemy can raid a spot; how long a spot is held; risk to the builder |
| [builders.md](builders.md) | Which builders pick, the job list (extractor, energy, converter, radar, nano turret), adjustments, help |
| [towers.md](towers.md) | Defensive tower jobs |
| [labs.md](labs.md) | Building a lab (site, facing, value) and what each lab produces (constructor, fighter, scout) |
| [order-search.md](order-search.md) | The builder's job order: subset search and simulator plans |
| [orders.md](orders.md) | Following a build order until the unit holds it: late, resent, lost, refused, dropped |
| [safety-retreat.md](safety-retreat.md) | A builder (commander included) under fire or about to be: hold, fight, leave, cloak |
| [commander.md](commander.md) | Everything specific to the commander: D-gun, its risk in jobs, cloak, as a target, as something to protect |
| [army.md](army.md) | The force model (square law) and the army tick: attack, raid, intercept, post, skip, defend, retreat, hunt |
| [front-line.md](front-line.md) | One front line for the whole team: how it is worked out, who stands on it, the military terms |
| [scouting.md](scouting.md) | Sending one member to look at their base |
| [logs.md](logs.md) | Every `[ANV-...]` log tag, where it is written and what its fields mean |
| [open-gaps.md](open-gaps.md) | Every fixed constant, threshold or inherited fallback still in the code |

## The whole cycle

The engine's events reach the brain through `dispatch`. Every frame runs the order watch; one frame in 15 runs the slow
pass, one in 30 (7 frames later) the army tick, and the frames between carry on the builder picks and the army's run
([frame-budget.md](frame-budget.md)). Each subsystem gives orders; the engine carries them out, and what it reports back
(unit events, positions, sight and radar, the economy's income and stores) is what the next pass decides from.

```mermaid
flowchart TD
    INIT["Brain::new: unit facts, spots, maps"] --> ST["choose_start and send_start"]
    ST --> EV["Engine events"]
    EV --> D["dispatch"]
    D --> H["Unit event handlers"]
    D --> FR["on_frame"]
    FR --> OW["Order watch, every frame"]
    FR --> SP["Slow pass, f mod 15 = 0"]
    FR --> AT["Army tick, f mod 30 = 7"]
    FR --> PF["Pick and army-run frames"]
    SP --> WR["World read and sight"]
    WR --> SF["Safety and D-gun"]
    SF --> BQ["Builders queued"]
    BQ --> PF
    PF --> BJ["Builder job search"]
    SP --> LB["Labs pick a unit"]
    AT --> AR["Army: hunt, scout, intercept, attack, defend"]
    PF --> AR
    VAL["Prices, horizon, economy forecast"] --> BJ
    VAL --> LB
    SF --> ORD["Orders to units"]
    BJ --> ORD
    LB --> ORD
    AR --> ORD
    OW -->|"resend or refuse"| ORD
    ORD --> ENG["Engine carries the orders out"]
    ENG -->|"created, finished, idle, damaged, destroyed"| EV
    ENG -->|"positions, sight, radar"| WR
    ENG -->|"income and stores"| VAL
    H --> WR
    click INIT "#init"
    click ST "#start"
    click OW "#orders"
    click PF "#frame-budget"
    click WR "#sight"
    click SF "#safety-retreat"
    click BJ "#builders"
    click LB "#labs"
    click AR "#army"
    click VAL "#valuation"
```

## The tree

### Before the game (once)

```
engine init (engine.rs:25)
  tape::start_record (decision tape, when the harness asks)
  start() engine.rs:36
    Game::new
    Brain::new                          -> init.md   (mod.rs:704)
      unit facts [ANV-DEF], our/their commander, their tier-1 list
      metal spots moved onto buildable ground  [ANV-SPOT] [ANV-SPOTS]
      tidal sites                              [ANV-TIDE]
      move types with a path between the boxes [ANV-REACH]
      slope map                                [ANV-SLOPE]
      [ANV-INIT] core-rs ... defs= spots= map= ourCom= theirCom= ...
      their likely start (best reply chain)    [ANV-THEIRSTART]   -> start.md
    choose_start                        -> start.md  (start.rs:9)   [ANV-START]
    send_start                                                       [ANV-START] sent
```

### Every engine event (engine.rs:168 `dispatch`)

| Event | Handler | Decides | Page |
|---|---|---|---|
| UPDATE (every frame) | `Brain::on_frame` (mod.rs:1674) | everything below | this page, [frame-budget.md](frame-budget.md) |
| UNIT_CREATED | `on_created` (mod.rs:2606) | releases the builder's claim on that site; a building forgets the raid paths and what lies behind each tower site (`forget_ground`) | [builders.md](builders.md) |
| UNIT_FINISHED, and GIVEN/CAPTURED to us | `on_finished` (mod.rs:2902) | home (when we own one commander); a lab's order cleared; a nano turret guards the nearest lab `[ANV-NANO]`; an armed mobile non-builder joins the army | [builders.md](builders.md), [army.md](army.md) |
| GIVEN/CAPTURED away from us | `on_destroyed` (engine.rs:298) | counted as lost `[ANV-CAPTURED]` | [sight.md](sight.md) |
| UNIT_IDLE | `on_idle` (mod.rs:3005) | the unit's job is reset, so it picks again `[ANV-ORDER] idle after`; a builder on a rescue stays on it | [orders.md](orders.md) |
| UNIT_DAMAGED | `on_damaged` (mod.rs:3447) | the hit is recorded (for safety) and measured as a shot (`landed_hit`, `[ANV-LAND]`); an unseen shooter is heard and placed `[ANV-HEARD]`; a blip is read by the weapon that hit; a shooter whose range grows with experience has it asked again `[ANV-REACH]` | [sight.md](sight.md) |
| ENEMY_DAMAGED | `on_enemy_damaged` (mod.rs:3442) | our hit measured as a shot `[ANV-LAND]`; our shooter's range asked again if it grows `[ANV-REACH]` | [army.md](army.md) |
| UNIT_DESTROYED | `on_destroyed` (mod.rs:3056) | our losses, builder lives; its wreck watched for the wreck share `[ANV-WRECK]`; a building forgets the ground | [builders.md](builders.md) |
| ENEMY_DESTROYED | `on_enemy_destroyed` (mod.rs:4323) | removes it from memory, counts killed metal | [sight.md](sight.md) |
| WEAPON_FIRED | none (sent for manual-fire weapons only; a unit's fire is read from its reload in `micro`) | nothing | |

### Every frame (`on_frame`, mod.rs:1674)

```
on_frame
  slow frames: the wrecks of our dead read for their metal share   [ANV-WRECK]
  first frame: read the start store                                [ANV-INIT] startMetal=
  ORDER WATCH (every frame)                     -> orders.md
    held? arrived late? taken back? resent once? lost? -> refused list
                                                [ANV-ORDER] arrived late / taken back / resent / never held  [ANV-DELAY]
  if frame % SLOW(15) != 0:                     -> frame-budget.md
    if frame % 30 == 7:  world.refresh; army_tick (start a run or resume one)
    else: the army's run goes on (army_share), then pick_next (one builder)
    stop here
  ---- every slow update (0.5 s) ----
  world.refresh                                 -> sight.md
  captures (a capture under way read as fire)                     [ANV-CAPTURE]
  read_blips (a radar dot read by its top speed)                  [ANV-HEARD] read as
  micro (each member's target; a step to where its shot clears) -> army.md  [ANV-AIM] [ANV-STEP] [ANV-NOREACH]
  forget mobile enemies whose whole possible disc is in our sight
  forget their commander's position when the spot is seen empty   [ANV-HEARD] ... until seen
  update ghosts (unseen shooters)                                 [ANV-HEARD] #id gone
  learn their commander when seen
  their metal income estimate                   -> sight.md
  our metal flow, H, now; spots looked at
  refine_enemy_home (mod.rs:2556)               -> sight.md
  safety()          builders under fire         -> safety-retreat.md   [ANV-SAFE] [ANV-CLOAK]
  energy facts for dps (theirs from their metal income, ours spare)  -> commander.md
  dgun()            commander's D-gun           -> commander.md        [ANV-DGUN]
  raid_home         the first raid that can stand at home  -> raid-model.md
  builders()        stuck walks dropped; free builders queued; the first one weighed
                                                -> builders.md, frame-budget.md  [ANV-STUCK]
                    each pick (here and on the frames after) -> builders.md, towers.md, labs.md, order-search.md
                                                                    [ANV-PICK] [ANV-ORDER] [ANV-DROP]
  factories()       each idle lab picks a unit  -> labs.md           [ANV-FAC]
  every 5 s:  [ANV-SIM] state + 30 s forecast   -> economy-sim.md
  every 30 s: [ANV-RAID] raid forecast at mid-map -> raid-model.md
  every 60 s: check() self-assessment           [ANV-CHECK] [ANV-WALK] [ANV-FOES] [ANV-COVER] [ANV-CARE]; [ANV-TIME] (two lines)

army_tick (f % 30 == 7, army.rs:2942)          -> army.md, scouting.md
  army_start: members, wedged ones freed, group spacing          [ANV-WEDGED]
    hunt()   detach fast members onto raiders   [ANV-HUNT]
    scout()  send / end a look                  [ANV-SCOUT]
  army_loop: passes, a share each frame (army_share); cut runs kept in ArmyRun
    intercepts (post / skip), then the body: retreat | attack | intercept | raid | defend
                                                [ANV-ARMY] [ANV-POST] [ANV-SKIP]
    once the run ends: posts given, notes logged
```

The order matters: safety runs before the builders so a builder under fire is taken out of the job search
(`builders()` skips any builder with a threat on it, or in a fight it took on), and the D-gun runs before the builders
so the commander's shot is not cut by a new build order in the same update. The army has its own frame, 7 frames after
the slow pass, so its passes never stack on the builders' job search.

### Who decides what

| Actor | Decision | Page |
|---|---|---|
| Start | start position in the box | [start.md](start.md) |
| Commander | the same job search as every builder, plus its own risk term; D-gun; cloak on a leave; hold/fight/leave | [commander.md](commander.md), [builders.md](builders.md), [safety-retreat.md](safety-retreat.md) |
| Constructors (mobile builders) | job search: extractor, energy, converter, radar, tower, nano turret, lab; else help | [builders.md](builders.md) |
| Nano turrets | guard the nearest lab when finished | [builders.md](builders.md) |
| Labs | constructor, fighter batch, or scout; nothing when no unit is worth its cost | [labs.md](labs.md) |
| Army body | retreat, attack, raid an unseen extractor, intercept a raider, defend the front | [army.md](army.md) |
| Army detachments | hunt (run down a raider), post (hold a building a raider goes for) | [army.md](army.md) |
| Army members | step to where their shot clears the ground (`micro`) | [army.md](army.md) |
| Scout | which member looks, where it looks, when the look ends | [scouting.md](scouting.md) |
| Towers | no live decision of their own; the engine fires them. Where and whether to build one is a builder job | [towers.md](towers.md) |
| Economy | no actor; its prices and forecasts feed every job | [valuation.md](valuation.md), [economy-sim.md](economy-sim.md) |
| Frame budget | no decision; which frame each piece of work runs on, by count | [frame-budget.md](frame-budget.md) |

## Still decided by someone else

- Weapons fire, targeting and pathing are the engine's (the army gets `fight` and `move` orders, and a member is moved
  to a firing place when its shot is blocked; it does not micro individual shots). The D-gun is the one weapon fired by
  our code.
- Converters run when BAR's converter gadget says (`mmLevel`); we only decide whether to build one.
- See [open-gaps.md](open-gaps.md) for the full list.
