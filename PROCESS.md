# The process: think like the player, then close the largest gap

Owner, 2026-11-25: "you now see far beyond barbs limitations but you must learn to use your sight, build a process".
This loop is run every time. No step is skipped, and nothing is fixed outside it.

## 1. Decisions: is every player decision ours?

A player decides, in order: faction (lobby), start location, the first builds and the lab, what each factory makes,
where constructors go, scouting, where to fight and when to pull back, commander use (D-gun, position), tech timing.

For each: who decides now in Anarvā? It must be Anarvā's own decision, made like a player: what does the player
see, what does it buy, what does it cost. A BARb default, a fixed rule or a harness setting is fixed first.
Status table: [FEATURES.md](FEATURES.md).

## 2. Conditions: play under the players' conditions

A comparison only holds under the same conditions. Tests run:
- **Maps:** on the maps top players play 1v1 (the most frequent in `runs/replays.db`).
  **Hooked 1.1.1 is on the regular list for 1v1s** (owner, 2026-12-27: "add hooked to your map roster, this was horrid", v1a167).
  **Formats:** 1v1, 4v4 and FFA in turn (owner, 2026-12-27: "you will play 1v1 4v4 and FFA"); the roster by format is in issue 156
  (*Map roster*). An FFA is played with `tools/swing.py … --ffa --n1 3`: every player a side of its
  own at the map's own start places (*run_match.py* in [tools.md](docs/wiki/tools.md)); Tetrad_V2 has four, Trefoil Remake 2.20 three.
- **Start boxes:** with the start boxes those games had (`tools/run_match.py` reads them from the replays).
- **Starts:** choosing starts in game, as every 1v1 replay does.
- **Factions:** compared against games of the same faction matchup. An AI's faction comes from the lobby.

A game under other conditions is reported as such, never as a gap.

## 3. Gaps, ranked

`python tools/check_game.py runs/<batch>/gNN` compares the game with the 1v1 winners of the most similar games:
- **How games are matched:** by their actual start distance, the spots each player had, water, wind and faction matchup.
- **What is compared:** the start, extractors, constructors, factories, energy and army, by minute.
- **How gaps are ranked:** by size against the winners' own spread, as (ours - theirs) / spread.

The largest gap is the next job. The checklist failures (overflow, stalls, an army that doesn't move) come before it.

## 4. Reason: why do the players do it?

**Start with a replay view, always** (owner, 2026-11-26; CLAUDE.md §1): a winner's game laid out building by building
for the phase (time, unit, who built it, distance from start, per-minute economy from `runs/replays.db`) next to the
same view of one of our games. Only then aggregates.

For that gap, find in the replays what the players were looking at and why they acted:
- **Situation:** what the map and the enemy looked like at that moment.
- **Aim:** what they wanted.
- **Effect:** what it bought them and what it cost.

Cite the replays (CLAUDE.md §1). Then trace in our logs why Anarvā doesn't do the same: the decision that made the
choice, and the value it compared. Usually it is a frozen rule, a missing option or a wrong value.

## 5. Decision: make Anarvā see it and decide it

Build the reason into the AI as a value computed from the live game (CLAUDE.md §2: no constants, no tables).
Log every decision with its alternatives, so the next game shows what it weighed.

### How to trace (confirmed by the owner, 2026-11-25: "good vector, good working procedures")

1. **Start at the earliest gap.** Take the first minute where check_game puts us outside the winners' spread
   (often energy and extractors at minutes 3 and 4), not the biggest gap later.
2. **Read the decision lines with their inputs:**
   - `[ANV-PICK]` gives each job's value, the metal and energy prices (pM/pE) and the bank.
   - `[ANV-JOBS]`, `[ANV-PROD]` and `[ANV-CHECK]` give jobs per type, production picks and stalls.
   - Ask whether the chosen job is what a player would pick here, and which input made it win.
3. **If the logs don't explain it, add a diagnostic log where it fails, then run one short game.** Example: `[ANV-MEXIDLE]` logs
   distance, velocity and spot offset at each idle. It showed builders "failing" while walking at full speed.
4. **Read the inherited code that actually decides.** Hidden rules found this way:
   - Idles on the way counted as build failures, and spots were then marked blocked.
   - Re-assigning the same job restarted the walk.
   - Towers were re-ordered on every update.
5. **Fix the cause as a player reasons it, from unit facts and live measurements.** Examples:
   - Production is the least of build power, metal and energy. A full bank means that resource doesn't bind.
   - Price a job's own energy draw.
   - Value wind as it blows, including lulls.
6. **Test one short game on the map that showed the failure, then read the logs again.** Repeat until the mechanism is right, then go to step 6
   with the batch.

7. **When the parts of a phase depend on each other, change them together.** The opening (start, commander, lab,
   constructors, energy, the army the first raid needs) failed eleven times when changed one term at a time
   (2026-11-26, PROGRESS.md). Check the replay view for what else moves with the gap before building a fix.

## 5b. The ratchet: no change may undo what an earlier one got right

Owner, 2026-12-07: "you dont have any fucking systematic approach, you keep going forward and regressing" / "you are
reverting instead of learning?". The ledger showed it: the opening held the winners' pattern from vs95 to vs108 (lab at
56-58 s, 3 extractors at 2:00), and the four commits that "fixed" it from 51903ca on each made it worse (vs112, vs113:
1 extractor until 4:00). Each was judged by one game against its own aim and never against what came before.

1. **The ledger is the scoreboard.** `python -I tools/ledger.py` lists every game of the series against the same-map
   winners, cell by cell (`+` at their median, `~` in their spread, `-` below, `v` worse than an earlier game of ours).
2. **Every change is played in memory on the gate tape before and after**, with the code before it as the baseline:
   `play.exe runs/<gate>/g00/tape_0.txt runs/sim/<name> --teams 2 --minutes 12` for both, then
   `ledger.py --from 999 runs/sim/<before> runs/sim/<after>`. A cell that turns `v` is a regression: find its mechanism
   in the two logs (the decision lines that differ first) before going on.
3. **A regression is learned, not reverted.** The finding goes into PROGRESS.md as a mechanism (what the decision
   weighed, which input moved it, why a player would not), and the fix keeps both the aim of the change and what it broke.
4. **Bisect in memory.** When the ledger shows a series regressing, each commit since the last good game is built in a
   worktree outside `runs/` and played on the same tape; the first that turns a cell `v` is read first.

## 6. Verify: mechanism first, then a round, then back to 3

1. **Mechanism:** in a short game, did the change do what it was meant to? Read the log lines it writes (a count of how
   often it fired, the inputs it saw). A change that never fires, or fires on the wrong cases, is fixed before any
   result is read.
2. **Round:** run games under step 2's conditions with `tools/check_game.py` on each, and read the ranked gaps. Did
   the gap close, and did nothing else open?
3. **Noise:** the same code ranges widely between games (trades 0.35-0.79 on Canis, 2026-11-26). Three games show only
   large effects; a small difference in three games is not a result either way. Judge small changes by their mechanism
   and by the gap they target, not by the win/loss of a few games.

Record the result in [PROGRESS.md](PROGRESS.md) and the issue, kept or reverted. Then take the next largest gap.

## The spectator's report

Owner, 2026-12-26: "im taken aback how bad the spectator reporting is, i always have to draw my own conclusions and come back at
you". The reports opened with tables read from our own logs. The owner looked at the map and saw first what they never said: raids
around the corner, the army crammed into one place, our starts huddled together.

1. **Watch while it is played** (owner, 2026-12-26: "we need continuous high quality observation and fill gaps in it"): run
   `tools/watch.py <run>` about every five minutes of the running game and **open every new picture** before reading any log. Write
   down at once, with the game's minute, what a person watching would shout. At the end run it once more over the whole game.
   Account for each line under *What stands out*, each Commander's death, and every one of the ten costliest fights it lists: why were we there, who else was near and what were they doing
   (`--unit <id>`)?
2. Find out why for each of those in the logs. The logs explain what was seen; they don't choose what is looked at.
3. Write `docs/spectator/<run>.md` in this order:
   - the title with map, sides, result and time;
   - `## Conclusions`: three to six numbered points, the most costly first. Each says in plain words what went wrong (or right),
     then `Why:` the cause and whether it is shown or only likely, then `Seen:` the time, the place and the figure for both sides.
     The last point says what to fix first;
   - `## What the map shows`: the game told in order, from the pictures;
   - then the evidence, tables, *Sight gaps* and *Not checked*. A sight gap is filled in the tools before the next game.
4. `tools/watch.py --check docs/spectator/<run>.md` must pass.
