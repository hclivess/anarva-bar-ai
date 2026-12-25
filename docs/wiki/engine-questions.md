# Engine questions: the rule, the checks, the plan

How Anarvā asks the engine, how it is counted offline, and why a builder keeps its plan. Everything about it is on this
page.

## In short

Anarvā sees the game only through the engine's callback table: every unit's position, every def, every path length,
every build check is a question to the engine, and each one costs time on the frame the game is waiting for. A player
reads the map once and looks again only where something happened; the AI is held to the same. Both this question layer
and the tape that records it are Anarvā's own, written with the Rust core (71aa2a5, 2026-12-01); nothing of it came
from BARb.

In short:

- A fixed fact (a def, the ground, the map, the wind's range) is read once and kept; a changing fact is asked again
  only for a named reason: an engine event, a building landing near it, or moving state read each update.
  Move types with the same move data (slope, depths, class, depth modifiers) share one ground: the pieces and fields
  are made once under the first of them (`Ground::canon`; 15 grounds for 25 move types, the pieces 0.9 -> 0.5 s before
  frame 0 on the vs113 tape, every start candidate and economy line the same).
- A walk ends where the walker can stand (a lab's door within its fighters' range, an army at the target's footprint).
- A builder keeps the rest of its best order as a plan (`[ANV-PLAN]`) and weighs every job again only when the game is
  not where the plan said it would be. A waiting builder is weighed again only when its inputs changed, and each
  re-weighing logs what moved (`[ANV-PLAN] ... weighed again: wrecks+base+enemies+claims+economy`).
- Who builds first when we are short is one side-wide decision at each round's end (`Brain::priorities`,
  `[ANV-PRIO]`): BAR's high/low build switch (`unit_builder_priority.lua`). Only begun jobs are ranked, by value per metal
  over the share still to put in, and the best are kept high while the income and the store over the horizon pay
  their full draw. The best of all goes first even where they can't pay it whole (9932d01: an extractor upgrade drew more
  energy than the whole income and was never first), and a resource a job doesn't draw never holds it back. The rest go low and build from what the high ones leave. It is decided again when any unit's work
  changes and when a frame is begun: a unit high on the work it had stays high until work worth more needs its place
  (the least worthy give way first, and only if that makes the room), and one left low is raised once its draw fits
  (`high_low`; until 2026-12-22 low lasted to the work's end, and 11 of 17 extractors in sim ev_2 took a median of 74 s
  against 20 s). Only a changed switch is sent, by the unit's own commander. Memory plays the gadget (`play.rs` `priority_update`). Owner, 2026-12-20: "unfinished at once
  and stalling is a death sentence ... this plus ignoring priorities".
- No frame cap (removed 2026-12-04): a long pick is not spread over frames; it shows in `perf_check` and
  `[ANV-TIME]` and is fixed by bounding it by what changed. `[ANV-SEARCH]` counts each builder's job searches a minute
  and how each ended (a job, help, reclaim, nothing while helping).
- It is checked offline on the decision tape: `decide <game> --check` (`[ANV-ASK]`, `[ANV-ASK-AGAIN]`,
  `[ANV-ASK-ALL]`) and `perf_check.py` (no frame over 33.3 ms, no fixed fact asked twice, no growth a unit).

The rule table, the measurements and every check follow.

## The rule, fact by fact

**The rule** ([CLAUDE.md](../../CLAUDE.md) §3, "Design for the budget and a real player's pace"):

| What | Read | Asked again when | Where |
|---|---|---|---|
| Unit and weapon defs | once at start | never | `defs.rs` |
| The kinds' names (`File_getSize`, `File_getContent` of `language/en/units.json`) | once at start, with the defs; on a tape from before 2026-12-23 the size reads as none and the codes stand in | never (a file of the game) | `names.rs`, `defs.rs`, `tape.rs` `w_file_content` |
| The ground (heightmap: 985,089 vertices on All That Glitters) | once at start | never | `world.rs`, `game.rs` |
| A wreck's def and its metal, energy, reclaim time | the first time the wreck is seen | never | `game.rs` `fdef` |
| What one of our units is and whose (`Unit_getDef`, `Unit_getTeam`) | the first time | its death or change of hands (`forget_unit`), its creation (an id read before as no one's, -1, is ours now), or a loss no event told (`World::refresh` asks the engine itself: `unit_def_now`, `unit_team_now`). The team is kept whatever it was, -1 included: kept only when found, every gone id was asked again at each look (gate11 replayed, 23:00: `Unit_getTeam@w.refresh` 853 of 858). An enemy's def is asked when it comes into sight: one that died out of sight tells no event | `game.rs` |
| A unit's facts, a wreck's def id, this update | the first time in an update | the next update (`forget_econ` at `EVENT_UPDATE` only: of 126,474 events on rs275, no answer changed within one update), or the unit's death or change of hands (`forget_unit`) | `game.rs`, `engine.rs` |
| Our team's income, pull and usage | the first time after a team update | the next team update (`TEAM_UPDATE`, 15 frames as measured: gate16's tape, 450 income changes, 167 at frame%30 == 1 and 283 at 15; Recoil's source reads 30 (`TEAM_SLOWUPDATE_RATE`), but kept for 30 the replay left the game at 1:00, so the engine BAR runs differs here and the tape decides. Between updates the income moves only with what makes it (gate16 17:00: metal income changed 5 times, each by one extractor's 1.1475), but reclaim, conversion and wind tell no event, so it is read each update; rs275: 0 of 2,548 pull changes and 7 of 2,818 income changes fell outside one). Usage is `resPrevExpense`, whose only writer is `CTeam::ResetResourceState` beside the other two (ref/recoil Team.cpp:262, TeamHandler.cpp:147); rs275's count of 247 of 2,905 usage changes off the update disagrees with that code and is re-measured on gate03. Read each frame, 2,280 of 2,330 a game minute were the answer it had (gate02 replayed, 18:00). Storage stays per unit change (`forget_storage`) | `game.rs` `team_flow` |
| A unit's moving state (velocity, build progress, position, health) | the first time in a frame | the next frame (`moving_seen`) | `game.rs` |
| A unit's most health (`Unit_getMaxHealth`) | the first time | a hit it lands (`forget_hp(u, true)`): experience, which scales it, goes to the attacker alone (Recoil `CUnit::DoDamage`). Let go on both sides of every hit, 222 of 302 were the answer it had (gate11 replayed, 23:00) | `game.rs`, `engine.rs` |
| The converter level (`mmLevel`) | the first time | never for an AI team: set at the gadget's start and changed only by a human player's message (`game_energy_conversion.lua`:273, 432-443). Asked each update, 225 of 225 a game minute were the answer it had (gate16 replayed, 17:00) | `game.rs` `mm_level` |
| A unit's last shot | told by `EVENT_WEAPON_FIRED` for each salvo under an attack order (Recoil `CCommandAI::WeaponFired`, CommandAI.cpp:1765-1808: `inCommand == CMD_ATTACK`; taped with the unit's id from 2026-12-05, `fire_told`, let go at our next order of it); otherwise the first time | its first weapon is reloaded (no shot can be newer before it), or, for a member with no enemy in reach at its last two micro looks, not before its next look that has one (`Brain::quiet`, `unit_shot_kept`) | `game.rs`, `brain/mod.rs` `micro` |
| A unit's order queue | the first time | we order that unit (`Game::command`: only its queue goes), an order of it is done or it falls idle, dies or changes hands (`EVENT_COMMAND_FINISHED`, `EVENT_UNIT_IDLE`...: `forget_orders`); and each update while an order we sent has not reached it (`orders_sent`: some 30-50 frames, no event tells it; a build until its own order is in the queue, or the Brain gives it up (read as lost, or the builder given another job: `order_given_up`), or twice the slowest arrival measured (`order_delay`, when the Brain reads it as lost); another order until the queue changes or the slowest arrival measured passes (a move resent to the place it had leaves the queue as it was: waited for until an event, 3,325 of 3,397 reads the same, gate06 replayed 16:00); an event of the unit no longer ends a build's wait (it tells the order before it done, not the build arrived: ended there, the build was seen held only at its resend and the slowest order grew 2 frames with each, gate06 `[ANV-DELAY]` 53, 55 ... 113); while waited for, the update after a full read asks the length alone and reads the queue whole only when the length moved or the queue held one order (the arrival is the only change no event tells, and it moves the length: appended one more, replacing one; read whole each update, the commander's 31 orders were 62 questions a frame for 330 frames, gate14 replayed 30:00 `Unit_CurrentCommand_getId@update` 9,024 of 9,024); a count asked while a build is waited for reads the queue whole, as only its content ends the wait: counted alone, a lab's count was asked again at every update, gate02 replayed, 18:00 `Unit_getCurrentCommands@cv.head` 1,424 of 1,426; and state orders that never enter the queue, such as set-target, fire state, cloak, priority, are not waited for). Until the game has told one finished order (a tape recorded before the event was read), at every event as before | `game.rs`, `engine.rs` |
| The enemy lists (`getEnemyUnits`, `getEnemyUnitsInRadarAndLos`) | each update | read each update for now; from 2026-12-05 the enemy's sight events (`EVENT_ENEMY_ENTER_LOS`/`LEAVE_LOS`/`ENTER_RADAR`/`LEAVE_RADAR`/`CREATED`/`FINISHED`) are taped with the unit's id, so a replay can judge keeping the lists between them (gate16 17:00: 59 and 60 of 120 the answer they had) | `engine.rs`, `world.rs` |
| The map's metal (`Map_getResourceMapRaw`) | the first time (`Game::metal_layer`, a `OnceCell`) | never: a fixed fact of the map | `game.rs`, `metal.rs`, `brain/mod.rs` (spots) |
| A build check at a site | the first time | a building lands near it (`ground_seen`) | `brain/econ.rs` |
| A build-site search (`Game::find_build_site`; **no engine question since 2026-12-13**: worked out in `build.rs` from the heightmap and the buildings we hold, see *Build sites* below) | the first time for (def, place, radius, spacing, facing); a search whose radius reaches the map's farthest corner from its place is kept as the answer at any radius (gate12 replayed: Geothermal searched map-wide at r=47,835 then 49,784, 14.5 ms each, for the none it had); a site the engine gave is also kept as its own answer from there at any radius (gate07: 304 searches from the site just checked, searches to 25:00 910 -> 696) | a building lands near it, or one of ours or theirs is gone within the search's reach (to the site found, or the radius when none, plus both bodies and the spacing, on ground the kind can use: as deep as its least water depth, a vent for a Geothermal; then one search on the freed ground says whether a square was freed for it. Not every kept site at any loss on the map: gate06 f=40935, 121 searches on one frame); a search not kept is a counted look of its own (`BUILD`: up to 137 in one frame uncounted, 35.7 ms, rs275 f=41180) | `brain/site.rs` `build_site` |
| A walk's length (a builder's, a lab's constructor, a scout's road, a lab site's door) | never: read off the ground model as the start's walks are (`path_len` -> `walk_len`), as time at full speed (each step x the engine's ground factor, `ground::speed_mod`: uphill slope, water depth, terrain type; read once with the ground), a field per walk end kept while in use and trimmed as below, and the length itself kept while in use (`ground_walks`:
the model has no buildings, so a walk on it is a fact of the map; read afresh, the lab's constructor pick walked the same
lab sites to the same spots at every spot news, v1a02 replayed 18:00-19:00 `walk_len` 37,317 -> 7,490); the engine is asked only for a move type the model has no ground for, kept until a building lands inside the walk's ellipse (`forget_ground`) and trimmed once the cache holds twice what it held after its last trim | - | `brain/econ.rs` `path_len`, `brain/start.rs` `walk_len` |
| The start's walks (the commander's and their box's, before frame 0) | never: read off the ground model (`Coarse` pieces of the slope map, a field per walk end, kept while in use; `walk_len`); the engine is asked only when the model has no ground for the mover | - (the start is chosen once) | `brain/start.rs`, `brain/ground.rs` |
| A def blocked by the game (`Team_getRulesParamString` `unitdef_blocked_<def>`) | once at load, for each def some builder can build: BAR's Build Blocking gadget sets the map's blocks (wind, water) before the start, and a blocked def leaves every option list | never (a block set later shows as a refused order, `refused`) | `defs.rs` `Defs::load` |
| A square's ground for a building (`can_build_at`; **no engine question since 2026-12-13**, as above), the ring stage of a site search | once per (def, square, facing): the squares are the map's grid at the building's width plus spacing, not a grid about the builder, so the next search from anywhere asks the same squares again for nothing new. Walked ring by ring out from the place asked about and stopped at the first ring with a site. The next walk of the same kind from the same place resumes at the ring the last one ended on (`ring_from`), re-testing below it only the squares that ground freed since (`Sites::freed`, a building or wreck gone, a yard opened), a builder that moved off or a claim dropped could open, and the squares walls alone refused (v1a77 replayed to 50:00: the orders the same as the cold walk's, the 36:00 job search 9,466 ms to 3,080 ms a minute) | a unit created or gone within reach of the square (`forget_sites`) | `brain/site.rs` `site_in` |
| A def's deepest water (`UnitDef_MoveData_getDepth`) | once per def | never (a def fact) | `defs.rs` |
| A def's move footprint (`UnitDef_MoveData_getXSize`: the squares the engine tests under a start) | once per def | never (a def fact) | `defs.rs`, `brain/start.rs` `refused` |
| A walk's course (waypoints: a builder's risk on the way, `com_risk`, `route_fire`) | never: followed down the same field as its length (`start::walk_way`, `Coarse::route`, cut at the goal); the engine is asked only for a move type the model has no ground for. The engine's own answer was the start of the walk only (~4 waypoints, ~40 elmos: its long search unfinished in the call, rs275 tape), and 2-5 of them a frame cut each late pick for 15-20 frames (rs275 replayed, 27:47) | as its length | `brain/econ.rs` `walk_route`, `brain/start.rs` `walk_way` |
| A lab's site and facing (`lab_site`), asked about home on a grid of the lab's width, at the lab kind's own radius (four build distances of the farthest-reaching builder that can put it up, `lab_reach`) | the first time for the lab kind; one site kept a kind, and a search that found none is kept too (`lab_none`: no site in that disk answers any disk inside it), as is the disk nearer than every facing's spot of a search that found one | a site: beyond the asking radius, or a building of ours lands on its body or door lane; none: a building of ours gone within it is kept with the none, and the next ask searches only about that spot (a lab's body and door lane on its ground), the none narrowed short of it if a site opened there (`[ANV-LABSITE] opened`). v1a04 replayed: 128 searches to 34 | `brain/site.rs` |
| A lab's constructor's spot values (`cv_spot_cache`, by lab, site, constructor, price and kind) | the first time after a spot news, at both prices in one pass (face and the plan's, `Eco::p_plan`), each spot one job of the kind worth most there | a spot news (`Forget::SpotNews`): an armed building of theirs or an unknown dot seen or killed (`World::armed_gen`; a mobile one is read where it stands at the next news, as its moves are), one of our finished buildings or its loss, or the economy's class. Not a claim (a builder's job taken or let go) and not an unarmed enemy: let go at every news, 81 of 85 were claims (v1a02 replayed, 18:00-19:00), and 15 of 26 of the rest the energy store crossing full | `brain/econ.rs` `constructor_value_now`, `spot_news_key` |
| A builder's job order (the walks between its jobs) | each pair at the straight line first; the engine's walk only for the pairs the best order uses, searched again until every pair it uses is the engine's | as the walk's length | `brain/econ.rs` (the order search) |
| Moving state (velocity, order queue, economy flows) | each update it is needed | each update: it changes without an event | `world.rs` |
| The wind now (`Map_getCurWind`) | the first time in a frame | the next frame (`wind_seen`); `wind_mean` keeps the readings' sum and count; `wind_ahead` forecasts from it over the plans' horizon by the engine's walk as a chain (built once from the map's min and max), asked again only when the reading crosses a half-unit bin or the horizon a 15 s step | `game.rs` |
| A unit's place and health, an unfinished building's progress | once a slow pass (`World::refresh`, scope `w.refresh`), kept in `Own` (`progress`); a finished mobile one read last pass, not hit since and with no armed enemy within its radius plus two passes of its speed (nor their reach plus speed) every other pass, its last place standing in for its body (v1a04 minute 34: 15,044 of 31,208 questions; `Own::read`); a whole unit's health not at all until hit, a hurt one's worked out from its def's healing (`auto_heal`, `idle_heal` after `idle_time`) | the next slow pass for a place; health after a hit, within a builder's reach (repair), or once it would be whole. The army tick decides on that read (an order given on any frame of the engine's slow update acts at its end): read again there, every place was asked three times a second (rs275: `Unit_getPos` 13.1k a minute at 12:00, 24.4k at 19:00). The economy reads `Own.progress` (`Unit_getBuildProgress@eco` 4,786 of 7,129 asked again, 14:00) | `world.rs`, `brain/mod.rs` |
| A member's velocity in micro | only when it was hit and didn't fire (to tell standing still under fire) | each look that needs it (11.8k of 14.2k velocity questions a minute were for members never hit, 19:00) | `brain/mod.rs` `micro` |
| Our storage (`Economy_getStorage`) | the first time | a unit of ours made, done, lost, given or taken (`forget_storage`: only a store changes it; 2,702 of 2,710 asked again at 24:00) | `game.rs`, `engine.rs` |
| A dead unit's wreck (`getFeaturesIn` at its place) | each slow pass until found | found, its def's wreck known, or the longest delay seen this game for a wreck to appear (`wreck_after`, measured on the first found: rs209, 2-50 frames) passed by a slow update. Watched for ever, 1,934 of 1,942 looks were asked again (24:00) | `brain/mod.rs` |
| A feature's def, place, share left (`Game::feature_facts`, `feature_left`) | def and resurrect def: once while the feature lasts; place and share: once an update, only for a wreck a pick weighs (`reclaim_best` ranks on what was kept: the share only falls, so the kept share bounds it from above) | a share above the one kept, or another place, is another feature under the reused id (or a wreck shoved): read anew with its def. One missing from a `getFeaturesIn` answer stays kept: only the ids in an answer are weighed, so a gone one is never offered. Let go where one of ours sees its place, the engine's grid sight (shaded by the ground) put wrecks in and out of the answer and each was read anew on its return (gate11 replayed, 23:00: 551 let go, `Feature_getDef@reclaim_best` 527 of 574 the answer it had, one wreck 16 times; now 13 of 60); let go out of sight, gate06 16:00: 1,002 of 1,081. Bounded by the engine's feature ids. Before: cleared every update, 40,000-100,000 a minute (rs278 tape_0; over the game 0 of 2,925 defs changed, 144 places, 806 shares) | `game.rs`, `brain/econ.rs` |
| A builder's plan: the rest of its best job order | at a full pick | a building of ours lost on its ground, or nearest the builder when it can take the ground back before a fighter of theirs reaches it (`plan_lost`: a straight walk plus the build at full power against `foe_reach`; with its killer still there each loss in a raid sent the same builder to a full search, gate15 replayed 19:00-21:00: 27 of 52 plans let go; a builder fewer shows in the economy against the forecast), a lab done that the plan's economy run did not play to its finish (not under way when made, nor started by its own job: `Plan::labs_due`, `Brain::labs_done`), the economy's state (`eco_class`) found nowhere on the plan's own forecast within the seconds the stores stand off it (`Plan::path`, the stores the economy run of the chosen order passed through; the span is the store's difference over its net flow), or the time past that forecast, the next job refused, its site unsafe or unbuildable, the order dropped. Not let go: a next site taken since the plan was made (an energy copy's, by the one before it, now standing) when the engine finds it a site again within the builder's reach (the job moved, `follow_plan`); an energy copy is planned at the stand of the one before it with no walk, as the search priced it (it was read through the walk table's unfilled diagonal: every copy planned at (0,0), gate15 replayed: 22 of 52 plans let go as `armsolar at 0,0`); a next job another builder took (skipped, `[ANV-PLAN] ... skips`: still built, its building in the economy foreseen), a wreck worth more (reclaimed first, the plan's clock held for the queue) | `brain/econ.rs` `follow_plan` |
| An army body's route to a target, or that it has none | the first time that body walks to it | the body stands off it, a building lands on it (a target with no walk: any building), or no pass of this tick or the last walked it (trimmed once a tick, for all bodies) | `brain/econ.rs` `army_route`, `brain/army.rs` |
| The game's start rules (`tooCloseToSpawn`, a feature def's blocking, the features under a start) | before frame 0, only for the best starts down to the first the game allows | never (game and def facts; the start is chosen once) | `brain/start.rs` `refused` |
| A unit's capture progress (`Unit_getCaptureProgress`, the capture watch) | each update, only for a unit an enemy capturer can reach: one in our sight or radar now, or one unseen (walked on by its speed since) when the unit sees less than the capturer's build reach | each update while one can reach it (a capturer seen now outside the unit's reach, or unseen while the unit would see it, captures nothing; rs278 tape_0 15:00 was 9,903 of 9,912 asked again, now out of the top) | `brain/mod.rs` |
| A member's scout road against where scouts died | the first time | the death points change, its spot moves, or it walks half its sight off | `brain/army.rs` `scout_roads` |
| Each enemy player's likeliest start (`[ANV-THEIRSTART] likeliest`) | once, before frame 0: the first as our own start is valued, each after it on a grid of one look with those placed as its allies | never (seen buildings refine the enemy base) | `brain/start.rs` `their_players_starts` |
| What an extractor or a unit with its own make makes (`Unit_getResourceMake`, the metal flow) | until two reads a slow update apart agree (an extractor's 0 only while the store can't pay its upkeep; till then a paid extractor counts its spot's yield: the engine answers the last two slow updates' make, 0 then half for a new one, and vs112 kept that first 0 all game) | an extractor near it comes or goes (they share the spot's metal: `make_seen` let go), or the energy store can't pay the pull to the next team update (the engine scales an unpaid upkeep down). A converter is read at every flow read; a builder, mobile or standing, adds only its def's make (its reclaim is stock, not income). At every read before: 3,581 of 3,641 the same at 19:00, then 2,850 of 2,904 for the standing builders at 15:00 (rs275) | `brain/mod.rs` `metal_flow_read`, `engine.rs` |
| An enemy's health | when a decision weighs it, and only while it is in sight (a player reads the bar of a unit they see); out of sight, its def's | each decision that weighs it (the engine tells an ally no hit, so it can't be kept until one) | `world.rs` `enemy_hp` |
| An enemy's velocity | when it is first seen | never while it stays seen (in sight or on radar): its change of place between two reads, as a player sees a unit or a blip move. 2 to 21 questions a unit in use from 10:00 to 14:00 before, 4,446 to 79 a minute (rs275) | `world.rs` `refresh` |
| An order to a unit that has one (a hunter's chase, a post, a member rejoining the army) | when its place is new | its place moved farther than the unit walks in an army tick, or its order ran out short of it; a member that arrived stands. At every tick before: 4,136 fight orders a minute at 19:00 (rs275: `command fight@army.post` 3,652) | `brain/army.rs` |
| An army's cover for the commander (`safety`) | one walk per army group (members within one weapon reach of a group's first) | as the walk's course | `brain/econ.rs` `safety` |
| Their raider's path to each of our buildings (`raid_paths`) | the first time for (raider path type, building), a walk charged to the frame budget (`WALK`) | only the part that changed: a building near the path cuts it at the first step that passes near, and only the rest is walked again from there; their base moving asks one trunk walk from the new base toward ours, each path continues from where the trunk meets it (a shortest walk's tails are shortest), and a path the trunk never meets, like a new building's, is the trunk to its step nearest the building plus one walk from there (`trunk_walk`; walked whole from their base, 41-87 cross-map walks in one frame, vs102 replayed); the building gone drops its path. Walks start where their raider of the kind can stand (`raid_from`: one walk from our base toward their labs, stopped within their biggest lab's footprint and the raider's), not at their labs' centroid; when that origin has no way to our base (`raid_open`) no building's walk is asked, and only a building gone asks the one origin walk again (gate18: 3,255 of 3,497 walks came back empty from a centroid on unwalkable ground, 98% asked again at every building gone; replayed with the origin, none asked again). Each raider kind keeps its own set (rs275: 6 path types and 10 changes, each change walked every path again, up to 52 in one frame; gate17: 65-89 whole paths walked again in one frame, 189 ms, at every move of their base or building in ours) | `brain/est/raid.rs`, `brain/mod.rs` |

**A walk ends where the walker can stand.** Asked to a point it can never reach (the square under a building, the middle
of their base), the engine's search covers all the ground around it before it gives up: on rs275, the lab-door walks to
their base (goal 0) cost 5-6 ms each, against about 1 ms for a builder's walk just as long with a 130-elmo goal, and they
made 6 of the 8 frames over 33 ms. So a lab's door walk ends within the shortest ground range of the lab's fighters (they
stop once their guns reach), and an army's route to a target ends at the target's footprint half plus the walker's
(`site.rs` `lab_site`, `econ.rs` `army_route`).

The walk rule is measured, not assumed: of 4,426 walks asked again after a building landed in their ellipse, 1,104
came back with a different length (vfy280, 0:00-3:00: -1.7% to +1.3% at 5-95%, at most -30%), so they are not
unchanged questions. A tighter bound saved 3% and kept answers the engine had already changed (vfy280 f=1034: a far
Extractor job valued 23,259 against the live 19,789).

**How it is checked.** The decision tape (below) holds every question and every answer, so the counting is exact and
offline:

- `decide <game> --check` prints `[ANV-ASK] m=<minute> asked=<n> again=<n>` for each game minute with the callbacks
  asked most, and `[ANV-ASK-AGAIN]` lists every callback asked again for the answer it already had. "Again" counts
  the same answer to the same question at any time: waste for a fixed fact, an ordinary poll for moving state (a unit
  at rest answers the same velocity).
- An own unit at rest (built, not hit since, its order queue empty or a build, no mover near) and an enemy parked (seen
  standing, or a blip of a known kind on radar standing, too far to reach any unit of ours in the time since) keep their
  place without a read (vs105 18:00: 1,535 of 1,745 enemy places asked again). A moving enemy on the same bound too
  (2026-12-10): while it can't have come within reach of a unit of ours, or ours of it, since its last read, its place is
  that read carried on along its motion (`Enemy::at`, `read`, `vel`), and its motion at the next read is over the frames
  since the last one (v1a42 replayed: `Unit_getPos@w.enemies` 369 / 1,081 / 4,148 / 5,071 a game minute at 9:00 / 10:00 /
  12:00 / 13:00 -> 75 / 72 / 447 / 1,472; questions a unit in use at 13:00 63.3 -> 42.8). A builder sent away from danger keeps that
  order while it is in flight (`Game::last_sent_at` within the slowest arrival) instead of reading its queue for it each look.
- `decide` also prints `units=` on each `[ANV-ASK]` line: the units in use that minute (ours and the enemy's we know,
  the mean over its updates), what the questions are set against.
- `tools/perf_check.py` fails when a fixed fact (a def, the ground, a wreck's def) is asked twice, when a minute of
  the game's second half asks more a unit in use than the first half's busiest minutes did (the third of its minutes
  with the most units, its highest rate; the same for the questions asked again), or when a frame takes longer than the
  engine's frame (33.3 ms). A unit's moving state read once an update scales with the units, which the unit limit
  bounds; a pairwise pass, a watch that never empties or a fact asked again with no reason raises the rate a unit.
  rs275 replayed: 124-160 questions a unit at 9:00-12:00 (110-167 units), 110-152 after (171-277 units). A line fitted
  on the first half (overhead + a share a unit) was dropped: carried from 167 units to 270 it fell under that spread and
  failed minutes with no rise a unit.
- The tape's `T` lines hold the engine's own time per callback, so a replayed frame costs what the game's did. Each
  call is charged the update's mean for its callback, for as many calls as the update had live; a call past them is
  charged the game's mean for its callback (gate11 f=30587: the update's one 13.4 ms map-wide Geothermal search, charged
  to 16 replayed searches of radius 130, made a 248 ms frame the game never had; charged so, the worst frame of that
  minute is 40 ms). A build-site search is charged by the area it walks (the tape's lone searches fitted, `site_fit`),
  but only within the areas measured: vs108's 180 lone searches all found a site within 182 elmos, and that slope carried
  to a map-wide none charged it 229 ms where the update's 15 searches had cost 14.5 ms live (f=2431); past the largest
  area measured, the update's live time answers. `decide` prints the fit and its range. A change to *which* walks are asked (a new goal, fewer long walks) is still charged the old mean on an
  old tape, so a change to a question's cost is judged on a tape recorded with it.
- A hurt unit's health is asked only while something can mend it: a builder ordered to repair it, or guarding, within
  its reach; an idle builder mends nothing (Recoil `CBuilderCAI::SlowUpdate`: an empty queue goes to
  `CMobileCAI::MobileAutoGenerateTarget`, attack orders only), nor does a lab. A builder's queue is read only for a hurt
  unit within its reach. Any builder in reach counted, busy or not, it was 2,931 of 4,008 (gate11 replayed, 18:00); idle
  ones counted, 957 of 1,397 (17:00: Warrior #569 read at 649 health for 30 s beside two idle builders).
- The Brain's order watch reads a build's queue once past the slowest arrival yet (held, or resent); after a resend, once
  the resend has had the slowest arrival, and at the latest where the order is read as lost (twice the slowest past the
  first send). Read at every update after a resend, one watched order was 1,250 of 1,260 queue reads (vs105 18:00, u=4028). The slowest is measured only on an order whose arrival is known to
  the update: before any is measured, or after a resend. Measured at a read past it, each read's age became the
  slowest (gate11 replayed: 55 frames grew to 261 by 23:00, and every wait on an order with it). An order read as lost
  is watched for arriving late only until an order sent to the same unit after it has arrived (`order_came_after`: one
  unit's orders arrive in the order sent); watched until its unit died, up to 7 were read at every update, the oldest
  for 3,358 frames.
- An order is an action, not a question: the tape keys it by its kind alone and its answer is always 0, so it is never
  counted as asked again. `decide` counts orders by kind (`command move`, `command fight`, `command build`...), so a
  part that orders too often shows by what it orders.
- `[ANV-ASK-ALL] m=<minute> name@scope=again/asked ...` lists every question of the minute by the part that asked it,
  most asked first. The scope is the part's own tag (`tape::Scope`, `TimeOnDrop`): the event or update being handled
  (`update`, `ev.idle`, `ev.damaged`...) and the part inside it (`w.refresh`, `army.tick`, `army.post`, `safety`,
  `pick`...). Two minutes set side by side, each divided by its units in use, show which part grows faster than the
  units.
- `[ANV-PLAN] ... replanned (why): same job | other job X (planned Y)` says, at each full pick after a plan was let go,
  whether the new pick chose what the plan had next: the feedback on whether a reason to let a plan go is a real change.

Example (vfy280, 3 minutes, this rule in place): 709 of 709 log lines replayed the same, every question was answered
from the tape, no fixed fact was asked twice, no growth. Wreck facts asked again went from 320 of 324 to 0 when the
wreck memo landed.

**The builder's plan (`[ANV-PLAN]`).** A full pick orders every job (walk and build, the order that keeps the others
waiting least) and takes the first. The rest of that order is kept as the builder's plan: each job at the site the
order walks to from the job before, busy for that walk and its build, and whether no fighter seen could reach it before
it is done. At its next free moment the builder takes the plan's next job without weighing every job again, as a player
keeps a build order until something happens. The plan is the order the economy run scored best, in full with its
energy copies, not the value-over-wait order the run started from, and a job the last plan put next (`plan_next`)
goes before it only when no economy run was made this pick (self08 f=815: Solar first with five copies scored three
times the best extractor first, yet the plan was 18 extractors on 30 energy/s and the store sat empty from 1:00 to
5:00; self09 built three Solars by 2:18). The plan keeps the stores its run foresaw for each second: a stall the plan
foresaw is the plan, not news, and the builder weighs every job again only when the economy is not where the plan
said it would be, give or take the seconds its stores stand off the forecast at the net flow (income less the engine's
usage; the forecast's stores held within their storage, and a store wasting only when the step's net flow no longer fits
its room: gate14 replayed, economy re-plans 18 -> 7; the span in whole forecast steps, a store within one step of the
forecast's and moving toward it on it: self29 f=541, 0.7 s behind, re-planned the lab from 53 s to 3:29) (`stale: economy <class>
m= e= where it foresaw <class> m= e= at <s> s (inc dem)`: the stores against the forecast's, the feedback on it). A lab
done breaks only the plans that did not foresee it (self09: the second Bot Lab, half built when five plans were made,
threw all five away; self11: 14 plans let go against 20, and as many kept plans as full searches; before, an energy store crossing empty threw the
plan away four times in self06, each search 2-15 s spread over frames). Each such job logs `[ANV-PLAN] f u next as planned: what:name@x,z v= t=,
N left`; a plan let go logs `[ANV-PLAN] f u stale: <why>, N jobs left, made at f=`, and the count of the two is the
feedback on how long a plan holds. A changed decision can't be judged on an old tape past its first divergence
(questions the game never asked get neutral answers): plans are judged in games.

The energy-copy climb replays only what changed: a candidate is the current order with one copy inserted at job `p+1`, so its economy runs the same until a builder takes job `p+1`. `sim::State::run_crew_rec` keeps the run at the top of each step a builder takes a job (`sim::Rec`), and `resume_crew` goes on from there with the new order's flows, giving the same `Out` as a run from the start (test `a_run_resumed_from_a_shared_prefix_is_the_run_from_the_start`). The frame guard charges a resumed plan only for the jobs it plays again. rs275 replayed to 8:00 gives the same plans (`[ANV-ORDER]` got= identical) with picks done 1-23 frames sooner; perf_check to 25:00 ran in 100 s against 167, slowest frame 22 ms against 29, heaviest minute 6.0 s of AI against 16.3.

A pick cut by the frame budget goes on where it stopped (`Brain::pick_order`, `econ::PickOrder`): the walk rows found, the order reached and, once the search ended, its answer, keyed by the builder and its jobs. Before, each attempt searched the order afresh (self11: the commander's first pick ran it 95 times; order time a minute 59/0/0/36/230/1/15/83 ms, self13 36/0/0/0/1/45/6/2; perf_check rs275 to 25:00: heaviest minute 16.3 -> 6.2 s, replay 167 -> 106 s, PASS at 28 ms).

## The frame budget (removed 2026-12-04)

Removed (owner: "remove the frame cap", "it hides issues"). Cut at its share, a constructor's job draw ran out on every
attempt and began again: 1,558 searches begun in game minute 18 and 18 finished (sim q18, `[ANV-SEARCH]` `cut.jobs`);
with no cap, 38 (sim q19), the worst frame 19 ms. What follows is the history of the cap.

While a decision's work is not yet bounded by what changed, one long pick could hold a frame far past 33 ms (rs266, 59
minutes: 680 s of AI time in the game minute at 58:00). The frame budget spreads that work: a frame takes looks (cache
misses) while their measured cost fits in `FRAME_MS` (`brain/budget.rs` `Budget::take`, `LOOK_MS` measured by
`perf_check --cost`), counted rather than timed, so the same game decides the same on any machine. Each kind of look has its own cost: a walk
field of our ground model (`FIELD`, ~0.25 ms) is not charged as an engine walk (`WALK`, 6.1 ms): charged so, a late pick
took 2-5 fields a frame and was cut every frame (rs275 replayed 32:00-33:00: 1,599 attempts by 8 builders).

It is a guard, not a design. Games of 128 players run on ordinary machines because each player's work scales with
what changed, not with what exists. The budget has two known faults:

- it charges only engine calls, so cached work goes uncounted (vfy280 1:00: the commander's order sequencing compared
  ~130 jobs pairwise, 16,799 cached walks, 16 ms on one frame);
- it cuts a pick into pieces across frames, so a decision can be made on a state some frames old. A cut pick holds
  what it weighs to the frame it began on (`pick_clock`, `memo_period`, and the raid share `spot_hold`, read once for that
  frame): read anew at each attempt, the share moved, every spot's held value missed again and picks never ended (rs275
  replayed to 18:00: 90 picks, a builder dropped after 686 attempts; with it, 164).

The plan: bound every decision's work by change (re-plan when a building is done, a raid is seen, a spot is lost:
#125, #121), then remove the budget once `perf_check` passes without it.

## Build sites: worked out, not asked

Owner, 2026-12-13: "why are you fucking asking the engine where to build you know the map and where you placed stuff".
`core-rs/src/build.rs` holds the ground taken by every building of ours, of allies and of theirs we saw, and applies the
engine's own rule (Recoil `CGameHelper::TestUnitBuildSquare`, `GetBuildHeight`, `ClosestBuildPos`) to the heightmap.

- Read once at the start: the heightmap, each kind's yard map, height allowance and water depths, the vents and the
  features nobody can reclaim (`[ANV-SITES]`).
- Changed by events: a building created or first seen takes its ground (`Game::lands`), one destroyed or gone frees it
  (`Game::falls`).
- Checked offline by `decide <game> --sites`: our answer beside the engine's recorded one. v1a42 and g8v8b: 2 and 3 sites
  refused that the engine gave, 2 and 2 given that it refused, about 2,490 and 1,020 answers the same. About 200 and 90
  searches end at another place, most of them nearer. At the ones looked at, a building of ours had died there (v1a42
  f=15657, 20545): the engine's search keeps its gap from a wreck too, though its test of one place lets the builder clear
  the wreck and build, so ours takes the place. The ones one or two squares off are not explained yet.
- A build that fails all the same (something unseen stands there) is an event: the builder is given another place
  (`Brain::refused`). The engine is not asked first (owner: "building may still fail due to unforeseen circumstances but
  rarely").
