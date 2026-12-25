# Rules: the full text and history

CLAUDE.md as it stood on 2026-12-11, before it was shortened (owner: "optimize that file it is too big"). CLAUDE.md keeps every rule; this keeps every game, figure and quote behind them.


These are the owner's standing rules. They apply to every change, every claim and every comment. Each rule keeps the
owner's words and the game that showed it; a rule is never dropped or weakened without the owner's word.

### PRIORITY 1: Think like the player

Owner, 2026-11-25: "you have to think like the player does ... make it priority n1", after Anarvā was being
compared with top players while it could not even pick its starting location.

- **Every decision a player makes is a decision Anarvā makes, the way a player makes it.** Start location, faction,
  lab, first builds, scouting, what to build, where to fight. A decision Anarvā doesn't make, or that is still a
  BARb default, a fixed rule or a harness setting, is the first thing to fix.
- **Before comparing with players, play under their conditions.** Same start rules (choose in game), the start
  boxes they had, the maps they play 1v1 on, the same game setup. A comparison under different conditions measures
  the setup, not Anarvā; don't report it as a gap.
- **Ask what the player sees and why they act.** From the replays: what situation the player was in, what they
  wanted, what it bought them. Then make Anarvā see the same and decide from it (no constants, no tables, values
  from the live game: §2).
- **Follow the process in [PROCESS.md](../../PROCESS.md)** every time (owner: "build a process"): 1. decisions;
  2. conditions; 3. ranked gaps; 4. reason from replays; 5. decision; 6. verify.

### ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB

Owner, 2026-11-25: "WHY ARENT YOU COMPARING YOURSELF TO THE BEST PLAYERS BUT A FUCKING BARB"; 2026-12-01: "COMPARE
YOURSELF TO PLAYERS NOT TO FUCKING BARB ... YOU WILL ALWAYS DO THAT ... NEVER AGAINST FUCKING BARB" / "WRITE TO
CLAUDE.MD : ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB".

- Every comparison is ours against the players who won 1v1 **on the same map** (`runs/replays.db`; all 1v1 winners only
  when the map has none): reports, chat, spectator notes, issues, PROGRESS.md, commit messages, every tool
  (`tools/swing.py`, `tools/vs_winners.py --map`, `tools/overview.py`). Judge a change by our curves (income,
  extractors, energy, army use, build order by minute) against theirs.
- BARb is only the opponent. Say the result (win/loss, when), never "behind/ahead of BARb", never BARb's curve as the
  measure. Its numbers appear only as the situation we faced. Beating BARb is a gate, not the measure.
- A spectator brief says this too; a tool that still prints a BARb comparison is a bug, fixed at once.
- An army that neither trades nor holds ground is an expansion opportunity cost, and scouting decides between
  expanding, army and attack.

### LARGE ISSUES FIRST, AND NEVER ANSWER A LOSS WITH LESS

Owner, 2026-12-09, after v1a34 (18 real losses in a row): "large issues like this were never addressed, only small
details that had zero impact and the project was not moving anywhere" / "how did you have blitz vs t2" / "so you are
going to allow yourself be infinitely bullied by a better micromanaged unit because you will consider it valuable and be
even more passive?" / "save the rule to md too".

- **After every game, rank the faults by metal lost and work the largest first.** From the deep capture: metal in
  against metal killed per kind, who killed what of ours, what our units shot at. A detail waits while a whole-game
  fault stands (v1a34: 39 Pawns made into Sumos, Arbiters and Sheldons; 4,001 posts that killed 4 of 31 Fiends; half the
  army at posts of 1-3). The report to the owner lists the large faults still open, by size.
- **Every forecast is closed with what happened in this game, by pairing.** What a kind of ours did is kept against
  each kind of theirs (`Brain::did`), and weighed over what they field now; summed over all their kinds it is wrong (the
  Pawn's Grunt kills read it as the best unit against Sumos).
- **What beats us is answered with more, or with what kills it, never with less.** A raider or unit that wins against
  our answer makes the next answer bigger (`post_need`) and turns the lab to the kinds that hurt it. Lowering a save, a
  value or a stance because we lost is reverse thinking: it leaves the better-handled unit alone and makes us passive.
- **A claim of mine the capture contradicts is corrected to the owner in plain words**, in the same report.

### ALWAYS READ THE LIVE PAGE'S API TO FIND WHAT IS WRONG

Owner, 2026-12-08: "everything that is displayed on the web interface should be available through some api so you can
read it because obviously you need guidance" / "always use the web user interface api to also investigate what might be
wrong with gameplay".

- Every game is investigated through the live page's API, not only the logs: `http://localhost:8790/api?run=<run>` lists
  everything; `/api/flags` is what is wrong (against the truth and the same-map winners); `/api/view/<key>[?at=m:ss]` is
  any view of the page (stances, topics, tiers, pts...); `/api/text/<tool>` any overview tool; `/api/log/<TAG>` one
  subsystem's lines. Without the server: `python -I tools/stances.py <run>` prints the flags and the decision tree.
- Read `/api/flags` and the views before choosing the next change; a flag left unexplained is the first thing to work.
- Everything new on the page is reachable through the API in the same step, and a pattern seen on the page that the
  flags don't name becomes a flag.
- **The API and the page are never stale against each other** (owner, 2026-12-08: "make sure that api is never stale and
  always corresponds to the web interface and vice versa"). Both are drawn from the same `data()` in `tools/live.py`:
  every chart, table and lane has its key under `/api/view`, every `/api` route shows on the page, and a field whose
  meaning or unit changes (v1a14: the army's `ours=`/`enemy=` are strength, not metal; flags built on them were wrong)
  changes in both, in their labels and in the README section, in the same step.
- **One page per run holds all the work done on it** (owner, 2026-12-01: "all work done on a replay should be in that
  page as an overview, every subsystem logged, every tool used, a complete overview of a run"): the live page
  (`tools/live.py`, http://localhost:8790/?run=<run>) shows our notes (PROGRESS.md) and the spectator's, every `[ANV-*]`
  subsystem log (silent ones too) and every tool's output (`tools/overview.py <run>`, run by swing.py after each game).
  A new per-game tool or analysis goes into `overview.py`'s steps in the same step.

### LEAN AND EVENT-BASED: A BASIC REQUIREMENT

Owner, 2026-12-02: "you thought we are developing in vacuum or a supercomputer?" / "idk why you have to requery ANYTHING
more than once" / "anything that grows without limit is unacceptable"; 2026-12-08: "are you still keeping leanness? no
more 15k updates per frame?" / "nothing is allowed to run 13k a minute" / "keep leanness in claude.md as a basic
requirement" / "event-based wherever possible".

- **Leanness is a requirement of every change, not an optimisation done later.** A change that breaks the rates below
  is not done, however well it plays. The AI runs beside the game on an ordinary PC, and a player reads the map once.
- **Hard rates, gated** (owner, 2026-12-10: "1 walk per 10 frames max" / "NOTHING EVER UNDER 1 PER FRAME" / "NOT
  MORE THAN 250 WHATEVER PER SECOND"; a second is 30 frames):
  - one engine walk per 10 frames at most, all askers together (`engine_walk`, `WALK_FRAMES`): a walk refused waits
    for the next slot, and the work it was for resumes there;
  - no part runs 390 times a game minute (`PART_MAX`; owner, 2026-12-22: "you are not allowed to call anything 390
    times a minute, your gates should tell you that"; before it once a frame, 1,800, then 2,160). The older ceiling
    `CALLS_MAX` (13,000, then 15,600) is gone: whatever reached it fails at 390 (owner, 2026-12-22: "idk about the 15k
    limit use your best judgement");
  - all parts together at most 250 calls a game second (`ALL_MAX`, 15,000 a minute); 18,000 after the 20% of
    2026-12-14; 35,000 a minute from 2026-12-15 ("move it form 18000 to 35000").
  `perf_check` fails on any of them. An event's work is spread over slots, never done all in its frame (g8v8b: 26
  walks at one base move, 151 ms). A count that high is work done again for what nothing changed, or done per item
  where one decision covers them.
- **Event-based wherever possible.** A decision is taken again when an event says its inputs changed: a unit created,
  finished, idle, damaged or destroyed, an enemy entering or leaving sight or radar, an order done, a building landing
  near a path. It is not taken again because a timer fired. Where no event exists, re-decide only on a named change
  (the target moved farther than one tick's walk, the count of members changed). Never "every look, to be safe".
- **Search, don't sweep.** A size or count that wins is found by halving (the raid party, the hunt), never by trying
  every count from one up.
- **Scale like the players do** (owner, 2026-12-02: "there are 128*128 matches sometimes and it still works.. not one
  fucking querytard among those players"). A decision's work grows with what changed (a building done, a raid seen, a
  spot lost), never with what exists (all jobs × all jobs, every spot every pick). Cached work is still work: 16,799
  cached walks cost 16 ms on one frame (vfy280 1:00, the order sequencing's pairwise walks). Every cache and list is
  bounded by what is in use: nothing grows with the game's length.
- **Querytardation and querytardation creep** (owner, 2026-12-04: "remove querytardation such as that ours re-searches
  the full order on every look", "note the term querytardation ... and the term \"querytardation creep\"").
  *Querytardation*: asking, searching or deciding again what nothing has changed: a requery with no reason to have
  moved, a plan thrown away and searched afresh when the game did what that plan forecast (self06: an energy store
  crossing empty made a constructor search again four times, 2-15 s each, changing job each time). A decision tree
  keeps its branch until something happens that it did not expect. *Querytardation creep*: new code or a new trigger
  bringing it back, one harmless-looking "weigh it again, to be safe" at a time. Both are bugs: every repeat names what
  changed, and `perf_check` / `decide --check` / the `[ANV-PLAN] stale` reasons are where it is caught.
- **Count before you build.** A fixed fact (a def, the ground, the map) is read once and kept; a changing fact is asked
  again only when it can have changed. A new decision states its engine questions per call and per minute:
  `decide <game> --check` prints them (`[ANV-ASK]`: questions a minute, those asked again for the answer they had, the
  units in use), and `perf_check` fails on any fixed fact asked twice or on questions a unit in use above the first
  half's busiest minutes (the same for questions asked again).
- **No frame over 33 ms** (owner, 2026-12-02: "after you resolve it we need a performance test so it never crawls
  back"). Before every install, both gate tapes must PASS:
  `python -I tools/perf_check.py runs/v1a42/g00:0 --to 21:00` and `runs/g8v8b/g00:0 --to 22:00`.
  - v1a42 is a 21:23 real 1v1, recorded 2026-12-09 by ed74505, the owner's choice of 2026-12-10. Minutes 21-41 are
    unchecked until a longer real game replaces it.
  - g8v8b, the 8v8, was added 2026-12-10 after the 1v1 tape passed while g8v8b crawled live (owner: "you dont mind
    that the \"running\" game is completely fucked? despite your stupid smartass perf gate").
  - Earlier tapes, retired as the code outgrew them: v1a04, v2a03, vs109, vs108, vs107, vs106, vs104, vs102-103. PROGRESS.md
    has each one's history.
- **No frame cap** (owner, 2026-12-04: "remove the frame cap" / "it hides issues"). The cap (`FRAME_MS`/`LOOK_MS` in
  `Budget::take`, the army's share) was removed: a pick cut at its share began again and hid the waste it caused (sim
  q18, 18:00: 1,558 job searches begun, 18 finished; without the cap, 38). Work that runs long shows in `perf_check`
  and `[ANV-TIME]` as what it is, and is fixed by bounding the decision by what changed, never by spreading it over
  frames. Work is spread over frames by count (a share of the last update's), never by the clock: the same game decides
  the same on any machine (owner: "i think the catch up actually ruins your entire decision tree").
- **Checked on the real game too, not only on the gate tapes.** Every real game's `[ANV-TIME] jobs` lines are read
  against the same rates (v1a12, 17:00: `hunt.force` 14,239 a minute while the v1a04 gate tape passed: that tape never
  met an army of 38 at home against theirs). A breach found in a game is fixed before the next game.
- **Record a new gate tape whenever necessary** (owner, 2026-12-04: "so play a ffresh real game if need be ffs" /
  "record a new tape whenever necessary, note it down"). When a gate tape can't judge the current code (its replay
  leaves the recorded game, it is lost, it lacks `T` lines or the read-once heightmap, or it lacks what the change
  asks), install the current code and play one real game with a spectator to record it, without asking. Note each new
  gate tape in PROGRESS.md and point the command above at it.

### THE QUESTION LAYER AND THE DECISION TAPE ARE OURS

They were written with the Rust core (71aa2a5, 2026-12-01); nothing in them comes from BARb. Every query fault in them
is ours to own; don't blame inherited code. Both are documented in [models.md](models.md) (*The
decision replay*) and [engine-questions.md](engine-questions.md) (the rule table, the checks). A
change to either updates that section in the same step.

- **Every fact has a named reason to be asked again**:
  - never: defs, the ground, a wreck's def;
  - an engine event: `forget_econ`, `forget_unit`;
  - a building landing near it: `ground_seen`, `forget_ground`;
  - moving state read each update: velocity, the order queue, economy flows.

  A repeat with no such reason is a bug. A new reason is measured before it is trusted (the walk ellipse: 1,104 of
  4,426 walks asked again came back changed, vfy280 0:00-3:00).
- **The feedback, before any game:**
  - `decide <game> --check`: does the replay match the game; `[ANV-ASK]` per minute; `[ANV-ASK-AGAIN]` for every
    callback answered the same again.
  - `perf_check`: frames, fixed facts, growth, `--cost`.

### EVERY PART OF THE DECISION TREE HAS A COMMENT

Owner, 2026-12-10: "EVERY PART OF THE DECISION TREE MUST HAVE A COMMENT OTHERWISE YOU WILL RUN IN CIRCLES" / "NOTE THAT
DOWN IN CLAUDE.MD".

- Every function of the Brain (`core-rs/src/brain/**`) and every decision in it (a job's value, a branch that skips or
  takes a job, a plan's staleness reason) carries a comment saying what it decides, from what, and why: the game or
  replay that showed it, as the rest of the code does. A part with no comment gets reworked from scratch each time it
  is met: that is the circle.
- A change to a decision changes its comment in the same step; a comment that no longer says what the code does is stale.
- **Fix every misleading or overcome comment on sight** (owner, 2026-12-10: "ALSO ADD TO CLAUDE MD TO FIX ANY MISLEADING
  OR OVERCAME COMMENTS"). Fix or delete the comment the moment you meet it, in the same step as whatever work met it, if it:
  - sits above the wrong function;
  - describes code since changed or removed;
  - cites a reason a later game disproved;
  - says what the code does not do.

  A wrong comment sends the next reading in a circle faster than a missing one (army.rs, 2026-12-10: `army_loop`'s
  comment sat above `turned_share`, and `enemy_mix`'s above `their_options`).
- Gated: `python -I tools/comment_gate.py` (in `gate.py`) fails on any function of the Brain without a comment above
  it, and on any decision branch of a job (`return Then::...`) without one.

### EVERY PART FEEDS BACK, NOTHING STALE

Owner, 2026-12-03: "EVERY PART OF THE SYSTEM MUST FEED BACK INTO THE RELEVANT PARTS, LEAVING NOTHING STALE".

- A change to any part (the Brain, the world model `play.rs`, `sim.rs`, an estimator, a tool, a log line, a doc) updates
  every part that reads it or describes it, in the same step:
  - the code that consumes it;
  - the tools that parse it (`overview.py`, `check_game`, `vs_winners`, `swing`, `e2e.py`, `decide`);
  - the models that forecast it;
  - the docs and issues that describe it: README, wiki, PROGRESS.md, SCRIPT_SIGHT.md, AUDIT.md.
- A part whose inputs changed and that was not updated is stale, and stale is a bug: found, it is fixed at once.
- **Every analysis tool is in the README** (*Tools*), one section each: what it answers and its command. A new tool gets
  its section in the same step, and a per-game tool also goes into `overview.py`.

### SIMULATE IN MEMORY FIRST

Owner, 2026-12-03: "YOU KNOW THE MAP, YOU KNOW YOUR DECISION TREE, YOU MUST SIMULATE IT FOR ACCELERATED PROGRESS OR
PLAY AGAINST YOURSELF" / "WITHOUT EVER STARTING THE GAME" / "I DONT WANT YOU TO RUN ANY REAL GAMES, JUST THESE
SIMULATIONS AGAINST YOURSELF IN MEMORY NOW" / "YEAH YOU ALSO HAVE THE TAPES" / "PROJECT EVERYTHING YOU LEARN DURING
THOSE SIMULATIONS BACK INTO OUR ENTIRE ECOSYSTEM AND ALL ITS PARTS WHERE APPLICABLE" / "WRITE IT IN CLAUDE.MD".

- **Changes are worked out in memory first.** The real Brain plays behind a world model (`core-rs/src/play.rs`,
  `examples/play.rs`), alone or against itself, with no engine.
  - The static facts come from a recorded tape: unit and weapon defs, the map, the spots, the ground.
  - The world plays out the rest by the engine's rules: economy, building, labs, movement, sight and combat.
- **The in-memory game must be fast** (owner, 2026-12-07: "you wont spend a real game" / "you will achieve 0.6s per 60
  minutes on the out of game simulation, only then you ll run a game"). The bar is a 60-minute game in memory, both
  teams, in 0.6 s.
- **Real games whenever needed** (owner, 2026-12-07: "new rule: you can run a real game whenever you need one").
  - It replaces the 2026-12-04 limit of one real game per 50 in-memory games.
  - A real game is played when it answers what the in-memory games can't: the world model or the Brain against the
    engine, or a change against BARb.
  - The rules for real games are in §3 (*Real games*).
- **Every simulated game leaves the same record as a real one** (an infolog under `runs/sim/<name>/g00`), so
  `check_game`, `vs_winners`, `swing` and `overview` read it unchanged, against the same-map winners as always.
- **The world is a model, so check it against the truth.** Replay a recorded game's orders through it and set what
  it says against the tape, as `sim_check` does for the economy. When it disagrees with the engine, extend the model.
  Don't tune the AI to the model's error. Every part still unmodelled (features, pathing, terrain) is listed in the
  README and in SCRIPT_SIGHT.md.
- **Project every finding back into the whole ecosystem, in the same step.**
  - A wrong forecast goes into `sim.rs` and the estimators.
  - A bad decision goes into the Brain.
  - A missing view goes into the tools and `overview.py`.
  - The record goes into PROGRESS.md, the README, the wiki, SCRIPT_SIGHT.md and the issues.

### A FORECAST'S ERROR IS MEASURED BOTH WAYS BEFORE IT IS CHANGED

Owner, 2026-12-21: "how do improvements keep fucking up results? what is wrong?" / "but you dont give up, you just work
towards completing the picture, right?" / "you have that in claude.md yet?".

- Sim kd (4 seeds): of ours killed in the joins' fights, 266k metal fell to foes named before the join and never
  counted, 282k to the clump itself, 141k to foes never named. Five Sumos seen 1-12 s before kd_3 f=58605 killed 34
  of the 46 sent there (forecast loss 2,445, lost 7,882).
- Yet the joins lost 0.36x their forecast loss overall: the forecast was too fearful in most fights and too hopeful in
  a few. Counting every remembered foe that stood at full fire (sim kh) moved all of them toward fear: 0.28x, fights
  0.83x to 0.59x, within half..twice unchanged at 21%, wins 12:42/17:34/23:10/- to 17:58/17:44/23:36/-. Reverted, the
  finding kept (`World::stands` says why it is not used by the joins).
- Before that, kf (raid floor on `need`) and the chain fixes of 12-21 each lost seeds the same way: a cause found in
  the losses, fixed on one side, every decision reading it moved.

### What has helped, and what has not (consolidated 2026-11-26)

From the 2026-11-24..26 sessions (~400 games). Read this before choosing how to work.

**Helped (keep doing):**
- **The owner's remarks.** Radar, cloak, the commander at base in 1v1, assisted extractor upgrades, unit size
  (one 1000-hp unit > two 500-hp), the replay view: each was a real gap. Every remark becomes an issue at once.
- **A replay view, building by building** (§1): one winner's phase laid out next to ours showed in minutes what a day
  of tweaks missed (their lab: 2-3 constructors then a Tick every ~3 s; ours: 7 constructors, no army).
- **Reading the code that actually decides.** Hidden BARb rules blocked whole behaviours:
  - a "goal build time" bound kept every builder off extractor upgrades;
  - an enemy-influence skip kept builders off towers at raided extractors;
  - a factory value based on overflow blocked the advanced lab for good.
- **Fixing wrong maths.**
  - A share read as a probability: WinShare as P(win), so an army 2x the enemy's sat idle.
  - A linear loss ratio where the square law needs its square root: one pull-back froze the army for the rest of the game.
  - Summed exposure read as one producer's life: tier 2 at 2:00.
- **Logs that show a decision's inputs**, and `tools/check_game.py` against the winners: a `0` or a huge number in an
  input line found most bugs (`[ANV-IDLE]`: units with an enemy in reach not firing, 20-35% of contacts).
- **The economy simulator, checked offline** (2026-11-30, §3): one game of `[ANV-SIM]` states, replayed by
  `sim_check`, found the converter level in seconds (energy error 901 -> 249); one-term formula fixes had each taken
  a game.

**Did not help (stop doing):**
- **One-term changes judged over three games.** The same code gave trades from 0.35 to 0.79; three games can't show a
  change smaller than that. Judge a change first by its mechanism in the logs (did it do what it was meant to?), and
  by game results only for large effects.
- **Patching one part of a system whose parts depend on each other.** The opening was changed eleven times one term at
  a time (extractor-first cost, lab delay, start candidates, plan search, energy gate, constructor queue, division of
  labour, vehicle plant...): each moved one number and broke another. Winners' first minutes are one pattern (start,
  commander, lab, constructors, energy, army by the first raid); design it as one.
- **Aggregates instead of a replay view**, and medians read as targets.
- **Asking the owner what to do** when the issues, the owner's remarks and the replays already say it.
- **Committing changes untested together**, and treating "it compiles and runs 5 minutes" as tested.

### 0. Work ethic: improve first, test later

From the owner, 2026-11-24, after watching Anarva play like BARb while ~200 test games were spent on small tweaks:
"YOU MUST STOP TESTING NOW. FOCUS ON IMPROVEMENTS AND AFTER YOU HAVE REACHED A REASONABLE JUSTIFIABLE
IMPROVEMENT ONLY THEN YOU CAN TEST."

- **Fix what a strong player would call obviously wrong, first.** One watched game shows more than a hundred
  A/B rounds on a marginal flag. Every remark from the owner's games is a bug: open an issue for it at once
  (cause, fix, status) and work it.
- **Tests are not progress.** Build a batch of reasoned improvements that together justify a measurable step, then
  test that batch. Tests confirm improvements; they are not a substitute for reasoning. Thousands of A/B games on
  marginal flags produced nothing a single watched game didn't show. (The `F_*` flags were folded into the code on
  2026-11-24; there is no flag-and-A/B system any more.)
- **Trust no inherited code.** BARb's scripts, configs and C++ hold hand-picked gates and dice that quietly block
  the reasoning layered on top (example: the Recycler never reclaimed a solar because three fixed conditions had to
  hold at once). Read what actually decides before adding anything on top of it.
- **Know every unit from its facts, decided live, never from a table.** What a unit is good against, what kills
  it and its weakness follow from its unit facts (range, speed, turn rate, damage type, armour, targets, cost),
  set against the enemy actually seen in this game (square law). No counter table: not BARb's, and not one built
  from replay kills either (owner, 2026-11-25: "DO NOT rework unit composition from the replay kill matrix - this
  is a static rule, stop suggesting static rules"). Replays explain *why* players pick units and are the yardstick
  for how well we play; the AI never reads a replay-derived table. Owner, 2026-11-24: "What is a good unit against
  Behemoth in competitive play? Why haven't you analyzed the replays and taken notes? Why haven't you done it for every
  unit in the game and instead you just copied BARb on everything [and] ran 15000 tests. Pointless."
- **Replays give the reason, the AI gets the decision.** In replays find the ACTUAL REASON why top players do
  things the way they do (owner, 2026-11-24): what situation, what it buys, what it costs. Transpose that reason into
  decision logic computed from the live game. Never copy the observed number, layout, timing or order itself.
  Base layout, unit choice, timings, commander use: all of it.
- **Every rule is suspect, including your own.** A comparison against a literal, a priority band or a gate is a
  frozen decision whoever wrote it. Never add one; when you find one, replace it with a computed value. **No
  substitutes for decisions**: a rotation, a fixed range middle or a "more likely than not" cutoff is not a decision;
  derive the choice from value.
- **Cover script blindness when you meet it** (owner, 2026-11-26: "cover any gaps you may come in contact with -
  you already did 3 rounds, always finding more script blindness"). When a decision needs a fact the script can't
  see, expose it then (an engine callback in `core-rs/src/game.rs`, a unit fact in `core-rs/src/defs.rs`) instead of
  estimating it from a proxy, and record it in [SCRIPT_SIGHT.md](../../SCRIPT_SIGHT.md) (exposed and still-blind lists).
  Every decision logs its inputs, so a blind input shows up as a `0` or `-` in the log.

### 1. Every strategic claim is verified against replays

- **Always do a replay view first** (owner, 2026-11-26: "cant you check a replay building by building to see what the
  player is doing?" ... "mark in md that you always need to do a replay view").
  - Before changing any decision, lay out a winner's game building by building for the phase in question:
    - every unit and building, with its time, who built it (commander, constructor, lab) and its distance from the start;
    - the per-minute economy (`built`, `cbuild`, `comm`, `stats` in `runs/replays.db`).
  - Lay out the same view of one of our games beside it.
  - Aggregates and medians come after, never instead.
- **Always verify claims against replays.** Before arguing that strong players do X, or that X wins, find it in replays
  and measure it. Intuition, forum lore and "humans usually..." are hypotheses until a replay shows them.
- **Reference the replay.** Whenever a strategy is defended (in code comments, docs, issues, commit messages or chat),
  cite the replay(s) it rests on: file name (or replay id), map, format, players and the minute where it happens, or
  the aggregate from `tools/analyze_*.py` with the set it ran on. No reference, no claim.
- **Keep the library broad; let the categories emerge.**
  - Download top-player replays across configurations: 1v1, 2v2, 3v3, 4v4, 8v8, FFA, humans vs bots.
  - Do not hand-write categories or style labels. Describe each player-game by measured features and cluster them, with
    the number of clusters chosen by fit (see [REPLAYS.md](../../REPLAYS.md)).
  - A finding holds for the cluster whose replays show it. It does not carry over to another unless the replays show
    that too. Example: commanders stand 2000-3000 out all game in team games, but not in 1v1.
- The replay analyzer runs at all times until every library replay is in `runs/replays.db` (`tools/replay_db.py run`).
  No replay is played twice.
- Tools:
  - `tools/fetch_replays.py`: download by preset and skill.
  - `tools/run_replay.py`: play back headless with the analyzer widget.
  - `tools/analyze_replays.py`: economy curves.
  - `tools/analyze_comm.py`: commander behaviour.
  - `tools/replay_view.py` over `tools/replaylib.py`: the deep capture (every order, queue, state, position and shot,
    the vision and the ground; `build`, `compare`, `unit`, `fights`; see [REPLAYS.md](../../REPLAYS.md)).

  Extend the analyzer widget (`tools/replay_harness/LuaUI/Widgets/zz_replay_analyzer.lua`) when a claim needs data it
  doesn't log yet.
- Our games get the same deep analysis as the winners': `python tools/game_view.py capture <run>`, then:
  - `blind`: for each of our losses, was its killer seen, heard, targeted?
  - `timeline`: the truth and our decisions, frame by frame.
- **Keep the tooling up to date, use it, and expand it** (owner, 2026-11-30: "keep the tooling up to date and use it,
  expand it, especially if you are unable to narrow down issues"). When an issue can't be narrowed down from the logs
  and the replays, the tools are missing something: build or extend the tool first (a new capture, a join, a view),
  then find the cause with it. Never guess past a blind spot. When a tool or script changes, the tools that read its
  output change with it, in the same step.
- **Nothing is left unmodelled; always have feedback** (owner, 2026-12-01: "nothing is to be left unmodelled, always
  have feedback and improve existing tools, extend them, replace them or create new ones").
  - Every decision, and every part of the game it rests on, has a model that can be checked offline against what
    happened: the economy with `sim_check`, the decisions with `decide` on the game's tape.
  - Every change gets feedback before a game: whether it acted, and what it changed. When a part has no model, or a
    change has no feedback, build one first.
  - Improve, extend or replace a tool the moment it falls short, or create a new one, without waiting to be asked.

### 2. No random numbers and no constants: every decision is computed

**No random numbers. No hand-picked constants. Every single one.** A decision is a live comparison of value
(metal-equivalent over the planning horizon, minus risk), computed from measured game state, unit facts
(read from the unit defs through the bridge) or replay evidence. A threshold is a frozen priority; a dice roll
is a decision nobody made.

- Allowed numbers: game and physics facts (30 frames per second, 65536 angle units, a unit's cost, range,
  speed, turn rate, storage, read from its def), unit conversions, numeric guards against division by zero.
- **System-wide constants that don't change gameplay directly are approved** (owner, 2026-12-02: "a system wide
  constant that doesn't impact gameplay directly is automatically approved").
  - Examples: the measured cost of one look (`LOOK_MS`, `ARMY_MS`, for counting), the owner's rates (§ Lean), log
    cadences, tool settings.
  - They set how the work is spread, not what is decided. Still measure them, and write the measurement next to them
    (`perf_check --cost`).
  - A constant that changes what a unit does or what gets built is still a decision and must be computed. Everything
    else must be derived, with the derivation written next to it.
- Not allowed: `AiRandom`, dice (`AiDice`), probabilities, "chance", fixed minutes, fixed income levels, fixed
  ratios, caps, fudge factors, hand-tuned weights, magic distances, inherited BARb config curves.
- Choices among equals are made by a systematic rule (the best value, the least travel time, the largest
  deficit against the target mix), never by chance.
- The full inventory lives in [AUDIT.md](../../AUDIT.md): every random number and constant in the scripts, the
  configs and the C++ core, what it decides and the computed replacement. Each one is replaced; the list is
  only allowed to shrink. New code that adds one is a bug.
- Copy the reasoning behind a behaviour seen in replays, never the behaviour itself.

### 3. Everything is measured

#### The economy model

**Model before game** (owner, 2026-11-30: "you know how the game works do you really need to run it? wouldn't a model
be more efficient?"). Our economy's future is computed, not played: `core-rs/src/brain/sim.rs` (`sim::State::run`),
filled from the live game by `Brain::sim_state`.
- Jobs start when their builder reaches the site, and draw build power × cost / build time.
- **A shortage is shared in turns, not given to the oldest.**
  - The income comes in a lump each half second (the slow update).
  - Frame after frame, every builder that can pay a whole step takes one, in creation order, until the lump is gone
    (Recoil `CUnit::AddBuildPower`: a whole step or none).
  - The upkeep is cut by its share, and an extractor's unpaid upkeep costs its metal (`CUnit::SlowUpdate`).
  - v1a42 0:25-0:55, the store empty with one producer: the commander got 18% of its steps and the Vehicle Plant 19%.
    Oldest-first gave the commander all of them and forecast its extractor in 17 s; it took 33.
- A finished producer adds its income, and a finished lab starts producing.
- Converters run above the team's `mmLevel`. Stores cap.

Every 5 game seconds the game logs `[ANV-SIM]`: the state, its 30 s forecast, and the engine's measured draw next to
the model's (`now flows= use= pull=`). `cd core-rs && cargo run --release --example sim_check -- ../runs/<run>/g00 [secs]
[level]` replays every logged state through the same code the AI runs and sets it against the harness truth.
- A change to an economy forecast is checked there, on every logged game, before any game is played. Games test what
  a model can't: BARb's raids, fights, pathing and choices.
- When a forecast is wrong, extend the model (and its log line) instead of adding a correction term to a formula.

#### The gates

**Instructions generally don't help, only retroactive gates** (owner, 2026-12-09: "HOW DO YOU MAKE A DECISION AND THEN
DROP IT" / "add more gates - dropping orders repeatedly, conflicting decisions, etc - with instant priority" /
"instructions generally dont help, only retroactive gates"). Every gate is listed in the README (*Every gate*; owner:
"LIST ALL THE GATES IN THE FUCKING README"), and a new gate goes there in the same step. A failure seen in a game that
no gate names becomes a gate in the same step. Don't weaken a gate without the owner's word.

- **No install without the gates** (owner, 2026-12-09: "add them"). `python -I tools/gate.py` runs, in order:
  1. the comment gate;
  2. the build;
  3. the 30-minute in-memory game;
  4. the stop gates;
  5. the decision gate's ratchet: `decide`, `conflict`, `flip`, `reverse` and the stop gates at 0 refuse; a gate above
     its bar in `tools/gate_baseline.json` is printed as work, largest first (owner, 2026-12-09: "follow your
     recommendations");
  6. `perf_check` on both tapes.

  On a pass it stamps. `tools/install.ps1` refuses to install without a stamp newer than the code, except with `-Latest`:
  owner, 2026-12-23, asked whether main (87d3b94, 8 gate steps failing) may be installed: "always install the latest
  version for fucks sake".
- **One report of every gate** (owner, 2026-12-23: "consolidate the gates, tests and claude.md"): `tools/gates.py` tells
  each fault once. Before, 21 games told 175-340 faults each, the stop gates' and the issues' all told twice; v1a90's
  546 lines are 73 now, with the same gates refusing and no limit changed. The winners a game is judged by are those of
  its own map: the decision gate had judged every game by Comet Catcher's.
- **Churn is charted** (owner, 2026-12-23: "Please add the display of questions per minute to the live website too, so I
  can track it on the replays" / "Just like questions per minute, make sure that every other possible part of the churn
  is well charted on that site"): *Churn* on the live page, `/api/view/churn`.
- **The decision gate**: `python -I tools/decision_gate.py runs/sim/<name>` on the in-memory game before every install,
  and on every real game. A decision made is carried out: the job's value says where, never whether. A fault it prints
  is fixed before a detail is.
- **Gates are generic** (owner, 2026-12-09: "gates should be generic enough to be useful in unforseen situations" /
  "why limit it to labs"). Where it can, a gate names no kind and no subsystem: any line repeated, any subject going
  back and forth, any kind made while it dies, any site dropped.
- **The decision rate is gated** (owner, 2026-12-10: "1 DECISION FOR EVERY 50 OBSERVATIONS (WARNING), ADJUSTABLE BUT
  NEVER MORE THAN 1 DECISION PER ONE OBSERVATION (ERROR)"). Each minute's orders are set against its engine events
  (`[ANV-RATE] orders= ev=`). `rate` refuses; `rate-warn` (`--obs N`, default 50) is work.
- **The stop gates** (owner, 2026-12-10: "NOT FAILING TOGETHER, EACH ONE OF THEM STOPS THE GAME"; "AND YOU WILL NOT
  HARDCODE ANY OF THESE DECISIONS YOU WILL SIMPLY JUST FIND OUT WHY"). `tools/stop_gates.py` fails on any of these:
  - more than 3 extractors before three other buildings;
  - an energy stall at any moment;
  - no T2 lab by 25:00, or no T3 by 45:00;
  - an army composition outside every same-map winner's in a stage;
  - our commander unrecognised, or our start refused;
  - the first constructor not boosted by the commander;
  - a builder running from foes;
  - no radar by 3:00 (2:00 until the owner moved it to 2:30, 2026-12-11; 3:00 since 2026-12-12);
  - any metal thrown away;
  - a second lab of one kind before 40:00.

  Each one alone refuses the install and stops a live game (`swing.py`). A failure is answered by finding why the
  decision went wrong, never by a rule that forces the gate's answer.
- **Every failure is compared with a real player** (owner, 2026-12-10: "EACH TIME YOU FAIL ANY OF THE GATES AND DO NOT
  COMPARE THE REPLAY UP TO THAT POINT TO A REAL PLAYER, YOU ARE FIRED").
  - `stop_gates.py` prints each failure against the same-map winners' games up to the same second: economy, army, and
    both build orders.
  - `compare` fails when it can't.
  - The report to the owner of any failure carries that comparison.
- **Every GitHub issue has a gate** (owner, 2026-12-10): `tools/issue_gates.py` (`ISSUES`). An issue whose input no line
  logs is `blind` until it is logged.
- **Scouting and radar coverage are gated always** (owner, 2026-12-09: "a lack of scouting gate and a lack of radar
  coverage gate - these are core essentials that will not change"): `[ANV-COVER]`, the `scouting` and `radar` gates.
- **What we own is tended, and that is gated** (owner, 2026-12-09: "add a gate for extractors lost while the army
  defends, add a gate for not repairing, not resurrecting, etc"): `[ANV-CARE]`, and the `extractors`, `passive`,
  `repair`, `idle`, `wrecks` and `stall` gates.
- **A broken concept is gated** (owner, 2026-12-09: "is there a 'broken concept' gate?").
  - `concept` names any part that mostly answers nothing, and any number that cannot be, in any line of any subsystem.
  - **It feeds itself** (owner, 2026-12-09: "we need a self feeding broken concept gate"). Every game goes into
    `runs/concept_book.json`, and the next is read against it: a part fallen silent, a number that changed its size,
    how many games in a row each fault has stood.
  - The faults standing longest are worked first, together with the largest by metal.
- **Every game is assessed with [CHECKLIST.md](../../CHECKLIST.md)** (owner, 2026-11-25, #92: "Why don't you have a basic
  checklist?"): `python tools/check_game.py runs/<batch>/gNN`. Overflow, stalls, army value, and whether the army
  moves and fights come before the score. A failure there is fixed before anything else.

#### The stop gates as listed until 2026-12-23

CLAUDE.md held this list beside the README's (*Every gate*, the one kept up to date). Moved here word for word when the
owner asked to "consolidate the gates, tests and claude.md"; no gate and no limit changed.

- **The stop gates** (`tools/stop_gates.py`): each one alone refuses the install. None ends a game, real or in memory: each
  failure is told once and the game plays on (owner, 2026-12-17: "make all the gates non game ending"). They fire on:
  - more than 3 extractors before three other buildings;
  - any energy stall;
  - no T2 lab by 30:00 or no T3 by 54:00;
  - an army class (tier, air) more than 20% under every same-map winner's, in share and metal (more is no fault;
    owner, 2026-12-16: "having MORE than the winners may not be a fault, we will judge on per-game basis");
  - our commander unrecognised or our start refused;
  - the first constructor not boosted by the commander;
  - a builder running from foes, except to the nearest of our fighters or towers when it gets there alive (owner,
    2026-12-17: "the fleeing rule is FUCKED", choosing "retreat to cover");
  - no radar by 3:36;
  - any metal thrown away;
  - a second lab of one kind before 32:00.
  - any order from a part that is not the unit's commander (`insub`; the sim tells it too);
  - any unit deciding apart from the side's one plan (`apart`; the sim tells it too).
  - any walk timed along the straight line instead of the ground (`line`; the sim tells it too, and
    `tools/line_gate.py` refuses it in the source).
  - any quantity of a real game outside every one of at least 4 memory games of its own code on its map: metal,
    energy, army, buildings, extractors, constructors, kills, losses, stalls, the army's modes, every decision's rate
    (`diverge`; owner, 2026-12-18: "memory divergence doesnt have any gates? add gates on both metal, energy and any
    other divergence"). `gate.py` refuses while the newest real games diverge; the answer is in the world model.
  - any builder killed within its job's own seconds after a pick that priced its death there at none (`priced`; a
    forecast closed with what happened; owner, 2026-12-18: "add any new gates you think might be worth it").
  - any army fight forecast closed against what happened (owner, 2026-12-18, of closing them: "write gates around it"):
    a fight sent as won that lost more than it killed and more than forecast (`misjudged`), the game's fights forecast
    as a gain losing more than they killed (`overrated`), a fight sent without who went (`unclosed`).
  - any game minute over the leanness limits in the game's own `[ANV-TIME] jobs` lines, real or memory (`lean`).
  - the army against the same-map winners at the same minute and stake (owner, 2026-12-18: "add as many new gates as
    needed"): metal killed for metal lost (`trade`), any fighting kind's (`kind`), a kind of theirs paid for many times
    over with none of it killed (`paid`), an army ahead that kills nothing for two minutes (`still`).
  - raids on our half met only after they harmed, under every same-map winner's share met first (`slow`), and raids
    that harmed us and were never met, over every winner's (`raided`; owner, 2026-12-19: "add a gate around slow
    reaction and lack of reaction").
  - our own labs reclaimed by us, sooner after their finish or more of them than any same-map winner's (`eaten`;
    v1a74 ate 13, one Aircraft Plant as soon as it was done, while builders ordered it again).
  - a lab of ours eaten and its kind built again, more than any same-map winner's (`rebought`; owner, 2026-12-19: "stop
    eating labs you're gonna use!!!"; v1a71-v1a76 rebought 4-13, the winners none).
  - any order given though its own forecast said it loses (`against`; owner, 2026-12-21: "can we add a gate against
    moronic decisions?"): answered by the option the job list lacks, never by idle builders; and any decision undone by
    another within its own forecast's horizon (`undone`; the Advanced Aircraft Plant eaten and ordered again, runs/owner_1221).
  - army units dying outmatched where they fought while our whole army outweighed theirs, more than any same-map
    winner's (`alone`; owner, 2026-12-19: "in the engagements, every unit of yours walks on its own, no coherence -
    resulting in losses"; the winners 2/42, 0/114, 20/163 army deaths, memory 32-53 of ~170).
  - buildings that can stand anywhere (energy, converters, storages) shot down, over every same-map winner's share
    (`exposed`; Solars put up beside a forward extractor, 7 of 8 memory games by 4:00, the winners none before 14:00).
  - any building the game refused at a place and that we ordered there again (`refused`; as Cortex 276 of 341 refused
    extractor upgrades were repeats at a place already refused, runs/cortape).
  - any order made and never sent, its unit given back in the same round by the branch that made it (`unsent`; the
    commander's walk out of fire refused at 14:03, dead 12 s later, sim ev_3).
  - any decision-gate fault found again in at least half of the game's peers: its batch's other seeds, or the 10 real
    games before it (`recurring`; owner, 2026-12-18: "especially add gates on recurring issues").

  A failure is answered by finding why, never by forcing the answer.
#### Real games

- **Only one game at any given time** (owner, 2026-11-26: "only run 1 game at any given time"). Run `tools/batch.py ...
  --games 1 --par 1`, one map per run. Report each result as soon as it is in, then start the next. Never four in
  parallel: it lags the owner's machine and delays every result.
- **Every game: a spectator, played to its end** (owner, 2026-11-26: "always spec"; 2026-12-01: "disable the stops to
  see how stuff plays out? full length from now on").
  - No game runs without a spectator agent writing `docs/spectator/<run>.md` as it plays.
  - Games run through `tools/swing.py`. `--stop` brings the early stop at the swing back only when the owner asks for
    it. The stop gates still end a game.
- **Mark the moment we are outplayed** (owner, 2026-11-26: "monitor every stat - energy, metal, army, damage taken vs
  dealt"; 2026-11-30: "stop only if the player is behind on both the economy and the army").
  - `swing.py` finds the swing: below the players who won 1v1 on the same map, on both the economy (metal income) and
    the army, two minutes running. The players' measure is their median in `runs/replays.db`; past a winner's last
    minute, it is the state that winner won with.
  - It marks `Behind on both from ... (played on)` and prints every stat and our decisions before it.
  - The game plays on past the swing, so that what follows is seen. The swing is where the reading starts.
- **5 games per change** (owner, 2026-11-27: "yes you can run 5 games per change - with the fucking spectator").
  - Results on identical code vary as much as one change does (extractors at 4:00: 3-7), so one game can't judge a
    change.
  - The 5 run one at a time (`tools/batch_vs_winners.sh 151 152 ...`), each with the spectator, each played to its end.
    The rework comes between changes, not between the 5 games of one change.
  - If the change's mechanism visibly doesn't act in the first game (judge it in the logs), stop the batch and rework
    instead of spending the other four.
- **Every batch against the winners** (owner, 2026-11-27: "improve your feedback loop"; "keep testing and converging
  towards the best players based on flexible rules").
  - The batch ends with `python tools/vs_winners.py runs/<batch> ...`: ours against the 1v1 winners in
    `runs/replays.db`, minute by minute and the opener, with the gaps ranked by the winners' own spread.
  - The next change targets the top gap, reasoned from why the winners do it. The winners are the yardstick, never an
    AI input.
- **Every match: sight gaps** (owner, 2026-11-27: "every match you have to compare the spectator output with the bot
  output to see which real player features it is missing the access to").
  - The spectator note has a "Sight gaps" section: the truth (harness lines for BARb) against what Anarva logged it
    knew, minute by minute.
  - Each difference is classed as one of: in a player's sight or radar; inferable by a player (faction, start, clock,
    the income shown); or hidden from players too.
  - What a player would have and Anarva lacks is script blindness: expose it and record it in
    [SCRIPT_SIGHT.md](../../SCRIPT_SIGHT.md).
- **Compare like with like: fix the factions** (`--side0 Armada --side1 Cortex`). BARb draws its faction at random,
  and the matchup decides more than most changes do: the same start and build lost no extractor before minute 8
  against Armada, and lost 6-7 against Cortex's raiders (Canis, 2026-11-26). A comparison across random matchups
  measures the draw.
- **One install only: `Anarva`.** No side-by-side copies in the owner's BAR (owner: "why do you keep multiple
  copies").
  - Install only after the gate stamp, and only while the owner is not playing: the installer refuses while BAR holds
    the DLL.
  - Then verify with a short headless game before saying it is ready.
- **Every game keeps its commit, and a win is tagged** (owner, 2026-12-10: "new gate - every time you win a game, tag
  that code in git so you can go back to it" / "store git hash with every replay").
  - `swing.py` refuses a game on code under `core-rs` that is not committed.
  - It writes the hash to `runs/<run>/code.json`.
  - It tags a won game's commit `win-<run>` and pushes the tag.
  - A change that loses where the tag won is first set against the tag's code.
- **Every game must leave its full record**: the demo, the infolog and the deep capture.
  - Nothing may destroy it. smk368/369 and swe432/435 were stopped by `taskkill`, which left 0-byte demos, so those
    games could never be replayed.
  - A stop goes through the harness (`LuaUI/STOP`), which quits cleanly.
  - A game that can't read the stop (hung in loading, before frame 0) is killed by its PID without asking (owner,
    2026-12-03: "you kill the fucking process stop asking me"). Kill its `spring-headless.exe` only, never the
    owner's BAR, and check the infolog's clock first.
- Results and findings go into [PROGRESS.md](../../PROGRESS.md) and the issues. [FEATURES.md](../../FEATURES.md) is written by
  hand.
- The 1v1 release gate: a release is tagged only when Anarvā wins its 1v1s against BARb hard.

### 4. Collaboration

- Vritrasura108 contributes through GitHub issues: check them after every test batch, answer on the
  issue, turn ideas into reasoned changes and report the results back there.
- Collaborators work on branches and open pull requests; main is the measured baseline.

### The owner's remarks of 2026-12-23 and 2026-12-24

Those that set how the work is done. Remarks on the play itself stand in issue 156, each in the owner's words.

**Questions**
- "you will simply not be sending 400k questions period" / "can you just fucking completely rework the question system so it
  doesnt fuck everything up?"
- "it looks like you either dont know how to ask or dont know how to process the answer"
- "WHY ARE YOU APPLYING FIXES THAT YOU DONT KNOW WHAT THEY DO" / "YOU ACT AS IF THIS CODE OF YOURS IS A BLACK BOX...": what a
  change does is read from the code and said before it is written.
- "JUST REMOVE ALL QUESTIONS FIRST AND THEN READD THEM ONE BY ONE" / "ADD GATES AROUND QUESTIONS"
  ([question-rework.md](question-rework.md)).

**Games**
- "WHY ARE YOU RINNING A FUCKING GAME IF IT IS NOT THE LATEST VERSION": no real game on a version that lacks the finished
  fixes.
- "just play on those fucking maps where you failed vs real players please": Pinewood Derby, Angel Crossing, Salt Reef; also
  "play barb on various tiny maps with a lot of encapsulation".
- "GO PLAY REAL GAMES FFS" / "IN MEMORY IS USELESS ON ITS OWN": a practice game finds faults, a real one says how we play.
- "you win every game in memory and lose every game in real" / "find out whats wrong, focus on it".
- "play various maps including sea maps and the toxic map" / "you should start playing cortex and legion too".

**Work**
- "you stopped commiting to github and failed the main-only rule" / "always install the latest version for fucks sake".
- "optimize gates and rework tools and gates whenever needed".
- "stop lying stop making shit up and stop implementing hasty bullshit thanks".
- "we can only get so far with averages": a map like Isthmus gives each player a role; the average player is not one of them.
- "DOCUMENT ALL" (2026-12-24): what was found, tried and disproved is written down in the same step, not owed for later.
