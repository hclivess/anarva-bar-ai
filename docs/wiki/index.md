# Anarvā's decision tree

This wiki lays out every decision Anarvā makes, from the top: which engine event or frame runs it, in what order,
who decides (the commander, the builders, the labs, the army, the scout), what it chooses between, from which inputs,
and the log line where you can read it. It describes the code as it stands on 2026-12-01 (`core-rs/src/brain/`,
`core-rs/src/engine.rs`). File and line references are given as `file:line`. A line number points at the function or
at the statement, so it moves when the code is edited. The `rsNNN` and replay ids in the pages come from the code
comments that defend each decision.

One rule runs through all of it ([valuation.md](valuation.md)): every option is priced in **metal-equivalent over the
horizon H**, minus risk, and choices are compared per second of the actor's time. There are no dice and no tuned
weights. Ties go to the first strictly better candidate in iteration order. The remaining fixed numbers and inherited
fallbacks are listed in [open-gaps.md](open-gaps.md).

## Pages

| Page | What it covers |
|---|---|
| [init.md](init.md) | `Brain::new`: unit facts, metal spots, tidal sites, reachability, slope map, their likely start |
| [start.md](start.md) | Choosing the start position in the start box |
| [sight.md](sight.md) | What we know of the enemy: memory, sight and radar, hearing unseen shots, ghosts, their income, where their base is |
| [valuation.md](valuation.md) | Horizon H, prices of metal and energy (`eco`), energy shortage, build and travel time |
| [economy-sim.md](economy-sim.md) | The economy simulator (`sim.rs`) and the `[ANV-SIM]` line |
| [raid-model.md](raid-model.md) | When and with what the enemy can raid a spot; how long a spot is held; risk to the builder |
| [builders.md](builders.md) | Which builders pick, the job list (extractor, energy, converter, radar, nano turret), adjustments, help |
| [towers.md](towers.md) | Defensive tower jobs |
| [labs.md](labs.md) | Building a lab (site, facing, value) and what each lab produces (constructor, fighter, scout) |
| [order-search.md](order-search.md) | The builder's job order: subset search and simulator plans |
| [orders.md](orders.md) | Following a build order until the unit holds it: late, resent, lost, refused, dropped |
| [safety-retreat.md](safety-retreat.md) | A builder (commander included) under fire or about to be: hold, fight, leave, cloak |
| [commander.md](commander.md) | Everything specific to the commander: D-gun, its risk in jobs, cloak, as a target, as something to protect |
| [army.md](army.md) | The force model (square law) and the army tick: attack, raid, intercept, post, skip, defend, retreat, hunt |
| [scouting.md](scouting.md) | Sending one member to look at their base |
| [logs.md](logs.md) | Every `[ANV-...]` log tag, where it is written and what its fields mean |
| [open-gaps.md](open-gaps.md) | Every fixed constant, threshold or inherited fallback still in the code |

## The tree

### Before the game (once)

```
engine init (engine.rs:21)
  tape::start_record (decision tape, when the harness asks)
  start() engine.rs:32
    Game::new
    Brain::new                          -> init.md   (mod.rs:214)
      unit facts, our/their commander, their tier-1 list
      metal spots moved onto buildable ground  [ANV-SPOT] [ANV-SPOTS]
      tidal sites                              [ANV-TIDE]
      move types with a path between the boxes [ANV-REACH]
      slope map                                [ANV-SLOPE]
      their likely start (best reply chain)    [ANV-THEIRSTART]   -> start.md
    choose_start                        -> start.md  (start.rs:9)   [ANV-START]
    send_start                                                       [ANV-START] sent
```

### Every engine event (engine.rs:94 `dispatch`)

| Event | Handler | Decides | Page |
|---|---|---|---|
| UPDATE (every frame) | `Brain::on_frame` (mod.rs:551) | everything below | this page |
| UNIT_CREATED | `on_created` (mod.rs:1020) | releases the builder's claim on that site | [builders.md](builders.md) |
| UNIT_FINISHED, and GIVEN/CAPTURED to us | `on_finished` (mod.rs:1030) | home (when we own one unit); a lab's order cleared; a nano turret guards the nearest lab `[ANV-NANO]`; an armed mobile non-builder joins the army | [builders.md](builders.md), [army.md](army.md) |
| UNIT_IDLE | `on_idle` (mod.rs:1087) | the unit's job is reset, so it picks again `[ANV-ORDER] idle after` | [orders.md](orders.md) |
| UNIT_DAMAGED | `on_damaged` (mod.rs:1221) | the hit is recorded (for safety); an unseen shooter is heard and placed `[ANV-HEARD]` | [sight.md](sight.md) |
| UNIT_DESTROYED | `on_destroyed` (mod.rs:1117) | our losses, builder lives | [builders.md](builders.md) |
| ENEMY_DESTROYED | `on_enemy_destroyed` (mod.rs:1428) | removes it from memory, counts killed metal | [sight.md](sight.md) |
| WEAPON_FIRED | counter only (`ctr.fired`) | nothing | |

### Every frame (`on_frame`, mod.rs:551)

```
on_frame
  first frame: read the start store                       [ANV-INIT] startMetal=
  ORDER WATCH (every frame)                     -> orders.md
    held? arrived late? resend once? lost? -> refused list
                                                          [ANV-ORDER] arrived late / resent / never held
  if frame % SLOW(15) != 0: stop here
  ---- every slow update (0.5 s) ----
  world.refresh                                 -> sight.md
  forget mobile enemies whose whole possible disc is in our sight
  forget their commander's position when the spot is seen empty   [ANV-HEARD] ... until seen
  update ghosts (unseen shooters)                                 [ANV-HEARD] #id gone
  learn their commander when seen
  their metal income estimate                   -> sight.md
  H, now; spots looked at
  refine_enemy_home (mod.rs:990)                -> sight.md
  safety()          builders under fire         -> safety-retreat.md   [ANV-SAFE] [ANV-CLOAK]
  dgun()            commander's D-gun           -> commander.md        [ANV-DGUN]
  builders()        each free builder picks a job -> builders.md, towers.md, labs.md, order-search.md
                                                                    [ANV-PICK] [ANV-ORDER] [ANV-DROP]
  factories()       each idle lab picks a unit  -> labs.md           [ANV-FAC]
  every 5 s:  [ANV-SIM] state + 30 s forecast   -> economy-sim.md
  every 30 s: [ANV-RAID] raid forecast at mid-map -> raid-model.md
  every 2 slow updates (1 s): army_tick         -> army.md, scouting.md
    hunt()   detach fast members onto raiders   [ANV-HUNT]
    scout()  send / end a look                  [ANV-SCOUT]
    main body: retreat | attack | intercept (post / skip) | raid | defend
                                                [ANV-ARMY] [ANV-POST] [ANV-SKIP]
  every 60 s: check() self-assessment          [ANV-CHECK] [ANV-WALK] [ANV-TIME]
```

The order matters: safety runs before the builders so a builder under fire is taken out of the job search
(`builders()` skips any builder `under_fire`), and the D-gun runs before the builders so the commander's shot is not
cut by a new build order in the same update.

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
| Scout | which member looks, where it looks, when the look ends | [scouting.md](scouting.md) |
| Towers | no live decision of their own; the engine fires them. Where and whether to build one is a builder job | [towers.md](towers.md) |
| Economy | no actor; its prices and forecasts feed every job | [valuation.md](valuation.md), [economy-sim.md](economy-sim.md) |

## Still decided by someone else

- Weapons fire, targeting and pathing are the engine's (the army gets `fight` and `move` orders; it does not micro
  individual shots). The D-gun is the one weapon fired by our code.
- Converters run when BAR's converter gadget says (`mmLevel`); we only decide whether to build one.
- See [open-gaps.md](open-gaps.md) for the full list.
