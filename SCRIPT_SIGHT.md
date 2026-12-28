# What the script can see

Owner, 2026-11-26: "cover any gaps you may come in contact with - you already did 3 rounds, always finding more
script blindness". A decision is only as good as the facts it can read. When a decision needs a fact the script can't
see, expose it right then (an engine callback in `core-rs/src/game.rs`, a unit fact in `core-rs/src/defs.rs`) and
record it here. Entries before 2026-11-30 name the old script bridge and `gen_facts.py`, both removed with the
AngelScript brain. A blind spot is fixed when first met, not worked around.

## How to find gaps

- When tracing a bad decision (PROCESS.md step 4), ask what the player looked at that the script couldn't. If a value
  is estimated from a proxy (radius for footprint, a name list for an ability), the real fact is probably available.
- Compare the engine's AI callbacks (`core-rs/src/ffi/`) with what `game.rs` wraps: an unwrapped callback is a fact
  the brain can't read.
- Log the inputs of every decision. An input that shows `0` or `-` in a log line is often a blind spot. Example: a
  reclaim job's value read 0 because the core never passes it.

## Exposed (date, the decision that needed it)

| Fact | Script name | Exposed | Needed by |
|---|---|---|---|
| a radar dot's true speed: its position error drifts by up to 15.9 a second (`Unit.cpp` `UpdatePosErrorParams`), so a building on radar seems to walk | the velocity the engine gives for it, taken as none up to that drift (`world.rs` `true_motion`) | 2026-12-27 | a player sees the dot jitter in place. v1a167: 14 Solar Collectors, 5 extractors and 2 Guards were named Construction Bots by it. Still open: a moving dot's speed is off by as much |
| an enemy jammer's circle and the radar cell (a jammer under one cell has no coverage, `unit_jammed_fix.lua`) | the enemy unit's position and its def's `jammer` radius (`separateJammers`: `Map_getJammerMap` holds only our own); `Mod_getRadarMipLevel` (`Defs::radar_cell` = 8 x 2^mip) | 2026-12-10 | a player sees the red circle and knows where the jammer stands (owner). v1a52: Castro #28536 (105 metal) hid 81 of our losses worth 14,310 metal (65 of the 68 victims stood outside its circle, killers 660 elmos from them: Goliaths, Banishers, Diplomats) and was weighed as a target once. Each of our losses to a killer in neither sight nor radar, standing within a known jammer's radius plus its reach, is charged to that jammer (`World::jam_hid`, `[ANV-JAM]`); the attack, the raid and the pulse weigh it at that metal over the time it was known (`Brain::hid_worth`) |
| the faction the engine drew for a team (a lobby's `Random` side) | `Game_getTeamSide` (`Game::team_side`) | 2026-12-10 | the start: the script still says `Random` before frame 0, so no commander was known (`ourCom=-`), the start went to (0,0) and the ground was read on frame 1 (the owner's 7v7 on All That Glitters) |
| a weapon fired by hand from a stockpile, and what its blast kills | `WeaponDef_isManualFire`, `isStockpileable`, `getStockpileTime`; `customparams.juno_kill` / `mine` (`eyes::pulse_weapon`, `pulse_kills`) | 2026-12-10 | the Juno: read as unarmed (its gun is fired by hand), so no job weighed it and none was built (v1a52, against 14 Radar Towers and 4 jammers of theirs). 2026-12-24: it is fired by `CMD_ATTACK` at a place; the engine drops `CMD_MANUALFIRE` from a unit without `canManualFire`, and tells nobody. Not modelled in memory: the shot's flight, its price while it is stocked, its denial ring |
| a weapon mount's firing cone and direction | `UnitDef_WeaponMount_getMaxAngleDif`, `getMainDir` (`Weapon::arc`, `main_dir`) | 2026-12-08 | circling a target: only a unit whose every gun fires square to its motion circles (old tapes answer 0, a half-circle cone; play.rs answers all round) |
| the map's metal (`Map_getResourceMapRaw`, one value per 16-elmo square, read once) | `Game::metal_layer`, `metal::Layer`/`Patch` | 2026-12-07 | extractor places: the engine's spot list puts every Comet Catcher Remake 1.8 spot at (-40,-72) from its patch (value 2295 against the patch's 3060 when all 12 squares are taken); a spot now stands on its patch's middle and an extractor at the patch's edge nearest its builder that still takes every square (`Patch::near_edge`, the engine's strict `<` range test), as the players do (173 same-map places: 31 on the middle, the rest ~86-93 out toward their base; `tools/map_metal.py`). The earlier "no spot within 48" reading was wrong: the places were missing, not the spots. Tapes before 2026-12-07 lack it; `map_metal.py --tape-out` adds the archive's layer to a copy |
| the game's start spacing; a feature def's blocking | `Game::game_param("tooCloseToSpawn")`, `Game::feature_def_blocking` | 2026-12-03 | the start: BAR refuses a start within 350 of another's, on ground the commander can't stand on or under a blocking feature, and puts the team elsewhere (rs278: team 0 refused at (5148,7345), placed at (2308,11647) behind its allies) |
| weapon splash radius | `def.GetAoe()` | 2026-11-26 | unit strength vs massed small units (44 Pawns lost to Pounders) |
| projectile speed | `def.GetShotSpeed()` | 2026-11-26 | hit chance against moving targets (dodging) |
| shields | `def.GetShieldRadius()`, `def.GetMaxShield()` | 2026-11-26 | strength of shielded groups |
| what a weapon can target | `def.HasSurfToAir/Land/Water()` | 2026-11-26 | who can hit whom |
| stealth, cloak | `def.IsStealth()`, `def.IsAbleToCloak()` | 2026-11-26 | hidden enemy strength |
| cloak cost moving, decloak distance | `UnitDef_getCloakCostMoving`, `UnitDef_getDecloakDistance` | 2026-11-30 | when our commander or a builder cloaks to leave a fight, and when any cloakable unit of ours cloaks where it stands (`[ANV-CLOAK] ... stay`, 2026-12-19) |
| amphibious, jump range | `def.IsAmphibious()`, `def.GetJumpRange()` | 2026-11-26 | who can cross water and cliffs |
| footprint | `def.GetMoveXSize()` | 2026-11-26 | squad spacing (splash) |
| deepest water a mover enters | `UnitDef_MoveData_getDepth` (`Def::max_depth`) | 2026-12-03 | the ground model's walks for the start (a Tidal stand reached by wading, rs277) |
| where allies' fighters are ordered | each allied AI's fighters with their place and the place they are sent to (`Anv_allyAims`; a human ally's orders stay unknown) | 2026-12-28 | who is coming to a base under attack (v1a206 24:10: an army bound elsewhere counted as help) |
| where allies started | the starts allies loaded before us sent, kept in the process (`Anv_allyStarts`, as a player sees allies' markers) | 2026-12-03 | the start choice in team games (rs277: four AIs sent the same point) |
| builder abilities | `def.IsAbleToRepair/Reclaim/Resurrect()` | 2026-11-26 | rez bots and builders, without name lists |
| how fast a unit raises the dead | `UnitDef_getResurrectSpeed` (`Def::rez_speed`) | 2026-12-07 | a Graverobber in reach priced by the value it raises a second at the wrecks around it (`micro`, `[ANV-AIM] threat=`; vs108: 44 of ours raised) |
| a job's decision value | `task.value` | 2026-11-26 | towers and evacuations competing on value |
| a job's metal and energy (a wreck's, for reclaim) | `task.GetCostM()`, `task.GetCostE()` | 2026-11-26 | rez bots' evacuation (their jobs counted 0) |
| enemy faction (their commanders, from the setup's team sides) | `AiEnemyCommanders(names)` | 2026-11-27 | raid model's labs and the unseen mix: Cortex, not every faction (swe79) |
| what the game calls a unit | `names::read` (`language/en/units.json` through `File_getSize`, `File_getContent`), `Def::human` | 2026-12-23 | the units and buildings named in chat; `UnitDef_getHumanName` is empty in every BAR game, so every remark had a blank name |
| game chat | `Brain::chat`, words in `brain/remarks.rs` (`say_lines`: the engine's `/say`, `/say a:`; plain text is dropped by the engine) | 2026-12-23 | remarks to all (an attack closed, a big kill, "gg"); plans to human allies (attacks with place and target, raids, bomber runs, a raid we can't stop), only when one of them hosts us (`Setup::allies_hear`: the engine sends our chat as the hosting player's) |
| wind as it blows | core `GetWindMean/Low/LullShare` | 2026-11-25 | turbine value, lulls |
| damage per enemy type: dealt us / we dealt it, and totals | `AiDamageFrom(type)`, `AiDamageTo(type)`, `AiDamageFromAll()`, `AiDamageToAll()` | 2026-11-26 | exposed; a live enemy threat from it (cmd_m122) made the army shy and was reverted - unused for now |
| damage taken / dealt per our unit type (live trade) | `AiDamageReceived(type)`, `AiDamageDealt(type)` | 2026-11-26 | unit choice: corrects the modelled trade by the live one (Pawns x0.13 vs Levelers) |
| who killed our unit (in the destroy hook) | `AiDeathAttacker()` (-1: none) | 2026-11-30 | producer losses: a cancelled frame is no raid (smk374: two solar frames at progress 0 set producer life to 143 s and zeroed the constructor value); damage taken per type now counts at most the hp a hit took |
| smoothed metal spend | `AiSmoothMetalPull()` | 2026-11-26 | metal price in the script (constructor value, reclaim): the share of income + bank we spend |
| a unit fires while moving (share of its weapons with `turret`) | `Facts::FiresMoving(name)` (`gen_facts.py`) | 2026-11-26 | Micro: a unit that outranges the nearest enemy keeps to its own reach and fires (#116) |
| what the AI knows, every 30 s (army position/spread/forward share, squads, pickets, commander, spots, sight, radars, known enemy) | `[ANV-AWARE]` log line | 2026-11-26 | owner: "awareness (missing info about own army position, map)"; read by `tools/analyst.py` |
| a reclaim job's metal and time for a builder type (the core's rule: features in the job's area, reclaim time left over its reclaim speed) | `AiReclaimJob(task, def, out metal)` -> seconds | 2026-11-29 | the commander's risk test: a reclaim job was valued as its whole income share and it died reclaiming a battlefield 1221 out (swe303) |
| a feature's reclaim time left and a builder's reclaim speed; reclaiming one feature | `Game::feature_reclaim_time` (`FeatureDef_getReclaimTime` x `Feature_getReclaimLeft`), `Def::reclaim_speed` (`UnitDef_getReclaimSpeed`), `Game::reclaim_feature` | 2026-12-01 | the reclaim job (`Brain::reclaim_best`): the wreck worth most a second of the builder's walk and reclaim, against the job that leads (`[ANV-RECLAIM]`) |
| a capture under way on our unit, and who can capture | `Game::unit_capture_progress` (`Unit_getCaptureProgress`), `Def::can_capture` (`UnitDef_isAbleToCapture`) | 2026-12-01 | `Brain::captures`: the share taken is a hit from the nearest seen capturer, so rescues and fights answer it; a unit gone to another team is lost (rs194: our Bot Lab captured, no line knew) |
| every enemy the core still holds, hidden ones included (alive until the core drops it on death) | `AiGetKnownEnemyIds(ids)` | 2026-11-29 | raid forecast less dead raiders: `AiGetEnemyIds` skips hidden enemies, so a raider out of sight read as dead (2-3 due against 15-23 alive, swe326-328) |
| when a builder can stand at a site: the soonest any builder able to build it finishes its job (walk + build left) and walks over | `AiBuilderFreeIn(def, pos)` | 2026-11-29 | order lives (`OrderLife`): timed as walk from base + build, orders expired while every builder was on a job (18 of 19 radar orders untaken, swe359-363) |
| when one named builder can stand at a site (its current job's walk + build left, then the walk over) | `AiUnitFreeIn(unit, def, pos)` | 2026-11-29 | which constructor gets an order (`Brain::Crew`): orders went to BARb's shared board for "any builder" and expired untaken (radars 1 of 19, towers 8 of 33, swe359-363) |

- 2026-11-29 `AiGetLostEnemies(defs, costs, lastSeen)`: the enemies we lost track of (seen once, alive as far as we know,
  not where we last saw them; `AiGetEnemies` skips them). It feeds `Economist::EnemyThreat` and `lost track N` in
  `[ANV-CHECK]`. The swe394 gap (known 26 against a true 506) was not this, though: that army was never seen (12-23% of the
  map per minute, no radar). For an unscouted army, the inference from their income (`InferredEnemyThreat`) stands in,
  as a player's guess does.

- **Weapon predictBoost** (2026-11-29): `Facts::PredictBoost(name)`, the max over the unit's weapons (gen_facts.py). Hit
  chance used a lead error of the full target speed for every weapon.

- **Ground aim and live enemy motion** (2026-11-30, #130): `u.CmdAttackGround(pos)` (CMD_ATTACK at a point) and
  `AiEnemyNow(id, pos, vel)`, an enemy in our sight read live from the engine. The stored enemy record is refreshed
  staggered over 9 frames (THREAT_UPDATE_RATE), up to a third of a second old: a whole Blitz reload. Before this, our
  plasma (Cannon) shooters could only attack a unit, and the engine's lead (predictBoost 0: off by up to the whole lead)
  missed moving targets. The core also calls `AiFrame()` every frame (main.as), for aiming.

- 2026-11-30, radar and where builders go (#135, owner: "WHY NO RADAR"). **Where their army is now**: `EnemyCtx.unknown_m`
  is their army (the estimate, or the fighters seen if more) less the fighters in our sight or on radar this moment. The
  old `unseen_m` took every fighter ever seen as known, so it read 0 once BARb's units had been glimpsed (rs114
  `unseen=0` from f=7200), and the radar was worth nothing. The radar, and `defenders()`, use it: an enemy out of sight
  stands with the rest of the unknown army at their base. Logged as `unknown_m=` in `[ANV-ARMY]` and the radar note.
  **Options with no site**: `nosite=` in `[ANV-PICK]` lists the options the builder found nowhere to put (rs114: the
  Converter missing from every pick after 3:40, with no way to tell why).
- 2026-11-30, every reach and the commander's hold (rs118). **What a weapon can hit**: a weapon reaches ground (or air)
  when its only-target bits meet the category bits that ground (or flying) units carry, OR'd over all unit defs
  (`core-rs/src/defs.rs`, `Defs::load`). Read against the category names SURFACE/UNDERWATER/VTOL, no BAR weapon
  matched: they aim at bit 64 (NOTSUB), and every unit's `range_ground` was 0.
  **When a producer being built gives**: `Eco.e_coming` holds, for each frame, its energy and the seconds until it is
  done, at the build power of the builders on it (`Unit_getBuildProgress`).

### Exposed 2026-12-03 (the ground a start stands on, rs279)

- A def's move footprint (`UnitDef_MoveData_getXSize`). The game refuses a start where its footing test fails, and the
  engine tests every heightmap square of the move type's footprint, `xsize/2` each side (the commander's footprint 3:
  ±24-31 elmos). We had tested the unit's own ±16, so a start beside a steep square could pass ours and fail the game's.

### Exposed 2026-12-03 (how a unit heals, rs275)

- `UnitDef_getAutoHeal`, `getIdleAutoHeal`, `getIdleTime` (`defs.rs`, once per def). A hurt unit's health changes
  without an event only by its own healing and a builder's repair, so `World::refresh` works the healing out and asks
  only after a hit, within a builder's reach, or once it would be whole. A tape recorded before has 0 for them.

### Exposed 2026-12-04 (a Geothermal's vent, gate06 replayed)

`UnitDef_isNeedGeo` (`Def::need_geo`). A kept "no site" was let go at every loss within its search's reach, and the
Geothermal's kept answer reached across the map, so one search from the base ran 283 times to 25:00. A vent is freed
only where another Geothermal stood, so now only that loss lets it go. Tapes recorded before this have no answer for
it: their replays read false and change nothing.

### Exposed 2026-12-04 (the wind now, Supreme Isthmus rs279)

`Map_getCurWind` (`Game::wind_now`, once a frame; `wind_mean`, the readings' mean, two numbers). The AI had never asked
it: `energy_rate` took (min+max)/2 of the map's range, 10 on Supreme Isthmus (1..19), where the engine's walk blows
~14.2. The in-memory world now walks the wind as the engine does and answers the same question.

The forecast (`Game::wind_ahead`, 2026-12-04): the engine's walk (`EnvResourceHandler::Update`) is a chain over the
wind's length, built once from min and max on a lattice (no dice). From the reading now it gives E[min(strength, cap)]
over the brain's horizon (`Brain::horizon` records it), which is what a turbine is worth (`energy_rate`). Its mean on
1..19 is 14.20, as the sampled walk gives. A calm reading forecasts below the mean and a gale above, and both return
to it within a few 15 s steps (wf01: now 10.0 gives 14.3, now 19.0 gives 14.7). Logged on `[ANV-SIM]`
(`wind now= ahead= h=`).

### Exposed 2026-12-04 (a build the game blocks, gate10)

`Team_getRulesParamString(team, "unitdef_blocked_<def>")` (`Defs::load`, read once for each def some builder can
build). BAR's Build Blocking gadget refuses every order for a blocked def (`AllowCommand` false, no word back) and
publishes the block as that team rules param, with its reasons: `terrain_wind` when the map's (windMin+windMax)/2 is
under 5, `terrain_water`, modoptions, unit limits. Comet Catcher's wind is 1-4, so the Wind Turbine was blocked there.
The AI could not see it: it picked the turbine, ordered it, the order was never held and was dropped (gate06-10: 19
orders, none held; rs134: the commander's turbine 15 times from 0:37 to 2:40). The player sees it too: the build menu
greys the turbine out and the top bar reads "no wind", and the 3 winners on this map built 178 Solars and no turbine.
A blocked def is now taken off every builder's options and logged (`[ANV-INIT] blocked by the game: armwin,corwin`).
A block set after the start (a unit limit, the vents counted at the first frame) still shows only as a refused order.
The in-memory world applies the same rule (`play.rs`: the param answered, the order refused; wb01: blocked
`armwin,corwin`, 0 orders never held).

### Modelled 2026-12-04 (upkeep in a stall)

The economy model (`sim.rs`) and the world (`play.rs`) paid upkeep first; the engine asks it beside the builders
(`CUnit::SlowUpdate`, all or nothing every 15 frames) and an unpaid extractor makes no metal. Both now do the same:
the model cuts upkeep by the shortage's share and the extractors' metal with it (`[ANV-SIM] upkept=`), the world pays
make and upkeep in each unit's slow update. The model's start is the metal the facts make (`m_full`), no longer the
measured income, which already held a stall's cut and BAR's converter metal that the model adds again.

### Known 2026-12-04 (a killed unit is still listed, gate14)

`getEnemyUnits*` still lists a killed unit after its `EVENT_ENEMY_DESTROYED`, until its death script ends and the
engine deletes it. On gate14 that was 1 to 37+ frames, 61 re-adds over the game. The world now keeps such ids out
(`World::dying`) until a list leaves them out. The world model (`play.rs`) lists a corpse to the next frame, the least
the tape shows. Still unmodelled: each unit's death-script length, which no def gives.

Asked about in that frame (the AI's update comes before the frame's events, `F f` / `E 3 f` / `E 9 ...` on the tape),
such a corpse answers in the engine as it stood. The world model answered it as gone, position (0,0,0): our Flea
killed at their base read at (0,0), their Guard's reach from that hit (`hit_reach`) became 7428 and covered the map,
every frame of ours read `tw=1` and nothing was built from 8:00 to 20:00 (sim cvseq20). The model now answers a corpse
as it stood; `[ANV-HEARD] tower #id ... away (range R)` logs each hit from past a tower's range.

### Known 2026-12-04 (what the engine's site search ignores)

Our site search (`build.rs` since 2026-12-13, the rule of Recoil `CGameHelper::ClosestBuildPos`) tests the ground and the buildings only: it passes a
square a mobile unit stands on and a metal spot's ground. A player sees both. `site_in` now keeps every site off our
mobile builders, off a lab's chosen ground and (for all but an extractor) off every metal spot (gate07 f=1: a Solar under
the commander, up only at f=226; sim op_x f=271: the Bot Lab on a spot). Still blind: their units and our fighters
standing on a site (the engine moves ours off; theirs stop the build). The engine's search also passes a site that closes a ring of our
buildings (it knows no walker): a player sees the gap close. `walls_in` now refuses one that leaves a pocket a walker as
wide as ours can stand in but not leave (vs96: the commander walled in from 11:08 to 15:12). Since 2026-12-08 a neighbour whose body meets the new one only at an edge stays in the test (v1a07: the commander walled in by its own Solars 0:56-7:26, the first Solar dropped as "a plan for the same ground" because its 80-elmo body met the second's corner; the engine sets them 64 apart, so our footprint bodies are wider than what it blocks). Still blind there: the
terrain (slopes and water a walker can't cross count as open ground, in `walls_in` and in `tools/walled.py` alike), and
the enemy's buildings.

### Exposed 2026-12-06 (where unseen fire comes from, #145)

Fire from a shooter we don't see carries no attacker, so the commander's safety rule saw no foe and froze under fire
(owner games, #145). A player hears the shots and sees where they come from. The engine's hit direction (`attackeeDir`,
Recoil `EngineOutHandler.cpp`:378-407) is now packed into the damage event (`engine.rs`). `on_damaged` places a heard
shooter along it, within our sight and that weapon's range (`Own::heard`), and safety counts it. The world model
(`play.rs`) sends attacker -1 with the direction when the shooter is not seen.

### Read 2026-12-06 (stand-in weapons: a crawling bomb fires once a life)

BAR marks a stand-in weapon `customParams.bogus` (armvader.lua: a 0-damage melee dummy and a 1000-damage detonator at
range 1; BAR's own gadgets skip them as damage dealers, `game_zombies.lua`:423, `unit_aa_targeting_priority.lua`:63).
Read per reload, 13 Tumbleweeds counted `dps=2173` each and their front 40,524 against our 6,697 (self49 f=45007).
`defs.rs` now reads `bogus` on each weapon, and a unit whose weapons are all stand-ins is a once-a-life bomb (the
`kamikaze` branch: one blast per life, scaled by the share of its approach it lives through). Still blind: the
self-destruct blast's own def (`UnitDef_getSelfDExplosion`) is not asked, as the recorded tapes hold no answer to it.

### Exposed 2026-12-11 (an anti-nuke fires at missiles only, sim rb2a)

The engine's interceptor flag (`WeaponDef_getInterceptor`, non-zero on an anti-nuke's rocket) was never asked. Read as
an ordinary gun, the in-memory Fortitude shot our commander dead at (4097,1745) and a Juno (rb2a f=48598, f=49244, the
game lost at 27:22), and every count of their towers' dps took the anti-nukes in. `defs.rs` now asks it per weapon and
zeroes an interceptor's damage to units. The tapes already held the answer (every weapon's facts are asked by the
tape's weapon pass); `tools/gen_tape.py` was run again so the replay's table hands it out.

### Exposed 2026-12-17 (their nukes and what stops them, v1a66)

The interceptor flag was read only to zero its damage: what it stops (`WeaponDef_getTargetable` of the shot) and the
ground it guards (`WeaponDef_getCoverageRange`) were never kept, and no part knew a nuke of theirs from any other gun.
v1a66: two Apocalypses stood from 26:03 and 29:49, never seen; their blasts landed at 33:07 and 36:07 (35,605 metal, the
Commander), and no Citadel was weighed after 22:21. `Weapon` now keeps `interceptor`, `targetable` and `coverage`;
a nuke that lands on ours is kept by its weapon (`Brain::nuked`, `[ANV-NUKE]`), so a launcher fired from the dark is
known; `jobs/antinuke.rs` weighs the anti-nuke against them. Every tape since 3bc92d6 (2026-12-09) holds the three
answers (v1a35 and v1a66: all 858 weapons); an older one answers 0, so no nuke is known in its replay and an anti-nuke
there guards nothing. Still blind: a launcher's stock (`Unit_getStockpile` of theirs is not ours to ask), so every
known launcher is taken as loaded now.

eb31df2 (2026-12-19), core-rs set back to a9abba0, took all of this out again except `jobs/antinuke.rs`, which no module named; put back 2026-12-23,
with a stocked shot's metal (`Weapon::cost_m`) and the limit the game stocks to (`Weapon::stock_max`). A test holds every
file of `jobs/` to `JOB_KINDS` (`every_kind_in_the_folder_is_weighed`).

### Known 2026-12-06 (a building seen stays where it was, sim self92)

- An enemy building leaves `e.los`/`e.radar` when out of sight but stays in `world.enemies` until it is seen gone or
  destroyed. The gun-reach checks (`foe_reach`, the commander's cover test in econ.rs) dropped it with the mobile units:
  a Sentry was sited 384 from a remembered Exploiter (reach 435) and rebuilt 2,272 times 12:20-30:00. A building now
  stays in them as its ghost does on a player's map; a mobile unit out of sight still does not.
- A frame of ours killed by the enemy is an engine event (`on_destroyed` with an enemy attacker): its builders stop and
  pick again (`[ANV-ORDER] ... frame killed by #id: picks again`). The engine alone keeps the build order and rebuilds.

### Exposed 2026-12-07 (our allies' units, v2a01)

- `World` held only our units and the enemy's, so in a game with an ally (2v1 and team games) its extractors were open
  spots to us and our order there was refused by BAR's `cmd_mex_denier` (v2a01, team 0 at (1952,1760) next to its ally's
  at (1872,1776)). `Game::friendly_units` (`getFriendlyUnits`) now gives every friendly unit; those not ours go into
  `World::ally_bld` (a building: def and place, read once) or `World::ally_mob`, pruned to what is still listed, and only
  when the setup has an ally (`Setup::team_ally`). An ally's extractor joins `Extractors::theirs`. In memory,
  `play.rs` answers it with the team's own list (no allies there yet). Still blind: what an ally builds next, and its
  army's place in our army's decisions.
- Lost in the rewrite, not new: BARb's C++ core (CircuitAI, before 71aa2a5) read allied units (`UpdateFriendlyUnits`,
  `GetFriendlyUnitsIn`, `core/circuitai.patch`), so the 8v8s of rs276's time knew an ally's buildings. The Rust core
  (71aa2a5, 2026-12-01) kept only our units and the enemy's, and only 1v1s were played until v2a01. Any sight the old
  core had is to be checked against `World` the same way.
- Allies split a shared box: each allied commander's place when first seen is its start (`World::ally_home`), and a
  spot nearer an ally's start than ours is left to it (`spot_open_in`). v2a02: both of ours queued their second
  extractor on one patch at f=1 (team 0 at (1952,1760), team 1 at (1872,1776)); team 0's waited 33 s and came at 83 s
  (winners 16 s).
- The engine's log prefix names no team, so two of our AIs in one game logged as one (`Skirmish AI <Anarvā-stable>:`):
  each line now ends ` @t<team>` when the setup has an ally (`Game::log_team`), and swing.py splits the log after the
  game (`split_log`: `infolog.txt` team 0, `infolog_t<k>.txt`, `infolog_all.txt` whole).

### Exposed 2026-12-23 (a basic Solar Collector closes when it is hit)

armsolar, corsolar and legsolar have a script answer to a hit (`HitByWeapon`) that the engine tells an AI nothing of: the
energy stops at once, once folded they take half the damage (`damagemodifier` 0.5), each further hit starts the wait
again, and `customparams.deactivate_time` = 8 s after the last hit they open. `Def::shut` (`defs::Shut`) holds it: the
wait from the unit's custom parameters, the dishes' turns from their scripts, the half from their unit files.

| | armoured from, after the first hit | energy back, after the last hit | armour off, after the last hit |
|---|---|---|---|
| Armada | 0.75 s | 9.5 s | 9.5 s |
| Cortex | 3 s | 11 s | 11 s |
| Legion | 1.79 s | 8 s | 11.35 s |

Players' games agree: 408 in `runs/replays_deep.db`, 414 Solars hit, 231 shutdowns, on again a median 11 s after the last
hit (Armada, 162) and 12 s (Cortex, 69), read once a second; no Legion Solar among them, and no advanced Solar ever shut.

- **Memory** (`play.rs`, `Unit::closed`): no energy, the half damage and `Unit_isActivated` 0 while closed.
- **Raids both ways** (`est/raid.rs` `stop_takes`): a Solar fired on loses its energy from the first hit, and for the wait
  after the last one if the raid leaves it standing. Read by `our_raid_takes`, `raid_takes` and, with its own tour, the
  hunts (`tour_takes`).

### Projectiles a shot (2026-12-27)

- `WeaponDef_getProjectilesPerShot` was never read, so a shotgun's shot counted as one pellet. 25 of the game's unit files have
  two or more: the Juggernaut 10, the Prowler 14, the Alaris 5, Legion's most. `defs::salvo` multiplies it in, for the game and the
  world model alike.
- **How long it stands under fire** (`Def::kill_secs`, near twice as long): the raids above, hunts, interceptions, attacks
  on a building, the commander's rescues and turns, the raid tour on our base (which the towers read) and `est/hold.rs`.
- **What our guns land** (`Brain::landed_hit`): a hit on a folded Solar is told halved, and is counted at its whole.

Still blind: whether a Solar is closed at this moment (a raid is priced as if it found it open); the same wait on jammers,
spies and targeting facilities, which go off without armour; a frame hit before it is finished. The tower job's own
kill time (`jobs/tower.rs` `t_kill`, over a whole site's health) still reads a Solar as open.

### Exposed 2026-12-20 (BAR's build priority switch, Liduric #152)

`CMD_PRIORITY` 34571 (`Game::build_priority`) was never sent: with every builder high, a shortage slowed every open job
alike. Liduric finished a Solar in 13-15 s, and ours took 33-42 s with 5-8 frames open at once. `Brain::priorities` now
sets it over the whole side. Memory plays the gadget (`play.rs` `priority_update`), with the stores over the incomes
for its interval and the engine's default share levels 0.99/0.95. Its order among the low builders is Lua's `pairs()`,
which memory takes as the unit ids. The forecast (`brain/sim.rs`) does not model the switch yet.

### Unmodelled in the in-memory world (2026-12-03, `core-rs/src/play.rs`)

**The twin (2026-12-09, v1a42).** The same code opened differently in memory and in the game, so a change judged in
memory never acted in the game. Three disagreements with the engine, found by playing the game's own tape and setting
its first decisions against the game's (`twin` gate): the defs BAR's Build Blocking gadget forbids on the map
(`unitdef_blocked_<id>` team rules params, 97 on Comet Catcher: water buildings were options in memory) are now read
from the tape; `Unit_getPos` answers a unit's mid position, not its base (the commander read 3.5 elmos off and the
first Solar's site flipped), learned per def from the tape's first answers, and the start is on whole elmos; at an
empty energy store the cycle's leftover paid every builder in full every other frame (39.2 energy a second used at an
income of 30; the game 28.7-31.1). After them the first six decisions agree. Still unmodelled: a mobile unit's mid
offset other than the commander's and the offset's turn with heading; the 16 frames before the commander's first
build step and 14 more on the first lab (it lands at 0:22.0 in memory, 0:23.0 in the game), which move the seventh
decision.

The world the brain plays in memory answers every question the brain asks (solo01, self01: no unanswered callback),
but some of the game is not modelled, so a decision that rests on these can't be judged there: features (an area reclaim or raise takes only the wrecks in its circle, the nearest first; the engine's also takes the rocks and trees in it; geothermal vents (a feature): a vent-only kind stands only where the tape's engine gave it a site (`Map_findClosestBuildSite`), none on Comet Catcher Remake 1.8; before 2026-12-06 Geothermals stood anywhere (self73: 92 of them); rocks and
trees: `getFeaturesIn` gives the wrecks only (modelled since 2026-12-08: a death's wreck, its reclaim and its raise, the raise's
energy in the team's books); a unit's reclaim is modelled since 2026-12-06, its health going and its metal back at the end; a finished unit's repair since 2026-12-09, its health back at the builder's `build_speed / buildTime` a second, free, the order done when whole: before it the order was dropped at once and the builder re-weighed every slow update, sim bb27), pathing (`PATH_INIT` gives the straight line, from any start: a walk from ground a unit can't stand on, which the engine leaves empty, is answered, so the raid origin `raid_from` of 2026-12-05 can't be judged there), terrain
and slope at build sites, acceleration and turning, weapon accuracy and projectile flight, water beyond depth (a site
that needs water fails at once where the map has none, 2026-12-04), a death script's length (a corpse is listed one
frame, 2026-12-04), air (cloak modelled since 2026-12-19: wanted and paid from the energy store, a unit is out of every foe's sight, on its radar unless stealthy, until it fires (128 frames) or a foe stands within its decloak distance, Recoil `CUnit::UpdateCloak`),
stockpiles and the D-gun, idle engagement by move state (an idle unit chases a target within its range plus `200 x moveState^2` and returns on its leash, Recoil `CMobileCAI::GenerateAttackCmd`, MobileCAI.cpp:1217; a mobile unit takes its lab's move state unless its def sets one, Unit.cpp:359-363, the Hammer holds position, armham.lua:22: the model's idle units fire only at what is in reach, 2026-12-06). The 2026-12-04 audit against Recoil and BAR source adds: sight and radar traced
over the ground (ours are circles), splash, veterancy, firing only at what is seen,
construction decay, and build stance and yard delays (both modelled since: a mobile builder's stance from its own compiled script run by `cob.rs`, 2026-12-21; a lab's yard and the commanders' stances measured). The opening's pace: the world built vs110's first minutes about a
third sooner than the engine did (vs110 against sim op111, the same orders; 2026-12-07); one cause found: the world answered a
new extractor's make at once, where the engine answers the last two slow updates' make (`CUnit::UpdateResources`), 0 then
half, and only once BAR activates it. The two-update sum is modelled now (`play.rs` `made_hist`, sim op119 reproduced vs112's
opening); the activation's delay is still unmodelled. The orders' net delay is modelled at its floor of one frame
(gate14); the engine's measured delay is still to come. Since the world runs on events (2026-12-07): a build or a stall is paid as a share of the
span's flow where the engine pays each builder's step whole or not at all (one frame's drift under a shortage; at an empty energy store the engine's slow-update cycle is played through since 2026-12-08, `cycle_paid`, sim t2h, and at an empty metal store since 2026-12-12, sim rd15b; the decision model `sim.rs` shares it in rounds since 2026-12-10, each running builder one step a round in creation order and the last round by its part, set against v1a42 by `sim_check`), and a
walk is planned at its order along a straight line, so a target that moves is followed only at the walker's next look. Each is listed in [models.md](docs/wiki/models.md) (*The world model*) and closes when the world models it, checked with
`play_check.py` against a recorded game.

## Terrain speed (exposed 2026-12-04)

`Map_getSpeedModMap` (per move class), `Map_getWaterDamage`, `UnitDef_MoveData_getSlopeMod`/`getSpeedModClass` and
`UnitDef_MoveData_getDepthMod` (per move type, each whole elmo down to the map's deepest) are read once with the ground
(`start::ground_of`). `ground::speed_mod` is Recoil's `CMoveMath::GetPosSpeedMod` with the move direction; the walk
fields (`Ground::make`, `Coarse`) cost each step by it, so `travel_secs` is the engine's time, and play.rs moves by it.
Hovercraft and ships follow `HoverSpeedMod`/`ShipSpeedMod` (water damage read by `Map_getWaterDamage`); `tools/parity.py`
sets all three against the engine's functions. Still blind here: `Map_getHardness` (craters, not movement).

## A weapon's range now (exposed 2026-12-04)

`CWeapon::range` is its def's until Lua changes it. BAR does so with experience for the `rangexpscale` units
(`unit_xp_range_bonus.lua`: armmav, up to x1.6; 2 of the 111 replays in `runs/replays.db` build it). Such a unit's range is
asked (`Unit_Weapon_getRange`, the def's ground mounts) after each hit it lands, ours and theirs in sight
(`Brain::range_grew`), kept in `World::range_now` while it lives and logged `[ANV-REACH]` when it changes. The threat
reads (`World::reach`: a builder's or a site's danger, a tower in reach, a raider's reach) use it. The height bonus is
not in `CWeapon::range`: `WeaponFacts::reach_at` adds it.

## Still blind (open)

- **Projectiles in flight** (2026-12-08): circling dodges a shell by the gun's facts (speed, blast), not by the shell
  seen; `play.rs` lands every shot on its target, so a dodge gains nothing in memory and is judged only in real games.

- **Experience** (2026-12-04): every hit gives its shooter experience (`CUnit::DoDamage`: 0.1 x experienceMult 0.3 x
  victim power / shooter power x damage / victim max health), and BAR's modrules turn it into up to x3.5 max health
  (`healthScale` 2.5) and x2.25 fire rate (`reloadScale` 1.25) on every unit. The fights count def health and reload.
  A seen unit's health is read live (`World::enemy_hp`), so its health is partly in; max health, reload speed and
  `Unit_getExperience` are not read, and `play.rs` gives no experience.
- **The flanking bonus in decisions** (2026-12-04): the facts are read (`UnitDef_FlankingBonus_*`, `Def::flank`) and
  `play.rs` plays them. Since 2026-12-04 each army unit's target is ours (`[ANV-AIM]`, by worth with the flank side in its
  rate); the fight values (`Force::strength`, the army's go/hold) still don't count the side a hit lands on, and where a
  unit stands to hit a flank is not chosen.
- **The unit limit** (2026-12-04): `Unit_getLimit`/`Unit_getMax` are not read.
- **Resurrection** (rs250): a player sees the Graverobbers raise our dead. The AI only counts the raised units as
  enemies; since 2026-12-07 the army prices a Graverobber in reach by the wrecks around it (`[ANV-AIM] threat=`), but
  the raising itself (its beam, the wreck it works on) is still not read. The tools reuse the raised unit's id as the killer (blind.txt: our lab killed by
  `armstump#22279`, our own Stout after it was raised).

- **hits taken by our unit types from each enemy type** (damage events: attacker def, victim def, damage) - to replace the modelled dodge (HitChance) with what this game shows; Levelers killed 130 Pawns the model said dodge half their shots (cmd_m75).

| Fact | Where it would come from | Decision it would improve |
|---|---|---|
| a human enemy's start marker | BAR's `luaui/widgets/map_startbox.lua` draws every human's marker for every player (an enemy AI's only with the mod option `allow_enemy_ai_spawn_placement`); the AI interface gives only our own start (`Map_getStartPos`) and `game_initial_spawn.lua` sets no rules param with the starts | the start guess and the first scout: against humans a player knows their starts before frame 0 (owner, 2026-12-03: "youre not aware of the starting box configurations?"); until exposed, we guess them (above) |
| the map's terrain types (speed per type) | the engine's footing test (`MoveDef::TestMoveSquareRange`, `CMoveMath::GetPosSpeedMod`) reads the type map with the slope and the depth; read since 2026-12-04 (`Map_getSpeedModMap`, *Terrain speed* above) for walking; the footing test itself is not | the start check: rs279's third AI sent (3988,7490), flat (slope 0.001 in ±32), 410 from its nearest ally, in the box, and the game placed it at (4828,8588). A type with no speed there would refuse it; not shown yet (the other suspect is the feature rectangle) |
| armour classes and damage per armour type | unit files (`weapondefs.damage`), via gen_facts | matchups (light vs heavy vs air) |
| the turret's turn, and the fixed arc in anything but circling | `turretspeedy` in `WeaponDef_getCustomParams` (on the tapes, unread); the arc is read (`Weapon::arc`, above) and weighed by the circling choice alone | where artillery stands and points: `armmart`, the Shellshocker and the Wolverine fire only within 90 degrees of the hull's front. In 49 real games (v1a01-v1a54, 10:00-18:00) the `armmart` fired 14.8 shots a minute at foes within 45 degrees of its front, 1.8 at 90-135 and none behind, and 38% of its time in reach every such foe was past 90 (2026-12-14) |
| weapon accuracy, spread, reload vs burst | unit files, via gen_facts | effective dps against small and fast units |
| splash falloff (edge effectiveness) | unit files | splash damage away from the centre |
| paralysis (EMP), slow, veterancy | unit files, unit state | strength of EMP units, veteran units |
| the enemy army we can't see (partly: RaidExists since 2026-11-27, from their lab and income) | estimate from their income and time (not a fact) | fights against a mostly unseen army (we saw 1-15 units of 5000+ metal)  swe303 at 26 min: enemyArmyKnown 43 against a true 583 units' worth; the Director's ratio and attacks read the seen part only, while Radar infers their army from their income (perInc x EcoPos::theirs) - the same estimate should feed the attack decision. 2026-11-29: the raider count is corrected by sighting their lab (Production::ObserveRaidLab, `[ANV-RAIDOBS]`: k known armed units in T s since their lab, rate (k+1)/T; smk41 0.04/s against the model's 0.12/s), which a player reads from a scout at their lab. 2026-11-29 (smk344-347): one estimate for the lab and the Director, as a player bounds it: what their labs can have made at their income, held to our own fighter share of all metal spent (start bank + their income since, less what their income stands on: extractors, energy, labs only) less the metal of their armed units seen to die (`Production::raidDeadCostM`; subtracting all kills counted extractor kills against their army). ANV-CHECK `army ~X (made M start S dead D), held to H`: smk347 H 350/587/632/771/1757 against a true 172/215/691/1111/1498 at 3-8 min (before: 0 until 4:00). The start bank is read once the game grants it (the first update read 0) |
| their lab's split between raiders and constructors (a player reads it from the units seen and the clock) | estimate from their lab, income and what was seen | the unseen army: RaidExists turned all their income into raiders, 1.6-3.5x the truth (sight gaps, swe156-160) |
| seen units as a cap on the estimate (a seen army lowers the model, not only raises it) | the units seen and their last-seen time | swe160: 3 corak seen, the model said 14.5 |
| memory of enemy units seen earlier (where, how many, heading) | a per-unit last-seen record | the raid threat between sightings |
| their expected extractor count from the clock and their start (partly, 2026-11-29: spots read in the order they take them, nearest their start first; a dark spot counts with the share T/(T+O) of taken against open-looking spots nearer their start; without seen units their walk is their constructors' and commander's speed from their side's unit facts) | their spots by distance, their constructors' walk | raid targets for an idle army; we saw 0 of their 3-5 to 3:00 (swe151-155) |
| which plant they opened (bot lab or vehicle plant) | the first lab or units seen; inferable from the first raiders | the raider type modelled (corak from corlab while BARb opened a vehicle plant, swe157/159) |
| wrecks (partly, 2026-12-01: features near a builder, their value and reclaim time are read and reclaimed; who resurrects them is still blind) (features with a unit's metal) and who resurrects them (rs182: their Graverobbers raised 10 of our dead Pawns; rs196: 6 Graverobbers, 54 resurrect orders 6:04-11:35, 6 of ours raised and read on radar by speed as Birdeater/Construction Vehicle - the speed guess assumes their own faction; rs200: a raised Pawn of ours killed our extractor at (1984,640) at 11:46, unlogged; rs201: 16 Graverobbers, 105 resurrect orders, 9 wrecks raised 9:57-14:28 while we reclaimed none; rs202: our dead forward Bot Lab raised at 6:53 and producing; v1a11: 45 of our dead raised, 4,586 metal) | `getFeatures`/`Feature_getDef`/`FeatureDef_getContainedResource` in the engine's AI callback, and a seen unit built with no builder | reclaim our wrecks before they are raised; count raised units in their army; a wreck field as a target |
| the engine's remaining unit callbacks | `core-rs/src/ffi/` against `game.rs` | as needed |

- **Game build blocks** (BAR Build Blocking API, team rules param `unitdef_blocked_<id>`: terrain_wind, terrain_water, terrain_geothermal): exposed 2026-11-26 - the core sets blocked defs unavailable (`CBuilderManager::Watchdog`, [ANV-BLOCKED]).
- **The enemy commander's assumed position** (2026-11-29, smk342-343): seen, where it was seen; never seen, at their start (AiEnemyBasePos, def from AiEnemyCommanders), dropped once that spot is in our LOS without it. Cover counts its threat within range + speed x time, as a player assumes the commander is home (smk342 7:20: Blitzes lost 384 metal in 2 s to an unseen commander's D-gun in their base).

### Inferred 2026-11-30 (towers known by their shots, rs132)

A hit from an attacker we can't see still names its weapon (`SUnitDamagedEvent.weaponDefId`; the attacker's id comes too, but
an id out of our sight and radar tells nothing of where it stands: "unseen" is that, not `attacker < 0`, which heard
nothing in rs133 while a Guardian killed 15 Tidals at 0% sight). A player sees the beam come out of the dark and knows a tower is there. When only
buildings carry that weapon, `Brain::hear_shot` keeps a ghost of the costliest of them: the building cells within the
weapon's reach of every such hit, on the line the event's direction points along (within one footprint; the engine sends `dir` toward the shooter's error position, seen or not), less every bit of ground our units have looked at since. A hit whose line misses every cell left starts the ghost again from it (the radar error bends the line). Spread over the whole disc, the gate's game in memory (2026-12-11) placed Punishers 400 from the hit while they fired from 1,300. Its middle cell goes into
`world.enemies` (a negative id), so the attack valuation's `on_way`/`approach`/`cover` count it. It goes when a seen
unit of that def stands in its cells or no cell is left. Log `[ANV-HEARD]`. rs132: a Twin Guard and a Guardian, never
seen, killed ~14 Pawns in two attacks on the same place (9:34, 12:00).

### Exposed 2026-11-30 (extractor sites, the game's own tests)
- `AiMexValidAt(spot, pos)`: BAR's own extractor test, ported line for line from `common/upgets/api_resource_spot_finder.lua`
  (GetSpotsMetal grouping + IsBuildingPositionValid, as `cmd_mex_denier` AllowCommand uses it) on the same metal map. The
  synced gadget can't be called by an AI (BAR answers no RecvSkirmishAIMessage for it). Check: accepts 80 of 80 published
  spot centres (smk364); farthest accepted site 112-128 elmos per spot (smk365).
- `AiMexSpotHeld(pos)`: the denier's other refusal (mexExists): an allied extractor within the radius of the closest spot.
  It lets an order through only when it stands exactly on that extractor (`ux == cmdX and uz == cmdZ`): an upgrade is
  ordered at the old extractor's position (2026-12-07, jobs/mex.rs; vs100: 58 of 58 Moho orders refused before). The
  in-memory world models the denier, the stacking of a stronger extractor on a weaker one (yardmap `YARDMAP_STACKABLE`)
  and BAR's `unit_mex_upgrade_reclaimer` (the old one destroyed and its metal refunded at finish).
- `AiMexRadius()`, `AiMexYieldAt(pos)`: the map's extractor radius; metal under a circle at pos.
- `AiBuildRefusal(def, pos)`: which test refuses a site (terrain / engine TestUnitBuildSquare / spot not open / blocking map).

### Exposed 2026-11-30 (the enemy base, smk379)
- **The enemy base from the best evidence** (`AiEnemyBasePos`, 26 script decisions): a seen lab, else their buildings
  inside their start box, else all seen buildings, else the box centre. smk379 ranked their claims from the box centre
  (7372,3072), 2420 from their start (6899,684); the mean of all buildings is pulled toward us by the extractors our
  raiders see out front. Logged each minute in [ANV-CHECK] ("from base"). Still blind: where in their box they start
  before anything is seen (a player assumes where they would stand, then scouts).
- **Revised 2026-12-04 (gate10)** (`Brain::refine_enemy_home`): with no lab of theirs standing, a start that is still
  open comes before their buildings. Their builders walk out from it, so the open start nearest their buildings (by
  metal) is their base. A start is ruled out only by a look over it that saw no lab of theirs near it; towers and
  extractors there don't keep it open. Before this, the costliest building known in their box stood for their base: a
  tower line at (6832,2576), 1,893 from their start (6899,684), from 7:00 to the end. Replayed on gate10: 220 off from
  5:00 to 11:00, then 750 off (`decide`, `[ANV-RAID] their_home`).

### Inferred 2026-12-20 (where they start when the game places them; how far their lab stands)
- **Starts placed before the game** (`setup.rs` `starts`, `[ANV-THEIRSTART] placed before the game`): a script that
  sets each team's `startposx`/`startposz` (start type 3, a replayed game) tells where they stand, as the start screen
  tells a player. With no box in the script and no read of it, the guess fell to the map's centre: puppet lid_g1 sent its
  first Tick to (4096,3072) at 1:41 while Liduric stood at (6899,684).
- **No box, the whole map is searched** (`Brain::scout`): the box grid fell to none with no box, and no scout went out
  from 2:11 to 13:07 in lid_g1.
- **How far their lab stands from their start** (`their_lab_walk`): their commander's pace over the seconds our own best
  order walks before its lab (`plan_walk`), not over the whole time to our lab (walks and builds: ~4,300, which no look
  could ever cover; sims cc_prio4_1/3 sent a Rover to (888,2447) five times over 8 minutes after it had seen Cortex
  extractors and no lab there). Now a look rules a start out and the next look goes elsewhere; seeds 2 and 4 found
  Liduric's lab by 3:01.

### Inferred 2026-11-30 (where they start, rs095)
- **Their start before anything is seen** (`[ANV-THEIRSTART]`): our own start evaluator run on their box with the
  boxes swapped - where a player assumes they stand, as they would. rs095's scout looked from the box centre (7373,3072)
  while BARb stood at (6899,684). Their buildings seen replace it (refine_enemy_home); those seen and killed are
  remembered and pick among the starts left, as a player remembers where their extractors were (`their_built`, gate08). Scouting (`[ANV-SCOUT]`) then looks
  there; `tools/check_game.py` prints the budget and the seen economy against the truth each minute.
- **Every enemy player's start, not one** (2026-12-03, rs278): with n players against us the evaluator places n starts
  one after another, each seeing those placed before it as allies and refused where the game would refuse it
  (`tooCloseToSpawn`, the ground), as their players place them. After the first, the box is weighed on a grid of one
  look (the least sight among our labs' fighters plus their commander's build reach; 5.4 s for 7 starts instead of 41.7 s on
  the build-reach grid). rs278 replayed (team 0): 5 of the 8 guesses are within 220 of a real start, while before all 88 of
  ally 0's scout sends went within ~500 of (7345,5148) and the other seven starts were never looked at. A scout that has
  seen every guessed start searches the box.

### The Rust core reads the engine directly (2026-11-30)

There is no script and no bridge any more: `core-rs` calls the C AI interface itself, so a fact the engine exposes is a
getter away. What the first games needed:
- `UnitDef_isMoveDataAvailable` before any MoveData getter (they dereference the move type unchecked); `mobile` = a move
  type or flight, `factory` = an immobile builder with a mobile option (no `isFactory` getter; `isAbleToMove` is true
  for BAR's labs).
- `UnitDef_getLosRadius`: each spot's last-seen frame (what our eyes covered), which drives the raid's next spot.
- Still blind: the engine's own line-of-sight map is not read yet (sight is computed from our units' radii, without
  terrain); the radar map is not read.

### Exposed 2026-11-30 (which of their kinds can reach us, rs092)
- **Move types with a path between the start boxes** (`Brain::reach`, `[ANV-REACH]` at start): the engine pathfinder's
  approximate length from their box to ours, once per path type. A player sees from the map that ships can't come on a
  land map; before anything of theirs was seen, the budget was spread over every Cortex kind, ships and submarines on
  Comet Catcher among them.
- **Every armed mobile unit's facts** (`[ANV-DEF]` at start): hp, metal, energy, speed, sight, armour class, and per
  weapon kind, range, damage, salvo, reload, area and target categories - so a lost fight is read against them.

### Exposed 2026-11-30 (the ground at a lab's door, rs098)
- **The slope map** (`Brain::slope`, `[ANV-SLOPE]` at start): the engine's slope per 16-elmo square, on the same scale as
  a move type's max slope. A player sees a mound in front of a lab; the AI placed a Vehicle Plant facing one (rs098:
  heights 286-321 against the plateau's 237) and its units could not leave for three minutes.
- **An ally's lab's facing** (`World::ally_face`, 2026-12-24): read once, when the ally's lab is first seen, so nothing of
  ours goes up in its door and nothing of theirs is missed in ours. Still unread: allied buildings in the walling test and
  in walks, and an ally's site before its frame stands.
- **A building's facing** (`Game::unit_facing`): which way each of our labs opens, so no building goes in front of its
  door (`brain/site.rs`; the lab pick's note logs each facing as `fN:blocked/path`).
- Still blind: a lab with a queue and nothing being built, and a unit holding an order without moving. Both showed only
  in the deep capture (rs098: d_state `building=None` 3:00-5:55, d_pos v=0) - `[ANV-CHECK]` read them as working.

### Exposed 2026-12-01 (where a weapon can hit, rs177/rs180)
- **Whether a unit stands in water** (`Def::in_water`: `UnitDef_isFloater`, `UnitDef_isAbleToHover`, or
  `UnitDef_getMinWaterDepth` > 0). A torpedo hits only targets in water (`defs::hits_where`). Before this, the Anemone's
  torpedoes counted against Incisors on land (rs177 `tower:armdl worth=3532`).

### Inferred 2026-12-01 (a radar blip's kind from its speed; owner: "you can get the unit from it's speed on the radar")
- The engine gives a radar blip's true velocity (`AICallback::GetUnitVelocity` returns `unit->speed` for a unit in
  radar; only the position carries the radar error).
- Each blip's top measured speed is read as the def whose top speed is the nearest at or above it: among their faction's
  tier 1 first, then among every mobile def (`Brain::read_blips`, `[ANV-HEARD] ... read as X by its speed`).
- Before this, a blip had no def. Raids seen only on radar counted as nothing in the force and the raid forecast.
- rs172 tape: Grunts #15156 and #13218, which raided home at 2:05-2:13, read as corak at speed 81, both right.
- Killed enemy kinds are now kept too (`World::killed_kinds`), so the raid's mix doesn't forget a kind once its only
  seen unit dies (rs171: the forecast went back to Rascals after the Grunt died).

- **When each of our units last fired** (2026-12-01, owner: "address those constant zeros"). `Game::unit_last_shot`:
  `Unit_Weapon_getReloadFrame - Unit_Weapon_getReloadTime` per weapon, which is exact: the engine sets
  `reloadStatus = frame + reloadTime / reloadSpeed` (Weapon.cpp:503), and the callback returns that divisor's result.
  `microFired` used to count only `EVENT_WEAPON_FIRED`, read then as manual fire alone (D-Gun shots), and the other four micro
  fields were written as fixed zeros. Corrected 2026-12-05 from the source: the event comes for every salvo of a unit running
  an attack order (Recoil `CCommandAI::WeaponFired`, CommandAI.cpp:1765-1808, `inCommand == CMD_ATTACK`), so such a unit's
  last shot is told (`Game::weapon_fired`, `fire_told`) and its reload is no longer asked (gate16 17:00:
  `ReloadFrame@w.micro` 794 of 1,266 the answer it had); taped with the unit's id from then, and raised by the world model
  (`play.rs` `combat`) by the same rule. `Brain::micro` now measures each slow update, as unit-seconds per minute:
  contact, fired, idle in reach, hit without replying, outranged, and hit while standing still.
  On rs173, contact was 2-23 unit-seconds a minute.
- **A unit's body radius** (`UnitDef_getRadius`, `Def::radius`). The engine hits a unit when a blast reaches its surface
  (GameHelper.cpp `GetPointSurfaceDistance`). The D-Gun's own-unit check measured to the centre: `ours=-0` on all ten
  rs173 shots, and Construction Bot #11460 died to our D-Gun at 2:23.

### Exposed 2026-12-01 (the commander's fight, rs190)
- **A weapon that fires submerged** (`WeaponDef_isFireSubmersed`, `Weapon::submersed`, `:sub` in `[ANV-DEF]`): the commander's
  underwater laser was counted on land and doubled its dps against Brutes (rs190 13:11, the commander died).
- **Our energy free for a manual shot** (`Defs::e_ours`: income less `Economy_getUsage`, plus the store over one reload):
  the D-gun was priced from the whole income while the store stood empty. BARb's own spending stays blind (their D-gun is
  priced from the income, which a player can't see either).

### Exposed 2026-12-01 (a shot's reach at a height and over the ground, rs248)
- **Reach at a height** (`Weapon::reach_at`, defs.rs): the engine's CWeapon::TestRange ported. A plain weapon reaches
  `sqrt(range² - (dy·heightMod)²)`, a Cannon its ballistic range at that drop (CCannon::GetStaticRange2D). Range, speed,
  gravity and heightMod come from the weapon def.
- **Whether the shot clears the ground** (`Weapon::path_clear`): the low cannon arc, or the straight line, tested against
  `Map_getElevationAt` every map square. In rs248 the Hammers' arc ran into the slope in 640 contacts, 567 of them without a
  shot. Units now step to the nearest place they can fire from (`[ANV-STEP]`, `microShort`/`microStepped` in `[ANV-CHECK]`), and an idle unit with nothing in reach steps to its own reach of a known gun that outreaches it (sim hr1b: a Punisher on radar killed 178 units in 15 minutes, never aimed at).
- Still blind: cylinder targeting (`cylinderTargeting`) is not in the AI interface; read from the analyzer widget only.

## The practice world: teams and gifts

- `getEnemyTeams` holds Gaia, as the engine's list does (`Play::enemy_teams`); BARb counts it less one. Without Gaia a
  hosted BARb had no enemy team: our guns' reach at 0.4 for it, and the second of two gave its fighters away.
- Still unmodelled: units and resources given from one AI to another (`COMMAND_SEND_UNITS`, `COMMAND_SEND_RESOURCES`).
  `misses` counts only the questions left unanswered; one answered wrongly, as this was, shows nowhere.

## Known 2026-12-24, and what we do with it

From the three games lost to players that night and the work after them. "Blind" is not in the AI interface; "unused" is
there and no decision reads it.

| Fact | State | What it cost |
|---|---|---|
| Allies' buildings | read for a lab's site, facing and doorway, and in the walling test; a walk forgets nothing when an ally builds (`forget_ground` hears of ours only) | our T2 lab's doorway was built on (Angel Crossing) |
| Giving resources and units to an ally (`COMMAND_SEND_RESOURCES`, `COMMAND_SEND_UNITS`) | unused; the practice world doesn't carry them out | a T2 lab each where one would do for the team |
| Height: a gun's reach at a height (`Weapon::reach_at`), whether the ground is in its way (`path_clear`) | read in unit micro alone; no fight forecast, army position, tower or radar counts it | "YOU SEEM TO HAVE SERIOUS ISSUES WITH ELEVATION" |
| Cancelling what a lab builds | possible, unused | a lab can't turn to a sudden raid until its unit is done |
| Which layer a unit can hit (land, water, air) | read for our own choices; v1a92 still sent 2 orders at what the unit could not hit | shots never fired |
| Cameras (Beholder, Argus: cheap hidden eyes) | no decision weighs one for its sight | "radar coverage is the second best after real vision (cameras exist too)" |
| A frame nobody builds loses its progress: after 9 s, a step every 15 frames (Recoil `Unit.cpp`) | not in the economy forecast | v1a94's first Advanced Bot Lab decayed from 81% to 2% |
| Engine calls made in a real game | not counted; our own sums are (`[ANV-TIME]`) | a game's real cost is read from memory games only |
| Ground a building has levelled | computed for a plant's own door only (`build::Sites::door_slope`, 2026-12-28); walks, sites and slopes still read the ground as the map had it | v1a200 T1's Vehicle Plant let out 1 unit that climbs and none of its cars and tanks |
| Units that never leave their plant | not noticed: the plant goes on being bought from | the same plant, 1:42 to 22:20; 13,442 metal earned, 3,213 used |
