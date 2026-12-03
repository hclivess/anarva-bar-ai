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
- A shortage slows every job by the same share. Upkeep is paid first.
- A finished producer adds its income, and a finished lab starts producing.
- Converters run above the team's converter level (`mmLevel`). The stores cap.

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

## What still needs a game

- Recording a tape in the first place (one harness game).
- Anything that depends on what the world does after our orders: fights, BARb's reactions, pathing under traffic.
- `tools/firing_range.py` and the replay analyzer (`tools/run_replay.py`, `tools/replay_deep.py`). These do launch
  `spring-headless`, because they measure the engine itself or play back a human's replay.
