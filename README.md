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
| Economy | metal and energy income, army, buildings, both stores, every 10 game seconds | `live_series.txt` |
| Decision timeline | what each lab made, what was finished, the builders' choice, the army's action, scouts, retreats | `[ANV-FAC]`, `[ANV]`, `[ANV-PICK]`, `[ANV-ARMY]` |
| Decision charts | the army's inputs (ours, BARb as we thought, BARb real, budget), builders' choices and lab output per minute, compute time per part | `[ANV-ARMY]`, `[ANV-PICK]`, `[ANV-FAC]`, `[ANV-TIME]` |
| Checks | each minute: stall or waste, stores, incomes, extractors, army ratio, movement, trades, idle builders and labs | `[ANV-CHECK]` |

## How Anarvā is developed

Owner's design, 2026-11-26. Phase 1 runs now; phase 2 starts once Anarvā beats BARb hard in 1v1.

```mermaid
flowchart TB
    subgraph P1["Phase 1 - now"]
        direction TB
        L1["1v1 + swing-stop + spectator + log<br/>Anarvā vs BARb hard<br/><code>tools/swing.py</code>"]
        L2["1vN + swing-stop + spectator + log<br/>Anarvā vs N x BARb hard<br/><code>swing.py --n1 N</code>"]
        L3["Owner's games<br/>chat remarks -> GitHub issues<br/><code>docs/owner_feedback/</code>"]
    end
    subgraph P2["Phase 2 - after BARb is beaten"]
        L4["Self-play + spectator + log<br/>Anarvā vs Anarvā<br/><code>swing.py --opp Anarva:anarva</code>"]
    end
    Y["Yardstick: the 1v1 winners' median curves<br/>metal, energy, army by minute<br/><code>runs/replays.db</code>, <code>swing.py --yardstick winners</code>"]
    A["Awareness: what the AI knows, every 30 s<br/>army position, spread, forward share; squads, pickets;<br/>commander; map spots; sight; radars; known enemy<br/><code>[ANV-AWARE]</code>"]
    G["Offline analyst (gradient boosting)<br/>game-minute states -> next-minute swing<br/>ranks where to work; never inside the AI<br/><code>tools/analyst.py</code>"]
    S["Rust brain <code>core-rs/src/brain</code><br/>live values from unit facts and the game;<br/>no constants, dice or fitted weights"]
    C["Engine interface <code>core-rs</code><br/>unit facts, world state, orders"]
    P1 --> Y
    P2 --> Y
    A --> Y
    Y -->|"swing: below the winners at minute t"| G
    G -->|"where to work"| S
    L3 -->|"issues"| S
    S --> C
```

| Part | State | Where |
|---|---|---|
| 1v1 lane (swing-stop, spectator, logs) | running | `tools/swing.py`, spectator agent notes in `docs/spectator/` |
| 1vN lane | available, not yet run | `swing.py --n1 N` |
| Owner's games | running | `docs/owner_feedback/`, GitHub issues |
| Self-play (phase 2) | available, waits for a 1v1 win | `swing.py --opp Anarva:anarva` |
| Yardstick: winners' curves | running | `swing.py --yardstick winners` (24 Armada bot-lab 1v1 wins) |
| Awareness | running | `[ANV-AWARE]` every 30 s |
| Offline analyst | first fit: R2 0.85 on held-out games (6787 game-minutes, 539 games, mostly older builds) | `tools/analyst.py` |

## How it decides

Anarvā is one Rust library (`core-rs/`) that the engine loads as `SkirmishAI.dll` / `libSkirmishAI.so`. The engine
interface (`ffi`, `game`, `engine`) reads unit and weapon facts from the game's own definitions at start (`defs.rs`)
and the world each frame (`world.rs`); the decisions are in `brain/` (start, economy, construction sites, army). The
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
- Short of a resource, every job slows by the same share (a stall slows all, it stops none). Upkeep is paid first.
- A finished producer adds its income; a finished lab starts drawing for what it makes.
- Converters run only on energy above the team's converter level (`mmLevel`, read live); stores cap, the rest is lost.

Every 5 game seconds the game logs `[ANV-SIM]`: the state, its 30 s forecast, and the engine's measured draw next to
the model's. `sim_check` replays every logged state through the same code the AI runs and sets it against the harness
truth, so a change to a forecast is checked on every logged game before a single game is played. Reading the
converter level off the game, for example, cut the energy error from 901 to 249 (rs122) without a game.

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

There is no release of the Rust core yet: a release follows once Anarvā wins its 1v1s. Until then, build from source.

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
