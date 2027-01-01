# Background

What the name means, where the core came from, questions and answers, and how Anarvā stood earlier.

## What "Anarvā" means

*Anarvā* comes from the Sanskrit *anarvan*: unrestrained, boundless, irresistible. In the Bhāgavata
Purāṇa (6.10), Anarvā is one of the generals who served under Vṛtrāsura, among the asura commanders
(with Namuci, Śambara, Puloma and others) who led his armies against Indra's devas. The name is the
design. BARb plays by arbitrary constraints: hand-tuned cutoffs, fixed timers, dice rolls, a build order
from a table. Anarvā removes them. Every choice is argued from the situation in front of it.

## Where the core came from

Anarvā began as scripts on BARb, which is **CircuitAI**, an AI rlcevg began on 2014-08-11 for **Zero-K**, another
game on the Spring engine, adapted to Beyond All Reason later (917 commits, 186 of 292 dated source files from
2014-2016). It kept working across BAR's many balance changes because it reads every unit from the game's definitions
at run time.

Its age is also why Anarvā trusts no inherited rule. Several blockers we found were gates from that era that nobody
had revisited: a "goal build time" bound that kept every builder off extractor upgrades, an enemy-influence skip that
kept builders off towers at raided extractors, a factory value based on overflow that blocked the advanced lab for
good. Each became a computed decision ([AUDIT.md](../../AUDIT.md)), and on 2026-11-30 the whole core was replaced by the
Rust library: no CircuitAI code, no AngelScript, no generated fact tables. The old patch, scripts, configs and
release installers were removed from the repository; they remain in its git history.

## Questions and answers

**Can one player really beat six BARbs?**
Yes. Public replays show humans alone beating 3–14 hard BARbs, and BAR's own scenarios pit one player
against up to seven ([STRATEGY.md](../../STRATEGY.md) §22).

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

## Status as of 2026-12-23

The present state is in the [README](../../README.md) and at the top of [PROGRESS.md](../../PROGRESS.md). What follows is
the status as the README told it on 2026-12-23, kept as history: its games, faults and goal are of that day.

**Anarvā does not reliably beat BARb** (2027-01-01, v0.5.0: of its latest games against hard_aggressive without a bonus 3 of 4 1v1s won, none of 11 4v4s). On 2026-12-23: Real games against BARb hard_aggressive with the code of v0.4.1
before its start-choice fix (c2166c0): won 32:12 and 24:23 as Armada on Comet Catcher Remake (v1a81, v1a82), lost 37:03
as Armada on Mariposa Island (v1a83), won 25:32 as Cortex on AcidicQuarry
(v1a84, where BARb barely developed), won 29:19 as Legion on Shore_to_Shore_V3 (v1a85, where BARb hardly played). v0.4.0
played five short ones on Avalanche 3.4 (runs/check_040, runs/cmp040_new_1..4): one win (6:17), one loss (10:47), three
stopped unfinished at 12:00 or 15:00, one of those far behind. v0.3.0 won one (v1a79, 23:55) and lost one, the owner's
game (runs/owner_1221), at about 27:30. Wins in memory games are not wins against
BARb: the memory games do not yet match the real ones (§ Simulate in memory). Each game is in [PROGRESS.md](../../PROGRESS.md),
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
minutes in ~40 s), then [the install gate](gates.md#the-install-gate-toolsgatepy): the decision gate's ratchet and
`perf_check`. It refuses on `decide`, `conflict` and `perf_check`; the
other gates above their bar are printed as work (today: `scouting` and `radar` fail in memory, six counts above the
bar). The decision gate also runs on every real game, in `overview.py` and on the live page.

**Goal:** first 100% of 1v1 games against BARb hard, then one Anarvā against six BARbs on every map type.
