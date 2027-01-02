# Tools

The checks have their own page, [gates.md](gates.md), and so has [the live page](live-page.md).

Every tool in `tools/` and `core-rs/examples/`, one section each, grouped by what it's for. Python tools run from the
repo root (`python -I tools/<tool>.py ...`), the Rust examples from `core-rs/`.

## Playing games

### `run_match.py`: one headless game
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
Free-for-all: `--ffa --n1 3 --side1 Cortex,Legion,Armada` (`run_match`, `batch`, `swing`; owner, 2026-12-27: "you will play 1v1 4v4 and FFA").
Every player is an ally team of its own at one of the start places in the map's own `mapinfo.lua`, given in the script
(`startpostype=3`), so all of them know where the others start. More players than places is refused. The game is ours until our
Commander falls or one side is left; if we fall first the harness ends it there and says our place (`[HARNESS] place 3 of 4`).
Not covered yet: the page and the closing tools show all the others together as "them", and there is no FFA replay to compare with.
A hang is caught here: a tape that stops growing for 120 s (`HANG_S`) while the game runs is a game stuck in the AI's
update. The engine waits on the AI, so the harness can't read STOP; run_match kills the game and writes `HUNG` beside it
with the last update on the tape and what the game was stuck in (`hung_in`): the AI's update, or LuaUI out of memory, which
takes the harness with it (v1a99: from 27:16, the game over at 29:43 with nobody to tell it). swing.py prints it with the result and check_game.py prints it as the first FAIL.

### `speed1.py`: a game at normal speed, judged on a frozen brain
Plays a 28-minute 4v4 (Angel Crossing, Armada against BARb hard_aggressive Cortex, at the bonus in `tools/bonus.txt`) at 1x with the installed DLL and tells
how late, how busy and how slow our brains were; `--judge <infolog>` reads a game already played, a person's too. The last step
of `gate.py`. Refuses while BAR or another game runs. `freeze.py <infolog>` shows the same by player and 5 minutes,
`mex_still.py <infolog> [team ...]` the extractors and constructors built and lost beside the jobs given.

### `batch.py`: a batch of games with a scoreboard
Runs games through `run_match.py` (Anarvā alternates teams), prints a scoreboard and writes `results.json`. Under the
working rules it runs one game at a time: `--games 1 --par 1`.

### `clear_close.py`: old generators reclaimed for a larger one, and whether it was built

`python -I -X utf8 tools/clear_close.py runs/<run> [n]`: each `[ANV-CLEAR]` closed with the order of the larger generator on that ground by the same builder; how many a kind, and
the first `n` that never were. `reclaimed for nothing` counts those whose ground was clear (exit code 1); the others were called away or died first. Practice games' other players (`infolog_t1..3.txt`) are read too.
- **The round, step by step, each a tool** (owner, 2026-12-31: "rework all remaining manual tasks to tools"):
  - `remark.py "<words>"`: the owner's remark into issue 156, word for word, once.
  - `prove_test.py <file> <test> --old .. --new ..`: takes the fix out, sees its test fail, puts it back.
  - `practice.py <version> --build`, then `--base <v> --teams-base <v>`: 24 practice 1v1s and five 4v4s on the seeds every version plays, one at a time, scored by `score.py`. Goes on where it was stopped; not beside a real game.
  - `replay_orders.py runs/<run> <version> <version>`: what versions order in the same recorded game, by kind (choices, not worth).
  - `push_main.py --aside core-rs -F <message>`: commits and pushes the rest while an unfinished change waits, and puts that back.
  - `next_game.py`: chooses the next real game from `real-games.md` (format, map, factions by turns), says what stands in the way, installs, plays, enters the result's row, and sets our base and habits beside the winners'. `--dry` only tells.
  - `habits.py runs/<run>`: wind generators in a row by one builder, advanced constructors and what each upgrades, beside the winners of recorded team games. In `overview.py`.
- `hunt_close.py <run> [from s] [to s]`: each hunt sent, closed: the foes it was told of beside those whose guns truly reached its raider when it was sent and on arrival, by the way there, and what the hunters lost.
- `bases.py runs/<run>`: what a player of ours has standing at 10, 15 and 20 minutes beside the winners of recorded team games, by group, the largest gap in metal first (4v4 only; medians, mixed maps). Run after every game by `overview.py`; the largest gap is the next work (owner, 2026-12-31).
- `scale_close.py <run>`: how each player of ours scales its energy, against 201 recorded players: first Advanced Solar and Fusion Reactor, small generators before it, generators reclaimed while
  others went up, minutes with a Fusion Reactor's metal lying. Exit code 1 with any fault.

### `versions.py`: versions side by side on the same starts

`python -P -X utf8 tools/versions.py ha qk ql --late [--seeds 1,3,4,5] [--at 8,12,18,24]`: for each start and minute our side's army against
theirs, the growing player's metal a second (Liduric's beside it), the poorest player's, the metal lying in our stores and the growing
player's roles one after another with their times (`spans`). It reads games still running too and marks them `runs`; no verdict, that is `score.py`'s once all have ended.

Real games too, by their names: `tools/versions.py v1a269 v1a270`, every four minutes, with what each side has lost.

### `tool_names.py`: the README's list of tools

`python -I -X utf8 tools/tool_names.py` writes the list of every tool into the README, by group, each with the first sentence of its own description. A new tool needs a group in
`GROUPS` and a description; a test (`EveryToolIsNamed`) fails until the list is written anew.

### `academy.py`: what is special about every unit

`python -P -X utf8 tools/academy.py` lists each trait (healing in a fight, reach growing with experience, stuns, burning ground, chain lightning, drones, cloak, unseen by
radar, ...), who has it, which files of the Brain decide with it and whether memory games play it; with names or codes (`academy.py Fatboy corak`) it prints a unit's page: its shots and
how often they come, what it killed and what killed it in our real games (ours and BARb's apart, by the foe's cost; `runs/academy_duels.json`, a kill goes to the last shot), whom it hits
for free (reaching farther and faster) and who hits it so. `academy.py refresh` reads the real games not read yet and writes the README's tables; `next_game.py` runs it after every game. It reads the game's own unit files under `runs/game_units`, taken from the installed game by `rapid_extract.py` (the command stands at
the top of the tool). "Decides with it" is a search of our source for the trait's names: a hit says it is read somewhere, not that it is used well.

`academy.py shots [codes]` tells every weapon's shot (owner, 2027-01-02: "projectile speeds and types need to be tracked in the academy"): its type (beam, laser bolt, shell, rocket,
climbing or homing rocket, bomb; one or a salvo), start and top speed, seconds in the air at full reach, scatter, damage a second by the file, and the share that landed in our real
games (`[ANV-LAND]` of our own guns, each game read once into `runs/academy_landed.json`). `academy.py readme` writes them into the README's tables. Blind:
the share is over what we happened to shoot at, and a salvo fired at a target that dies to its first rocket counts as missed.

### `army_scale.py`: how the army is scaled

`python -P -X utf8 tools/army_scale.py v1a272 [more]` (in `overview.py`; several games: their mean) tells every five minutes, ours beside BARb's: Construction Turrets, the advanced labs and
the build power at one, the build power that went into fighters, their metal, its share in units over 1,500 metal, and what fighters killed for each metal lost. `army_scale.py units Mammoth
Sheldon --power 600` tells what a unit takes, by the owner's equation: resource a second = cost x build power / build time. Owner, 2027-01-02: "same problem as with scaling energy is
scaling the army". Blind: a turret counts for every lab it reaches, also while it builds something else.

### `duel.py`: equal metal fights it out

`python -P -X utf8 tools/duel.py Sheldon Mammoth Sheldon+Mammoth [--metal 8800] [--rounds 4] --out runs/<new>` has every army named meet every other in the real engine with no AI on either
side, in two styles: "march" (both walk at each other and shoot) and "kite" (a unit that reaches farther and is faster than every foe left keeps its distance). It tells what share of its
metal each has left. Owner, 2027-01-02: "yes but you still get more sheldons per one mammoth". About a minute or two a run. A run that is not whole says so. Blind: flat open ground, all seen,
free energy, no repairs, no terrain, no retreat; what a unit costs in build time is `army_scale.py units`.

### `same_sum.py`: one calculation, one place

`python -I -X utf8 tools/same_sum.py [--src <dir>] [--least 30] [--top 25] [--count]` finds calculations of the AI that are written in more than one function, whatever their variables are called, the most repeated words first. How many there may
be stands in `tools/same_sum.txt` (copies, words) and only goes down: `tool_tests.py CopiesOnlyGetFewer` fails on more. It can't see one question answered by two different formulas.

### `same_play.py`: do two versions decide the same?

`python -I -X utf8 tools/same_play.py <old> <new> [--run v1a275] [--teams 0,3] [--to 16:00]` replays a recorded game with two builds (`runs/sim/bin/decide_<name>.exe`) and compares every line of their logs but clocks, counts of calls and line
numbers: the proof after functions are made one (*One function, one version*) that nothing plays differently.

### `standing.py`: when does the stronger army stand about?

`python -P -X utf8 tools/standing.py <run>... [--all]` goes through the minutes in which we had the larger army: both sides' fighters in metal, how much stood without an order, unmoved and with no foe in sight or reach, where
most of it stood, and why our log says no attack was sent ("barred by the attack out" is `held=inf`). Theirs is told beside ours. Works on a running game. v1a273 29:00: 31 % of ours, 3 % of theirs.

### `brief.py`: the spectator's brief

`python -I -X utf8 tools/brief.py <run> --map "<map>" --we <faction> --they <faction> --ask "<what this version claims, as a question, with its log line>"` prints the whole prompt for the spectator of a real game: what every game is
watched for, the rules of evidence, and first of all the questions the new version is judged by. `--ask` is required.

### `land.py`: finished work onto main

`python -I -X utf8 tools/land.py <name> -F <message file> [--docs <script>] [--dry]` takes core-rs from the worktree to main in one command: nothing uncommitted, main's core-rs as the last landing left it, all unit tests, the patch kept
and applied, both the same, the comment gate, the docs' script, commit, push, and the mark for the next landing. The first step that fails stops it. It doesn't install: `next_game.py` does.

### `press.py`: is pressure kept up?

`python -P -X utf8 tools/press.py <real run>...` takes every fight of 2,000 metal and more, gives its ground to the side with more fighters there a minute after, and tells for both sides what came of it in three
minutes: held or not, a reclaimer there and how soon, the fighters gone on towards the other side or not. Owner, 2027-01-02: "you aolso need to learn to turn pressure into continous pressure advantage with the
reclaims". Blind: what was taken from each wreck is not recorded. Some minutes a game.

### `why_worse.py`: why does a version play worse?

`python -P -X utf8 tools/why_worse.py <until min> <runs of A> <runs of B>` sets two versions' games from the same starts side by side: fighters made, lost and killed each 4 minutes and the stretch where B
begins to trade worse; what it lost at home and out; its largest losses by place and minute, to what; what its attacks were told to lose and lost. It shows where to look; the cause is read in the logs at the
minute it names. Owner, 2027-01-02: "you need to always ask yourself why it plays worse not jsut reverse it".

### `duel_told.py`, `mix_ab.py`, `base_fight.py`, `keeps_distance.py`: who wins, who was built, who came, who keeps off

- `python -I -X utf8 tools/duel_told.py <told.txt> <duel.py's output>...`: the labs' own fight sum (`decide --duel a,b,c`) beside the duels in the engine, and where it tells the wrong side.
- `python -P -X utf8 tools/mix_ab.py <until min> <runs of one version> <runs of the other>`: fighters built, lost and killed by kind, and what killed ours.
- `python -P -X utf8 tools/base_fight.py <run> <x> <z> <from min> <to min>`: one fight each 20 s: who of ours was there, who was near, who stayed elsewhere.
- `python -P -X utf8 tools/keeps_distance.py <unit code> <real run>...`: whether a unit that outreaches and outruns a foe keeps out of its reach.

A kill goes to the last shot. In games in memory played before version `rh` every death reads as a whole unit, also one just begun in its lab.

### `price_close.py`: does the labs' price of a fighter come true?

`python -P -X utf8 tools/price_close.py v1a272 [more]` (in `overview.py`) sets what `[ANV-FAC]` told each kind is worth in a fight for its cost against what the kind truly killed for each
metal lost over all our real games (the Academy's records, both hands together so that who was winning cancels), names the kinds over- and underrated by more than twice, and ends with the
rank agreement: 1 the same order, 0 none. Read whole games, both tiers: on three short tapes it read -0.40 where two whole games read +0.30.

### `attacks.py`: each attack's story

`python -P -X utf8 tools/attacks.py v1a270` (in `overview.py`): when each attack was sent, how many units, at what, our fighting strength against theirs there as
forecast, when and why it ended and how many lived; one broken off while most of it lived and it was the stronger is marked `GIVEN UP AHEAD`. Below, what the
parties took of what they were sent for, by size. Under each attack of five units or more, from the recorder (`live_track.txt`), what truly became of those sent: how
many lived (the log's count has joiners in it), how near they came to the goal, the metal lost standing still, walking and shooting, and what killed those that
stood; `--path` adds where they were every 20 s. Blind: a walking unit may be shooting too. In what fights fighters fall is `outweighed.py`'s.

### `vs_grower.py`: our players beside a winner who grew

`python -I -X utf8 tools/vs_grower.py runs/sim/es_ha_1 [...]`: metal and energy a second of each of ours at 2:00 to 40:00 beside the player who grew behind two allies in the
Fallendell 3v3 of 2027-01-01 (7 extractor spots; another map, so it shows the shape, not a target). `*` marks who has the role.

### `score.py`: one score a version, and better, worse or can't tell

`python -I tools/score.py main=sim/nl_b_ new=sim/nl_x_` (name = the games' prefix under `runs/`; several setups by commas, each compared with its own). 0-100: every minute our mean share of army,
buildings and metal income, 0 after a loss and 100 after a win. A verdict only where the 95 % interval leaves out 0, else the number of games it would take. The three shares were chosen by 224 real
games (`runs/kept/score_2026-12-30/calib.py`, `check.py`). It compares versions over the same minutes and says nothing about why.

### `swing.py`: one game against BARb, stopped when outplayed
The standard way to play a game. Reads the harness's true stats for both teams while the game plays, and stops it
through the harness (`LuaUI/STOP`) when we are behind on both metal income and army in two samples running. Prints
the moment, every stat and our decisions from the half minute before. Afterwards it runs `check_game.py`,
`symbolize.py` on a crash, and the deep capture with the blind view.
`python -I tools/swing.py runs/rs167 --map "Hooked 1.1.1" --side0 Armada --side1 Cortex --minutes 20`

**One leader for the side (a test).** With `ANV_ONE_LEADER=1` in the environment our other teams give the first one all
their units and resources and decide nothing (`team::hands_over`); `code.json` keeps `one_leader`, so the two modes are
never mixed up in a comparison.

### `batch_vs_winners.sh`: five games per change
Runs `swing.py` games one after another (waiting for the last engine to close, and refusing while the owner's BAR
client runs), then compares the batch with the 1v1 winners (`vs_winners.py`).
`tools/batch_vs_winners.sh rs171 rs172 rs173 rs174 rs175`

### `game_files.py`: files from the game archive

What does the game archive hold under a path? BARb reads its configs from it (`LuaRules/Configs/BARb/...`), and BARb
in memory needs them on disk. `python -I tools/game_files.py "<game version>" <prefix> [out]` reads BAR's rapid store
(`rapid/*/*/versions.gz` -> `packages/<md5>.sdp` -> `pool/xx/yyy.gz`) and writes every file under the prefix to
`out` (default `runs/game_files`).

### `install.ps1`: install the AI into BAR
Copies the built library and the AI's info into the one install, `AI/Skirmish/Anarva/stable`. Only while BAR is closed:
the engine holds the DLL. `powershell -File tools/install.ps1`; `-Latest` installs the newest code though the gate has not
stamped it (owner, 2026-12-23: "always install the latest version"), the DLL's age and the running game still checked

### `e2e.py`: end to end on the headless engine
After an install: the installed AI plays a short game (Armada against Cortex, start chosen in game, 6 game minutes)
and the game is checked from its record: the AI loaded, chose its start, built, ran its economy model and army,
reached the cap, left no panic or error line, left its demo and tape, and its tape replays to the same log
(`decide --check`: decisions and counts line for line; wall times are masked and `[ANV-TIME]`, `[ANV-SLOW]` and the start
searches' `ms` lines left out, the clock being `perf_check`'s; a replayed order is counted as an order, as live). Exit
status 0 only if all pass. `python -I tools/e2e.py runs/e2e001`; `--only-check` on a game
already played. The replay is built from `--core` (default: this checkout's `core-rs`): give the one the installed AI was
built from. Code with uncommitted edits is refused, not judged.

## Assessing our games

### `check_game.py`: the per-game checklist
Answers [CHECKLIST.md](../../CHECKLIST.md) minute by minute from a game's log: waste and stalls, army value against the
enemy's real army and against the winners, whether the army moves, fights and kills, idle builders and labs. Gaps are
ranked by the win chance they cost (`winprob.py`). `python tools/check_game.py runs/rs167/g00`

### `vs_winners.py`: our games against the 1v1 winners
Minute by minute (income, army, extractors, builders, bank) and the opener (what stood before the lab, lab time, first
fighter), our median against the winners' median, ranked by the winners' own spread. The first line is the next gap
to work on. `--map "<map>"` compares with the players who won 1v1 on that map (its name as in `replays.map`), the
rule; without it, all 1v1 winners. Reads real runs and in-memory ones (`runs/sim/<name>`) alike.
`python -I tools/vs_winners.py --map "Supreme Isthmus v2.1" --minutes 8 runs/sim/wind01`

### `composition.py`: what each side put its metal into, against the same-map winners

Window by window (0-3, 3-6, 6-10, 10-14, 14-18, 18-24 minutes...), the metal built into the army by tier (mobile
armed units), defences (static armed), constructors and economy and labs, and the army's leading units, ours next to
each 1v1 winner on the same map (`runs/replays.db`; the median, and each winner's own number). A winner whose game had
ended is left out of the window (`n=`). Our side comes from the live page's `built` view, so the page, the API and the
tool read one list; an in-memory game (`runs/sim/<name>`) from the world's `done` lines in `truth.txt` (team 0); the
unit facts from the winners' `built` rows. Run by `overview.py` after each game (`/api/text/composition`).
`python -I tools/composition.py runs/<run> [--map ...]`.

`python -I tools/composition.py runs/v1a23 [--map "Comet Catcher Remake 1.8"]`

### `ledger.py`: every game of the series, so a regression shows where it came in
One row per game (`runs/vsNN` in order, then any run given, real or in memory): metal income, extractors and army at
the chosen minutes, the opener (extractors and energy before the lab, the lab's and the first constructor's second)
and the result. Each cell is marked against the same-map winners (`+` at their median, `~` in their spread, `-` below)
and `v` where it is worse than an earlier game of ours reached. The ratchet in [PROCESS.md](../../PROCESS.md) §5b: every
change is played in memory before and after on the gate tape and set side by side here.
`python -I tools/ledger.py --minutes 1,2,4,8,12 runs/sim/before runs/sim/after`

### `prune_sims.py`: the practice games fit on the disk

`python -I tools/prune_sims.py [--gb 5]` deletes the oldest practice games in memory (`runs/sim/<name>/g00`) until the rest
fit. The batch scripts run it before each batch: pruned by hand they filled the owner's disk twice. It never follows a
link and never touches a real game (`OldPracticeGamesArePruned` in `tool_tests.py`).

### `game_view.py`: the truth against what we believed
Joins one of our games' deep capture (what happened) with Anarvā's log (what it knew and decided). `blind` lists each
of our losses with whether its killer was seen, heard or targeted; `timeline` shows truth and decisions frame by frame;
`capture` puts the run's demo into the deep database first. `python tools/game_view.py blind rs167`

### `belief.py`: how wrong our picture of the enemy was
Minute by minute, their mobile army metal as it was (deep capture) against what we held (`[ANV-FOES]` remembered plus
`[ANV-ARMY] unknown_m`), the part of it in our sight or radar that second and ever seen, how far each remembered
enemy's place was from its true one, and their income as it was against `inc=`. The summary's mean errors are the
number every change to scouting or to the enemy model is judged by (v1a52: army 32%, income 38%, only 30% of their
army in sight or radar). `python -I tools/belief.py v1a52`

### `analyst.py`: which of our states predict losing ground
A gradient-boosted model over every logged game-minute: which of our measured states predict our share of the game
falling in the next minute, ranked by permutation importance. A diagnostic for where to work; the AI never reads it.

### `raid_check.py`: the raid forecast against the truth
Every 30 s the AI logs the enemy ground fighters it expects can stand at the middle of the map now and 30, 60 and 120 s
later (`[ANV-RAID]`, from the same `raid_by` every extractor's hold and retake read). This sets each forecast against
the deep capture: the fighters that really stood on our half then, all they had, and their commander apart. Reads a
game's infolog, or with `--log` the decision replay of an older game with today's code.
`python -I tools/raid_check.py rs167`

### `raid_stop.py`: raids met before they harm, against the same-map winners
Every armed ground unit of theirs that comes onto a side's half is one entry: met before it harmed anything of that side
(`before`), met only after (`after`), harmed and never met (`free`), or neither. Per side: the counts, the median seconds
from entry to met, and the metal it killed before it was met; `--rows` lists every entry. With `--map` the same-map 1v1
winners are read beside ours. v1a65-v1a70 met 6-13% of entries before harm; the 3 Comet Catcher winners 35-48%, with
Rovers, Blitzes and Light Laser Towers 1,000-3,000 out over their extractors (owner, 2026-12-19: "you should prevent raids
not come after your mexes are destroyed").
`python -I tools/raid_stop.py ours-v1a69 ours-v1a70 --map "Comet Catcher" --to 12:00`

### `walled.py`: did our buildings wall our own units in?
Stamps our standing buildings and frames each minute on the engine's 8-elmo grid and finds the pockets: ground a walker
as wide as our widest born by then (`w=` on each line; the commander's 6 squares, a Fatboy's 7) can stand on that is cut
off from open ground. A look that finds a new
pocket names the buildings put up since. Reads an in-memory game's `truth.txt`, or a real game's deep capture. Terrain
is not stamped: a pocket is one our buildings made alone. vs96: pockets about the base from 8:00, the commander stood
there from 11:08 to 15:12. The AI's own test (`walls_read` in `site.rs`, *labs*
in the wiki) also takes cliffs, water, the map's edge and allies' buildings as walls; a building that went up
walling ground in anyway is logged `[ANV-WALL]` with its builder and job.
`python -I tools/walled.py runs/vs96/g00 [--team 0] [--step 60]`

### `trade.py`: the trade by metal, per kind and per killer
What each kind of ours lost (finished units, at cost) and to which kind of theirs, and what each kind of ours killed:
the ranking of faults by metal lost that CLAUDE.md asks after every game. A unit killed unfinished is a frame and is
counted apart, by number: neither record holds what was put into it (sim jq3: 9 Bulldog frames killed in an overrun
plant read as 9,000 metal lost when counted at cost; counted right, 0.37 killed per metal lost and 69 frames lost). Not
lost either: a unit our own builders reclaimed (its metal comes back; the deep capture writes it as killed by our team
with no weapon) and what had no killer from the frame our last commander died (the game's end). Counted in, v1a60 read
140,505 metal lost; counted right, 62,524 (0.41 killed per metal lost). Reads
an in-memory game's `truth.txt`, or a real game's deep capture. In `overview.py`.
`python -I tools/trade.py runs/sim/jq3/g00 [--rows 10] [--from m:ss] [--to m:ss]` (the window counts the deaths in it: od63 seed 10 traded 0.49 like od62 from 12:00 to 24:00 and 0.14 against 1.95 after)

### `micro.py`: micro faults, ours beside the opponent's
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

### `eco.py`: economy faults, ours beside the opponent's
What each side of one recorded game earned, how it spent it and what it built to earn more, per minute, from the deep
capture (owner, 2026-12-20: "eco and micro are two completely different concepts"): metal and energy in, metal used and
wasted (the engine's counters), metal held, seconds stalled on metal and on energy, extractors, builders with their build
power, labs; then the first minute our metal income fell a fifth under theirs. On the four human 1v1 losses of
2026-12-19 our extractors stood behind at 5:00 in every one (10/18, 9/10, 3/10, 6/11) while our metal stood empty 30-50 s
of every minute; Liduric wasted 2,236 metal in minutes 6-9 and still earned 67.7 m/s at 10:00 against our 28.1. In
`overview.py`.
`python -I tools/eco.py liduric1 [--us TEAM] [--to m:ss]` (a capture id, or a run of ours read as `ours-<run>`)

### `tactics.py`: a player's fights, unit by unit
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

### `strategy.py`: a player's decisions above the fights, with what they had seen

`python -I tools/strategy.py <replay prefix> [--team T]` lists each side's decisions (a new lab kind, a higher fighter
tier, an extractor in the enemy's half) with its income and the enemy's, its army's metal (hp-weighted), the enemy army
in its sight then and the most of it seen in the 60 s before (the `los` mask, ally a at bit 2a), and the enemy's true
army. A per-minute table gives the share of the army's metal standing in the enemy's half (`forward`). `--best N` pools
the N best 1v1 winners' deep replays into quartiles, winner against loser. A replay study, not a per-game tool (not in
`overview.py`). Read the quartiles as the comparison a player made, never as a threshold: the 12 best winners took an
extractor in the far half with their army at 1.03 / 1.79 / 3.13 (quartiles) of what they had seen of the enemy's in
the minute before, the losers from 0.77 (`runs/strategy_best12.txt`, 2026-12-21).

### `symbolize.py`: crash frames to source lines
Turns the engine's stack frames in `SkirmishAI.dll` into Rust file and line through the PDB beside the build.
`python tools/symbolize.py runs/rs167/g00/infolog.txt`

## Offline: the AI's own code on recorded games

None of these runs BAR: they replay what one harness game recorded. How, and what still needs a game:
[docs/wiki/offline.md](offline.md).

### `sim_check` (`core-rs/examples/sim_check.rs`): the economy model against the truth
Plays every `[ANV-SIM]` state a game logged forward through the AI's economy model and sets it against the stores the
harness measured. See [The economy simulator](models.md#the-economy-simulator). On an in-memory game it also sets the metal
the forecast throws away against the world's (`wM_sim`/`wM_tru`, from the world's `LuaUI/Config/live_series.txt`
`wasted=`), with a total at the end; `--now` drops the planned jobs (`:>j`) to show what the jobs under way alone
forecast. A planned flow's metal handed back (a reclaim, the twelfth field) is played at its end; a wreck reclaim's
metal a second (the thirteenth field, `Flow::makes_m`) is income while it runs, as Recoil counts a reclaim in
`resIncome`.
`cargo run --release --example sim_check -- ../runs/rs124/g00 30 [--now]`

In a team game `--team N` picks whose states and stores are read (team 0 when none is named). `--energy` sets the energy
made, used and converted against the engine's running totals. `--nolow` plays every builder as on high priority, as
before 2026-12-26. Always set the result beside the guess that the stores stay as they are: a forecast that does no
better than that is worth nothing, however small its miss looks.

### `recorded_foe.py`: a lost game's player, played again in memory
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

### `puppet.py`: a lost game's players, played again in the real engine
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

### `attack.py`: an attack that decided a top player's game, fought by Anarvā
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

### `night_suite.py`: a night's custom games, every human's orders against our AI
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

### `estall.py`: the run-up to an energy stall
Lays out, from one game's infolog, every forecast state (`[ANV-SIM]`) in the seconds before an energy stall: the store,
the make, the draws running now and those due within 30 s, and every order and energy decision given between them
(`[ANV-GO]`, `[ANV-ASSIST]`, the labs' `[ANV-FAC] next`, `[ANV-EWAIT]` lab holds). It shows which draw the forecast
already held and which decision let it in. Without `--at`, it reads the first stall the stop gates name.
`python -I tools/estall.py runs/sim/<name>/g00 [--at m:ss] [--before 40]`

### `decide` (`core-rs/examples/decide.rs`): the decisions played again
Replays a game's decision tape through the brain: every pick, order, lab and retreat decided again by the current
code. See [The decision replay](models.md#the-decision-replay).
`cargo run --release --example decide -- ../runs/rs167/g00 --to 3:00 --grep ANV-ORDER`

`--shared "KEY=a,b;KEY@frame=a,b"` (or `--shared @file`) gives it what our other teams told instead of the tape's, from that
frame on: a replay runs one team, so allies changed by new code are otherwise still read as they were.


`--def <names>` prints the unit facts (speed, turn rate, pairwise dps) and, per pair, `reach/x`: the share of its life each fires on the other (`in_reach`) and the duel's exchange (`duel_exchange`), the two the lab's record is set against; `--labs armlab,armvp,armhp [--metal M] [--secs S]` prints
what each lab is worth as the plan and the lab job read it (`lab_output_value`), and for every fighter it makes: units per
minute (build power / build time), the count the metal and the time allow, its walk to the fights (`map_reach`), turn rate,
the share of the span it stands at the fights (`((S - walk - turn) / S)^2`), its square-law force and its worth (v1a42
f=3541, 2800 metal over 385 s: Vehicle Plant 5193, Bot Lab 4730, Hovercraft Platform 3111).
`cargo run --release --example decide -- ../runs/v1a42/g00 --to 3541 --labs armlab,armvp,armhp --metal 2800 --secs 385`

### `play` (`core-rs/examples/play.rs`, `core-rs/src/play.rs`): games played in memory, no engine
The real brain against itself (`--teams 2`), alone (`--teams 1`) or in the tape's alliances (`--teams 3` on a 2v1 tape) behind the world model, from a tape; what the world plays by and what it leaves out: [The world model](models.md#the-world-model-games-in-memory). Each minute line counts the orders `given/same/cut/build-cut` per team; `ANV_ORDERS=1` lists each order given over another ([offline.md](offline.md)); the game ends as a real one does (`deathmode=com`: a team with no commander alive is out; the harness's `RESULT winners=` line is written and `play.txt` says `game over at m:ss`); `ANV_DRAW=<frame>` prints, 30 s after that frame, every builder's draw over those 30 s (`DRAW f= #id builder on frame e/s= steps=ok/tried`, energy; metal with `ANV_DRAW_M=1`), to set the forecast's flows against what the world's builders spent (self113 27:00: 249.6 metal/s against the forecast's 268.5).
It leaves the record the live page reads from a real game: `[HARNESS] start` and once-a-minute `[HARNESS] stats` lines (with `killed_m`/`lost_m`, the metal each team killed and lost) in the infolog, every unit every 5 game seconds in `LuaUI/Config/live_units_hist.txt` (the last block in `live_units.txt`) for the map and the replay, and the tape's start script with every playing team named ours; the page takes the map from that script's `mapname=` (before 2026-12-09 a memory run's page had no map, units or charts).
A checkout that plays in memory needs both `ref/game` (units, gamedata, luarules, `models.txt`) and `ref/bar_game/scripts/Units` (the
units' scripts: how a gun aims, opens and fires). Neither is in git: copy both into a new worktree. Without the scripts the game used
to play on with a wrong world (eight Pinewood games of 2026-12-24, `pine_q3e61_*` and `pine_split1_*`, are void for it); it now
refuses to start (`build::scripts_in`). `--start0 <x>,<z>` puts our commander at that spot instead of the one it chose: a harness
option, to ask what a player's start is worth to us; the choice itself is unchanged.

An order reaches the world `--order-delay N` frames after the floor of the next frame; by default the slowest order the brain measured in the game the tape came from (`[ANV-DELAY]` in the infolog beside the tape; vs115: 28 frames, the harness's ~60x speed), written in `play.txt`'s header.
`cargo run --release --target-dir target/tools3 --example play -- ../runs/e2e003/g00/tape_0.txt ../runs/sim/self01 --teams 2 --minutes 10 [--seed 1] [--trace 150] [--order-delay N]`

### `play_check.py`: the world against the engine
Pairs each unit and building a game finished with the same one (same kind, same order) in another game, by time:
an in-memory game against the recorded game its tape came from (the default), or any two games. The opening is
where the world is checked; once the games choose differently they part because of the choices. solo01 against
e2e003: lab 20 s / 22 s, first extractor 70 / 68, first Constructor Bot 72 / 73, first Tick 81 / 82.
`python -I tools/play_check.py runs/sim/solo01/g00 [runs/e2e003/g00]`

### `perf_check.py`: the AI's time and questions at scale
Replays a recorded game through the current code (`decide`) and fails on any frame over 40 ms (the engine's 33.3 and 20%; the
owner, 2026-12-14: "you are allowed to losen all gates by 20%", which every limit here has had), any
fixed fact asked twice, questions (and questions asked again) a unit in use more than 20% above the first half's busiest minutes
(see
[engine-questions.md](engine-questions.md)), or any part of the AI (`[ANV-TIME] jobs`, by name) called 390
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

### `push_main.py`: only a commit that compiles goes to main

`python -I tools/push_main.py` pushes the commit checked out where it is run. It refuses a tree with a tracked file that
is not committed (what was tested is then not what goes out) and a commit whose core or examples don't compile. On
2026-12-24 main stood for minutes on commits that didn't, as one line had been tested but never committed.

### `question_counts.py`: what replays measured, kept for the live page

`python -I tools/question_counts.py <version> <commit> v1a80=<trace> v1a94=<trace>` reads the output of `decide --trace` on two
real games and writes `docs/question_counts.json`: distance checks and named questions of every game minute, the totals, and for
the last version the lines, decisions and kinds that asked (40 of each, the rest summed). The page's *Distance checks measured by
replaying two games* is drawn from it, on every game, because no game played so far logs its distance checks. It can't see
distances worked out by hand in the code past `Vec3::d2`. Told again after every cut.

### `calls_gate.py`: nothing 390 times a game minute, on a late game
Replays v1a80's tape to 31:11 and v1a94's to 41:55 through the current code. Fails when all questions together
pass `perf_check.ALL_MAX` in a minute (every count `Brain::tally` makes, by any name, read from the core's source:
`is_question`, which the live page uses too), and on every part or inner question at `perf_check.PART_MAX`
in any minute, worst first, with its peak minute, how many minutes were at the limit and the total. `--log <file>` reads
a log already replayed. `gate.py` runs it before the memory game: the older checks came after a won game, and were
never reached by a version that lost it.
`python -I tools/calls_gate.py [--log runs/sim/late_x.txt]`

### `same.py`: a change of structure decides as before
Replays the gate tapes (rs275 team 0, the 1v1; rs278 team 8, an 8v8 of Anarvas) through the current code and keeps what
the AI decided: every order with its content and the scope that gave it (`decide --orders`, from `tape::note_order`, `@army.post`; baselines recorded before 2026-12-05 lack the scope and are recorded again) and the log without the lines
that hold time. `record` keeps that as a baseline in `runs/same/<set>/`; `check` replays again and fails at the first
order or line that differs, with its frame. A replay is deterministic (two replays of rs275 on one code differ only in
`[ANV-TIME]` and the start's load timings), so a difference was made by the change. Every step of a restructure passes
it before the next (base: 30,622 orders and 46,686 lines on rs275 to 25:00; 3,183 and 10,512 on rs278); a change of
behaviour records a new baseline in the same commit. See [architecture.md](architecture.md).
`python -I tools/same.py check --to 25:00 --set base`

### `parity.py` (`core-rs/examples/parity.rs`): our models against the engine's own C++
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

### `ground_check` (`core-rs/examples/ground_check.rs`): a ground model against the engine's walks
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

`--walls FILE --walkers armbull,armcv [--more N]` lays a base's buildings one by one (`def x z [facing]` a line, in the
order they came) and names each that the walled-in rule (`walls_read`) would have refused; `--more` is the room in squares
asked beyond a unit's own width (the game asks 1). `--pocket FILE [--wide N] [--out x,z]` floods the ground one unit gets
to among buildings that stood at one moment (first line `unit x z`, then `def x z`) and names the single buildings
whose removal lets it out. Both read every building as facing south unless told, so a plant's open yard may lie wrong.

### `sim_bias.py`: the live forecast against what came
Each `[ANV-SIM]` line's 30 s forecast (`in30 m= e=`) against the stores logged 30 game seconds later, by minute: the
mean signed error (bias) and the mean error. A forecast biased high on energy prices it too low and reads a Solar as
worthless with the store at 0 (sim self68: +103..+1278 at 4:00-8:00; self69, with the builders' planned jobs in the
forecast: +301 at 4:00, +5/-4 at 5:00-6:00, +66 at 7:00 and +331 at 8:00). `python -I tools/sim_bias.py runs/sim/self69/g00 [infolog_t1.txt]`

### `diverge.py`: memory against the real game
Sets a real game (or a batch of one code) against at least 4 memory games of the same code on the same map, minute by
minute: metal and energy income and store, army and building metal, units, extractors, constructors, labs, metal killed
and lost (`[HARNESS] stats`/`tech`, the same lines in both), seconds stalled, the army's share of time in each mode, and
every `[ANV-*]` tag's count. A quantity diverges where the real median lies outside every memory game; the farthest are
printed first. `python -I tools/diverge.py --of runs/v1a64` (memory made by `mem_of.py` when missing), or
`--mem "runs/sim/seed_od37_*" runs/v1a59 ...`; `--check` exits 1 on any divergence (the `diverge` gate). In `overview.py`.

### `mem_of.py`: the memory games of a real game's code
Checks out the real game's commit in a worktree in a scratch directory, lays today's world model (`world.rs`,
`play.rs`, `host.rs`, `tape.rs`, `engine.rs`, `examples/play.rs`) over it, builds it into `core-rs/target/mem` and plays
it at least 4 seeds, 36 minutes against hosted BARb, on a tape of the game's map: `runs/sim/mem_<brain>_<world>_<seed>`.
A changed world makes a new set. `python -I tools/mem_of.py runs/v1a64 [--seeds 8] [--work <scratch>]`

### `sim_parts.py`: the economy model part by part
Sets each part `sim_check` starts from (income, draw, converters) against the engine's own measure at the same frame
(the deep capture's `d_res`), so a wrong forecast is traced to the part that is wrong from its first second. The
income is the extractors' metal at the share of their upkeep energy covers, as the step plays it (Recoil
`CUnit::SlowUpdate`: no upkeep, no extraction); the engine's one-second spikes above it are reclaim, which the model
lacks. `python -I tools/sim_parts.py rs124`

### `fight_close.py`: each army fight's forecast against what happened
A party of the army sets out with the fight it foresees there (`[ANV-STANCE] ... hunt|post|intercept ... ours= theirs=
lost= killed=`; `strike` in games before 2026-12-28) and says who went (`[ANV-SENT] members=`). From 12-19 to 12-21 no code
wrote these lines (`brain/stance.rs` was out of the build), so this tool and its gates read nothing. This sets the forecast against the game: the metal the members lost
by the fight's end (walk and fight seconds, or the squad's next act; `[ANV] lost ... at= f= u=`), and the metal of theirs
killed within the walk's length of the place (at least 500, a measuring choice of the tool; `[ANV] killed ... at= f=`).
It prints each game's totals and the fights whose losses ran farthest over their forecast. Losses are split three ways:
to a killer known when the fight was sent, to one first seen after, and to one the log never named (`by=-`, about a
third of v1a81's and v1a82's; until 2026-12-23 these counted as unknown foes). Feeds the `misjudged`,
`overrated` and `unclosed` gates and the overview. `python -I tools/fight_close.py runs/sim/fc_od104_0 [more runs]
[--worst N]`

### `kind_close.py`: is the kind of fighter told as better the better one

`python -P -X utf8 tools/kind_close.py v1a230 --to 30`: by kind, the worth told when it was picked against the metal its last
hits took for each metal of it lost, and in what part of the pairs the kind told as better was better (0.50 is a coin).

### `did_close.py`: the labs' record of each pairing against the truth

`python -P -X utf8 tools/did_close.py v1a230`: metal destroyed over metal lost as our players booked it (`did=`) and as the recorder saw it.

### `turrets_close.py`: construction turrets, how many and how busy

`python -I -X utf8 tools/turrets_close.py v1a230`: ours and theirs by ten minutes, the time each had work in reach, and the large
buildings that stood in a turret's reach.

### `odds_close.py`: were an attack's odds what it was told

`python -I -X utf8 tools/odds_close.py v1a228 20 30 62` (units a party at the least, from minute, to minute)

The told odds against the metal of both sides that stood where the party died, the seconds to its first death and over how long
they died, and the share of our army that was there.

### `saved_close.py`: does a base's call save what it says

`python -I -X utf8 tools/saved_close.py v1a224 v1a226`

Each call's `saved=` against the metal of our buildings that fell within 900 of the place in the time it speaks of; with how many were
called for how many foes, and their walk.

### `onway.py`: do those called to a base die on the way

`python -I -X utf8 tools/onway.py v1a222 v1a223`

Of the called fighters dead within 90 s: how many fell within 700 of the place, how many short of it, and at how many of those spots
other guns of theirs stood already when the call went out. True places, not what our AI saw. 4v4 only.

### `outweighed.py`: in what fights our fighters fall

`python -I -X utf8 tools/outweighed.py v1a220 v1a222 [--to 30]`

For each ground fighter that fell (as our logs tell it), both sides' fighters within 700 at the last look before, by three minutes: how
much of the metal fell outweighed, two to one, alone or by towers. 4v4 only; true places, not what our AI saw.

### `home_close.py`: do our fighters come to a threatened base

`python -I -X utf8 tools/home_close.py v1a219 v1a220`

At each call home and each "those at hand win" with 3 or more foes: the metal of ground fighters at the place (within 700) and near it (700-2,500, straight), at the call, 30 s and 60 s on, and what we lost there.

### `join_close.py`: micro's fights, forecast against what happened, unit by unit
Micro prices a fight before it sends free units to it (`[ANV-JOIN]`: the clump, every unit of ours in it, its damage, its
first shot and its death as forecast; `[ANV-STEP] ... joins`). From a memory game's `truth.txt` this closes each one over
its own forecast seconds: the clump's health against the damage dealt, the loss against the forecast loss, the share of
joins within half to twice. Then every unit forecast to fire that hit nothing, once, under the first cause that holds
(died, its order ended, sent elsewhere, out of reach, in reach without a hit, or the clump already dead), weighed by its
forecast damage: which assumption broke. Part of the overview; a real game has no `truth.txt` and is skipped.
`python -I tools/join_close.py runs/sim/blip_1 [more runs] [--worst N]`

### `cob_check` (core-rs example): BAR's unit scripts against memory's poses

`cargo run --release --example cob_check -- [scripts dir]` runs every builder's and plant's compiled script
(`ref/bar_game/scripts/Units/*.cob`) through `cob.rs` (Recoil's COB VM, ported) and prints, per unit, the frames from
`StartBuilding` to `INBUILDSTANCE` at 0, 90 and 180 degrees (once, retried at each slow update as the engine does, and after
a stop), how long it holds the stance, a plant's yard opening and its build piece, set beside `play.rs`'s `pose`,
`opening` and `piece`. A unit that runs a Lua script in the game is marked. What a script read that the caller never gave
(unit values, Lua calls) is listed as blind.

### `world_gate.py` (with `core-rs/examples/world_check.rs`): every recorded game's orders, played in memory

`python -I tools/world_gate.py [<run> ...] [--to FRAME] [--exe PATH] [-v] [--units]` gives the world model every order a
recorded game gave (`d_cmd` in `runs/replays_deep.db`) and sets what memory did beside what the game did: when each
building began and how long it took (`-v` lists them one by one), what never began, what began only in memory. `--units`
adds, each minute, how far every unit stood from its real self and how its health differed, both sides' metal and energy,
the deaths, and the first minute each unit parted from its real self by more than 64 elmos. `world_check` samples memory
as the deep capture does: before the frame's units move. `ANV_TRACK=<id>,<id>` prints those units every frame
(`[TRACK] frame id x z vx vz health progress`), to set beside `trace_replay.py`; `ANV_ORDERS=1` prints every order and walk.

### `trace_replay.py`: chosen units of a recorded game, every frame

`python -I tools/trace_replay.py <run> --from F --to F (--uid N | --unit team:def[:n]) [--out DIR]` (default `runs/<run>/trace`, the lines in its `LuaUI/Config/trace.txt`) plays the run's demo
headless on the demo's own engine, skips to the frame asked and writes, every frame, where the unit is, its heading,
velocity and speed, its command and the engine's own walk state (`Spring.GetUnitMoveTypeData`: goal and its radius, current
and next waypoint, wanted and current speed, progress). What the deep capture (once a second) can't show: how the engine
steps a walk frame by frame. v1a78's Cortex commander showed it: within a step of its last waypoint the engine steers at
the goal itself, cut to 0.41 elmos a frame (`ChangeSpeed` at `atEndOfPath`), which memory did not model.

### `walk_close.py`: each builder's walk forecast against the walk it made

Pairs every build order of a memory game with the builder's own places (`bpos` rows of `truth.txt`) and sets the real
seconds against the walk over the pieces the Brain uses and over the fine field, by length of walk and by how far the
hull stood off the way. `python -I tools/walk_close.py runs/sim/nBp_0 [more runs]`; in the overview.

### `com_close.py`: the commander's priced risk against what stood on the trip

A real 1v1's truth is the recorder's `live_track.txt`. The last column counts the trips it would have died on, alone.

Walks every trip the commander weighed (`com_risk` over `stake` in `[ANV-BELOW]` and `[ANV-PICK]`) again in the game's truth:
to the site, the job, and home. Who of theirs came within its sight is who it would have met, and the square law says what
share of its life they cost. Prints priced against true by band; `--to 10:00`, `--list`. Units that would have turned to a
commander that never came are not in it. A real game is read from its recording (`game_view.py capture`), and there the last
line says how we knew the foes met on the trips priced far too low: seen, on radar, unseen or not built yet. `--log <file>`
closes another version's forecasts (a `decide` replay) against the same truth. `python -I tools/com_close.py runs/v1a89
[more runs]`; in the overview.

### `unseen_close.py`: their army as we reckoned it against the army that stood

`python -P -X utf8 tools/unseen_close.py runs/<run> [more runs] [--log <a decide replay>]`: each `[ANV-ARMY]` line's `budget=`
beside the metal of their fighters in the recording at that moment. Prints how many are within half to twice the truth, how
many too low and too high (with their army over 300 metal), and the five furthest off. 1v1s only. The budget looks a crossing
ahead, so a right one reads a little high. In the overview.

### `mex_fate.py`: what became of our extractors

`python -I tools/mex_fate.py runs/<run>/g00/infolog.txt [to minute]`: per team the extractors built, those lost and to what, the
builders lost and to what, and the spots ordered most often. Run by hand; it judges nothing.

### `move_deaths.py`: where the fighters that fell on a move were sent, and by whom
- `tools/hands.py <minutes> <run,run>`: the same unit kind in our hands and in theirs: metal destroyed and lost per metal fielded, pooled over games
- `tools/hands_reach.py <minutes> <run,run>`: share of each side's life with a target in reach or under fire, and kills in it by the odds around the unit
- `tools/hands_damage.py <minutes> <run,run>`: damage dealt per metal-minute with a target in reach, and kills by order held and by moving or standing
- `tools/hands_heal.py <minutes> <run,run>`: health taken off each side, how much of it was won back and how much ended in a death, by class
- `tools/hands_mend.py <minutes> <run,run>`: who stood by when each side's fighters won health back, and what became of the hurt
- `tools/hands_turn.py <minutes> <run,run>`: a fighter's first fall under 75% health by the odds round it: who turns away, who is dead in 20 s
- `tools/hands_focus.py <minutes> <run,run>`: whose guns reach a fighter when it first falls under 75% health, by the odds round it
- `tools/hands_guns.py <minutes> <run,run>`: damage each kind deals a second with a target in reach, in our hands and in theirs, from the tapes' hits
- `tools/hands_rounds.py <minutes> <run,run>`: a fighter's rounds in contact: how many, how each ends, health going in, own company round it
- Scripts kept in `runs/kept/` that read a real game's recorder and log (2026-12-31; `python -P -X utf8 <script> …`, usage in each head):
  - `losses_2026-12-31/calls_close.py <run> ..`: every call of fighters to a base, what it was told to save, kill and cost against what the called killed and lost.
  - `losses_2026-12-31/trade_by_part.py <run> <orders> <from> <to>`: fighters lost and foes killed by the part of the Brain whose order the fighter carried last
    (`<orders>` from `decide --orders`; its line ranges of `army.rs` are those of that day).
  - `losses_2026-12-31/parties_took.py`: attack parties by how they ended, what they lost and killed.
  - `losses_2026-12-31/both_sides.py`, `who_came.py <from> <to> <run> ..`: at what odds each side's fighters fell, and who closed the distance.
  - `losses_2026-12-31/halts_right.py`, `rule_backtest.py`: a walk check judged against the record (the check itself was taken out).
  - `tactics_2026-12-30/walked_back.py <run> <orders> [to]`: ground given up toward home, by the line that gave the order.
  - `tactics_2026-12-30/turns_close.py <seconds> <run> ..`: the army's turns on its way, and whether the foe came to the old or the new place.
  - `tactics_2026-12-30/escort_close.py <run> ..`: escorted and unescorted constructors' deaths against the danger forecast.
- `tools/calls_close.py sim/a,sim/b <minutes>`: a base's calls for fighters told against what came, in memory games: theirs and ours counted, who was there at contact
- `tools/order_losses.py sim/a,sim/b <minutes>`: under which order our fighters died and what they killed, in memory games
- `tools/hands_chase.py <minutes> <run,run>`: what follows a hurt fighter that turned away
- `tools/hands_odds.py <minutes> <run,run>`: at what odds each side's fighters stood and fell
- `tools/ext_lost.py <run,run>`: extractors and constructors each side lost by 15:00, by whom
- `tools/ext_guard.py <run,run>`: the share of each side's extractors in reach of a tower of its own
- `tools/mex_held.py <minutes> <run,run>`: the extractor job's `held` against how long the extractor stood
- `tools/line_leaks.py <minutes> <run,run>`: whether a raider that took an extractor met a tower or a fighter on its way in
- `tools/fighters_where.py <run,run>`: how far out each side's fighters stand, how many alone, their orders
- `tools/ext_hazard.py <minutes> <run,run>`: extractors lost for the time stood, open or by a tower, by how far out
- `tools/front_close.py <from> <to> <run,run> [seconds]`: what the fronts were told to lose at each refused attack, against what fell
- `tools/line_manned.py <from> <to> <run,run>`: who stands on the front line the plan drew: how often the stretches worth most have nobody there
- `tools/raid_met.py <from> <to> <run,run>`: what a guard at an extractor is worth: how often it fell by who stood near, both sides, and whether the guards had the raider in reach
- `tools/stay_close.py <from> <to> <run,run>`: closes a base's call, or its reason for calling nobody, against who really came, how many at once, and what fell on both sides
- `tools/guard_at.py <from> <to> <run,run>`: who stood at a raided extractor, how often it fell, and what the raiders of both sides died to
- `tools/raid_cases.py <run> <cases>`: raid by raid, why an open extractor fell with more of our fighters near: where each went, and what the hunts said of the raiders
- `tools/chase_close.py <run> ...`: our chases of raiders by the seconds foretold: hunters, and how often the raider was dead by then
- `tools/mex_jobs.py <run> ...`: what became of each extractor job: built, ran from a foe, sent elsewhere on the way, nothing built at the site
- `tools/lost_where.py <run> ...`: each side's lost metal by kind of unit, the fighters by ground and the odds around them
- `tools/where_rest.py <run> <from minute> <to minute>`: where the rest of the army was as each ground fighter died: the share within 700, at 700-1,500 and farther, how many players' units stood there, and the foes there against all of ours; both sides. No test yet
- `tools/when_strong.py <run> ...`: what each side's fighters do while weaker, even or stronger there: foe in reach, closing, standing, backing off, and the metal lost
- `tools/players_fight.py <replay id or run> ...`: how the winners of real players' games fight beside our games, by one yardstick: friends beside a fighter near a foe, the odds there, what it does outnumbered
- `tools/range_use.py <run> ...`: whether each side keeps its longer guns outside the reach of shorter ones
- `tools/mix.py [--to 14] <run> ...`: what the winners of 4v4 replays finished beside our games: metal by role, fighters by kind, reach and tier. Our runs show no towers (the recorder tracks moving units only), and their builders hold the four Commanders (10,800), the replays' do not
- `tools/kind_worth.py [--from 8] [--to 20] [--forecast <file>]`: what each kind of ground fighter did for the players of 4v4 replays, metal killed per metal built and lost, against a forecast's ranking. Checks a forecast; never a table for the AI
- `tools/on_what.py <run> ...`: the share of a player's fighters at rest, mending, chasing, attacking, lent to an ally, by 3 minutes
- `tools/tower_worth.py <to> <run,run>`: ground towers of both sides by kind: built, their metal, what they killed, how many fell
- `tools/logic.py check | list <kind> | why <words>`: the logic of the record. Links the owner's remarks (issue 156), findings (PROGRESS.md), changes (git), tests and real games by itself, and tells what stands open; `why front line` prints a remark's whole chain. Nothing is kept by hand; run by every push and by `gate.py`
- `tools/hands_track.py`: the record the `hands*.py` tools read: the track with every building added

`python -P -X utf8 tools/move_deaths.py <run> <prefix> <minutes>`, with the replays' orders of the four players in `%TEMP%/<prefix>_<team>.txt` (`decide <run> --team N --orders <file>`, with the code the game was played on). Of each: whether a foe was near as it was ordered, whether it went toward or away from it, the seconds to its death, and the log lines of ours that name it at that frame. It has no test of its own yet.

### `order_trades.py`: what each side kills for the metal it loses, by the order held

`python -P -X utf8 tools/order_trades.py <run> [<run> ...]`. Each fighter's death and kill is put to the order the unit held just then in the harness's track (move, attack, fight, guard, none), with each order's share of the fighters' time, for ours and theirs. Not told: which rule of ours gave the order (join a replay's `--orders` file by unit and frame for that). It has no test of its own yet and is not in `overview.py`.

### `fights.py`: every fight, both sides measured alike

`python -P -X utf8 tools/fights.py <run> [<run> ...]`. Owner, 2026-12-29: "stop dividing the battlefield into halfs ... start an objective comprehensive analysis". A fight is a chain of deaths of armed mobile units within 1,000 and 20 s of one another. For each side: the metal that came, how much of it stood there at once, how much had a foe in its range, health, range, unit cost, what killed it. Then what each side kills for a metal lost, by the odds it fought at. Written to `runs/sim/fights.json`. Not seen: buildings' share of the metal there, hills and shots blocked; a long battle in one place counts as one fight. Not yet in `overview.py`.

### `watch.py`: the game as a person sees it, on the map

`python -P -X utf8 tools/watch.py <run>` (`--no-pics`: the text only). Owner, 2026-12-26: "im taken aback how bad the spectator
reporting is, i always have to draw my own conclusions and come back at you". It reads only the true places of both sides
(`live_units_hist.txt`), not our logs, and tells every figure for both sides:

- how far apart each side's starts are;
- every two minutes: fighters, the biggest crowd within 500, and the fighters' metal in each third of our half;
- our buildings that fell with their fighters within 900: how many had none of ours near, how many had ours as strong;
- *What stands out*, in sentences;
- **every fight** (from v1a163 on): the deaths within 900 and 20 s of each other, with place, time, metal lost by both sides, the
  kinds and who killed ours; the ten that cost us most and our three best; metal lost by both sides each minute;
- **what we left unanswered**: their fighters behind our army's middle, by whether ours near were none, weaker or as strong, and
  whether they were round both our sides at once; their buildings two or more of ours stood at, unguarded, for a minute or longer;
  how long our army was a fifth heavier than theirs, and how much of it was on their half;
- every Commander's death, with its killer, the fighters of both sides within 900, and another Commander lost beside it;
- **what changed hands**: units captured alive, raised from wrecks, and held of a make only the other side plays;
- what the fighters of both sides did with their time: without an order, standing still, new orders a minute;
- pictures in `runs/<run>/watch/`: `map1.png`, `map2.png`, … (a look every two minutes of the game), `raids.png` (where their fighters
  stood on our half, and each building lost, red where nobody of ours was near).

`watch.py --check docs/spectator/<run>.md` refuses a page that doesn't open with its conclusions (the form is in
[PROCESS.md](../../PROCESS.md), *The spectator's report*). `watch.py <run> --unit <id>` prints one unit's whole life, each order
and its killer, for either side. It works on a game still being played: run it again as the game goes on.

Fights, orders and killers come from `live_track.txt`, written by the harness widget: every 2 s each moving unit, by its id, that
moved 16 or more, was hurt or got another order, and every death with its place and killer (rows explained at `track` in
`zz_ai_test_harness.lua`). Older games have none, and say so. From v1a166 on it also has units given, captured or raised, and
marks a killer known only by its weapon; from v1a204 on an aircraft's killer is whoever took its last health, as it dies only when
it hits the ground. What it can't see: what each side saw of the other, damage by one unit, shots that missed,
orders queued behind the first, and which body, post or hunt a unit belongs to. "Near" is a straight distance: a fighter across a cliff counts as near.

### `reclaim_close.py`: how many builders were told to die at a wreck or a repair, and how many did

`python -I tools/reclaim_close.py runs/<run>`: every reclaim picked (`[ANV-RECLAIM]`, `dies=`), by the chance told that its
builder dies before it is done, against the deaths in the harness's own record (`live_track.txt`). A job is over by the
builder's next pick, its death or its time, and is charged only the danger of the seconds it lasted. Only games from v1a166 on
log `dies=`, and only those from v1a163 on have the record. Repairs (`[ANV-REPAIR]`) are closed the same way, and those sent
with no danger told are counted. In `overview.py`.

### `way_close.py`: how many builders were told to die on their way, and how many did

`python -I tools/way_close.py runs/<run>`: every walk of a builder to a job (`[ANV-WAY]`), per team and by the chance told that
it dies on the way: walks, seconds walked, deaths told, deaths that came.

A walk is charged the danger told for the seconds it walked, not for its whole way: one broken off by a new job was never at
risk on the rest (until 2026-12-26 it was charged whole).

### `sync_check.py`: did the computers of a game stay in step

`python -I tools/sync_check.py <demo.sdfz or folder> [--since YYYY-MM-DD]`: compares the checksums every computer sent during a
recorded game; nothing is replayed. One line for each game with Anarva or with a disagreement: the first frame out of step and
which computers were alone. Exit 1 when a game with Anarva is out of step. Run by hand after games with other people.

### `help_close.py`: who helped a falling ally, and who fell alone

`python -I tools/help_close.py runs/<run>`: each raider at an ally's base that a team sent fighters to (`[ANV-TEAM] help`),
whose base it was (the nearest site ordered), and when it died (`[ANV] killed … u=`); then the minutes a team fell while an
ally's army stayed away (the gate `deserted`).

### `lab_close.py`: constructors bought of an ally's advanced lab

`python -I tools/lab_close.py runs/<run>`: each constructor a team asked of an ally's lab (`[ANV-TEAM] buy`), the wait the lab
told and the seconds until it came (`got`); then each advanced lab a team began after an ally's without ever asking one
(the gate `loner`).

### `spent.py`: where each side's metal went

`python -I tools/spent.py runs/<run> [minute ...]`: the metal each side put into fighters, towers, extractors, energy, labs,
constructors and the rest up to each minute (every eighth without one), its share of the whole, and how much of it was lost.
It is what stands plus what died, at its price times how far it was built. Raised and captured units count for whoever holds
them, and a reclaimed one leaves the sums. Needs `live_track.txt` (v1a163 on).

### `share_close.py`: what our allied teams sent each other

`python -I tools/share_close.py runs/<run>`: metal and energy each team gave and got (`[ANV-TEAM] send`); the gifts whose
giver had none left at the harness's next look (the forecast said it would never need it); and each look at which one of
our teams stood empty beside an ally whose store was full (the gate `unshared`).

All three of these read every team's log through `team_logs.py`: a real game writes them into one `infolog.txt`, a practice
game writes each other team's into `infolog_t<N>.txt`, and reading only the first told no order of a game that had eight.

### `finish_close.py`, `claim_close.py`, `bomb_close.py`: three more forecasts closed

Run by nothing until 2026-12-22 (owner: "optimize and use all tests"); in the overview since. `finish_close.py`: a job's
forecast seconds against when its building was done, by how many frames stood open beside it. `claim_close.py`: the
extractors we forecast the other side to have (`[ANV-CLAIM]`) against those that stood, as precision and recall.
The two need `truth.txt`. `bomb_close.py`: each bomber run's kill and loss forecast (`[ANV-BOMB]`) against what it did,
real games too, with the metal lost and the damage no known gun accounts for; the gate `bombed` reads it.

### `gone_close.py`: how long a raided extractor stays gone

A raid is worth the extractor's price and its metal a second for as long as it is gone (`t_c=` of `[ANV-RAIDP]`:
their builder's walk and build time, a third of the truth; the open fault is in raid-model.md). Each party's forecast is paired with the seconds until that side began one there again, from
`truth.txt` or, for a real game, its deep capture. n57 (eight practice games and v1a88-v1a90): 57 targets killed, told
49 s, was 170 s. It also counts the parties sent where one stood against the odds they were told (`odds=`; a line without
it took the target as certain, as the code does now). `python -I tools/gone_close.py runs/<run> [...] [--list]`; in the overview.

### `pick_close.py`: each job's finish forecast against what happened
Every builder's pick says when its job will be done (`[ANV-PICK] ... kind:def@x,z v= t=`, walk and build). The round's lead
for that builder (`[ANV-COMMAND] ... split ... #u=n/m:def@x,z`) is paired, once per job, with the frame of that kind
born there and the frame it was done (`g00/truth.txt`). Prints per kind the jobs done within half to twice their forecast,
late (over twice), early, never done by the game's end, and never begun, with the median of real over forecast; `-v`
lists the late and never-done ones. Sims kn_0-3 had 12-23 jobs per game late against 1 early, before picks stopped
counting the free builders the same round sends elsewhere (`spare_bp`). `python -I tools/pick_close.py
runs/sim/ko_0/g00 [--team 0] [-v]`

### `hold_check.py`: a site's survival as priced, against what happened
Every pick prices a site with the share of a raid on it we win (`held=`, `won=`). This sets each price against the
building put there and whether the enemy killed it within the pick's horizon. `python -I tools/hold_check.py rs263`
reads a real game's deep capture. `python -I tools/hold_check.py runs/sim/self72 [--team 1]` judges an in-memory game
against the world model's own truth (`g00/truth.txt`: every unit born, finished and killed - a `born` line ends with the
id of its builder, a `dead` line with the killer's team, id and kind, `-` for none - and the armed units' places each second, written by `play`). A building no raid came near within its horizon counts as kept: it stood, so a
low price on it was wrong (`(no raid came)` in `--list`, counted on the summary line).

### `army_close.py`: the fighters forecast from our labs, against those made
Each metal spot is priced with the fighters our labs will have made by the time a raid comes (`plan_held`, from
`[ANV-PLANARMY]`, less the seconds booked for constructors, `[ANV-PLANCON]`).
`python -I tools/army_close.py <infolog>...` sets that forecast, each half minute, against the fighter metal finished in
the next 60 and 120 s, and counts the forecasts within half to twice, over and under. On 8 openings of 14 minutes it
showed the forecast 4 to 11 times too high in the first two minutes and, never renewed after 2:26-3:57, a quarter of what
was made from 6:00 on.

### `expand_close.py`: when the orders said our next extractors would stand, against when they did
A builder's order is chosen for the extractor spots its plan opens and when (`x`), the largest part of an opening's value;
the plan logs those times (`xt=1@16*1.00/2@106*0.30`: the next one 16 s from then, the second 106 s, held at 0.30 against
their raid at that second).
`python -I tools/expand_close.py <infolog>...` sets each chosen order's times against the extractors that stood after it, by
how many stood and not by place, and counts those within half to twice, too soon, too late and never.

### `shots.py`: how weapons really land
Damage landed per shot fired against the def's damage, split by the target's speed and by the distance as a share of
range, over the deep capture: what the AI's `[ANV-LAND] share=` should read. `python tools/shots.py --weapon NAME`
`python tools/shots.py --sim runs/sim/<name> ...` sets the world model's landing against the capture's, gun by gun (every shot
fired against all it landed; a rapid-fire gun, counted fewer shots than it fires, is marked `-`).

### `indicators.py`: what a game is judged by, and how everything is decided
No command of its own: `live.py` calls it for the page's *Indicators* and *How Anarva decides* and for `/api/view/ind` and `/api/logic`
([live-page.md](live-page.md)). A new indicator is a row in `DEFS` with its value in `values()`.

### `pace_close.py`: how well we know what they make

`python -I -X utf8 tools/pace_close.py <run>…`. Closes `pace` and `theirs` of `[ANV-SIDE]`, on which it is decided who grows, against the army they
made and had. v1a272: 0.96 of the truth at 24:00, 0.27 at 48:00.

### `where_raided.py`: which buildings are razed

`python -P -X utf8 tools/where_raided.py <run>…`. Deaths of our finished buildings in 100 minutes stood, by how many of ours stand near and how many
towers reach there. Compare towers only among places alike in the first: they stand in the base, where little is razed with or without them.

### `guard_rings.py`: units that follow each other in a ring, per game
`python -P -X utf8 tools/guard_rings.py <run> [...]` (also in `overview.py`; exit 1 when a ring lasted over 10 s). From the recorder's
orders, a look every 10 s: each ring of guards among our units, from when to when, who is in it and how many follow. Written after
v1a266, whose attack stood 210 s behind two Fatboys guarding each other and no tool showed it.

### `ballistics.py`: shells in flight, hit rates and whom to aim at, per game
`python -P -X utf8 tools/ballistics.py <run> [...] [--side ours|theirs]` (also in `overview.py`). Owner, 2027-01-01: "add the ballistics / hit
rate / optimal trajectory to your tools". (1) Flight of each shell gun on the low and the high arc: seconds, angle down, how far a walker gets
meanwhile, how far behind the target it still hits. (2) The share of its fire that landed, by the target's speed, distance and gun, and how much
fell on others. (3) Landed by the target's place in a walking group, each kind of gun against itself, with a 90 % range. Not covered: shots that were
never fired read as misses; slopes and cliffs.

### `scenarios.py air`: 250 fighters and 60 bombers, in the engine

Owner, 2027-01-02: "i want you to add a third scenario: 250 fighters + 60 bomber runs. you are supposed to defend against that".

    python -I tools/scenarios.py air runs/air1 [--we Armada] [--they Cortex] [--map "Salt Reef 1.1"] [--air 250,60,20,30,120]
    python -I tools/scenarios.py air-report runs/air1

A 4v4 of the installed Anarvā v BARb hard_aggressive at the bonus in force, with a fifth seat on their side that no AI plays (`run_match.py --air`). Its widget
(`tools/air_raid`) gives it second-tier planes evenly from 20:00 to 30:00, parked at its start where a scout can see them. From 30:00 all of them set off every 120 s:
the bombers are queued at our five dearest buildings (any player's of ours), the fighters fight their way to the same places, then all fly home. What is lost is not replaced.
`--air` is fighters, bombers, first minute, full minute, seconds between runs. The report tells each run: who flew, what fell and to what, and the metal of ours that fell to them.
Not in it: the planes cost their side nothing (55,000 metal for Cortex's Vamps and Hurricanes), that seat makes nothing else and its Commander stands idle, and bombers are all sent at
one target first, where a player may split them.

### `scenarios.py hills`: Fatboys and Vanguards on hilltops

`python -I -X utf8 tools/scenarios.py hills runs/<name> [--we ..] [--they ..] [--map ..] [--hills 6,3,20,180]` (owner, 2027-01-02: "add a new scenario sneakily placed fatboys on hilltops and sneakily placed vanguards on hills"): a seat
without an AI on their side gets Fatboys and Vanguards (how many of each, from which minute, after how many seconds the lost come back). A hilltop is a place with nothing higher within 200 that stands at least 40 over the land 400 round it; each gun takes the
one we don't see whose reach holds the most of our buildings no other of its kind reaches. They stay there and shoot our dearest building in reach. Told by round: what we killed and with what, what we lost.

### `scenarios.py ridge`: long-range guns behind a ridge

`python -I -X utf8 tools/scenarios.py ridge runs/<name> [--map "Angel Crossing 1.5.1"] [--ridge 4,4,3,2,2,2,20,180]` (owner, 2027-01-02: "add another scenario - arbiters, ambassadors, negotiators, catapults, tactical launchers, emp launchers
placed behind an impassable ridge like on the angels crossing behind mountains"): how many of each, in that order, from which minute, after how many seconds the lost come back. A place behind a ridge is one we don't see, with steep land on the
straight line to its target, that is at least twice as far on foot as straight, or not to be walked to at all (`x99` in the log). Each gun takes our dearest building that has such a place in its reach and that no other of its kind reaches, and
stands where the walk is longest. The launchers make their own missiles, from two reactors and converters at the seat's start.

### `firing_range.py`: every weapon against every target, in the engine
A headless game with cheats where each attacker fires on each target (still and moving, near and far), and the damage
landed is set against what `Defs::dps_reach` assumes. `python tools/firing_range.py run runs/range1`, then `show`.

### `issues.py`: the issues opened by hand, measured on a game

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

### `tiers.py`: tier advancement against the winners
When each side finished its first lab of tech 2 and 3 and its first unit of that tech, next to the players who won 1v1
on the same map (a line saying so when our library has none), each with the minute it won. The live page's *Tier advancement*
chart as text, from the same functions of `live.py`. `python -I tools/tiers.py <run>`; `overview.py` runs it. v1a14:
ours T2 lab 10:55 (first unit, a Welder, 11:15); the three winners on Comet Catcher Remake 1.8 won at T1 (10:06, 14:30, 18:00).

### `overview.py`: every per-game tool on one run
Runs each per-game tool on a run and keeps its output (`runs/<run>/overview/`) for the live page, so all the work on a
game is on one page. `swing.py` runs it after every game. `python tools/overview.py rs218`

### `map_metal.py`: the map's metal and where players put extractors
Reads a map's metal layer from its archive (unitsync), joins it into patches as BAR's spot finder does, says whether it
is a metal map, and sets the same-map players' extractor places (`runs/replays.db`) against the patches.
`--tape-out TAPE COPY` writes a copy of a tape recorded before the AI read the layer, with the layer added, so the
in-memory game runs current code on it.

    python -I tools/map_metal.py "Comet Catcher Remake 1.8" [--near x,z] [--tape-out runs/vs113/g00/tape_0.txt copy.txt]

### `gen_tape.py`: the tape's callback wrappers
Generates `core-rs/src/tape_gen.rs`: a recording and replaying wrapper for every engine callback the core calls, read
from the engine header's argument names. Rerun when the core starts calling a new engine function. Three are wrapped by hand
in `tape.rs`: `Engine_handleCommand`, `Log_log` and `File_getContent` (a file's text, which no argument name tells the
generator is one).

### `gen_bindings.py`: the engine interface
Generates the Rust bindings of the engine's AI interface (`core-rs/src/ffi/`) from the engine's C headers: the
callback table's layout is the ABI, so it is never written by hand.

### `wiki_refs.py`: the wiki's code references
Whether each `file.rs:line` in `docs/wiki/` still points at the code it was written for (the code at that line in the
commit that last wrote the reference, by `git blame`), and `fix` rewrites the stale ones to where that code stands now.
Code that changed since is placed by the function it sits in and listed with its likeness, to be read by hand. Run
after moving code: `python -I tools/wiki_refs.py check` (fails on any stale reference), `... fix`.

## The replay library (top players)

### `fetch_leaderboard.py`: the official leaderboard
Saves the BAR leaderboard (Small Team, Large Team, Duel, FFA) as `ref/leaderboard.json`, reading the page's data
without running any of it.

### `build_library.py`: the library from the best players
Downloads the most recent playable games of every leaderboard player, best ranked first, round-robin until the
library holds the number wanted.

### `fetch_replays.py`: replays by preset and skill
Finds and downloads high-skill public replays this install can play back (duel, team, FFA; by skill, by map).
Each page and the end say how many were refused for their skill and how many for another engine or game version.
`python tools/fetch_replays.py ref/lib --preset duel --map "Hooked 1.1.1" --want 20`

### `fetch_vsbots.py`: one human against several BARbs
Finds public replays where one human beat several BARb bots, and downloads the playable ones.

### `rapid_extract.py`: files out of a game package
Extracts (or lists) files from a Rapid `.sdp` package in the BAR data folder: the game's unit definitions and scripts.

### `run_replay.py`: play replays with the analyzer widget
Plays demos headless with the analyzer widget and keeps each one's `[REPLAY]` lines.

### `replay_db.py`: every replay played once, into SQLite
Plays every downloaded replay once and stores the per-minute data in `runs/replays.db`, so no replay is played twice.
`python tools/replay_db.py run`; `status` shows progress per format.

### `replay_deep.py`: the deep capture
Ingests the analyzer's full record of a replay (every unit's life, order, queue, state change, shot, position and
sight each second, economy, vision, wrecks) into `runs/replays_deep.db`. Raw files are kept gzipped, so a schema change
re-ingests without replaying. Also captures our own games (`capture`).

### `replaylib.py`: questions over the deep capture
The query library the views use: who built what, when, where and with what; what each side had, saw and ordered;
where fights were and who won them. `from replaylib import Replay`

### `replay_view.py`: one replay, building by building
The replay view the rules ask for before any change: `build` (building by building, both teams), `eco`, `unit` (one
unit's life), `fights`, `apm`. `python tools/replay_view.py build <id> --until 300`

### `analyze_replays.py`: economy curves and milestones
Per-player development curves and milestone times from the analyzer's `[REPLAY]` lines.

### `analyze_comm.py`: what commanders do
Where commanders stand minute by minute, what they do and build, when they are in contact and when they die, by
player kind.

### `analyze_groups.py`: how fighters move together
From the deep capture: fighters linked when within weapon range of each other, the group sizes and whether they stand
on the enemy's half, per minute, for winners and losers.

### `local_mix.py`: army composition in its local context
From the deep capture: every 10 s each side's armed units are linked into groups (within the longer of two weapon
ranges); a group of ours and one of theirs that come within range *meet*. Each meeting shows both groups' kinds, metal and
reach (longest / metal-weighted mean range) and the metal each side lost there in the next 10 s; then the sums by pairing
(our leading kind against theirs) and by the make of their group. v1a48: Janus groups against Bulls lost 3,561 metal
for 1,180, out-ranged in all 24 meetings. `python -I tools/local_mix.py ours-v1a48 --team 0`; a winner's replay id with
its team reads the same way.

### `army_moves.py`: where an army stands and where it fights
From the deep capture: each minute the army's metal, its place on the line from its start to the enemy's (centre and
leading group), its groups, and where its damage landed; the medians for winners, losers and our games, and when each
moved out and pulled back. `python -I tools/army_moves.py --map "Comet Catcher" --ours ours-v1a10:0 --until 20`.
`--log <infolog> --line x,z:x,z` reads a game of ours with no capture (one played in memory): the army's decisions per
minute by mode and where they sent it.

### `analyze_vsbots.py`: how one human beats several BARbs
The human's curve against the bots' (each and combined) and what the human built when.

### `analyze_maps.py`: the maps as a player studies them
From the map archives: size, starts, extractor spots, base-to-base path and its narrowest choke, water, vents, wind.
Writes the JSON `check_game.py` reads.

### `cluster_replays.py`: play styles found, not labelled
Each player-game as measured features, a Gaussian mixture with the cluster count chosen by BIC, each cluster described
by what sets it apart, with its replays, so a finding holds for the cluster whose replays show it.

### `winprob.py`: win chance from a minute's state
A cross-validated logistic model per minute (extractors, incomes, army, labs, constructors) of who wins a 1v1.
`plot` and `boost` draw `docs/winprob.png` and `docs/winprob_boost.png`. Measurement only: `check_game.py` uses it to rank our gaps by the win chance they cost. The AI never reads it.

## Figures

The pictures in the README and in these pages. Each reads the run folder in `ANV_RUNS` if that is set, else `runs/`, and
opens the databases read-only.

### `make_live_gif.py`: the live page as a GIF
Screenshots the live page in a throwaway headless browser and pans through its sections (`docs/live_page.gif`).
`--film N` photographs its battlefield, legend and figures every N game seconds instead, a whole game in the page's own marks
(`docs/our_game.gif`, `docs/live_page.gif`; `--to` films the first so many minutes, `--hide orders` leaves that layer of the map out, and empty bands
are cut; the page's `?film` leaves the other sections out). It replaced `make_replay_gif.py`, a second drawing
with marks and a legend of its own (owner, 2026-12-27: "the legend on the page is already proper").

### `map_picture.py`: a map as the game draws it

The live page calls it for its battlefield. `python -P tools/map_picture.py "<map name>" <out.png>`: the small picture inside the installed map file, 1024 pixels a side,
its water tinted.

### `make_sim_gif.py`: the simulator as a GIF
Each 30 s forecast against the measured stores, from `sim_check --paths` (`docs/simulator.gif`). `--every N` draws every
Nth forecast.

### `viz_replays.py`: the winners' curves against one of our games
What 1v1 winners have by each minute (median and middle half) next to one Anarvā game, named with
`--game runs/<run>/g00` (`docs/replay_research.gif`).

### `wiki_page.py`: the wiki as one page
Builds `docs/wiki/*.md` into one page with a sidebar, back-links, each decision loop's flowchart and code links
(GitHub Pages: `.github/workflows/wiki.yml`). `python -I tools/wiki_page.py --standalone`

### `viz_units.py`: unit and placement figures
Which units winners build each minute, metal killed per unit type, and where winners place extractors, energy and
defences on a map, minute by minute (`docs/units_timeline.png`, `top_killers.png`, `winners_vs_losers.png` and
`heatmap_<map>.gif`).

## bystand.py

`python -P -X utf8 tools/bystand.py <run> ...`: of the fighters that died from 5:00 to 20:00, both sides, how much metal died outnumbered within 700, and how much of it those of the same player or its allies within 2,000 would have turned.

## squads.py

`python -P -X utf8 tools/squads.py <run> ...`: the size of each hunting squad and the enemy fighters truly there when it arrives, with what it lost.

## trades.py, tiers.py

`python -P -X utf8 tools/trades.py <run> ...`: by kind and side, the fighters' metal lost and killed (last hits) and the share of it a longer gun took. `python -P -X utf8 tools/tiers.py <run> ...`: by five minutes, the metal of new fighters, the advanced share and the mean reach, ours v theirs.

## attacks.py, party_backtest.py, unit_close.py

`python -I -X utf8 tools/attacks.py <infolog> ...`: what the attack parties took of what they were sent for, by their size. `python -X utf8 tools/party_backtest.py`: how near each way of reading the ended parties comes to what the next one took. `python -P -X utf8 tools/unit_close.py <run> ... [--from MIN] [--to MIN]`: what the labs told each kind of fighter was worth, and by which part, beside what it killed per metal lost.

## early_dead.py, mex_life.py

`python -P -X utf8 tools/early_dead.py [--to MIN] <run> ...`: what died early by class and to what, both sides. `python -P -X utf8 tools/mex_life.py [--to MIN] <run> ...`: how long extractors live with and without an armed building of their side near, also in the minutes a raider was near.

## early_spend.py

`python -I -X utf8 tools/early_spend.py [--to MIN] <run> ...`: where each side's metal went to MIN (5:00) by class, dead or alive, frames at the share built; Commanders left out.

## kept_close.py

`python -I -X utf8 tools/kept_close.py <run> ...`: how long our extractors stood against the seconds they were priced to be kept, by `held` and by how far out, and which measure would have told it better (rank correlation, mean miss, share within half to twice).

## first_losses.py

`python -P -X utf8 tools/first_losses.py <run> ...`: what each side lost by 10:00 in metal, by class and killer, and whether it was outnumbered within 600 when it died.

## mend_close.py

`python -P -X utf8 tools/mend_close.py <run> [<to minute>]`: the health each side's finished fighters lost and got back, how many that fell under half came back over 80%, and how our trips to a repairer (`[ANV-MEND]`) ended, their seconds against those told.

## unit_trades.py

`python -P -X utf8 tools/unit_trades.py v1a253 v1a271 [kind ...]`: for each kind of unit, both sides together, the metal it killed for each metal of it
lost, by last hit, over all real games between the two. The Academy's check on what we believe a unit is worth: v1a253-271 have the Incinerator at
2.6, the Telchine, of which we made the most, at 0.63, the Pounder at 0.73. Long reach reads a little high (it strikes last), and a unit sent
badly reads low whatever it is worth.

## real_fire.py

`python -P -X utf8 tools/real_fire.py v1a271 [kind ...]`: what each weapon of ours did in a real game, from the hits on its tapes: hits, damage a hit, its
share of the kind's damage. It shows what the game's own gadgets add: a Barrage did 77 % of its damage by the ground it leaves burning (weapon
-22), an Astraeus 30 % by its bomblets, and neither was counted before 2027-01-02 (`defs.rs`, `with_extras`, `sweeps`).

## contacts.py

`python -P -X utf8 tools/contacts.py <run>[,<run>] [from minute] [to minute]`: every meeting of mobile fighters, by the odds on the spot and by
who walked into it: what both sides lost in the 40 s after, how much of each side's metal there has a foe in its own range 4 to 24 s in, what
those of ours without one are doing (order, coming nearer or not), and what killed ours. A large group of which few have a foe in range
stands beside its own fight (`into_fights`, `[ANV-FIGHT]`). Meetings near each other share losses and units, so compare shares, not sums with the game's.
It sees mobile units only: a meeting beside towers reads too good for the side that attacks them.

## hunt_arrive.py

`python -P -X utf8 tools/hunt_arrive.py <run> ...`: the share of a hunt's hunters that are there when its first meets the raider, own hunts beside those joined with allies. The odds count them all.

## owner_warnings.py

`python -P -X utf8 tools/owner_warnings.py <run> [--json]`: every gameplay remark of the owner (issue 156) checked over one game's record, dearest first by the metal it cost; what can't be counted in metal comes last. `--coverage [file]` counts the open points that are checked, that wait for a record (and which), that are not about play, and names those the table doesn't know, with exit code 1: give a new remark its place in `POINTS`, `MISSING` or `NOT_PLAY`.

- Ours is set against the other side of the same game or the players who won games of the same format; a 4v4 is never set against a 1v1. One loss may stand in several warnings, so they are not to be added up.
- A check whose record the game lacks is told as `NOT CHECKED`, never as fine.
- Checked by hand on v1a235: metal killed by 10:00 (6,516 against 1,535) and thrown away (7,966) against the harness's own counters, extractors (62) and constructors (47) lost, units raised (61, 52 of them ours) and the first leak through the upper left corner (3:04) against the recorder's rows.
- Known limits: a kill the recorder names nobody for is in no sum; the winners' positions come from their Commander's first place, as `d_start` holds 0,0 for every 4v4; `outnumbered_home` counts fighters too and so is large in every lost game.
