# Anarvā

**An AI player for [Beyond All Reason](https://www.beyondallreason.info/) (BAR), the free real-time strategy game.**
You add it to a match like any other bot. It builds a base, grows an economy, scouts, fights and tries to win.

The name comes from the Sanskrit *anarvan*: unrestrained, boundless, irresistible. In the Bhāgavata Purāṇa, Anarvā is
one of the generals of Vṛtrāsura. The name is also the design: no build order from a table, no fixed timers, no dice.
Every choice is worked out from the game in front of it.

![The live page during a game: who is ahead, the battlefield and what decided the game](docs/live_page.gif)

*The live page, which shows what Anarvā sees and why it acts. This is a win on the map Angel Crossing, 25 December 2026.*

**On this page:** [How good is it?](#how-good-is-it) · [Install](#install) · [How it decides](#how-it-decides) ·
[The Academy](#the-academy) · [The tools](#the-tools) · [Watch a game live](#watch-a-game-live) · [How it is developed](#how-it-is-developed) · [Read more](#read-more)

## How good is it?

**Not good enough yet: it has never won a four against four against the AI that comes with the game.** (As of 2 January 2027.)

Measured against BARb, the game's built-in AI, on its "hard aggressive" setting and without any bonus:

- **One against one:** three of the last four games won, in 8, 17 and 25 minutes.
- **Four against four:** all of the last fourteen lost. In the latest, its army was the larger one from minute 20 to 30, and it
  took no ground with it.
- **Against people:** its two latest team games were lost, after 17 and 40 minutes.

**What is being worked on now:** fights. It sends units into battles where they are outnumbered, and loses far more than it destroys.
It is also learning to work as a team with [roles](#roles), and to know its units in [the Academy](#the-academy).

Every game, with what went wrong in it, is in the [progress log](PROGRESS.md).

## Install

You need BAR installed and started at least once. Then pick one way.

### From a release (easiest)

Download the newest package from the [releases page](https://github.com/hclivess/anarva-bar-ai/releases) and unpack it.

| System | Package | Install | Remove |
|---|---|---|---|
| Windows | `anarva-<version>-windows-x64.zip` | double-click `install.cmd` | `install.cmd -Uninstall` |
| Linux | `anarva-<version>-linux-x64.tar.gz` | `./install.sh` | `./install.sh --uninstall` |

**macOS:** there is no package, because BAR itself runs only on Windows and Linux.

### From source (Windows)

You need [Rust](https://rustup.rs/). Close BAR first, because Windows can't replace a file that is in use.

```powershell
cd core-rs
cargo build --release
cd ..
powershell -ExecutionPolicy Bypass -File tools/install.ps1 -Latest
```

`-Latest` installs the code as it is. Without it, the installer accepts only a version that passed
[all checks](#every-gate).

### Show it in the game

BAR's lobby hides extra AIs at first:

1. Create an empty file called `devmode.txt` in the BAR data folder.
2. Restart the lobby.
3. Open **Settings → Developer** and untick **simple AI list**.

Now add a bot to a battle and choose **Anarva stable**.

### Play online with friends

Only the player who adds the bot needs it installed. That player must be playing, not watching, and must stay until the
end, because the AI runs on their computer. More in the [install notes](Anarva/README.md).

## How it decides

Anarvā acts as one commander, not as a crowd of units that each do their own thing.

```mermaid
flowchart LR
    A["See<br/>what we own,<br/>what we know of the enemy"] --> B["Compare<br/>what each choice costs,<br/>gains and risks"]
    B --> C["Order<br/>one plan for<br/>every unit"]
    C --> D["Check<br/>did it turn out<br/>as expected?"]
    D --> A
```

- **Everything has a price.** A wind turbine, a tank, an attack or a retreat is valued in one currency: metal gained
  or lost over the time ahead. The best value is chosen.
- **It looks ahead.** Before it spends, it plays its own economy forward in its head to see if metal or energy would
  run out. Before it fights, it estimates who would win.
- **It checks itself.** Each forecast is written down and later compared with what really happened. A forecast that
  misses is the first thing to be fixed.
- **It plays fair.** It knows only what its own units and radars have seen.
- **It learns reasons from people, not numbers.** We study recordings of top players to find out *why* they do
  something. Anarvā then makes that decision from the live game, and never copies their build order.

### Roles

A strategy is one aim for the whole team, with a role for each player and a time by which it is due. All Anarvās of a team decide together who grows
the economy and who makes units: those nearest the enemy make units until they keep up with what the enemy adds, and the safest grows. It is weighed again
as the game goes, so the parts change hands.

You can decide it for them in chat, as their teammate:

| Say | and |
|---|---|
| `anarva eco` | all of them grow the economy |
| `anarva army` | all of them make units |
| `anarva auto` | they decide for themselves again |
| `anarva blue eco`, `anarva 2 army` | only the one of that colour, or that number among them |

They answer in ally chat. Opponents and spectators are not listened to.

There are two roles, and each has its own ways to play it. A player has one role at a time, and can play it in more than one way.

| Role | Way | What the team gets from it | |
|---|---|---|---|
| **Grower** | | the economy that wins the later game | plays today |
| | **Tech** | advanced constructors and strong units for everyone, early | next |
| **Arms** | | makes units: holds the line, keeps the grower alive, attacks | plays today |
| | **Front** | ground units and the Commander forward, a strong place in the middle | next |
| | **Air** | scouting, transport, bombing, help against raids | next |
| | **Sea** | the navy | next |
| | **Hunter** | wears down armies and Commanders by [Hit and Heal](#the-academy) | planned |

Front, tech, air and sea are the game's own roles, as its maps give them to players.

It is one library written in Rust, in [`core-rs/`](core-rs), and uses no code from BARb.
The details are in [how it decides](docs/wiki/how-it-decides.md), and every single decision is in
[the decision tree](docs/wiki/index.md).

## The Academy

Good players know what is special about each unit, and play it that way. The Academy is how Anarvā is taught the same.

1. **Study.** [`tools/academy.py`](tools/academy.py) reads the game's own file of every unit, lists what is special about it, and says whether
   anything in Anarvā decides with it.
2. **Understand why.** What makes it strong is worked out from those facts, and checked against recordings of players.
3. **Practise.** It becomes a scenario that Anarvā has to play from both sides: against the unit, and with it.

**First lesson: Hit and Heal.** The Gunslinger repairs itself by 50 health a second, even in a fight, and reaches farther as it gains experience. It outranges
and outruns a Commander. So it shoots from its longest reach, leaves before it dies, heals and comes back. Anarvā does not play this yet: its forecast of a fight
does not count the healing. The scenario is being built.

Stuns, burning ground, chain lightning, drones and units that radar can't see are known to nobody in Anarvā's decisions either. They are the next lessons.

### Scenarios

A scenario is one hard situation that Anarvā has to get through, again and again, until it does.

| | What comes at Anarvā | Played in | |
|---|---|---|---|
| 1 | **Constant spam:** one cheap raider without end from the first minutes (Pawns, Grunts, Blitzes or Incisors), sent round our extractors and base | memory | can be played |
| 2 | **Hit and Heal:** Gunslingers that shoot, leave, heal and come back | | being built |
| 3 | **Air raid:** 250 fighters and 60 bombers that fly at our most valuable buildings every two minutes from 30:00, in a 4v4 | the real game | can be played |

```
python -I tools/scenarios.py run pawns --exe <play.exe>
python -I tools/scenarios.py air runs/air1
```

What each run of them showed is in [PROGRESS.md](PROGRESS.md); how the air raid works is in [the tools](docs/wiki/tools.md).

## Watch a game live

With [Python](https://www.python.org/) installed, run this in the project folder:

```
python tools/live.py
```

Then open <http://localhost:8790>. The page shows a test game played with this project's tools: who is ahead, the map,
the biggest problems so far, and the reason behind each decision. Drag the bar at the bottom to go back in time. The
page only reads the game's log and never touches the game. Everything on it is explained in
[the live page](docs/wiki/live-page.md).

![A whole game on the live page: the map with every unit of both sides, what each mark means, and the figures](docs/our_game.gif)

*The live page playing through a whole game. Here Anarvā (Legion, blue) wins a 1v1 against BARb hard aggressive (Cortex,
orange) on Hooked in 19:17, on 2026-12-27. Its 4v4s against the same opponent are still lost.*

### The deep capture

A game's log only says what Anarvā *believed*. So every real game is also played back from its recording with everything switched on: where each unit of both
sides stood, its orders, its health, who shot whom and who killed it. That is the deep capture, and recordings of top players get the same one. It is what
lets us set beliefs against the truth. In the game of 2 January the log said that 59 units of an attack of 79 were alive when it ended. The recorder showed 5.

- [`game_view`](tools/game_view.py) captures one of our games and shows what we were blind to when we lost something.
- [`replay_deep`](tools/replay_deep.py) does the same for players' games, and [`replay_view`](tools/replay_view.py) shows one of them.
- [`watch`](tools/watch.py) shows a game fight by fight, and [`attacks`](tools/attacks.py) what truly became of each attack.

The capture was skipped for a long time by mistake. From the next game on it is made again after every one.

## How it is developed

1. **Practice in memory.** A change is first tried in simulated games, which run many times faster than real ones.
2. **Automatic checks.** Then it goes through the gates listed below: checks that look for known mistakes.
3. **Real games.** Then it plays real games, one at a time. Each is recorded, watched and written up, and its largest
   mistakes are worked on first.

We measure Anarvā against **human players who won one-against-one on the same map**, not against BARb. BARb is only the
opponent.

![Metal, energy, army and extractors by minute: winning players compared with one game of Anarvā](docs/replay_research.gif)

*Blue: what 109 winning top players had at each minute (the line is the middle player, the band the middle half).
Orange: Anarvā in its win on Angel Crossing.*

### Every gate

A gate is a check for one kind of mistake. A failed gate is reported with every fault it found, and the fault is worked
on. No gate ever ends a game. The exact rules and limits are in [the gates page](docs/wiki/gates.md).

<details>
<summary><b>Show all gates</b></summary>

**Must pass** (a failure withholds the version's approval, or stops the test game from starting)

| Gate | Fails when |
|---|---|
| `tests` | a test fails, so a mistake fixed earlier is back |
| build | the code does not build |
| in-memory game | the 36-minute simulated game does not finish |
| won in memory | the simulated game against BARb is not won |
| BARb profile | the opponent is not BARb on "hard aggressive" |
| `tape` | the simulated game uses a recording of another game version |
| committed | a real game is started with code that was not saved to the project history |
| sim speed | an hour of simulated play takes longer than 0.6 seconds |
| `comments` | a decision in the code has no explanation |
| `compare` | a failure is reported without the comparison with human winners |
| `start` | the start position was refused or empty |
| `commander` | our own commander is not recognised |
| `opening` | a fourth metal extractor comes before three other buildings |
| `boost` | the commander did not help to make the first constructor |
| `noradar` | there is no radar tower by 3:36 |
| `stall` | energy runs out |
| `spill` | metal is thrown away because the store is full |
| `t2`, `t3` | there is no advanced lab by 30:00, or no top-tier one by 54:00 |
| `duplab` | one team begins a second lab of the same kind before 32:00 |
| `eaten` | a lab is recycled sooner or more often than winners do |
| `rebought` | a recycled lab is built again more often than winners do |
| `door` | a building blocks a lab's exit |
| `dear` | an energy building is ordered though a cheaper source was available |
| `exposed` | more buildings that could stand anywhere are shot down than winners lose |
| `decide` | a decision is made and then dropped |
| `conflict` | a building is recycled while another of its kind is ordered, or a lab is recycled |
| `flip` | the army keeps changing its mind |
| `reverse` | any other decision goes back and forth |
| `swing` | a value behind a decision jumps between plus and minus |
| `undone` | a decision is reversed before it could pay off, or the first factory is planned and passed over twice |
| `redecided` | the same building is decided more than once |
| `against` | an order is given though its own forecast says it loses |
| `rate` | more orders are given than events in the game call for |
| `churn` | one unit gets more than 12 orders in a minute |
| `repeat` | one unit gets the same order three times in a row |
| `dither` | a unit is turned back halfway |
| `unfinished` | a builder gets a fourth building with none of them finished |
| `refused` | a building is ordered again where the game refused it |
| `held0` | a fighter is counted as holding nothing where a raid takes what lies open |
| `nan` | a price is no number |
| `unsent` | an order is made but never sent |
| `outside` | a unit is sent off the map |
| `idle` | a builder, lab or turret stands without an order |
| `stuck` | a builder has no work while metal or energy is wasted |
| `glut` | an energy maker is built while energy is thrown away |
| `guard` | an army stands guard where nobody comes, longer than an attack takes, while we are the stronger side |
| `aimless` | fighters are free and their buildings known, and none of them is a goal, two looks running |
| `insub` | a unit gets an order from a part that does not command it |
| `apart` | a unit acts outside the one shared plan, or is sent to two teams' goals at once |
| `decider` | an order is given outside the common decision round |
| `decider` (source) | the code makes one decision in more than one place |
| `unbound` | work is done that no event in the game asked for |
| `reader` | a question to the game is asked outside the common reading step |
| `noaa` | aircraft took more from a team than two anti-air towers cost, and it had finished no anti-air |
| `overpaid` | a lab made a constructor told to be worth more than the jobs it is listed for |
| `shortsight` | the plan's look-ahead collapses and comes back within a minute |
| `asking` | the game is asked questions in more than 1 frame of 30 |
| `silent` | no attack or base call was weighed for 3 minutes |
| `lean` | too many calculations are made in a game minute |
| `unanswered` | the simulated world had no answer to a question |
| `line` | a walk is timed as a straight line, ignoring the ground |
| `ruledout` | the enemy's true start was ruled out |
| `diverge` | a real game went differently from its simulated games |
| `priced` | a builder died where the risk was judged as nothing |
| `misjudged` | a fight expected to pay off lost more than it killed |
| `overrated` | all such fights together lost more than they killed |
| `unshared` | one of our teams had no metal or energy, two looks running, beside an ally whose store was full |
| `slowlab` | a team's first advanced lab isn't done by twice the time forecast when its builder was sent |
| `nomex` | one of our teams has never had an extractor a minute after an ally of ours held two or more |
| `deserted` | one of our teams lost most of its base within a minute while an ally's army stayed away, or came too late |
| `loner` | one of our teams built its own advanced lab after an ally had begun one, and never asked an ally for a constructor |
| `bombed` | two or more bomber runs together lost more metal than they took |
| `kepthome` | fighters called home to defend were never let go |
| `unclosed` | a fight was never compared with its forecast |
| `blindraid` | fighters sent at a spot nobody had seen (owner: "why do you guess") |
| `marched` | a goal of the army's, told to pay off, lost more than it destroyed |
| `comp` | a part of the army is far smaller than any human winner's |
| `trade` | we lose more metal for each kill than human winners do |
| `kind` | one of our unit types trades worse than any winner's |
| `paid` | an enemy unit type keeps killing and is never answered |
| `still` | the larger army kills nothing for three minutes |
| `alone` | units die outnumbered while the whole army is larger |
| `slow` | fewer raiders are met in time than by any human winner |
| `raided` | raiders do damage and are not met at all |
| `flee` | a builder runs from enemies without reaching cover |
| `dud` | Juno missiles are fired and never hit anything |
| `recurring` | the same fault shows up in at least half of comparable games |

**Reported as work to do** (from the game's log)

| Gate | Fails when |
|---|---|
| `converter` | energy is turned into metal while energy is short |
| `lab2` | a second identical lab is built while metal is already spent |
| `offmap` | a lab is built that no human player built on this map |
| `upgrade` | no extractor is upgraded within two minutes of the first advanced constructor |
| `raid` | nothing is killed within two minutes of our first armed unit |
| `mono` | one unit type is a larger part of the army than any winner's |
| `fed` | the enemy collects more metal from wrecks than we do |
| `spam` | the log grows by more than 15,000 lines a minute |
| `blind` | a check cannot run because the log lacks its data |
| `rate-warn` | there are many orders for few events (an early warning) |
| `re-order` | a building is ordered at one place again and again |
| `site`, `plan` | a building site or a plan is dropped or out of date |
| `unbuilt` | something is ordered and never built |
| `dropped`, `outbid` | a decision is dropped, or loses to another one |
| `none-left` | something is chosen that nobody can build any more |
| `scout` | scouts are sent again where they saw nothing new |
| `attack` | an attack starts although a loss is expected |
| `loop` | the same thing is decided again word for word |
| `ledger` | a plan of the army lost more than it killed |
| `forecast` | less than half of a forecast came true |
| `stall` | the energy store stays nearly empty |
| `starved` | one resource is missing while the other is wasted |
| `banked` | resources pile up unspent |
| `waste` | metal is thrown away |
| `tier` | the enemy has stronger technology than we do |
| `knowing` | we do not know where most enemy units are |
| `winners` | income, army or extractors are below the human winners' |
| `attrition` | we keep building a unit type that mostly dies |
| `turned` | our units die to our own fire, or to our own units taken over by the enemy |
| `killer` | one enemy unit kills six or more of ours and lives |
| `hider` | an enemy jammer hides the killers of our units and is left standing |
| `unmet` | an enemy that hit us gets no answer |
| `scouting` | we have not seen the enemy base for two minutes |
| `radar` | there are gaps in our radar cover |
| `extractors` | we lose extractors while the army stays at home |
| `passive` | the larger army waits at home |
| `repair` | damaged things are not repaired |
| `idle` | a builder stands without work for minutes |
| `wrecks` | metal from wrecks is not collected |
| `concept` | a part of the AI does nothing, or logs numbers that make no sense |
| `notrigger` | a rule that should act never does |
| `twin` | a real game and its simulated copy decide differently |
| `diverge` | which inputs made them differ |

**Speed** (the AI must never slow the game down)

| Gate | Fails when |
|---|---|
| frame | one frame takes more than 40 milliseconds |
| picks | a replayed recording leaves the recorded game |
| fixed facts | a fact that never changes is asked twice |
| growth | the work per unit grows during the game |
| 390 a minute | one part runs 390 times or more in a game minute |
| 390 a minute, late game | the same, in two recorded late games |
| 35,000 a minute | all parts together run more than 35,000 times in a game minute |
| normal speed | a 28-minute 4v4 played as fast as a person plays it: the brain is a second late, busy a second without a pause, thinks a second on one thing, or passes its first factory over twice |
| engine time | the recording lacks the time the game itself used |
| walk rate | more than one path is asked for in 10 frames (blocked in the code) |

</details>

## The tools

Every tool of the project, by what it is for. How to use each one is in [tools](docs/wiki/tools.md).

<!-- tools: written by tools/tool_names.py -->
<details><summary><b>Playing and practising</b> (17)</summary>

- [`attack`](tools/attack.py): An attack that decided a top player's game, fought by Anarvā in the real engine
- [`batch`](tools/batch.py): Run a batch of headless Anarva-vs-opponent matches in parallel and print a scoreboard
- [`e2e`](tools/e2e.py): End to end on the headless engine
- [`firing_range`](tools/firing_range.py): Firing range: every weapon against every target, measured in the engine
- [`freeze`](tools/freeze.py): Where the brain froze, per player and 5 minutes
- [`game_files`](tools/game_files.py): Extract a game's files from BAR's rapid store, for what runs outside the engine
- [`mem_of`](tools/mem_of.py): The memory games of a real game's code
- [`next_game`](tools/next_game.py): The next real game against BARb hard_aggressive, chosen, installed, played and entered by itself
- [`night_suite`](tools/night_suite.py): The night's custom games as a suite
- [`practice`](tools/practice.py): A version's practice games, played one after another and scored against a version before it
- [`puppet`](tools/puppet.py): Puppet game: a recorded player's every order given again, in the real engine, against our AI
- [`recorded_foe`](tools/recorded_foe.py): A real player's recorded game as our in-memory opponent
- [`run_match`](tools/run_match.py): Run a headless AI-vs-AI BAR match and keep its infolog
- [`scenarios`](tools/scenarios.py): Practice against the cheeses players use most: a scripted opponent in memory
- [`speed1`](tools/speed1.py): The game as fast as a person plays it
- [`swing`](tools/swing.py): Iterative method: "monitor every stat - energy, metal, army, damage taken vs dealt
- [`walled`](tools/walled.py): Did our buildings wall our own units in

</details>

<details><summary><b>Watching a game</b> (16)</summary>

- [`check_game`](tools/check_game.py): Per-game checklist: read a game's infolog and answer, minute by minute: - Am I wasting or stalling metal
- [`game_view`](tools/game_view.py): One of our games: the truth joined with what Anarva logged it knew and decided
- [`indicators`](tools/indicators.py): The indicators a game is judged by and the logic Anarva decides with, for the live page and its API. ...
- [`issues`](tools/issues.py): The issues opened by hand with what one game did on each ask, as text
- [`ledger`](tools/ledger.py): The ledger: every game we played, in order, each scored against the players who won 1v1 on the same map
- [`live`](tools/live.py): The live page and its API: the game being played, or any finished one, at http://localhost:8790
- [`logic`](tools/logic.py): The logic of the record: what the owner said, what was found, what was changed, its test, the game that ...
- [`overview`](tools/overview.py): A run's complete overview: every per-game tool run on it, each output kept in runs/<run>/overview/<tool>.txt ...
- [`owner_warnings`](tools/owner_warnings.py): Every gameplay remark of the owner, checked over one game's record and ranked by the metal it cost
- [`question_counts`](tools/question_counts.py): Every question and distance check of a replayed game, kept for the live page
- [`stances`](tools/stances.py): What each part of the AI was set to do over one game, as text
- [`symbolize`](tools/symbolize.py): Resolve the engine's crash stacktrace frames in our library to Rust source lines
- [`sync_check`](tools/sync_check.py): Did the computers of a recorded game stay in step
- [`team_logs`](tools/team_logs.py): The whole of a run's logs as one text, for the tools that look at allied teams together
- [`trace_replay`](tools/trace_replay.py): Every frame of chosen units in one of our games, from its demo played headless
- [`watch`](tools/watch.py): Watch a finished game the way a person does: the map, minute by minute, and what stands out on it

</details>

<details><summary><b>Roles and the team</b> (12)</summary>

- [`calls_close`](tools/calls_close.py): What a base's call for fighters told against what came
- [`help_close`](tools/help_close.py): Closes the help our allied Anarvās give each other with what happened, and finds who was left to fall alone
- [`home_close`](tools/home_close.py): Closes the calls home: do our fighters come to a base they are called to, or are said to be "at hand" for
- [`kept_close`](tools/kept_close.py): How long do our extractors stand against what they were priced to, and what would have told it better
- [`lab_close`](tools/lab_close.py): Closes the constructors our allied Anarvās buy of each other's advanced labs with what happened, and finds ...
- [`pace_close`](tools/pace_close.py): Closes what we believe of the enemy's army against what it was
- [`saved_close`](tools/saved_close.py): Closes what a base's call says it saves
- [`scale_close`](tools/scale_close.py): How each player of ours scales its energy, closed against the 201 recorded players who built a Fusion Reactor
- [`share_close`](tools/share_close.py): Closes what our allied Anarvās send each other with what happened, and finds what they should have sent
- [`stay_close`](tools/stay_close.py): Closes a base's "no call" against what happened
- [`vs_grower`](tools/vs_grower.py): Our players' metal income beside Liduric's, minute by minute
- [`where_raided`](tools/where_raided.py): How often our finished buildings are razed to 20:00, by how many of ours stand within 500 of them and how ...

</details>

<details><summary><b>The Academy: knowing the units</b> (27)</summary>

- [`academy`](tools/academy.py): The Academy: what is special about every unit, read from the game's own unit files, and which of it our AI ...
- [`ballistics`](tools/ballistics.py): The ballistics of a game: what each gun's shell does on its way, how much of its fire really lands, and whom ...
- [`composition`](tools/composition.py): Unit composition: ours against the players who won 1v1 on the same map, window by window
- [`did_close`](tools/did_close.py): Closes the record the labs weigh each kind of fighter by with who really killed whom
- [`hands`](tools/hands.py): The same unit kind in our hands and in theirs: metal destroyed and lost per metal fielded, pooled over games
- [`hands_chase`](tools/hands_chase.py): A ground fighter first under 75% health that turned away within 4 s: what follows it
- [`hands_damage`](tools/hands_damage.py): Damage dealt per metal-minute with a target in reach, and kills by order held and by moving or standing
- [`hands_focus`](tools/hands_focus.py): Whose guns reach a fighter when it first falls under 75% health, by the odds round it
- [`hands_guns`](tools/hands_guns.py): Damage each kind deals a second with a target in reach, in our hands and in theirs, from the tapes' hits
- [`hands_heal`](tools/hands_heal.py): Health taken off each side, how much of it was won back and how much ended in a death, by class
- [`hands_mend`](tools/hands_mend.py): Who stood by when each side's fighters won health back, and what became of the hurt
- [`hands_odds`](tools/hands_odds.py): At what odds each side's ground fighters fell, and what they destroyed there
- [`hands_reach`](tools/hands_reach.py): Share of each side's life with a target in reach or under fire, and kills in it by the odds around the unit
- [`hands_rounds`](tools/hands_rounds.py): A fighter's rounds in contact: how many, how each ends, health going in, own company round it
- [`hands_track`](tools/hands_track.py): The record the `hands*.py` tools read: the track with every building added
- [`hands_turn`](tools/hands_turn.py): A fighter's first fall under 75% health by the odds round it: who turns away, who is dead in 20 s
- [`kind_close`](tools/kind_close.py): Closes what a lab said of each kind of fighter it made against what the kind did
- [`kind_worth`](tools/kind_worth.py): What each kind of ground fighter did for the players of 4v4 replays, finished between two minutes
- [`local_mix`](tools/local_mix.py): Army composition in its local context, from the deep capture
- [`mix`](tools/mix.py): What the winners of real players' 4v4s finished beside our own games, up to a minute
- [`range_use`](tools/range_use.py): Whether each side uses its longer guns, 2:00-14:00, every 2 s
- [`real_fire`](tools/real_fire.py): What each weapon of ours really did in real games, by kind and weapon
- [`shots`](tools/shots.py): How weapons really land: damage landed per shot fired against the def's damage, from the deep capture
- [`tiers`](tools/tiers.py): What each side's new fighters are
- [`tower_worth`](tools/tower_worth.py): What small towers bring: for each side the ground towers finished by the end minute by kind, their metal, the ...
- [`unit_close`](tools/unit_close.py): The labs' forecast of each kind of fighter, closed with what the kind then did
- [`unit_trades`](tools/unit_trades.py): What each kind of unit killed for what was lost of it, over many games and both sides, by metal and by last ...

</details>

<details><summary><b>Fights and attacks</b> (33)</summary>

- [`army_close`](tools/army_close.py): The plan's army forecast closed with the fighters made
- [`army_moves`](tools/army_moves.py): How a player's army moves, minute by minute, from the deep capture
- [`attacks`](tools/attacks.py): What the attack parties took of what they were sent for, by their size
- [`bomb_close`](tools/bomb_close.py): Close every bomber run's forecast against what happened
- [`bystand`](tools/bystand.py): Who stood by while a fighter died outnumbered
- [`chase_close`](tools/chase_close.py): Our chases of raiders closed with what happened, 2:00-15:00, by the seconds foretold
- [`contacts`](tools/contacts.py): Every meeting of fighters: at what odds on the spot it began, who walked into it, and what both sides lost in ...
- [`early_dead`](tools/early_dead.py): What died early and to what, both sides
- [`fight_close`](tools/fight_close.py): Each army fight's forecast closed with what happened
- [`fighters_where`](tools/fighters_where.py): Where each side's ground fighters are, every 30 s from 5:00 to 15:00
- [`fights`](tools/fights.py): Every fight of a game, both sides measured alike
- [`first_losses`](tools/first_losses.py): What does each side lose in its first ten minutes, to whom, and was it outnumbered
- [`guard_rings`](tools/guard_rings.py): ]: our units told to follow each other in a ring, so that none of them goes anywhere
- [`hunt_arrive`](tools/hunt_arrive.py): Are a hunt's hunters there together
- [`hunt_close`](tools/hunt_close.py): Each hunt sent, closed: the foes it was told of beside those that really stood at its raider when it was sent ...
- [`join_close`](tools/join_close.py): Micro's joins closed against what happened
- [`lost_where`](tools/lost_where.py): What each side's lost metal was, 2:00-14:00
- [`mend_close`](tools/mend_close.py): How much of their fighters' lost health does each side get back
- [`micro`](tools/micro.py): Micro faults of one recorded game: how our units fought, beside the player's we met, from the deep capture
- [`move_deaths`](tools/move_deaths.py): Where the fighters that fell on a move order were sent, and by whom: see docs/wiki/tools.md
- [`odds_close`](tools/odds_close.py): Closes a large attack's odds
- [`onway`](tools/onway.py): Where fighters called to a base die
- [`order_losses`](tools/order_losses.py): Under which order our fighters died and what they killed, in memory games
- [`order_trades`](tools/order_trades.py): What each side kills for the metal it loses, by the order the fighter held just then
- [`outweighed`](tools/outweighed.py): In what fights do fighters fall
- [`party_backtest`](tools/party_backtest.py): How near each way of reading the ended attack parties comes to what the next one took
- [`players_fight`](tools/players_fight.py): How the winners of real players' games fight, beside our own games, by one yardstick, 2:00-14:00, every 2 s ...
- [`squads`](tools/squads.py): What our hunting squads met
- [`tactics`](tools/tactics.py): How a player's army fights, unit by unit, from a deep-captured replay
- [`trade`](tools/trade.py): The game's trade, by metal: what each kind of ours lost and to what, and what each kind of ours killed
- [`trades`](tools/trades.py): How each kind of fighter trades: both sides, all runs together
- [`when_strong`](tools/when_strong.py): What each side's ground fighters do while they are clearly the stronger there, 2:00-14:00
- [`where_rest`](tools/where_rest.py): Where the rest of the army was as each ground fighter died

</details>

<details><summary><b>Holding ground</b> (14)</summary>

- [`claim_close`](tools/claim_close.py): Close the forecast of their extractors against where theirs stood
- [`ext_guard`](tools/ext_guard.py): How many of each side's extractors stand in reach of an armed tower of their own at 5, 8, 10 and 15 minutes ...
- [`ext_hazard`](tools/ext_hazard.py): Extractors lost for each 1,000 s they stood, with and without an armed tower of their side in reach, by how ...
- [`ext_lost`](tools/ext_lost.py): Extractors and constructors each side lost by 15:00, by whom, and the extractors standing
- [`front_close`](tools/front_close.py): The front's forecast against what fell
- [`gone_close`](tools/gone_close.py): Close the forecast of how long an extractor a raid kills stays gone
- [`guard_at`](tools/guard_at.py): Who stood at a raided extractor, how often it fell, and what the raiders of each side did and died to where ...
- [`hold_check`](tools/hold_check.py): The spot's survival as the AI priced it, against what happened to the building put there
- [`line_leaks`](tools/line_leaks.py): What a raider met on its way in before it took a finished extractor
- [`line_manned`](tools/line_manned.py): Who stands on the front line the plan drew
- [`raid_cases`](tools/raid_cases.py): Raid by raid, the open extractors of ours that fell though a stronger group of our fighters stood within 900
- [`raid_check`](tools/raid_check.py): The raid forecast against the truth: what Anarva expected could stand on our half, and what did
- [`raid_met`](tools/raid_met.py): What a guard at an extractor is worth
- [`raid_stop`](tools/raid_stop.py): Raids stopped before they harm: does the defender meet the raider before it kills, or only after

</details>

<details><summary><b>Economy and building</b> (24)</summary>

- [`bases`](tools/bases.py): Our base beside the winners'
- [`clear_close`](tools/clear_close.py): Every clearing of old generators for a larger one closed with what came of it
- [`com_close`](tools/com_close.py): The commander's risk as priced against what stood on the trip
- [`early_spend`](tools/early_spend.py): Where each side's metal went early
- [`eco`](tools/eco.py): Economy faults of one recorded game: ours beside the player's we met, minute by minute, from the deep capture
- [`estall`](tools/estall.py): The run-up to an energy stall, from one game's infolog
- [`ewait_close`](tools/ewait_close.py): The energy forecast a refusal rests on, closed against the store the game had
- [`expand_close`](tools/expand_close.py): When the chosen order said our next extractors would stand, closed with when they stood
- [`finish_close`](tools/finish_close.py): Close every builder job's forecast seconds against when it was really done
- [`habits`](tools/habits.py): How our side builds beside the winners of recorded team games: habits a count of buildings doesn't show
- [`map_metal`](tools/map_metal.py): The map's metal as a player sees it
- [`mex_fate`](tools/mex_fate.py): What became of our extractors: built, lost and to what, builders lost, orders per spot
- [`mex_held`](tools/mex_held.py): The extractor jobs our builders took
- [`mex_jobs`](tools/mex_jobs.py): What became of each extractor job a constructor was given and then left, 3:00-15:00
- [`mex_life`](tools/mex_life.py): How long extractors live with and without an armed building of their side near
- [`mex_still`](tools/mex_still.py): Why extractors stand still: per player and 5 minutes, the extractors built, upgraded and lost, the ...
- [`pick_close`](tools/pick_close.py): Close every job forecast against what happened
- [`reclaim_close`](tools/reclaim_close.py): The death told of a builder sent to a wreck or a repair, closed against the builders that died at it
- [`sim_bias`](tools/sim_bias.py): The 30 s economy forecast against what happened
- [`sim_parts`](tools/sim_parts.py): The economy model, part by part, against the engine at the same frame
- [`spent`](tools/spent.py): Where each side's metal went, by minute: what stands plus what died, at its price times how far it was built
- [`turrets_close`](tools/turrets_close.py): Construction turrets, ours and theirs, by ten minutes
- [`walk_close`](tools/walk_close.py): Close every builder's walk forecast against the walk it made
- [`way_close`](tools/way_close.py): The danger told of a builder's way, closed against the builders that died on it

</details>

<details><summary><b>What we believe against what is true</b> (6)</summary>

- [`belief`](tools/belief.py): What we believed about the enemy against what was true, minute by minute
- [`diverge`](tools/diverge.py): Memory against the real game: where the in-memory world plays a different game from the real one
- [`on_what`](tools/on_what.py): What a player's fighters are on, by 3 minutes, from the looks for an attack that found none
- [`parity`](tools/parity.py): Parity: our models against the engine's own code
- [`play_check`](tools/play_check.py): The in-memory world against the engine: one game's build timeline set against another's
- [`unseen_close`](tools/unseen_close.py): Closes the reckoning of their army against what truly stood

</details>

<details><summary><b>Comparing versions</b> (7)</summary>

- [`analyst`](tools/analyst.py): Offline analyst: which of our measured states predict losing ground in the next minute
- [`replay_orders`](tools/replay_orders.py): What two or more versions order in the same recorded game of ours
- [`same`](tools/same.py): Same decisions: a change of structure must leave every decision as it was
- [`score`](tools/score.py): One score for a version, and a verdict on a change: better, worse or can't tell
- [`versions`](tools/versions.py): Versions of Anarva side by side on the same starts, minute by minute, also while the games still run
- [`vs_winners`](tools/vs_winners.py): Compare a batch of Anarva games with the 1v1 winners in replays.db, minute by minute, and rank the gaps
- [`winprob`](tools/winprob.py): Win-probability model from the 1v1 replays

</details>

<details><summary><b>Learning from players</b> (19)</summary>

- [`analyze_comm`](tools/analyze_comm.py): Commander study from replays played by tools/run_replay.py
- [`analyze_groups`](tools/analyze_groups.py): How fighters move together, from the deep capture
- [`analyze_maps`](tools/analyze_maps.py): Pre-match map analysis, like a player studying the map
- [`analyze_replays`](tools/analyze_replays.py): Aggregate [REPLAY] logs into per-player development curves and milestone timings
- [`analyze_vsbots`](tools/analyze_vsbots.py): How does one human beat several BARbs
- [`build_library`](tools/build_library.py): Build the replay library from the games of the best players overall: the official BAR leaderboard
- [`chat_study`](tools/chat_study.py): What players say in game, read from the demos' own chat packets: the source for Anarvā's chat
- [`cluster_replays`](tools/cluster_replays.py): Discover gameplay categories in the replay library: no labels are written in advance
- [`fetch_leaderboard`](tools/fetch_leaderboard.py): Fetch the official BAR leaderboard and save it as ref/leaderboard.json
- [`fetch_replays`](tools/fetch_replays.py): Find and download high-skill public BAR replays that this install can play back
- [`fetch_vsbots`](tools/fetch_vsbots.py): Find public replays where ONE human beats SEVERAL BARb bots, and download the playable ones
- [`replay_db`](tools/replay_db.py): Replay database: play every downloaded replay once with the analyzer widget and keep the results in SQLite ...
- [`replay_deep`](tools/replay_deep.py): Deep replay data: ingest the analyzer widget's LuaUI/Config/replay_deep.tsv into runs/replays_deep.db
- [`replay_view`](tools/replay_view.py): Look at one replay in detail
- [`replaylib`](tools/replaylib.py): Query library over the deep replay data joined with the replay index and the per-minute tables
- [`run_replay`](tools/run_replay.py): Play BAR replays headless with the analyzer widget and keep their logs
- [`strategy`](tools/strategy.py): What the best players decided above single fights, and what they had seen before each decision
- [`viz_replays`](tools/viz_replays.py): Animated GIF of the replay research
- [`viz_units`](tools/viz_units.py): Figures from the replay database, 1v1 games

</details>

<details><summary><b>Gates and tests</b> (14)</summary>

- [`calls_gate`](tools/calls_gate.py): No part and no question 390 times a game minute, on a large late game, before anything else is played
- [`comment_gate`](tools/comment_gate.py): The comment gate: every part of the Brain's decision tree carries a comment
- [`decider_gate`](tools/decider_gate.py): The one-decider gate, in the source: each decision of the side is weighed in one function only
- [`decision_gate`](tools/decision_gate.py): The decision gate: does the Brain carry out what it decides, and do its decisions agree with each other
- [`gate`](tools/gate.py): The install gate: nothing is installed that has not passed every gate on this code
- [`gates`](tools/gates.py): Every gate on one game, each fault told once
- [`gates_back`](tools/gates_back.py): Every gate, run backwards on every finished game, real and in memory
- [`issue_gates`](tools/issue_gates.py): A gate for every GitHub issue
- [`line_gate`](tools/line_gate.py): The line gate, in the source: no trip in the Brain is timed along the straight line
- [`perf_check`](tools/perf_check.py): The AI's time at scale, offline
- [`prove_test`](tools/prove_test.py): Proves that a test catches its fault: takes the fix out, sees the test fail, puts the fix back, sees it pass
- [`stop_gates`](tools/stop_gates.py): The owner's stop gates: each one alone fails the game and stops it at once
- [`tool_tests`](tools/tool_tests.py): Tests of the analysis tools: a tool's fixed failure stays fixed
- [`world_gate`](tools/world_gate.py): The world gate: a real game's recorded orders played into the in-memory world with no AI, and what came of ...

</details>

<details><summary><b>Keeping the project in order</b> (13)</summary>

- [`gen_bindings`](tools/gen_bindings.py): Generate the Rust bindings of the engine's skirmish AI interface from its C headers
- [`gen_tape`](tools/gen_tape.py): Generate core-rs/src/tape_gen.rs: a recording/replaying wrapper for every engine callback the core calls
- [`make_live_gif`](tools/make_live_gif.py): Animated GIF of the live page for the README
- [`make_sim_gif`](tools/make_sim_gif.py): Animated GIF of the economy simulator against one of our games
- [`map_picture`](tools/map_picture.py): The map's own picture, for the live page
- [`model_mids`](tools/model_mids.py): Write each unit model's middle, radius and height from its header into `ref/game/models.txt`, for the world ...
- [`prune_sims`](tools/prune_sims.py): Keep the practice games in memory within a size, the oldest going first
- [`push_main`](tools/push_main.py): Pushes the commit checked out here to main, once that commit itself is known to compile
- [`rapid_extract`](tools/rapid_extract.py): Extract files from a Rapid package in the BAR data folder
- [`remark`](tools/remark.py): Puts a remark of the owner's into the body of issue 156, at the top of its open list, word for word
- [`tool_names`](tools/tool_names.py): Names every tool of this project in the README, by what it is for, in its own words
- [`wiki_page`](tools/wiki_page.py): The wiki as one page to click through
- [`wiki_refs`](tools/wiki_refs.py): The wiki's code references kept pointing at the code they were written for

</details>
<!-- /tools -->

## Read more

| If you want to know | Read |
|---|---|
| what Anarvā can do today | [FEATURES.md](FEATURES.md) |
| how every decision is made | [the wiki](docs/wiki/index.md), [how it decides](docs/wiki/how-it-decides.md) |
| how it predicts the economy, fights and walks | [models](docs/wiki/models.md) |
| what top players do, in numbers and pictures | [replay findings](docs/wiki/replay-findings.md), [REPLAYS.md](REPLAYS.md) |
| how a change is made and tested | [development](docs/wiki/development.md), [gates](docs/wiki/gates.md) |
| what each tool does | [tools](docs/wiki/tools.md) |
| where the project came from, questions and answers | [background](docs/wiki/background.md) |
| the reasoning behind the play | [STRATEGY.md](STRATEGY.md), [TACTICS.md](TACTICS.md), [GUIDES.md](GUIDES.md) |
| the working rules | [CLAUDE.md](CLAUDE.md), [PROCESS.md](PROCESS.md), [CHECKLIST.md](CHECKLIST.md) |
| what is still missing or fixed by hand | [SCRIPT_SIGHT.md](SCRIPT_SIGHT.md), [AUDIT.md](AUDIT.md) |
| what happened, day by day | [PROGRESS.md](PROGRESS.md) |

Found a problem or have an idea? Open an [issue](https://github.com/hclivess/anarva-bar-ai/issues).

## License

[GPL-2.0](LICENSE), the same as BAR.
