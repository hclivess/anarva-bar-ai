# Working rules for Anarvā

The owner's standing rules, for every change, claim and comment. A rule is never dropped or weakened without the
owner's word. The games, figures and quotes behind each one are in [docs/wiki/rules-history.md](docs/wiki/rules-history.md).

## PRIORITY 1: Think like the player

Owner, 2026-11-25: "you have to think like the player does ... make it priority n1".

- Every decision a player makes (start, faction, lab, first builds, scouting, what to build, where to fight) is one
  Anarvā makes, the way a player makes it. One still left to BARb, a fixed rule or a harness setting is the first fix.
- Compare with players only under their conditions: the same start rules, start boxes, maps and setup.
- From the replays, ask what the player saw, what they wanted and what it bought them. Make Anarvā see the same and
  decide from it, with values from the live game (§2).
- Follow [PROCESS.md](PROCESS.md) each time: decisions, conditions, ranked gaps, reasons from replays, decision, verify.

## Fast prototyping: from idea to real game as quickly as possible

Owner, 2026-12-25: "I need fast prototyping." / "Aren't you spending too much time on tests or on compilation?" / "We may
have to run only tests occasionally, like once every day or so". That day, to 17:17, tests took 6.1 h and replays and
practice games 4.4 h, against 1.6 h of real games. Where another rule here asks for more checking, this one holds.

- **The round:** find the fault in the last real game, fix it, run the fix's own new test, commit, install, play. The next
  real game is the judge.
- **The full test set and the whole gate run about once a day** (`python -I tools/gate.py`). Failures are told and fixed.
- **One compile for several edits.** While a fix is worked on, its test is built quickly (`cargo test --profile quick
  --lib <test>`), with all cores while BAR is closed. What is installed and played is built quickly too. The full
  `release` build is only for a release on GitHub and for the daily run (owner, 2026-12-25: "Make it as fast as possible.
  And we only do the proper release for the GitHub release.").
- **Never test in the middle of trying a new thing.** Owner, 2027-01-01: "can you like make it your rule? not to test in the
  middle of trying new things because obviously you would always revert that" (after "do not make any fucking interim
  measurements, you need to replace it first").
  - Build the new thing whole first: what is taken out has its replacement in, and the parts that need each other are all in.
    Only then is it played, scored or compared.
  - A half-built version always looks worse, and its score says nothing about the finished one. Nothing is reverted or
    dropped on it, and no figure of it is told as a result.
  - Once whole, its games are played to the end and then read: no scores from a series still running.
  - The quick tests that show the code does what was written (compile, the fix's own test) go on as before.
- **Replays, practice games and mutation runs only to answer a question** a real game can't answer sooner.
- **While something compiles or plays, the next fix is written.**
- What was not checked is said plainly, with the commit.

## Worse play: ask why, never just reverse

Owner, 2027-01-02: "you need to always ask yourself why it plays worse not jsut reverse it" (before, the same day: "you cant tell a good
feature discovering underlaying issues from a bad patch... that is your greatest wekness").

- A version that plays worse is a question, not a verdict. Before anything is taken out, the cause is found and written down: which
  decision changed, in which game and minute, what it cost, and what in the code made it.
- First ask whether the change is true and uncovers a fault elsewhere: something that was balanced by the old error. Then that fault is
  the work, and the change stays in the work in progress until both are right.
- Playing the versions between finds which change did it. It does not say why: the why comes from the games' logs and the map.
- A change goes out only when what it claims is shown to be wrong, or when what replaces it is in. "It scored worse" is no reason by itself.
- What plays worse is not installed meanwhile.

## CENTRAL THESIS: every forecast is validated or invalidated

Owner, 2026-12-21: "make forecast validation/invalidation a central thesis in claude.md" (after "hyperfocus on
forecast prevision then fix micro").

- **Every decision is a forecast.** A fight joined, a job picked, a lab's unit, an expansion: each says what it will
  cost, what it will gain and by when. A decision whose forecast is not logged is unfinished.
- **Every forecast is closed against what happened, unit by unit and second by second.** Pair what it said with the
  truth: who fired, who died, what was dealt, when. Counted once per unit-second, never summed over overlapping
  forecasts (sim jx: a plain sum read 6x; per unit-second, 0.37x).
- **A forecast that misses is the first work, before any tuning of what it decides.** Find why, in this order:
  1. **The yardstick.** Check that the truth measures the same quantity. Sim jr's truth logged hits before the flanking
     bonus, and fights read as dealing a third of their forecast.
  2. **The plan carried out.** Did the units do what the forecast assumed? Joined units were marched off by the army's
     form-up at their first shot (sim jx_1, Pawn #2309), a one-brain fault and not a model error.
  3. **The model.** Extend it where it is wrong: walking foes, each gun's aim, fire on the clump. Never add a
     correction term.
- **A forecast invalidated is said plainly**, in chat, commits and PROGRESS.md, with its numbers. Each forecast has its
  closing tool (`join_close.py` for fights, `sim_check` for the economy, `army_close.py` for our labs' fighters,
  `priced`/`misjudged`/`overrated` in the stop gates). A new forecast gets its closing tool and gate in the same step.
- **Micro and strategy are fixed only on a forecast that holds.** A decision tuned on a forecast that is not validated
  is tuned on noise.
- **Before changing a forecast, measure its error both ways, case by case.** Owner, 2026-12-21: "how do improvements
  keep fucking up results?" / "you dont give up, you just work towards completing the picture, right?".
  - Find where it is too hopeful and where too fearful, not only where the losses went. Sim kd: joins lost 266k metal
    to foes they never counted, yet lost 0.36x their forecast overall. Counting every remembered foe at full fire (kh)
    made it 0.28x and won later (12:42 to 17:58).
  - Fix what tells the two sides apart, never a blanket term. Add both sides of what you add: a gun counted also
    moves, dies and shoots one target at a time.
  - A forecast change is a strategy change: every decision reading it moves. It is kept only when more cases land near
    their forecast (`join_close`: within half to twice) and the 4 seeds win no later.
  - A finding that is real is never dropped because one fix of it failed. Revert the fix, keep the finding, and
    complete the picture until the forecast holds.

## ONE BRAIN, ONE DECISION TREE, NO COMPETING

Owner, 2026-12-11: "is there like a centralized decision tree or does every fucking unit decide on its own? how are
you unable to track things???" / "one brain, one decision tree, no competing" / "note that down in claude.md".

- **Every order comes from one decision round over one shared budget**: metal, energy, build power, units, sites, lab
  yards and time. No part decides alone and then clashes with another.
  - Clashes this rule ends:
    - builders picking jobs one by one;
    - labs choosing apart;
    - the tier choice spending what the builders count;
    - a builder parked in a lab's yard while the forecast counts the lab drawing (sim gateT 8:00: 63.7 m/s forecast
      against 29.9 spent).
- **A chain of command** (owner: "DO YOU KNOW THE CONCEPT OF THE CHAIN OF COMMAND????"): command decides the plan and
  gives every unit to one branch (economy, production, army, scouting) with its share; a branch orders only its own
  units; units report up. Never a lock or a bid between peers. Design: [decision-chain.md](docs/wiki/decision-chain.md);
  an order from any part but the unit's commander is refused, never sent (owner: "do you know what happens to
  subordinates who do not obey orders in the army?"); `[ANV-CHAIN] refused` counts the tries, to reach 0.
- A unit never decides for itself. It reports what happened (an event); the round decides what changes and gives the
  orders.
- **HARD RULE: no unit, builder, plant or army part picks its own work. One plan for the whole side gives every unit its
  task, all in one decision.** Owner, 2026-12-14, of "Builders and plants currently pick their own jobs and units
  separately, with no shared plan above them": "make this a hard rule, add a hard gate that triggers game end when units
  decide separately. i already asked you to implement the chain of command and you ignored me all over. this will not
  repeat again".
  - The gate is `apart` (`brain/command.rs`, `tools/stop_gates.py`): an order the plan did not give that unit, or a plan
    that leaves a unit out, is told in memory and real and refuses the install; the game plays on (owner, 2026-12-17:
    "make all the gates non game ending").
  - It is never switched off, narrowed or passed over, also not for a test run. Code that can't pass it is not finished.
- What one branch takes, every other branch sees in the same round. Two choices that need the same resource are
  weighed against each other there, never both carried out.
- Orders of one kind go through one place, for example `Brain::build_order` for every build. A new decider that sends
  orders or commits resources outside the round is a bug.

## Compare with players, never with BARb

Owner, 2026-11-25 / 2026-12-01: "ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB".

- Every comparison is ours against the players who won 1v1 **on the same map** (`runs/replays.db`; all 1v1 winners only
  when the map has none). This holds in reports, chat, spectator notes, PROGRESS.md, commits and every tool (`swing.py`,
  `vs_winners.py --map`, `overview.py`). A tool printing a BARb comparison is a bug.
- BARb is only the opponent: say the result (win or loss, and when). Beating it is a gate, not the measure.
- An army that neither trades nor holds ground costs expansion. Scouting decides between expanding, army and attack.

## Strategy is a coordination of roles

Owner, 2027-01-02: "strategy is a coordination of roles (for example communism 11 minute nuke launch)" / "conditions change, those
roles must be adaptive" / "there already are official roles such as air on Isthmus" / "the economy is never big enough... but you
need to decide well when to go full eco and when to make units".

- A strategy is one aim the whole side works to, each player with its role in it and the time it is due. In the owner's example
  the team pools what it makes ("communism") so that one of them launches a nuke at 11 minutes, while the others hold.
- The roles are BAR's own: front, tech, air, sea (the mod option `mapmetadata_startpos`). A role says what the side gets from that
  player, and by when.
- Roles are adaptive: weighed again when something changes, and never held by a fixed minute or size of economy.

## Scaling the army is build power

Owner, 2027-01-02: "mammoth build time is a little different from sheldons - same problem as with scaling energy is scaling the army" / "do you
know this equation? resource_per_s = cost * buildpower / buildtime" / "note it down everywhere and turn it into a tool".

- A unit is weighed with the time it holds the lab: the metal a second it turns into army at the build power there.
- What the lab lacks is answered with Construction Turrets round it (owner, the same night: "HE IS MISSING CONSRUCTION TURRETS NOT MORE FUCKING LABS"),
  worked out from the income and the equation, never from a fixed count.
- After every game it is read from `tools/army_scale.py`.

## DOCTRINE: their energy first, then their build power

Owner, 2027-01-01: "i need you to set priority 1 to destroyng energy production and priority 2 destruction of build power
(turrets, cons)" / "that will be our doctrine".

- Priority 1 is destroying what makes their energy; priority 2 is their build power: Construction Turrets and constructors.
  Everything else of theirs comes after.
- It holds for every part that picks a target: the attack, hunts, bombers, long guns and each unit's aim.
- After every game, tell what our attacks went for and what fell, in these classes.

## Large issues first; never answer a loss with less

Owner, 2026-12-09, after 18 losses in a row: "large issues like this were never addressed, only small details".

- After every game, rank the faults by metal lost and work the largest first. Read them from the deep capture: metal
  in against metal killed per kind, who killed what of ours, what our units shot at. Report the open large faults by
  size.
- Close every forecast with what happened, by pairing: what each kind of ours did against each kind of theirs
  (`Brain::did`), weighed over what they field now.
- What beats us is answered with more, or with what kills it (`post_need`, the lab turning to it). Never with a lower
  save, value or stance.
- When the capture contradicts a claim of mine, correct it to the owner in plain words.

## Read the live page's API

Owner, 2026-12-08: "always use the web user interface api to also investigate what might be wrong with gameplay".

- Investigate every game through `http://localhost:8790/api?run=<run>`:
  - `/api/flags` (read first; an unexplained flag is the first work);
  - `/api/view/<key>[?at=m:ss]`;
  - `/api/text/<tool>`;
  - `/api/log/<TAG>`.

  Without the server: `python -I tools/stances.py <run>`.
- The page and the API are both drawn from `data()` in `tools/live.py` and are never stale against each other. Anything
  new on the page is in the API, the labels and the README in the same step. A pattern on the page that no flag names
  becomes a flag.
- One page per run holds all the work on it: our notes, the spectator's, every `[ANV-*]` log and every tool's output
  (`overview.py`, run by swing.py). A new per-game tool joins `overview.py` in the same step.

## Lean and event-based: a basic requirement

Owner, 2026-12-02..10: "anything that grows without limit is unacceptable" / "event-based wherever possible" / "1 walk
per 10 frames max" / "NOTHING EVER UNDER 1 PER FRAME" / "NOT MORE THAN 250 WHATEVER PER SECOND".

- A change that breaks these rates is not done. `perf_check` fails on any of them:
  - one engine walk per 10 frames, all askers together (`WALK_FRAMES`);
  - no part 390 times a game minute or more (`PART_MAX`; owner, 2026-12-22: "you are not allowed to call anything 390 times a minute, your gates should tell you that");
  - at most 35,000 calls a game minute all together (`ALL_MAX`; owner, 2026-12-15: "move it form 18000 to 35000").
  - questions, our own look-ups and the engine's alike, in at most one frame of any 30 (`cause::ASK_FRAMES`, `[ANV-ASKING]`,
    the gate `asking`; owner, 2026-12-24: "did you already make it illegal to send questions every frame??? do that now,1
    per 30 max gate").

  An event's work is spread over slots, never done all in its frame.
- **Event-based.** Re-decide when an event says an input changed, or on a named change. Never on a timer, and never
  "to be safe".
- **Search, don't sweep**: find a winning size by halving.
- **Scale with what changed, never with what exists.** Cached work is still work. Every cache and list is bounded by
  what is in use.
- **Querytardation** (asking or deciding again what nothing changed) and **querytardation creep** (code bringing it
  back) are bugs. Every repeat names what changed. They are caught by `perf_check`, `decide --check` and the
  `[ANV-PLAN] stale` reasons.
- Count before you build. A fixed fact is read once. A new decision states its engine questions; `decide --check`
  prints them as `[ANV-ASK]`.
- No frame over 33 ms. Both gate tapes pass in the daily run: `python -I tools/perf_check.py runs/v1a42/g00:0 --to
  21:00` and `runs/g8v8b/g00:0 --to 22:00`.
- No frame cap: long work shows as what it is. Work is spread by count, never by the clock.
- Read every real game's `[ANV-TIME] jobs` against the same rates; a breach is fixed before the next game.
- Record a new gate tape, unasked, whenever one can't judge the code. Note it in PROGRESS.md.

## Keep the model lean

Owner, 2026-12-28: "so youre introducing bugs due to complexity of your game understanding" / "or complexity of the model" /
"can you add to claude.md to keep it lean?".

- **One question, one number.** A decision reads one quantity a player would name ("when does the energy run out?"), not
  several terms that each patch one bad game.
- **A fix replaces, it doesn't add.** Before a term, flag or special case goes in, look for the ones it makes unnecessary and
  take them out in the same step. A second correction to the same price means the price is worked out anew.
- **A rule lives in one place.** What two parts need is one function both call.
- **Simpler wins a tie.** Of two versions that play alike, the one with less code is kept.
- The lines removed and added are told in chat and in the commit with every change to a decision.

## One function, one version

Owner, 2027-01-02: "can you add a rule in claude.md to only keep one fucking iteration of a function?" (after "again you keep changing
these formulas every other game, isnt there one central point where these caluclations are made?" and "27? disgusting amount of upkeep").
That day "how much metal is free" had five sums, three of them with the same mistake, and a building's size was worked out in over 50 places.

- **Every question has one function that answers it, and everybody calls that one.** Before a sum is written, the function that
  answers it is looked for (`tools/same_sum.py`, a search by what is asked); only where there is none is one written.
- **A mistake in a sum is mended in its one function.** Where it turns out to stand in several places, they are made one first, in the
  same step, and never mended one by one.
- **The old version goes when the new one comes.** No second version is kept beside it: not under another name, not for one caller, not
  "for now". Git keeps the old one.
- **Making them one changes no decision:** a recorded game replayed before and after (`decide`) decides the same, or what differs is told.
- **Gate:** `tools/same_sum.txt` holds how many copies there are; it only goes down (`tool_tests.py CopiesOnlyGetFewer`, daily in
  `gate.py`). What it can't see, one question answered by two different formulas, is looked for whenever a formula is touched.

## Only a few actions, every one of them seen

Owner, 2026-12-13: "we need only a few actions so we can see and notice all of them and optimize them".

- Anarvā takes only a few actions, so each one can be seen, noticed and optimized.

## The question layer and the decision tape are ours

Both were written with the Rust core (71aa2a5); every query fault in them is ours. They are documented in the README
(*Engine questions*, *The decision replay*) and in [engine-questions.md](docs/wiki/engine-questions.md), updated with
any change.

- Every fact has a named reason to be asked again:
  - never: defs, the ground, a wreck's def;
  - an engine event: `forget_econ`, `forget_unit`;
  - a building landing near it: `ground_seen`, `forget_ground`;
  - moving state read each update.

  A repeat without a reason is a bug. A new reason is measured first.
- In the daily run: `decide <game> --check` (`[ANV-ASK]`, `[ANV-ASK-AGAIN]`) and `perf_check`.

## Tracing is kept detailed and thorough, without gaps

Owner, 2026-12-24: "mark in claude.md that tracing must be kept detailed and thorough without gaps" (after "improve
tracing significantly").

- Every question is traced, our own look-ups and the engine's alike: how many times, how many were repeats, its worst
  minute, the line that asked, the chain of parts it was asked in and the event it was asked for.
- A gap is a bug, fixed when it is found: a question not counted, an asker shown as nobody (`@-`), a helper named in
  place of its caller, a distance measured by hand past the count.
- New or changed code that asks something is traced in the same step. A cut never lowers a count by hiding what is asked.
- What the tracing can't see yet is said wherever its numbers are given.

## Observation is continuous and of high quality, without gaps

Owner, 2026-12-26: "can you add to claude.md that we need continuous high quality observation and fill gaps in it" (after "im
taken aback how bad the spectator reporting is, i always have to draw my own conclusions and come back at you").

- **Continuous:** every real game is watched from its first minute to its last, while it is played, not only counted up at its
  end. No two minutes pass without a look at the map (`tools/watch.py`, also on a running game), and no fight goes untold.
- **High quality:** the true places, orders and deaths of both sides are watched, never only what our own logs believed. Each
  thing seen is followed to its cause, and ends in a conclusion the owner needn't draw.
- **A gap is a bug, filled when it is found:** anything a person watching would see and the tools or the report miss (first of all
  what the owner had to point out) goes into the recorder (`tools/harness`), `watch.py` and the report's form in the same step,
  with its test. What still can't be seen is said in *Sight gaps*, and is the next to be filled.

## Document everything

Owner, 2026-12-24: "document everything and note down in claude.md to document everything" (after "DOCUMENT ALL").

- Everything found, tried, decided, measured or disproved is written down in the same step, in the repo, not only in chat
  or in a commit message:
  - what was done and why, with its numbers before and after;
  - what failed and what was disproved, so it isn't tried again;
  - what is known to be missing or not measured yet;
  - the owner's words behind it.
- Where: results in [PROGRESS.md](PROGRESS.md); how a part works in its wiki page (`docs/wiki/`); tools, gates and log
  lines in the README and [logs.md](docs/wiki/logs.md); what players do in [REPLAYS.md](REPLAYS.md); gameplay remarks in
  issue 156.
- Work on a branch is documented too, before the next step begins, and says that it is not installed.
- A step without its documentation is not finished. A page that describes what no longer exists is fixed or deleted on
  sight.

## Every part of the decision tree has a comment

Owner, 2026-12-10: "EVERY PART OF THE DECISION TREE MUST HAVE A COMMENT OTHERWISE YOU WILL RUN IN CIRCLES" / "FIX ANY
MISLEADING OR OVERCAME COMMENTS".

- Every Brain function, and every decision in it, says what it decides, from what, and why, citing the game that showed
  it. A decision's comment changes with the decision.
- Fix or delete, on sight, any comment that:
  - sits above the wrong function;
  - describes changed code;
  - cites a reason a later game disproved;
  - says what the code doesn't do.
- Gated by `tools/comment_gate.py`, in `gate.py`.

## Every part feeds back; nothing stale

Owner, 2026-12-03: "EVERY PART OF THE SYSTEM MUST FEED BACK INTO THE RELEVANT PARTS, LEAVING NOTHING STALE".

- A change to any part updates, in the same step, everything that reads or describes it:
  - the consuming code;
  - the tools that parse it (`overview`, `check_game`, `vs_winners`, `swing`, `e2e`, `decide`);
  - the models;
  - README, wiki, PROGRESS.md, SCRIPT_SIGHT.md, AUDIT.md.
- Every analysis tool has its README section (*Tools*). A per-game tool also goes in `overview.py`.

## Simulate in memory first

Owner, 2026-12-03 / 12-07: "YOU MUST SIMULATE IT ... OR PLAY AGAINST YOURSELF" / "0.6s per 60 minutes" / "you can run
a real game whenever you need one".

**Perfect in memory, then make the real game match it. Always, in this order.** Owner, 2026-12-14: "good approach. make
sure you always follow this - make it perfect in memory, then fix real game code to match the memory approach".

**Every version is played at least 4 times before it is judged** (owner, 2026-12-17: "yes you should play one version at least 4 times, set it in stone"). No version is kept, taken out or compared on fewer than 4 games, in memory or real; compared versions play the same seeds. One seed moves everything after it (od63 seed 9: their income ahead by 15:00, before the change could act).

1. **Make it perfect in memory.** Play each version's games in memory and measure them side by side, against the best
   version so far and the same-map winners. When a change makes play worse, replay the saved versions to find which one
   did it, and fix or undo that one. Never stack another fix on top of a guess.
2. **Then fix the real game's code to match.** Where a real game plays differently from memory, find the difference and
   fix the code that runs in the real game until it plays as it did in memory.

- Changes are worked out in memory first. The real Brain plays behind the world model (`core-rs/src/play.rs`,
  `examples/play.rs`), with the static facts taken from a tape.
- The bar is a 60-minute game, both teams, in 0.6 s. Every simulated game leaves an infolog under `runs/sim/<name>/g00`,
  which the tools read unchanged.
- Check the world against the truth (`sim_check`; the `[HARNESS]` truth lines). Extend the model where it is wrong;
  never tune the AI to the model's error. List what is unmodelled in the README and SCRIPT_SIGHT.md.
- A real game is played when it answers what memory can't (§ Real games).
- Every finding goes back everywhere in the same step: `sim.rs`, the estimators, the Brain, the tools, the docs.

## Fight the attacks that decided top players' games: a routine

Owner, 2026-12-22: "play a few games against players - pick up at different times of best player top player replays and
go from there" / "use pupeteer to replay specific user attacks and advances that decided the game and try to fight
them" / "make this a routine, note it down in claude.md".

- Done routinely, not once: take the best players' 1v1 replays, find the attacks and advances that decided each game,
  and have Anarvā fight them.
- The puppeteer (`tools/puppet.py`) gives both players' recorded orders up to shortly before the attack. Then Anarvā
  takes the defender's side, and the attacker's recorded orders go on. Pick up at different times: early raids, the
  middle game, the last push.
- First check the position against the record at the handover: units, extractors, stores. One that has drifted from the
  record proves nothing about that attack.
- Measure against the player who stood there: metal lost and killed in the same seconds, extractors and Commander kept.
- A recorded attacker doesn't answer what we do. Judge the attack itself, and never call it a win against that player.
- An attack that beats us is traced and fixed like any other large fault, with its test, and is fought again.

## Work ethic

Owner, 2026-11-24: "FOCUS ON IMPROVEMENTS AND AFTER YOU HAVE REACHED A REASONABLE JUSTIFIABLE IMPROVEMENT ONLY THEN YOU
CAN TEST".

- **Fix what a strong player would call obviously wrong, first.** Every owner remark is a bug, worked at once.
- **Tests confirm reasoned improvements; they are not progress.** Judge a change first by its mechanism in the logs,
  and by results only for large effects.
- **Every failure fixed gets a test, in the same step, so it can't creep back.** Owner, 2026-12-22: "can you add a test
  so this failure doesnt creep back in? you should add a rule to alway sdo that".
  - The test is run on the code without the fix and must fail there; a test never seen failing proves nothing. Say both
    results in chat and in the commit.
  - It also holds the opposite case, so the fix can't be overdone (walks read straight over open ground, and still round
    a cliff: `walk_tests` in `ground.rs`).
  - It is run alone with its fix, and daily in `gate.py`: a `#[test]` in `core-rs` where the code can be asked directly, else a gate over the game's log.
    A test nothing runs is no test.
  - A fix without its test is not finished and is not committed.
- **Design interdependent parts as one.** The opening changed one term at a time broke itself eleven times.
- **Trust no inherited code.** Read what actually decides before adding on top of it.
- **Know every unit from its facts, decided live.** No counter table, from BARb or from replays (owner: "stop
  suggesting static rules").
- **Replays give the reason; the AI gets the decision.** Never copy a number, layout, timing or order.
- **Every rule is suspect, your own too.** No literal thresholds, priority bands, rotations or cutoffs: derive the
  choice from value.
- **Cover script blindness when you meet it.** Expose the fact (`game.rs`, `defs.rs`), record it in
  [SCRIPT_SIGHT.md](SCRIPT_SIGHT.md), and log every decision's inputs.
- **Don't ask the owner** what the issues, remarks and replays already say.

## Tests, gates, the goal and the loop follow the results

Owner, 2026-12-23: "add to claude.md to add tests and gates and edit the existing ones and the goal and the loop based on
results and your needs".

- After every result (a real game, a batch, a gate run, a measurement), ask what would have caught its largest fault
  sooner. Then, in the same step and unasked:
  - **add** the test or gate that was missing;
  - **edit** an existing one that missed the fault, fired on something else, or wastes time;
  - **rewrite the goal** when the results show it aims at the wrong thing or is reached: what is worked on now, and the
    check that says it is done;
  - **rewrite the loop**: what each round checks, what it waits for and how long, to fit the work in progress.
- Each edit is told in chat: what it was, what it is now, and the result behind it.
- An edit makes the check truer, never easier: a limit is not loosened and a goal is not lowered because we fail it. The
  owner's own requests stay in the goal until they are done or the owner drops them.

## 1. Every strategic claim is verified against replays

- **Replay view first** (owner: "mark in md that you always need to do a replay view").
  - Lay out a winner's game building by building for the phase: time, builder and distance from the start, plus the
    per-minute economy.
  - Lay ours beside it. Aggregates come after, never instead.
- **No claim without a replay.** Cite it in code, docs, commits and chat: id, map, format, players and minute, or the
  aggregate and the set it ran on.
- **Keep the library broad and the categories emergent.** Cluster player-games by measured features
  ([REPLAYS.md](REPLAYS.md)). A finding holds only for the cluster that shows it.
- The analyzer runs until every replay is in `runs/replays.db` (`tools/replay_db.py run`).
  - Tools: `fetch_replays`, `run_replay`, `analyze_replays`, `analyze_comm`, `replay_view` (deep capture).
  - Our games: `game_view.py capture <run>`, then `blind` and `timeline`.
- **Keep the tooling current and extend it unasked.** Never guess past a blind spot: build the tool first. Nothing is
  left unmodelled, and every change gets feedback before a game.

## 2. No random numbers and no constants: every decision is computed

- A decision is a live comparison of value: metal-equivalent over the horizon, less risk. It comes from measured state,
  unit facts or replay evidence.
- Allowed:
  - game and physics facts, unit conversions and division guards;
  - system-wide constants that set how work is spread, not what is decided. They are measured, with the measurement
    written beside them (owner, 2026-12-02).
- Not allowed:
  - randomness, dice and probabilities used as choice;
  - fixed minutes, incomes or ratios;
  - caps, fudge factors, hand weights, magic distances, BARb curves.
- Equals are chosen by a systematic rule (best value, least travel, largest deficit).
- [AUDIT.md](AUDIT.md) lists every constant left. It only shrinks; new code adding one is a bug.

## 3. Everything is measured

### The economy model

Owner, 2026-11-30: "wouldn't a model be more efficient?".

- The future is computed by `sim::State::run` (`brain/sim.rs`), filled by `Brain::sim_state`:
  - jobs draw from arrival;
  - a shortage is shared in whole steps, in turns (Recoil `AddBuildPower`);
  - upkeep is cut by its share;
  - producers and labs start on finish;
  - converters run above `mmLevel`.
- `[ANV-SIM]` logs the forecast and the measured draw every 5 s. Check any forecast change offline with
  `cargo run --release --example sim_check -- ../runs/<run>/g00` before a game.
- When a forecast is wrong, extend the model and its log line. Never add a correction term.

### The gates

Owner, 2026-12-09/10: "instructions generally dont help, only retroactive gates" / "LIST ALL THE GATES IN THE FUCKING
README" / "EACH ONE OF THEM STOPS THE GAME" / "YOU WILL NOT HARDCODE ANY OF THESE DECISIONS YOU WILL SIMPLY JUST FIND OUT
WHY".

- **Every gate's number stands 20% looser than first set, once** (owner, 2026-12-14: "you are allowed to losen all gates by
  20%"); the README has the numbers in force. How a gate counts is unchanged, and the yes/no gates have none.
- Every gate is in the README (*Every gate*). A failure no gate names becomes a gate in the same step. Gates are
  generic: no kind, no subsystem where avoidable. Never weaken one without the owner's word.
- **Gates and tools are reworked whenever needed** (owner, 2026-12-23: "optimize gates and rework tools and gates whenever
  needed"): one that wastes time, hides a failure or measures the wrong thing. Each rework is told plainly, with its test;
  a limit is not loosened because the code fails it.
- **`python -I tools/gate.py` runs about once a day** (*Fast prototyping*; an install does not wait for its pass: *Real games*). It runs all of these and tells every failure in one run (a step is
  skipped only when the build or game it reads failed; any failure means no stamp):
  1. the comment gate;
  2. the tests (`cargo test` and `tools/tool_tests.py`: no fixed failure is back);
  3. the calls gate (`tools/calls_gate.py`: nothing 390 times a game minute, inner questions too, on a late game);
  4. the build;
  5. the 36-minute in-memory game;
  6. every gate on that game in one report, each fault once (`tools/gates.py`, any run: `python -I tools/gates.py
     runs/<run>`): the stop gates, the decision gate, its ratchet (`tools/gate_baseline.json`), the issues' gates;
  7. `perf_check` on both tapes;
  8. a 28-minute 4v4 at normal speed in the real engine, with the installed version (`tools/speed1.py`; owner, 2026-12-30: "you need
     to add a normal speed game to your testing pipeline with these tests"): a frozen brain shows only there. Also run after any
     change to how a seat shares its time with the engine (`seat.rs`).

  It stamps on a pass; `install.ps1` refuses without the stamp, except with `-Latest` (*Real games*).
- **The decision gate** (`tools/decision_gate.py`) runs on every sim before install and on every real game. A decision
  made is carried out: value says where, never whether.
- **The decision rate**: orders against engine events, per minute (`[ANV-RATE]`). Over 1 per event refuses; over 1 per
  50 is a warning.
- **The stop gates** (`tools/stop_gates.py`): each one alone refuses the install. None ends a game, real or in memory: each
  failure is told once and the game plays on (owner, 2026-12-17: "make all the gates non game ending"). What each fires
  on is the README's list (*Every gate*), with the owner's words; as first written here:
  [rules-history.md](docs/wiki/rules-history.md) (*The stop gates as listed until 2026-12-23*). What they hold us to:
  - **Opening:** three other buildings before a fourth extractor; radar by 3:36; the commander boosts the first
    constructor; no energy stall; no metal thrown away.
  - **Labs:** T2 by 30:00, T3 by 54:00; no second lab of one kind before 32:00; none eaten or bought again beyond what
    the same-map winners do.
  - **Command:** every unit's order comes from the side's one plan and its commander (`insub`, `apart`); none is made and
    never sent, sent again where it was refused, given against its own forecast, or undone within its horizon.
  - **Forecasts:** a builder's death or a fight priced wrong (`priced`, `misjudged`, `overrated`, `unclosed`); walks timed
    over the ground (`line`); a real game outside its own memory games (`diverge`).
  - **Army, against the same-map winners:** its size by class, its trade, raids met and in time, no unit dying alone while
    the army outweighs theirs, no kind paid for many times with none of it killed.
  - **Repair:** a damaged unit may be pulled back to be repaired, when that is worth more than its fight (owner, 2026-12-26:
    "allow pulling back units for repair"). It is no flight: it goes to a repairer and comes back.
  - **Builders:** none runs from foes, except to the nearest cover it reaches alive; nothing that can stand anywhere is
    put where it is shot down.
  - **Churn:** any game minute over the leanness limits (`lean`); any fault that comes back (`recurring`).

- **Every failure is compared with a real player** (owner: "OR YOU ARE FIRED"). `stop_gates.py` prints the same-map
  winners up to the same second, and the report to the owner carries it.
- Also gated:
  - every GitHub issue (`tools/issue_gates.py`);
  - scouting and radar coverage (`[ANV-COVER]`);
  - care of what we own (`[ANV-CARE]`: extractors, passive, repair, idle, wrecks, stall);
  - broken concepts (`concept`, which feeds itself through `runs/concept_book.json`; the longest-standing faults are
    worked first, with the largest by metal);
  - every game against [CHECKLIST.md](CHECKLIST.md) (`tools/check_game.py`).

### Real games

- **One game at a time** (`--games 1 --par 1`). Report each result as it comes in.
- **Every game has a spectator and is played to its end** through `tools/swing.py`. The spectator writes
  `docs/spectator/<run>.md`, opening with its conclusions, drawn from looking at the map (PROCESS.md, *The spectator's
  report*; `tools/watch.py`; owner, 2026-12-26), including a *Sight gaps* section: what a player would see that we lacked is script
  blindness. The stop gates never end a game; `--stop` is used only when the owner asks.
- **swing.py marks the swing**: behind the same-map winners on both metal income and army, two minutes running. The
  game plays on past it.
- **5 games per change**, one at a time, each with its spectator. Stop the batch early if the mechanism doesn't act in
  the first. End the batch with `vs_winners.py`, and target the top gap.
- **BARb hard_aggressive's bonus starts at +0% and rises by 1% at a time** (owner, 2026-12-30: "lets not make the bonus +100 directly,
  make it +0 and after you reliably beat barb +0 in all scenarios then you start adding by +1"; it replaces the +100% of the night
  before). The step in force is in `tools/bonus.txt`; every game takes it by itself. It goes up only when BARb is beaten reliably at it
  in all scenarios. The bonus is told with every result, and results at different bonuses are never compared.
- **The real games take turns between 4v4 and 1v1**, both against BARb hard_aggressive at that bonus (owner, 2026-12-30: "in both 4v4 and
  1v1 (rotate it)").
- **All three factions are played** (owner, 2026-12-23: "you should start playing cortex and legion too"): the batch's
  games take turns as Armada, Cortex and Legion. The sides are always named (`--side0`, `--side1`), never Random, and a
  result is told with its map and faction. Versions are compared on the same map and sides.
- **The latest version is always installed** (owner, 2026-12-23, asked whether main may go in though it failed 8 steps of
  the gate: "always install the latest version for fucks sake"): each finished step on main goes in without asking,
  `tools/install.ps1 -Latest` where the gate has not stamped it. The gate still runs, its failures are told and fixed.
- **One install only, `Anarva`**: from committed code, never while BAR holds the DLL, verified with a short headless game.
- **Every game keeps its commit.** swing.py refuses uncommitted `core-rs`, writes `runs/<run>/code.json`, and tags and
  pushes `win-<run>` for a win. A change that loses where a tag won is set against the tag's code first.
- **Every game leaves its full record** (demo, infolog, deep capture).
  - Stop a game through `LuaUI/STOP`.
  - A game hung before frame 0: check the infolog's clock, then kill its `spring-headless.exe` by PID, without asking.
    Never the owner's BAR.
- Results go into [PROGRESS.md](PROGRESS.md). A release is tagged only when Anarvā wins its 1v1s against BARb hard.

## 4. Collaboration

- Vritrasura108 works through GitHub issues: check them after every batch and answer there.
- **Our own work goes on main only, committed and pushed as each step is finished** (owner, 2026-12-23: "you stopped
  commiting to github and failed the main-only rule"). No side branch of ours.
- Collaborators use branches and PRs; main is the measured baseline.
