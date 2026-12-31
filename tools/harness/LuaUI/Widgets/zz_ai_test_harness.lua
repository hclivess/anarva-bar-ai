-- Test harness for headless AI-vs-AI runs. Only copied into the test write-dir by run_match.py.
function widget:GetInfo()
	return {
		name    = "AI Test Harness",
		desc    = "Speeds up sim, logs team stats, quits at game end",
		author  = "tactician-dev",
		layer   = 0,
		enabled = true,
	}
end

local MAX_FRAMES = tonumber(Spring.GetConfigString("HarnessMaxFrames", "")) or (30 * 60 * 30)
-- times real time, as fast as it goes by default. At 1 the game runs as a person plays it: the freeze of 2026-12-30 (orders up
-- to 34 frames late) never showed at 4-8x (`run_match.py --speed 1`)
local SPEED = tonumber(Spring.GetConfigString("HarnessSpeed", "")) or 60

-- metal killed and lost, from each death (killed_m/lost_m printed the engine's unitsKilled/unitsDied: unit COUNTS, so
-- swe310 read "kill share 0.33" from 2 kills vs 4 losses while we had killed 240 metal and lost 181; swe309-313 spectator).
-- A death counts when an enemy team killed it (a cancelled frame or a self-destruct is no kill), at the metal built so far.
local killedM, lostM = {}, {}
-- and the units, counted by the same rule (an enemy's kill, frozen when the game is decided): the metal says what a
-- fight was worth, the count how many it took (owner, 2026-12-08: "units killed stats ... per count")
local killedN, lostN = {}, {}
local junoN = {}  -- radars and jammers each team's Junos destroyed (UnitDestroyed)
-- The game is decided when a side's last commander dies: BAR then blows up everything that side has, and those deaths are
-- no kills (owner, 2026-12-01: "endgame stats are broken because everything explodes when you kill commander"; rs226: killed
-- 8540 at 21:00, 11240 in the final line at 21:12, army and buildings 0). `decided` logs every team at that moment and the
-- counters stop there; the final line repeats the frozen counters, its army and buildings are what the blast left.
-- A side, not a team: in a 4v4 the allies play on after one team's commander. v1a113 was told lost at 16:23 and its counters
-- stood still from there, while it was played to 42:26 (owner, 2026-12-25: "you cannot even count time"). `side_fell` says
-- that the `decided` lines before it are by this rule; in team games without it they mark the first commander's death.
local decided = false
local logAll
local function lastCommander(unitID, unitTeam)
	for _, team in ipairs(Spring.GetTeamList(select(6, Spring.GetTeamInfo(unitTeam, false))) or {unitTeam}) do
		for _, u in ipairs(Spring.GetTeamUnits(team) or {}) do
			local d = UnitDefs[Spring.GetUnitDefID(u) or -1]
			if u ~= unitID and d and d.customParams and d.customParams.iscommander and not Spring.GetUnitIsDead(u) then return false end
		end
	end
	return true
end
-- the sides that still have a commander, but for the one that falls now; their teams; and whether one of ours is among them.
-- An FFA is decided when one side is left or none of ours is: what the others then do among themselves is no game of ours
-- (owner, 2026-12-27: "you will play 1v1 4v4 and FFA")
local outWith, outPlace   -- the teams left when ours fell with more than one side standing, and the place that gives us
local function standing(fallen)
	local left, teams, ours = {}, {}, false
	for _, ally in ipairs(Spring.GetAllyTeamList()) do
		local alive = false
		for _, team in ipairs(ally ~= fallen and Spring.GetTeamList(ally) or {}) do
			for _, u in ipairs(Spring.GetTeamUnits(team) or {}) do
				local d = UnitDefs[Spring.GetUnitDefID(u) or -1]
				if d and d.customParams and d.customParams.iscommander and not Spring.GetUnitIsDead(u) then alive = true end
			end
		end
		if alive then
			left[#left + 1] = ally
			for _, team in ipairs(Spring.GetTeamList(ally)) do
				teams[#teams + 1] = team
				local _, name = Spring.GetAIInfo(team)
				if name and name:find("^Anarva") then ours = true end
			end
		end
	end
	return left, teams, ours
end
-- the observer's track (tools/watch.py; owner, 2026-12-26: "we need continuous high quality observation and fill gaps in
-- it"): live_track.txt holds every finished unit that moves, by its id, each 2 s where it moved, was hurt or got another order,
-- and every death with its place and killer. The 5 s snapshots have no ids: nobody could be followed, and who killed what
-- was known only from our own AI's log. Rows, tab-separated:
--   F frame
--   U id team kind x z hp% order target     order: the engine's command id (0 none, below 0 builds that def); target: a unit
--                                           (#id), a place (x,z) or -
--   D frame id team kind x z built% killer-id killer-team killer-kind     (- for what the engine doesn't name; ~ before the
--                                           kind: not named at the death, so what hurt it in that same frame, by its weapon)
--   G frame id team kind x z from-team      it changed hands alive: given by an ally or captured
--   R frame id team kind x z                it was raised from a wreck
local track, trackLast = {}, {}   -- the rows of the 2 s in hand; unit -> its last row, cleared at its death
local lastHit = {}   -- unit -> what last hurt it (id, team, kind, frame, whether it took the last health; the engine often names only the weapon), cleared at its death. An aircraft shot down crashes for up to 15 s before it dies, so its killer is the blow that took its last health, not one of that frame
local function came(row, unitID, unitDefID, unitTeam, from)
	local ud = UnitDefs[unitDefID]
	local x, _, z = Spring.GetUnitPosition(unitID)
	if ud and x then
		track[#track + 1] = string.format("%s\t%d\t%d\t%d\t%s\t%d\t%d%s\n", row, Spring.GetGameFrame(), unitID, unitTeam, ud.name, x, z,
			from and ("\t" .. from) or "")
	end
end
function widget:UnitGiven(unitID, unitDefID, unitTeam, oldTeam)
	trackLast[unitID] = nil
	came("G", unitID, unitDefID, unitTeam, oldTeam)
end
local lastPos  -- each ground unit's position at the last second (the walked distance, below): forgotten at its death
function widget:UnitDestroyed(unitID, unitDefID, unitTeam, attackerID, attackerDefID, attackerTeam)
	lastPos[unitID] = nil
	trackLast[unitID] = nil
	local ud = UnitDefs[unitDefID]
	if not ud or decided then return end
	local dx, _, dz = Spring.GetUnitPosition(unitID)
	if dx then
		local _, _, _, _, built = Spring.GetUnitHealth(unitID)
		local kd = attackerDefID and UnitDefs[attackerDefID]
		local by, bt, bk = attackerID, attackerTeam, kd and kd.name
		local hit = lastHit[unitID]
		if not by and hit and (hit[4] == Spring.GetGameFrame() or hit[5]) then by, bt, bk = hit[1], hit[2], "~" .. hit[3] end
		track[#track + 1] = string.format("D\t%d\t%d\t%d\t%s\t%d\t%d\t%d\t%s\t%s\t%s\n", Spring.GetGameFrame(), unitID, unitTeam,
			ud.name, dx, dz, math.floor(100 * (built or 1)), tostring(by or "-"), tostring(bt or "-"), bk or "-")
	end
	lastHit[unitID] = nil
	if attackerTeam ~= nil and attackerTeam ~= unitTeam and not Spring.AreTeamsAllied(attackerTeam, unitTeam) then
		local _, _, _, _, progress = Spring.GetUnitHealth(unitID)
		local m = ud.metalCost * (progress or 1)
		lostM[unitTeam] = (lostM[unitTeam] or 0) + m
		killedM[attackerTeam] = (killedM[attackerTeam] or 0) + m
		lostN[unitTeam] = (lostN[unitTeam] or 0) + 1
		killedN[attackerTeam] = (killedN[attackerTeam] or 0) + 1
		-- radars and jammers a Juno destroyed (owner, 2026-12-08: "add chart for radars and jammers destroyed by
		-- juno"), credited to the Juno's team; a commander's own radar is no radar building or unit
		local ad = attackerDefID and UnitDefs[attackerDefID]
		if ad and ad.name:find("juno", 1, true) and not (ud.customParams and ud.customParams.iscommander)
			and ((ud.radarDistance or ud.radarRadius or 0) > 0 or (ud.radarDistanceJam or ud.jammerRadius or 0) > 0) then
			junoN[attackerTeam] = (junoN[attackerTeam] or 0) + 1
		end
	end
	if ud.customParams and ud.customParams.iscommander and lastCommander(unitID, unitTeam) then
		local left, teams, ours = standing(select(6, Spring.GetTeamInfo(unitTeam, false)))
		-- with more than one side left and ours among them an FFA plays on; the numbers must not stop at the first fall
		if #left > 1 and ours then
			Spring.Echo(string.format("[HARNESS] side_out f=%d team=%d left=%d", Spring.GetGameFrame(), unitTeam, #left))
			return
		end
		if #left > 1 then outWith, outPlace = teams, #left + 1 end
		logAll("decided")
		Spring.Echo(string.format("[HARNESS] side_fell f=%d team=%d", Spring.GetGameFrame(), unitTeam))
		decided = true
	end
end

-- damage in metal: hp taken x the unit's metal per hp (dmg_out/dmg_in are hp, so a scout's 100 hp weighed as much as a lab's)
local dmgOutM, dmgInM = {}, {}
-- widgets get no attacker in UnitDamaged (unsynced code may not learn who fired): the damage is credited to the teams not
-- allied with the victim, shared equally (in a 1v1, the one opponent)
local gaia = Spring.GetGaiaTeamID()
-- each team's foes, once: alliances are fixed for the game. A new table per hit was garbage made faster than LuaUI's
-- collector frees it in the big late fights (rs266: LuaUI at 871 MB at 37:25, the widget removed at 44:01 with ~700 units)
local foesCache = {}
local function foesOf(team)
	local f = foesCache[team]
	if f then return f end
	f = {}
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= gaia and not Spring.AreTeamsAllied(t, team) then f[#f + 1] = t end
	end
	foesCache[team] = f
	return f
end
-- nuke damage (owner, 2026-12-08: "add chart for nuke damage"): the metal-weighted damage of weapons an anti-nuke can
-- stop (their def's `targetable`, the flag interceptors read), dealt and taken, credited like the damage above
local nukeOutM, nukeInM = {}, {}
local isNuke = {}
for id, wd in pairs(WeaponDefs) do
	if (wd.targetable or 0) > 0 then isNuke[id] = true end
end
-- damage dealt by weapon kind (owner, 2026-12-08: "in charts separate damage types (laser, plasma, torpedo, bomb,
-- etc)"), metal-weighted like the damage above and credited to the victim's foes: each weapon def's kind once, from its
-- engine type; a unit's death or self-destruct blast is "explosion", a weapon an anti-nuke can stop is "nuke", and the
-- engine's own damage (debris, crushing: a negative weapon id) is "other". Written as dd_<kind>= on every team line
local DMG_KINDS = { "laser", "plasma", "missile", "torpedo", "bomb", "lightning", "flame", "dgun", "emg", "nuke", "explosion", "other" }
local KIND_OF_TYPE = { BeamLaser = "laser", LaserCannon = "laser", Cannon = "plasma", MissileLauncher = "missile",
	StarburstLauncher = "missile", TorpedoLauncher = "torpedo", AircraftBomb = "bomb", LightningCannon = "lightning",
	Flame = "flame", DGun = "dgun", EmgCannon = "emg" }
local kindOf = {}
for id, wd in pairs(WeaponDefs) do
	kindOf[id] = isNuke[id] and "nuke" or KIND_OF_TYPE[wd.type] or "other"
end
for _, ud in pairs(UnitDefs) do
	for _, n in ipairs({ ud.deathExplosion, ud.selfDExplosion }) do
		local wd = n and WeaponDefNames[string.lower(n)]
		if wd then kindOf[wd.id] = "explosion" end
	end
end
local dmgKind = {}  -- team -> kind -> metal dealt
-- where damage was taken (owner, 2026-12-08: "also split/unify where damage was taken - buildings, light units, air
-- units, heavy units, hovercrafts, bots, vehicles, t1,t2,t3 etc"), metal-weighted like the damage above, by the hit
-- unit's def, classed once: what it is (building, commander, bot, vehicle, hover, air, ship, sub, from its move type's
-- name as BAR names them), its tech level (BAR's customParams.techlevel) and, for a mobile unit, light or heavy (its
-- health below or above the median of the game's mobile unit defs). Written as dt_<class>= on every team line
local TAKEN = { "building", "commander", "bot", "vehicle", "hover", "air", "ship", "sub", "t1", "t2", "t3", "light", "heavy" }
local classOf = {}  -- unitDefID -> { what, tier, weight or nil }
do
	local hps = {}
	for _, ud in pairs(UnitDefs) do
		if ud.canMove and not ud.isFactory and (ud.health or 0) > 0 then hps[#hps + 1] = ud.health end
	end
	table.sort(hps)
	local median = hps[math.max(1, math.ceil(#hps / 2))] or 0
	for id, ud in pairs(UnitDefs) do
		local md = ud.moveDef and ud.moveDef.name or ""
		local what
		if ud.customParams and ud.customParams.iscommander then what = "commander"
		elseif ud.canFly then what = "air"
		elseif not ud.canMove or ud.isFactory then what = "building"
		elseif md:find("uboat", 1, true) then what = "sub"
		elseif md:find("boat", 1, true) then what = "ship"
		elseif md:find("hover", 1, true) then what = "hover"
		elseif md:find("tank", 1, true) then what = "vehicle"
		else what = "bot" end
		local tl = math.max(1, math.min(3, tonumber(ud.customParams and ud.customParams.techlevel) or 1))
		local weight = (what ~= "building") and ((ud.health or 0) > median and "heavy" or "light") or nil
		classOf[id] = { what, "t" .. tl, weight }
	end
end
local dmgTaken = {}  -- team -> class -> metal taken
local function addTaken(team, unitDefID, m)
	local c, dt = classOf[unitDefID], dmgTaken[team] or {}
	dmgTaken[team] = dt
	if not c then return end
	for i = 1, 3 do
		if c[i] then dt[c[i]] = (dt[c[i]] or 0) + m end
	end
end
-- damage dealt by each unit type (owner, 2026-12-09: "add a new chart: total damage per unit type" / "barchart"): per
-- shooting team and the shooter's def, the hp it took off (no overkill) and that hp in the hit unit's metal, summed over
-- the game; written as blocks into live_dmg_hist.txt every 5 s with the unit snapshots (tools/live.py: the `dmg` view).
-- A hit whose shooter is gone or unknown (a death blast, a shooter the engine doesn't name) is credited to "-"
local dmgBy = {}  -- team -> defID or "-" -> { hp, metal }
-- each weapon def's unit def, once (the first that carries it): the shooter's type of a hit, as widgets get no attacker
local weaponOwner = {}
for udid, ud in pairs(UnitDefs) do
	for _, w in ipairs(ud.weapons or {}) do
		if w.weaponDef and weaponOwner[w.weaponDef] == nil then weaponOwner[w.weaponDef] = udid end
	end
end

function widget:UnitDamaged(unitID, unitDefID, unitTeam, damage, paralyzer, weaponDefID, projectileID, attackerID, attackerDefID, attackerTeam)
	if decided or paralyzer or damage <= 0 or unitTeam == gaia then return end
	local ud = UnitDefs[unitDefID]
	if not ud or (ud.health or 0) <= 0 then return end
	local hp = Spring.GetUnitHealth(unitID) or 0
	local took = math.min(damage, math.max(0, hp + damage))
	local m = took * ud.metalCost / ud.health  -- hp is after the hit; no overkill
	local foes = foesOf(unitTeam)
	if #foes == 0 then return end
	-- widgets get no attacker (v1a29: 0 rows in 271 blocks), but they get the weapon: the shooter's type is the unit def
	-- that carries it (weaponOwner, once from the defs), its team the victim's one foe (a 1v1)
	-- several foes and no attacker (every team game): shared evenly between the foes' teams like the totals below, so a side's
	-- sum is right and one team's share is not known (until 2026-12-26 it was left out: no 4v4 had any damage by unit kind)
	local kd = attackerDefID or (weaponDefID and weaponOwner[weaponDefID])
	if kd and UnitDefs[kd] then lastHit[unitID] = { attackerID, attackerTeam, UnitDefs[kd].name, Spring.GetGameFrame(), hp <= 0 } end
	local by = attackerTeam and { attackerTeam } or foes
	for _, at in ipairs(by) do
		if at ~= gaia and not Spring.AreTeamsAllied(at, unitTeam) then
			local bt = dmgBy[at] or {}
			dmgBy[at] = bt
			local v = bt[kd or "-"] or { 0, 0 }
			bt[kd or "-"] = v
			v[1], v[2] = v[1] + took / #by, v[2] + m / #by
		end
	end
	dmgInM[unitTeam] = (dmgInM[unitTeam] or 0) + m
	addTaken(unitTeam, unitDefID, m)
	for _, t in ipairs(foes) do dmgOutM[t] = (dmgOutM[t] or 0) + m / #foes end
	if weaponDefID and isNuke[weaponDefID] then
		nukeInM[unitTeam] = (nukeInM[unitTeam] or 0) + m
		for _, t in ipairs(foes) do nukeOutM[t] = (nukeOutM[t] or 0) + m / #foes end
	end
	local kind = weaponDefID and kindOf[weaponDefID] or "other"
	for _, t in ipairs(foes) do
		local dk = dmgKind[t] or {}
		dmgKind[t] = dk
		dk[kind] = (dk[kind] or 0) + m / #foes
	end
end

-- The live page's further stats (owner, 2026-12-08: "add more stats, converted energy, build power, used build power,
-- energy:metal ratio, total walked, reclaimed (both energy and metal), revived, etc"), each team's, read once a game
-- second by `sampleSecond` and written at the end of every team line (tools/live.py reads them; a value the game does not
-- publish is written `-`, never 0):
--   bp / bp_used     build power of the finished builders and labs (their def's buildSpeed) and the part in use now
--                    (buildSpeed x Spring.GetUnitCurrentBuildPower, as BAR's own team stats count it)
--   bp_s / bp_used_s the same summed over the game's seconds, so the page shows the average use between two lines
--   conv_cap / conv_use  the energy converter gadget's capacity and the energy it converts now, per second (mmCapacity,
--                    mmUse); conv_e / conv_m the energy converted so far and the metal it made (mmUse x mmAvgEffi)
--   rec_m / rec_e    metal and energy reclaimed so far (BAR's team stats gadget: teamStatsReclaimedMetal/Energy)
--   rev / rev_m      units revived (resurrected) and their metal; walk: the distance the team's ground units moved
--   m_prod m_used m_excess e_prod e_used e_excess  the engine's team statistics (its last 16 s entry): made, spent, wasted
--   juno_n           radars and jammers the team's Junos destroyed; nuke_out / nuke_in  nuke damage dealt and taken
--                    in metal (UnitDestroyed and UnitDamaged above)
--   rep_hp / rep_m   health given back to finished units by the team's builders so far (owner, 2026-12-08: "add a
--                    repair chart"), and its worth in metal (hp / max hp x the unit's metal cost): a builder whose build
--                    target (Spring.GetUnitIsBuilding) is a finished unit repairs it; the target's health rise over the
--                    second is counted once, however many builders work on it
-- Every table here is keyed by team, or by a unit alive (lastPos, cleared on its death): nothing grows with the game.
lastPos = {}
local walked, convE, convM, bpSec, bpUsedSec, bpNow, bpUsedNow, revived, revivedM = {}, {}, {}, {}, {}, {}, {}, {}, {}
local repHp, repM, repLast = {}, {}, {}  -- repLast: each unit under repair -> its health at the last second (only those)
local spGetUnitCurrentBuildPower = Spring.GetUnitCurrentBuildPower
local function teamParam(teamID, name)
	local v = Spring.GetTeamRulesParam(teamID, name)
	return tonumber(v)
end
-- The energy stall, for the stop gate (tools/stop_gates.py `stall`): what a team was paid short of what it pulled, its
-- store not covering the pull over the 15 frames of a team update. Read where the engine moves those figures (the frame
-- after each 15th) and written when it begins and ends. The AI reads the world on events only (owner, 2026-12-12), so a
-- stall between two events is seen by this watch, not by it. stalled: team -> the frame it began.
local stalled = {}
local function watchStall(n)
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= gaia then
			local cur, stor, pull, inc, paid = Spring.GetTeamResources(t, "energy")
			if cur and pull and paid then
				local short = paid + 0.0004 * math.max(pull, 1) < pull and cur < pull * 15 / 30
				if short and not stalled[t] then
					stalled[t] = n
					Spring.Echo(string.format("[HARNESS] stall f=%d team=%d begins e=%.0f/%.0f inc=%.1f pull=%.1f paid=%.1f", n, t, cur, stor or 0, inc or 0, pull, paid))
				elseif stalled[t] and not short then
					Spring.Echo(string.format("[HARNESS] stall f=%d team=%d ends secs=%.1f", n, t, (n - stalled[t]) / 30))
					stalled[t] = nil
				end
			end
		end
	end
end
-- Idleness, for the stop gate (tools/stop_gates.py `idle`; owner, 2026-12-13: "ADD A HARD INACTIVITY GATE THAT STOPS THE
-- GAME WHEN ANYTHING IS IDLE"): a finished unit that builds (owner, 2026-12-20: "the no-idle rule was meant for builders
-- not the army"), not stunned, with no order in its queue (a
-- lab: nothing queued or in the making) for IDLE_FRAMES, two of the AI's army rounds. Looked at once a second and written
-- once a spell; an order between two looks (UnitCommand) starts the count again. The sim asks the same (`Play::idle`).
-- A lab a builder of its team is reclaiming at this moment is not idle (owner, 2026-12-13: "dont count lab as idle").
-- idleSince: unit -> the frame it was first seen so; idleSaid: unit -> its spell is written
local IDLE_FRAMES = 72 -- 2 s, 20% looser (the owner, 2026-12-14)
local idleSince, idleSaid = {}, {}
function widget:UnitCommand(unitID)
	idleSince[unitID], idleSaid[unitID] = nil, nil
end
local function beingReclaimed(lab, units)
	for _, b in ipairs(units) do
		local task, target = Spring.GetUnitWorkerTask(b)
		if task == CMD.RECLAIM and target == lab then return true end
	end
	return false
end
local function watchIdle(n)
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= gaia then
			local units = Spring.GetTeamUnits(t) or {}
			for _, u in ipairs(units) do
				local ud = UnitDefs[Spring.GetUnitDefID(u) or -1]
				local idle = false
				if ud and (ud.buildSpeed or 0) > 0 then
					local _, _, _, _, progress = Spring.GetUnitHealth(u)
					if (progress or 1) >= 1 and not Spring.GetUnitIsStunned(u) and not Spring.GetUnitIsBuilding(u) then
						idle = (ud.isFactory and Spring.GetFactoryCommands(u, 0) or Spring.GetUnitCommands(u, 0) or 0) == 0
						if idle and ud.isFactory and beingReclaimed(u, units) then idle = false end
					end
				end
				if not idle then
					idleSince[u], idleSaid[u] = nil, nil
				elseif not idleSince[u] then
					idleSince[u] = n
				elseif n - idleSince[u] >= IDLE_FRAMES and not idleSaid[u] then
					idleSaid[u] = true
					local x, _, z = Spring.GetUnitPosition(u)
					Spring.Echo(string.format("[HARNESS] idle f=%d team=%d u=%d %s@%.0f,%.0f since=%d", n, t, u, ud.name, x or 0, z or 0, idleSince[u]))
				end
			end
		end
	end
end
local function sampleSecond()
	local repNow = {}
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= gaia then
			local bp, used, w = 0, 0, walked[t] or 0
			local units = Spring.GetTeamUnits(t) or {}
			for i = 1, #units do
				local u = units[i]
				local ud = UnitDefs[Spring.GetUnitDefID(u) or -1]
				if ud then
					if (ud.buildSpeed or 0) > 0 and (ud.isBuilder or ud.isFactory) then
						local _, _, _, _, progress = Spring.GetUnitHealth(u)
						if (progress or 1) >= 1 then
							bp = bp + ud.buildSpeed
							if spGetUnitCurrentBuildPower then used = used + ud.buildSpeed * (spGetUnitCurrentBuildPower(u) or 0) end
							local tg = Spring.GetUnitIsBuilding(u)
							if tg and not repNow[tg] then
								local hp, mhp, _, _, tp = Spring.GetUnitHealth(tg)
								if hp and (tp or 0) >= 1 then
									repNow[tg] = hp
									local was = repLast[tg]
									if was and hp > was then
										local td = UnitDefs[Spring.GetUnitDefID(tg) or -1]
										repHp[t] = (repHp[t] or 0) + (hp - was)
										repM[t] = (repM[t] or 0) + (hp - was) / math.max(1, mhp or 1) * (td and td.metalCost or 0)
									end
								end
							end
						end
					end
					if ud.canMove and not ud.canFly then
						local x, _, z = Spring.GetUnitPosition(u)
						if x then
							local p = lastPos[u]
							if p then
								local dx, dz = x - p[1], z - p[2]
								w = w + math.sqrt(dx * dx + dz * dz)
								p[1], p[2] = x, z
							else
								lastPos[u] = {x, z}
							end
						end
					end
				end
			end
			walked[t], bpNow[t], bpUsedNow[t] = w, bp, spGetUnitCurrentBuildPower and used or nil
			bpSec[t] = (bpSec[t] or 0) + bp
			if spGetUnitCurrentBuildPower then bpUsedSec[t] = (bpUsedSec[t] or 0) + used end
			local use = teamParam(t, "mmUse")
			if use then
				convE[t] = (convE[t] or 0) + use
				convM[t] = (convM[t] or 0) + use * (teamParam(t, "mmAvgEffi") or 0)
			end
		end
	end
	repLast = repNow
end
-- a revived unit: created by a builder whose task is a resurrection (the engine's worker task, or the "resurrected" mark
-- BAR's resurrection gadget sets in its own UnitCreated, which runs before the widgets hear of the unit)
function widget:UnitCreated(unitID, unitDefID, unitTeam, builderID)
	if not builderID or decided then return end
	local task = Spring.GetUnitWorkerTask and Spring.GetUnitWorkerTask(builderID)
	if task == CMD.RESURRECT or Spring.GetUnitRulesParam(unitID, "resurrected") then
		local ud = UnitDefs[unitDefID]
		came("R", unitID, unitDefID, unitTeam)
		revived[unitTeam] = (revived[unitTeam] or 0) + 1
		revivedM[unitTeam] = (revivedM[unitTeam] or 0) + (ud and ud.metalCost or 0)
	end
end
-- BAR's team stats gadget sets a team's reclaim totals at its first reclaim: in a game that has the gadget a team with none
-- yet reclaimed 0; in a game without it the total is unknown (`-`)
local hasReclaimStats = VFS.FileExists("luarules/gadgets/api_teamstats.lua")
local function reclaimedOf(teamID, name)
	return teamParam(teamID, name) or (hasReclaimStats and 0 or nil)
end
local function num(v, f)
	if v == nil then return "-" end
	return string.format(f or "%d", v)
end
local function kindLine(teamID)
	local dk, out = dmgKind[teamID] or {}, {}
	for _, k in ipairs(DMG_KINDS) do out[#out + 1] = string.format(" dd_%s=%.0f", k, dk[k] or 0) end
	local dt = dmgTaken[teamID] or {}
	for _, k in ipairs(TAKEN) do out[#out + 1] = string.format(" dt_%s=%.0f", k, dt[k] or 0) end
	return table.concat(out)
end
local function moreLine(teamID, last)
	return string.format(" bp=%s bp_used=%s bp_s=%s bp_used_s=%s conv_cap=%s conv_use=%s conv_e=%s conv_m=%s rec_m=%s rec_e=%s rev=%d rev_m=%d walk=%d m_prod=%s m_used=%s m_excess=%s e_prod=%s e_used=%s e_excess=%s killed_n=%d lost_n=%d rep_hp=%d rep_m=%d juno_n=%d nuke_out=%.0f nuke_in=%.0f",
		num(bpNow[teamID], "%.0f"), num(bpUsedNow[teamID], "%.1f"), num(bpSec[teamID]), num(bpUsedSec[teamID]),
		num(teamParam(teamID, "mmCapacity"), "%.0f"), num(teamParam(teamID, "mmUse"), "%.1f"), num(convE[teamID]), num(convM[teamID]),
		num(reclaimedOf(teamID, "teamStatsReclaimedMetal")), num(reclaimedOf(teamID, "teamStatsReclaimedEnergy")),
		revived[teamID] or 0, revivedM[teamID] or 0, walked[teamID] or 0,
		num(last.metalProduced), num(last.metalUsed), num(last.metalExcess), num(last.energyProduced), num(last.energyUsed), num(last.energyExcess),
		killedN[teamID] or 0, lostN[teamID] or 0, repHp[teamID] or 0, repM[teamID] or 0,
		junoN[teamID] or 0, nukeOutM[teamID] or 0, nukeInM[teamID] or 0) .. kindLine(teamID)
end

local function teamLine(teamID)
	local mCur, mStor, _, mInc = Spring.GetTeamResources(teamID, "metal")
	local eCur, eStor, _, eInc = Spring.GetTeamResources(teamID, "energy")
	local units = Spring.GetTeamUnits(teamID) or {}
	local army, eco, build = 0, 0, 0
	for i = 1, #units do
		local ud = UnitDefs[Spring.GetUnitDefID(units[i])]
		if ud then
			if ud.canMove and #ud.weapons > 0 and not ud.isBuilder then
				-- finished units only: a unit still in its lab can't fight, and BARb's frames in production read as army
				-- (swe309: army 186 vs 266 at the stop, armed and finished 155 vs 146)
				local _, _, _, _, progress = Spring.GetUnitHealth(units[i])
				if (progress or 1) >= 1 then army = army + ud.metalCost end
			elseif not ud.canMove then
				eco = eco + ud.metalCost
			elseif ud.isBuilder and not (ud.customParams and ud.customParams.iscommander) then
				-- mobile builders (not the commanders, one each): counted nowhere, a constructor read as metal lost
				build = build + ud.metalCost
			end
		end
	end
	-- the last entry only: the whole history (one table per 16 s of game) was fetched on every line (rs266, see foesOf)
	local n = Spring.GetTeamStatsHistory(teamID) or 0
	local hist = n > 0 and Spring.GetTeamStatsHistory(teamID, math.max(0, n - 1), n) or nil
	local last = hist and hist[#hist] or {}
	return string.format("team=%d units=%d army_m=%d static_m=%d m_inc=%.1f e_inc=%.0f m=%d/%d e=%d/%d killed_m=%d lost_m=%d dmg_out=%d dmg_in=%d build_m=%d dmgm_out=%d dmgm_in=%d",
		teamID, #units, army, eco, mInc or 0, eInc or 0, mCur or 0, mStor or 0, eCur or 0, eStor or 0,
		killedM[teamID] or 0, lostM[teamID] or 0, last.damageDealt or 0, last.damageReceived or 0, build, dmgOutM[teamID] or 0, dmgInM[teamID] or 0)
		.. moreLine(teamID, last)
end

-- What each team has built, by kind and tech level (diagnostic: when do the bots tech, convert, expand?)
local function techLine(teamID)
	local c = {lab1 = 0, lab2 = 0, lab3 = 0, mex1 = 0, mex2 = 0, conv1 = 0, conv2 = 0, fus = 0, nano = 0, con = 0,
		arm1 = 0, arm2 = 0, arm3 = 0, def = 0}
	local units = Spring.GetTeamUnits(teamID) or {}
	for i = 1, #units do
		local _, _, _, _, bp = Spring.GetUnitHealth(units[i])
		local ud = UnitDefs[Spring.GetUnitDefID(units[i])]
		if ud and (bp or 1) >= 1 then
			local cp = ud.customParams or {}
			-- a level outside 1-3 (0 or a fraction on some units) indexed a missing key and killed the widget: every
			-- Comet Catcher game read "incomplete at minute 1" (2026-11-25)
			local tl = math.max(1, math.min(3, math.floor(tonumber(cp.techlevel) or 1)))
			if ud.isFactory then
				c["lab" .. math.min(tl, 3)] = c["lab" .. math.min(tl, 3)] + 1
			elseif (ud.extractsMetal or 0) > 0 then
				if tl >= 2 then c.mex2 = c.mex2 + 1 else c.mex1 = c.mex1 + 1 end
			elseif cp.energyconv_capacity then
				if tl >= 2 then c.conv2 = c.conv2 + 1 else c.conv1 = c.conv1 + 1 end
			elseif (ud.energyMake or 0) >= 500 then
				c.fus = c.fus + 1
			elseif ud.isBuilder and not ud.canMove then
				c.nano = c.nano + 1
			elseif ud.isBuilder and ud.canMove then
				c.con = c.con + 1
			elseif ud.canMove and #ud.weapons > 0 then
				local k = "arm" .. math.min(tl, 3)
				c[k] = c[k] + ud.metalCost
			elseif #ud.weapons > 0 then
				c.def = c.def + ud.metalCost
			end
		end
	end
	return string.format("team=%d lab=%d/%d/%d mex=%d/%d conv=%d/%d fus=%d nano=%d con=%d armyM=%d/%d/%d defM=%d",
		teamID, c.lab1, c.lab2, c.lab3, c.mex1, c.mex2, c.conv1, c.conv2, c.fus, c.nano, c.con, c.arm1, c.arm2, c.arm3, c.def)
end

-- What lies on the field a minute (owner, 2026-12-31: "when youre moving the frontline forward and winning, all the metal can be
-- safely reclaimed using rezbots"): the wrecks and heaps, their metal left, and where the most of it lies. The map's own rocks, there
-- at the start, apart. Until v1a261 only what fell and what was reclaimed was told, never what was left lying
local natural = {}
local function logLying(n)
	local count, metal, rock, cells = 0, 0, 0, {}
	for _, fid in ipairs(Spring.GetAllFeatures()) do
		local m = Spring.GetFeatureResources(fid) or 0
		if n <= 5 then
			natural[fid] = true
		elseif m > 0 and natural[fid] then
			rock = rock + m
		elseif m > 0 then
			count, metal = count + 1, metal + m
			local x, _, z = Spring.GetFeaturePosition(fid)
			local key = math.floor(x / 1024) * 1024 + 512 .. "," .. math.floor(z / 1024) * 1024 + 512
			cells[key] = (cells[key] or 0) + m
		end
	end
	if n <= 5 then return end
	local most = {}
	for key, m in pairs(cells) do most[#most + 1] = { key, m } end
	table.sort(most, function(a, b) return a[2] > b[2] end)
	for i = 1, #most do most[i] = i <= 8 and string.format("%s:%d", most[i][1], most[i][2]) or nil end
	Spring.Echo(string.format("[HARNESS] lying f=%d wrecks=%d metal=%d rocks=%d at=%s", n, count, metal, rock, table.concat(most, " ")))
end

function logAll(tag)
	local teams = Spring.GetTeamList()
	for i = 1, #teams do
		local t = teams[i]
		local _, _, isDead, isAI = Spring.GetTeamInfo(t, false)
		if t ~= Spring.GetGaiaTeamID() then
			Spring.Echo(string.format("[HARNESS] %s f=%d dead=%s %s", tag, Spring.GetGameFrame(), tostring(isDead), teamLine(t)))
				Spring.Echo(string.format("[HARNESS] tech f=%d %s", Spring.GetGameFrame(), techLine(t)))
		end
	end
end

-- the live page (tools/live.py, owner 2026-11-30: "add some charts make it nice ... including the game (map and units
-- etc)"): the ground once, and every 5 game seconds every unit where it stands and each team's economy. Files beside the
-- game's record under LuaUI/Config, the one place a user widget may write; the demo and the infolog are untouched.
local function liveMap()
	local f = io and io.open("LuaUI/Config/live_map.txt", "w")
	if not f then return end
	local step = 64  -- 8 heightmap squares a cell: the map's shape without its detail
	local nx, nz = math.floor(Game.mapSizeX / step), math.floor(Game.mapSizeZ / step)
	f:write(string.format("%d %d %d %s\n", Game.mapSizeX, Game.mapSizeZ, step, Game.mapName or "?"))
	for j = 0, nz - 1 do
		local row = {}
		for i = 0, nx - 1 do
			row[#row + 1] = string.format("%d", Spring.GetGroundHeight(i * step + step / 2, j * step + step / 2))
		end
		f:write(table.concat(row, " "), "\n")
	end
	f:close()
	-- every unit's in-game name, so the page says Pawn and Tick rather than armpw and corak
	local nm = io.open("LuaUI/Config/live_names.txt", "w")
	if not nm then return end
	for _, ud in pairs(UnitDefs) do
		-- and the reach of everything it covers (elmos), for the page's area covered (owner, 2026-12-08: "add Area covered:
		-- Radars/Sonars" / "add jammer coverage too ... plasma shield coverage, antinuke coverage and any other"), columns
		-- 3-12: radar sonar jammer sonar-jammer seismic sight air-sight shield anti-nuke anti-air. Each field under both
		-- the names engines have given it (Recoil lists radarRadius/jammerRadius..., older ones radarDistance...); a reader
		-- of the first two columns is unchanged
		local shield, antinuke, aa = 0, 0, 0
		for _, w in ipairs(ud.weapons or {}) do
			local wd = WeaponDefs[w.weaponDef]
			if wd then
				shield = math.max(shield, wd.shieldRadius or (wd.shield and wd.shield.radius) or 0)
				if (wd.interceptor or 0) > 0 then antinuke = math.max(antinuke, wd.coverageRange or 0) end
				-- a weapon kept to aircraft (BAR's onlytargetcategory VTOL): its reach is the anti-air umbrella
				if w.onlyTargets and w.onlyTargets.vtol then aa = math.max(aa, wd.range or 0) end
			end
		end
		nm:write(ud.name, "\t", ud.translatedHumanName or ud.humanName or ud.name,
			"\t", ud.radarDistance or ud.radarRadius or 0, "\t", ud.sonarDistance or ud.sonarRadius or 0,
			"\t", ud.radarDistanceJam or ud.jammerRadius or 0, "\t", ud.sonarDistanceJam or ud.sonarJamRadius or 0,
			"\t", ud.seismicDistance or ud.seismicRadius or 0, "\t", ud.sightDistance or ud.losRadius or 0,
			"\t", ud.airSightDistance or ud.airLosRadius or 0, "\t", shield, "\t", antinuke, "\t", aa, "\n")
	end
	nm:close()
end

local function liveUnits(n)
	local f = io and io.open("LuaUI/Config/live_units.txt", "w")
	if not f then return end
	-- every snapshot is also kept, for the live page's replay (owner, 2026-12-02: "add a replay option ... to replay all
	-- values in time"): live_units.txt is rewritten, live_units_hist.txt holds them all, each block headed by its frame
	local h = io.open("LuaUI/Config/live_units_hist.txt", n == 150 and "w" or "a")
	local function put(s) f:write(s) if h then h:write(s) end end
	put(n .. "\n")
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= Spring.GetGaiaTeamID() then
			for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
				local x, _, z = Spring.GetUnitPosition(u)
				local ud = UnitDefs[Spring.GetUnitDefID(u) or -1]
				local hp, mhp, _, _, bp = Spring.GetUnitHealth(u)
				if x and ud then
					put(string.format("%d\t%s\t%s\t%d\t%d\t%d\t%d\t%d\n", t, ud.name, ud.translatedHumanName or ud.humanName or ud.name, x, z, math.floor(100 * (hp or 0) / math.max(1, mhp or 1)),
						math.floor(100 * (bp or 1)), (ud.canMove and 1 or 0) + (#ud.weapons > 0 and 2 or 0) + (ud.isFactory and 4 or 0) + (ud.isBuilder and 8 or 0)))
				end
			end
		end
	end
	f:close()
	if h then h:close() end
	if decided then return end  -- the series ends where the game was decided, not in the blast after it
	local d = io.open("LuaUI/Config/live_dmg_hist.txt", n == 150 and "w" or "a")
	if d then
		d:write(n, "\n")
		for t, bt in pairs(dmgBy) do
			for k, v in pairs(bt) do
				local ud = UnitDefs[k]
				d:write(string.format("%d\t%s\t%s\t%.0f\t%.1f\n", t, ud and ud.name or "-", ud and (ud.translatedHumanName or ud.humanName or ud.name) or "-", v[1], v[2]))
			end
		end
		d:close()
	end
	local s = io.open("LuaUI/Config/live_series.txt", n == 150 and "w" or "a")
	if not s then return end
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= Spring.GetGaiaTeamID() then
			s:write(n, " ", teamLine(t), "\n")
		end
	end
	s:close()
end

local function writeTrack(n)
	for _, t in ipairs(Spring.GetTeamList()) do
		if t ~= Spring.GetGaiaTeamID() then
			for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
				local ud = UnitDefs[Spring.GetUnitDefID(u) or -1]
				if ud and ud.canMove and not ud.isFactory then
					local x, _, z = Spring.GetUnitPosition(u)
					local hp, mhp, _, _, built = Spring.GetUnitHealth(u)
					if x and (built or 1) >= 1 then
						local cmd, _, _, a, b, c = Spring.GetUnitCurrentCommand(u)
						local to = "-"
						if a and c then to = string.format("%d,%d", a, c) elseif a and not b then to = string.format("#%d", a) end
						local pc = math.floor(100 * (hp or 0) / math.max(1, mhp or 1))
						local l = trackLast[u]
						if not l or l[3] ~= cmd or l[4] ~= to or l[5] ~= pc or math.abs(l[1] - x) + math.abs(l[2] - z) >= 16 then
							trackLast[u] = { x, z, cmd, to, pc }
							track[#track + 1] = string.format("U\t%d\t%d\t%s\t%d\t%d\t%d\t%d\t%s\n", u, t, ud.name, x, z, pc, cmd or 0, to)
						end
					end
				end
			end
		end
	end
	local f = io and io.open("LuaUI/Config/live_track.txt", n == 60 and "w" or "a")
	if f then
		f:write("F\t", n, "\n", table.concat(track))
		f:close()
	end
	track = {}
end

-- What the engine's thread spent this minute, ms, by the engine's own timers: every AI's part, BARb's too, and the largest
-- others (owner, 2026-12-28: "if we can do it in a leaner way than barb that's the real achievement"). An AI of ours thinks on
-- a thread of its own: here it is the time the game stood for it, its thinking is [ANV-TIME] total=. Timers hold others inside
-- them (Sim holds its parts), so they are no sum
local spent = {}
local function logSpent(n)
	local now = {}
	for _, name in ipairs(Spring.GetProfilerRecordNames() or {}) do
		local total = Spring.GetProfilerTimeRecord(name)
		if total then
			now[#now + 1] = { name, total - (spent[name] or 0) }
			spent[name] = total
		end
	end
	table.sort(now, function(a, b) return a[2] > b[2] end)
	local rest = 0
	for i = 1, #now do
		local name, ms = now[i][1], now[i][2]
		local id = name:match("^AI::{id=(%d+)")  -- the engine writes the team's id under this name
		if id then
			Spring.Echo(string.format("[HARNESS] spent f=%d team=%s ms=%.0f ai=%s", n, id, ms, name:match("name=(.-) version") or "?"))
		elseif rest < 12 and ms > 0 then
			rest = rest + 1
			Spring.Echo(string.format("[HARNESS] spent f=%d ms=%.0f part=%s", n, ms, name))
		end
	end
end

function widget:GameFrame(n)
	-- (the engine keeps its timers only in its debug mode)
	if n == 5 and Spring.GetProfilerRecordNames then Spring.SendCommands("debug") end
	if n % 1800 == 0 and n > 0 and Spring.GetProfilerRecordNames then logSpent(n) end
	if n % 60 == 0 and n > 0 and not decided then writeTrack(n) end
	if n % 30 == 0 and n > 0 and not decided then sampleSecond() end
	if n % 15 == 1 and n > 1 and not decided then watchStall(n) end
	if n % 30 == 0 and n > 0 and not decided then watchIdle(n) end
	if n == 30 then liveMap() end
	if n % 150 == 0 and n > 0 then liveUnits(n) end
	if n == 5 or n % 300 == 0 then
		Spring.SendCommands("setmaxspeed " .. SPEED, "setminspeed " .. SPEED)
	end
	if n == 5 then logLying(n) end
	if n % 1800 == 0 then
		logAll("stats")
		if n > 0 then logLying(n) end
		-- LuaUI's memory each minute (KB): rs278 died of it at 15:17 (OOM, 1.5 GB) with nothing in the log before BAR's own
		-- warnings at 60%; run_match.py now turns off every other widget, and this line shows whether that held
		if collectgarbage then Spring.Echo(string.format("[HARNESS] lua f=%d kb=%d", n, collectgarbage("count"))) end
	end
	if n == 5 then  -- where each team actually started (its first unit: the commander), for the per-game yardstick
		for _, t in ipairs(Spring.GetTeamList()) do
			local us = Spring.GetTeamUnits(t)
			if us and #us > 0 then
				local x, _, z = Spring.GetUnitPosition(us[1])
				local ud = UnitDefs[Spring.GetUnitDefID(us[1])]
				Spring.Echo(string.format("[HARNESS] start team=%d x=%d z=%d com=%s", t, x, z, ud and ud.name or "?"))
			end
		end
	end
	-- tools/swing.py asks for a stop by writing LuaUI/STOP into the game's write dir: quit here so the engine closes the
	-- demo (a taskkill left 0-byte demos, so no game stopped at the swing could be captured: smk368/369, swe432/435). It
	-- lies under LuaUI/ because BAR lets user widgets read nothing else (smk370: a STOP at the root was never seen)
	if n % 30 == 0 and VFS.FileExists("LuaUI/STOP", VFS.RAW) then
		logAll("final")
		Spring.Echo("[HARNESS] RESULT stopped")
		Spring.SendCommands("quitforce")
	end
	-- ours fell in an FFA that the others would play on: the result is told here, `winners` being those still standing
	if outWith and n % 30 == 0 then
		logAll("final")
		if #track > 0 then writeTrack(n) end
		Spring.Echo(string.format("[HARNESS] place %d of %d", outPlace, #Spring.GetAllyTeamList() - 1))
		Spring.Echo("[HARNESS] RESULT winners=" .. table.concat(outWith, ","))
		Spring.SendCommands("quitforce")
	end
	-- 0: no cap, the game ends when a side is dead (owner, 2026-12-01: "full length from now on")
	if MAX_FRAMES > 0 and n >= MAX_FRAMES then
		logAll("timeout")
		Spring.Echo("[HARNESS] RESULT timeout")
		Spring.SendCommands("quitforce")
	end
end

function widget:GameOver(winners)
	logAll("final")
	if #track > 0 then writeTrack(Spring.GetGameFrame()) end  -- the last seconds: v1a163's last Commander's death was missing
	Spring.Echo("[HARNESS] RESULT winners=" .. table.concat(winners or {}, ","))
	Spring.SendCommands("quitforce")
end
