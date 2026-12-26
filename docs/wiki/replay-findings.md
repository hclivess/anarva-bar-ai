# Replays: the yardstick

## The replay analyzer

![One top-player 1v1 replayed from the analyzer's data: every unit and building each second, with income and army](../replay_analyzer.gif)

*Angel Crossing 1.5.1, 1v1 between two top players, Armada (blue, the winner) against Cortex (orange), replay
`9ec6016b`. Every unit (dot), building (square, hollow while under construction), commander (star) and death (cross) of
both sides, one frame per 8 game seconds, from `d_pos`, `d_unit` and `d_res` in `runs/replays_deep.db`. Regenerate with
`python tools/make_replay_gif.py --id 9ec6016b --step 8 --dpi 72`.*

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

The full table list is in [REPLAYS.md](../../REPLAYS.md).

**What it holds now** (2026-12-25): `runs/replays.db` has 110 replays played back: 109 1v1s (41 maps, 218 player-games)
and one humans-against-bots game, 2,078 game minutes in all, with 110,321 units built, 6,350 player-minutes of economy
and 67,622 commander samples. The deep capture (`runs/replays_deep.db`) holds 40 top-player games and 377 of our own:
104 million unit positions, 13.7 million orders and 10.3 million state changes.

**Our own games, from the same capture.** Each of our games is captured from its demo too (`game_view.py capture
<run>`), so it can be read with the same tools as a winner's, plus what Anarvā knew:

![v1a161 from its own recording: every unit and building of both sides over the map's picture](../our_game.gif)

*v1a161, Angel Crossing 1.5.1, 1v1, won at 21:41: Anarvā (Armada, blue) against BARb hard aggressive (Cortex, orange).
Drawn from the game's own recording, no playing back, any number of teams a side: `python -P tools/make_replay_gif.py --run
v1a161 --step 4 --fps 6 --dpi 62 --out docs/our_game.gif`. A captured game (`--id ours-<run>`) also shows what we saw: enemy
units solid in sight, hollow on radar only, faint unseen (`d_pos.los`).*

**The tools that read it** are under [Tools](tools.md): [The replay library](tools.md#the-replay-library-top-players) (playing back, storing, the replay view) and [Assessing our games](tools.md#assessing-our-games) (ours against the winners).

**How Anarvā uses it.** The replays are the yardstick and the source of reasons, never an input to the AI. Before
any decision is changed, a winner's game is laid out building by building next to one of ours (`replay_view.py
compare`); the question is what situation the player was in and what the choice bought them. That reason is turned
into a decision computed from the live game. The observed number, timing or build order is never copied, and the AI
reads no table made from replays. After each test batch, `vs_winners.py` ranks where our games fall furthest outside
the winners' spread, and the next change targets the top gap.

## What the replays say

What the analyzer's database says about top-player 1v1s (`runs/replays.db`).

![What 1v1 winners have by each minute, and one of our games](../replay_research.gif)

*The 109 winners of the top-player 1v1s (blue: median, band: middle half) against one game of ours, v1a95 (orange).
Regenerate with `python tools/viz_replays.py --game runs/v1a95/g00`.*

**Milestones of the 1v1 winners** (109 winning players, 2026-12-25; when each first appears, and how many get there):

| Milestone | Games | Median | Middle half |
|---|---|---|---|
| First lab or plant | 108 | 1.1 min | 0.9–1.2 |
| First construction turret | 105 | 4.7 min | 3.7–5.7 |
| First T2 factory | 40 | 13.1 min | 9.8–16.1 |
| First T2 extractor | 33 | 14.9 min | 11.1–17.2 |
| First fusion | 24 | 16.6 min | 13.0–20.7 |
| First T3 gantry | 12 | 26.3 min | 24.3–30.8 |
| Juggernaut / Behemoth / Titan | 1 each | 41 / 46 / 33 min | |

**What winners build, minute by minute** (units built per game in each minute; the 24 most-built units):

![Unit time map of 1v1 winners](../units_timeline.png)

Wind is built hardest between minutes 6 and 9. The raiders arrive in the same window: Grunts at minutes 2–6, Incisors at
8–10. Winners build about 20 construction turrets per game, most of them at minutes 8–10.

**Where they build** (Feast of Hades 1.0.1, the map with the most winners in the library: 15 winning players, all start
sides overlaid, growing minute by minute):

![Build heatmap on Feast of Hades](../heatmap_feast_of.gif)

By minute 16 each winner has built 39.5 extractors, over the whole map, 101.7 energy buildings and 33.1 defences.

**Which units kill the most** (metal killed by attacking unit type, both players, all 1v1 replays):

![Units ranked by metal killed in 1v1](../top_killers.png)

At tier 1 the Incisor, the Pounder, the Grunt and the Blitz lead. The heavy units at the top, the Shiva first, come from the
longer games. Regenerate the four pictures of this section with `python tools/viz_units.py [--map "<map>"]`.

**Winners and losers** (median by minute, all top-player 1v1 replays):

![1v1 winners and losers by minute](../winners_vs_losers.png)

Winners and losers are close at minute 5: 12 against 10 extractors, army 817 against 770. By minute 10 the winners lead
with 24 extractors to 19 and 52.4 metal/s to 41.2. 1v1s are won by out-expanding after the opening, not by the opening
itself.

**More numbers from the 1v1 replays** (109 games, 218 players, 2026-12-25):

| | |
|---|---|
| Game length | median 14.5 min (middle half 11.1–22.0) |
| First factory, players / win rate | bot lab 133 / 49%, vehicle plant 75 / 55%, air plant 8 / 25% |
| Faction chosen, players / win rate | Armada 127 / 52%, Cortex 53 / 34%, random 38 / 66% |
| Commander deaths | recorded in 105 of the first 107 games (not counted again) |

These are counts from this set of games, not a balance verdict: players who pick random may differ in skill from
those who pick a faction.

**A win-probability model** (machine learning, used for measurement only: the AI never reads it):

![Win-probability model: accuracy by minute, and one Anarvā game](../winprob.png)

A logistic regression per minute, fitted on the 109 top-player 1v1 games, predicts the winner. Its regularisation
is chosen by cross-validation, with both players of a game kept in the same fold. AUC is how often the model ranks a
winner above a loser: 0.5 is a coin toss, 1 is always right.
- **From a player's own state alone it barely can:** held-out AUC 0.54–0.71. Top players' economies look alike.
- **From the state relative to the opponent it predicts well:** AUC 0.66–0.87 from minute 3, peaking at minute 8.
  Here relative means the difference in metal income, energy income and army.

**Gradient boosting** asks the same question of a model that can learn interactions:

![Gradient boosting: what decides a 1v1](../winprob_boost.png)

It does no better (held-out AUC 0.78 against 0.79 for the logistic regression), so a 1v1's outcome follows a simple
weighted sum of leads. Two leads carry it: **extractors** (the AUC falls by 0.081 without them) and **energy income**
(0.070). Army (0.025) and constructors (0.009) add a little. Metal income adds almost nothing once extractors are known,
since the two move together. Factory count adds nothing. Run with `python tools/winprob.py boost`.

`tools/check_game.py` scores each of our games with it, from what the harness logs for both sides. For each minute it
shows our win chance and the gap that costs the most points. In the game drawn above (v1a95, won) the chance stays between
47% and 71%. Refit with `python tools/winprob.py fit`. At minutes where cross-validation shrinks the model to its prior
(its probabilities collapse to 50%), the report says so instead of showing a number, and the picture leaves the minute out.

Most 1v1 games are decided at T1: only 40 of 109 winners build a T2 factory. Expansion, the first construction
turret by about five minutes, and the T1 army decide them. By 3:00 the winners average about 8 wind turbines,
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
| 0–6 min | Rover 55%, Pawn 24%, Tick 9%, Blitz 9% | Grunt 46%, Rover 34%, Incisor 20% | a few Pawns |
| 6–10 min | **Blitz 48%, Pawn 36%**, Mace 8% | Grunt 54%, Incisor 37% | Pawns, then Centurions |
| 10–16 min | Pawn 43%, Blitz 21%, Mace 17%, Stout 14% | Incisor 56%, Thug 19%, Raider 15% | Centurion-led, Maces, Pawns |

**By metal spent on army** (28 Armada-beat-Cortex 1v1s, faction read from the commander):

| Window | Winners' army metal per game | Winners' mix | Anarvā |
|---|---|---|---|
| 0–4 min | 559 | Pawn 45%, Rover 25%, Blitz 18%, Tick 9% | 233: Pawn 73%, Centurion 19% |
| 4–8 min | 2251 | Blitz 42%, Pawn 29%, Mace 8%, Stout 5% | 1180: Centurion 61%, Pawn 37% |
| 8–12 min | 4590 | Blitz 28%, Stout 25%, Pawn 10%, air ~9% | 3949: Centurion 72% |
| 12–16 min | 6478 | Stout 32%, Mace 13%, Blitz 13%, air ~16% | 4841: Centurion 62%, Mace 25% |

What this says, as reasons (the AI never reads these tables): winners field a large army of cheap, fast units early,
from both a bot lab and a vehicle plant; they spread it to scout and raid, then concentrate one main squad that holds
their own half and pushes only when ahead; their core units are fast enough to reach where raids come. Squad and army
lines: `[REPLAY] SQUAD`, `[REPLAY] ARMY` (analyzer), `[ANV-SQUAD]` (Anarvā).
