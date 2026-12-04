# Anarvā — a new AI and a data lab for Beyond All Reason

Two things in one repository:

- **A new AI.** It decides everything from the live game: values computed from unit facts and measured
  state, with no dice and no hand-picked constants. It is written in Rust (`core-rs/`) and talks to the engine
  directly; no BARb, CircuitAI or AngelScript code is left in it.
- **A BAR data lab.** Hundreds of top-player replays are played back headless and stored in one SQLite database:
  economy by minute, every unit built with time and place, kills by attacker and victim, commander tracks. The
  figures below come from it, and so does every claim the AI's decisions rest on (see [Replay study](#replay-study)).

## What "Anarvā" means

*Anarvā* comes from the Sanskrit *anarvan*: unrestrained, boundless, irresistible. In the Bhāgavata
Purāṇa (6.10), Anarvā is one of the generals who served under Vṛtrāsura, among the asura commanders
(with Namuci, Śambara, Puloma and others) who led his armies against Indra's devas. The name is the
design. BARb plays by arbitrary constraints: hand-tuned cutoffs, fixed timers, dice rolls, a build order
from a table. Anarvā removes them. Every choice is argued from the situation in front of it.

## Status

![What 1v1 winners have by each minute, and where Anarvā stands](docs/replay_research.gif)

*1v1 winners from top-player replays (blue: median, band: middle half) against one Anarvā game versus BARb hard
(orange). Regenerate with `python tools/viz_replays.py --game runs/<batch>/gNN`.*

**Anarvā does not beat BARb yet.** It has not won a full-length 1v1 against BARb hard. The best three-game set so far
(Canis River, Armada against Cortex, 2026-11-26) traded 1.04 / 0.89 / 0.91 damage dealt per damage taken and kept the
commander alive in two, but lost on points: BARb's buildings stood at ~30k against ours at ~1.5k.

**Where it stood against the 1v1 winners** (2026-11-26, before the Rust core):
- **Fights:** about even now (trade 0.6–1.2, from 0.3–0.85). Units fire at what is in reach, fights are priced by the
  square law, and the army holds a position between fights (see *Armies* below).
- **The first six minutes:** about half the winners' income (~10 against 19 metal/s at 4:00) and a fraction of their
  army (5–17 combat units at 6:00 against 14–22).
- **Extractors:** 12–19 lost per game against the winners' ~2 by minute 12. Enemy buildings were never valued as ours
  are, so the army rarely hits BARb's economy (issue #107).

**Latest game** (rs106, Comet Catcher Remake 1.8, Armada against Cortex, 2026-11-30): at 13:00 metal income
50.7/s against BARb's 45.8, army 3,782 metal against 4,660, buildings 5,852 against 10,481. The army held at home: it
put BARb's army at ~21,000 metal against 4,660 real. Each change and its games are in [PROGRESS.md](PROGRESS.md); what
helped and what didn't is in [CLAUDE.md](CLAUDE.md).

**Now: developed in memory** (owner, 2026-12-03/04: no real games, one real game per 50 in memory). The real brain
plays itself behind a world model (*play* under Tools), 8 game minutes in ~20 s. Latest (self09, All That Glitters,
Armada mirror, 2026-12-04) against the 110 1v1 winners at 4:00: metal income 11.1/s against their median 19.1, energy
126 against 220, army 390 against 602; at 5:00 the army is level (810 against 817). The top gap is the opening: the
lab at 0:20 on 30 energy/s, where the winners make 3 extractors and 3 energy first and the lab at 1:03.

**Goal:** first 100% of 1v1 games against BARb hard, then one Anarvā against six BARbs on every map type.

## Watching a game live

![The live page for rs124 on Hooked: score, battlefield, economy, every decision and the minute-by-minute checks](docs/live_page.gif)

*`python tools/live.py`, then <http://localhost:8790> (`?run=<run>` for a finished game; the newest run by default). It
reads the game's log and the harness files and refreshes every 5 s; the game is never touched. Recorded from rs124
(Hooked 1.1.1, Anarvā as Armada against BARb hard as Cortex, lost at 15:11). Regenerate with
`python tools/make_live_gif.py --run <run>`.*

The page shows, for both sides:

| Section | What it shows | From |
|---|---|---|
| Score | clock, metal income, army, buildings, metal killed, our guess of BARb's army against the truth | `[HARNESS] stats`, the army's estimate |
| Battlefield | the ground, every unit (building, unit, under construction), start box, chosen and assumed starts, scout targets, retreats, the army's last stance | `live_map.txt`, `live_units.txt`, `[ANV-START]`, `[ANV-SCOUT]`, `[ANV-SAFE]` |
| Units on the field | every kind each side has, by role (commanders, fighters, constructors, labs, towers, buildings); hover a kind and its marks light up on the map while the rest fade | `live_units.txt` |
| Economy | metal and energy income, army, buildings, both stores, every 10 game seconds | `live_series.txt` |
| Decision timeline | what each lab made, what was finished, the builders' choice, the army's action, scouts, retreats | `[ANV-FAC]`, `[ANV]`, `[ANV-PICK]`, `[ANV-ARMY]` |
| Decision charts | the army's inputs (ours, BARb as we thought, BARb real, budget), builders' choices and lab output per minute, compute time per part | `[ANV-ARMY]`, `[ANV-PICK]`, `[ANV-FAC]`, `[ANV-TIME]` |
| Checks | each minute: stall or waste, stores, incomes, extractors, army ratio, movement, trades, idle builders and labs | `[ANV-CHECK]` |

## How Anarvā is developed

Owner's design, 2026-11-26. Since 2026-12-03 every change is judged first in memory: the real brain against itself
behind the world model (`play`, no engine), its record read by the same tools as a real game's, against the same
winners. One real game (with its spectator) is allowed per 50 in-memory games, to check the world model and the brain
against the engine. Phase 1's real-game lanes below run at that rate.

**Judging a change, in memory (the loop):**
1. **A tape of a map the winners played.** The comparison is with the players who won 1v1 on the same map
   (`runs/replays.db`), so the tape must be recorded there. A run's map is the `Current map:` line of its infolog.
   Supreme Isthmus v2.1 has 3 1v1 winner games: tapes `runs/rs276`..`rs279`, `hv001` (rs279 has the `T` lines).
   All That Glitters (rs275, e2e003) has none: use it for speed (`perf_check`), not for a comparison.
2. **Play it:** `cd core-rs && cargo build --release --target-dir target/tools3 --examples`, then
   `./target/tools3/release/examples/play.exe ../runs/rs279/g00/tape_0.txt ../runs/sim/<name> --teams 2 --minutes 8`
   (8 game minutes in about a minute). `ANV_ORDERS=1` lists every order given over another.
3. **Against the players:** `python -I tools/vs_winners.py --map "Supreme Isthmus v2.1" --minutes 8 runs/sim/<name>`.
   The opener (what stood before the lab, lab time, first fighter) and each minute's income, army and bank, ours
   against the winners' quartiles; the largest gap is the next thing to work on. For a winner's game building by
   building, read `built` in `runs/replays.db` (`replay_view.py` covers only the deep-captured replays).
4. **Is the world right?** `python -I tools/play_check.py runs/sim/<name>/g00 runs/rs279/g00` (the opening against
   the recorded game) and `sim_check` for the economy model. What the world does not model is listed under
   [`play`](#play-core-rsexamplesplayrs-core-rssrcplayrs-games-played-in-memory-no-engine): don't judge those parts there.
5. **Speed:** `python -I tools/perf_check.py runs/rs275/g00:0 --to 25:00` must PASS before an install.
6. **Every 50 in-memory games, one real game** (`tools/swing.py`, with its spectator) to check the world and the brain
   against the engine.

```mermaid
flowchart TB
    subgraph P1["Phase 1 - now"]
        direction TB
        L0["In memory: the brain against itself<br/>behind the world model, from a tape<br/><code>examples/play.rs</code>"]
        L1["1 real game per 50 in memory<br/>Anarvā vs BARb hard + spectator<br/><code>tools/swing.py</code>"]
        L2["1vN + swing-stop + spectator + log<br/>Anarvā vs N x BARb hard<br/><code>swing.py --n1 N</code>"]
        L3["Owner's games<br/>chat remarks -> GitHub issues<br/><code>docs/owner_feedback/</code>"]
    end
    Y["Yardstick: the players who won 1v1 on the same map<br/>opener, metal, energy, army by minute<br/><code>runs/replays.db</code>, <code>vs_winners.py --map</code>"]
    A["Awareness: what the AI knows, every 30 s<br/>army position, spread, forward share; squads, pickets;<br/>commander; map spots; sight; radars; known enemy<br/><code>[ANV-AWARE]</code>"]
    G["Offline analyst (gradient boosting)<br/>game-minute states -> next-minute swing<br/>ranks where to work; never inside the AI<br/><code>tools/analyst.py</code>"]
    S["Rust brain <code>core-rs/src/brain</code><br/>live values from unit facts and the game;<br/>no constants, dice or fitted weights"]
    C["Engine interface <code>core-rs</code><br/>unit facts, world state, orders"]
    P1 --> Y
    A --> Y
    Y -->|"swing: below the winners at minute t"| G
    G -->|"where to work"| S
    L3 -->|"issues"| S
    S --> C
```

| Part | State | Where |
|---|---|---|
| In-memory games (self-play, world model) | running: every change | `core-rs/examples/play.rs`, `runs/sim/<name>/` |
| 1v1 lane (swing-stop, spectator, logs) | one real game per 50 in memory | `tools/swing.py`, spectator agent notes in `docs/spectator/` |
| 1vN lane | available, not yet run | `swing.py --n1 N` |
| Owner's games | running | `docs/owner_feedback/`, GitHub issues |
| Real self-play (engine) | available | `swing.py --opp Anarva:anarva` |
| Yardstick: the same map's 1v1 winners | running | `vs_winners.py --map "<map>"`, `swing.py` |
| Awareness | running | `[ANV-AWARE]` every 30 s |
| Offline analyst | first fit: R2 0.85 on held-out games (6787 game-minutes, 539 games, mostly older builds) | `tools/analyst.py` |

## How it decides

Anarvā is one Rust library (`core-rs/`) that the engine loads as `SkirmishAI.dll` / `libSkirmishAI.so`. The engine
interface (`ffi`, `game`, `engine`) reads unit and weapon facts from the game's own definitions at start (`defs.rs`)
and the world each frame (`world.rs`); the decisions are in `brain/` (start, economy, construction sites, army). Every map the decisions walk
is a fixed-seed hash map (`det.rs`), so the same game decides the same on every run and every machine: the standard
map's random seed had made one tape give 318 different log lines in two runs (rs267). The
rules (from [CLAUDE.md](CLAUDE.md)):

- **No random numbers, no hand-picked constants.** A decision is a live comparison of value
  (metal-equivalent over the planning horizon, minus risk), from measured game state and unit facts. The
  only numbers allowed are game facts (frame rate, a unit's cost, range, speed), unit conversions and
  guards against division by zero.
- **Copy the reasoning behind what top players do, never their numbers.** Every strategic claim cites the
  replays it rests on.

Examples of what that means in practice:

| Decision | How it is computed |
|---|---|
| Planning horizon | how long what we own keeps paying before the enemy can take it: the time they need to build a force worth all we own, plus the time to cross the map |
| Which job a constructor takes | seconds until the job pays back at *shadow prices*: metal is worth nothing while it overflows, energy is priced at our own spending ratio while it is the bottleneck, and a job without a yield (lab, turret) is paid from stock and then income |
| How much energy | the energy needed to spend the metal we earn, at the energy/metal ratio of what our factories build. Converters' draw counts as surplus, not need |
| How many constructors | enough to claim the unclaimed extractor spots within the horizon (walk + build per spot), and only while we are not weaker than the enemy army we know of |
| Strength | each known enemy unit counted once, on the same Lanchester measure as ours: sqrt(dps × health). A commander's D-gun counts at most the target's health per shot, no faster than its reload or than the energy income pays for the shot (rs124: BARb's commander D-gunned our attack while it read as one tenth of its force) |
| When to tech | the upgrades' return over the producer life measured in this game (each upgrade earns from when it stands, at all our build power) must beat what the same metal buys as army |
| Reclaiming our own plants | only when a plant we can build now (not vent-bound) makes more energy per metal, and energy stays in surplus without it |
| Faction | from the commander that actually spawned: a random side resolves only then |

Every builder choice is logged with its alternatives (`[ANV-PICK]` lines: the job taken and the best job
of each other type, in seconds), so each economic decision can be read from the log.

## The economy simulator

![The simulator against rs124: every 5 game seconds the AI's 30 s forecast of its metal and energy stores, against what the stores did](docs/simulator.gif)

*rs124 (Hooked 1.1.1): 177 forecasts, mean error 30 s on of 67 metal and 143 energy. Orange is the forecast made at
the clock, faint orange the five before it, blue the store the harness measured. Regenerate with
`cargo run --release --example sim_check -- ../runs/<run>/g00 30 --paths ../runs/<run>/sim_paths.csv` (in `core-rs/`),
then `python tools/make_sim_gif.py --run <run>`.*

A player reads the bars and works out the next half-minute in their head ("start the lab now and energy runs dry in
20 s"). Anarvā does the same with a model: `core-rs/src/brain/sim.rs` plays our economy forward second by second by the
engine's own rules, from the state `Brain::sim_state` reads off the live game.

- A job starts when its builder reaches the site, and draws build power × cost / build time of each resource.
- A shortage slows every job and the upkeep by the same share; an extractor's unpaid upkeep costs its metal (Recoil `CUnit::SlowUpdate`).
- A finished producer adds its income; a finished lab starts drawing for what it makes.
- Converters run only on energy above the team's converter level (`mmLevel`, read live); stores cap, the rest is lost.

Every 5 game seconds the game logs `[ANV-SIM]`: the state, its 30 s forecast, and the engine's measured draw next to
the model's. `sim_check` replays every logged state through the same code the AI runs and sets it against the harness
truth, so a change to a forecast is checked on every logged game before a single game is played. Reading the
converter level off the game, for example, cut the energy error from 901 to 249 (rs122) without a game.

## The decision replay

The economy simulator replays one model: metal and energy over the next 30 s. It can't say what the AI would *decide*:
which job a constructor takes, where the lab goes, what the build-order search puts first, where the commander retreats.
Those decisions read the whole game through the engine (units, paths, build sites, the map), and none of that was kept.
rs164, rs165 and rs166 each spent a full game on one lab-site choice made at 0:50.

The decision tape keeps it. Every harness game now records, beside its demo and infolog, every question the AI asked
the engine, every answer and every event (`runs/<run>/g00/tape_0.txt`; `core-rs/src/tape.rs`). Offline,
`examples/decide.rs` hands the brain the same events and answers, and the brain decides again. Nothing is copied or
modelled: the replay *is* the AI, running on a recording of its senses.

```
cd core-rs
cargo run --release --example decide -- ../runs/rs167/g00 --check                              # does the replay reproduce the game?
cargo run --release --example decide -- ../runs/rs167/g00 --to 3:00 --grep ANV-ORDER,ANV-FAC   # what would this code decide?
```

- Unchanged code gives the game's log back line for line (`--check` reports the first line where they part). Wall time
  is not a decision: the `[ANV-TIME]` lines and the start's `ms` line are left out, and a time inside a line
  (`ground pieces ... in 547 ms`) reads as `# ms` on both sides.
- Changed code shows what it would have decided in the same situation, in seconds, before any game is played.
  - It decides from the game as it really was up to the first changed order. After that the real game went on without
    the new orders, so later decisions are read against what actually happened, not what would have.
  - When the changed code asks the engine something the game never asked (a path to a new site), the tape has no
    answer. A neutral one is given (a path's straight line), and the replay lists every such miss at the end.
- The tape's format (`core-rs/src/tape.rs`), one record a line:
  - `F <frame>`: a new update (`F -1` is the init);
  - `E <topic> <n>...`: an event, as the engine gave it;
  - `D <i> <question>`: question number i, the first time it is asked;
  - `K <i> <n> <answer>`: the answer to the n-th asking of question i in this update, written only when it differs
    from the last answer written for i;
  - `T <callback> <calls> <ns>`: the engine's time answering that callback in the update just ended; replayed, each
    answer spends that mean, so a replayed frame costs what the live one did;
  - `END`: the recording stopped.
- A question the game never asked gets the last answer written for it, else a neutral one (a path: the straight line),
  counted as a miss and listed at the end.
- `shared <key>` answers carry what one AI hands another in the same process: the starts the allies loaded before it
  sent (`Anv_allyStarts <ally>`, as a player sees the allies' markers; `tape::shared`). `decide --shared
  "Anv_allyStarts 0=x,z,x,z"` replays a decision as if those had been there.
- `python tools/gen_tape.py` regenerates the callback wrappers (`src/tape_gen.rs`) after the core starts calling an
  engine function it didn't call before.

## Engine questions: what the AI asks, and when

Anarvā sees the game only through the engine's callback table: every unit's position, every def, every path length,
every build check is a question to the engine, and each one costs time on the frame the game is waiting for. A player
reads the map once and looks again only where something happened; the AI is held to the same. Both this question layer
and the tape that records it are Anarvā's own, written with the Rust core (71aa2a5, 2026-12-01); nothing of it came
from BARb.

**The rule** ([CLAUDE.md](CLAUDE.md) §3, "Design for the budget and a real player's pace"):

| What | Read | Asked again when | Where |
|---|---|---|---|
| Unit and weapon defs | once at start | never | `defs.rs` |
| The ground (heightmap: 985,089 vertices on All That Glitters) | once at start | never | `world.rs`, `game.rs` |
| A wreck's def and its metal, energy, reclaim time | the first time the wreck is seen | never | `game.rs` `fdef` |
| What one of our units is and whose (`Unit_getDef`, `Unit_getTeam`) | the first time | its death or change of hands (`forget_unit`), or a loss no event told (`World::refresh` asks the engine itself: `unit_def_now`, `unit_team_now`). An enemy's def is asked when it comes into sight: one that died out of sight tells no event | `game.rs` |
| A unit's facts, a wreck's def id, this update | the first time in an update | the next update (`forget_econ` at `EVENT_UPDATE` only: of 126,474 events on rs275, no answer changed within one update), or the unit's death or change of hands (`forget_unit`) | `game.rs`, `engine.rs` |
| Our team's income and pull | the first time after a team update | the next team update (`TEAM_UPDATE`, 15 frames: Recoil's `TEAM_SLOWUPDATE_RATE`; rs275: 0 of 2,548 pull changes and 7 of 2,818 income changes fell outside one). Usage and storage are not bound to it (247 of 2,905 usage changes off it) and stay per update | `game.rs` `team_flow` |
| A unit's moving state (velocity, build progress, position, health) | the first time in a frame | the next frame (`moving_seen`) | `game.rs` |
| A unit's last shot | the first time | its first weapon is reloaded (no shot can be newer before it), or, for a member with no enemy in reach at its last two micro looks, not before its next look that has one (`Brain::quiet`, `unit_shot_kept`) | `game.rs`, `brain/mod.rs` `micro` |
| A unit's order queue | the first time | we order that unit (`Game::command`: only its queue goes), an order of it is done or it falls idle, dies or changes hands (`EVENT_COMMAND_FINISHED`, `EVENT_UNIT_IDLE`...: `forget_orders`); and each update while an order we sent has not reached it (`orders_sent`: some 30-50 frames, no event tells it; a build until its own order is in the queue, another order until the queue changes). Until the game has told one finished order (a tape recorded before the event was read), at every event as before | `game.rs`, `engine.rs` |
| A build check at a site | the first time | a building lands near it (`ground_seen`) | `brain/econ.rs` |
| A build-site search (`Map_findClosestBuildSite`) | the first time for (def, place, radius, spacing, facing) | a building lands near it; a search not kept is a counted look of its own (`BUILD`: up to 137 in one frame uncounted, 35.7 ms, rs275 f=41180) | `brain/site.rs` `build_site` |
| A walk's length (a builder's, a lab's constructor, a scout's road, a lab site's door) | never: read off the ground model as the start's walks are (`path_len` -> `walk_len`), as time at full speed (each step x the engine's ground factor, `ground::speed_mod`: uphill slope, water depth, terrain type; read once with the ground), a field per walk end kept while in use and trimmed as below; the engine is asked only for a move type the model has no ground for, kept until a building lands inside the walk's ellipse (`forget_ground`) and trimmed once the cache holds twice what it held after its last trim | - | `brain/econ.rs` `path_len`, `brain/start.rs` `walk_len` |
| The start's walks (the commander's and their box's, before frame 0) | never: read off the ground model (`Coarse` pieces of the slope map, a field per walk end, kept while in use; `walk_len`); the engine is asked only when the model has no ground for the mover | - (the start is chosen once) | `brain/start.rs`, `brain/ground.rs` |
| A def's deepest water (`UnitDef_MoveData_getDepth`) | once per def | never (a def fact) | `defs.rs` |
| A def's move footprint (`UnitDef_MoveData_getXSize`: the squares the engine tests under a start) | once per def | never (a def fact) | `defs.rs`, `brain/start.rs` `refused` |
| A walk's course (waypoints: a builder's risk on the way, `com_risk`, `route_fire`) | never: followed down the same field as its length (`start::walk_way`, `Coarse::route`, cut at the goal); the engine is asked only for a move type the model has no ground for. The engine's own answer was the start of the walk only (~4 waypoints, ~40 elmos: its long search unfinished in the call, rs275 tape), and 2-5 of them a frame cut each late pick for 15-20 frames (rs275 replayed, 27:47) | as its length | `brain/econ.rs` `walk_route`, `brain/start.rs` `walk_way` |
| A lab's site and facing (`lab_site`) | the first time for (lab, search radius) | the place asked about is beyond the search radius from it, or a building of ours lands on its body or door lane (`forget_ground`) | `brain/site.rs` |
| A builder's job order (the walks between its jobs) | each pair at the straight line first; the engine's walk only for the pairs the best order uses, searched again until every pair it uses is the engine's | as the walk's length | `brain/econ.rs` (the order search) |
| Moving state (velocity, order queue, economy flows) | each update it is needed | each update: it changes without an event | `world.rs` |
| The wind now (`Map_getCurWind`) | the first time in a frame | the next frame (`wind_seen`); `wind_mean` keeps the readings' sum and count; `wind_ahead` forecasts from it over the plans' horizon by the engine's walk as a chain (built once from the map's min and max), asked again only when the reading crosses a half-unit bin or the horizon a 15 s step | `game.rs` |
| A unit's place and health, an unfinished building's progress | once a slow pass (`World::refresh`, scope `w.refresh`), kept in `Own` (`progress`); a whole unit's health not at all until hit, a hurt one's worked out from its def's healing (`auto_heal`, `idle_heal` after `idle_time`) | the next slow pass for a place; health after a hit, within a builder's reach (repair), or once it would be whole. The army tick decides on that read (an order given on any frame of the engine's slow update acts at its end): read again there, every place was asked three times a second (rs275: `Unit_getPos` 13.1k a minute at 12:00, 24.4k at 19:00). The economy reads `Own.progress` (`Unit_getBuildProgress@eco` 4,786 of 7,129 asked again, 14:00) | `world.rs`, `brain/mod.rs` |
| A member's velocity in micro | only when it was hit and didn't fire (to tell standing still under fire) | each look that needs it (11.8k of 14.2k velocity questions a minute were for members never hit, 19:00) | `brain/mod.rs` `micro` |
| Our storage (`Economy_getStorage`) | the first time | a unit of ours made, done, lost, given or taken (`forget_storage`: only a store changes it; 2,702 of 2,710 asked again at 24:00) | `game.rs`, `engine.rs` |
| A dead unit's wreck (`getFeaturesIn` at its place) | each slow pass until found | found, its def's wreck known, or the longest delay seen this game for a wreck to appear (`wreck_after`, measured on the first found: rs209, 2-50 frames) passed by a slow update. Watched for ever, 1,934 of 1,942 looks were asked again (24:00) | `brain/mod.rs` |
| A feature's def, place, share left (`Game::feature_facts`, `feature_left`) | def and resurrect def: once while the feature lasts; place and share: once an update, only for a wreck a pick weighs (`reclaim_best` ranks on what was kept: the share only falls, so the kept share bounds it from above) | a `getFeaturesIn` answer that no longer holds it lets it go (kept by 512-elmo square, bounded by what is in reach); a share above the one kept is another feature under the reused id, read anew. Before: cleared every update, 40,000-100,000 a minute (rs278 tape_0; over the game 0 of 2,925 defs changed, 144 places, 806 shares) | `game.rs`, `brain/econ.rs` |
| A builder's plan: the rest of its best job order | at a full pick | a building or builder of ours lost or hit (`plan_gen`), a lab done that the plan's economy run did not play to its finish (not under way when made, nor started by its own job: `Plan::labs_due`, `Brain::labs_done`), the economy's state (`eco_class`) found nowhere on the plan's own forecast within the seconds the stores stand off it (`Plan::path`, the stores the economy run of the chosen order passed through; the span is the store's difference over its net flow), or the time past that forecast, the next job refused, its site taken, unsafe or unbuildable, a wreck worth more, the order dropped | `brain/econ.rs` `follow_plan` |
| An army body's route to a target, or that it has none | the first time that body walks to it | the body stands off it, a building lands on it (a target with no walk: any building), or no pass of this tick or the last walked it (trimmed once a tick, for all bodies) | `brain/econ.rs` `army_route`, `brain/army.rs` |
| The game's start rules (`tooCloseToSpawn`, a feature def's blocking, the features under a start) | before frame 0, only for the best starts down to the first the game allows | never (game and def facts; the start is chosen once) | `brain/start.rs` `refused` |
| A unit's capture progress (`Unit_getCaptureProgress`, the capture watch) | each update, only for a unit an enemy capturer can reach: one in our sight or radar now, or one unseen (walked on by its speed since) when the unit sees less than the capturer's build reach | each update while one can reach it (a capturer seen now outside the unit's reach, or unseen while the unit would see it, captures nothing; rs278 tape_0 15:00 was 9,903 of 9,912 asked again, now out of the top) | `brain/mod.rs` |
| A member's scout road against where scouts died | the first time | the death points change, its spot moves, or it walks half its sight off | `brain/army.rs` `scout_roads` |
| Each enemy player's likeliest start (`[ANV-THEIRSTART] likeliest`) | once, before frame 0: the first as our own start is valued, each after it on a grid of one look with those placed as its allies | never (seen buildings refine the enemy base) | `brain/start.rs` `their_players_starts` |
| What an extractor or a unit with its own make makes (`Unit_getResourceMake`, the metal flow) | the first time | an extractor near it comes or goes (they share the spot's metal: `make_seen` let go), or the energy store can't pay the pull to the next team update (the engine scales an unpaid upkeep down). A converter is read at every flow read; a builder, mobile or standing, adds only its def's make (its reclaim is stock, not income). At every read before: 3,581 of 3,641 the same at 19:00, then 2,850 of 2,904 for the standing builders at 15:00 (rs275) | `brain/mod.rs` `metal_flow_read`, `engine.rs` |
| An enemy's health | when a decision weighs it, and only while it is in sight (a player reads the bar of a unit they see); out of sight, its def's | each decision that weighs it (the engine tells an ally no hit, so it can't be kept until one) | `world.rs` `enemy_hp` |
| An enemy's velocity | when it is first seen | never while it stays seen (in sight or on radar): its change of place between two reads, as a player sees a unit or a blip move. 2 to 21 questions a unit in use from 10:00 to 14:00 before, 4,446 to 79 a minute (rs275) | `world.rs` `refresh` |
| An order to a unit that has one (a hunter's chase, a post, a member rejoining the army) | when its place is new | its place moved farther than the unit walks in an army tick, or its order ran out short of it; a member that arrived stands. At every tick before: 4,136 fight orders a minute at 19:00 (rs275: `command fight@army.post` 3,652) | `brain/army.rs` |
| An army's cover for the commander (`safety`) | one walk per army group (members within one weapon reach of a group's first) | as the walk's course | `brain/econ.rs` `safety` |
| Their raider's path to each of our buildings (`raid_paths`) | the first time for (raider path type, building), a walk charged to the frame budget (`WALK`) | a building lands near the path, the building goes, or their base moves; each raider kind keeps its own set (their raids change kind: 6 path types and 10 changes in rs275, each change walked every path again, up to 52 in one frame) | `brain/econ.rs`, `brain/mod.rs` |

**A walk ends where the walker can stand.** Asked to a point it can never reach (the square under a building, the middle
of their base), the engine's search covers all the ground around it before it gives up: on rs275, the lab-door walks to
their base (goal 0) cost 5-6 ms each, against about 1 ms for a builder's walk just as long with a 130-elmo goal, and they
made 6 of the 8 frames over 33 ms. So a lab's door walk ends within the shortest ground range of the lab's fighters (they
stop once their guns reach), and an army's route to a target ends at the target's footprint half plus the walker's
(`site.rs` `lab_site`, `econ.rs` `army_route`).

The walk rule is measured, not assumed: of 4,426 walks asked again after a building landed in their ellipse, 1,104
came back with a different length (vfy280, 0:00-3:00: -1.7% to +1.3% at 5-95%, at most -30%), so they are not
unchanged questions. A tighter bound saved 3% and kept answers the engine had already changed (vfy280 f=1034: a far
Extractor job valued 23,259 against the live 19,789).

**How it is checked.** The decision tape (below) holds every question and every answer, so the counting is exact and
offline:

- `decide <game> --check` prints `[ANV-ASK] m=<minute> asked=<n> again=<n>` for each game minute with the callbacks
  asked most, and `[ANV-ASK-AGAIN]` lists every callback asked again for the answer it already had. "Again" counts
  the same answer to the same question at any time: waste for a fixed fact, an ordinary poll for moving state (a unit
  at rest answers the same velocity).
- `decide` also prints `units=` on each `[ANV-ASK]` line: the units in use that minute (ours and the enemy's we know,
  the mean over its updates), what the questions are set against.
- `tools/perf_check.py` fails when a fixed fact (a def, the ground, a wreck's def) is asked twice, when a minute of
  the game's second half asks more a unit in use than the first half's busiest minutes did (the third of its minutes
  with the most units, its highest rate; the same for the questions asked again), or when a frame takes longer than the
  engine's frame (33.3 ms). A unit's moving state read once an update scales with the units, which the unit limit
  bounds; a pairwise pass, a watch that never empties or a fact asked again with no reason raises the rate a unit.
  rs275 replayed: 124-160 questions a unit at 9:00-12:00 (110-167 units), 110-152 after (171-277 units). A line fitted
  on the first half (overhead + a share a unit) was dropped: carried from 167 units to 270 it fell under that spread and
  failed minutes with no rise a unit.
- The tape's `T` lines hold the engine's own time per callback, so a replayed frame costs what the game's did. Each
  call is charged the update's mean for its callback: a change to *which* walks are asked (a new goal, fewer long walks)
  is still charged the old mean on an old tape, so a change to a question's cost is judged on a tape recorded with it.
- An order is an action, not a question: the tape keys it by its kind alone and its answer is always 0, so it is never
  counted as asked again. `decide` counts orders by kind (`command move`, `command fight`, `command build`...), so a
  part that orders too often shows by what it orders.
- `[ANV-ASK-ALL] m=<minute> name@scope=again/asked ...` lists every question of the minute by the part that asked it,
  most asked first. The scope is the part's own tag (`tape::Scope`, `TimeOnDrop`): the event or update being handled
  (`update`, `ev.idle`, `ev.damaged`...) and the part inside it (`w.refresh`, `army.tick`, `army.post`, `safety`,
  `pick`...). Two minutes set side by side, each divided by its units in use, show which part grows faster than the
  units.
- `[ANV-PLAN] ... replanned (why): same job | other job X (planned Y)` says, at each full pick after a plan was let go,
  whether the new pick chose what the plan had next: the feedback on whether a reason to let a plan go is a real change.

Example (vfy280, 3 minutes, this rule in place): 709 of 709 log lines replayed the same, every question was answered
from the tape, no fixed fact was asked twice, no growth. Wreck facts asked again went from 320 of 324 to 0 when the
wreck memo landed.

**The builder's plan (`[ANV-PLAN]`).** A full pick orders every job (walk and build, the order that keeps the others
waiting least) and takes the first. The rest of that order is kept as the builder's plan: each job at the site the
order walks to from the job before, busy for that walk and its build, and whether no fighter seen could reach it before
it is done. At its next free moment the builder takes the plan's next job without weighing every job again, as a player
keeps a build order until something happens. The plan is the order the economy run scored best, in full with its
energy copies, not the value-over-wait order the run started from, and a job the last plan put next (`plan_next`)
goes before it only when no economy run was made this pick (self08 f=815: Solar first with five copies scored three
times the best extractor first, yet the plan was 18 extractors on 30 energy/s and the store sat empty from 1:00 to
5:00; self09 built three Solars by 2:18). The plan keeps the stores its run foresaw for each second: a stall the plan
foresaw is the plan, not news, and the builder weighs every job again only when the economy is not where the plan
said it would be, give or take the seconds its stores stand off the forecast at the net flow (`stale: economy <class>
m= e= where it foresaw <class> m= e= at <s> s (inc dem)`: the stores against the forecast's, the feedback on it). A lab
done breaks only the plans that did not foresee it (self09: the second Bot Lab, half built when five plans were made,
threw all five away; self11: 14 plans let go against 20, and as many kept plans as full searches; before, an energy store crossing empty threw the
plan away four times in self06, each search 2-15 s spread over frames). Each such job logs `[ANV-PLAN] f u next as planned: what:name@x,z v= t=,
N left`; a plan let go logs `[ANV-PLAN] f u stale: <why>, N jobs left, made at f=`, and the count of the two is the
feedback on how long a plan holds. A changed decision can't be judged on an old tape past its first divergence
(questions the game never asked get neutral answers): plans are judged in games.

The energy-copy climb replays only what changed: a candidate is the current order with one copy inserted at job `p+1`, so its economy runs the same until a builder takes job `p+1`. `sim::State::run_crew_rec` keeps the run at the top of each step a builder takes a job (`sim::Rec`), and `resume_crew` goes on from there with the new order's flows, giving the same `Out` as a run from the start (test `a_run_resumed_from_a_shared_prefix_is_the_run_from_the_start`). The frame guard charges a resumed plan only for the jobs it plays again. rs275 replayed to 8:00 gives the same plans (`[ANV-ORDER]` got= identical) with picks done 1-23 frames sooner; perf_check to 25:00 ran in 100 s against 167, slowest frame 22 ms against 29, heaviest minute 6.0 s of AI against 16.3.

A pick cut by the frame budget goes on where it stopped (`Brain::pick_order`, `econ::PickOrder`): the walk rows found, the order reached and, once the search ended, its answer, keyed by the builder and its jobs. Before, each attempt searched the order afresh (self11: the commander's first pick ran it 95 times; order time a minute 59/0/0/36/230/1/15/83 ms, self13 36/0/0/0/1/45/6/2; perf_check rs275 to 25:00: heaviest minute 16.3 -> 6.2 s, replay 167 -> 106 s, PASS at 28 ms).

### The frame budget, and why it is temporary

While a decision's work is not yet bounded by what changed, one long pick could hold a frame far past 33 ms (rs266, 59
minutes: 680 s of AI time in the game minute at 58:00). The frame budget spreads that work: a frame takes looks (cache
misses) while their measured cost fits in `FRAME_MS` (`brain/budget.rs` `Budget::take`, `LOOK_MS` measured by
`perf_check --cost`), counted rather than timed, so the same game decides the same on any machine. Each kind of look has its own cost: a walk
field of our ground model (`FIELD`, ~0.25 ms) is not charged as an engine walk (`WALK`, 6.1 ms): charged so, a late pick
took 2-5 fields a frame and was cut every frame (rs275 replayed 32:00-33:00: 1,599 attempts by 8 builders).

It is a guard, not a design. Games of 128 players run on ordinary machines because each player's work scales with
what changed, not with what exists. The budget has two known faults:

- it charges only engine calls, so cached work goes uncounted (vfy280 1:00: the commander's order sequencing compared
  ~130 jobs pairwise, 16,799 cached walks, 16 ms on one frame);
- it cuts a pick into pieces across frames, so a decision can be made on a state some frames old. A cut pick holds
  what it weighs to the frame it began on (`pick_clock`, `memo_period`, and the raid share `spot_hold`, read once for that
  frame): read anew at each attempt, the share moved, every spot's held value missed again and picks never ended (rs275
  replayed to 18:00: 90 picks, a builder dropped after 686 attempts; with it, 164).

The plan: bound every decision's work by change (re-plan when a building is done, a raid is seen, a spot is lost:
#125, #121), then remove the budget once `perf_check` passes without it.

## The replay analyzer

![One top-player 1v1 replayed from the analyzer's data: every unit and building each second, with income and army](docs/replay_analyzer.gif)

*Canis River v1.4, 1v1, Armada against Armada: [MADO]epienriz (blue, winner) against [MADO]maratus (orange), replay
`6241036b9f83e18a438086dbf20be817` (2026-11-22, 9.1 min). Every unit (dot), building (square, hollow while under
construction), commander (star) and death (cross) of both teams, one frame per 5 game seconds, from `d_pos`, `d_unit`
and `d_res` in `runs/replays_deep.db`. Regenerate with `python tools/make_replay_gif.py --id 6241036b`.*

The analyzer is a widget (`tools/replay_harness/LuaUI/Widgets/zz_replay_analyzer.lua`) that runs inside BAR's headless
engine while a recorded game plays back. A replay holds only the players' orders; the engine re-simulates the game
from them, and the widget writes down what happened: the economy, every unit's life, every order, every shot, what each
side could see. `tools/replay_db.py run` plays each downloaded replay once, with the engine version it was recorded on,
and stores the result in SQLite, so no replay is ever played twice. Our own games go through the same capture.

**What it captures:**

| Data | How often | Table |
|---|---|---|
| Metal and energy income, bank, storage, spending; army, defence and economy value; constructors, build power, extractors, factories | every minute, per player | `stats` |
| Metal and energy (current, storage, pull, income, expense, share), wind | every second | `d_res` |
| Every unit built: time, place, kind, cost, tech level | each unit | `built` |
| Every unit's life: builder, place, created / finished / died, killer and weapon, death place | each event | `d_unit` |
| Every unit's place, health, build progress, heading, velocity, and which sides see it (sight / radar) | every second | `d_pos` |
| Every order (with its source: player, widget or engine), the whole order queue, factory queues | each order | `d_cmd`, `d_queue` |
| Unit states (fire / move / cloak / on-off), weapon target, experience, metal and energy made and used | each change | `d_state` |
| Damage by attacker, victim and weapon; every shot | per second / each shot | `d_dmg`, `d_shot`, `dmg` |
| The commander: place, distance from start, health, order, armed metal around it; what it built | every 5 s | `comm`, `cbuild` |
| Each side's sight and radar over the map | every 10 s | `d_vision` |
| The ground (height, slope, terrain type), metal spots, wrecks, chat and map pings | each minute / once / each event | `d_terrain`, `d_spot`, `d_feat`, `d_chat`, `d_ping` |
| Unit, move and weapon facts of the game version | once | `unitdefs`, `movedefs`, `weapondefs` |

The full table list is in [REPLAYS.md](REPLAYS.md).

**What it holds now** (2026-11-30): the library has 501 leaderboard replays (1v1 to 8v8, FFA) in `ref/lib/`.
`runs/replays.db` has 109 played back: all 107 1v1s (41 maps, 214 player-games) and one humans-against-bots game,
2072 game minutes in all, with 112,459 units built, 6,372 player-minutes of economy and 67,851 commander samples. The deep
capture (`runs/replays_deep.db`, started 2026-11-30) holds 11 top-player 1v1s and 9 of our own games: 631,939 unit
positions, 89,457 orders and 127,092 state changes.

**Our own games, from the same capture.** Each of our games is captured from its demo too (`game_view.py capture
<run>`), so it can be read with the same tools as a winner's, plus what Anarvā knew:

![rs124 from its deep capture: every unit of both sides, with BARb's units faint where we had no sight of them](docs/our_game.gif)

*rs124, Hooked 1.1.1: Anarvā (Armada, orange) against BARb hard (Cortex, blue). BARb's units are drawn solid while we
had them in sight, hollow on radar only, faint unseen (`d_pos.los`). At 10:00 our army led 1642 to 605 and attacked
BARb's base, of which almost every building had never been seen. Regenerate with
`python tools/make_replay_gif.py --id ours-rs124 --out docs/our_game.gif --step 6`.*

**The tools:**

| Tool | What it does |
|---|---|
| `python tools/replay_db.py run` / `status` | play back every replay not yet stored and ingest it; progress per format |
| `python tools/run_replay.py <out> <demo.sdfz>` | play back one replay headless with the analyzer and keep its log |
| `python tools/replay_deep.py reingest` | rebuild the deep database from the kept captures after a schema change, playing nothing again |
| `python tools/replay_view.py build <id>` | the replay view: building by building, with time, builder, distance from start and cost |
| `python tools/replay_view.py compare ours-<run>:0 <id>:<team>` | one of our games next to a winner's, with both incomes |
| `python tools/replay_view.py fights <id>` (also `eco`, `unit`, `seen`, `vision`, `apm`, `ground`) | fights, economy, one unit's life, what a side saw |
| `tools/replaylib.py` | the query library behind the views (`Replay(id).build_order()`, `.economy()`, `.fights()`, `.seen()`) |
| `python tools/game_view.py capture/blind/timeline <run>` | our game's truth next to what Anarvā logged it knew: was each killer seen, heard, targeted? |
| `python tools/swing.py runs/<run> --map <map>` | one game against BARb hard, stopped when outplayed, then assessed: check_game, symbolize, capture + blind |
| `tools/batch_vs_winners.sh <run> ...` | the five games of a change, one at a time, then `vs_winners.py` over them |
| `python tools/check_game.py runs/<run>/g00` | the checklist: stalls, waste, idle army, and each minute against the 1v1 winners |
| `python tools/symbolize.py runs/<run>/g00/infolog.txt` | a crash's `SkirmishAI.dll` frames as Rust function and line |
| `python tools/vs_winners.py runs/<batch> ...` | our games against the 1v1 winners, minute by minute and the opener, gaps ranked by the winners' spread |
| `python tools/analyze_replays.py`, `analyze_comm.py`, `analyze_groups.py` | economy curves and milestones, commander behaviour, how fighters group |
| `python tools/make_replay_gif.py --id <id>` | the animations above, for any replay with a deep capture; `--id ours-<run>` draws one of ours with our sight |
| `cargo run --release --example sim_check -- ../runs/<run>/g00` | the [economy simulator](#the-economy-simulator) on every state a game logged, against the truth; `make_sim_gif.py` draws it |
| `python tools/live.py` | the live page of the game being played ([above](#watching-a-game-live)); `make_live_gif.py` records it |

**How Anarvā uses it.** The replays are the yardstick and the source of reasons, never an input to the AI. Before
any decision is changed, a winner's game is laid out building by building next to one of ours (`replay_view.py
compare`); the question is what situation the player was in and what the choice bought them. That reason is turned
into a decision computed from the live game. The observed number, timing or build order is never copied, and the AI
reads no table made from replays. After each test batch, `vs_winners.py` ranks where our games fall furthest outside
the winners' spread, and the next change targets the top gap.

## Replay study

What the analyzer's database says about top-player 1v1s (`runs/replays.db`).

**Milestones of the 1v1 winners** (107 winning players; when each first appears, and how many get there):

| Milestone | Games | Median | Middle half |
|---|---|---|---|
| First lab or plant | 103 | 1.1 min | 0.9–1.2 |
| First construction turret | 102 | 4.7 min | 3.7–5.7 |
| First T2 factory | 41 | 12.7 min | 9.7–16.0 |
| First T2 extractor | 34 | 14.9 min | 11.1–17.2 |
| First fusion | 24 | 16.6 min | 13.2–20.7 |
| First T3 gantry | 12 | 26.3 min | 24.3–30.8 |
| Juggernaut / Behemoth / Titan | 1 each | 41 / 46 / 33 min | |

**What winners build, minute by minute** (units built per game in each minute; the 24 most-built units):

![Unit time map of 1v1 winners](docs/units_timeline.png)

Wind is built hardest between minutes 6 and 9. The raiders arrive in the same window: Grunts (`corak`) at minutes
2–6, Incisors (`corgator`) at 8–10. Winners build about 17 construction turrets per game, most of them at minutes
8–10.

**Where they build** (Feast of Hades, 15 winning players, both start sides overlaid, growing minute by minute):

![Build heatmap on Feast of Hades](docs/heatmap_feast_of.gif)

Extractors cover the whole map. Energy stays packed in the two base corners, and defences sit along the middle and
the extractor fields.

**Which units kill the most** (metal killed by attacking unit type, both players, all 1v1 replays):

![Units ranked by metal killed in 1v1](docs/top_killers.png)

At T1 the Incisor (`corgator`), the Grunt (`corak`) and the Blitz (`armflash`) lead. The heavy units at the top come
from the longer games. Regenerate all three with `python tools/viz_units.py [--map "<map>"]`.

**Winners and losers** (median by minute, all top-player 1v1 replays):

![1v1 winners and losers by minute](docs/winners_vs_losers.png)

Winners and losers are level at minute 5: 12 vs 11 extractors, army 826 vs 817. By minute 10 the winners lead with
24 extractors to 19 and 52.7 metal/s to 42.3. 1v1s are won by out-expanding after the opening, not by the opening
itself.

**More numbers from the 1v1 replays** (107 games, 214 players):

| | |
|---|---|
| Game length | median 14.9 min (middle half 11.6–22.5) |
| First factory, players / win rate | vehicle plant 76 / 55%, bot lab 130 / 48%, air plant 6 / 17% |
| Faction chosen, players / win rate | Armada 123 / 52%, Cortex 53 / 34%, random 38 / 66% |
| Commander deaths | recorded in 105 of the 107 games |

These are counts from this set of games, not a balance verdict: players who pick random may differ in skill from
those who pick a faction.

**A win-probability model** (machine learning, used for measurement only: the AI never reads it):

![Win-probability model: accuracy by minute, and one Anarvā game](docs/winprob.png)

A logistic regression per minute, fitted on the 107 top-player 1v1 games, predicts the winner. Its regularisation
is chosen by cross-validation, with both players of a game kept in the same fold.
- **From a player's own state alone it barely can:** held-out AUC 0.54–0.69. Top players' economies look alike.
- **From the state relative to the opponent it predicts well:** AUC 0.67–0.87 from minute 3, peaking at minute 8.
  Here relative means the difference in metal income, energy income and army.
- **Energy income lead weighs most at most minutes.** With all six features (extractors, factories and
  constructors too), the extractor lead follows it at minutes 4–8.

**Gradient boosting** asks the same question of a model that can learn interactions:

![Gradient boosting: what decides a 1v1](docs/winprob_boost.png)

It does no better (held-out AUC 0.79 against 0.80 for the logistic regression), so a 1v1's outcome follows a simple
weighted sum of leads. Two leads carry it: **energy income** and **extractors**. Army and constructors add a little.
Metal income adds almost nothing once extractors are known, since the two move together. Factory count adds nothing.
Run with `python tools/winprob.py boost`.

`tools/check_game.py` scores each of our games against BARb with it, using what the harness logs for both teams. For
each minute it shows our win chance and the gap that costs the most points. In the game above the first big cost
is metal income at minute 3: 6/s against BARb's 12, 23 points of win chance. Refit with `python tools/winprob.py fit`.
At minutes where cross-validation shrinks the model to its prior (its probabilities collapse to 50%), the report
says so instead of showing a number.

Most 1v1 games are decided at T1: only 41 of 107 winners build a T2 factory. Expansion, the first construction
turret by about five minutes, and the T1 army decide them. By 3:00 the winners average 8.4 wind turbines,
5 extractors, about 6 fighters and 0.2 towers.

## Armies: Anarvā against the 1v1 winners

The replay analyzer logs every player's army every 15 s: the alive armed units by type, their health, how many move,
their orders, the army's centre, and **squads** (units within the longer of two weapon ranges of each other are one
squad). Anarvā logs its own squads the same way (`[ANV-SQUAD]`). Six top-player 1v1 replays where Armada beat
Cortex (two on Canis River), against an Anarvā game on Canis River:

| | Winners | Anarvā |
|---|---|---|
| Combat units at 6:00 | 14–22 | 5 (8–17 with the latest changes) |
| Minutes 2–4 | single units spread over the map: scouting and raiding | 1–3 single units |
| Minutes 6–8 | one main squad of 9–18, groups of 2–7, singles | main squad 8, a second of 7 |
| Minutes 10–16 | main squad 20–33, a second of 10–19, small groups | main squad 9–14 |
| Army centre, minutes 6–8 | 1450–2300 from their start: in their own half, forward only when ahead | held at the median of our extractors since #106 |
| Orders, minute 8 | mostly standing (10 of 22, 21 of 27, 26 of 40 idle): holding | — |
| Losing players | keep moving and fragment (30 of 31 units moving at minute 6, in 13 pieces by minute 8) | |

**What the winners' main squad is made of** (share of its units):

| Window | Winners (Armada) | Losers (Cortex) | Anarvā |
|---|---|---|---|
| 0–6 min | Rover 55%, Pawn 24%, Tick 9%, Flash 9% | Grunt 46%, Rover 34%, Incisor 20% | a few Pawns |
| 6–10 min | **Flash 48%, Pawn 36%**, Mace 8% | Grunt 54%, Incisor 37% | Pawns, then Centurions |
| 10–16 min | Pawn 43%, Flash 21%, Mace 17%, Stumpy 14% | Incisor 56%, Thud 19%, Raider 15% | Centurion-led, Maces, Pawns |

**By metal spent on army** (28 Armada-beat-Cortex 1v1s, faction read from the commander):

| Window | Winners' army metal per game | Winners' mix | Anarvā |
|---|---|---|---|
| 0–4 min | 559 | Pawn 45%, Rover 25%, Flash 18%, Tick 9% | 233: Pawn 73%, Centurion 19% |
| 4–8 min | 2251 | Flash 42%, Pawn 29%, Mace 8%, Stumpy 5% | 1180: Centurion 61%, Pawn 37% |
| 8–12 min | 4590 | Flash 28%, Stumpy 25%, Pawn 10%, air ~9% | 3949: Centurion 72% |
| 12–16 min | 6478 | Stumpy 32%, Mace 13%, Flash 13%, air ~16% | 4841: Centurion 62%, Mace 25% |

What this says, as reasons (the AI never reads these tables): winners field a large army of cheap, fast units early,
from both a bot lab and a vehicle plant; they spread it to scout and raid, then concentrate one main squad that holds
their own half and pushes only when ahead; their core units are fast enough to reach where raids come. Squad and army
lines: `[REPLAY] SQUAD`, `[REPLAY] ARMY` (analyzer), `[ANV-SQUAD]` (Anarvā).

## The decision tree (wiki)

[docs/wiki/index.md](docs/wiki/index.md) maps every decision Anarvā makes, from the start position to the army's
target. For each one it gives what is chosen and among which options, when it runs, its inputs, the value formula, the
tie-break and the log line, with file:line references and the replay citations from the code. One page covers each
area: start, sight, valuation, the economy simulator, the raid model, builders, towers, labs, the order search, orders,
safety, the commander, the army, scouting and the log tags. [open-gaps.md](docs/wiki/open-gaps.md) lists every fixed
constant, threshold and fallback that is left.

## Tools

Every tool in `tools/` and `core-rs/examples/`, one section each, grouped by what it's for. Python tools run from the
repo root (`python -I tools/<tool>.py ...`), the Rust examples from `core-rs/`.

### Playing games

#### `run_match.py`: one headless game
Starts the headless engine with a game script (AIs, map, start rules, factions) and keeps the game's whole record in
the run's folder: the infolog, the demo, the harness widget's files and Anarvā's decision tape (`ANV_TAPE`).
In LuaUI only the harness widget runs: the game's `LuaUI/Config/BYAR.lua` is seeded with every other widget off (the
list from the newest game's own BYAR.lua) and BAR's user-widget memory guard off (`UserWidgetMemoryLimits = 0`). In the
16-AI rs278 BAR's interface widgets filled LuaUI's 1.5 GB at 15:17; the guard had turned the harness off at 12:45 and
with it STOP and the quit, so the game could only be killed (0-byte demo). The harness logs LuaUI's memory each minute
(`[HARNESS] lua f= kb=`; 13-17 MB in the 3-minute check hv001).
`python tools/run_match.py runs/x/g00 --ai0 Anarva:anarva --ai1 BARb:hard --map "Hooked 1.1.1"`
Team games: `--n0 8 --n1 8` (allied copies of each AI). The start boxes are the ones players had on that map with those
team sizes: the most frequent pair over every replay in `ref/lib/*` (any format), read once per library into
`runs/boxes.json` (Supreme Isthmus 8v8: (0-0.565, 0.365-1) against (0.435-1, 0-0.635), 59 of its 73 sixteen-player games).
`--boxes 'l,r,t,b;l,r,t,b'` gives them by hand, only for a map and sizes no player game has. And `--tape-teams 0,8` so only those teams record a decision tape (`ANV_TAPE_TEAMS`;
sixteen tapes would hold the disk and the frame). `batch.py` and `swing.py` take the same three.

#### `batch.py`: a batch of games with a scoreboard
Runs games through `run_match.py` (Anarvā alternates teams), prints a scoreboard and writes `results.json`. Under the
working rules it runs one game at a time: `--games 1 --par 1`.

#### `swing.py`: one game against BARb, stopped when outplayed
The standard way to play a game. Reads the harness's true stats for both teams while the game plays, and stops it
through the harness (`LuaUI/STOP`) when we are behind on both metal income and army in two samples running. Prints
the moment, every stat and our decisions from the half minute before. Afterwards it runs `check_game.py`,
`symbolize.py` on a crash, and the deep capture with the blind view.
`python -I tools/swing.py runs/rs167 --map "Hooked 1.1.1" --side0 Armada --side1 Cortex --minutes 20`

#### `batch_vs_winners.sh`: five games per change
Runs `swing.py` games one after another (waiting for the last engine to close, and refusing while the owner's BAR
client runs), then compares the batch with the 1v1 winners (`vs_winners.py`).
`tools/batch_vs_winners.sh rs171 rs172 rs173 rs174 rs175`

#### `live.py`: the live page
A read-only web page of the game being played (or any finished run): score, battlefield, economy, every decision, the
checks. See [Watching a game live](#watching-a-game-live). `python tools/live.py`, then <http://localhost:8790>.
The sides come from the game's start script (`[teamN]` ally team and faction, `[aiN]` who plays it): ours is team 0's
ally team, the other is the rest, each named by who plays it ("Anarva · Armada" against "BARb · Cortex", or "Anarva ×8"
on both sides in an Anarva 8v8, rs278). A side's numbers are the sum of its teams. With more than one Anarva the
decisions in the log come from all of them and the page says so.

#### `install.ps1`: install the AI into BAR
Copies the built library and the AI's info into the one install, `AI/Skirmish/Anarva/stable`. Only while BAR is closed:
the engine holds the DLL. `powershell -File tools/install.ps1`

#### `e2e.py`: end to end on the headless engine
After an install: the installed AI plays a short game (Armada against Cortex, start chosen in game, 6 game minutes)
and the game is checked from its record: the AI loaded, chose its start, built, ran its economy model and army,
reached the cap, left no panic or error line, left its demo and tape, and its tape replays to the same log
(`decide --check`). Exit status 0 only if all pass. `python -I tools/e2e.py runs/e2e001`; `--only-check` on a game
already played.

### Assessing our games

#### `check_game.py`: the per-game checklist
Answers [CHECKLIST.md](CHECKLIST.md) minute by minute from a game's log: waste and stalls, army value against the
enemy's real army and against the winners, whether the army moves, fights and kills, idle builders and labs. Gaps are
ranked by the win chance they cost (`winprob.py`). `python tools/check_game.py runs/rs167/g00`

#### `vs_winners.py`: our games against the 1v1 winners
Minute by minute (income, army, extractors, builders, bank) and the opener (what stood before the lab, lab time, first
fighter), our median against the winners' median, ranked by the winners' own spread. The first line is the next gap
to work on. `--map "<map>"` compares with the players who won 1v1 on that map (its name as in `replays.map`), the
rule; without it, all 1v1 winners. Reads real runs and in-memory ones (`runs/sim/<name>`) alike.
`python -I tools/vs_winners.py --map "Supreme Isthmus v2.1" --minutes 8 runs/sim/wind01`

#### `game_view.py`: the truth against what we believed
Joins one of our games' deep capture (what happened) with Anarvā's log (what it knew and decided). `blind` lists each
of our losses with whether its killer was seen, heard or targeted; `timeline` shows truth and decisions frame by frame;
`capture` puts the run's demo into the deep database first. `python tools/game_view.py blind rs167`

#### `analyst.py`: which of our states predict losing ground
A gradient-boosted model over every logged game-minute: which of our measured states predict our share of the game
falling in the next minute, ranked by permutation importance. A diagnostic for where to work; the AI never reads it.

#### `raid_check.py`: the raid forecast against the truth
Every 30 s the AI logs the enemy ground fighters it expects can stand at the middle of the map now and 30, 60 and 120 s
later (`[ANV-RAID]`, from the same `raid_by` every extractor's hold and retake read). This sets each forecast against
the deep capture: the fighters that really stood on our half then, all they had, and their commander apart. Reads a
game's infolog, or with `--log` the decision replay of an older game with today's code.
`python -I tools/raid_check.py rs167`

#### `symbolize.py`: crash frames to source lines
Turns the engine's stack frames in `SkirmishAI.dll` into Rust file and line through the PDB beside the build.
`python tools/symbolize.py runs/rs167/g00/infolog.txt`

### Offline: the AI's own code on recorded games

None of these runs BAR: they replay what one harness game recorded. How, and what still needs a game:
[docs/wiki/offline.md](docs/wiki/offline.md).

#### `sim_check` (`core-rs/examples/sim_check.rs`): the economy model against the truth
Plays every `[ANV-SIM]` state a game logged forward through the AI's economy model and sets it against the stores the
harness measured. See [The economy simulator](#the-economy-simulator).
`cargo run --release --example sim_check -- ../runs/rs124/g00 30`

#### `decide` (`core-rs/examples/decide.rs`): the decisions played again
Replays a game's decision tape through the brain: every pick, order, lab and retreat decided again by the current
code. See [The decision replay](#the-decision-replay).
`cargo run --release --example decide -- ../runs/rs167/g00 --to 3:00 --grep ANV-ORDER`

#### `play` (`core-rs/examples/play.rs`, `core-rs/src/play.rs`): games played in memory, no engine
The real brain, one per team, plays against a world model instead of the engine: alone (`--teams 1`) or against
itself (`--teams 2`). The fixed facts (unit and weapon defs, the map, its ground and metal spots, the wind range, the
converter level, the setup) are the engine's own answers on a recorded tape. The world plays out the rest by the
engine's rules: economy (make, upkeep, extraction = the def's share x the spot's metal, the wind as the engine walks
it (every 15 s the last vector pushed by (rand-0.5)*most and clamped to [least, most], smoothstep between: Recoil
`EnvResourceHandler`), answered to `Map_getCurWind`, BAR's converters, stores), building (build power x 1/buildTime a second, paid in all-or-nothing steps), labs, straight-line movement at
the def's speed, sight and radar, and combat (each weapon's damage to the target's armour class x salvo, per reload).
It leaves the same record as a real game: team 0's log in `<out>/g00/infolog.txt` (team 1's in `infolog_t1.txt`) and a
summary per minute in `play.txt`. 8 game minutes of self-play in ~20 s (self09: 25x real time; the brain's own work
is nearly all of it). With no engine in the loop every millisecond in `[ANV-TIME]` is ours, so the world shows where
the AI's time goes: a site search for 3 Floating Converters took 19 s on land (self06), now answered at once when the
map has no water deep enough (`closest_site`, the deepest point read once), and the rings of offsets it searches are
kept per radius.
Water is modelled only as far as depth: a site needing water fails at once on a map without it.
A unit walks at its def speed times the engine's ground factor (`ground::speed_mod`, Recoil `CMoveMath::GetPosSpeedMod`
with the move direction, tanks and bots): uphill slope x `slopeMod` (downhill free), the water's cost and
`GetDepthMod` under water, the terrain type's speed (`Map_getSpeedModMap`); the brain's walk fields cost each step the
same way. A tape recorded before 2026-12-04 holds none of these facts: the factor is 1 there.
Make and upkeep come in each unit's slow update (every 15 frames, half a second's worth, the upkeep all or nothing
beside the builders' steps: Recoil `CUnit::SlowUpdate`), so a stall cuts extraction as in the engine.
Not modelled (don't judge these here): features and reclaim, pathing (a cliff is no detour), acceleration and turning,
hovercraft and ship speed rules (`HoverSpeedMod`, `ShipSpeedMod`),
accuracy and projectile flight (every shot hits at once), build slope, water beyond the depth test, air, cloak,
stockpiles, the D-gun. Found against the engine's source (2026-12-04 audit, Recoil and BAR master), still to model:
- sight and radar: circles, where the engine traces rays over the ground from `losHeight`/`radarHeight`; radar off
  when deactivated, stunned or jammed;
- combat: no flanking bonus (BAR modrules: 1.0 head-on to 2.0 from behind, Unit.cpp), no splash, no veterancy
  (health and reload grow with experience); weapons fire at enemies in range whether seen or not;
- construction decay (modrules: a frame left 9 s decays);
- build start: no build stance, ground levelling or yard opening before a job or a lab's unit.
`cargo run --release --target-dir target/tools3 --example play -- ../runs/e2e003/g00/tape_0.txt ../runs/sim/self01 --teams 2 --minutes 10 [--seed 1] [--trace 150]`

Each minute line of an in-memory game counts the orders `given/same/cut/build-cut` per team (`play::Team::orders`): orders not queued, those the unit was already carrying out (qtardation), those that cut a different order short, and of those a build under way. `ANV_ORDERS=1` lists each order given over another (`[ORD] same=Some(true)` the same again, `Some(false)` a cut). self14 to 8:00: 340/0/178/0 for us; the cuts are army moves to new targets (median 1035 elmos away, 4 of 151 within 128, 6 back to an earlier target), no builder given its own order again and no build cut short. The rescue gave the commander its own move again every 15 frames while it walked to a raided lab (self16 team 1, 10 in minute 3); it now keeps an order under way (`[ANV-RESCUE] ... (under way)`). A member leaving an army post was sent the army's fight it already carried (self20 team 1, Grunt #1190); it is now asked its order once on leaving. self21 to 8:00: no order given again on either team; the one build cut is the commander turning on a Flea that shot it (`[ANV-SAFE]`). self22 showed one more: a constructor leaving a raid by `[ANV-SAFE]` was given the same move each tick of fire (`armck #1091 leave ... to (1378,2392)`, f=7305-7320); an order the unit already carries is no longer given again (self23 to 8:00: none twice).

#### `play_check.py`: the world against the engine
Pairs each unit and building a game finished with the same one (same kind, same order) in another game, by time:
an in-memory game against the recorded game its tape came from (the default), or any two games. The opening is
where the world is checked; once the games choose differently they part because of the choices. solo01 against
e2e003: lab 20 s / 22 s, first extractor 70 / 68, first Constructor Bot 72 / 73, first Tick 81 / 82.
`python -I tools/play_check.py runs/sim/solo01/g00 [runs/e2e003/g00]`

#### `perf_check.py`: the AI's time and questions at scale
Replays a recorded game through the current code (`decide`) and fails on any frame over the engine's 33.3 ms, any
fixed fact asked twice, or questions (and questions asked again) a unit in use above the first half's busiest minutes
(see
[Engine questions](#engine-questions-what-the-ai-asks-and-when)). `--cost` measures what one look of each kind costs
(its 99th percentile) and fails when it is above `LOOK_MS`. Must pass before every install.
Each frame is timed by the replaying thread's own CPU cycles (`core-rs/src/clock.rs`, `decide --wall` for the wall
clock), so it can run while BAR is open: on the wall clock the owner's game made the same frames up to 7x slower (rs275
to 25:00, 41 frames over at 16:00 in one run, none in the next). Only the frame is timed so; the parts (`[ANV-TIME]
jobs`) stay on the wall clock, since a cycle read at every part's entry and exit doubled the time it measured.
`python -I tools/perf_check.py runs/rs275/g00:0 [--to 40:00] [--cost]`

#### `same.py`: a change of structure decides as before
Replays the gate tapes (rs275 team 0, the 1v1; rs278 team 8, an 8v8 of Anarvas) through the current code and keeps what
the AI decided: every order with its content (`decide --orders`, from `tape::note_order`) and the log without the lines
that hold time. `record` keeps that as a baseline in `runs/same/<set>/`; `check` replays again and fails at the first
order or line that differs, with its frame. A replay is deterministic (two replays of rs275 on one code differ only in
`[ANV-TIME]` and the start's load timings), so a difference was made by the change. Every step of a restructure passes
it before the next (base: 30,622 orders and 46,686 lines on rs275 to 25:00; 3,183 and 10,512 on rs278); a change of
behaviour records a new baseline in the same commit. See [architecture.md](docs/wiki/architecture.md).
`python -I tools/same.py check --to 25:00 --set base`

#### `ground_check` (`core-rs/examples/ground_check.rs`): a ground model against the engine's walks
Answers every walk a game asked the engine (the approximate path length) with the ground model in
`src/brain/ground.rs` and sets the two side by side: feedback before a model replaces an engine question. `--coarse`
checks the piece model the start reasoning walks on (`--block N` its piece size, `--to N` the first N walk ends only):
rs277, 544k walks, median 2.4% under the engine, 76% within 10%.
Since the builders' walks come from the same model: rs275, 854k walks, median 4% under, 79% within 10%; it also splits
the engine's "no way" answers by destination (rs275: 48,399, all walks with goal 0 to 8 points no walker stands on).
`cargo run --release --example ground_check -- ../runs/rs277/g00 --coarse`
`--route [N]` sets the courses (`Coarse::route`) against the engine's waypoints on the tape (`cmd 18 n 16`) and against the
walk's length: rs275, 19,473 courses, course over length 0.97/0.99/1.00 (p10/median/p90); the engine's waypoints (the
start of its walk only) lie 181 elmos off our course at the median, 715 at p90 (a piece's middle against the walker's
line).
`cargo run --release --example ground_check -- ../runs/rs275/g00 --route 20000`
`--at x,z` prints the slope of the 16-elmo squares around a point and whether each commander's move type stands on them:
why the game refused a start (rs279: the fifth AI's start at (1667.5,9519.5) stood on 0.261 beside a 0.852 square its
footprint covers).
`cargo run --release --example ground_check -- ../runs/rs279/g00 --at 1668,9520`

#### `sim_parts.py`: the economy model part by part
Sets each part `sim_check` starts from (income, draw, converters) against the engine's own measure at the same frame
(the deep capture's `d_res`), so a wrong forecast is traced to the part that is wrong from its first second.
`python -I tools/sim_parts.py rs124`

#### `hold_check.py`: a site's survival as priced, against what happened
Every pick prices a site with the share of a raid on it we win (`held=`, `won=`). This sets each price against the
building put there and whether the enemy killed it within the pick's horizon. `python -I tools/hold_check.py rs263`

#### `shots.py`: how weapons really land
Damage landed per shot fired against the def's damage, split by the target's speed and by the distance as a share of
range, over the deep capture: what the AI's `[ANV-LAND] share=` should read. `python tools/shots.py --weapon NAME`

#### `firing_range.py`: every weapon against every target, in the engine
A headless game with cheats where each attacker fires on each target (still and moving, near and far), and the damage
landed is set against what `Defs::dps_reach` assumes. `python tools/firing_range.py run runs/range1`, then `show`.

#### `overview.py`: every per-game tool on one run
Runs each per-game tool on a run and keeps its output (`runs/<run>/overview/`) for the live page, so all the work on a
game is on one page. `swing.py` runs it after every game. `python tools/overview.py rs218`

#### `gen_tape.py`: the tape's callback wrappers
Generates `core-rs/src/tape_gen.rs`: a recording and replaying wrapper for every engine callback the core calls, read
from the engine header's argument names. Rerun when the core starts calling a new engine function.

#### `gen_bindings.py`: the engine interface
Generates the Rust bindings of the engine's AI interface (`core-rs/src/ffi/`) from the engine's C headers: the
callback table's layout is the ABI, so it is never written by hand.

#### `wiki_refs.py`: the wiki's code references
Whether each `file.rs:line` in `docs/wiki/` still points at the code it was written for (the code at that line in the
commit that last wrote the reference, by `git blame`), and `fix` rewrites the stale ones to where that code stands now.
Code that changed since is placed by the function it sits in and listed with its likeness, to be read by hand. Run
after moving code: `python -I tools/wiki_refs.py check` (fails on any stale reference), `... fix`.

### The replay library (top players)

#### `fetch_leaderboard.py`: the official leaderboard
Saves the BAR leaderboard (Small Team, Large Team, Duel, FFA) as `ref/leaderboard.json`, reading the page's data
without running any of it.

#### `build_library.py`: the library from the best players
Downloads the most recent playable games of every leaderboard player, best ranked first, round-robin until the
library holds the number wanted.

#### `fetch_replays.py`: replays by preset and skill
Finds and downloads high-skill public replays this install can play back (duel, team, FFA; by skill, by map).
`python tools/fetch_replays.py ref/lib --preset duel --map "Hooked 1.1.1" --want 20`

#### `fetch_vsbots.py`: one human against several BARbs
Finds public replays where one human beat several BARb bots, and downloads the playable ones.

#### `rapid_extract.py`: files out of a game package
Extracts (or lists) files from a Rapid `.sdp` package in the BAR data folder: the game's unit definitions and scripts.

#### `run_replay.py`: play replays with the analyzer widget
Plays demos headless with the analyzer widget and keeps each one's `[REPLAY]` lines.

#### `replay_db.py`: every replay played once, into SQLite
Plays every downloaded replay once and stores the per-minute data in `runs/replays.db`, so no replay is played twice.
`python tools/replay_db.py run`; `status` shows progress per format.

#### `replay_deep.py`: the deep capture
Ingests the analyzer's full record of a replay (every unit's life, order, queue, state change, shot, position and
sight each second, economy, vision, wrecks) into `runs/replays_deep.db`. Raw files are kept gzipped, so a schema change
re-ingests without replaying. Also captures our own games (`capture`).

#### `replaylib.py`: questions over the deep capture
The query library the views use: who built what, when, where and with what; what each side had, saw and ordered;
where fights were and who won them. `from replaylib import Replay`

#### `replay_view.py`: one replay, building by building
The replay view the rules ask for before any change: `build` (building by building, both teams), `eco`, `unit` (one
unit's life), `fights`, `apm`. `python tools/replay_view.py build <id> --until 300`

#### `analyze_replays.py`: economy curves and milestones
Per-player development curves and milestone times from the analyzer's `[REPLAY]` lines.

#### `analyze_comm.py`: what commanders do
Where commanders stand minute by minute, what they do and build, when they are in contact and when they die, by
player kind.

#### `analyze_groups.py`: how fighters move together
From the deep capture: fighters linked when within weapon range of each other, the group sizes and whether they stand
on the enemy's half, per minute, for winners and losers.

#### `analyze_vsbots.py`: how one human beats several BARbs
The human's curve against the bots' (each and combined) and what the human built when.

#### `analyze_maps.py`: the maps as a player studies them
From the map archives: size, starts, extractor spots, base-to-base path and its narrowest choke, water, vents, wind.
Writes the JSON `check_game.py` reads.

#### `cluster_replays.py`: play styles found, not labelled
Each player-game as measured features, a Gaussian mixture with the cluster count chosen by BIC, each cluster described
by what sets it apart, with its replays, so a finding holds for the cluster whose replays show it.

#### `winprob.py`: win chance from a minute's state
A cross-validated logistic model per minute (extractors, incomes, army, labs, constructors) of who wins a 1v1.
Measurement only: `check_game.py` uses it to rank our gaps by the win chance they cost. The AI never reads it.

### Figures for this page

#### `make_live_gif.py`: the live page as a GIF
Screenshots the live page in a throwaway headless browser and pans through its sections (`docs/live_page.gif`).

#### `make_replay_gif.py`: one replay as a GIF
Every unit of both teams second by second from the deep capture, with clock, income and army (`docs/replay_analyzer.gif`).

#### `make_sim_gif.py`: the simulator as a GIF
Each 30 s forecast against the measured stores, from `sim_check --paths` (`docs/simulator.gif`).

#### `viz_replays.py`: the winners' curves against one of our games
What 1v1 winners have by each minute (median and middle half) next to one Anarvā game (`docs/replay_research.gif`).

#### `wiki_page.py`: the wiki as one page
Builds `docs/wiki/*.md` into one page with a sidebar, back-links, each decision loop's flowchart and code links
(GitHub Pages: `.github/workflows/wiki.yml`). `python -I tools/wiki_page.py --standalone`

#### `viz_units.py`: unit and placement figures
Which units winners build each minute, metal killed per unit type, and where winners place extractors, energy and
defences on a map, minute by minute.

## Where the core came from

Anarvā began as scripts on BARb, which is **CircuitAI**, an AI rlcevg began on 2014-08-11 for **Zero-K**, another
game on the Spring engine, adapted to Beyond All Reason later (917 commits, 186 of 292 dated source files from
2014-2016). It kept working across BAR's many balance changes because it reads every unit from the game's definitions
at run time.

Its age is also why Anarvā trusts no inherited rule. Several blockers we found were gates from that era that nobody
had revisited: a "goal build time" bound that kept every builder off extractor upgrades, an enemy-influence skip that
kept builders off towers at raided extractors, a factory value based on overflow that blocked the advanced lab for
good. Each became a computed decision ([AUDIT.md](AUDIT.md)), and on 2026-11-30 the whole core was replaced by the
Rust library: no CircuitAI code, no AngelScript, no generated fact tables. The old patch, scripts, configs and
release installers were removed from the repository; they remain in its git history.

## Install

You need Beyond All Reason installed and started at least once (so it has downloaded an engine).

### From a release

Releases for testing are on the [releases page](https://github.com/hclivess/anarva-bar-ai/releases). Windows: extract
`anarva-<version>-windows-x64.zip` and double-click `install.cmd` (`install.cmd -Uninstall` removes it). Linux: extract
`anarva-<version>-linux-x64.tar.gz` and run `./install.sh` (`--uninstall`, `--dry-run`). A tag `v<VERSION>` builds both
and publishes them (`.github/workflows/release.yml`, notes in `installer/NOTES.md`); run by hand with a tag, the workflow
rebuilds that release's archives.

### From source (developers)

- Build the Rust core: `cd core-rs && cargo build --release` (CI builds it, runs clippy with warnings as errors and
  the tests on every push: `.github/workflows/ci.yml`).
- Deploy with `tools/install.ps1`: it copies `core-rs/target/release/SkirmishAI.dll` into the `Anarva` AI folder and
  refuses, changing nothing, while a running BAR holds the library.
- To list Anarvā in the lobby: create an empty `devmode.txt` in the BAR data folder, restart the lobby, open
  **Settings → Developer** and untick **simple AI list**. It appears as **"Anarva stable"**.
- Test one game at a time: `python tools/swing.py runs/<name> --map "Comet Catcher Remake 1.8" --minutes 60`. It plays
  Anarvā (Armada) against BARb hard (Cortex), stops the game once we are behind on both economy and army, and then runs
  the post-game assessment: `tools/check_game.py` against the 1v1 winners (`runs/<name>/check_game.txt`), a crash's
  frames resolved to Rust lines (`tools/symbolize.py`), and the deep capture with the blind view of our losses
  (`tools/game_view.py`, `runs/<name>/blind.txt`).
- A change gets five such games: `tools/batch_vs_winners.sh rs087 rs088 rs089 rs090 rs091`, which ends with
  `tools/vs_winners.py` ranking the gaps to the winners.

### Why there is no macOS build

Beyond All Reason ships only for Windows and Linux, and BARb's native library exists only as
`SkirmishAI.dll` and `libSkirmishAI.so`.

## Questions and answers

**Can one player really beat six BARbs?**
Yes. Public replays show humans alone beating 3–14 hard BARbs, and BAR's own scenarios pit one player
against up to seven ([STRATEGY.md](STRATEGY.md) §22).

**Why not copy a pro's build order?**
Balance changes and every game differs. Anarvā takes the *reason* a strong player does something (what
it buys, what it costs, in which situation) and computes the decision from the live game. Their numbers
are only the yardstick that Anarvā's results are compared against.

**How does it know what each unit is good against?**
From each unit's facts (range, speed, weapons, targets, health, cost), set against the enemy units it
actually sees in this game by the square law. There is no counter table: not BARb's, and not one built from
replays. A table is a frozen rule, and the right answer depends on the enemy actually in this game.

**Does it use transports, nukes, cloak, cameras?**

- **Anti-nuke:** built when an enemy *could* have a missile by the time ours would be ready.
- **Nukes, tactical launchers and shields:** built when their value beats their cost.
- **Cameras:** placed where the loss heatmap shows unseen losses.
- **Not yet:** transports and cloaked infiltration (issues #28, #75).

**Does it work online?**
Yes. Only the player hosting the AI needs it installed (see [Anarva/README.md](Anarva/README.md)).

## More

- [FEATURES.md](FEATURES.md): what the AI does now, by module.
- [STRATEGY.md](STRATEGY.md) and [TACTICS.md](TACTICS.md): the reasoning (Sun Tzu, Clausewitz, Lanchester,
  replays).
- [AUDIT.md](AUDIT.md): every removed random number and constant, and what replaced it.
- [PROGRESS.md](PROGRESS.md): test log.
- [GitHub issues](https://github.com/hclivess/anarva-bar-ai/issues): open work. Every remark from the owner's
  games becomes an issue.
- Developer tools: the table under [The replay analyzer](#the-replay-analyzer); also `batch.py` and `run_match.py`
  (headless matches, including 1vN) and `analyze_maps.py` (map analysis).

License: GPL-2.0, the same as CircuitAI and Beyond All Reason, which this is derived from.
