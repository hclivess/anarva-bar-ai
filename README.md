# Anarvā

**An AI player for [Beyond All Reason](https://www.beyondallreason.info/) (BAR), the free real-time strategy game.**
You add it to a match like any other bot. It builds a base, grows an economy, scouts, fights and tries to win.

The name comes from the Sanskrit *anarvan*: unrestrained, boundless, irresistible. In the Bhāgavata Purāṇa, Anarvā is
one of the generals of Vṛtrāsura. The name is also the design: no build order from a table, no fixed timers, no dice.
Every choice is worked out from the game in front of it.

![The live page during a game: who is ahead, the battlefield and what decided the game](docs/live_page.gif)

*The live page, which shows what Anarvā sees and why it acts. This is a win on the map Angel Crossing, 25 December 2026.*

**On this page:** [How good is it?](#how-good-is-it) · [Install](#install) · [How it decides](#how-it-decides) ·
[The Academy](#the-academy) · [Watch a game live](#watch-a-game-live) · [How it is developed](#how-it-is-developed) · [Read more](#read-more)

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

A strategy is one aim for the whole team, with a role for each player and a time by which it is due. Today one of four Anarvās is the
one that grows the economy, and the others guard. Roles change with the game: when the team can no longer hold what the enemy has, the growing player makes
units too, and goes back to growing once it is safe. The live page shows who does what, and why.

Next come the game's own roles: front, tech, air and sea. The Hunter, who wears down enemy armies and Commanders, is planned.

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
