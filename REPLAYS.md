# Replay library

Every strategic claim in Anarvā is checked against replays and cites them ([CLAUDE.md](CLAUDE.md) §1).
This file says what the library holds, where the parsed data lives, and which findings rest on which set.

## What a winner's base is made of, and ours (2026-12-31)

Owner: "you keep watching real player games but you never take any notes really, your base composition has not changed ever". Measured with `runs/kept/space_2026-12-31/bases.py`: buildings standing, a player, the
winners of recorded team games (3-5 a side, all maps; 19, 14 and 10 sides at 10, 15 and 20 min) against our 4v4s.

| At 20 min, a player | Winners | v1a215 | v1a231 | v1a254 | v1a258 |
|---|---|---|---|---|---|
| Construction Turrets | 9.6 | 1.0 | 0.5 | 3.0 | 1.2 |
| Wind and Tidal | 43.0 | 13.0 | 11.5 | 8.8 | 13.8 |
| Converters | 9.3 | 4.0 | 3.0 | 5.0 | 3.0 |
| Solars | 6.2 | 11.2 | 9.5 | 9.2 | 12.8 |
| Fusion and geothermal | 0.7 | 0 | 0.2 | 0 | 0 |
| Plants | 1.8 | 3.0 | 3.0 | 2.8 | 2.0 |
| Extractors, basic and advanced | 9.3 | 7.0 | 6.7 | 8.2 | 7.3 |
| Towers | 11.8 | 10.5 | 4.8 | 11.5 | 8.2 |
| Metal in all of it | 16,193 | 9,553 | 7,126 | 9,262 | 10,126 |

- The remark holds: over 43 versions the shape of our base is the same. The winners put their build power into Construction Turrets (2.8 at 10 min, 5.1 at 15, 9.6 at 20), we into more plants.
- **Few turrets are not our lack of build power** (`power.py`): without plants we have 43-80 build power per metal a second at 10-20 min in v1a254 and 20-42 in v1a258, the winners 26-43. They hold it in turrets (9.6 at 20 min) and
  7.4 constructors, we in 10-11 constructors and more plants. So "more turrets" alone answers nothing; a turret in place of a constructor or of a second plant might (not tested).
- Why so few are built: in about 90 % of our builders' choices 5:00-30:00 none is priced at all. `decided()` leaves turrets out as soon as metal or energy is short, over half of all choices. Where one is priced it is mostly
  above zero and often first (v1a258 25-35 min: 58 of 100).
- **The gap is income after 10:00** (`income.py`, medians; the mean at 15 min, 60, is one game's 268): winners 27 metal a second at 10 min, 34 at 12, 39 at 15, 53 at 18; ours 24-25 at 10 and 27-28 at 15. At 15 min they have
  7.0 basic and 1.1 advanced extractors and 5.2 converters, we 7.8-10, 0.8-1.2 and 2.2-4.5. What makes up the difference isn't worked out yet (reclaim and richer spots aren't separated).
- **Where the metal goes, 8:00-15:00** (`built.py`, 14 winning sides; much the same total a player, 13,704 against our 11,791-13,452): constructors 5 % against our 11-17 %, energy 13 % against 7-9 %, towers 12 % against 3-5 %,
  advanced plants 10 % against 10-22 % (four of them in v1a258), fighters 43 % against 41-50 %.
- **Constructors** (`builders_lost.py`, a player, without the Commander): winners have 4.6 at 8:00, make 3.8 (669 metal) and lose 1.8 to 15:00; we have 7.2-8.2, make 6.0-8.2 (1,334-2,230 metal) and lose 2.8-5.0. The largest single
  item of v1a256 is nine Advanced Construction Vehicles, bought by each player apart. (BARb makes 6-10.)
- **Wind generators come in rows.** Winners of seven recorded team games with a mean wind of 8-12.5: one builder raises 7.5 in a row, 48 apart, 95 % of them in rows of three or more; 19.5 a player by 10:00 beside 4.8 Solars.
  One walk, then the same job again beside it. Ours raised 1.0-1.3 in a row (v1a254-258; `runs/kept/wind_2026-12-31/rows.py`).
- **Advanced constructors, a team of four, by 20:00** (medians; ten recorded team games, `runs/kept/space_2026-12-31/adv_con.py`): winners made 5, the first at 11.3 min, for 17 advanced extractors.
  Ours in v1a254, 256 and 258: 14, 22 and 17 for 9, 20 and 18. More constructors didn't upgrade more: nothing paid for the work.
- Not evidence of a cause: the winners' maps are mixed and ours is mostly Salt Reef, so wind against Solar depends on the map. Construction Turrets and plants don't.

## Layout

| Where | What | Count |
|---|---|---|
| `ref/lib/<format>/` | recent games of the official leaderboard's players (Season 3, ~400 players on 4 boards), built by `tools/build_library.py`; formats 1v1, 2v2, 3v3, 4v4, big (5v5+), ffa, teamffa, uneven | 500 (107 are 1v1) |
| `ref/lib/index.json` | per replay: id, file, format, map, minutes, players with skill and faction, winners, top players | 500 entries |
| `runs/replays.db` | the parsed data (below) | grows as replays are played |
| `runs/replay_logs/<id>.txt.gz` | the analyzer's raw lines per replay | one per played replay |
| older sets: `ref/top_replays/`, `ref/top_team_replays/`, `ref/vsbots_replays/`, `ref/vsbots_solo/` | early duel, team and humans-vs-bots downloads | 24, 9, 15, 12 |

`.sdfz` files and the database are not committed; `tools/build_library.py` rebuilds the library.

## The replay database

`tools/replay_db.py run` plays every replay in the index once, headless, with the analyzer widget
(`tools/replay_harness/LuaUI/Widgets/zz_replay_analyzer.lua`), and stores it in SQLite. It skips replays
already stored, so a restart never replays anything; 1v1 goes first.

| Table | Contents |
|---|---|
| `replays` | id, file, format, map, minutes, winners, status (`done` / `nodata` / `noengine`), end frame |
| `teams` | team, ally, side, player name, skill, won |
| `stats` | every minute per team: metal/energy income, current, storage, expense; army / defence / eco metal; units, constructors, build power, extractors and their income, factories |
| `built` | every finished unit: frame, team, unit, metal, tech level, air/sea/static/builder/armed, range, factory flag, position |
| `dmg` | damage and metal killed by attacker unit vs victim unit |
| `comm`, `cbuild` | commander every 5 s (position, distance from start, hp, command, armed metal around), what it built and where |
| `events` | first hit, commander death, end, winners |
| `motion` | combat units' speed and turn use per minute and kind |

Commands:
- `python tools/replay_db.py status`: progress per format.
- `python tools/replay_db.py ingest <playback dir> --id <id>`: parse an existing playback.

Before 2026-11-25 the analyzer died at the first kill in every replay (helpers declared after the callins
that used them), so earlier playbacks carried almost no data.

## The deep capture (2026-11-30)

The same playback also writes `LuaUI/Config/replay_deep.tsv` (BAR lets user widgets write only under
`luaui/config/` and `luaui/widgets/`). `replay_db.py run` gzips it to `runs/replay_deep/<id>.tsv.gz` and ingests
it into `runs/replays_deep.db`. A schema change re-ingests from the kept files (`tools/replay_deep.py reingest`; `redamage` redoes the
damage table alone) and
never plays a replay again. `python tools/replay_db.py deep` plays once more the replays done before the capture
existed (`--map <name part>` only that map's). Unit ids are lives (`u`, the order of creation): the engine reuses the ids of dead units.

| Table | Contents | How often |
|---|---|---|
| `d_unit` | every unit life: type, team, builder, place, created / finished / died, killer, weapon, death place | each event |
| `d_given` | unit given to another team | each event |
| `d_cmd` | every order: unit, command (or `build:<unit>`), params, options (shift = 32), player, source (`player` / `lua` / `engine`) | each order |
| `d_queue` | the whole order queue, shift-queued orders included, and factories' production queues | each change |
| `d_state` | fire / move / repeat / cloak / on-off / trajectory states, active, armored (a closed solar), stunned, cloaked, carrier, what it builds, its weapon target, experience, its own metal and energy made and used, shield, stockpile, rules params | each change |
| `d_pos` | every unit: place, height, hp share and absolute, build progress, heading, velocity, which ally teams see it (sight / radar bits) | every second |
| `d_dmg` | damage by attacker, victim and weapon (paralyse apart) | summed per second |
| `d_shot` | a weapon fired (its reload frame changed) | each shot |
| `d_res` | team metal and energy: current, storage, pull, income, expense, share; wind | every second |
| `d_vision` | per ally team a 256-elmo grid of the map: sight and radar | every 10 s |
| `d_teamrules`, `d_teamstats` | team rules params (the energy converter slider is one) and the engine's own team statistics | each change, every engine stats frame |
| `d_feat`, `d_spot`, `d_start` | wrecks and features with their metal and energy, the metal spots, the start positions | each event / once |
| `d_chat`, `d_ping` | players' chat, map points, lines and erases | each event |
| `d_map`, `d_terrain`, `d_ttype` | the map name and archive checksum, a 64-elmo grid of ground height, slope and terrain type every minute (explosions deform the ground), each terrain type's speed factor per move class | once / every minute |
| `unitdefs`, `movedefs`, `weapondefs` | unit facts, move class (max slope, depth, crush strength), weapons (range, reload, damage, area, speed, height bonus, type) | once per game version |

A replay stores the map's name and checksum, not its terrain: playback needs that exact map archive, and an updated map
is another archive with another checksum. The `MAP` line records the checksum, so a playback on a different map shows
up.

Damage attribution: BAR's widget handler passes user widgets only (unit, def, team, damage, paralyzer)
(barwidgets.lua `widgetHandler:UnitDamaged`). The engine sets the victim's last attacker before the event
(Unit.cpp `DoDamage`), so the widget reads it with `Spring.GetUnitLastAttacker`. The weapon is the attacker's
weapon that fired last.

Tools over it:
- `tools/replaylib.py`: the query library (`Replay(id)`: `build_order`, `economy`, `owned`, `unit`, `queue_at`,
  `off_periods`, `fights`, `apm`, `shift_share`, `seen`, `vision_share`, `ground`, `speed_vs_ground`, `chat`;
  `find(format=, map_like=, winner_side=)`).
- `tools/replay_view.py <cmd> <id prefix>`: `build` (building by building: start, finish, builder, distance from
  start, metal), `compare A:team B:team` (two build orders side by side with income), `eco`, `unit <u>`, `fights`,
  `apm`, `off` (closed solars and the energy lost), `seen`, `vision`, `ground`, `speed`, `chat`, `sql`.
- `python tools/replay_deep.py capture runs/<run>/g00/demos/<file>.sdfz`: one of our own games, stored as
  `ours-<run>`, so `replay_view.py compare ours-<run>:0 <winner id>:<team>` lays it next to a winner's.

## How the 1v1 winners move their armies (deep capture, 2026-12-08)

`python -I tools/army_moves.py` over the deep-captured 1v1s: 15 winners and 15 losers on 14 maps, plus the Comet
Catcher Remake 1.8 games, against our seven real 1v1s on Comet Catcher (v1a04-v1a10, `--ours ours-v1a04:0,...`). The
army is the ground army (armed, mobile, no builder, no commander, air apart). Each minute: its metal; `front`, its
metal-weighted place on the line from its start (0) to the enemy's (1); `tip`, the furthest group holding a tenth of
its metal or more; the number of such groups; and `fight`, where its damage landed on that line. (`d_start` reads 0,0
in every capture so far; the start is where the commander appeared, as `replaylib` has it.)

| Minute | Winners: front / tip / fight / groups | Losers | Ours (v1a04-v1a10) |
|---|---|---|---|
| 4 | 0.45 / 0.82 / 0.69 / 3 | 0.35 / 0.61 / 0.63 / 2.5 | 0.36 / 0.77 / 0.05 / 2 |
| 6 | 0.38 / 0.67 / 0.70 / 2 | 0.39 / 0.70 / 0.37 / 3.5 | 0.08 / 0.15 / 0.23 / 2 |
| 8 | 0.49 / 0.71 / 0.73 / 2 | 0.27 / 0.34 / 0.46 / 2 | 0.15 / 0.29 / 0.25 / 2 |
| 10-20 | (most 1v1s end by 10) | | 0.10-0.18 / 0.10-0.25 / 0.15-0.35 / 1 |

- **Winners fight on the enemy's half.** Their damage lands at 0.6-0.75 of the way to the enemy start from minute 4;
  the losers' at 0.35-0.5, ours at 0.05-0.35 all game. The army's centre stands near the middle (0.4-0.5), on its own
  side of it, and the leading group well past it (0.6-0.8).
- **Winners hold the ground they took.** A pull-back (the centre 0.15 or more back in a minute after taking more than it
  dealt) came in 2 of 15 winners' games and in 10 of 15 losers'.
- **Winners keep 2-3 groups**, the largest 40-60% of the metal; ours is one body (largest share 0.9-1.0) from minute 15.
- **What the damage hits** (first 15 minutes, the army's damage by victim): winners 56% their army, 19% constructors, 10%
  buildings, 8% turrets, 7% extractors; losers 67% army; ours 87% army, 7% constructors, 4% extractors.
- **On Comet Catcher.** 57d1df6a ([APM]Hellontoast beat AgentOG, 10:06): Hellontoast held its half (front 0.2-0.28)
  while AgentOG pushed to 0.5-0.6 and fought on Hellontoast's side to 6:00; once ahead at 8:00 (3506 metal of army
  against 1920) it moved out: front 0.49-0.64, the tip past AgentOG's start (1.07-1.11), its damage at 0.57-0.85.
  18a2046b ([MADO]Artur91 beat Hellontoast, 14:30): the winner's army was the smaller most of the game (2042 against
  2090 at 8:00, 2651 against 5120 at 13:00); its centre stood at 0.3-0.4 while one of 3-4 groups reached the enemy start
  again and again (tip 0.92-1.12 at 2, 3, 8, 9, 10 and 13 minutes), and its damage landed at 0.6-0.9.
  ea25036b ([APM]Hellontoast beat Artur91 again, 18:00) went the other way round: Artur91 pushed (centre 0.44-0.66,
  tip 0.94-1.13 from 9 to 16 minutes, damage at 0.72-0.89) and took more than it dealt at 12, 13, 14 and 16 minutes;
  Hellontoast stood at 0.07-0.37 and fought at 0.1-0.4 with 2-4 groups, pulled back at 6, 7 and 10, and won on its
  own half with the larger army (4015 against 4700 at 16:00, then Artur91's attack spent). So the place is not the
  rule: a player moves out when the fight there pays (ahead, or the enemy spread), and holds when the enemy must come
  to it at a loss.
- **Ours:** v1a10 (loss 35:46) had more army than every same-map winner from 12 to 26 minutes and stood on `defend` 90%
  of its decisions, at 0.1-0.2: the attack read `killed=2412 home_lost=4991` (f=40027, ours 24,579 against 6,917).

The reasons, for the AI (never the numbers): the army is worth most where it takes and denies (their constructors
and extractors die there, their army must come through it to reach ours), and a lead not used is a lead their income
closes. A player holds its half while behind and moves out when ahead; what it leaves at home fights any raid that comes.

Turned into a decision (army.rs `eval`, 2026-12-08): the attack's cost of the raid at home was counted (`home_lost`, the
rest of their army hitting our base for `raid_t`), but not what the raid costs them: what stays home kills those raiders
(all of them in `raid_t` when stronger, else the square law's share), now `raiders` in the attack's value. Replayed on
v1a10's tape (`decide ... --to 23:00`): the army attacks 67-98% of decisions at 17-22 minutes against the game's own
2-10% (`defend` 90%+). In memory (self-play, both teams carry it; three distinct games from the v1a04-v1a10 tapes) it
moved out earlier (12:00 against 15:00) and the games ended later in two of three (18:25 -> 23:32, 20:40 -> 28:27;
26:19 -> 22:46): the earlier attack fought at the middle claims at a trade of 60 killed for 63 lost (12-17 minutes,
against 74 for 38 standing there in `defend`). The open gap is the one ea25036b shows: whether the fight at the place
pays, not only whether the army is the larger.

## Categories are discovered, not assigned

No category is written down in advance: a hand-made label ("eco boom", "turtle") decides what the games
are allowed to show, the same mistake as a fixed threshold. Categories come out of the data:

1. **Features, not labels.** Every player-game becomes a vector of measured features (economy curve, army
   composition by kind and tier, defence share, tech timings, expansion, commander behaviour, first
   contact) plus the context as numbers (team size, map size, chokiness, water share, faction).
2. **Clusters from the data.** Features are standardised and clustered without supervision; the number of
   clusters is chosen by fit (BIC), not fixed (`tools/cluster_replays.py`).
3. **Description afterwards.** Each cluster is described by the features that set it apart.
4. **Findings are per cluster,** with the member replays listed.

## Findings and the sets they rest on

| Finding | Set | Where |
|---|---|---|
| 1v1 winners by minute: extractors 3.4 / 9.0 / 14.1 / 20.1 / 23.6 and constructors 3.7 / 7.3 / 12.7 / 20.2 / 29.4 at minutes 2 / 4 / 6 / 8 / 10; second factory by minutes 6–8 (factories 1.4 at 6, 2.0 at 8, 2.7 at 10); army 593 / 1185 / 2756 / 4460 at minutes 4–10 | 61 1v1 games, `runs/replays.db`, 2026-11-25 | README status table |
| 1v1 openings: 6–8 energy plants in the first 14 builds; 120–190 E/s at minute 2 | 1v1 Eye of Horus (Aqo vs Baldric) and Pinewood Derby (PRO_Jamerz vs PLT_Atosty), 2026-11-23 | issue #86 |
| 1v1 losers trail the winners on extractors from minute 4 (6.5 vs 8.0 at 4; 11.8 vs 22.2 at 8) | first 11 1v1 games in the DB | issue #82 |
| Commanders leave the start at ~3 min; in 1v1, median 300–1160 out over minutes 3–11; in team games 1400–2900 out | 60 replays: 24 duels, 9 team, 27 vs bots (runs/comm_study, 2026-11-24) | STRATEGY.md §30 |
| BARb's commander stays 350–450 from start all game and dies there (76 of 168) | the same 27 vs-bots replays | STRATEGY.md §30 |

## Milestones of the 1v1 winners (replays.db, 107 winning players, 2026-11-26)

When each milestone first appears (minutes), and in how many of the 107 games it appears at all:

| Milestone | Games | Median | 25%-75% |
|---|---|---|---|
| First lab or plant | 103 | 1.1 | 0.9-1.2 |
| First construction turret | 102 | 4.7 | 3.7-5.7 |
| First T2 factory | 41 | 12.7 | 9.7-16.0 |
| First T2 extractor | 34 | 14.9 | 11.1-17.2 |
| First fusion | 24 | 16.6 | 13.2-20.7 |
| First advanced fusion | 9 | 18.2 | 17.4-18.8 |
| First T3 gantry | 12 | 26.3 | 24.3-30.8 |
| Juggernaut / Behemoth / Titan | 1 each | 41 / 46 / 33 | - |

Most 1v1 games are decided at T1 (only 41 of 107 winners build a T2 factory): expansion, the first construction
turret by ~5 minutes and the T1 army decide them. Query: first `built` frame per (replay, team) for the unit names
of each milestone, 1v1 winners only.

## A winner's build into the late game (2026-12-24)

Owner: "i bet you didnt even watch a real player build order into the late game even once". Reasons to weigh, never an order
to copy ("no static build"). `built.frame` is when a building was **finished**.

PRO_Hayaji (skill 50.96, Cortex), won, Canis River v1.4, replay `e6a9f96ad9cf95314782fe39a7dbdea8`, team 1, 36.8 minutes.
First Vehicle Plant 1.3 min, Bot Lab 12.6, Advanced Vehicle Plant 20.1; Construction Turrets at 5.5, 7.3, 11.8, 14.8, 19.2,
19.4, 19.4, 19.6, 19.6.

| Minute | Metal | Energy | Army metal | Constructors |
|---|---|---|---|---|
| 3 | 14 | 160 | 354 | 4 |
| 6 | 24 | 282 | 1314 | 6 |
| 9 | 22 | 318 | 2332 | 8 |
| 12 | 29 | 549 | 3360 | 8 |
| 15 | 52 | 604 | 6166 | 26 |
| 18 | 46 | 850 | 12495 | 27 |
| 21 | 58 | 1381 | 19089 | 38 |
| 24 | 110 | 2343 | 19282 | 33 |
| 27 | 378 | 3390 | 15722 | 40 |
| 30 | 206 | 4613 | 29026 | 56 |
| 33 | 233 | 5761 | 31531 | 53 |
| 36 | 252 | 5363 | 28509 | 59 |

Extractors without a pause to 18:00 and cheap fighters from one factory; then turrets, one advanced plant, and at once 9
Advanced Metal Extractors by 24:00 and 11 more by 27:00; then fusion and Scorpions, then T3.

Other long 1v1 winners: extractors and constructors by 5/10/15/20 minutes, first advanced lab, Advanced Metal Extractors
within 4 minutes of it.

| Replay, team | Extractors | Constructors | Advanced lab | Upgraded in 4 min |
|---|---|---|---|---|
| 56acec6a, 1 | 14/28/30/31 | 5/7/11/13 | 11.0 | 8 |
| af90f76a, 1 | 17/32/38/38 | 7/11/32/41 | 14.3 | 11 |
| e6a9f96a, 1 | 9/29/56/66 | 6/10/30/46 | 20.1 | 9 |
| 89b3016b, 1 | 12/27/32/38 | 7/12/28/53 | 19.5 | 6 |
| 3f78046b, 0 | 15/35/54/83 | 5/7/12/32 | 20.8 | 0 |

Ours, v1a94 (Legion, Pinewood Derby, 18 spots, lost 42:07): extractors 6/9/10/12, constructors 4/7/10/16; an Advanced Bot Lab
begun 8:29 and never finished, the first advanced plant done 23:24, the first Advanced Metal Extractor 28:02. Another map:
Pinewood Derby has only two 1v1 replays, 8.6 and 9.7 minutes long. 7c57046b is a modded game and is left out.

## Squad formation in contact (#116, 2026-11-26)

`[REPLAY] FORM` (analyzer widget): per type in a team's biggest squad, its count, weapon range and mean distance to the
nearest armed enemy. Played back: 4 Armada bot-lab 1v1 wins of 14+ minutes (`runs/formplay/`: Gasbag Grabens x2,
Devil's Postpiles, Feast of Hades); both teams, snapshots where the squad was in contact (nearest enemy within twice its
longest range). Small set: a lead, not a rule.

| Type | Range | Snapshots | Median distance behind the squad's front | Mean count in squad |
|---|---|---|---|---|
| Pawn (armpw) | 180 | 29 | 0 | 6.5 |
| Blitz (armflash) | 180 | 15 | 0 | 6.5 |
| Pyro (corpyro) | 230 | 23 | 0 | 3.1 |
| Fido (armfido) | 650 | 11 | 63 | 8.5 |
| Mace (armham) | 380 | 10 | 161 | 10.9 |
| Can (corcan) | 275 | 8 | 181 | 2.9 |
| Samson (armsam) | 700 | 3 | 457 | 2.0 |
| Morty (cormort) | 850 | 50 | 0 | 8.8 |

- Short-range units lead; longer-range units stand behind by roughly the range they have over the front - each fights
  from its own reach. (Morty at 0: in these snapshots it was the squad's only type.)
- Big single-type squads are normal (Morty ~9, Mace ~11, Fido ~8.5): a ball of one type is not the fault in itself; ours
  failed because it walked into fire without fighting (ops ending "target gone", 3800-7000 metal lost for 0 killed, mm1).
- Next to measure: winners vs losers separately, and how often the main squad holds versus chases.

## Where the metal goes in the first 8 minutes (2026-11-26)

Metal of everything built by 8:00, by category: 24 Armada bot-lab 1v1 winners (replays.db, unit costs from `built`)
against three of our games vs BARb hard (en8, rp2, kt1; Comet Catcher, Armada vs Cortex).

| Category | Winners (median) | en8 | rp2 | kt1 |
|---|---|---|---|---|
| Army | 3242 | 699 | 1122 | 1107 |
| Constructors | 1050 | 1210 | 680 | 660 |
| Extractors | 950 | 600 | 600 | 650 |
| Energy | 1858 | 2480 | 2015 | 2560 |
| Labs + caretakers | 1320 | 960 | 500 | 1420 |
| Towers + radar | 652 | 60 | 145 | 205 |
| **Total** | **~9070** | 6009 | 5062 | 6602 |

Winners spend ~45% more by 8:00 (more extractors: ~19 vs our ~12) and put 36% into army against our 12-18%; we put more
metal into energy than they do in absolute terms.

## Who builds what in the first 8 minutes (2026-11-26)

24 Armada bot-lab 1v1 winners (replays.db `cbuild` for the commander, `built` for all): by 8:00 a median of 19
extractors and 31 energy buildings. The commander builds 16.5 of the 31 energy buildings and only 4 of the 19
extractors; constructors take 15 extractors. The reason (comparative advantage): the commander is the best builder per
second and the costliest unit to lose, so it builds at base where nothing needs walking; the fast, cheap constructors
claim the spots. Ours did the reverse (rc1: commander picks 155 extractor, 87 solar).

## Our fights against BARb's, in contact (dr2 played back, 2026-11-26)

| | Anarvā | BARb |
|---|---|---|
| Median squad size in contact | 15.5 | 17 |
| Composition | Pawns only (range 180), ~14.5 | Brutes (350) ~11, Mists (700) ~5, Pounders (315) ~4.5, Incisors (230) ~3, Wolverines (710) ~1 |
| Median distance to the nearest enemy | 316 (outside our own 180) | 1050-1400 (outside our reach) |

One short-range type in one ball against a mixed squad that fights from range: BARb's rockets and artillery outrange the
Pawns four times over and shell them without entering their reach (owner: "1 unit type bulked in one ball").

## What kills BARb's unit types in Armada wins vs Cortex (2026-11-26)

replays.db `dmg` (attacker type -> victim type, metal killed), 28 1v1 games an Armada player won against Cortex. For
understanding why players pick units (CLAUDE.md: the AI never reads such a table; it decides from unit facts live).

| Cortex unit | Killed most by (metal killed) |
|---|---|
| Pounder (corlevlr) | Bulldog 12320, Stumpy 9900, Annihilator 5720, Beamer 5280 |
| Brute (corraid) | Bulldog 32195, Stumpy 24205, Janus 14805, Thor 11515 |
| Incisor (corgator) | Blitz 17040, light laser tower 14160, Stumpy 7440 |
| Mist (cormist) | Annihilator 930, Bulldog 620, Stumpy 465 |
| Wolverine (corwolv) | Spider 850, Fido 510, Beamer 340 |

Winners answer Cortex with vehicles (Stumpy, Blitz; Bulldog at T2) and towers (light laser vs Incisors, Beamer vs
Pounders) - not Pawns. Our Pawn/Tick army traded 0.65 / 0.28 (tr1, [ANV-TRADE]). The reason to transpose: armour and
health that soak a range gap (Stumpy) and speed that closes it (Blitz), judged from unit facts against the mix seen.


## Replay view: [AoW]Vritrasura vs Anarva, Supreme Isthmus v2.1 (2026-11-27_01-42-56-937, owner's friend game)

Building by building (runs/friend2, BUILT lines; distances from start):
- **Vritrasura:** extractors 11/19/29 s (178-202), 2 solars, wind, bot lab 70 s; constructors 79/102/125/171/184 s then ~10 more by 5:45, 2 rez bots; extractors claimed across the map by 6:00 at 904-4709 (13 by 6:00, 39 all game, 22 upgraded to moho); energy 54 winds, 12 advanced solars, 4 fusions; 29 construction turrets; air plant 7:19, advanced lab 10:41, two T3 gantries 15:32 and 21:57. Army: a few Warriors early (31 all game), 192 Ticks, then Marauders, Razorbacks, Vanguards.
- **Anarva:** extractor 12 s, then 5 winds, extractors 66/77 s; vehicle plant 114 s AND bot lab 134 s; 1 constructor by 5:40; Pawns/Blitz stream from 2:30; 13 extractors all game, 0 mohos, 0 fusions, 8 construction turrets; advanced lab 17:09 (42 failed starts); factories idle 13:45-25:00 (lost orders).
- **The reason (not the numbers):** expansion is the first investment - constructors back to back to every reachable spot, the army only what holds that spread (cheap raiders), then scaling (mohos, fusion, build power that spends the income), tech when the economy carries it. Our constructor value must see the far spots paying; a second T1 factory only when it adds what the first can't.

## 1v1 winners' lab output by 3:00 (replays.db, 107 winner team-games, 2026-11-27)

Built table, frames <= 5400, mobile non-commander units by the winning team (q1 / median / q3):
- first armed (non-builder) unit: 76 / 95 / 117 s
- constructors before the first armed unit: 0 / 1 / 2
- constructors by 3:00: 2 / 3 / 4
- army metal by 3:00: 234 / 341 / 430

Reason (not a target): the lab interleaves - one constructor, then army ready for the first raid (~95-135 s), constructors
mixed in after; the commander carries the early economy. Anarva (swe100-105): 3 constructors first, first armed unit
150-196 s, army 54-162 by 3:00.

## 1v1 bot-lab winners' expansion to 4:00 (replays.db, 60 winner team-games whose first lab was armlab/corlab, 2026-11-27)

q1 / median / q3 by frame 7200: extractors 6 / 8 / 10; of them by the commander (cbuild) 3 / 3 / 4; constructors 4 / 5 / 6;
the commander's farthest point from its start 90 / 322 / 1392. Reason (not a target): the commander takes the near three, the
lab keeps two streams going - constructors that claim the rest and the army (~341 by 3:00) - at a total the income carries.
Anarva (swe108-115): extractors 4-7, constructors 3-4, the lab metal-stalled.

## 1v1 winners' opener: extractors before the lab (replays.db, 106 winner team-games, 2026-11-27)

Static builds before the first factory: extractors q1/median/q3 2 / 3 / 3 (3 in 66 games, 2 in 16, 1 in 11); energy 2 / 3 / 4;
the lab stands at 56 / 64 / 72 s. Commonest orders: MMMEEL (17), MMMEEEL (11), MMEEEL (7). Reason (not a target): the lab
draws ~4.8 M/s and runs on what the income gives it after the commander's own building - three extractors first is the
income it runs on. Anarva (swe94-130): extractor, solar, lab at 45 s.

## Replay view: humans vs 3 BARb hard (handicap 50), Supreme Isthmus v2.1 (vsbots, 2026-11-27_02-12-14-673)

`ref/lib/vsbots/2026-11-27_02-12-14-673_Supreme Isthmus v2.1_2026.09.03.sdfz`, 3v3: [AoW]Vritrasura, biong, CZAF_OsKaR
(Armada) against three BARb hard_aggressive at +50%. Recorded winners: the humans. replays.db id 82c774bb. Format vsbots: a
finding here carries to 1v1 only if 1v1 replays show it too.

- **BARb was far ahead for 40 minutes.** Ally totals by minute (humans | BARb): 10:00 army 2028 | 9715; 20:00 29887 |
  29193 (the humans caught up); 30:00 35114 | 169821; 33:00 the humans' army breaks (16938, then 292 at 35:00), extractors
  12 -> 0 by 40:00. Commanders died at 14:30 (biong) and 28:17 (Vritrasura). From 35:00 only OsKaR is left, in the corner
  (x 300, z 11600), behind walls and towers (`def` 2250 -> 96100 by 69:00: Fortification Walls, Annihilators, Beamers).
- **BARb never finished him.** 35:00-70:00 BARb's army rose from 384k to 2.54M metal (3300 units), while its three
  armies stood in the middle of the map: centres (5000-7600, 4900-7200), 5000-10000 from the last enemy base, orders mostly
  `idle` (70:00: team 3 idle 735 of 761, team 4 idle 452 of 557, team 5 idle 436 of 481). Nobody attacked for 35 minutes.
- **Why (the code that decides, `AttackTask::FindTarget`):** each attack task takes an enemy group only when *its own*
  power plus our influence already at the target beats that group's influence. BARb splits its army into many small
  tasks; none of them alone beats a fortified base, so every task falls back to the front position
  (`FallbackFrontPos`) and stands. The whole army would win; no single task is allowed to try. Anarvā has the same
  test (power of the task + ally influence at the target), so it has the same blindness: an army 10x the enemy's in
  total, split into tasks, sits at home. Matches swe160 (army 550 vs 215, lost the damage share) and swe164 (770 vs
  480, 0 kills). Issue #124.
