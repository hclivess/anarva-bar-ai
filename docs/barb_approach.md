# How BARb (CircuitAI) is engineered, and what Anarvā can take from it

This is a read of BARb's *structure*: how often it decides, what it keeps, and how it spreads work. It is not a source of
numbers. BARb's thresholds, weights and counter tables stay out of Anarvā (CLAUDE.md §2); only the mechanisms are of
interest. BARb is the opponent here, not the measure; how well we play is judged against the 1v1 winners.

**Source.** `ref/circuitai` is our modified fork (Anarva commits on top). Every line number below is from **upstream
f4a6ca3a** (2026-08-31), taken with `git archive` from that fork's history, under `src/circuit/`. The fork's lines
differ. Configs are in `ref/luarules/configs/barb/stable/{config,script}`.

---

## 1. Events, polling and the scheduler: how BARb avoids deciding again

**The clock.** `CScheduler` (`util/Scheduler.cpp:129-169`, `ProcessJobs`) runs three kinds of work:
- once-jobs;
- repeat-jobs every N frames, each with its own frame offset so cadences don't fall on the same frame
  (`Scheduler.h:70-72`);
- the finished results of jobs that ran on worker threads (`WorkerThread`, `:196`). These are applied on the main
  thread, in the frame they come back.

Heavy jobs go to `RunParallelJob` (paths) or `RunPriorityJob` (the threat and influence maps).

**Managers poll on fixed cadences** (all `RunJobEvery`):

| Manager | Job | Cadence |
|---|---|---|
| Military (`MilitaryManager.cpp:523-529`) | `UpdateIdle` | every 4 frames |
| Military | `Update` | every frame, staggered |
| Military | defence tasks | every 5 s |
| Builder (`BuilderManager.cpp:465-470`) | `UpdateIdle` | every 8 frames |
| Builder | `Update` | every frame |
| Factory (`FactoryManager.cpp:714-719`) | `UpdateIdle` and `Update` | every 4 frames |
| Economy (`EconomyManager.cpp:674-680`) | `UpdateEconomy` | every slow update (30 frames) |
| Economy | storage | every `allySize·30` frames |

**Every "every frame" job is staggered by count, never by the clock.**
- `TaskModule::Update` (`module/TaskModule.cpp:129-143`) updates `tasks.size()/TEAM_SLOWUPDATE_RATE + 1` tasks per
  call. Each task is visited about once a second, whatever the number of tasks.
- `UpdateActions` (`CircuitAI.cpp:1670-1676`) does the same for unit actions: `size/32+1` a frame.
- `UpdateEnemyDatas` (`EnemyManager.cpp:111-126`) does the same for enemy positions: `size/(THREAT_UPDATE_RATE-1)+1` a
  frame.

The cost per frame is bounded by construction. A doubled army doubles the slice, not the passes.

**Re-deciding is gated three ways.**

1. **A task is kept until it ends.** A unit holds an `IUnitTask` (Attack, Raid, Defend, Retreat, Builder...). Only the
   `IdleTask` (`task/IdleTask.cpp:50-64`) assigns a new one, and it runs only for units that became idle:
   - the engine's `UnitIdle`;
   - a task's `RemoveAssignee`;
   - a timeout (`TaskModule.cpp:143`).

   `IdleTask::Update` processes idle units in slices too (`:54`). It ignores a `UnitIdle` that comes within 20 frames of
   the unit's last order (`:64`), the engine's late echo of an order just given.
2. **Inside a task, "execute" runs on a modulo of the task's own update counter**, not every visit:
   - Attack: `updCount % 4 == 2` (`task/fighter/AttackTask.cpp:154-158`);
   - Defend: `% 16` (`DefendTask.cpp`);
   - Raid: every 2nd update and ≥1 s since last touched (`RaidTask.cpp:138`);
   - Retreat: every 2nd update (`RetreatTask.cpp:165`).

   Merging with a nearby squad runs every 32 updates (`SquadTask.cpp:220`), and the regroup check every 16 (`:228`).
3. **Events cut the wait short instead of re-running everything.** `ForceUpdate` marks a unit to act early, and the next
   slice picks it up.
   - `EnemyEnterLOS` (`CircuitAI.cpp:1256-1277`) calls `ForceUpdate(lastFrame + THREAT_UPDATE_RATE)` on every friendly
     within reach, and only when the enemy is a *sudden* threat (`MapManager.cpp:106`: unknown before, or mobile and
     not on radar).
   - `FighterTask::OnUnitDamaged` (upstream `:103-155`) force-updates the damaged unit.

   Damage to an *enemy* is deliberately ignored (`CircuitAI.cpp:1303-1305`: "Whole threat map updates in a fraction of a
   second, through polling").

**Orders are re-issued only on change.**
- `SquadTask::Attack` (`SquadTask.cpp:385-472`) re-issues an attack only when the target or its map tile changed, or
  3 s passed (`:393`, `:457-459`).
- `FighterTask` re-issues every slow update, or when the target or tile changed.
- `MoveAction::Update` (`unit/action/MoveAction.cpp:34-93`) steps a unit along a path at most once a second, with one
  waypoint plus two shift-queued (`:58-93`).
- Every command carries an engine timeout (expiry frame) (`unit/CircuitUnit.cpp`), so a lost order dies by itself
  instead of being watched.

**What that means against ours.** BARb's structure makes querytardation unlikely by default: a decision exists inside a
task that lives until something ends it, and each part's work per frame is a slice of a list. Ours re-weighs the hunt
for every raider on every army tick. `Brain::hunt` (`core-rs/src/brain/army.rs:1209`) is called from `army_start`
(`army.rs:2927`) on each tick. For each raider on our side it re-collects the armed enemies (`:1330ff`) and re-weighs
hunter counts with `force_of` (`:1379-1410`). The comment at `:1379-1381` records the result: 14,239 `hunt.force` calls a
game minute at v1a12 17:00. The halving now in the working tree cuts the count per raider. It does not stop the same
raider being weighed again on the next tick when nothing about it changed. BARb would hold a hunt as a task bound to
that enemy (`BindTask`), and weigh it again only on the hunt's events.

---

## 2. Threat and influence maps

**The threat map** (`terrain/ThreatMap.cpp`, `.h`):
- **Resolution.** One cell per path square: `squareSize = terrainData->convertStoP` (`ThreatMap.cpp:43-44`).
  `TerrainData.cpp:157` sets it to 64 elmos, halved on small maps and doubled on large ones. On a 16×16 map that is a
  128×128 grid.
- **Layers.** One layer per mover kind (air, surface, amphibious, swimming; `:101-104`), plus a cloak layer and a shield
  layer.
- **Cadence.** Every `THREAT_UPDATE_RATE = FRAMES_PER_SEC/3` frames (`ThreatMap.h:19`), at an offset per team
  (`AllyTeam.cpp:83`). The update is skipped if the previous one is still running (`AllyTeam.cpp:292-316`).
- **Build.** A **full rebuild** off the main thread:
  - `EnqueueUpdate` (`:143`) calls `RunPriorityJob` (`:158`).
  - `Update` (`:657`) fills each layer from `THREAT_BASE` with one drawer per layer, running in parallel (`:609`,
    `:630-632`, `:670-671`).
  - `ApplyDrawers`, then `Apply`, then `SwapBuffers` (`:692-716`). The map is double-buffered, so readers on the main
    thread never see a half-built one.

**What is drawn** for each enemy (`AddEnemyUnit`, `:337`):
- Its position, led by one second of its velocity.
- A disc of its weapon range plus a speed slack, falling off linearly to the edge (`AddEnemyAmphGradient`, `:460`).
- The disc's weight is its power, `dps·√(health + shield)` (`:206-217`; the def's version at `CircuitDef.cpp:623`,
  kernel at `:781-800`).

Power on the grid is **additive**. Two units' discs sum, which is the square-law reading of `√(dps·hp)` per unit summed
(Lanchester linear in strength). Every lookup is O(1):
- `GetThreatAt(pos)` (`:259`);
- `GetThreatAt(unit, pos)` per layer (`:268`);
- `GetUnitPower` (`:288`).

**The influence map** (`terrain/InfluenceMap.cpp`):
- 4× coarser than the threat map (`:37-38`).
- `influence = ally − enemy` (`:151-153`).
- Enemies are drawn on a worker thread (`Update`, `:121`). Allies are drawn on the main thread in `Apply` (`:134`), from
  `UpdateFriendlyUnits`, which reads every friendly at most once a frame (`AllyTeam.cpp:149-173`).
- Armed mobiles are drawn as power with a linear falloff (`AddMobileArmed`, `:268`).
- Read through the getters at `:199-224`.

It answers "whose ground is this" in one read. Merging (`SquadTask::IsMergeSafe`, `:165`) and builder safety
(`BuilderManager.cpp`, `MakeBuilderTask`) read it.

**Enemy groups** (`EnemyManager::KMeansIteration`, `:470-581`):
- Enemies are clustered by k-means, with `K = min(32, 1+√n)`.
- **One iteration per update, warm-started from the previous means**. Groups drift with the enemy instead of being
  rebuilt.
- Each group carries the sum of its members' influence (`:551-553`), a cost-weighted "how much for how little" metric
  (`:572`), and the indices of the weakest, second-strongest and strongest groups (`:577-581`).

The attack reads groups, not units (§3).

**Grid against pairwise.**
- Every BARb question "how dangerous is it there" is one array read. The work is O(enemies × disc area) once every
  1/3 s, off the main thread.
- Anarvā keeps no grid: `core-rs/src/world.rs:2` says "No threat grid: risk is computed from this memory when a decision
  asks for it". So every question is a walk over the enemy list.
  - `hunt` builds `armed` per raider over all enemies (`army.rs:1330ff`).
  - `raid_party` weighs what meets the party at each tick's place on the walk (`army.rs:1580ff`).
  - `world.rs:303-366` builds ad-hoc hash grids per call.
- Cost: questions × enemies, per decision, per tick.

A grid built once per period, from our own facts (range, speed, `force_of`'s dps against our mix, health), would turn
each of those into lookups. Our square law needs `√(dps·hp)`-like additivity, or a `(Σdps, Σhp)` pair per cell, to stay
exact. BARb's single scalar loses the dps/hp split; we would keep two layers.

---

## 3. Military: attack, group size, gathering, raids, order modes

**Roles become tasks** (`MilitaryManager::DefaultMakeTask`, `:1636`). A finished unit goes to the idle task. Its role
picks the task:
- **Raid.** The raider joins a guard task that wants it, or a raid squad, or makes a new
  `TaskF::Defend(RAID, raid.min)`.
- **Riot / attack (default).** `TaskF::Defend(ATTACK, max(minAttackers, enemyMgr->GetPreMaxGroupThreat()))`.

**Group size is a power to reach, not a head count.** The gathering (`DefendTask`) promotes itself into an Attack task
when its summed power reaches the second-strongest enemy group's influence (`GetPreMaxGroupThreat`), or when an attack
task of the same kind already exists, re-assigning all its units (`DefendTask.cpp`, `Update`, every 32 updates).
Otherwise it tries to merge with a nearby squad. While gathering:
- it sends `CmdFightTo` to a radial spot near the gather point (`Start`);
- it hunts only enemies with our defending influence on them, where its power beats the threat map there (×4 near
  base), skipping enemies already bound to more than 2 tasks (`FindTarget`).

**The squad** (`task/fighter/SquadTask.cpp`):
- **Leader** (`FindLeader`, `:131`): the unit with the smallest movement area. The squad also tracks its lowest speed
  and longest range.
- **Merge** (`CheckMergeTask`, `:172`; every 32 updates, `:220`):
  - with the nearest stronger squad of the same type;
  - within the distance the slowest unit covers in a travel time;
  - only if the straight line between them is safe on the threat map (`QueryLineMap`);
  - only if influence at the leader ≥ 0 (`IsMergeSafe`, `:165`).
- **Regroup** (`IsMustRegroup`, `:228`; every 16 updates):
  - when not engaged and safe, units farther than `max(64·n, highestRange)` from the unit nearest the leader are sent
    back;
  - a unit away more than 60 s is dropped as stuck (`:273-291`).
- **One path for the whole squad** (`ActivePath`, `:333`), from the leader's async query.

**The attack target** (`AttackTask::FindTarget`, `:238`):
- Iterates the **k-means groups**, not units.
- Skips a group whose influence the squad's power can't beat (`:270`), and lowers the rank of groups we overpower 8:1
  (`:264`).
- Picks the enemy minimising `vagueMetric · dist²` (`:319`).

`AttackTask::Update` (`:119`) then does one of:
- **engage** in range, if the hit test passes (`SquadTask::GetHitTest`, `:340`, line of sight and elevation over
  sectors);
- otherwise, if the last query is done (`IsQueryReady`), **one async `PathSingle` query** with threat as cost
  (`:203-216`);
- with no target, the front (a multi-target query), then home.

`RemoveAssignee` aborts the attack below a minimum power.

**Raids** (`task/fighter/RaidTask.cpp`):
- `FindTarget` (`:246`) is one pass over enemies. It skips:
  - enemies already bound to more than one task (`:282`);
  - enemies whose spot's threat is at or above the squad's power (`:301-303`);
  - fast enemies running away (`:305-307`).
- It prefers builders and commanders within sight plus range, else the highest power (`:349-364`).
- With nothing in reach, it collects the candidates and runs **one multi-target threat-cost path query** (`:204-218`).
  The pathfinder picks the cheapest one to reach.
- Fallback when threatened: a scout position (`FallbackRaid`, `:400`).

**Binding.** `FighterTask::SetTarget` calls `BindTask`/`UnbindTask`, so each enemy knows how many tasks hunt it. Two
squads don't chase one raider, and the question "is someone on it" is one read.

**Order modes** (`unit/CircuitUnit.cpp`):
- **Attack.** A move to a standoff point, then a shift-queued attack, then a shift-queued Fight (`:480-545`). The unit
  keeps fighting after the target dies without a new decision.
- **Gather.** A plain move (`:552`). **Merge and defend.** `CmdFightTo`, so units shoot on the way.
- **Patrol.** Patrol, retreat (`RetreatTask.cpp:279`) and static repair use `CmdPatrolTo`.
- **Wait.** `CmdWait` (`:399`) is used by builders when energy is empty (`BuilderTask.cpp:518`, `RecruitTask.cpp:77`,
  `RepairTask.cpp:66`), so the engine holds the job instead of the AI re-deciding.
- **Hold position.** Artillery holds position (`ArtilleryTask.cpp:49`). A stuck unit is set to roam.
- **Commander D-gun.** Sent with ALT|CONTROL options (`:165-167`).
- **Wanted speed.** `CmdWantedSpeed` is a no-op (`:317`): there is no speed matching, only the leader-paced path and
  regrouping.
- **Timeouts.** Every command carries a timeout frame.

---

## 4. Economy and builders

**When a builder decides.** Only when idle (§1). `CBuilderManager::DefaultMakeTask` (`:938-996`) runs in four steps:
1. If the builder is armed and a target is in reach, it fights (`TaskB::Combat`).
2. It looks for its **cost-map query**: a Dijkstra-like flood from the builder over the threat-weighted path map, run on
   a worker thread (`CreateCostMapQuery`, `:958`). If last time's flood is still running, the builder returns nothing
   and waits.
3. It launches a fresh flood for next time.
4. On the first call it gives the builder `Wait(1 s)`.

So **a builder's decision always reads a flood computed in the background**. Every candidate's travel cost is one read,
`query->GetCostAt(pos)`.

**The next build** (`MakeBuilderTask`, `:1275-1400`):
- `EconomyManager::MakeEconomyTasks` (`:1024`) may add tasks to the shared pool, at most once a second per metal cluster
  (`:1033-1038`).
- Then **one scan of the pool**. Each candidate costs `travel · 1/(priority+1)²`, and the cheapest wins. Candidates are
  skipped when:
  - they can't be reached;
  - their spot is threatened beyond the builder's power and enemy influence holds it;
  - the economy is "not ready" (metal produced < used, or stalling) and the candidate isn't urgent.
- A job farther than build range must be one the builder can still help finish before it is done (`:1373-1380`).
- With nothing in the pool, the builder makes a new task at its position (`CreateBuilderTask`, `:1402`).

The structure is a **task pool shared by all builders, filled by the economy and read by each idle builder**. Two
builders don't plan the same extractor: a task records its assignees, and `CanAssignTo` limits them.

**Extractors and converters** (`UpdateMetalTasks`, `:1049-1192`):
- **Energy stalling** gives energy tasks (`UpdateEnergyTasks`, `:1283`).
- **Extractor upgrades** go to the spot nearest the builder whose current extractor makes less than an available better
  one (`GetSpotToUpgrade`).
- **New extractors**, when there are fewer extractor tasks than a cap. The spot must be:
  - open to the ally team;
  - not in an allied zone;
  - safely reachable;
  - buildable.
- **Converters**, when energy is full and metal is not.

The converter-vs-extractor choice is a fixed order with storage-full gates. The commented-out comparison at
`:1178-1180` (converter metal per cost against a spot's) was the one value-based test, and it is off.

**Expansion order** (`MetalManager::GetSpotToDo`, `resource/MetalManager.cpp:398-423`): spots are grouped into
**clusters**, and the clusters form a graph (`ClusterGraph`, filtered by threat into `filteredGraph`). From the cluster
nearest the builder, a **shortest-path search over the cluster graph** (lemon `ShortPath`) stops at the first cluster
with a spot that passes the predicate. The spot taken is the one in that cluster nearest the builder. The search runs
over clusters, not spots.

**The lab** (`FactoryManager::DefaultMakeTask`, `:1433`; `CreateFactoryTask`, `:1457-1491`):
- an existing recruit task the lab can take, else build power if builders are short;
- else `Wait(3 s)` when the economy is not ready;
- else fire power (`UpdateFirePower`, `:1074`), chosen from `factory.json` probabilities blended with `response.json`
  (`:1695-1706`), with a `Wait` when there is nothing to make.

The lab is idle-driven and asks again only after a `Wait` expires. The choice itself is table-driven; we do not take
that.

---

## 5. Unit micro

All of it is event-driven.
- **On damage** (`FighterTask::OnUnitDamaged`, `:103-155`):
  - force an update;
  - ask for repair (heavies);
  - retreat if health is below the retreat share, or if the attacker is out of sight or out of range, or if the threat
    at the unit is more than twice its power.
  - Otherwise the unit is marked a "coward" that retreats at its next idle (`OnUnitIdle`).
- **Retreat** (`RetreatTask::Start`, `:108`):
  - a threat-cost path to the nearest haven or repairer;
  - a repair task is enqueued for builders (`:92`);
  - done at nearly full health;
  - patrol near the haven meanwhile (`:279`).
- **Engagement geometry** (`SquadTask::Attack`, `:421-470`): units take places on an arc around the target, in rows by
  range, so the longest-ranged stand back. Orders are re-sent only when the target or its tile changed (`:457-459`).
- **Kiting and dodging.** There is no per-shot kiting or projectile dodging in upstream. The standoff move plus
  queued Fight is as fine as it goes.

---

## 6. Path queries: how BARb keeps them cheap

- **Asynchronous by construction** (`terrain/path/PathFinder.cpp`):
  - `RunQuery` (`:336-353`) sends a query (single, multi, wide, cost map) to `RunParallelJob` (`:555`, `:579`, `:603`,
    `:621`).
  - Each worker thread has its own MicroPather (`:61-65`).
  - The result comes back through the finish queue.
- **One outstanding query per unit per task.** `IUnitTask::pathQueries` (`task/UnitTask.h:100`) maps a unit to its
  query. `IsQueryReady` (`UnitTask.cpp:152-157`) returns false while it runs, and the task doesn't send another.
- **Squads share one path** (`SquadTask::ActivePath`, `:333`). Builders keep one cost flood each and reuse it for every
  candidate (§4).
- **Many targets, one query.** `PathMulti` (`FindBestPath`, `:663`) finds the cheapest of N goals in one search.
  `PathWide` serves the front (`TerrainManager.cpp:1491`).
- **Coarse grid.** Paths run on the threat map's squares (`squareSize = convertStoP`, `:55-56`), not the engine's
  8-elmo squares.
  - The move cost per square is double-buffered and rebuilt only on area-user changes (`UpdateAreaUsers`, `:138-185`:
    structures and reserved build sites block squares).
  - The threat cost is read live from the threat array (`GetThreatFun`, `:471-518`).
- **Path stepping** (`MoveAction`) sends at most one order a second per unit, three waypoints at a time.

Against ours:
- We call the engine's pathfinder synchronously (`Game::path_length` and `path_points`, `core-rs/src/game.rs:1221`,
  `:1250`).
- We cache by route (`route_cache`, trimmed in `army_start`, `army.rs:2898-2904`), and walk on our own ground fields
  (`brain/ground.rs:697`, `brain/start.rs:961-1135`).
- No query is shared by a group, and none answers "which of these N is cheapest" in one search.
- Threat is not a path cost, because there is no grid (§2).

---

## 7. Watched in memory: what the stock DLL asks and decides (2026-12-09)

Since 3bc92d6 the in-memory world (`core-rs/src/play.rs`, `examples/play.rs --barb <dir>`) hosts BARb's own stock DLL
(`AI/Skirmish/BARb/stable` of engine recoil_2026.09.03) as the opponent, with no engine. Every question it asks goes to
the world, and an unanswered one is counted (`BARb unanswered (top)` at the end of the run). These are its reads and its
choices as seen there. Each was checked against the upstream source (f4a6ca3a) or a real game.

**Its start: it doesn't pick one.** Stock BARb's `CanChooseStartPos` is false. In a real game BAR's
`game_initial_spawn.lua` places it at game start with `GuessStartSpot` (`common/lib_startpoint_guesser.lua` `GuessOne`):
the free metal spot in its box nearest the most others. The world now does the same (`World::guess_start`), and it lands
where the engine put the real BARb in v1a28 (6899, 684). A player picks a start from what the map gives; BARb takes the
gadget's guess.

**Its map: it reads what BAR's gadgets publish, not the ground.**
- *Extractor spots* come from the game rules BAR's spot finder sets (`api_resource_spot_finder.lua` `setMexGameRules`:
  `mex_count`, `mex_x/y/z/metal<i>`; read in `MetalManager.cpp:145-205`). Without them it falls back to its own analysis
  of the metal map (`AnalyzeMap`, which needs `Map_getMaxResource`). Until the world answered them, the in-memory BARb
  held 8 extractors at 18:00, while the real one in v1a28 held 22 at 17:00.
- *Start boxes* come from Zero-K rules (`startbox_max_n`, `start_box_id`), unset in BAR, so it falls back to the setup
  script's rectangles.
- *Sight* comes from the engine's grids, which it reads whole: `Map_getLosMap`, `getRadarMap`, `getSonarMap` and the
  mip levels (BAR `gamedata/modrules.lua`: los 3, air 4, radar 2). Left unanswered, it read an empty grid as full size
  and crashed at about 5:00.
- It asks for Zero-K's overdrive rules every economy step (`OD_energyIncome`, `OD_energyChange`, `extraMetalPull`,
  `extraEnergyPull`): about 2,000 asks in 12 minutes for params BAR never sets. Its economy code was written for
  another game.
- Its heaviest question by far is `Unit_isNeutral`: 1.09 million asks in a 28-minute game (the first full run, before it was
  answered), followed by `getFriendlyUnitsIn` (151,100) and `Unit_getCaptureProgress` (114,338). It asks the same
  thing of the same units again and again, which Anarvā's own rules call querytardation.

**Its opening lab is a weighted die.** `CFactoryData::GetFactoryToBuild` (`unit/FactoryData.cpp:86-105`) scores each
factory `rand()·lenOffset + minOffset + importance·(map share + speed share)` and takes the best. The same game can
open bots (v1a28, real) or aircraft (barb3, memory: an air plant at once, Shadows and air constructors; we shot down 36
air constructors by 20:00 and it ended with no extractor alive). A player chooses the lab from what they see of the map
and the enemy; BARb rolls for it. Any one game against it measures that roll as much as us, so memory games against it
run in sets.

**Its game is not reproducible.** The DLL's `rand()` and its worker threads make two runs from the same tape differ. The
same holds in real games.

---

## What Anarvā should adopt (as structure, not as numbers)

Ranked by how much querytardation and per-tick work each removes. No number comes with them: every cadence, radius and
weight is derived from our facts, as now.

1. **A threat/force grid rebuilt once per period, read O(1).**
   - BARb: `ThreatMap::Update` / `SwapBuffers` (`ThreatMap.cpp:657-716`), `AddEnemyAmphGradient` (`:460`),
     `GetThreatAt` (`:259-288`). Build cadence: `AllyTeam.cpp:292-316`.
   - Replaces the per-decision walks over `world.enemies`:
     - `hunt`'s `armed` list (`army.rs:1330ff`) and its `wins` closure (`:1391-1404`);
     - `raid_party`'s weighing at each walk tick (`army.rs:1580ff`);
     - the per-call hash grids in `world.rs:303-366`.
   - Ours would keep two layers, Σdps and Σhp per cell (so `force_of`, `army.rs:487`, stays a square-law comparison),
     drawn from range + speed × the period. `world.rs:2`'s "no threat grid" is the decision to revisit.
2. **Decisions held as tasks, re-weighed only on their events.**
   - BARb: the task lifetime plus `IdleTask::Update` (`IdleTask.cpp:50-64`), `BindTask` (`FighterTask` `SetTarget`), and
     `ForceUpdate` on sudden threat or damage (`CircuitAI.cpp:1256-1277`, `FighterTask::OnUnitDamaged`).
   - Replaces `hunt`'s re-weighing of every raider every tick (`army.rs:1209-1470`, from `army_start` `:2927`). A hunt
     bound to a raider is weighed when it is made, then only when its raider is first seen again, its hunters take
     damage or die, or the raider crosses back (the end reasons already logged at `:1227-1239`).
3. **Work per frame as a slice of a list.**
   - BARb: `TaskModule::Update` (`TaskModule.cpp:129-143`), `UpdateActions` (`CircuitAI.cpp:1670-1676`),
     `UpdateEnemyDatas` (`EnemyManager.cpp:111-126`).
   - Replaces `army_loop`'s pass share (`army.rs:2941ff`, `army_share`) and the pick queue (`econ.rs:4767`
     `pick_next`).
   - Each list visits `len / period` items a frame, which is our "by count" rule (CLAUDE.md §3) with a bound that holds
     by construction.
4. **Enemy groups kept incrementally** (one warm-started k-means step a period, each group with its summed force).
   - BARb: `EnemyManager::KMeansIteration` (`EnemyManager.cpp:470-581`), read by `AttackTask::FindTarget` (`:238-319`).
   - Replaces the attack's per-target valuation in `army_loop` (`army.rs:2941ff`, the `army.attack` / `army.raiders`
     passes) and their army's force read in `our_force_met` / `force_ctx` (`army.rs:835`, `:1041`). The attack would
     weigh tens of groups, not every unit at every building.
5. **One background cost flood per builder, reused for every candidate.**
   - BARb: `CreateCostMapQuery` / `GetCostAt` (`BuilderManager.cpp:951-960`, `:1349`).
   - Replaces per-candidate walks in `jobs_of` (`econ.rs:2310`) and `walk_len` / `walks_from` (`start.rs:847`, `:961`).
   - Kept until the builder moves off its source square or a building lands on the field (our `ground_seen` reason).
6. **One path for a group, and many-goal queries.**
   - BARb: `SquadTask::ActivePath` (`SquadTask.cpp:333`), `PathMulti` (`PathFinder.cpp:563`, `:663`), `IsQueryReady`
     (`UnitTask.cpp:152-157`).
   - Replaces per-member routes in `route_cache` (`army.rs:2898-2904`) and the per-target walks in `raid_party`.
   - One outstanding query per unit or group, never asked again while it runs.
7. **Orders that carry their own follow-up and expiry.**
   - BARb: Attack = standoff move + queued attack + queued Fight (`CircuitUnit.cpp:480-545`); a timeout on every command;
     `CmdWait` while energy is empty (`BuilderTask.cpp:518`); re-issue only on target or tile change
     (`SquadTask.cpp:457-459`).
   - Replaces the order watch's per-order tracking in `on_frame_in` (`mod.rs:1659-1720`) and the re-sent hunt orders
     (`hunt_at`, `army.rs:41-42`).
8. **Extractor expansion as a search over spot clusters.**
   - BARb: `MetalManager::GetSpotToDo` over the threat-filtered `ClusterGraph` (`MetalManager.cpp:398-423`).
   - Replaces scoring every spot for every builder in `jobs_of` (`econ.rs:2310`).
   - The cluster graph is static map fact, read once. The threat filter would come from item 1's grid.

**Not to adopt:**
- the factory's probability tables (`factory.json`, `response.json`, `FactoryManager.cpp:1695-1706`);
- the fixed converter-after-extractor order (`EconomyManager.cpp:1164-1182`);
- the `1/(priority+1)²` weight (`BuilderManager.cpp:1366`);
- every literal in the configs.

These are the decisions our rules already compute from value.
