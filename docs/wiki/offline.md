# Offline: the AI without the game

[Back to the tree](index.md)

Asked by Vritrasura108 (2026-12-03): how does the offline simulator work, and does it use a BAR process?

**No BAR process runs.** No `spring.exe`, no `spring-headless.exe`, no Lua, no map loaded. Each offline tool is a plain
Rust program (`core-rs/examples/`). It links the same library the game loads as the AI's DLL, so the code it runs is
the AI's own code, not a copy. What replaces the game is a **record of an earlier game**. That game did need BAR once:
a harness game (`tools/swing.py`, `tools/run_match.py`) writes the record as it plays. After that, the record can be
replayed as often as needed, in seconds to minutes, on any machine.

```mermaid
flowchart LR
    G["One real game (spring-headless, once)"] --> TAPE["tape_N.txt: every event, question, answer"]
    G --> LOG["infolog.txt: the AI's log lines, [ANV-SIM] states"]
    G --> TRUTH["LuaUI/Config/live_series.txt: the harness truth"]
    TAPE --> DEC["decide: the whole brain again"]
    LOG --> SIM["sim_check: the economy model"]
    TRUTH --> SIM
    TAPE --> GC["ground_check: the ground model"]
    DEC --> PERF["perf_check.py: time and questions"]
```

There are two simulators, at two depths.

## 1. `sim_check`: the economy model

`core-rs/src/brain/sim.rs` is a model of our economy that the AI runs live. It is what a player does in their head
("start the lab now and energy runs dry in 20 s"). It plays the economy forward second by second by the engine's
rules:

- A job starts when its builder reaches the site, and draws build power × cost / build time.
- A shortage is shared in turns, not given to the oldest: the income comes in a lump each half second (the slow update), and frame after frame every builder that can pay a whole step takes one, in creation order, until the lump is gone (Recoil `CUnit::AddBuildPower`, a whole step or none; v1a42 0:25-0:55, the store empty with one producer: the commander got 18% of its steps and the Vehicle Plant 19%, where oldest-first gave the commander all and forecast its extractor in 17 s; it took 33); the upkeep is cut by its share, and an extractor's unpaid upkeep costs its metal (`CUnit::SlowUpdate`).
- A finished producer adds its income, and a finished lab starts producing.
- Converters run above the team's converter level (`mmLevel`). The stores cap; a finished building adds its storage.

Every 5 game seconds the live AI logs the state it modelled from as an `[ANV-SIM]` line. Offline,
`examples/sim_check.rs` reads those lines from the game's `infolog.txt`. It runs each state forward through
`sim::State::run`, the function the AI calls, and sets the forecast against what the stores really did. Those stores
come from `live_series.txt`, which the harness widget sampled during the game.

So `sim_check` tests one model, the economy, against the truth. It answers "is the forecast right?" for every logged
game, before any new game is played. Example: reading the converter level cut the energy error from 901 to 249 on rs122
without a game.

```
cd core-rs
cargo run --release --example sim_check -- ../runs/rs124/g00 30
```

## 2. `decide`: the whole AI, decided again (the decision tape)

The AI knows the game only through two channels:

- the engine's **events** (unit created, finished, destroyed, enemy seen, the update tick);
- its **questions** to the engine, through the callback table (`Unit_getPos`, `Economy_getCurrent`, a path length, a
  build site...).

The AI has no other input. When a harness game runs with `ANV_TAPE` set, `core-rs/src/tape.rs` records both channels
to `runs/<run>/g00/tape_<team>.txt`:

- `F <frame>`: a new update.
- `E ...`: an event, as the engine gave it.
- `D <i> <question>`: question number i, the first time it is asked.
- `K <i> <n> <answer>`: an answer, written only when it changed.
- `T <callback> <calls> <ns>`: how long the engine took to answer.

Offline, `examples/decide.rs` does what the engine did, from the record:

1. `tape::open_replay` loads the tape and builds a callback table whose every function answers from the tape instead
   of from an engine.
2. `engine::start` creates the AI (`Game` plus `Brain`) on that table, the same way the DLL starts in BAR.
3. For each recorded update, `engine::dispatch` hands the brain the recorded events. The brain runs its full update:
   scouting, builders, the order search, the army, the lab. Every question it asks is answered from the tape.
4. Its orders go nowhere: there is no world to move. Its log lines are collected and printed, as they would appear in
   the infolog.

With unchanged code the brain asks the same questions, gets the same answers and decides the same, so the replay gives
the game's log back line for line. `--check` compares it with the infolog and reports the first line that differs.

With changed code you see what the new code would have decided in that same situation, in seconds. The limits:

- **Valid up to the first changed order.** After that the real game went on without the new orders, so later decisions
  are read against what really happened, not against what would have.
- **Questions the game never asked have no recorded answer.** The replay gives a neutral one (a path's straight line,
  0 for a number), counts it, and lists every such miss at the end. A decision resting on a miss is a guess.
- **It is not a simulation of the battle.** Units don't move, shots don't fly, BARb doesn't react. `decide` checks
  decisions and cost. A fight's outcome needs a game.

```
cd core-rs
cargo run --release --example decide -- ../runs/rs275/g00 --check                         # does it reproduce the game?
cargo run --release --example decide -- ../runs/rs275/g00 --to 3:00 --grep ANV-ORDER     # what would this code decide?
```

`decide` also counts every question per game minute, including those asked again for the same answer
(`[ANV-ASK]`, `[ANV-ASK-AGAIN]`). Because the tape holds the engine's measured answer time (`T` lines), a replayed
update costs about what the live one did. `tools/perf_check.py` runs on top of that. It fails on any frame over 33 ms,
any fixed fact asked twice, or questions growing faster than the units in use. It must pass before every install, and
it needs no game either.

## 3. `ground_check`: the ground model

`examples/ground_check.rs` answers every walk a game asked the engine (the path length) with our own ground model
(`src/brain/ground.rs`), and puts the two side by side. `--at x,z` prints the slope around a point and whether each
commander's move type stands there; `--route` sets our walk courses against the engine's waypoints. Like the others, it
reads only the tape.

## 4. `play`: whole games in memory, against ourselves

`examples/play.rs` plays a game with no engine: the real brain, one per team, behind the world model
`src/play.rs`. The tape gives the fixed facts (defs, the map, the spots, the setup); the world plays out the rest by
the engine's rules: the economy (make, upkeep, wind, extraction, converters, stores), building in build-power steps,
labs, straight-line walking, guard and repair, sight and radar, and combat from each weapon's damage, salvo and reload.
It writes the record a real game writes (`runs/sim/<name>/g00/infolog.txt`, team 1 in `infolog_t1.txt`, a per-minute
summary in `play.txt`, and the tape game's start script as `script.txt`, whose map name sets the same-map winners), so `check_game`, `vs_winners`, `swing` and `overview` read it unchanged. Once a minute it writes
the harness's truth line for both teams (`[HARNESS] stats f=.. team=.. army_m= static_m= m_inc= e_inc= m=cur/store
e=cur/store`), as the engine's widget does, so `sim_check` sets the economy forecast against the world's truth too.
Alliances follow the tape's setup script (`allyteam=` per `[teamN]`, `World::ally`): allies share sight, read each other
through `getFriendlyUnits` and as their own allyteam, and each sees the starts sent before its own (`Anv_allyStarts`,
answered from the world's starts: answered empty, both allies of the 2v1 chose (1958,1378) and the second's plant order
sat refused 8.6 min, sim m2v1a). A side is out when none of its teams has a commander, and the winners are every team of
the sides left (`World::alive_sides`). At an empty energy or metal store (metal since 2026-12-12, sim rd15b) who is paid follows the engine's slow-update cycle
(`World::cycle_paid`: `n/15+1` units a frame in creation order, make and upkeep half a second all or none, builders a
step a frame all or none).
The game ends as every real game is set up (`deathmode=com`, `tools/run_match.py`): once a second the world counts
the teams with a commander alive (`customParams.iscommander`, `World::alive_teams`), and when one is out it writes
the harness's `[HARNESS] decided ... dead=true`, `final` and `RESULT winners=` lines and stops (`game over at m:ss`
in `play.txt`), so `swing` and `batch` read a self-play result as a real one. Before 2026-12-06 the world never
ended: self114's copy lost its commander at 25:23 and its builders stood idle to 30:00, which `check_game` read as
FROZEN. 8 game minutes of
self-play take ~20 s (self09). With no engine in the loop every millisecond in `[ANV-TIME]` is the AI's or the
world's: self06's first minute spent 19 s in the world's site search for 3 Floating Converters on a map with no water
(fixed: the deepest point read once, the offset rings kept per radius), and 1.4 s before frame 0 on fields for move
types no unit of either commander's build tree has (`pieces_ahead` now walks only the two trees). Since 2026-12-10 it also makes the commander's fields to where its extractor stands on each spot from the chosen start (`mex_stand`, the patch's edge nearest it): left to the first look they were 80 fields on frame 1 (v1a42: `walk_field=7/91`, the frame 34 ms replayed -> 27).

**On events** (2026-12-07): the world does not step frames. `Play::advance_to` integrates each span's constant flows
(stores, builds, reclaims) at once and stops at the next event: a store at empty, full or the converters' level, a build
or reclaim done, a walk's arrival (a walk is planned whole at its order, `Trip`, a leg per ground square), a reload, an
enemy able to come into reach (`calm`), an order arriving, a sight redraw. The driver calls a brain only at
`Brain::due`. The update of frame f reads the world as f-1 left it, then the world steps to f and tells its events; a
builder's first step is paid on its start frame (`start_build`). Against the per-frame world it replaced (vs113 tape):
the same to the frame until the first fight. `ANV_EVERY=1` gives every frame an update, to check that the jumps skip
only updates that do nothing; the `stops:` line counts what stopped each jump.

`tools/play_check.py <sim g00>` sets the world against the engine: each build paired with the same one in the game
the tape came from. solo01 against e2e003: the lab at 20 s against 22 s, the first extractor 70 against 68, the first
Constructor Bot 72 against 73, the first Tick 81 against 82; after that the games part (no enemy in solo01).

What self-play found in the world itself (self01, 2026-12-03), each fixed in `play.rs`:
- a walk that ended 0.0006 short of its reach never arrived (the Cortex commander stood 9 minutes at its first
  Solar): a unit within one step of its reach is there;
- Shipyards, Decades and Tidals went up on a map with no water: a site now needs the water its def asks for
  (`getMinWaterDepth`), and the rest stands on land unless it floats.

Units walk at the engine's ground speed (uphill slope, water depth, terrain type: `ground::speed_mod`, the same the
brain's walk fields cost by, for tanks, bots, hovercraft and ships; checked by `tools/parity.py`).
Still unmodelled (features and their reclaim, pathing round the ground, terrain under fire, the commander's death blast):
[SCRIPT_SIGHT.md](../../SCRIPT_SIGHT.md).

### Against BARb's own DLL (`--barb`)

`play` can load BARb's real `SkirmishAI.dll` as the other team (`core-rs/src/host.rs`): the same callback table the
engine hands an AI, answered from the tape and the world model, with the data dirs, files, mod names and options
answered by hand. BARb reads its configs from the game archive; `tools/game_files.py` extracts them from BAR's rapid
store into `runs/game_files`. BARb asks every def fact of all ~574 defs, so tapes from 2026-12-09 read them all at load
(`read_defs`; skipped where the engine leaves a callback unset, as recoil_2026.09.03 does `WeaponDef_isSoundTrigger`,
which killed v1a28's first try). Older tapes lack them and BARb's init fails on them.

## What still needs a game

- Recording a tape in the first place (one harness game).
- What the world model leaves out (above): pathing under traffic, features, BARb's own reactions (self-play plays
  ourselves, not BARb).
- `tools/firing_range.py` and the replay analyzer (`tools/run_replay.py`, `tools/replay_deep.py`). These do launch
  `spring-headless`, because they measure the engine itself or play back a human's replay.

Each minute line of an in-memory game counts the orders `given/same/cut/build-cut` per team (`play::Team::orders`): orders not queued, those the unit was already carrying out (querytardation), those that cut a different order short, and of those a build under way. `ANV_ORDERS=1` lists each order given over another (`[ORD] same=Some(true)` the same again, `Some(false)` a cut). self14 to 8:00: 340/0/178/0 for us; the cuts are army moves to new targets (median 1035 elmos away, 4 of 151 within 128, 6 back to an earlier target), no builder given its own order again and no build cut short. The rescue gave the commander its own move again every 15 frames while it walked to a raided lab (self16 team 1, 10 in minute 3); it now keeps an order under way (`[ANV-RESCUE] ... (under way)`). A member leaving an army post was sent the army's fight it already carried (self20 team 1, Grunt #1190); it is now asked its order once on leaving. self21 to 8:00: no order given again on either team; the one build cut is the commander turning on a Flea that shot it (`[ANV-SAFE]`). self22 showed one more: a constructor leaving a raid by `[ANV-SAFE]` was given the same move each tick of fire (`armck #1091 leave ... to (1378,2392)`, f=7305-7320); an order the unit already carries is no longer given again (self23 to 8:00: none twice).

## Orders given over orders (in-memory games)

Each minute line of an in-memory game counts the orders `given/same/cut/build-cut` per team (`play::Team::orders`): orders not queued, those the unit was already carrying out (querytardation), those that cut a different order short, and of those a build under way. `ANV_ORDERS=1` lists each order given over another (`[ORD] same=Some(true)` the same again, `Some(false)` a cut). self14 to 8:00: 340/0/178/0 for us; the cuts are army moves to new targets (median 1035 elmos away, 4 of 151 within 128, 6 back to an earlier target), no builder given its own order again and no build cut short. The rescue gave the commander its own move again every 15 frames while it walked to a raided lab (self16 team 1, 10 in minute 3); it now keeps an order under way (`[ANV-RESCUE] ... (under way)`). A member leaving an army post was sent the army's fight it already carried (self20 team 1, Grunt #1190); it is now asked its order once on leaving. self21 to 8:00: no order given again on either team; the one build cut is the commander turning on a Flea that shot it (`[ANV-SAFE]`). self22 showed one more: a constructor leaving a raid by `[ANV-SAFE]` was given the same move each tick of fire (`armck #1091 leave ... to (1378,2392)`, f=7305-7320); an order the unit already carries is no longer given again (self23 to 8:00: none twice).

**The first second.** The engine writes income, use and pull at its team update; none has run at f=1, so it reports no
income then. The world model publishes nothing before the first whole second, and each second's figures are per second
over the frames they hold. Publishing frame 0 as the second (1.0 energy) opened every memory game on other figures than
the engine's (chk208 against m2v1e).

**The commander's warp-in.** BAR's `game_initial_spawn` creates the start commander stunned: paralyze damage at its
health plus 0.075 of it, which the engine takes off at health / `paralyzeDeclineRate` (40) a second, and the gadget
clears it at `Game.spawnWarpInFrame` (3 x gameSpeed): 3 s. A stunned unit neither carries out its orders nor makes
(Recoil `CUnit::SlowUpdate` returns first). The world model holds the commander the same (`Unit::stun`): its first
build began at f=32 in memory where the engine's began at f=106-120 (v2a03, vs115), and it made 3 s of metal it never
had (v2a03 team 1 at f=300: 11.6 made, memory 17.9). Now f=90 (m2v1k).
