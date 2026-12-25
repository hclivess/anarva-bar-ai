# Anarvā — a new AI and a data lab for Beyond All Reason

Two things in one repository:

- **A new AI.** It decides everything from the live game: values computed from unit facts and measured
  state, with no dice and no hand-picked constants. It is written in Rust (`core-rs/`) and talks to the engine
  directly; no BARb, CircuitAI or AngelScript code is left in it.
- **A BAR data lab.** Hundreds of top-player replays are played back headless and stored in one SQLite database:
  economy by minute, every unit built with time and place, kills by attacker and victim, commander tracks. The
  figures below come from it, and so does every claim the AI's decisions rest on (see [Replays: the yardstick](#replays-the-yardstick)).

## Contents

1. [What it is](#what-it-is): the name, where it stands, the live page
2. [Install](#install)
3. [How it decides](#how-it-decides), and [what it asks the engine](#engine-questions-what-the-ai-asks-and-when)
4. [How it is developed](#how-it-is-developed): games in memory, real games
5. [Models, each checked against the engine](#models-each-checked-against-the-engine): economy, world, engine parity, decision replay
6. [Replays: the yardstick](#replays-the-yardstick): the analyzer, what the winners do, armies
7. [Tools](#tools): [every gate](#every-gate), every tool, one section each
8. [Documentation](#documentation): every other document and wiki page
9. [Background](#background): where the core came from, questions and answers

## What it is

### What "Anarvā" means

*Anarvā* comes from the Sanskrit *anarvan*: unrestrained, boundless, irresistible. In the Bhāgavata
Purāṇa (6.10), Anarvā is one of the generals who served under Vṛtrāsura, among the asura commanders
(with Namuci, Śambara, Puloma and others) who led his armies against Indra's devas. The name is the
design. BARb plays by arbitrary constraints: hand-tuned cutoffs, fixed timers, dice rolls, a build order
from a table. Anarvā removes them. Every choice is argued from the situation in front of it.

### Status

![What 1v1 winners have by each minute, and where Anarvā stands](docs/replay_research.gif)

*1v1 winners from top-player replays (blue: median, band: middle half) against one Anarvā game versus BARb hard
(orange). Regenerate with `python tools/viz_replays.py --game runs/<batch>/gNN`.*

**Anarvā does not reliably beat BARb** (2026-12-23). Real games against BARb hard_aggressive with the code of v0.4.1
before its start-choice fix (c2166c0): won 32:12 and 24:23 as Armada on Comet Catcher Remake (v1a81, v1a82), lost 37:03
as Armada on Mariposa Island (v1a83), won 25:32 as Cortex on AcidicQuarry
(v1a84, where BARb barely developed), won 29:19 as Legion on Shore_to_Shore_V3 (v1a85, where BARb hardly played). v0.4.0
played five short ones on Avalanche 3.4 (runs/check_040, runs/cmp040_new_1..4): one win (6:17), one loss (10:47), three
stopped unfinished at 12:00 or 15:00, one of those far behind. v0.3.0 won one (v1a79, 23:55) and lost one, the owner's
game (runs/owner_1221), at about 27:30. Wins in memory games are not wins against
BARb: the memory games do not yet match the real ones (§ Simulate in memory). Each game is in [PROGRESS.md](PROGRESS.md),
each spectator's note in `docs/spectator/`.

**Latest game** (v1a37, c4cdd02): lost at 30:08. Against the three players who won 1v1 on this map
(`runs/replays.db`; they won on tier 1 by 10:06-18:00) it is under them two minutes running from: energy income 1:00,
army 2:00, metal income and extractors 3:00. Extractors 5 from 4:00 to 7:00 against their 9-11 at 5:00; army at
6:00-10:00 1,450 metal against their 4,718. Metal lost 57,220, killed 10,272, thrown away 9,779.

**The faults still open, by metal** (from the deep capture of v1a37):
1. The army never attacks and dies piecemeal at home: 28,357 of fighters lost for 10,272 killed, every attack valued
   under staying.
2. Tier 2 late and the wrong kinds: 20,490 of Januses and Turtles lost for 3,155 killed. Changed since (a kind's record
   is its own exchange; a decision carried out is given its job), shown in memory, not yet in a real game.
3. The economy at half the winners' from 3:00: the lab first with no extractor.
4. 9,779 metal thrown away on one tier-1 lab.
5. Fighters sent one at a time as scouts: 45 dead, 7,909 metal.
6. 103 of 306 losses to a killer neither in sight nor on radar.

**How a change gets in** (2026-12-09): worked out in memory (the real Brain behind a world model, both teams, 30 game
minutes in ~40 s), then [the install gate](#the-install-gate-toolsgatepy): the decision gate's ratchet and
`perf_check`. It refuses on `decide`, `conflict` and `perf_check`; the
other gates above their bar are printed as work (today: `scouting` and `radar` fail in memory, six counts above the
bar). The decision gate also runs on every real game, in `overview.py` and on the live page.

**Goal:** first 100% of 1v1 games against BARb hard, then one Anarvā against six BARbs on every map type.

### Watching a game live

![The live page for v1a83 on Mariposa Island: who was ahead, the battlefield, what decided the game and its largest problems](docs/live_page.gif)

*`python tools/live.py`, then <http://localhost:8790> (`?run=<run>` for one game; the newest by default). It reads the
game's log and the harness files, asks again every 5 s while a game is played, and never touches the game. Recorded from
v1a83 (Mariposa Island, Anarvā as Armada against BARb as Cortex, lost at 36:56). Regenerate with
`python tools/make_live_gif.py --run <run>`.*

The first screen says which game it is, how it stands or ended, who is ahead and since when, what decided it and what
cost us most. The bar at the bottom is the whole game: drag it, or use the keys, and everything on the page shows that
moment. Every table and log is behind a title further down. All of it, and what each part is read from:

| Section | What it shows | From |
|---|---|---|
| Header | the result or the clock, the map, both sides with their factions and BARb's level (`hard aggressive`), and in a sentence who led and since when | `[HARNESS] RESULT` and `stats`, the start script; `story.head` |
| At m:ss | metal and energy income, army, buildings, extractors and metal killed of both sides at the moment shown, beside the players who won a 1v1 on the same map at that minute (or a line saying our library has none) | `[HARNESS] stats`, `runs/replays.db`; `winners` |
| Largest problems | what cost us most, ranked by metal: fights lost, constructors and extractors lost, income under every same-map winner's, stalls | `story.problems` |
| What decided it | the lead changing hands, the costliest fights and where, the first tech 2 and 3 labs; each a jump to its time | `story.moments` |
| Battlefield | the ground, every unit at the moment shown (the game's own icon for its kind, in its side's color; every icon on the field is named under the map, and beside the unit when zoomed in), zoom and drag; what was lost lately, our orders (scouts, retreats, the army's target), start box and starts, each switched on or off | `live_map.txt`, `live_units_hist.txt`, `[ANV-START]`, `[ANV-SCOUT]`, `[ANV-SAFE]` |
| Units on the field | every kind each side has, by role; point at a kind and its marks light up on the map while the rest fade | `live_units_hist.txt` |
| The game over time | metal income, energy income, army, extractors, metal killed and lost, with the same-map winners in grey; click a chart to go to that time | `live_series.txt`, `runs/replays.db` |
| More figures | one small chart per stat, every 10 game seconds, in groups: Economy, Combat and movement, Build power, Conversion and reclaim, Produced and wasted, Sight and sensors; a stat the game lacks is named on one line; totals by team | `live_series.txt` (further stats from games of 2026-12-08 on); older: unit history x defs, `[ANV-SIM] conv=` |
| What Anarva decided: timeline | what each lab made, what was finished, the builders' choice, the army's action, scouts, retreats | `[ANV-FAC]`, `[ANV]`, `[ANV-PICK]`, `[ANV-ARMY]` |
| What Anarva decided: charts | the army's inputs (ours, BARb as we reckoned it, BARb real, budget), builders' choices and lab output per minute, compute time per part | `[ANV-ARMY]`, `[ANV-PICK]`, `[ANV-FAC]`, `[ANV-TIME]` |
| Checks minute by minute | each minute: stall or waste, stores, incomes, extractors, army ratio, movement, trades, idle builders and labs | `[ANV-CHECK]` |
| Cover | each minute: the metal of our buildings inside a radar of ours over all of it, the buildings outside every radar, how long ago a building of theirs was in sight | `[ANV-COVER]` |
| Care | each minute: our extractors standing, the metal of hit points missing on what was not hit for a minute, our builders and how many repair, reclaim or stand idle, our resurrectors, the share of our dead they have fielded against us (`turned=`, which an attack's loss is charged with where we do not hold the field after), the stance | `[ANV-CARE]` |
| Jobs given | every job given to a builder, at the order (a decision carried out is followed to it) | `[ANV-GO]` |
| Yards kept clear | a build order whose builder would stop inside one of our labs' yards, sent behind a move to a point in reach outside it (`Brain::build_order`, the one place every build order goes through) | `[ANV-YARD]` |
| One holder per unit | every part that orders a unit (the job pick, rescue, safety, eating a lab, the turrets on a lab frame, the D-gun) takes it first through `Brain::take` with its task's metal-equivalent value: free or its own, taken; held by another part, only for more value, and the old task's job, claim, plan and spend are let go in the same step. Freed on idle, on a fight or rescue's end, an eating's end and a lab frame's finish | `[ANV-TAKE]` (taken from another part), `[ANV-KEEP]` (refused) |
| Chain of command | command gives every finished unit to one branch (`Brain::assign`: economy, production, army, scouting); every order passes `Brain::chain` with the part giving it and goes out only from the unit's commander (`Brain::commander`: its branch's head, the part command handed it to, or within the army the chase, raid, scout or micro holding it). Any other part's order is refused, never sent (owner, 2026-12-11: "do you know what happens to subordinates who do not obey orders in the army?"); a refusal is an order its giver should not have tried, to reach 0 (docs/wiki/decision-chain.md) | `[ANV-CHAIN]` per minute: `refused=part>commander:n` |
| What each draws (in memory) | the world model's truth every 5 s: each builder and lab, its position, what it builds and its metal/energy draw; one holding orders and drawing nothing, its first order and what stands in its yard (`id:name!order[yard=...]`), to set the forecast's flows against | `[HARNESS] draws` |

## Install

You need Beyond All Reason installed and started at least once (so it has downloaded an engine).

#### From a release

Releases for testing are on the [releases page](https://github.com/hclivess/anarva-bar-ai/releases). Windows: extract
`anarva-<version>-windows-x64.zip` and double-click `install.cmd` (`install.cmd -Uninstall` removes it). Linux: extract
`anarva-<version>-linux-x64.tar.gz` and run `./install.sh` (`--uninstall`, `--dry-run`). A tag `v<VERSION>` builds both
and publishes them (`.github/workflows/release.yml`, notes in `installer/NOTES.md`); run by hand with a tag, the workflow
rebuilds that release's archives.

#### From source (developers)

- Build the Rust core: `cd core-rs && cargo build --release` (CI builds it, runs clippy with warnings as errors and
  the tests on every push: `.github/workflows/ci.yml`).
- Deploy with `tools/install.ps1`: it copies `core-rs/target/release/SkirmishAI.dll` into the `Anarva` AI folder and
  refuses, changing nothing, while a running BAR holds the library.
- To list Anarvā in the lobby: create an empty `devmode.txt` in the BAR data folder, restart the lobby, open
  **Settings → Developer** and untick **simple AI list**. It appears as **"Anarva stable"**.
#### Why there is no macOS build

Beyond All Reason ships only for Windows and Linux, and BARb's native library exists only as
`SkirmishAI.dll` and `libSkirmishAI.so`.

#### Playing online

Only the player hosting the AI needs it installed (see [Anarva/README.md](Anarva/README.md)).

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
| Which job a constructor takes | seconds until the job pays back at *shadow prices*: read from one count, the economy model's forecast of what the binding input lacks each second (the engine takes a build step only with both resources held, `CUnit::AddBuildPower`): metal is worth nothing while it overflows, energy is above the converter floor only while it binds, and a job without a yield (lab, turret) is paid from stock and then income |
| How much energy | the energy needed to spend the metal we earn, at the energy/metal ratio of what our factories build. Converters' draw counts as surplus, not need |
| How many constructors | enough to claim the unclaimed extractor spots within the horizon (walk + build per spot), and only while we are not weaker than the enemy army we know of |
| Strength | each known enemy unit counted once, on the same Lanchester measure as ours: sqrt(dps × health). A commander's D-gun counts at most the target's health per shot, no faster than its reload or than the energy income pays for the shot (rs124: BARb's commander D-gunned our attack while it read as one tenth of its force) |
| When to tech | the upgrades' return over the producer life measured in this game (each upgrade earns from when it stands, at all our build power) must beat what the same metal buys as army |
| Reclaiming our own plants | only when a plant we can build now (not vent-bound) makes more energy per metal, and energy stays in surplus without it |
| Faction | from the commander that actually spawned: a random side resolves only then. Before frame 0 (the start), a lobby's `Random` side is read as the engine drew it (`Game::team_side`), not from the script: the script still says `Random`, and the start was sent to (0,0) with no commander known (the owner's 7v7 on All That Glitters, 2026-12-10) |
| Seeing them | an eye is a unit made to see (it moves and sees, no gun, builds nothing: its def's facts), sent each time it is made or stops to the point of their side looked at least lately per second of its flight (`[ANV-EYE]`), a look only when its flight is worth an order's share of the churn gate's minute (6 s), and a route of looks queued in one decision while the route's flight stays under 10 s (`then=` legs, `s=` seconds); the Air Plant searches one facing (its units fly, so it has no door) |
| The Juno's pulse | a building whose hand-fired, stockpiled blast kills what the game marks killable by it (`customparams.juno_kill` or `mine`): a shot is worth the metal it kills of theirs, and for a radar or jammer the sight of our army it gave them, less ours in the blast; fired by an attack order at the place, when one is worth its shot's metal and energy (`[ANV-PULSE]`); what a shot hit is not aimed at again until seen (`eyes::pulsed`), built when its blasts over the horizon beat its cost (job kind `pulse`) |
| The anti-nuke | a building whose weapon stops shots in flight over the ground it guards (`WeaponDef_getInterceptor`, `getCoverageRange`): worth what of ours their nukes would kill over the horizon and it stops, less its cost and the missiles the game stocks it with by itself (job kind `antinuke`). Their nukes known (`Brain::nukes_known`): every unit of theirs seen, on radar or heard (a ghost) that carries a weapon an anti-nuke stops (`WeaponDef_getTargetable`), and a nuke that landed on ours with no launcher known counts as one (`[ANV-NUKE]`). Each launcher fires from now, one blast each stock time, each aimed where it kills the most of ours that no anti-nuke ready by then guards (the engine's falloff on what each has left). With a nuke known it rides in every decision (`with_threat`), never built as the least bad; with none it is weighed at its cost and no site is sought. v1a66: two Apocalypses (26:03, 29:49), blasts at 33:07 and 36:07 (35,605 metal, the Commander), no Citadel built; it was weighed only in the spending branch, last at 22:21 |
| A jammer's cost to us | a jammer of theirs we know (its position and its def's radius) is charged with each loss of ours to a killer we neither see nor hear standing within its radius plus the killer's reach (`[ANV-JAM] f= <kind>#<id>@(x,z) hid <ours> killed by unseen #<id>: hid= known= worth= again=`); the attack, the raid and the Juno's pulse value it at that metal per second known, over the time they would take to put it back |
| The opening | no fixed opening (owner, 2026-12-08: "remove static openings"): the start from the value of the spots it reaches (`choose_start`), a start our allies sent before us left to them, and every building the same live decision as later on (`decided`) |
| An attack against a raid on our base | the attack is valued at the worse of their two answers: their army guards the target, or it raids our base while we are away (the square law's course of the raid, `Force::raided`). Against the raid, the attack also weighs turning back to meet it (`back=1` in `[ANV-ATT]`) and takes the better; priced as if our army never came back, their 8.8k raid read 116k-186k lost at home and our army 6.6 times theirs stood on defend (the gate game, 2026-12-11) |
| Where a member stands in a fight | at its ground reach of the target (`form_up`); one that can't shoot ground (a Falcon) stands behind the deepest row that can, covering the body from their air. Placed at its reach of 0, the gate game's Falcons led each attack into their towers: 53 of 135 lost in 13:20-17:00 |
| A gun heard, not seen | the shot's direction (the engine sends it seen or not) narrows the ghost to the line from the hit toward the gun, within its reach; a miss on that line starts the ghost again. Placed at the middle of its reach round the hit, Punishers 1,300 away read 400 away and the army attacked the empty middle for ten minutes |
| Reclaiming wrecks | one area reclaim, never one order a wreck: over a paying job, the wrecks nearer than the map's own rocks and trees within the builder's reach (six single reclaims of 12-30 metal wrecks churned a Construction Vehicle, sim rb1c 15:59); with nothing that pays, the whole field short of the nearest armed foe's reach (a circle of the build reach held one wreck each time: 11 orders to a Resurrection Bot, the gate's game 2026-12-11) |
| The enemy's tier | their tier is the floor of the `techlevel` of what we have seen of theirs; we go up once theirs is seen above ours (the forecast of what they could have spent unseen never closed in 30 real games, sim es23) (owner: "enemy going t2 and t3 are your greatest worries"; details in [builders.md](docs/wiki/builders.md)) |

Every builder choice is logged with its alternatives (`[ANV-PICK]` lines: the job taken and the best job
of each other type, in seconds), so each economic decision can be read from the log.

Every decision, page by page: [docs/wiki/index.md](docs/wiki/index.md) (see [The decision tree](#documentation)).

### Team games: what one process shares

The engine loads the library once per process: every Anarvā of a game runs on one thread in one copy of it. A fact of
the map is made once and shared by all of them: a move type's pieces (`Ground::coarse`, kept by what they rest on:
the ground's facts, the mover and where it stands, `SHARED`), and the start searches (`START_SEEN`). Each AI made its own
pieces in the owner's 7v7 on All That Glitters (2026-12-10): 14 x 0.94 s on frame 1. The first AI of a side reasons
where the other side starts from their box (`[ANV-THEIRSTART] ms`, each step's time); the box's reading had their
commander alone (no fighters, no constructors), every place it did not walk to read as ours, and the search took 35 s
before frame 0 (g7v7a replayed); with their fighters and constructors from the box's nearest point, 1.1 s, the same
guess.

### Engine questions: what the AI asks, and when

Anarvā sees the game only through the engine's callback table: every unit's position, every def, every path length,
every build check is a question to the engine, and each one costs time on the frame the game is waiting for. A player
reads the map once and looks again only where something happened; the AI is held to the same. Both this question layer
and the tape that records it are Anarvā's own, written with the Rust core (71aa2a5, 2026-12-01); nothing of it came
from BARb.

In short:

- A fixed fact (a def, the ground, the map, the wind's range) is read once and kept; a changing fact is asked again
  only for a named reason: an engine event, a building landing near it, or moving state read each update.
  Move types with the same move data (slope, depths, class, depth modifiers) share one ground: the pieces and fields
  are made once under the first of them (`Ground::canon`; 15 grounds for 25 move types, the pieces 0.9 -> 0.5 s before
  frame 0 on the vs113 tape, every start candidate and economy line the same).
- A walk ends where the walker can stand (a lab's door within its fighters' range, an army at the target's footprint).
- A builder keeps the rest of its best order as a plan (`[ANV-PLAN]`) and weighs every job again only when the game is
  not where the plan said it would be. A waiting builder is weighed again only when its inputs changed, and each
  re-weighing logs what moved (`[ANV-PLAN] ... weighed again: wrecks+base+enemies+claims+economy`).
- Who builds first when we are short is one side-wide decision at each round's end (`Brain::priorities`,
  `[ANV-PRIO]`): BAR's high/low build switch (`unit_builder_priority.lua`). The jobs are ranked by value per metal
  over the share still to put in, and the best are kept high while the income and the store over the horizon pay
  their full draw. The rest go low and build from what the high ones leave. It is decided again when any unit's work
  changes: a unit high on the work it had stays high to its end, and one left low is raised once its draw fits
  (`high_low`; until 2026-12-22 low lasted to the work's end, and 11 of 17 extractors in sim ev_2 took a median of 74 s
  against 20 s). Only a changed switch is sent, by the unit's own commander. Memory plays the gadget (`play.rs` `priority_update`). Owner, 2026-12-20: "unfinished at once
  and stalling is a death sentence ... this plus ignoring priorities".
- No frame cap (removed 2026-12-04): a long pick is not spread over frames; it shows in `perf_check` and
  `[ANV-TIME]` and is fixed by bounding it by what changed. `[ANV-SEARCH]` counts each builder's job searches a minute
  and how each ended (a job, help, reclaim, nothing while helping).
- It is checked offline on the decision tape: `decide <game> --check` (`[ANV-ASK]`, `[ANV-ASK-AGAIN]`,
  `[ANV-ASK-ALL]`) and `perf_check.py` (no frame over 33.3 ms, no fixed fact asked twice, no growth a unit).

The rule table (every fact, when it is read, what makes it asked again, where), the measurements behind the walk rule,
every check, the builder's plan and the frame budget: [docs/wiki/engine-questions.md](docs/wiki/engine-questions.md).

## How it is developed

Owner's design, 2026-11-26. Since 2026-12-03 every change is judged first in memory: the real brain against itself
behind the world model (`play`, no engine), its record read by the same tools as a real game's, against the same
winners. A real game (with its spectator) is played whenever one is needed (owner, 2026-12-07), to check the world model and the brain
against the engine. Phase 1's real-game lanes below run when needed.

**Judging a change, in memory (the loop):**
1. **A tape of a map the winners played.** The comparison is with the players who won 1v1 on the same map
   (`runs/replays.db`), so the tape must be recorded there. A run's map is the `Current map:` line of its infolog.
   Supreme Isthmus v2.1 has 3 1v1 winner games: tapes `runs/rs276`..`rs279`, `hv001` (rs279 has the `T` lines).
   All That Glitters (rs275, e2e003) has none: use it for speed (`perf_check`), not for a comparison.
2. **Play it:** `cd core-rs && cargo build --release --target-dir target/tools3 --examples`, then
   `./target/tools3/release/examples/play.exe ../runs/rs279/g00/tape_0.txt ../runs/sim/<name> --teams 2 --minutes 8`
   (8 game minutes in about a minute). `ANV_ORDERS=1` lists every order given over another.
3. **Against the players:** `python -I tools/vs_winners.py --minutes 8 runs/sim/<name>`: the run's own map by default
   (the tape game's `script.txt`, which the world model copies beside the logs); `--map "<map>"` to name another.
   The opener (what stood before the lab, lab time, first fighter) and each minute's income, army and bank, ours
   against the winners' quartiles; the largest gap is the next thing to work on. For a winner's game building by
   building, read `built` in `runs/replays.db` (`replay_view.py` covers only the deep-captured replays).
4. **Is the world right?** `python -I tools/play_check.py runs/sim/<name>/g00 runs/rs279/g00` (the opening against
   the recorded game) and `sim_check` for the economy model. What the world does not model is listed under
   [The world model](#the-world-model-games-in-memory): don't judge those parts there.
5. **Speed:** `python -I tools/perf_check.py runs/v1a42/g00:0 --to 21:00` and, for what grows with the units on the map, the 8v8 tape `runs/g8v8b/g00:0 --to 22:00` must PASS before an install; a 60-minute
   game in memory (both teams) runs in 0.78 s a minute or less (owner, 2026-12-07).
6. **A real game whenever one is needed** (`tools/swing.py`, with its spectator) to check the world and the brain
   against the engine. The goal (owner, 2026-12-07): 10 wins in a row against BARb hard, the 2v1 first, then the 1v1.

```mermaid
flowchart TB
    subgraph P1["Phase 1 - now"]
        direction TB
        L0["In memory: the brain against itself<br/>behind the world model, from a tape<br/><code>examples/play.rs</code>"]
        L1["real game when needed<br/>Anarvā vs BARb hard + spectator<br/><code>tools/swing.py</code>"]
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
| 1v1 lane (swing-stop, spectator, logs) | a real game whenever needed | `tools/swing.py`, spectator agent notes in `docs/spectator/` |
| A game's code | every game keeps its commit; a win is tagged | `tools/swing.py` refuses to play code under `core-rs` that is not committed, writes `runs/<run>/code.json` (`commit`, `at`), and on a WIN tags that commit `win-<run>` and pushes the tag: `git checkout win-v1a44` is the code that won v1a44 |
| 2v1 lane (two Anarvā against one BARb) | running since v2a01 (2026-12-07) | `swing.py --n0 2`; each AI's lines end ` @t<team>`, split after the game into `infolog.txt` / `infolog_t1.txt` (`split_log`, `infolog_all.txt` kept whole) |
| 1vN lane | available, not yet run | `swing.py --n1 N` |
| Owner's games | running | `docs/owner_feedback/`, GitHub issues |
| Real self-play (engine) | available | `swing.py --opp Anarva:anarva` |
| Yardstick: the same map's 1v1 winners | running | `vs_winners.py --map "<map>"`, `swing.py` |
| Awareness | running | `[ANV-AWARE]` every 30 s |
| Offline analyst | first fit: R2 0.85 on held-out games (6787 game-minutes, 539 games, mostly older builds) | `tools/analyst.py` |

### Real games

- Test one game at a time: `python tools/swing.py runs/<name> --map "Comet Catcher Remake 1.8" --minutes 60`. It plays
  Anarvā (Armada) against BARb hard (Cortex) to its end, marks where we first fell under the same-map 1v1 winners on
  both economy and army (`--stop` brings the early stop back), and then runs
  the post-game assessment: `tools/check_game.py` against the 1v1 winners (`runs/<name>/check_game.txt`), a crash's
  frames resolved to Rust lines (`tools/symbolize.py`), and the deep capture with the blind view of our losses
  (`tools/game_view.py`, `runs/<name>/blind.txt`).
- A change gets five such games: `tools/batch_vs_winners.sh rs087 rs088 rs089 rs090 rs091`, which ends with
  `tools/vs_winners.py` ranking the gaps to the winners.

## Models, each checked against the engine

Anarvā plays the game forward in its head the way a player does, and every model it uses is set against the engine:
against the game's own record (what happened), and against the engine's own source code (what the rule is).

| Model | Code | What it forecasts | Checked by |
|---|---|---|---|
| Economy | `core-rs/src/brain/sim.rs` | metal and energy, second by second, 30 s ahead | `sim_check` on every logged state; `sim_parts.py` part by part |
| World | `core-rs/src/play.rs` | whole games with no engine: economy, building, labs, movement, sight, combat | `play_check.py` (the opening against the recorded game); a real game whenever needed |
| Ground | `core-rs/src/brain/ground.rs` | walk times by slope, water and terrain | `ground_check` against the engine's walks; `parity.py speed` against its code |
| Wind | `core-rs/src/game.rs` (`wind_forecast`), `play.rs` (`wind_step`) | the wind over the planning horizon; the wind each frame; BAR's block of wind defs on a calm map (avg < 5) | `parity.py wind`, `parity.py forecast` against the engine's code |
| Flanking | `core-rs/src/flank.rs` | a hit's damage by the side it lands on (1x the side a unit faces to 2x behind it in BAR) | `parity.py flank` against `CUnit::GetFlankingDamageBonus` |
| Unit scripts | `core-rs/src/cob.rs` (Recoil's COB VM, ported), `play.rs` (`Script`), `build.rs` (`offline_cob`) | when a mobile builder stands ready to build (`INBUILDSTANCE`), from its own compiled BAR script run frame by frame; the script the game runs is chosen as BAR's `unit_script.lua` chooses it (a Lua script of the same name wins) | `cob_check` against `play.rs`'s measured poses; `world_gate.py` against the recorded games |
| Decisions | `core-rs/src/tape.rs`, `examples/decide.rs` | what the current code would decide in a recorded game | `decide --check` (the replay gives the game's log back); `same.py` |

### The economy simulator

![The simulator against v1a14: every 5 game seconds the AI's 30 s forecast of its metal and energy stores, against what the stores did](docs/simulator.gif)

*v1a14 (Comet Catcher Remake 1.8): 213 forecasts, mean error 30 s on of 175 metal and 378 energy. Orange is the forecast made at
the clock, faint orange the five before it, blue the store the harness measured. Regenerate with
`cargo run --release --example sim_check -- ../runs/<run>/g00 30 --paths ../runs/<run>/sim_paths.csv` (in `core-rs/`),
then `python tools/make_sim_gif.py --run <run>`.*

A player reads the bars and works out the next half-minute in their head ("start the lab now and energy runs dry in
20 s"). Anarvā does the same with a model: `core-rs/src/brain/sim.rs` plays our economy forward second by second by the
engine's own rules, from the state `Brain::sim_state` reads off the live game.

- A job starts when its builder reaches the site, and draws build power × cost / build time of each resource.
- A shortage is shared in turns, not given to the oldest: the income comes in a lump each half second (the slow update), and frame after frame every builder that can pay a whole step takes one, in creation order, until the lump is gone (Recoil `CUnit::AddBuildPower`, a whole step or none; v1a42 0:25-0:55, the store empty with one producer: the commander got 18% of its steps and the Vehicle Plant 19%, where oldest-first gave the commander all and forecast its extractor in 17 s; it took 33); the upkeep is cut by its share, and an extractor's unpaid upkeep costs its metal (`CUnit::SlowUpdate`).
- A finished producer adds its income; a finished lab starts drawing for what it makes. A planned building's upkeep (an
  extractor's 3 energy/s) joins the upkeep, and its metal is made only while that upkeep is paid, as for what stands.
- What it throws away is counted (`Out::m_spill`, `Out::e_spill`): metal over a full store, and energy over a full store
  or turned into metal a full metal store throws away (the gadget converts with no look at the metal store,
  `game_energy_conversion.lua`:295-317). Both are free to any job that draws them: a lab or a turret never reads its
  free energy below `spill_e`, the energy thrown away while the jobs under way run, spread over the lab's time left
  (self44: `eFree=0` with 27.8 e/s thrown away; spread as a rate over the lab's whole life, gate23 f=1 read `eFree=30.0`
  with no job given and put the lab 20th in the opening). Energy costs its full price in each second of the run it binds,
  each second set against its own spill, so the price is the full one over the share of seconds that bind (self46: 14
  Bot Labs on `pE=0.99` with 1654 e/s spilled; set run mean against run mean, a spill later cancelled an empty store now,
  gate23 9:22 `pE=0.017` at 0/1800 and 12 of 20 extractors ordered into an empty store). A converter is worth only the
  metal the store keeps (self47: 62 converters into a full store).
- A lab draws only while its queue holds an order (Recoil `CFactory`): an empty lab, and a builder guarding it, draw
  nothing in the forecast (self48 f=42000: 185 m/s forecast against 37 spent; self49: 141 against 153). An order still
  on its way to the engine counts as held (`lab_queued`, v1a09 f=3166).
- Converters run only on energy above the team's converter level (`mmLevel`, read once: an AI team's never changes, `game_energy_conversion.lua`:432-443); stores cap, the rest is lost. A
  finished building adds its storage to the stores (a Solar +50 energy).
- A step that only repeats the one before is not played again. When the stores did not move and nothing started,
  finished or was made, every step up to the next event (a flow's start, a job done, the lab's next constructor) is the
  same one, and those steps are added at once; with no job left, they run to the horizon. A step with nothing running
  jumps only to the next job's start (a builder still walking): to the horizon, every plan whose first job lay a walk
  away finished nothing (gate16 f=1, the extractor first `got=0`). gate14 replayed, f=30166: 211k
  steps in 143 plan runs fell to 116k, every pick the same. A store moving by the same amount each step repeats it too,
  while its input covers every job and the upkeep: jumped to the first of its next event, the store no longer covering
  them (falling), its cap (rising) or the converters' level (gate14 replayed, f=33662: 201,923 steps in 236 runs fell to
  25,186, the frame 47 -> 29 ms; sim_check unchanged, 89 / 124).

Every 5 game seconds the game logs `[ANV-SIM]`: the state, its 30 s forecast, and the engine's measured draw next to
the model's. `sim_check` replays every logged state through the same code the AI runs and sets it against the harness
truth, so a change to a forecast is checked on every logged game before a single game is played. Reading the
converter level off the game, for example, cut the energy error from 901 to 249 (rs122) without a game.

### The world model: games in memory

**BARb in memory** (`--barb <BARb's AI dir>`, `core-rs/src/host.rs`): the opponent team, and with `--teams 3` on the
tape of a game against two each team its start script gives to BARb (`play::barb_teams`), is BARb's own `SkirmishAI.dll`,
loaded and called through the same callback table the engine gives (answered from the tape and the world model), so
the in-memory opponent is the one we play in real games, not a copy of our brain. **A game against it does not repeat**:
BARb's worker threads hand their answers back on whichever frame they finish, so one seed played twice parts within
the first minute (sim hc3 against hc3r, 2026-12-15: BARb's commander's guard order at f=1937 against f=1939; 16:13 lost
against a draw). Our side is deterministic; each game against BARb is one draw of many, so a change is judged by its
mechanism in the logs and by counts over several seeds, never by one game against another. BARb reads its configs from the
game archive (`game_config=1`): `python -I tools/game_files.py "<game version>" LuaRules/Configs/BARb runs/game_files`
extracts them from BAR's rapid store (`versions.gz` -> `<md5>.sdp` -> `pool/`), and play looks there (or in
`--game-files <dir>`). BARb asks every def fact of every def, more than our core asks, so a real game recorded from
2026-12-09 on reads all of them once at load (`read_defs`, the tape's `# read_defs N ms` line; a callback the engine
leaves unset is skipped). An array question asked at another size is answered from the tape's full answer (`any_size`;
the centre heightmap from the corners, as `CReadMap::UpdateCenterHeightmap`). `ANV_ASKTRACE=<team>` prints every question
and answer of one team; a fault inside the hosted AI prints `FAULT <code> at hosted AI +0x<offset>`.

The real brain, one per team, plays against a world model instead of the engine: alone (`--teams 1`), against
itself (`--teams 2`), or in alliances as the tape's setup sets them (`--teams 3` on a 2v1 tape: two allies against one; allies share sight, read each other as friendly and see the starts sent before theirs). The fixed facts (unit and weapon defs, the map, its ground and metal spots, the wind range, the
converter level, the setup) are the engine's own answers on a recorded tape. The world plays out the rest by the
engine's rules: economy (make, upkeep, extraction = the def's share x the spot's metal, the wind as the engine walks
it (every 15 s the last vector pushed by (rand-0.5)*most and clamped to [least, most], smoothstep between: Recoil
`EnvResourceHandler`), answered to `Map_getCurWind`, BAR's converters, stores), building (build power x 1/buildTime a second, paid in all-or-nothing steps), labs, straight-line movement at
the def's speed, sight and radar, and combat (each weapon's damage to the target's armour class x salvo, per reload, at
the unit's set target when in range (BAR's set-target, as the brain gives it), else at the nearest).
It leaves the same record as a real game: team 0's log in `<out>/g00/infolog.txt` (team 1's in `infolog_t1.txt`) and a
summary per minute in `play.txt`. 30 game minutes of self-play, both teams, in ~40 s (the gate game, 2026-12-09; self09 ran 8 minutes in ~20 s, 25x real time; the brain's own work
is nearly all of it). With no engine in the loop every millisecond in `[ANV-TIME]` is ours, so the world shows where
the AI's time goes: a site search for 3 Floating Converters took 19 s on land (self06), now answered at once when the
map has no water deep enough (`closest_site`, the deepest point read once), and the rings of offsets it searches are
kept per radius.
At an empty energy or metal store the world pays as the engine does within one slow-update cycle (`World::cycle_paid`): Recoil `CUnitHandler::SlowUpdateUnits` slow-updates `n/15+1` units a frame in creation order, each adding its make and paying its upkeep for half a second, all or none (an extractor unpaid extracts nothing), and each builder draws its step a frame, all or none. Read as "oldest first over a smooth income", the lab took it all and seven extractors made nothing for four minutes (sim t2g: 2.0 metal/s 2:00-4:00); with the cycle, 4.8 / 8.9 / 15.8 metal/s at 2:00 / 3:00 / 4:00 (sim t2h). A metal shortage goes through the same cycle since 2026-12-12: the step is one check of both inputs (`AddBuildPower`), and v1a51 with metal at 0 paid one share of both (0.34 of the metal pulled, 0.35 of the energy). Paid to the oldest first, the oldest jobs' energy ran on at 18 energy per metal against 12 for all, and the store emptied in 3 s (sim rd15b 19:38).
Water is modelled only as far as depth: a site needing water fails at once on a map without it.
A stop that empties a queue raises the unit's idle event in the same frame, as Recoil's `ExecuteStop` does
(`FinishCommand`; 146 of v1a76's 233 stops and 72 of v1a75's 146 went idle in that frame). Memory raised none: a
Resurrection Bot stopped by its safety stood with no look to give it work, and the gate's game stopped on `idle`.
A unit walks at its def speed times the engine's ground factor (`ground::speed_mod`, Recoil `CMoveMath::GetPosSpeedMod`
with the move direction): tanks and bots by uphill slope x `slopeMod` (downhill free), the water's cost and
`GetDepthMod` under water; hovercraft by the slope on land and at full speed on water unless the water hurts too much
(`noHoverWaterMove`); ships only where the water is deep enough; all times the terrain type's speed
(`Map_getSpeedModMap`). The brain's walk fields cost each step the same way. `tools/parity.py` checks it against the
engine's own functions. A tape recorded before 2026-12-04 holds none of these facts: the factor is 1 there.
Make and upkeep come in each unit's slow update (every 15 frames, half a second's worth, the upkeep all or nothing
beside the builders' steps: Recoil `CUnit::SlowUpdate`), so a stall cuts extraction as in the engine.
A builder's order on a finished building ends at its slow update, as Recoil's `CBuilderCAI` ends it, and only then is it
idle. Each frame runs in the engine's order (the tape's `F f`, `E 3 f`, then the frame's events): the brain's update reads
the world as the last sim left it, then the sim runs and its events are told. The brain's orders are applied at the
start of the sim after the update that gave them: an AI's command goes out as a net message. That is the floor of
the delay; past it each order waits `Play::order_delay` more frames, the net's way measured in the tape's game (vs115:
28 frames at the harness's ~60x speed; `--order-delay`). So the late idle meets the next order there too (gate14).
**On events, not frames** (2026-12-07, owner: "nothing will be per-frame"). The world jumps from event to event
(`Play::advance_to`): between two events every flow is constant, so the stores, the builds and the reclaims are
integrated over the span in one step, and the next event is computed (a store reaching empty, full or the converters'
level; a build or reclaim done; a walk's arrival; a reload; an enemy able to come into reach, `calm`; a pending order;
a slow update with sight to redraw). A walk is planned whole when it is ordered (`Trip`): legs cut at each ground
square, frame by frame as the engine steps it, one event at its arrival. A builder's first step is paid on the frame it
starts, as Recoil's `CBuilder::Update` steps it then (`start_build`); the frames after are the flow's. The driver
(`examples/play.rs`) calls a brain only at its `Brain::due` frame and the world only at its own: the update of frame f
reads the world as frame f-1 left it, then the world steps to f and tells its events, the engine's order. Checked against
the per-frame world it replaced (vs113 tape, both teams): every birth and finish the same to the frame until the first
fight (4:50), the one-frame drift of a build paid in shares where the old world paid it whole or not at all. Off by
one, the drift compounds: an LLT done a frame late missed a slow pass and sent the commander to another spot.
Since 2026-12-11 the Brain reads an interceptor (an anti-nuke's rocket, `WeaponDef_getInterceptor`) as firing at missiles only, never at a unit (`defs.rs` zeroes its damage); read as a gun, the sim's Fortitude killed our commander (rb2a, lost at 27:22), and the Brain counted an anti-nuke as a tower. The world model itself still does not: `play.rs` reads every weapon's tape damage with no interceptor test, fires a stockpiled weapon as an ordinary gun every stock time (a silo's missile at one target, its blast only for drift) and stops no missile in flight, so nukes and the anti-nuke's worth are judged only in a real game (2026-12-17). Also since 2026-12-11: a lab begins its unit only while the one square under its build point is clear (Recoil `CFactory::StartBuild`, `GroundBlocked(buildPos, this)`), and the units on it are told to stand aside (`BuggerOff`), walking off before their own orders. Before, anything standing on the lab's whole footprint held it, and the hosted BARb's Bot Lab, ringed by its builders, held from 5:00 (sim vb42e on the v1a42 tape: its army 480 metal at 12:00 against the real BARb's 4,565; after, sim vb42h: 3,385, energy 738 a second at 10:00 as in the real game). The hosted BARb is given its tape side's commander, its def found through the tape's names (before, only loaded defs were searched and it got the Armada Commander). Modelled since 2026-12-07: BAR's extractor denier (an extractor order refused near an allied extractor unless it stands exactly on it), the stacking of a stronger extractor on a weaker one and the old one's refund at finish (`unit_mex_upgrade_reclaimer`); before, every Moho order failed in memory (sim self153: 9 `[ANV-DROP]`, none built). Wrecks are modelled since 2026-12-08: a death leaves its def's wreck, reclaimed step by step into the store's room or raised by a resurrector, the raise's energy in the team's use and pull and cut youngest first like a build (rez06, paid beside the books: the 30 s forecast at 6,488 energy against 0, energy bias +891; rez08 in the books: -110). Since 2026-12-18 a game in memory gives each team its own allyteam when the tape's teams share one (g8v8b, 8v8: both commanders started in one box as allies), and BARb takes its options and side only from a BARb block of the script, else the real games' (`profile=hard`, Cortex); a tape that never asked `getWeaponDefs` is answered one past the highest weapon def it names (BARb read a null weapon table at start). Tapes that host BARb: v1a35 (Comet Catcher, 8192x6144), v1a29 (Canis River, 7168x7168), g8v8b (All That Glitters Extended, 15360x10240). Tapes from before 2026-12-07 (Supreme Isthmus hv001/rs277-279, All That Glitters vfy280/e2e*) have no metal layer and stop at frame 0 (`Map_getResourceMapRaw`), and every Hooked tape (smk800, rs167-rs199) has no corner heights either: a small map needs a new tape. Not modelled (don't judge these here): rocks and trees (only wrecks are features, so a map's reclaim, weighed by the labs since 2026-12-09, is judged only on a real game's tape: `decide`; a unit's reclaim is modelled since 2026-12-06: its health going, its whole metal back at the end) (geothermal vents (a feature): a vent-only kind stands only where the tape's engine gave it a site (`Map_findClosestBuildSite`), none on Comet Catcher Remake 1.8; before 2026-12-06 Geothermals stood anywhere (self73: 92 of them)), pathing (a cliff is no detour, and a builder our buildings wall in still walks out: v1a07's commander, walled in for 6:30 in the game, built on in memory), acceleration and turning,
projectile flight (a shot lands at once; its accuracy is modelled since 2026-12-11 as an expected share, no dice: a target on the move drifts its speed times the shot's flight to its def range, and the shot lands the share of that drift its body and blast cover, the Brain's `defs::dodge`; a bomb, told by its type `AircraftBomb` since the tapes hold no `WeaponDef_isDropped`, reaches only its blast and is never dropped on a flier, Recoil `CBombDropper`. Before, 30 Shadows killed 131-323 of ours in a 30-minute game, Banshees in flight and units on the move among them, where the same-map winners' Shadows kill buildings; after, 9; a shot's energy is paid since 2026-12-08: a weapon with an energy cost fires only when the store holds it and takes it, Recoil `CWeapon::UpdateFire`, `Team::shot_e`; Armada's Welder, Jaguar, Platypus, Sentry, Overwatch, Beamer and the commander's D-gun among them), experience (health, fire rate, BAR's range growth), build slope, water beyond the depth test, a death script's length (a corpse stays listed one frame and answers questions as it stood), air (cloak modelled since 2026-12-19: wanted and paid from the energy store, a unit is out of every foe's sight, on its radar unless stealthy, until it fires (128 frames) or a foe stands within its decloak distance, Recoil `CUnit::UpdateCloak`),
stockpiles, the D-gun, idle engagement by move state (an idle unit chases a target within its range plus `200 x moveState^2` and returns on its leash, Recoil `CMobileCAI::GenerateAttackCmd`, MobileCAI.cpp:1217; a mobile unit takes its lab's move state unless its def sets one, Unit.cpp:359-363, the Hammer holds position, armham.lua:22: the model's idle units fire only at what is in reach, 2026-12-06). Modelled since 2026-12-15: an attack, in reach of a target running from it, follows at 1.1 times the target's speed toward where the target will be in 80 frames (Recoil `CMobileCAI::ExecuteObjectAttack`, `targetBehind`; before, two Blitzes halted at 0.9 of their reach behind a lone Incisor and fell to it, sim hm2 f=14196-14923); and a fighter guarding a unit that a foe hit in the last 40 frames attacks that foe first, the guard standing after it (`CMobileCAI::ExecuteGuard`, `pushAttackCommand`; a builder's guard has none; the unit keeps its last attacker as `CUnit::SetLastAttacker` does, allies not kept). Before, a Blitz guarding the Solar a Grunt was due at stood by while the Grunt killed it (sim hh3, #1399 on #1189). Not modelled yet: the engine's stop in reach of a target that does not run (`StopMove`). Found against the engine's source (2026-12-04 audit, Recoil and BAR master), still to model:
- sight and radar: circles, where the engine traces rays over the ground from `losHeight`/`radarHeight`; radar off
  when deactivated, stunned or jammed;
- combat: no splash, no veterancy (the flanking bonus is played: `core-rs/src/flank.rs`, below)
  (health and reload grow with experience); weapons fire at enemies in range whether seen or not;
- a basic Solar Collector closed by a hit: modelled since 2026-12-23 (`defs::Shut`: no energy, half damage once folded, open
  8 s and its script's turn after the last hit). The same shutdown of jammers, spies and targeting facilities is not;
- construction decay (modrules: a frame left 9 s decays);
- build start: modelled. A mobile builder's stance is its own compiled script (`scripts/Units/<name>.cob`, the one BAR's `unit_script.lua` gadget leaves compiled), run frame by frame by `core-rs/src/cob.rs`, a port of Recoil's COB VM, and called as the engine calls it (`StartBuilding` at each slow update until `INBUILDSTANCE`, `StopBuilding` when it lets go; 2026-12-21). The commanders keep their measured `Pose`, and a lab's yard opening its measured frames, which BAR's scripts match within a frame (`cob_check`). Not yet: a builder's own pitch on a slope, the stance for reclaim, repair and raising.
- the opening's pace: the world built vs110's first minutes about a third sooner than the engine (sim op111 against the
  tape, 2026-12-07); the engine's two-update make (`CUnit::UpdateResources`) is modelled since vs112, the activation's
  delay before an extractor extracts is not.

### Engine parity: our models against the engine's C++

Each model of an engine rule is compiled against the engine function it copies: `tools/parity.py` cuts the function
out of the engine source the games run (`ref/recoil`, tag 2026.09.03), verbatim, compiles it with g++ and sends both
the same cases. It covers the ground speed of every move class (`CMoveMath::{Ground,Hover,Ship}SpeedMod`,
`MoveDef::GetDepthMod`), the wind frame by frame (`EnvResourceHandler::Update`), the wind forecast (the engine's walk
run 4,000 times) and the flanking bonus hit by hit (`CUnit::GetFlankingDamageBonus`, with the engine's `isqrt`). Its first run found the forecast 0.4-0.5 high: the engine blends the wind's vectors between
readings, not its strengths. Details under [`parity.py`](#paritypy-core-rsexamplesparityrs-our-models-against-the-engines-own-c).

### The decision replay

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
- A hang replays too. The tape is written out at every update and at the start of every job search, so a game stuck
  inside the AI's update leaves every question up to the search it stuck in, and the replay stops at the same place.
  Written every 30 frames, gate20's hang at 18:10 (f=32702) lost its last two updates, and no replay could reach it.
  - It decides from the game as it really was up to the first changed order. After that the real game went on without
    the new orders, so later decisions are read against what actually happened, not what would have.
  - When the changed code asks the engine something the game never asked (a path to a new site), the tape has no
    answer. A neutral one is given (a path's straight line, a build site's place asked), and the replay lists every such miss at the end.
- The tape's format (`core-rs/src/tape.rs`), one record a line:
  - `F <frame>`: a new update (`F -1` is the init);
  - `E <topic> <n>...`: an event, as the engine gave it;
  - `D <i> <question>`: question number i, the first time it is asked;
  - `K <i> <n> <answer>`: the answer to the n-th asking of question i in this update, written only when it differs
    from the last answer written for i;
  - `T <callback> <calls> <ns>`: the engine's time answering that callback in the update just ended; replayed, each
    answer spends that mean, so a replayed frame costs what the live one did;
  - `END`: the recording stopped.
- A question the game never asked gets the last answer written for it, else a neutral one (a path: the straight line; a build site: the place asked),
  counted as a miss and listed at the end.
- `shared <key>` answers carry what one AI hands another in the same process: the starts the allies loaded before it
  sent (`Anv_allyStarts <ally>`, as a player sees the allies' markers; `tape::shared`). `decide --shared
  "Anv_allyStarts 0=x,z,x,z"` replays a decision as if those had been there.
- `decide <game> --sites` sets every build site we work out (`build.rs`) beside the engine's recorded answer and prints
  each that differs as `[SITES]`, with what we hold as standing there.
- The game's names file (`language/en/units.json`, `names::read`) is on the tape since 2026-12-23. An older tape has none:
  the replay's chat then names units by their codes (`armpw`), and `[ANV-INIT] names of kinds` says how many had a name.
- `python tools/gen_tape.py` regenerates the callback wrappers (`src/tape_gen.rs`) after the core starts calling an
  engine function it didn't call before.

## Replays: the yardstick

### The replay analyzer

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

![v1a14 from its deep capture: every unit of both sides, with BARb's units faint where we had no sight of them](docs/our_game.gif)

*v1a14, Comet Catcher Remake 1.8: Anarvā (Armada, orange) against BARb hard (Cortex, blue). BARb's units are drawn solid while we
had them in sight, hollow on radar only, faint unseen (`d_pos.los`). From 4:00 our army was the smaller (10:00: 2,716
metal against 3,460); at 11:00-12:00 it lost 34 units (2,697 metal) to Thuds east of the base, and at 14:10 the base fell. Regenerate with
`python tools/make_replay_gif.py --id ours-v1a14 --out docs/our_game.gif --step 6`.*

**The tools that read it** are under [Tools](#tools): [The replay library](#the-replay-library-top-players) (playing back, storing, the replay view) and [Assessing our games](#assessing-our-games) (ours against the winners).

**How Anarvā uses it.** The replays are the yardstick and the source of reasons, never an input to the AI. Before
any decision is changed, a winner's game is laid out building by building next to one of ours (`replay_view.py
compare`); the question is what situation the player was in and what the choice bought them. That reason is turned
into a decision computed from the live game. The observed number, timing or build order is never copied, and the AI
reads no table made from replays. After each test batch, `vs_winners.py` ranks where our games fall furthest outside
the winners' spread, and the next change targets the top gap.

### What the replays say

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

**Where they build** (Comet Catcher Remake 1.8, the map of our 1v1s, 3 winning players, both start sides overlaid, growing minute by minute):

![Build heatmap on Comet Catcher](docs/heatmap_comet_catcher.gif)

By minute 16 the three winners hold extractors over the whole map (32.7 each). Their energy stays packed at the two
starts, and their defences (27.3 each) spread over the middle and the extractor fields.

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

### Armies: Anarvā against the 1v1 winners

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

## Tools

Every tool in `tools/` and `core-rs/examples/`, one section each, grouped by what it's for. Python tools run from the
repo root (`python -I tools/<tool>.py ...`), the Rust examples from `core-rs/`.

### Every gate

Every gate the code must pass, in one place. **Refuses** withholds the stamp (`tools/install.ps1` needs a passing
`tools/gate.py` stamp newer than every source file of `core-rs`, or `-Latest`, the owner's standing word); **work** is printed above its bar
(`tools/gate_baseline.json`), largest first, and worked before any detail; **real** runs on every real game too.

| Gate | Tool | Fails on | Kind |
|---|---|---|---|
| `tests` | `gate.py` (`cargo test --release --lib` in `core-rs`, and `tools/tool_tests.py` for the tools) | any test failing: each fixed failure has one that fails when it comes back, with its opposite case (owner, 2026-12-22: "can you add a test so this failure doesnt creep back in? you should add a rule to alway sdo that"). First under the rule: `walk_tests` in `ground.rs`, a walk over open ground is the line between its ends (274 elmos read as 527 without the fix) and a cliff is still walked round | refuses |
| build | `gate.py` | the library or the in-memory game does not build | refuses |
| in-memory game | `gate.py` | the 36-minute in-memory game (ours against BARb hosted from the engine's own library on its tape side, `runs/sim/gate`) does not finish | refuses |
| won in memory | `gate.py` | the 36-minute in-memory game against hosted BARb does not end in our win (since 2026-12-11; before, the gate's game was against our own Brain, and the hosted BARb's lab was held by a footprint-wide yard test the engine does not make) | refuses |
| BARb profile | `gate.py`, `swing.py` | BARb's own load line (`Load script: ...script\<profile>\init.as`) not `hard_aggressive`, the profile the owner plays and every memory game meets: the gate's game refuses, a real game is printed as no result against it. Read from the log, never from the setting: v1a74-v1a78 and the gate's game met plain `hard` while called hard_aggressive (2026-12-21) | refuses, real |
| `decide` | `decision_gate.py` | a decision made and dropped (`[ANV-BELOW] below nothing` then `no job for it`); every decision of a pick dropped; a decision carried out and the builder sent elsewhere before its job was given (`[ANV-GO]`): to help a lab, to a wreck, to nothing | refuses, real |
| `conflict` | `decision_gate.py` | a building of ours reclaimed while the same kind is ordered; any lab of ours reclaimed | refuses, real |
| `flip` | `decision_gate.py` | the army's stance reversing (since 2026-12-10, the owner: the army going back and forth) | refuses, real |
| `reverse` | `decision_gate.py` | any subject of any subsystem going back and forth (one subject's lines in one frame are one decision, its state the last line's word and the kind it names, so `carried armrad` / `carried armsolar` counts and a pick's reading and result do not; they name no kind and no subsystem; a subject that reached the place it was sent to and was sent on to another, `to P` / `at P` / `to Q`, is not going back) (since 2026-12-10) | refuses, real |
| `swing` | `decision_gate.py` | any weighed number (`key=value`) of any subject of any tag crossing zero and back 10 times or more in a game minute: a value that hangs on a sliver of its inputs (the first of a key in a line only; since 2026-12-10, the owner: "we need an anti-swing gate") | refuses, real |
| `rate` | `decision_gate.py` | a minute with more decisions (orders given) than 1.2 observations' worth (`RATE`, orders an engine event): `[ANV-RATE] orders= ev=` | refuses, real |
| `opening` | `stop_gates.py` | a 4th extractor begun before three buildings of another kind (owner: "BUILD MORE THAN 3 MEXES THE FIRST THREE BUILDINGS = GATE FAIL") | refuses, told as the game plays on |
| `stall` | `stop_gates.py` | our energy stalling at any moment: `[ANV-STALL] ... energy begins` (the engine paid less than was pulled), or the store under one frame's income in the Brain's 5-second `[ANV-SIM] e=` (the engine's stats come once a minute; v1a53 stalled 1:15-1:46 between them unseen); before it, every job whose draw would empty the store before an energy producer could answer it waits, logged `[ANV-EWAIT] f= u= e= path= waits: def@s:short`, each hold `[ANV-EHOLD]` and each draw given `[ANV-EGIVE] ... low=` (the lowest the balance stands in its window), all from the side's one energy decision (`Brain::e_decide`) | refuses, told as the game plays on |
| `t2`, `t3` | `stop_gates.py` | no lab of tier 2 finished by 30:00; of tier 3 by 54:00 | refuses, told as the game plays on |
| `comp` | `stop_gates.py` | a stage (composition.py's windows) with a class of the army (tier, air) more than 20% (`COMP_ROOM`) under every same-map 1v1 winner's, in share and in metal both; more than the winners is no fault (owner, 2026-12-16) | refuses, told as the game plays on |
| `commander` | `stop_gates.py` | our commander not recognised at the start (`[ANV-INIT] ... ourCom=-`) | refuses, told as the game plays on |
| `start` | `stop_gates.py` | our start refused or sent as (0,0) (`[ANV-START]`) | refuses, told as the game plays on |
| `boost` | `stop_gates.py` | our first constructor finished with no assist of the commander to a lab before it (`[ANV-ASSIST]`) | refuses, told as the game plays on |
| `flee` | `stop_gates.py` | a builder of ours ordered away from foes (`[ANV-SAFE] ... leave`) except to cover it reaches alive (`to_cover=1`, `t_go` short of `t_die`: the nearest of our fighters or towers; owner, 2026-12-17): raiders are answered where they stand, never by running anywhere (owner, 2026-12-10) | refuses, told as the game plays on |
| `noradar` | `stop_gates.py` | the game reaches 3:36 with no radar tower of ours finished (owner, 2026-12-10; 2:30 since 2026-12-11; 3:00 since 2026-12-12; +20% since 2026-12-14) | refuses, told as the game plays on |
| `spill` | `stop_gates.py` | any metal of ours thrown away: the engine's `m_excess` rising at all (owner, 2026-12-10) | refuses, told as the game plays on |
| `comments` | `comment_gate.py` | any function of the Brain (`core-rs/src/brain/**`) without a comment above it, or any job branch (`return Then::...`) without one (owner, 2026-12-10: "EVERY PART OF THE DECISION TREE MUST HAVE A COMMENT OTHERWISE YOU WILL RUN IN CIRCLES"); run first in `gate.py` | refuses |
| `duplab` | `stop_gates.py` | a second lab of a kind we already have, begun or finished before 32:00 (40:00 less 20% since 2026-12-14; owner, 2026-12-10: "DUPLICATE LAB: INSTANT GAME ENDING GATE TRIGGER UNLESS IT IS MINUTE 40 OR MORE"; fires on v1a40 7:13, v1a52 13:24, v1a43, v1a49) | refuses, told as the game plays on |
| `insub` | `stop_gates.py`, the sim itself (`examples/play.rs`) | any `[ANV-INSUB]`: an order from a part of the Brain that is not the unit's commander (`Brain::chain`), refused and never sent (owner, 2026-12-11: "ADD A NEW GATE: ANY 1 INSUBORDINANCE INSTANTLY ENDS A RUNNING GAME OR A SIMULATION"; sim chain6 stopped at 2:05 safety, 4:29 raid, 7:28 chase, 12:28 scout, each fixed by the part ordering only units it commands) | refuses, told as the game plays on (`[HARNESS] STOP insub`) |
| `apart` | `stop_gates.py`, `core-rs/src/brain/command.rs`, the sim itself | a unit deciding apart from the side's one plan: any `[ANV-APART]`, an order the standing plan (`Brain::close_plan`) did not give that unit (its part, and for a build or a plant's unit the very thing), or a plan that leaves out a finished unit that takes orders; and any work given before a plan is made (`[ANV-COMMAND]`). The order is refused (owner, 2026-12-14: "make this a hard rule, add a hard gate that triggers game end when units decide separately") | refuses, told as the game plays on (`[HARNESS] STOP apart`) |
| `door` | `stop_gates.py`, `core-rs/src/brain/mod.rs` | a lab's way out built on: any `[ANV-DOOR]`, a building of ours put up in the doorway of a lab, ours or an ally's, or a lab of ours put up with its own doorway built on; an extractor is let be, it stands on its metal or nowhere (owner, 2026-12-24: "AGAIN YOUR T2 LAB IS BLOCKED") | refuses |
| `dear` | `stop_gates.py`, `core-rs/src/brain/jobs/energy.rs` (`dearer_energy`, checked in `build_order`), the sim itself | any `[ANV-DEAR]`: an energy producer ordered while a builder of ours could put up another delivering an energy for less over what is left of the horizon: its cost at the side's prices (`Eco::cost`) over the energy it brings from when it stands, after its build by our fastest builder that can and the wait for its energy in the store; a vent producer is not counted, a tide only where a stand is known (owner, 2026-12-17: "add a new hard gate around this efficiency, chosing the less efficient route triggers it", after v1a62's 163 Solars at 7.75 metal per energy/s where the Fusion gives it at 4.88) | refuses, told as the game plays on (`[HARNESS] STOP dear`) |
| `line` | `stop_gates.py`, `core-rs/src/brain/est/walk.rs`, the sim itself, and in the source `tools/line_gate.py` (run by `gate.py`) | any `[ANV-LINE]`: a walk the Brain timed along the straight line because the ground did not know the unit's move type; in the source, any division by a unit's plain speed outside the walk doors without an `// along:` note naming where its length comes from (owner, 2026-12-15: "we are adding a new hard gate against walking in straight lines. a gate that terminates the game", after the opening timed constructors across cliffs) | refuses, told as the game plays on (`[HARNESS] STOP line`) |
| `decider` (source) | `tools/decider_gate.py` (run by `gate.py`) | each decision of the side weighed in one function only: the energy a draw may take in `Brain::e_decide` alone (with the round's ledger `e_round`, every draw admitted this round counted). Any call of its means (`e_short`, `e_answers`, `e_answered`, `answer_by`) outside it, or a function by a deleted decider's name (`e_unpaid_*`, `lab_unfed`, `eco_committed`) (owner, 2026-12-16: "there should be one decider" / "delete all other than the central decider", after five energy checks apart let the store run empty, sim ym3 4:21) | refuses the install |
| `ruledout` | `stop_gates.py` (after the game: it needs where they truly began, from the in-memory truth or the deep capture) | an `[ANV-RULED]` look ruled out a start of theirs within their commander's build reach of where that commander began. Sim jq3: a look 670 from their start with sight 635 ruled it out unseen; their base was then read at (5403,1483), 2,000 from it, and the army hunted that guess from 5:32 to the end (0.37 metal killed per metal lost). A look now rules a start out only when its sight held the start's whole build reach | refuses |
| `diverge` | `stop_gates.py` on every real game, and `gate.py`'s `diverge` step on the newest real games of one code | memory against the real game (owner, 2026-12-18: "memory divergence doesnt have any gates? add gates on both metal, energy and any other divergence"). The real game's code (`code.json`) is played at least 4 times in memory in today's world on its map (`mem_of.py`); any quantity of `diverge.py` - metal and energy income and store, army, buildings, units, extractors, constructors, labs, metal killed and lost, stall seconds, the army's modes, every `[ANV-*]` tag's rate - whose real value at a minute lies outside every memory game's fails. No tolerance: the memory games' own spread is the scale. v1a59-v1a68 against od37's memory: 80 of 857 quantity-minutes outside (10:00 metal in store 1,600 against 0-932; 12:00 constructors 14 against 18-25; 15:00 extractors 21 against 23-40). Fewer than 4 memory games of the code fails too | refuses |
| `misjudged` | `stop_gates.py`, a real game as a memory one (`fight_close.py` reads the fights) | a fight forecast closed with what happened: the first strike or defend the stance sent for a gain (`[ANV-STANCE] ... lost= killed=`, its forecast kills over its forecast losses) whose members (`[ANV-SENT]`) lost more metal, by its end (walk and fight, or the squad's next act), than was killed within the walk's length of the place, and more than the forecast losses. Gate od103 11:12: a squad of 23 sent with `ours=7942 theirs=6028` lost 1,333 metal to Rogues and Thugs; in 4 memory games (fc_od104) the forecast losses ran 0.35x and kills 0.26x what happened, and the largest fights lost 2-50x their forecast losses to Thugs, Rogues and Mammoths the forecast never counted. Added on the owner's word of 2026-12-18 ("write gates around it") | refuses |
| `overrated` | `stop_gates.py`, as `misjudged` | the game's fights together, forecast as a gain, lost more metal than they killed. Added with `misjudged` | refuses |
| `unclosed` | `stop_gates.py`, as `misjudged` | a fight sent whose forecast can't be closed: the stance said its forecast but not who went (no `[ANV-SENT]` line). Added with `misjudged`. Also a raid party sent while the one before it was never set against what it did (`[ANV-RAIDP] sent` twice with no `[ANV-RAIDB]` between): 51 of 178 parties, the ones that died to the last unit (sims cor_n59_0-7) | refuses |
| `priced` | `stop_gates.py` (after the game: the deaths come from the in-memory truth or the real game's decision tape) | a forecast closed with what happened: a builder of ours killed within its job's own seconds after an `[ANV-RECLAIM]` or `[ANV-PICK]` that priced its death there at none (every `*risk=` of the chosen job at 0, or none carried). Added on the owner's word of 2026-12-18 ("add any new gates you think might be worth it"): over 8 memory games on v1a64's tape 71 of 419 reclaims priced at no risk died inside the job, 106 of 690 priced under a tenth; v1a63 lost 42 builders within a second of being kept at work | refuses |
| `asking` | the core counts (`cause::Asking`), `stop_gates.py` on every game, `calls_gate.py` on two late games | questions in more than one frame of any 30 (`cause::ASK_FRAMES`), our own look-ups and the engine's alike, named by who asked: `[ANV-ASKING]`; one early frame is enough (owner, 2026-12-24: "1 per 30 max gate") | refuses |
| `dud` | `stop_gates.py` (the harness's `juno_n`, or the in-memory truth's `pulse` lines) | Junos fired (`[ANV-PULSE] fires`), a shot had time to land, and none killed anything all game: 85 shots told in v1a62-v1a78, 0 kills, the order was one the engine refuses (owner, 2026-12-24: "youve never used juno"). Mines are not in `juno_n` | refuses |
| `lean` | `stop_gates.py`, a real game as a memory one | the leanness limits read from the game's own `[ANV-TIME] jobs` lines: any game minute whose calls of all parts exceed `perf_check.ALL_MAX` (35,000) or one part's reach `PART_MAX` (390). perf_check judged only the two gate tapes, so v1a63 played on at 71,028 calls a minute; added on the owner's word of 2026-12-18 | refuses |
| `trade` | `stop_gates.py` (after the game: the in-memory truth, or the real game's deep capture `ours-<run>`) | metal of theirs killed for each of ours lost, finished units, to a minute's end, under every same-map winner's at that minute who had lost as much by then, by more than 20%. Added on the owner's word of 2026-12-18 ("add as many new gates as needed"): od89, 20 memory games, ran 0.52-0.60 at 8:00-9:00 against the winners' 0.84-0.86 | refuses |
| `kind` | `stop_gates.py` (as `trade`) | a fighting kind of ours (armed, mobile, builds nothing) that killed less metal for its own lost than every winner's fighting kind that had lost as much by the same minute, by more than 20% (none had: no evidence, no fault). The owner: "your unit composition and micro are fucking garbage" | refuses |
| `paid` | `stop_gates.py` (as `trade`) | a kind of theirs that killed more of ours, for the metal of it they fielded, than any kind of theirs earned against a same-map winner while none of it had died (0.7x on Comet Catcher), by more than 20%: what beats us answered with nothing (od89: Levelers, Reapers, Brutes and Cortex light laser towers at 1.0-1.2x) | refuses |
| `still` | `stop_gates.py`, from both teams' `[HARNESS] stats` | our army above theirs in metal at three minute marks running and no metal of theirs killed meanwhile, while every same-map winner had killed more by then: an army that neither trades nor takes ground (the owner: "lost like a completely inactive ai"; od89 seed 4, 12:00-14:00, 7,752-15,046 against 5,465-6,955) | refuses |
| `slow` | `stop_gates.py`, from `raid_stop.py` over the deep capture or the memory truth's `hit` lines | of the armed ground units of theirs come onto our half by a minute's end, the share met before they harmed anything of ours, under every same-map winner's at that minute with as many raiders, by more than 20% (owner, 2026-12-19: "add a gate around slow reaction and lack of reaction"; v1a69-v1a72 all at 3:00: 0 of 1-2 met first, the winners' lowest 9%) | refuses |
| `raided` | `stop_gates.py`, as `slow` | the share of those raiders that harmed us and were not met by the minute's end, over every such winner's, by more than 20% (v1a69 4:00: 2 of 2, the winners' highest 0%; v1a70, v1a72 7:00: 2 of 5 against 12%) | refuses |
| `eaten` | `stop_gates.py`, from the deep capture's killer team (a memory truth's `reclaimed` lines) | a lab of ours reclaimed by our own side sooner after its finish than any same-map winner's soonest less 20%, or more labs eaten by a minute than any winner lasting as long, by more than 20% (v1a71-v1a74: 9-13 eaten, the soonest 21-50 s after done; the 17 captured 1v1 winners at most 2, the soonest 63 s) | refuses |
| `rebought` | `stop_gates.py`, from the deep capture (a memory truth's `done` and `reclaimed` lines) | a lab of ours eaten and its kind built again, more of them by a minute than any same-map winner lasting as long, by more than 20% (owner, 2026-12-19: "stop eating labs you're gonna use!!!"; v1a71-v1a76 rebought 4-13, 2-5 within two minutes; the 3 Comet Catcher winners none) | refuses |
| `against` | `stop_gates.py`, from the infolog (`[ANV-DECIDE] ... carried out: X v=-N`, N at least 1) | any order given though its own forecast said it loses; the answer is the option the job list lacks (repair, guard, reclaim, pull back), never letting builders stand idle (owner, 2026-12-21: "can we add a gate against moronic decisions?"; runs/owner_1221: 384, 171 of them Energy Converters while their army was in the base) | refuses |
| `undone` | `stop_gates.py`, from the infolog (`[ANV-EAT] ... h=`, `[ANV-GO]`, `[ANV-PICK] ... H=`) | a decision undone by another within its own forecast's horizon: a kind eaten and ordered again within the eat's horizon, or ordered and eaten within the order's (owner, 2026-12-21: "you ate t2 air lab then you built it instantly again"; runs/owner_1221 f=39333 -> f=41897) | refuses |
| `redecided` | `stop_gates.py`, from the infolog (`[ANV-DECIDE] ... carried out:` / `outvalued:` kind@x,z) | one building at one place decided more than once, by any unit: a building is one decision of the side's one plan, builders are given to it (owner, 2026-12-21: "you are not allowed to make 50 decisions about a fucking lab"; runs/owner_1221 one Advanced Solar Collector decided 69 times, 310 extra decisions; memory blip_3 one Advanced Bot Lab 46 times by 11 builders in 61 s) | refuses |
| `alone` | `stop_gates.py`, from the deep capture (`d_pos`, `d_unit`; a memory truth's `pos` and `dead` lines) | our army units dying outmatched in metal within their own reach at their last second seen while our whole army outweighed theirs, more of them by a minute than any same-map winner lasting as long, by more than 20% (owner, 2026-12-19: "in the engagements, every unit of yours walks on its own, no coherence - resulting in losses"; the 3 Comet Catcher winners 2 of 42, 0 of 114, 20 of 163 army deaths; memory 4a6fdcd with the scatter model 32-53 of 154-188 on seeds 1-4) | refuses |
| `exposed` | `stop_gates.py`, from the memory truth's `done` and `dead` lines or the deep capture | buildings that can stand anywhere (energy, converters, storages) shot down by theirs: the share of those finished by a minute, over every same-map winner's lasting as long, by more than 20% (2026-12-22: without `Brain::goes_back` 7 of 8 memory games fail at 4:00, 1-4 of 5-8 lost, Solars put up beside a forward extractor; the 3 Comet Catcher winners lost none before 14:00) | refuses |
| `refused` | `stop_gates.py`, from `[ANV-ORDER] ... refused:` | a building the game refused at a place, ordered there again and refused again, by any builder (runs/cortape, Cortex on Comet Catcher Remake: 341 of 843 build orders written off, all upgrades of our own extractors, 276 at a place already refused). An order is refused only on proof: orders land in the order sent, so one sent after it seen landed, twice, and it not in the queue |
| `unsent` | `stop_gates.py`, from the `[ANV-COMMAND] ... not sent` lines | an order made and never sent, because the branch that made it gave the unit back in the same round (2026-12-22, fixed by `Game::no_order`: without it 5 of 12 memory games fail; the commander's walk out of fire at 14:03 of sim ev_3 was refused and it died 12 s later, the game lost). Test `order_made_tests` in `game.rs` |
| `stuck` | `stop_gates.py`, from the infolog (`[ANV-NOWORK]` in the frame of its builder's `[ANV-DECIDE]` reading metal or energy thrown away) | a builder left with no work while metal or energy is thrown away: a player has a plan and adapts it, never nothing to do while anything goes to waste (owner, 2026-12-20: "getting stuck should not even be an available state"; the 5v5 on All That Glitters, 4,881 idle picks with every metal store full from 14:00; memory ef_0 the commander idle at 3:52 with 727 energy thrown) | refuses |
| `marched` | `stop_gates.py`, from the infolog (`[ANV-ATTB]`, the army body's attack book) | an attack of the army's body weighed a gain (destroyed over loss) that lost more than it destroyed and more than its weighed loss: the body's fights closed as the squads' are (`misjudged`), which never read the body (sim ns_3 f=33367-36967: weighed 492 for 194, turned through 9 targets along their tower line in 120 s, lost 5,060 for 2,202) | refuses |
| `recurring` | `stop_gates.py` (the decision gate's faults of each game kept in `runs/fault_parts.json`) | a fault of the decision gate, not a stop gate itself, found in the game and in at least half of its peers: a memory game's the other seeds of its batch, a real game's the 10 real games before it (4 peers at least). The owner, 2026-12-18: "especially add gates on recurring issues". v1a68: 31 such (a killer of theirs left alive, extractors lost with the army at home, attacks begun on a forecast of losing: 9 of 10); od89 seed 0: 21 (our own lab reclaimed: 19 of 19) | refuses |
| `tape` | `gate.py`, before the build | the gate's in-memory game runs on a tape of the game version the newest real game ran (`infologVersionTags: game=`, `mem_of.game_of`); `mem_of.py` takes only a same-version tape. v1a35's tape (test-32189) numbered the move types one lower above 18 than v1a59-v1a68's (test-32279): on it the plan saw a far extractor the real game did not, the vehicle plant's and bot lab's values 1% apart turned over, and every memory game opened with a bot lab and Hammers where every real game opened with a vehicle plant and Blitzes. On v1a68's tape memory opens as the real games do (4 of 4) | refuses |
| `unbound` | `stop_gates.py`, `core-rs/src/cause.rs`, the sim itself | any work done with no engine event as its cause: a timed part, an engine question or an order outside an event's handling or the pass's branch for the news it answers (`[ANV-UNBOUND] f= in= calls= parts=<kind>.<part>:<n>`) (owner, 2026-12-12: "implement the work done only on events. add a hard, game ending rule on any action not bound to this") | refuses, told as the game plays on (`[HARNESS] STOP unbound`) |
| `reader` | `stop_gates.py`, `cause::Reader`, the sim itself | any engine question asked outside the one world read (the pass's `w.*` parts, the start's setup): `[ANV-READER] f= in= calls= parts=ask.<part>:<n>` (owner, 2026-12-12: "there is one commander, one chain of command, one entity making decisions, one entity reading the world. breaking this must trigger a hard game stopping gate") | refuses, told as the game plays on (`[HARNESS] STOP reader`) |
| `decider` | `stop_gates.py`, `cause::Decider`, `Game::order`, the sim itself | any order given outside the one decision round (the pass's economy, fight and army branches, the start's choice): `[ANV-DECIDER] f= in= calls= parts=order.<part>:<n>` (the same words) | refuses, told as the game plays on (`[HARNESS] STOP decider`) |
| `churn` | `stop_gates.py`, every order (`Game::order`), the sim itself | more than 12 orders to one unit inside a game minute (`CHURN_GATE`, `CHURN_FRAMES`; the Brain paces itself by 10, `CHURN_N`), the fighting micro's not counted (orders from the army's parts, `game::fighting`, and a cloak put on or off a unit one of them commands; owner, 2026-12-20: "for fighting micro no cap"; the backward count reads the sim's ` ^fight` mark, and in a real game's deep capture leaves out armed mobile units that are not builders): `[ANV-CHURN] f= u= 13 orders in N frames, the last <topic> <what> ~file:line`; judged backwards from a game's order record (the sim's `orders_t<team>.txt`, a real game's deep capture `d_cmd`), `blind` without one (owner, 2026-12-11: "add a gate that will slap you over fingers when you add more than 10 commands per minute - make it end the game instatnly, hard gate"; v1a52 gave a unit 16.6 orders a minute against the same-map player's 2.9) | refuses, told as the game plays on (`[HARNESS] STOP churn`) |
| `unfinished` | `stop_gates.py`, every build (`Game::build`, `count_open`), the sim itself | a 4th build order to one unit inside a game minute with none of its buildings finished meanwhile (`UNFINISHED_N`): `[ANV-UNFINISHED] f= u= 4 builds ordered in N frames, none finished: <def>@x,z:f<frame> > ...`; judged backwards on a real game from its deep capture, where builds queued with shift are a plan and not counted (all of ours replace) (owner, 2026-12-13, of a builder that gets a new order every few seconds and finishes none: "make a new hard gate around this recurring issue, instant game ender"). 3 is the longest such run of any of the 17 1v1 winners in `runs/replays_deep.db` (1415ee6a Hooked, 0e4afa6a Faster Than Light), 2 on Comet Catcher; found on sim first_stop_self 14:08-14:59, the commander between a Sentry and a Solar, nine orders, nothing built | refuses, told as the game plays on (`[HARNESS] STOP unfinished`) |
| `outside` | `stop_gates.py`, every move, fight and patrol order (`Game::inside`), the sim itself | a unit of ours sent to a place off the map: `[ANV-OUTSIDE] f= u= sent to (x,z) on a map of WxH ~file:line`. It can never arrive and ends along the edge. Found on sims vh1-12 (2026-12-13): 10 of 12 gave some, vh4 2,160 of 9,836, from a held line that stood in one row whatever its size | refuses, told as the game plays on (`[HARNESS] STOP outside`) |
| `idle` | `stop_gates.py`, the harness's widget (`watchIdle`), the sim itself (`Play::idle`) | a finished unit of ours that builds (builder, lab, turret, commander; not the army: owner, 2026-12-20, "the no-idle rule was meant for builders not the army"), not stunned, with no order and nothing in the making for 2.4 s (`IDLE_FRAMES`, two army rounds and 20%): `[HARNESS] idle f= team= u= <def>@x,z since=`; judged backwards on a real game from its deep capture's order queues (owner, 2026-12-13: "ADD A HARD INACTIVITY GATE THAT STOPS THE GAME WHEN ANYTHING IS IDLE"). Literal, stricter than the players: the longest the 17 1v1 winners in `runs/replays_deep.db` left one idle is commander 36 s, constructor 182 s, lab 65 s, turret 1 s, army 378 s. A lab our builders are reclaiming is not idle (owner, 2026-12-13: "dont count lab as idle"); every other empty lab is | refuses, told as the game plays on (`[HARNESS] STOP idle`) |
| `unanswered` | `stop_gates.py`, the sim itself (`examples/play.rs`) | an AI in the simulated world asked what the world has no answer to: `[HARNESS] STOP unanswered f= <question> x<times>`. Unanswered, it decides on a 0 the engine never gives. BARb's `Game_getCategoriesFlag` was logged and unread in every game against it up to vt4 (2026-12-13): it rated its guns as unable to hit anything, so the sim wins before that count for nothing. Sim only: the engine answers everything |
| `dither` | `stop_gates.py`, `Brain::army_go`, the sim itself | a unit turned back toward the place it was sent away from while it still walked to the place between, the two farther apart than its guns reach (`[ANV-DITHER]`); the fighting micro's steps are not counted. It replaces `redecide`, the gate on the 10 s every decision and order stood (owner, 2026-12-21: "10s guard is hardcided? we want nothing hardcoded but optimise against churn. it was a crutch"): a unit's order no longer stands a fixed time, its minute's churn budget alone holds it (`Game::order_room`, `ORDER_PACE`; `moveHeld=`, `aimHeld=` in `[ANV-CHECK]`); every move still goes through `Brain::army_move`, which sends no place within the unit's reach of the last while it walks there or stands at it | refuses, told as the game plays on (`[HARNESS] STOP dither`) |
| `repeat` | `stop_gates.py`, `Game::order`, the sim itself | one unit sent the same order (command and content) a third time running, from any part, the army's included (`[ANV-REPEAT]`): the second is a retry, the third a loop. The 4v4 on 2026-12-20 sent one unit to one unreachable place about 1,000 times and a builder to a wreck worth nothing every 15-20 frames, 15,247 churn lines with a handful of units (owner, 2026-12-21: "fix it with prio"); the churn gate leaves the army's orders out | refuses, told as the game plays on (`[HARNESS] STOP repeat`) |
| `compare` | `stop_gates.py` | the ultimate gate: every stop-gate failure is printed against the same-map 1v1 winners' games up to the same second (metal and energy income, army, stores, extractors, minute by minute, and both build orders); a failure without that comparison fails on its own (owner, 2026-12-10: "EACH TIME YOU FAIL ANY OF THE GATES AND DO NOT COMPARE THE REPLAY UP TO THAT POINT TO A REAL PLAYER, YOU ARE FIRED"). The stop gates run in `gate.py` on the in-memory game, in `swing.py` live and in `overview.py` | refuses, told as the game plays on |
| `converter`, `lab2`, `offmap`, `upgrade`, `raid`, `mono`, `fed`, `spam` | `issue_gates.py` | the GitHub issues' gates: a converter while energy was short; a second identical lab while the metal was spent; a lab no player built on this map in a tier they played there; no extractor upgrade two minutes after our tier 2 constructor; no kill two minutes after our first armed unit; one kind over every winner's largest share; they reclaimed more than we did; over 15,000 log lines a minute | work, real |
| issue `blind` | `issue_gates.py` | every issue whose input no line logs yet (`ISSUES`, each mapped to its gate): never a pass until the AI logs it | work, real |
| `rate-warn` | `decision_gate.py` | a minute with fewer than 50 observations a decision (adjustable: `--obs N`) | work, real |
| `re-order`, `site`, `plan`, `unbuilt` | `decision_gate.py` | a building ordered at one site again and again; any order, site or job dropped, for any kind; plans gone stale under a dropped order; a kind ordered and never built | work, real |
| `dropped`, `outbid`, `none-left` | `decision_gate.py` | decisions dropped, or outbid by another; a kind chosen with none left to build | work, real |
| `scout`, `attack` | `decision_gate.py` | a scout sent again where nothing more was seen; attacks begun on a forecast of losing | work, real |
| `loop` | `decision_gate.py` | any line written again word for word | work, real |
| `ledger`, `forecast` | `decision_gate.py` | a stance that lost more metal than it killed while held; forecasts of which under half came | work, real |
| `stall` | `decision_gate.py` | three samples or more running with the energy store under a twentieth full (`[HARNESS] stats e=`) | work, real |
| `starved` | `decision_gate.py` | three minutes or more running with one store under a twentieth full while the other resource was thrown away in that minute (`[HARNESS] stats m= e= m_excess= e_excess=`): what was made too much of was made in place of what everything waited on | work, real |
| `banked` | `decision_gate.py` | a store (either one) that rose minute over minute for three minutes or more and ended over half full (`[HARNESS] stats m= e=`): what was made was not spent, whatever held the spending (v1a41 6:00-13:00: metal 144 -> 1,770 of 1,825 while a Construction Vehicle working from the Vehicle Plant's pad held the plant's next unit for five minutes) | work, real |
| `waste` | `decision_gate.py` | metal thrown away | work, real |
| `tier`, `knowing` | `decision_gate.py` | minutes they field a tier we field none of; most of what they made unplaced | work, real |
| `winners` | `decision_gate.py` | income, army, extractors under the median of the players who won 1v1 on this map, two minutes running | work, real |
| `attrition` | `decision_gate.py` | any kind of ours of which most that were made died while it went on being made, with what killed it (the capture's `blind.txt`) | work, real |
| `turned` | `decision_gate.py` | our deaths to units of kinds we make: our dead raised or taken against us, or our own fire (the capture's `blind.txt`) | work, real |
| `killer` | `decision_gate.py` | one unit of theirs that killed 6 or more of ours, in 3 or more different minutes, and was left alive (v1a41: Banisher #16865 killed 15 of ours in 2:56 and the three-minute span missed it) (the capture's `blind.txt`): what kills us goes on unanswered | work, real |
| `hider` | `decision_gate.py` | a jammer of theirs we knew of that hid the killers of six or more of ours, over three minutes or more, and was left standing (`[ANV-JAM]`; v1a52: one Castro hid 81 losses, 14,310 metal) | work, real |
| `unmet` | `decision_gate.py` | anything of theirs that hit ours and was then refused an answer, by no kind: its hit (`[ANV-HITB]`), then a refusal naming it (`[ANV-SKIP]`) before any answer sent (`[ANV-POST]`). v1a47: Grunt #7706 refused six times on `held=2142` while it killed the extractor it had hit | work, real |
| `scouting` | `decision_gate.py` | minutes from 5:00 with no building of theirs in sight for two minutes or more (`[ANV-COVER] look=`); scouts dead before arriving more often than arriving | work, real |
| `radar` | `decision_gate.py` | minutes from 5:00 with no radar standing, or with buildings of ours outside every radar (`[ANV-COVER] radar=lit/all dark=`); losses to a killer neither in sight nor on radar (`blind.txt`) | work, real |
| `extractors` | `decision_gate.py` | our extractor count falling in minutes the army stood at home (`defend`, `intercept`, `retreat`); the count never passing an early peak again (`[ANV-CARE] mex=`, else `[HARNESS] tech`) | work, real |
| `passive` | `decision_gate.py` | three minutes or more at home (`defend`, `intercept`, `retreat`) while our army held more metal than theirs, by the harness truth (`[HARNESS] stats army_m` of both teams); v1a38: 14:00 to 21:00 | work, real |
| `repair` | `decision_gate.py` | three minutes or more with things of ours left hurt (not hit for a minute) and no builder repairing (`[ANV-CARE] hurt= repairing=`) | work, real |
| `idle` | `decision_gate.py` | three minutes or more with a builder standing with no job at the sample (`[ANV-CARE] idle=`) | work, real |
| `wrecks` | `decision_gate.py` | three minutes or more in which metal died on the field (both sides, `[HARNESS] stats`) and no builder reclaimed or raised (`[ANV-CARE] reclaiming=`) | work, real |
| `concept` | `decision_gate.py` | a broken concept, by no name: any part most of whose lines say it did nothing (none, nothing, dropped, refused, skipped...), and any number in any line that is not a number or 1,000 times its own key's usual size, and any number a part writes of itself (a line with no unit in it) that is usually something, fell to nothing for 30 lines over a minute or more and came back (v1a46: the army's `ours=0` with 3 to 16 units in it, 2:43 to 5:23) (v1a38: commander job values of -50,868,828 at `risk=27,704,844`, `army_d=NaN`, raid planning answering `none` 556 times of 569, the commander's rescue 290 of 292) | work, real |
| `notrigger` | `decision_gate.py` | a rule that should trigger and does not, by no name: every `[ANV-TAG] ...` line the code can write (read from `core-rs/src`, 164 rules over 80 tags) against what this game wrote. *Stopped triggering*: it fired in each of the last 3 games of this kind and not in this one. *Never in memory* / *never in the engine*: it fires in each of the last 3 games of the other kind and never here (the world model lacks what sets it off, or the engine never shows it). *Never triggered*: no game in the book fired it | work, real |
| `twin` | `decision_gate.py` | a real game's first decisions set against the in-memory game played from its own tape by the same code (`play.exe`, the first 3 minutes, into `runs/sim/twin_<run>`): the first decision differs in thing or place, or the next ones in order. The world model is then not the engine at the start, and what was judged in memory was judged in a world the game never met (v1a42: the game `armvp@1360,2448` at 0:01, in memory `armsolar@1240,2472`) | real |
| `diverge` | `decision_gate.py` | where the twin differs, the inputs behind it: every `k=number` the first builder's lines logged at the differing decision, in the game and in memory, the fields farthest apart first (v1a43, decision 2: `spend` 4.4 against 8.3, `h` 1086 against 1670); logged inputs all the same means an input is not logged | real |
| `blind` | `decision_gate.py` | a gate whose input the record lacks: never a pass | real |
| frame | `perf_check.py` | any frame over 40 ms on the gate tapes (`runs/v1a42/g00:0 --to 21:00`, `runs/g8v8b/g00:0 --to 22:00`) | refuses |
| picks | `perf_check.py` | a minute picked live and not in the replay (the replay left the game) | refuses |
| fixed facts | `perf_check.py` | a fixed fact (a def, the ground, the map) asked twice | refuses |
| growth | `perf_check.py` | questions, or questions asked again, a unit in use above the first half's busiest minutes | refuses |
| 390 a minute | `perf_check.py` | any part at 390 calls a game minute or more (`PART_MAX`; owner, 2026-12-22: "you are not allowed to call anything 390 times a minute, your gates should tell you that"; 2,160 before) | refuses |
| 390 a minute, late game | `calls_gate.py` | the same limit on two late games replayed (`runs/v1a80/g00:0 --to 31:11`, `runs/v1a94/g00:0 --to 41:55`), and 35,000 a minute for all questions together, before the memory game is played, the walk questions counted at their doors (`ask.walk`, `ask.home`, `ask.reach`, `ask.near`, `ask.flood`) in all and by the part that asked (owner, 2026-12-22, of 48.6 million walk questions in 31 minutes: "a gate should catch this") | refuses |
| 35,000 a minute | `perf_check.py` | all parts together over 35,000 calls a game minute (`ALL_MAX`; owner, 2026-12-15) | refuses |
| engine time | `perf_check.py` | a tape without the engine's time (`UNMEASURED`) | refuses |
| walk rate | the Brain (`engine_walk`) | more than one engine walk per 10 frames, all askers together (`WALK_FRAMES`): refused in the code, the walk waits for the next slot | built in |
| sim speed | `examples/play.rs` | 60 in-memory minutes slower than 0.6 s: no real game until it passes | before a real game |
| committed | `swing.py` | a real game on uncommitted `core-rs` code (the hash goes to `runs/<run>/code.json`; a win is tagged `win-<run>`) | before a real game |

    python -I tools/gate.py                                    # every refusing gate, before every install
    python -I tools/gates.py runs/<run> [--gate G]              # every gate on any game, each fault told once (below)
    python -I tools/decision_gate.py runs/<run> [--obs 50]      # every fault in full, a line each
    python -I tools/stop_gates.py runs/<run>                    # the stop gates alone, each with its own comparison
    python -I tools/issue_gates.py runs/<run>                   # the gates of the GitHub issues alone
    python -I tools/perf_check.py runs/v1a42/g00:0 --to 21:00   # the performance gates
    python -I tools/gates_back.py [--real|--sim] [--gate G] [--run R]   # every gate backwards on every finished game

**One report** (`tools/gates.py`; owner, 2026-12-23: "consolidate the gates, tests and claude.md"): the stop gates, the
decision gates and the issue gates on one game, each fault told once. First ours beside the players who won 1v1 on the
game's own map, up to the last failure, then a line for each gate that refuses (`REFUSES`, how often, the first time and
its evidence), then the work, the furthest above its bar first. `--gate G` prints every fault of one gate; `--set` makes
the counts the new bar when nothing refuses. Before it two tools told every stop-gate fault twice (21 games: 175-340
lines each), and the decision gate judged a game on any map by Comet Catcher's winners.

**Every gate backwards** (`tools/gates_back.py`; owner, 2026-12-11: "add a test for every single gate to run it backwards
on every finished match real and in memory"): the stop, decision and issue gates on every finished game, real
(`runs/<run>`) and in memory (`runs/sim/<name>`), judged once per change of the game's log or a gate tool
(`runs/gates_back.json`). It prints per gate how many real and in-memory games fail it and the latest, the stop gates
that never fired, and the games passing every gate; a run over every game also writes `runs/gates_back_sum.json`, the
across-games columns of the live page's *Gates and version*.

### The decision gate (`tools/decision_gate.py`)

Does the Brain carry out what it decides, do its decisions agree with each other, and does it keep what a player
always keeps? It reads a game's own `[ANV-*]` and `[HARNESS]` lines, a real game's or an in-memory one's. Its gates are in
the list above, with the evidence each reads in the tool's docstring. `decide`, `conflict`, `flip`, `reverse`, `swing` and
`rate` are held at 0: one fault of any refuses the install. The others are work above their bar
(`tools/gate_baseline.json`), since one in-memory game moves their counts by itself.

The gate feeds itself. Every game it reads is written into `runs/concept_book.json` (each part's lines and how many
said nothing, each number's usual size, each fault without its numbers), and the next game is read against that book:
a part that wrote in each of the last three games and is silent now, a number whose usual size left the range the games
before kept (a field that changed its unit), and for every fault of every gate how many games in a row it has stood
(`standing N games in a row`, and the line `standing longest` under the list). Nothing in it names a part, a key or a
fault; a new subsystem or log field is in the book after its first game. Real games and in-memory games are kept
apart. Seeded 2026-12-09 from v1a01-v1a38: standing 35 games in a row are income, extractors and army under the same-map
winners, posts and plans dropped, and `defend` losing more than it kills.

Its faults are also flags on the live page (`/api/flags`).

    python -I tools/decision_gate.py runs/<real> --model runs/sim/gate   # what the real game shows and memory does not

### The install gate (`tools/gate.py`)

Run on every version. It runs every refusing check of the list above in one go and tells every failure (a step is
skipped only when the build or the game it reads failed): the comments, the tests, the calls, the build, 36 minutes in
memory against hosted BARb (`runs/sim/gate`), which we must win, `gates.py` on that game, and `perf_check` on both tapes.
On a PASS it writes `runs/gate_stamp.json`. `tools/install.ps1` refuses without a stamp that says pass and is newer than
every source file of `core-rs`, except with `-Latest` (owner, 2026-12-23: "always install the latest version for fucks
sake"): the newest code goes in, and what the gate told is fixed.

    python -I tools/gate.py            # on every version
    python -I tools/gate.py --set      # the same; on a PASS the in-memory game's counts become the new bar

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
A hang is caught here: a tape that stops growing for 120 s (`HANG_S`) while the game runs is a game stuck in the AI's
update. The engine waits on the AI, so the harness can't read STOP; run_match kills the game and writes `HUNG` beside it
with the last update on the tape. swing.py prints it with the result and check_game.py prints it as the first FAIL.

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
A read-only web page of the game being played, or of any finished run: who is ahead and why, the battlefield, the game over
time, and behind that every decision, gate, note and log. See [Watching a game live](#watching-a-game-live).
`python tools/live.py`, then <http://localhost:8790>. The page is `tools/live.html`; it loads nothing from outside.

- **Address**: `?run=<run>`, `?t=m:ss` opens at a moment, `?replay` plays from the start, `?theme=dark|light`.
- **Keys**: space plays and stops, left and right go 10 s, N and P the next and previous moment, G the list of games.
- **Options**: `python tools/live.py 8791` serves a second page beside the running one; `--runs DIR` reads the games of
  another folder, `--cache DIR` keeps the worked-out views there instead of in each run's `overview/`.
- **A live game** is asked for every 5 s and followed at its end; a reader who went back stays at their moment, scroll
  place and open sections until they press *Live*. While another game is on show, a button names the one being played.
- **Players** are the 1v1 winners on the same map only (owner: "ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB"). A map our
  replay library has no 1v1 on says so and shows none; until 2026-12-23 v1a84 on AcidicQuarry stood beside "all 110 1v1
  winners" of other maps. The issue charts need a winner's deep capture, and say how many have one.

`story` in `data.json` (`/api/view/story`) is the first screen's reading of the game: `head` {text, who, since}; `lead`
[from, to, us/them/even], a side leading while it has both the higher metal income and the larger army; `moments` {t, t1,
kind (fight, lead, tier), side, x, z, title, text}; `problems`, the costliest first. `deaths` is [t, side, code, name, x, z,
metal] per unit killed: from the deep capture where there is one, else from the unit snapshots held to the harness's own
count of losses, so never more than were lost. `winners` is {which, players: [{player, replay, seconds, rows}]}, and
`live` the runs being played now.

The sides come from the game's start script (`[teamN]` ally team and faction, `[aiN]` who plays it): ours is team 0's
ally team, the other is the rest, each named by who plays it, an opponent AI with its level from `[options] profile=`, or "(level not recorded)"
("Anarva · Armada" against "BARb hard aggressive · Cortex", or "Anarva ×8"
on both sides in an Anarva 8v8, rs278). A side's numbers are the sum of its teams. With more than one Anarva the
decisions in the log come from all of them and the page says so.

*More figures* (owner, 2026-12-08: "stats are getting crowded"). Every stat is a small chart in a responsive grid, its title
line carrying each side's value at the moment shown. The charts sit in groups that open and close, and the browser keeps
which are open. A stat this game did not record gets no chart: the group names it on one "not recorded in this game"
line. *Totals by team* is the last group. The further stats:
build power standing and in use (and the share in use), energy:metal (energy income per metal income), converter
capacity, energy converting now, energy converted and the metal it made, metal and energy reclaimed, units and metal
revived, distance walked by ground units, the engine's metal/energy produced and wasted, and units killed and lost by
count (beside the metal figures; an enemy's kill only, frozen when a team's last commander dies, as the metal is), and repair
(health its builders gave back to finished units, and its worth in metal at the unit's cost), Juno kills (radars and
jammers, units and buildings, a team's Junos destroyed: the killer's def from `UnitDestroyed`; owner, 2026-12-08: "add
chart for radars and jammers destroyed by juno") and nuke damage dealt and taken (metal-weighted damage of weapons an
anti-nuke can stop, their def's `targetable`, from `UnitDamaged`'s weapon; owner: "add chart for nuke damage"), and damage dealt by weapon kind (owner, 2026-12-08: "in charts separate
damage types (laser, plasma, torpedo, bomb, etc)"): lasers, plasma, missiles, torpedoes, bombs, lightning, flame, D-gun,
EMG, nukes, death blasts and other (debris, crushing), each weapon def's kind from its engine `type`, its `targetable`
(nuke) and the unit defs' death and self-destruct explosions; metal-weighted like the damage above, and damage taken by
target (owner, 2026-12-08: "also split/unify where damage was taken - buildings, light units, air units, heavy units,
hovercrafts, bots, vehicles, t1,t2,t3 etc"): by what it is (buildings, commanders, bots, vehicles, hovercraft, aircraft,
ships, submarines, from the def's move type and flags), by tech level (T1, T2, T3) and by weight (light or heavy: a mobile
unit's health against the median health of the mobile, non-lab defs), each a separate cut of the same damage, so a hit
counts once in each. The harness writes them at
the end of every team line (`bp= bp_used= bp_s= bp_used_s= conv_cap= conv_use= conv_e= conv_m= rec_m= rec_e= rev= rev_m=
walk= m_prod= m_used= m_excess= e_prod= e_used= e_excess= killed_n= lost_n= rep_hp= rep_m= juno_n= nuke_out= nuke_in= dd_<kind>= dt_<target>=`, `-` where the game publishes none) from games played after
2026-12-08 on. Their sources are BAR's `mmCapacity`/`mmUse`/`mmAvgEffi` and `teamStatsReclaimed*` team params, the
builders' `buildSpeed` x `GetUnitCurrentBuildPower`, resurrection at unit creation, a builder's build target that is a finished unit
(`GetUnitIsBuilding`; its health rise each second, counted once), ground unit positions each second,
and `GetTeamStatsHistory`. For an older game, build power comes from the unit history x the unit defs in
`runs/replays_deep.db`, and converter capacity from each Anarva team's `[ANV-SIM] conv=`. Area covered (each side's share of the map
within weapon range of its armed units, of its towers and of either, overlapping ground counted once) is worked out
by the page from the unit history and the longest weapon range of each def (`weapondefs` in `runs/replays_deep.db`), every
5 s, rows of 16 elmos. The same group adds anti-air (weapons kept to aircraft), plasma shields and anti-nuke coverage;
a group *Sight & sensors* shows sight, air sight, radar, sonar, jammers (units and buildings alike), sonar jammers and
seismic (owner, 2026-12-08: "add Area covered: Radars/Sonars" / "add jammer coverage too (from both units and jammer
buildings) and plasma shield coverage, antinuke coverage and any other coverages"). Each is a share of the map, sonar
and sonar jammers a share of its water (none on a map without water, the reason given). The ranges are static def
facts the harness writes once a game as columns 3-12 of `live_names.txt` (radar sonar jammer sonar-jammer seismic sight
air-sight shield anti-nuke anti-air; each under both names engines have used); an older game borrows the newest such
list, else the radar and sight of `unitdefs` in `runs/replays_deep.db`, the rest named as unknown. A radar or jammer
switched off still counts. Everything else is "not recorded"
(never 0), and a side whose teams don't all have the stat shows "–" for it. `data.json` carries `statsrc` (each stat's source)
and `totals`. The in-memory runs (`play.rs`) don't write these fields yet.

*Churn* charts all the work Anarvā does over again, by game minute (owner, 2026-12-23: "Just like questions per minute, make
sure that every other possible part of the churn is well charted on that site"; `/api/view/churn`, all from the log, so
every game that logged a part shows it): the questions by kind and by who asks (`[ANV-TIME] jobs`; a question is any name
that log tells with its asker, `name@who`, so kinds of another version than the checkout's are shown too), the distance checks
where the version counted them (`churn.dist`; else the page says they were not counted), every kind and every asker in a table
with none left out (`churn.asked`: kind, who, all, worst minute's, that minute, minutes at 390), what replays of two games
measured (`/api/view/measured`, from `docs/question_counts.json`, `tools/question_counts.py`), units turned back
(`[ANV-DITHER]`), new orders to army groups (`[ANV-STANCE]`), orders that came to nothing (`[ANV-ORDER]`: never begun, refused,
shot down unfinished; `[ANV-DECIDE]`: one building decided twice), builder plans worked out again and why (`[ANV-PLAN]`), what
builder decisions came to, rounds of command (`[ANV-COMMAND]`), the most orders to one unit in 60 s (the churn gate's count;
from the orders tape in memory, from the deep capture of a real game, so only once it is captured), how many parts ran 390
times or more, our five busiest parts, and the slowest update with how many took over 33 ms. The questions, orders and
busiest-part charts below stand there too; the events, thinking time, energy and wind are in *Work for the engine*.

These charts (owner, 2026-12-08: "the most important chart should be queries per minute" /
"another chart: events per minute" / "an energy draw chart on the web interface split by origin" / "the wind blow chart
should probably also be there"): *Questions per minute* (owner, 2026-12-23: "so I can track it on the replays"; every `ask.*` of `[ANV-TIME] jobs`, of the
engine or of our own code, those about walking distance beside them, each as so many a frame under the pointer; `/api/view/asks`: the minute's
start, all, walks, who asked most walks), *Questions to the engine* (only those that reached it: `[ANV-RATE] q=`, the offline `[ANV-ASK] asked=` for a run without
it), *Events a minute* by kind (`[ANV-RATE] by=`, the game ticks not counted), *Decisions a minute* (`[ANV-RATE] orders=` against the events and the events ÷ 50: the decision gate's `rate`; `/api/view/rate`, the fifth field), *Energy draw by origin* (`[ANV-EUSE]`, a
bar per minute of who draws it as the model counts it, a line across it at the engine's measured use) and *Wind* (the
engine's wind from `[ANV-SIM]`, captioned when the game blocks wind turbines on the map). Above them *Tier advancement* (owner, 2026-12-08: "make a
chart on tier advancement (t2, t3) and first unit popped of that type (same chart)"): a lane per side and per 1v1 winner
on the same map (none when our library has no 1v1 there), a square where the first lab of tech 2 or 3 stood finished and a
circle at the first finished unit of that tech, from the unit history (to within its 5 s) x the defs' tech level; a
winner's lane ends at the minute it won, from the `built` table of `runs/replays.db`. `data.json` carries it as `tiers`
and `wtiers`; `python -I tools/tiers.py <run>` prints the same as text, and `overview.py` runs it. Below it *Damage by unit
type* (owner, 2026-12-09: "add a new chart: total damage per unit type" / "barchart"): one bar panel a side on one shared
scale, each unit type's damage dealt ranked, the types past the twelfth folded into "other", up to the replay cursor.
Damage is counted in the metal of what was hit (hp taken off, no overkill, x the hit unit's metal per hp), with the hp in
the tooltip. The harness widget sums it in `UnitDamaged`: widgets get no attacker, so the shooter's type is the unit def that
carries the weapon (read once from the defs) and its team the victim's one foe (v1a29, before this: no rows at all); and the memory world sums it from
its own hits (`Play::dealt`). Both write `LuaUI/Config/live_dmg_hist.txt` every 5 s (blocks of `team name human hp
metal`, each headed by its frame). `data.json` and `/api/view/dmg[?at=m:ss]` carry the rows that changed, [t, team,
name, human name, hp, metal]; a type's total at a moment is its last row up to it. A run played in memory has no
map or harness stats; the page shows its decisions, and borrows unit names from the newest real runs. The list of games'
*Real games* and *In memory* tabs list the two apart (the in-memory runs are `runs/sim/<name>`, newest 40). Unit codes never
show (owner: "unit codes suck make them real unit names"): every `armX`/`corX`/`legX` in the notes, the tool outputs
and the log lines is shown under its in-game name from the run's names list.

A theme button in the header switches dark and light. The choice is kept in the browser (`localStorage`), and with no choice
the page follows `prefers-color-scheme` (`?theme=dark|light` wins).

**What it costs.** Every route answers from one working-out of the run (`memo()`), done again only when one of the run's
own files, `live.py`, the asks of the issues, the map's winners or its deep capture changed (`stamp()`). The log, the unit history and the
tape are read on from where the last reading stopped (`Tail`, `Log`): a line still being written waits for its end, and a
file begun again is read from its start. The run lists, notes and gates are laid over it when it is answered (`dress()`),
so a new run folder no longer works every finished game out again. Gates are judged in a process of their own, a live
game's again when it has played another minute. An answer nothing changed is a 304, and the unit history of a live game is sent from the
last frame held (`/history.json?since=<frame>`). Every cache holds a fixed number of entries (`Kept`). A finished game is
kept in `runs/<run>/overview/live_data.pkl`. v1a83 (20 MB of log, 48 MB of tape): first view 20.7 s before 2026-12-23, 6.4 s
after; each refresh while it is played 3.6 s before, about 0.1 s after; the answer 1.69 MB before, 242 KB after.

#### `game_files.py`: files from the game archive

What does the game archive hold under a path? BARb reads its configs from it (`LuaRules/Configs/BARb/...`), and BARb
in memory needs them on disk. `python -I tools/game_files.py "<game version>" <prefix> [out]` reads BAR's rapid store
(`rapid/*/*/versions.gz` -> `packages/<md5>.sdp` -> `pool/xx/yyy.gz`) and writes every file under the prefix to
`out` (default `runs/game_files`).

#### `install.ps1`: install the AI into BAR
Copies the built library and the AI's info into the one install, `AI/Skirmish/Anarva/stable`. Only while BAR is closed:
the engine holds the DLL. `powershell -File tools/install.ps1`; `-Latest` installs the newest code though the gate has not
stamped it (owner, 2026-12-23: "always install the latest version"), the DLL's age and the running game still checked

#### `e2e.py`: end to end on the headless engine
After an install: the installed AI plays a short game (Armada against Cortex, start chosen in game, 6 game minutes)
and the game is checked from its record: the AI loaded, chose its start, built, ran its economy model and army,
reached the cap, left no panic or error line, left its demo and tape, and its tape replays to the same log
(`decide --check`: decisions and counts line for line; wall times are masked and `[ANV-TIME]`, `[ANV-SLOW]` and the start
searches' `ms` lines left out, the clock being `perf_check`'s; a replayed order is counted as an order, as live). Exit
status 0 only if all pass. `python -I tools/e2e.py runs/e2e001`; `--only-check` on a game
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

#### `composition.py`: what each side put its metal into, against the same-map winners

Window by window (0-3, 3-6, 6-10, 10-14, 14-18, 18-24 minutes...), the metal built into the army by tier (mobile
armed units), defences (static armed), constructors and economy and labs, and the army's leading units, ours next to
each 1v1 winner on the same map (`runs/replays.db`; the median, and each winner's own number). A winner whose game had
ended is left out of the window (`n=`). Our side comes from the live page's `built` view, so the page, the API and the
tool read one list; an in-memory game (`runs/sim/<name>`) from the world's `done` lines in `truth.txt` (team 0); the
unit facts from the winners' `built` rows. Run by `overview.py` after each game (`/api/text/composition`).
`python -I tools/composition.py runs/<run> [--map ...]`.

`python -I tools/composition.py runs/v1a23 [--map "Comet Catcher Remake 1.8"]`

#### `ledger.py`: every game of the series, so a regression shows where it came in
One row per game (`runs/vsNN` in order, then any run given, real or in memory): metal income, extractors and army at
the chosen minutes, the opener (extractors and energy before the lab, the lab's and the first constructor's second)
and the result. Each cell is marked against the same-map winners (`+` at their median, `~` in their spread, `-` below)
and `v` where it is worse than an earlier game of ours reached. The ratchet in [PROCESS.md](PROCESS.md) §5b: every
change is played in memory before and after on the gate tape and set side by side here.
`python -I tools/ledger.py --minutes 1,2,4,8,12 runs/sim/before runs/sim/after`

#### `prune_sims.py`: the practice games fit on the disk

`python -I tools/prune_sims.py [--gb 5]` deletes the oldest practice games in memory (`runs/sim/<name>/g00`) until the rest
fit. The batch scripts run it before each batch: pruned by hand they filled the owner's disk twice. It never follows a
link and never touches a real game (`OldPracticeGamesArePruned` in `tool_tests.py`).

#### `game_view.py`: the truth against what we believed
Joins one of our games' deep capture (what happened) with Anarvā's log (what it knew and decided). `blind` lists each
of our losses with whether its killer was seen, heard or targeted; `timeline` shows truth and decisions frame by frame;
`capture` puts the run's demo into the deep database first. `python tools/game_view.py blind rs167`

#### `belief.py`: how wrong our picture of the enemy was
Minute by minute, their mobile army metal as it was (deep capture) against what we held (`[ANV-FOES]` remembered plus
`[ANV-ARMY] unknown_m`), the part of it in our sight or radar that second and ever seen, how far each remembered
enemy's place was from its true one, and their income as it was against `inc=`. The summary's mean errors are the
number every change to scouting or to the enemy model is judged by (v1a52: army 32%, income 38%, only 30% of their
army in sight or radar). `python -I tools/belief.py v1a52`

#### `analyst.py`: which of our states predict losing ground
A gradient-boosted model over every logged game-minute: which of our measured states predict our share of the game
falling in the next minute, ranked by permutation importance. A diagnostic for where to work; the AI never reads it.

#### `raid_check.py`: the raid forecast against the truth
Every 30 s the AI logs the enemy ground fighters it expects can stand at the middle of the map now and 30, 60 and 120 s
later (`[ANV-RAID]`, from the same `raid_by` every extractor's hold and retake read). This sets each forecast against
the deep capture: the fighters that really stood on our half then, all they had, and their commander apart. Reads a
game's infolog, or with `--log` the decision replay of an older game with today's code.
`python -I tools/raid_check.py rs167`

#### `raid_stop.py`: raids met before they harm, against the same-map winners
Every armed ground unit of theirs that comes onto a side's half is one entry: met before it harmed anything of that side
(`before`), met only after (`after`), harmed and never met (`free`), or neither. Per side: the counts, the median seconds
from entry to met, and the metal it killed before it was met; `--rows` lists every entry. With `--map` the same-map 1v1
winners are read beside ours. v1a65-v1a70 met 6-13% of entries before harm; the 3 Comet Catcher winners 35-48%, with
Rovers, Blitzes and Light Laser Towers 1,000-3,000 out over their extractors (owner, 2026-12-19: "you should prevent raids
not come after your mexes are destroyed").
`python -I tools/raid_stop.py ours-v1a69 ours-v1a70 --map "Comet Catcher" --to 12:00`

#### `walled.py`: did our buildings wall our own units in?
Stamps our standing buildings and frames each minute on the engine's 8-elmo grid and finds the pockets: ground a walker
as wide as our widest born by then (`w=` on each line; the commander's 6 squares, a Fatboy's 7) can stand on that is cut
off from open ground. A look that finds a new
pocket names the buildings put up since. Reads an in-memory game's `truth.txt`, or a real game's deep capture. Terrain
is not stamped: a pocket is one our buildings made alone. vs96: pockets about the base from 8:00, the commander stood
there from 11:08 to 15:12. The AI's own test (`walls_read` in `site.rs`, *labs*
in the wiki) also takes cliffs, water, the map's edge and allies' buildings as walls; a building that went up
walling ground in anyway is logged `[ANV-WALL]` with its builder and job.
`python -I tools/walled.py runs/vs96/g00 [--team 0] [--step 60]`

#### `trade.py`: the trade by metal, per kind and per killer
What each kind of ours lost (finished units, at cost) and to which kind of theirs, and what each kind of ours killed:
the ranking of faults by metal lost that CLAUDE.md asks after every game. A unit killed unfinished is a frame and is
counted apart, by number: neither record holds what was put into it (sim jq3: 9 Bulldog frames killed in an overrun
plant read as 9,000 metal lost when counted at cost; counted right, 0.37 killed per metal lost and 69 frames lost). Not
lost either: a unit our own builders reclaimed (its metal comes back; the deep capture writes it as killed by our team
with no weapon) and what had no killer from the frame our last commander died (the game's end). Counted in, v1a60 read
140,505 metal lost; counted right, 62,524 (0.41 killed per metal lost). Reads
an in-memory game's `truth.txt`, or a real game's deep capture. In `overview.py`.
`python -I tools/trade.py runs/sim/jq3/g00 [--rows 10] [--from m:ss] [--to m:ss]` (the window counts the deaths in it: od63 seed 10 traded 0.49 like od62 from 12:00 to 24:00 and 0.14 against 1.95 after)

#### `micro.py`: micro faults, ours beside the opponent's
How the units of one recorded game fought, both sides measured alike from its deep capture (owner, 2026-12-20: "a
specialized tool for analyzing micro failures"). Over fighters (armed, mobile, not builders): the trade; the share of
damage dealt turned into kills within 15 s (focus); damage taken in seconds the unit fired nothing, with a foe in its
reach or outranged; damage taken from foes of shorter reach (a longer reach not kept); hurt units (under a third) alive
30 s on; deaths where the foes near outweighed ours, and of those while our whole army outweighed theirs (`alone`); the
share joining a fight after its first 10 s; the largest fights by metal lost. A unit killed unfinished is a frame,
counted apart by number, as `trade.py` does. On the four human 1v1 losses of 2026-12-19 (Comet; runs/humans) our
fighters took 50-96% of their damage from shorter-reach foes in three (the players 4-27%; v1a76 against BARb 0%).
A memory game (its directory, read from `truth.txt`; our Brain is team 0) counts near and in-reach over fighters only,
since its truth has no towers' or builders' places; `--fighters` counts a real game the same way, to set the two side
by side. On the Liduric replay it showed what makes a memory win there worthless: in memory our Stumpies killed 47 Gator
frames at his lab to 15:00, real 7, and his fighters took 43% of their damage outranged and not firing, real 2%. The
recorded player never comes back for what he never saw happen. In `overview.py`.
`python -I tools/micro.py liduric1 [--us TEAM] [--fights 8] [--to m:ss] [--fighters]` (a capture id, a run of ours read as `ours-<run>`, or a memory game's directory)

#### `eco.py`: economy faults, ours beside the opponent's
What each side of one recorded game earned, how it spent it and what it built to earn more, per minute, from the deep
capture (owner, 2026-12-20: "eco and micro are two completely different concepts"): metal and energy in, metal used and
wasted (the engine's counters), metal held, seconds stalled on metal and on energy, extractors, builders with their build
power, labs; then the first minute our metal income fell a fifth under theirs. On the four human 1v1 losses of
2026-12-19 our extractors stood behind at 5:00 in every one (10/18, 9/10, 3/10, 6/11) while our metal stood empty 30-50 s
of every minute; Liduric wasted 2,236 metal in minutes 6-9 and still earned 67.7 m/s at 10:00 against our 28.1. In
`overview.py`.
`python -I tools/eco.py liduric1 [--us TEAM] [--to m:ss]` (a capture id, or a run of ours read as `ours-<run>`)

#### `tactics.py`: a player's fights, unit by unit
How the players of one deep-captured replay fought (owner, 2026-12-21: "watch the best players play and learn micro and
tactics. analyze each unit movement, group composition, reasoning"). The replay's fights are cut from the damage between
fighters; for each fight and side it prints the group (kinds, metal, the share of the side's army committed), how it
came (spread at the first shot, the share firing first only after 10 s, first-to-last shot), how it fought (damage taken
outranged, focus on the three most-hit targets, shots from beyond the target's reach, hurt units pulled back), what the
player told it (orders per unit-minute by kind) and the trade; then the army's groups each minute (count, the largest's
share, where it stood between the starts). On Artur91 against Hellontoast (Comet Catcher, 18a2046b) both sent Blitzes
with 30-80 MOVE orders a unit-minute in a fight and almost no FIGHT or ATTACK; a hurt Blitz was almost never pulled
back (4 of 205). A replay study, not a per-game tool of ours: our games' fights are read by `micro.py`.
`python -I tools/tactics.py 18a2046b [--fights 12] [--min-metal 300]` (a replay id prefix in `runs/replays_deep.db`)

#### `strategy.py`: a player's decisions above the fights, with what they had seen

`python -I tools/strategy.py <replay prefix> [--team T]` lists each side's decisions (a new lab kind, a higher fighter
tier, an extractor in the enemy's half) with its income and the enemy's, its army's metal (hp-weighted), the enemy army
in its sight then and the most of it seen in the 60 s before (the `los` mask, ally a at bit 2a), and the enemy's true
army. A per-minute table gives the share of the army's metal standing in the enemy's half (`forward`). `--best N` pools
the N best 1v1 winners' deep replays into quartiles, winner against loser. A replay study, not a per-game tool (not in
`overview.py`). Read the quartiles as the comparison a player made, never as a threshold: the 12 best winners took an
extractor in the far half with their army at 1.03 / 1.79 / 3.13 (quartiles) of what they had seen of the enemy's in
the minute before, the losers from 0.77 (`runs/strategy_best12.txt`, 2026-12-21).

#### `symbolize.py`: crash frames to source lines
Turns the engine's stack frames in `SkirmishAI.dll` into Rust file and line through the PDB beside the build.
`python tools/symbolize.py runs/rs167/g00/infolog.txt`

### Offline: the AI's own code on recorded games

None of these runs BAR: they replay what one harness game recorded. How, and what still needs a game:
[docs/wiki/offline.md](docs/wiki/offline.md).

#### `sim_check` (`core-rs/examples/sim_check.rs`): the economy model against the truth
Plays every `[ANV-SIM]` state a game logged forward through the AI's economy model and sets it against the stores the
harness measured. See [The economy simulator](#the-economy-simulator). On an in-memory game it also sets the metal
the forecast throws away against the world's (`wM_sim`/`wM_tru`, from the world's `LuaUI/Config/live_series.txt`
`wasted=`), with a total at the end; `--now` drops the planned jobs (`:>j`) to show what the jobs under way alone
forecast. A planned flow's metal handed back (a reclaim, the twelfth field) is played at its end; a wreck reclaim's
metal a second (the thirteenth field, `Flow::makes_m`) is income while it runs, as Recoil counts a reclaim in
`resIncome`.
`cargo run --release --example sim_check -- ../runs/rs124/g00 30 [--now]`

#### `recorded_foe.py`: a lost game's player, played again in memory
`python -I tools/recorded_foe.py <replay id> <their team> <out dir> --tape runs/<run>/g00/tape_0.txt` turns a
deep-captured replay (`runs/replays_deep.db`) into the orders of the player who beat us. The orders are written as
`<out>/orders.txt`, with their team as team 1. Beside it goes a copy of the tape, its setup script carrying the real
start boxes and their side. `play.exe <out>/tape_0.txt runs/sim/<name> --teams 2 --minutes N --recorded <out>/orders.txt`
then plays our Brain against that player's own clicks. Units are named by team, kind and birth order, so an order
reaches the unit the player meant even when our play changes what lives. The world models what these orders need from
the engine:
- a lab's counts (shift ×5, ctrl ×20, right mouse removes);
- repeat;
- alt to the front of the queue;
- a lab's rally orders going to the units it makes, its queue untouched (`CFactoryCAI::newUnitCommands`);
- a shift build onto a queued one cancelling it (`CCommandAI::GetCancelQueued`);
- `CMD_INSERT` moves, repairs and builds. The record names an inserted build's kind only by the engine's def number,
  so it is read as the kind his team began on that spot afterwards.

Not carried yet:
- area repair and reclaim;
- cloak;
- stop.

The tool prints how many of each kind it left out. On liduric1 (#152; Comet Catcher Remake, his Cortex against our
Armada), his Vehicle Plant's first nine units come out within 5 frames of the real game (lid_5).

#### `puppet.py`: a lost game's players, played again in the real engine
`python -I tools/puppet.py <out> --orders runs/liduric/foe/orders.txt --replay liduric1 [--minutes 30]` plays one
headless game. Every team keeps its recorded team number, allyteam and start (startpostype 3). The first recorded team
is the one playing player, so its commander spawns at its start and the game ends on a commander's death as usual. Our
AI plays every other team from our recorded starts (`--us`, default every team that started and isn't a recorded one).
The widget (`tools/puppet/LuaUI/Widgets/zz_puppet.lua`) gives each of `recorded_foe.py`'s orders at its frame. It
reaches the unit of the same team, kind and birth number, so each side sees only what it saw, and never gives an order
to a unit of ours. It answers what memory can't: whether the engine, and not the world model, gives the outcome a memory
game gives against the same clicks. The script carries the recorded game's start boxes (`--demo`, by default the
`.sdfz` beside the orders' folder), as the players had them; without them our AI guessed their start at the map's
centre (lid_g1).

A team game takes every recorded team: `--them T:runs/<set>/g<N>/foe_t<T>/orders.txt`, once per team. The teams after
the first are held by NullAI, so their commanders spawn and only the widget commands them (a spectator-led team gets no
commander and is dead at frame 0). Only the first of our teams records a tape.

How it carries the record:
- an insert goes in by queue position (ALT), as the world does (`insert_at`);
- a `remove` of the build the unit is on now is held back. 370 of Liduric's 400 removes came within 6 frames of one of
  his buildings finishing: a widget of his clearing done work. Given early, it cancelled his Gator plant while it went up.

What it logs:
- `[PUPPET]` each minute: orders given, and lost by why (`unborn`: never made here (the replay behind its record), `dead`: killed here (the game went another way), `target`, `done`, `team`: an order
  for a team that isn't a recorded one);
- `[PUPPET-MADE]`: each recorded team's births by kind.

#### `attack.py`: an attack that decided a top player's game, fought by Anarvā
`python -I tools/attack.py <out> <replay id> --defend <team> --at 5:00 --to 8:00 [--lead 60] [--ai Anarva:stable]
[--demo <.sdfz>]`, and `<out> --report` to read a played one again. The replay needs its deep capture first
(`python -I tools/replay_db.py deep --ids <id,id>`).

The recorded game is set up in the real engine `--lead` seconds before `--at`: every unit, wreck, store and standing order
as the record has them. Both players' recorded orders run to `--at`; then our installed AI takes the defender's team and
the attacker's recorded orders go on to `--to`. The attacker does not answer what we do, so only the attack is judged:
it is never a win against that player.

What it prints:
- first the position at the handover against the record (units, extractors, stores). A position that drifted proves
  nothing about the attack;
- metal lost and killed, our extractors and Commander, beside the recorded player's in the same seconds;
- `FROZEN at m:ss`: the engine's 30-second hang alarm went off there, how often. The game stood still in our code.

It records our side's decision tape for the whole fight (`tape_<team>.txt`), so another version can be replayed on it.

What it can't carry over: units half built start from nothing, a wreck partly reclaimed comes back whole, and the stores
can stand above the record's. The widget's `[PUPPET-SET]`, `[PUPPET-STORES]`, `[PUPPET-SEATED]`, `[PUPPET-HIT]` and
`[PUPPET-DIED]` (with the unit's id, `u=`) lines carry what the report reads.

#### `night_suite.py`: a night's custom games, every human's orders against our AI
`python -I tools/night_suite.py build` deep-captures each demo of the set once (`n1219_g<N>`, or the capture made
before: vritra1, yomi1, liduric1, justdvl1), writes every opponent team's orders (`recorded_foe.py` without `--tape`)
to `runs/night1219/g<N>/foe_t<T>/orders.txt`, and the teams, players and recorded result to
`runs/night1219/games.json`. The result is the demo's own game over (winning allyteam, game time). A demo closed without
one is read from the capture: the side that lost every commander lost; else the game stays `open`, with each side's army
and commanders at the end.

`python -I tools/night_suite.py play [--only 4] [--minutes M] [--tag t]` plays the games one at a time with
`puppet.py`: every opponent team's orders, our installed AI on the teams it held. Each game goes to
`runs/night1219/g<N>/play[_<tag>]/` (and its `suite.json`). Per game it prints:
- won, lost or open, at what minute, beside the recorded result;
- our metal income against theirs, mean and at the end, summed per side (ours from our AI's `[ANV-SIM] make=`: the
  harness runs as the recorded player and reads no enemy team's resources; theirs from the harness' `m_inc`);
- where our AI got stuck: `[ANV-NOWORK]` and `no decision left` lines per team of ours;
- the puppet's last `[PUPPET]` line (orders given and lost).

`report` reads the last plays again. A game whose opponent was an AI with no orders in the capture is not puppeted.


On liduric1 to 10:00 it made what he made, kind for kind, but for extractors (32 against 39, his rebuilds) and one radar:
41 Gators against 39, with 71.9 m/s of metal income against 67.7. The harness's stats lines are blind to our team here,
because the widget sees as a player does. Capture the demo (`game_view.py capture`) to read the game with `micro.py` and
`eco.py`.

#### `estall.py`: the run-up to an energy stall
Lays out, from one game's infolog, every forecast state (`[ANV-SIM]`) in the seconds before an energy stall: the store,
the make, the draws running now and those due within 30 s, and every order and energy decision given between them
(`[ANV-GO]`, `[ANV-ASSIST]`, the labs' `[ANV-FAC] next`, `[ANV-EWAIT]` lab holds). It shows which draw the forecast
already held and which decision let it in. Without `--at`, it reads the first stall the stop gates name.
`python -I tools/estall.py runs/sim/<name>/g00 [--at m:ss] [--before 40]`

#### `decide` (`core-rs/examples/decide.rs`): the decisions played again
Replays a game's decision tape through the brain: every pick, order, lab and retreat decided again by the current
code. See [The decision replay](#the-decision-replay).
`cargo run --release --example decide -- ../runs/rs167/g00 --to 3:00 --grep ANV-ORDER`

`--def <names>` prints the unit facts (speed, turn rate, pairwise dps) and, per pair, `reach/x`: the share of its life each fires on the other (`in_reach`) and the duel's exchange (`duel_exchange`), the two the lab's record is set against; `--labs armlab,armvp,armhp [--metal M] [--secs S]` prints
what each lab is worth as the plan and the lab job read it (`lab_output_value`), and for every fighter it makes: units per
minute (build power / build time), the count the metal and the time allow, its walk to the fights (`map_reach`), turn rate,
the share of the span it stands at the fights (`((S - walk - turn) / S)^2`), its square-law force and its worth (v1a42
f=3541, 2800 metal over 385 s: Vehicle Plant 5193, Bot Lab 4730, Hovercraft Platform 3111).
`cargo run --release --example decide -- ../runs/v1a42/g00 --to 3541 --labs armlab,armvp,armhp --metal 2800 --secs 385`

#### `play` (`core-rs/examples/play.rs`, `core-rs/src/play.rs`): games played in memory, no engine
The real brain against itself (`--teams 2`), alone (`--teams 1`) or in the tape's alliances (`--teams 3` on a 2v1 tape) behind the world model, from a tape; what the world plays by and what it leaves out: [The world model](#the-world-model-games-in-memory). Each minute line counts the orders `given/same/cut/build-cut` per team; `ANV_ORDERS=1` lists each order given over another ([offline.md](docs/wiki/offline.md)); the game ends as a real one does (`deathmode=com`: a team with no commander alive is out; the harness's `RESULT winners=` line is written and `play.txt` says `game over at m:ss`); `ANV_DRAW=<frame>` prints, 30 s after that frame, every builder's draw over those 30 s (`DRAW f= #id builder on frame e/s= steps=ok/tried`, energy; metal with `ANV_DRAW_M=1`), to set the forecast's flows against what the world's builders spent (self113 27:00: 249.6 metal/s against the forecast's 268.5).
It leaves the record the live page reads from a real game: `[HARNESS] start` and once-a-minute `[HARNESS] stats` lines (with `killed_m`/`lost_m`, the metal each team killed and lost) in the infolog, every unit every 5 game seconds in `LuaUI/Config/live_units_hist.txt` (the last block in `live_units.txt`) for the map and the replay, and the tape's start script with every playing team named ours; the page takes the map from that script's `mapname=` (before 2026-12-09 a memory run's page had no map, units or charts).
A checkout that plays in memory needs both `ref/game` (units, gamedata, luarules, `models.txt`) and `ref/bar_game/scripts/Units` (the
units' scripts: how a gun aims, opens and fires). Neither is in git: copy both into a new worktree. Without the scripts the game used
to play on with a wrong world (eight Pinewood games of 2026-12-24, `pine_q3e61_*` and `pine_split1_*`, are void for it); it now
refuses to start (`build::scripts_in`). `--start0 <x>,<z>` puts our commander at that spot instead of the one it chose: a harness
option, to ask what a player's start is worth to us; the choice itself is unchanged.

An order reaches the world `--order-delay N` frames after the floor of the next frame; by default the slowest order the brain measured in the game the tape came from (`[ANV-DELAY]` in the infolog beside the tape; vs115: 28 frames, the harness's ~60x speed), written in `play.txt`'s header.
`cargo run --release --target-dir target/tools3 --example play -- ../runs/e2e003/g00/tape_0.txt ../runs/sim/self01 --teams 2 --minutes 10 [--seed 1] [--trace 150] [--order-delay N]`

#### `play_check.py`: the world against the engine
Pairs each unit and building a game finished with the same one (same kind, same order) in another game, by time:
an in-memory game against the recorded game its tape came from (the default), or any two games. The opening is
where the world is checked; once the games choose differently they part because of the choices. solo01 against
e2e003: lab 20 s / 22 s, first extractor 70 / 68, first Constructor Bot 72 / 73, first Tick 81 / 82.
`python -I tools/play_check.py runs/sim/solo01/g00 [runs/e2e003/g00]`

#### `perf_check.py`: the AI's time and questions at scale
Replays a recorded game through the current code (`decide`) and fails on any frame over 40 ms (the engine's 33.3 and 20%; the
owner, 2026-12-14: "you are allowed to losen all gates by 20%", which every limit here has had), any
fixed fact asked twice, questions (and questions asked again) a unit in use more than 20% above the first half's busiest minutes
(see
[engine-questions.md](docs/wiki/engine-questions.md)), or any part of the AI (`[ANV-TIME] jobs`, by name) called 390
times or more in a game minute (`PART_MAX`; owner, 2026-12-22: "you are not allowed to call anything 390 times a minute,
your gates should tell you that"; before it 2,160, and a second limit at 15,600, `CALLS_MAX`, that 390 left with nothing
to catch): a count that high is work done again for what nothing changed, or done per item where one decision covers
them, and it prints every part over it with its minute. It also fails on all parts together over 35,000 calls a game minute (`ALL_MAX`, a nested part counted under each name it carries; owner, 2026-12-10 at 15,000, 2026-12-14 +20%, 2026-12-15 to 35,000). Engine walks are one per 10 frames at most, all askers together (`engine_walk`, `WALK_FRAMES`; owner, 2026-12-10: "1 walk per 10 frames max"). `--cost` measures what one look of each kind costs
(its 99th percentile) and fails when it is above `LOOK_MS`. Must pass before every install.
Each frame is timed by the replaying thread's own CPU cycles (`core-rs/src/clock.rs`, `decide --wall` for the wall
clock), so it can run while BAR is open: on the wall clock the owner's game made the same frames up to 7x slower (rs275
to 25:00, 41 frames over at 16:00 in one run, none in the next). Only the frame is timed so; the parts (`[ANV-TIME]
jobs`) stay on the wall clock, since a cycle read at every part's entry and exit doubled the time it measured.
`python -I tools/perf_check.py runs/rs275/g00:0 [--to 40:00] [--cost]`

#### `push_main.py`: only a commit that compiles goes to main

`python -I tools/push_main.py` pushes the commit checked out where it is run. It refuses a tree with a tracked file that
is not committed (what was tested is then not what goes out) and a commit whose core or examples don't compile. On
2026-12-24 main stood for minutes on commits that didn't, as one line had been tested but never committed.

#### `question_counts.py`: what replays measured, kept for the live page

`python -I tools/question_counts.py <version> <commit> v1a80=<trace> v1a94=<trace>` reads the output of `decide --trace` on two
real games and writes `docs/question_counts.json`: distance checks and named questions of every game minute, the totals, and for
the last version the lines, decisions and kinds that asked (40 of each, the rest summed). The page's *Distance checks measured by
replaying two games* is drawn from it, on every game, because no game played so far logs its distance checks. It can't see
distances worked out by hand in the code past `Vec3::d2`. Told again after every cut.

#### `calls_gate.py`: nothing 390 times a game minute, on a late game
Replays v1a80's tape to 31:11 and v1a94's to 41:55 through the current code. Fails when all questions together
pass `perf_check.ALL_MAX` in a minute (every count `Brain::tally` makes, by any name, read from the core's source:
`is_question`, which the live page uses too), and on every part or inner question at `perf_check.PART_MAX`
in any minute, worst first, with its peak minute, how many minutes were at the limit and the total. `--log <file>` reads
a log already replayed. `gate.py` runs it before the memory game: the older checks came after a won game, and were
never reached by a version that lost it.
`python -I tools/calls_gate.py [--log runs/sim/late_x.txt]`

#### `same.py`: a change of structure decides as before
Replays the gate tapes (rs275 team 0, the 1v1; rs278 team 8, an 8v8 of Anarvas) through the current code and keeps what
the AI decided: every order with its content and the scope that gave it (`decide --orders`, from `tape::note_order`, `@army.post`; baselines recorded before 2026-12-05 lack the scope and are recorded again) and the log without the lines
that hold time. `record` keeps that as a baseline in `runs/same/<set>/`; `check` replays again and fails at the first
order or line that differs, with its frame. A replay is deterministic (two replays of rs275 on one code differ only in
`[ANV-TIME]` and the start's load timings), so a difference was made by the change. Every step of a restructure passes
it before the next (base: 30,622 orders and 46,686 lines on rs275 to 25:00; 3,183 and 10,512 on rs278); a change of
behaviour records a new baseline in the same commit. See [architecture.md](docs/wiki/architecture.md).
`python -I tools/same.py check --to 25:00 --set base`

#### `parity.py` (`core-rs/examples/parity.rs`): our models against the engine's own C++
Cuts the engine functions each model copies out of the engine source the games run (`ref/recoil`, its tag printed),
verbatim by signature to the matching brace, compiles them with g++ beside a small shim (float3, the map's water, the
RNG), and sends the same cases to our Rust (`cargo run --example parity`):
- `speed`: `ground::speed_mod` against `CMoveMath::{Ground,Hover,Ship}SpeedMod`, `MoveDef::GetDepthMod` and the water
  limits of `MoveDefHandler.cpp`, over slopes, directions, depths, terrain and water damage for every move class;
- `wind`: `play::wind_step` against `EnvResourceHandler::LoadWind`/`Update`, fed the same random draws, frame by frame;
- `forecast`: `game::wind_forecast` against the engine's `Update` run 4,000 times from the same reading (the mean of
  min(strength, cap) over the horizon), within 3 standard errors plus half a bin.
A FAIL is a model that disagrees with the engine: the model is extended, never the tolerance. First run (2026-12-04)
found the wind forecast 0.4-0.5 high: the engine blends the wind *vectors* between readings and takes the length,
which is shorter than the blend of the lengths; the chain now carries each step's frames (`WindChain::blend`).
`python -I tools/parity.py [speed|wind|forecast]`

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
`--way <unit> x,z x,z [reach]` asks one walk as the world model plans it (`Ground::raw`, then `Ground::way`) and prints
each leg and whether it is open; with `--truth <truth.txt> --when F` every building standing at frame F of a memory game
is put on the ground first. This tells the ground from what stood on it: a hunter that stopped 1,500 elmos short of
the Solar it guarded had an open way on the bare ground (sim hh3, #1399 at f=6900).
`cargo run --release --example ground_check -- ../runs/v1a35/g00 --way armflash 981,2528 664,4008 40 --truth ../runs/sim/hh3/g00/truth.txt --when 6900`

`--reach x,z [reach]` counts, for each kind of mover, the metal spots it can get to from a place, on the map's own heights
and water (v1a85, our start: land units 15 of 60, amphibious units and Commanders 60).
`cargo run --release --example ground_check -- ../runs/v1a85/g00 --reach 652,1268 300`

#### `sim_bias.py`: the live forecast against what came
Each `[ANV-SIM]` line's 30 s forecast (`in30 m= e=`) against the stores logged 30 game seconds later, by minute: the
mean signed error (bias) and the mean error. A forecast biased high on energy prices it too low and reads a Solar as
worthless with the store at 0 (sim self68: +103..+1278 at 4:00-8:00; self69, with the builders' planned jobs in the
forecast: +301 at 4:00, +5/-4 at 5:00-6:00, +66 at 7:00 and +331 at 8:00). `python -I tools/sim_bias.py runs/sim/self69/g00 [infolog_t1.txt]`

#### `diverge.py`: memory against the real game
Sets a real game (or a batch of one code) against at least 4 memory games of the same code on the same map, minute by
minute: metal and energy income and store, army and building metal, units, extractors, constructors, labs, metal killed
and lost (`[HARNESS] stats`/`tech`, the same lines in both), seconds stalled, the army's share of time in each mode, and
every `[ANV-*]` tag's count. A quantity diverges where the real median lies outside every memory game; the farthest are
printed first. `python -I tools/diverge.py --of runs/v1a64` (memory made by `mem_of.py` when missing), or
`--mem "runs/sim/seed_od37_*" runs/v1a59 ...`; `--check` exits 1 on any divergence (the `diverge` gate). In `overview.py`.

#### `mem_of.py`: the memory games of a real game's code
Checks out the real game's commit in a worktree in a scratch directory, lays today's world model (`world.rs`,
`play.rs`, `host.rs`, `tape.rs`, `engine.rs`, `examples/play.rs`) over it, builds it into `core-rs/target/mem` and plays
it at least 4 seeds, 36 minutes against hosted BARb, on a tape of the game's map: `runs/sim/mem_<brain>_<world>_<seed>`.
A changed world makes a new set. `python -I tools/mem_of.py runs/v1a64 [--seeds 8] [--work <scratch>]`

#### `sim_parts.py`: the economy model part by part
Sets each part `sim_check` starts from (income, draw, converters) against the engine's own measure at the same frame
(the deep capture's `d_res`), so a wrong forecast is traced to the part that is wrong from its first second. The
income is the extractors' metal at the share of their upkeep energy covers, as the step plays it (Recoil
`CUnit::SlowUpdate`: no upkeep, no extraction); the engine's one-second spikes above it are reclaim, which the model
lacks. `python -I tools/sim_parts.py rs124`

#### `fight_close.py`: each army fight's forecast against what happened
The army sets out on an attack with the fight it foresees there (`[ANV-STANCE] ... strike ... ours= theirs= lost=
killed=`, written where the attack book opens it) and says who went (`[ANV-SENT] members=`). From 12-19 to 12-21 no code
wrote these lines (`brain/stance.rs` was out of the build), so this tool and its gates read nothing. This sets the forecast against the game: the metal the members lost
by the fight's end (walk and fight seconds, or the squad's next act; `[ANV] lost ... at= f= u=`), and the metal of theirs
killed within the walk's length of the place (at least 500, a measuring choice of the tool; `[ANV] killed ... at= f=`).
It prints each game's totals and the fights whose losses ran farthest over their forecast. Losses are split three ways:
to a killer known when the fight was sent, to one first seen after, and to one the log never named (`by=-`, about a
third of v1a81's and v1a82's; until 2026-12-23 these counted as unknown foes). Feeds the `misjudged`,
`overrated` and `unclosed` gates and the overview. `python -I tools/fight_close.py runs/sim/fc_od104_0 [more runs]
[--worst N]`

#### `join_close.py`: micro's fights, forecast against what happened, unit by unit
Micro prices a fight before it sends free units to it (`[ANV-JOIN]`: the clump, every unit of ours in it, its damage, its
first shot and its death as forecast; `[ANV-STEP] ... joins`). From a memory game's `truth.txt` this closes each one over
its own forecast seconds: the clump's health against the damage dealt, the loss against the forecast loss, the share of
joins within half to twice. Then every unit forecast to fire that hit nothing, once, under the first cause that holds
(died, its order ended, sent elsewhere, out of reach, in reach without a hit, or the clump already dead), weighed by its
forecast damage: which assumption broke. Part of the overview; a real game has no `truth.txt` and is skipped.
`python -I tools/join_close.py runs/sim/blip_1 [more runs] [--worst N]`

#### `cob_check` (core-rs example): BAR's unit scripts against memory's poses

`cargo run --release --example cob_check -- [scripts dir]` runs every builder's and plant's compiled script
(`ref/bar_game/scripts/Units/*.cob`) through `cob.rs` (Recoil's COB VM, ported) and prints, per unit, the frames from
`StartBuilding` to `INBUILDSTANCE` at 0, 90 and 180 degrees (once, retried at each slow update as the engine does, and after
a stop), how long it holds the stance, a plant's yard opening and its build piece, set beside `play.rs`'s `pose`,
`opening` and `piece`. A unit that runs a Lua script in the game is marked. What a script read that the caller never gave
(unit values, Lua calls) is listed as blind.

#### `world_gate.py` (with `core-rs/examples/world_check.rs`): every recorded game's orders, played in memory

`python -I tools/world_gate.py [<run> ...] [--to FRAME] [--exe PATH] [-v] [--units]` gives the world model every order a
recorded game gave (`d_cmd` in `runs/replays_deep.db`) and sets what memory did beside what the game did: when each
building began and how long it took (`-v` lists them one by one), what never began, what began only in memory. `--units`
adds, each minute, how far every unit stood from its real self and how its health differed, both sides' metal and energy,
the deaths, and the first minute each unit parted from its real self by more than 64 elmos. `world_check` samples memory
as the deep capture does: before the frame's units move. `ANV_TRACK=<id>,<id>` prints those units every frame
(`[TRACK] frame id x z vx vz health progress`), to set beside `trace_replay.py`; `ANV_ORDERS=1` prints every order and walk.

#### `trace_replay.py`: chosen units of a recorded game, every frame

`python -I tools/trace_replay.py <run> --from F --to F (--uid N | --unit team:def[:n]) [--out DIR]` (default `runs/<run>/trace`, the lines in its `LuaUI/Config/trace.txt`) plays the run's demo
headless on the demo's own engine, skips to the frame asked and writes, every frame, where the unit is, its heading,
velocity and speed, its command and the engine's own walk state (`Spring.GetUnitMoveTypeData`: goal and its radius, current
and next waypoint, wanted and current speed, progress). What the deep capture (once a second) can't show: how the engine
steps a walk frame by frame. v1a78's Cortex commander showed it: within a step of its last waypoint the engine steers at
the goal itself, cut to 0.41 elmos a frame (`ChangeSpeed` at `atEndOfPath`), which memory did not model.

#### `walk_close.py`: each builder's walk forecast against the walk it made

Pairs every build order of a memory game with the builder's own places (`bpos` rows of `truth.txt`) and sets the real
seconds against the walk over the pieces the Brain uses and over the fine field, by length of walk and by how far the
hull stood off the way. `python -I tools/walk_close.py runs/sim/nBp_0 [more runs]`; in the overview.

#### `com_close.py`: the commander's priced risk against what stood on the trip

Walks every trip the commander weighed (`com_risk` over `stake` in `[ANV-BELOW]` and `[ANV-PICK]`) again in the game's truth:
to the site, the job, and home. Who of theirs came within its sight is who it would have met, and the square law says what
share of its life they cost. Prints priced against true by band; `--to 10:00`, `--list`. Units that would have turned to a
commander that never came are not in it. A real game is read from its recording (`game_view.py capture`), and there the last
line says how we knew the foes met on the trips priced far too low: seen, on radar, unseen or not built yet. `--log <file>`
closes another version's forecasts (a `decide` replay) against the same truth. `python -I tools/com_close.py runs/v1a89
[more runs]`; in the overview.

#### `finish_close.py`, `claim_close.py`, `bomb_close.py`: three more forecasts closed

Run by nothing until 2026-12-22 (owner: "optimize and use all tests"); in the overview since. `finish_close.py`: a job's
forecast seconds against when its building was done, by how many frames stood open beside it. `claim_close.py`: the
extractors we forecast the other side to have (`[ANV-CLAIM]`) against those that stood, as precision and recall.
`bomb_close.py`: each bomber run's kill and loss forecast (`[ANV-BOMB]`) against what it did. All need `truth.txt`.

#### `gone_close.py`: how long a raided extractor stays gone

A raid is worth the extractor's price and its metal a second for as long as it is gone (`t_c=` of `[ANV-RAIDP]`:
their builder's walk and build time, a third of the truth; the open fault is in raid-model.md). Each party's forecast is paired with the seconds until that side began one there again, from
`truth.txt` or, for a real game, its deep capture. n57 (eight practice games and v1a88-v1a90): 57 targets killed, told
49 s, was 170 s. It also counts the parties sent where one stood against the odds they were told (`odds=`; a line without
it took the target as certain, as the code does now). `python -I tools/gone_close.py runs/<run> [...] [--list]`; in the overview.

#### `pick_close.py`: each job's finish forecast against what happened
Every builder's pick says when its job will be done (`[ANV-PICK] ... kind:def@x,z v= t=`, walk and build). The round's lead
for that builder (`[ANV-COMMAND] ... split ... #u=n/m:def@x,z`) is paired, once per job, with the frame of that kind
born there and the frame it was done (`g00/truth.txt`). Prints per kind the jobs done within half to twice their forecast,
late (over twice), early, never done by the game's end, and never begun, with the median of real over forecast; `-v`
lists the late and never-done ones. Sims kn_0-3 had 12-23 jobs per game late against 1 early, before picks stopped
counting the free builders the same round sends elsewhere (`spare_bp`). `python -I tools/pick_close.py
runs/sim/ko_0/g00 [--team 0] [-v]`

#### `hold_check.py`: a site's survival as priced, against what happened
Every pick prices a site with the share of a raid on it we win (`held=`, `won=`). This sets each price against the
building put there and whether the enemy killed it within the pick's horizon. `python -I tools/hold_check.py rs263`
reads a real game's deep capture. `python -I tools/hold_check.py runs/sim/self72 [--team 1]` judges an in-memory game
against the world model's own truth (`g00/truth.txt`: every unit born, finished and killed - a `born` line ends with the
id of its builder, a `dead` line with the killer's team, id and kind, `-` for none - and the armed units' places each second, written by `play`). A building no raid came near within its horizon counts as kept: it stood, so a
low price on it was wrong (`(no raid came)` in `--list`, counted on the summary line).

#### `army_close.py`: the fighters forecast from our labs, against those made
Each metal spot is priced with the fighters our labs will have made by the time a raid comes (`plan_held`, from
`[ANV-PLANARMY]`, less the seconds booked for constructors, `[ANV-PLANCON]`).
`python -I tools/army_close.py <infolog>...` sets that forecast, each half minute, against the fighter metal finished in
the next 60 and 120 s, and counts the forecasts within half to twice, over and under. On 8 openings of 14 minutes it
showed the forecast 4 to 11 times too high in the first two minutes and, never renewed after 2:26-3:57, a quarter of what
was made from 6:00 on.

#### `expand_close.py`: when the orders said our next extractors would stand, against when they did
A builder's order is chosen for the extractor spots its plan opens and when (`x`), the largest part of an opening's value;
the plan logs those times (`xt=1@16/2@106`: the next one 16 s from then, the second 106 s).
`python -I tools/expand_close.py <infolog>...` sets each chosen order's times against the extractors that stood after it, by
how many stood and not by place, and counts those within half to twice, too soon, too late and never.

#### `shots.py`: how weapons really land
Damage landed per shot fired against the def's damage, split by the target's speed and by the distance as a share of
range, over the deep capture: what the AI's `[ANV-LAND] share=` should read. `python tools/shots.py --weapon NAME`
`python tools/shots.py --sim runs/sim/<name> ...` sets the world model's landing against the capture's, gun by gun (every shot
fired against all it landed; a rapid-fire gun, counted fewer shots than it fires, is marked `-`).

#### `firing_range.py`: every weapon against every target, in the engine
A headless game with cheats where each attacker fires on each target (still and moving, near and far), and the damage
landed is set against what `Defs::dps_reach` assumes. `python tools/firing_range.py run runs/range1`, then `show`.

#### The live page's API: everything on the page, readable

`tools/live.py` serves, next to the page, `/api?run=<run>` (the index: every view, tool and log tag), `/api/flags`
(what is wrong in this game, read off the views, every amount in metal: the army held home while the larger army
(harness army metal), its reckoning of the enemy army (`budget=`) against the truth, the most units and buildings lost
in one minute (harness `lost_m`), raid parties beaten, builder retreat orders a minute, time short of
metal or energy, any minute the army decided anew (stance or target, an `[ANV-ARMY]` line not `kept`) on a third of
its looks or more (stance thrash), any look whose guard posts held more units than the body (`stances.post_hold`), nothing repaired while build power stood unused (`totals.rep_hp` 0, `bp_used_s` under `bp_s`), the start search over a second before frame 0 (`plan.ms`, from `[ANV-START] ms`; `start_all` holds the other parts), any part of our work more than once a frame (2,160 calls a game minute) and all parts together over 35,000 a game minute (`busy`: minute, busiest part, its calls, its ms, all parts' calls; from `[ANV-TIME] jobs`, the engine's questions too; drawn as
*Busiest part* and *All parts*), and every issue topic below every same-map 1v1 winner at 5, 10 or 15 minutes; none where the map has no such winner), `/api/view/<key>`
(one key of `data.json`, dotted to reach inside one: `stances.raids`; `?at=m:ss` cuts its time rows there), `/api/text/<tool>` (an overview tool's kept text;
`?fresh=1` runs a Python one again) and `/api/log/<TAG>`. The page shows the flags as *What is wrong*.
`/icons.json` is the icon and size of every unit kind, and `/icon/<file>` one picture, both read from the installed game's own
package (`icons()`, `gamedata/icontypes.lua`); with no game installed the map draws dots in the side's color.
`/api/view/version` is the version the game belongs to and every game it played (`version()`): in memory the build, read from the folder's name (`seed_<version>_<seed>` or `<version>_<seed>`), with every other version that played the same seeds and how many; in real games the commit in `code.json`. A version with fewer than 4 finished games, or compared with another over fewer than 4 shared seeds, is a flag (`version`): no version is judged on fewer than 4 games (owner, 2026-12-17). The page shows it in *Gates and version*.
`/api/view/gates` is every gate on the game (`gate_view`, judged by `gates_back.judge`, the same as the backward run):
a row per gate with its tool, its kind (*refuses the install*, *held at 0*, *ratchet*, *issue*), this game's result
(`fail`, `blind` or `pass`), when it first failed, what and the evidence, and how many real and in-memory games fail it
(from `runs/gates_back_sum.json`); the decision gate's copies of the stop gates are one row. The page shows it as
*Gates and version*, the failures that refuse the install first in the order the game met them; its faults are also the
gate flags of `/api/flags`. Every answer carries `outcomes` (each listed run's result, `win`/`loss`/`draw` or null while it plays,
from the harness's `RESULT` line): the word before each run in the page's list of games (won, lost, live, no result).
No answer waits on working a run out (owner, 2026-12-19: "10 hours wait"; v1a77 at 50:00 took 142 s cold). A run never worked out answers at once with `building` and the seconds so far, while a background thread works it out; the page says so and asks again. The views come first with the gates as last judged (`gates.judging`, the page says so); the gates are judged beside them. `coverage` works out only frames new since its last answer, and `decision_gate.faults` is kept per log state, so the stop gates run once per build, not twice.

#### `stances.py`: what each part of the AI was set to do

`python -I tools/stances.py <run>` prints, from the game's own log lines, the army's stance minute by minute (`[ANV-ARMY]`:
defend, intercept, raid, retreat; each group's option as it changes in `[ANV-STANCE]` (strike, defend, fall, advance,
join, hold; [stance.md](docs/wiki/stance.md)); time in each; our army metal (harness), the enemy army's metal as reckoned
(`budget=`) and of it out of sight (`unknown_m=`), whether the decision changed stance or target (`stances.army`'s last
column, 1) or kept them (0), and the harness truth. The log's `ours=`/`enemy=` are strength,
sqrt(dps x hp), not metal: the API keeps both, the charts and flags use metal), every raid party with its size, target and how it ended
(`[ANV-RAIDP]`, and what each did against its forecast: `[ANV-RAIDB]`), the targets the attack weighed each time its target changed (`[ANV-ATT]`, `/api/log/ANV-ATT`: the best eight with `v= t= on_way= round|short taken= killed= loss=`; `walk=round` and `via=` on the `[ANV-ARMY]` line mark an attack walking round their towers), every raider that hit a building or constructor of ours and whether we killed it (`[ANV-HITB]`), every tower ordered with its extractor (`[ANV-PAIR]`), hunts (`[ANV-HUNT]`: the raider, the hunters `n=`, the metal `saved=` (what it would kill after the meeting, to the horizon) against `loss=`, and the meeting `met=`; a hunter due at the meeting guards the building of ours nearest it there, and attacks a raider it only heard once that raider is within its own reach of where the shot came from; `end ... raider not met` when an unseen raider's meeting passed without it), the commander's states (`[ANV-SAFE]` fight/hold/leave, `[ANV-RESCUE]`,
`[ANV-CLOAK]`), builder retreats, guard posts (`[ANV-POST]`) and what the economy was short of (`[ANV-DECIDE]`). The
live page draws the same as the *Stances* under *What Anarva decided*: army metal over a stance band, then one lane per part
on one clock. Last it prints the decision tree as taken (every decision line as part > branch > outcome, with counts:
the army kept or chose again and which stance, the raid planner's "no party" against parties sent and how they ended, the
lab's roles and units, builders' picks and retreats, the plan going on, weighed again or stale and why, the commander,
guard posts); the page draws it as *The decision tree as taken*, a circuit whose links are as wide as the times taken up
to the replay cursor, those of the last 30 s solid. Both are `stances` in `data.json` (`army`, `raids`, `hunts`,
`com`, `flee`, `stay` (builders kept at their job under fire, [t, def, unit]), `posts`, `econ`, `post_hold` rows [t, units at guard posts, units in the body] per look, and `tree` rows [t, part, branch, outcome] indexing `names`). `overview.py` runs it.

#### The decision tape on the live page

Owner, 2026-12-08: "ALSO VISUALISE THE DECISION TAPE ON THE WEB INTERFACE". Under the decision tree the page draws the
game's tape (`runs/<run>/g00/tape_0.txt`, the format under *The decision replay*) per 10 game seconds:
- *engine calls*: what the AI asked of the engine, stacked by callback group (`Unit`, `Economy`, `Map`...); orders
  (`order move`, `order build`...) and path questions (`path init`, waypoints) are their own groups, named from the
  command topics in `core-rs/src/ffi/commands.rs`;
- *engine ms*: the time the engine spent answering them (the `T` lines);
- *events*: the engine's events by kind (damaged, enemy in sight, order done...), updates left out.

The panels' scale is the game after its first 10 s: the init reads every def once, and its bar is clipped (marked ▲,
its count in the tooltip). Under them, the callbacks that cost the engine most time over the whole game. The hover shows
each bin's counts, the answers that changed (`K`) and the questions asked for the first time (`D`). It is `tape` in
`data.json` and `/api/view/tape` (`bin`, `groups`, `events`, `rows` [t, calls, ms, changed, new, {group: calls},
{event: n}], `top` [callback, calls, ms], `updates`, `size`, `died` [t, unit] of ours lost, the engine's destroyed events), parsed once per tape and cached by its size and time.
v1a14: 470-850 orders a game minute from 11:00 to 17:00, the army's guard posts and ticks first (`decide` names the part); `Map_findClosestBuildSite`
cost the engine 101 ms over 531 calls, the most of any callback.

#### `issues.py`: the issues opened by hand, measured on a game

`python -I tools/issues.py <run>` lists every ask of the open GitHub issues the owner and Vritrasura108 wrote
(`docs/issues_manual.json`: the asks in their words, a status and a note), and, where the game logs it, what this game
did: extractor upgrades, the tech 2 lab, hovercraft on a dry map, the same lab twice, the first scout and radar (each
against the same-map 1v1 winners' first), constructor turrets against peak metal income, energy before the first lab,
extractors by 4:00 and 8:00, Junos, seismic and AA, sight coverage and the result. The live page shows the same as
an ask's status changes with the change that answers it. It then prints, at 5, 10 and 15 minutes, what the issues talk
about, as the live page draws it over the whole game in "What the issues ask for" (`topics` in
`data.json`): extractors upgraded (share of standing extractors at tech 2), metal spots held (share of the map's spots),
army at tech 2+ (share of army metal), constructor turrets, defences, scouts, radars, counter-intelligence (Junos,
seismic), hovercraft and the map in sight. Ours and the opponent's come from the unit history (finished units every
5 s); each same-map 1v1 winner's from the deep capture (`d_unit` finish and death, `d_spot`, `d_vision`), to the end of
the game they won, and their average (solid grey: every 10 s the mean of the winners still playing, each at its last
value). `overview.py` runs it.

#### `tiers.py`: tier advancement against the winners
When each side finished its first lab of tech 2 and 3 and its first unit of that tech, next to the players who won 1v1
on the same map (a line saying so when our library has none), each with the minute it won. The live page's *Tier advancement*
chart as text, from the same functions of `live.py`. `python -I tools/tiers.py <run>`; `overview.py` runs it. v1a14:
ours T2 lab 10:55 (first unit, a Welder, 11:15); the three winners on Comet Catcher Remake 1.8 won at T1 (10:06, 14:30, 18:00).

#### `overview.py`: every per-game tool on one run
Runs each per-game tool on a run and keeps its output (`runs/<run>/overview/`) for the live page, so all the work on a
game is on one page. `swing.py` runs it after every game. `python tools/overview.py rs218`

#### `map_metal.py`: the map's metal and where players put extractors
Reads a map's metal layer from its archive (unitsync), joins it into patches as BAR's spot finder does, says whether it
is a metal map, and sets the same-map players' extractor places (`runs/replays.db`) against the patches.
`--tape-out TAPE COPY` writes a copy of a tape recorded before the AI read the layer, with the layer added, so the
in-memory game runs current code on it.

    python -I tools/map_metal.py "Comet Catcher Remake 1.8" [--near x,z] [--tape-out runs/vs113/g00/tape_0.txt copy.txt]

#### `gen_tape.py`: the tape's callback wrappers
Generates `core-rs/src/tape_gen.rs`: a recording and replaying wrapper for every engine callback the core calls, read
from the engine header's argument names. Rerun when the core starts calling a new engine function. Three are wrapped by hand
in `tape.rs`: `Engine_handleCommand`, `Log_log` and `File_getContent` (a file's text, which no argument name tells the
generator is one).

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

#### `local_mix.py`: army composition in its local context
From the deep capture: every 10 s each side's armed units are linked into groups (within the longer of two weapon
ranges); a group of ours and one of theirs that come within range *meet*. Each meeting shows both groups' kinds, metal and
reach (longest / metal-weighted mean range) and the metal each side lost there in the next 10 s; then the sums by pairing
(our leading kind against theirs) and by the make of their group. v1a48: Janus groups against Bulls lost 3,561 metal
for 1,180, out-ranged in all 24 meetings. `python -I tools/local_mix.py ours-v1a48 --team 0`; a winner's replay id with
its team reads the same way.

#### `army_moves.py`: where an army stands and where it fights
From the deep capture: each minute the army's metal, its place on the line from its start to the enemy's (centre and
leading group), its groups, and where its damage landed; the medians for winners, losers and our games, and when each
moved out and pulled back. `python -I tools/army_moves.py --map "Comet Catcher" --ours ours-v1a10:0 --until 20`.
`--log <infolog> --line x,z:x,z` reads a game of ours with no capture (one played in memory): the army's decisions per
minute by mode and where they sent it.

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

## Documentation

**Working rules and process**
- [CLAUDE.md](CLAUDE.md): the owner's standing rules (compare with players, no constants, simulate in memory, measure everything).
- [PROCESS.md](PROCESS.md): the six steps of every change (decisions, conditions, ranked gaps, replays, decision, verify).
- [CHECKLIST.md](CHECKLIST.md): what every game is checked for (`check_game.py`).

**State and record**
- [PROGRESS.md](PROGRESS.md): every change and its games, newest first.
- [FEATURES.md](FEATURES.md): what the AI does now, by module.
- [AUDIT.md](AUDIT.md): every random number and constant found, and what replaced it.
- [SCRIPT_SIGHT.md](SCRIPT_SIGHT.md): which engine facts the AI reads, which it is still blind to, and the engine-rule audit of the world model.
- [GitHub issues](https://github.com/hclivess/anarva-bar-ai/issues): open work; every remark from the owner's games becomes one.

**Reasons**
- [REPLAYS.md](REPLAYS.md): the replay library, its tables and how claims cite it.
- [STRATEGY.md](STRATEGY.md), [TACTICS.md](TACTICS.md): the reasoning (Sun Tzu, Clausewitz, Lanchester, replays).
- [GUIDES.md](GUIDES.md): what published guides say about why players decide as they do.

**The decision tree** ([docs/wiki/index.md](docs/wiki/index.md), also built as one page by `wiki_page.py`): every
decision, what it chooses between, when it runs, its inputs, its value, its tie-break and its log line, with `file:line`
references and the replays the code cites.

| Page | What it covers |
|---|---|
| [architecture.md](docs/wiki/architecture.md) | the parts of the core and how a frame runs through them |
| [init.md](docs/wiki/init.md) | what is read once at start |
| [start.md](docs/wiki/start.md) | the start position and faction |
| [sight.md](docs/wiki/sight.md) | what the AI sees and remembers |
| [valuation.md](docs/wiki/valuation.md) | the one measure: metal-equivalent over the horizon, minus risk |
| [economy-sim.md](docs/wiki/economy-sim.md) | the economy simulator |
| [raid-model.md](docs/wiki/raid-model.md) | what the enemy can bring where, and when |
| [builders.md](docs/wiki/builders.md) | which job a builder takes |
| [order-search.md](docs/wiki/order-search.md) | the order of a builder's jobs |
| [orders.md](docs/wiki/orders.md) | how decisions become engine orders |
| [towers.md](docs/wiki/towers.md) | towers |
| [labs.md](docs/wiki/labs.md) | what the labs make |
| [commander.md](docs/wiki/commander.md) | the commander |
| [army.md](docs/wiki/army.md) | the army: fight, hold, raid |
| [safety-retreat.md](docs/wiki/safety-retreat.md) | retreats and rescues |
| [scouting.md](docs/wiki/scouting.md) | scouting |
| [engine-questions.md](docs/wiki/engine-questions.md) | what the AI asks the engine and when; the builder's plan |
| [frame-budget.md](docs/wiki/frame-budget.md) | how the work is spread over frames |
| [offline.md](docs/wiki/offline.md) | the offline tools and the in-memory games |
| [logs.md](docs/wiki/logs.md) | every log tag |
| [open-gaps.md](docs/wiki/open-gaps.md) | every fixed number and fallback still left |

## Background

### Where the core came from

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

### Questions and answers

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

- **Anti-nuke:** built when what of ours their known nukes would kill over the horizon, and it stops, beats its cost (job kind `antinuke`): a launcher seen, heard, or a blast landed.
- **Our own nukes:** never yet: no job kind values a silo, and nothing picks its target or fires it.
- **Cameras:** placed where the loss heatmap shows unseen losses.
- **Cloak:** every unit that can cloak (Twilight, cloakable fusion, Pit Bull, Ambusher, Eyes, Gremlin, Sniper, commander, Spy) puts it on when one of theirs could reach it before it could reach cover, and the chance of that times its value beats the cloak's energy for one look; the same test keeps it on (`[ANV-CLOAK] ... on ... stay`).
- **Not yet:** transports and cloaked infiltration (issues #28, #75).

License: GPL-2.0, the same as CircuitAI and Beyond All Reason, which this is derived from.
