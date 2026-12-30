# Models, each checked against the engine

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

## The economy simulator

![The simulator against v1a95: every 5 game seconds the AI's 30 s forecast of its metal and energy stores, against what the stores did](../simulator.gif)

*v1a95 (Angel Crossing 1.5.1): 232 forecasts, mean error 30 s on of 466 metal and 922 energy; the energy forecast is too
low by 684 on average. Orange is the forecast made at the clock, faint orange the ones before it, blue the store the
harness measured. Regenerate with `cargo run --release --example sim_check -- ../runs/<run>/g00 30 --paths
../runs/<run>/sim_paths.csv` (in `core-rs/`), then `python tools/make_sim_gif.py --run <run> --every 3`.*

A player reads the bars and works out the next half-minute in their head ("start the lab now and energy runs dry in
20 s"). Anarvā does the same with a model: `core-rs/src/brain/sim.rs` plays our economy forward second by second by the
engine's own rules, from the state `Brain::sim_state` reads off the live game.

- A job starts when its builder reaches the site, and draws build power × cost / build time of each resource.
- A job short of energy waits, and no later job takes that energy from it: only one that takes none goes before it
  (`Flow::takes_energy`, 2026-12-30). A radar is needed from their first fighter on (`Pick::from`), not at once.
- A shortage is shared in turns, not given to the oldest: the income comes in a lump each half second (the slow update), and frame after frame every builder that can pay a whole step takes one, in creation order, until the lump is gone (Recoil `CUnit::AddBuildPower`, a whole step or none; v1a42 0:25-0:55, the store empty with one producer: the commander got 18% of its steps and the Vehicle Plant 19%, where oldest-first gave the commander all and forecast its extractor in 17 s; it took 33); the upkeep is cut by its share, and an extractor's unpaid upkeep costs its metal (`CUnit::SlowUpdate`).
- A finished producer adds its income (an extractor over an old one the difference, `extracts_more`); a finished converter adds
  what it converts (`Flow::conv_e`), of energy above the store's level only; a finished lab starts drawing for what it makes. A planned building's upkeep (an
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
- A free builder takes the first job of the order whose energy will be there by the time it is built (`e_pays`: the store
  and the net income until then, less what running jobs draw); jobs passed over stay on offer, and it waits only when none
  can be paid. Before, it began the next job and starved on it, as the real game doesn't: Cortex's opening put its plant
  before any extractor (v1a185 f=2).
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

**A worn cloak** (`cloak_price`, 2026-12-26) counts in the upkeep at the game's moving price only past the speed the game
calls moving (the root of 0.2 elmos a frame), else at the standing one. The look's price is held for the whole forecast.

**Builders on low priority** (`Flow::low`, 2026-12-26; the `-` after a flow's rank in the log). BAR's
`unit_builder_priority.lua` lets a builder on low build only out of what the ones on high leave, less a margin
(`State::low_margin`). The model does the same: the high ones share first, the low ones get the rest, smallest draw
first. Planned jobs and labs-to-be have no switch yet and count as high. How far the forecast can be relied on, in team
games no further than guessing that the stores stay as they are, is in PROGRESS.md (*Builders on low priority*).

## The world model: games in memory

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
the def's speed, sight and radar, and combat (each weapon's damage to the target's armour class x salvo x projectiles a shot, per reload, at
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

A walk whose two ends no ground joins (a building site on a ledge in a cliff) is measured on the larger of the two grounds: the end on the
smaller one is moved to the nearest place on the larger, the last bit is the straight line (`Coarse::foot`, `start::walk_field_to`; v1a197:
a Tidal Generator on a ledge told as 10 s, walked in about 64).

## Engine parity: our models against the engine's C++

Each model of an engine rule is compiled against the engine function it copies: `tools/parity.py` cuts the function
out of the engine source the games run (`ref/recoil`, tag 2026.09.03), verbatim, compiles it with g++ and sends both
the same cases. It covers the ground speed of every move class (`CMoveMath::{Ground,Hover,Ship}SpeedMod`,
`MoveDef::GetDepthMod`), the wind frame by frame (`EnvResourceHandler::Update`), the wind forecast (the engine's walk
run 4,000 times) and the flanking bonus hit by hit (`CUnit::GetFlankingDamageBonus`, with the engine's `isqrt`). Its first run found the forecast 0.4-0.5 high: the engine blends the wind's vectors between
readings, not its strengths. Details under [`parity.py`](tools.md#paritypy-core-rsexamplesparityrs-our-models-against-the-engines-own-c).

## The decision replay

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
