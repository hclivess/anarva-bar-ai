-- Firing range: how every weapon really lands. Only copied into a range game's write dir by tools/firing_range.py.
-- One attacker (team 0) and one target (team 1, holding fire, health raised so it never dies) per arena; arenas lie
-- further apart than any tested weapon reaches, so a hit on a target is its arena's attacker's. Each bout: the attacker
-- holds position at a share of its range and is ordered to attack; the target stands still or runs across the line of
-- fire at its own speed. Logged per weapon: shots fired (the reload timer jumping), damage landed, the def's damage for
-- the target's armour, the measured distance and target speed:
--   [RANGE] att=armpw tgt=corak frac=0.50 move=1 dist=90 tspd=62 w=armpw_emg shots=50 landed=410 def=450 share=0.91
function widget:GetInfo()
	return { name = "Firing Range", desc = "Measures landed damage per weapon", layer = 0, enabled = true }
end

local SECS = tonumber(Spring.GetConfigString("RangeSecs", "")) or 12
local TECH = tonumber(Spring.GetConfigString("RangeTech", "")) or 1
local SETTLE = 60 -- frames from spawn to orders: the unit finishes its spawn and the orders land
local FRACS = { 0.5, 0.9 }
local HP = 1e7

local function tech(ud)
	return tonumber(ud.customParams and ud.customParams.techlevel) or 1
end
local function faction(ud)
	return ud.name:sub(1, 3)
end
local function ground(ud)
	return not ud.canFly and not (ud.minWaterDepth and ud.minWaterDepth > 0)
end
-- the weapons a player fires by itself at a ground unit: no manual (D-gun), no shield, damaging
local weaponCache = {}
local function autoWeapons(ud)
	if weaponCache[ud.id] then return weaponCache[ud.id] end
	local out = {}
	for i, w in ipairs(ud.weapons or {}) do
		local wd = WeaponDefs[w.weaponDef]
		if wd and not wd.manualFire and not wd.isShield and wd.damages and (wd.damages[0] or 0) > 0
			and not wd.paralyzer and (w.onlyTargets == nil or w.onlyTargets.surface ~= false) then
			out[#out + 1] = { idx = i, wd = wd }
		end
	end
	weaponCache[ud.id] = out
	return out
end

-- the units a player can have: what some builder or lab of either faction can make, and the two starting commanders
local buildable = {}
for _, ud in pairs(UnitDefs) do
	for _, b in ipairs(ud.buildOptions or {}) do buildable[b] = true end
end
for _, n in ipairs({ "armcom", "corcom" }) do
	if UnitDefNames[n] then buildable[UnitDefNames[n].id] = true end
end
local attackers, targets = {}, {}
for id, ud in pairs(UnitDefs) do
	local f = faction(ud)
	if buildable[id] and (f == "arm" or f == "cor") and ground(ud) and (tech(ud) <= TECH or ud.customParams.iscommander) then
		if #autoWeapons(ud) > 0 and not ud.isFactory then
			attackers[#attackers + 1] = id
		end
		if ud.canMove and not ud.isFactory then
			targets[#targets + 1] = id
		end
	end
end
table.sort(attackers, function(a, b) return UnitDefs[a].name < UnitDefs[b].name end)
table.sort(targets, function(a, b) return UnitDefs[a].name < UnitDefs[b].name end)

-- every attacker against every mobile target of the other faction, at each range share, still and moving
-- (`RangeAtt`, `RangeTgt`: only these kinds, of whatever faction; the chat command "remove" took nobody off: the map filled to
-- 2,000 units and 6,331 bouts failed, runs/range_t2)
local function only(key)
	local s, set = Spring.GetConfigString(key, ""), {}
	for n in s:gmatch("[%w_]+") do set[n] = true end
	return next(set) and set
end
local onlyAtt, onlyTgt = only("RangeAtt"), only("RangeTgt")
local jobs = {}
local maxRange = 0
for _, a in ipairs(attackers) do
	local ua = UnitDefs[a]
	if not onlyAtt or onlyAtt[ua.name] then
	for _, w in ipairs(autoWeapons(ua)) do maxRange = math.max(maxRange, w.wd.range) end
	for _, t in ipairs(targets) do
		if (onlyTgt and onlyTgt[UnitDefs[t].name]) or (not onlyTgt and faction(UnitDefs[t]) ~= faction(ua)) then
			for _, fr in ipairs(FRACS) do
				jobs[#jobs + 1] = { a = a, t = t, frac = fr, move = 0 }
				if UnitDefs[t].speed > 0 then jobs[#jobs + 1] = { a = a, t = t, frac = fr, move = 1 } end
			end
		end
	end
	end
end

local arenas = {}
local rangeCache = {}
local function rangeOf(defID)
	if rangeCache[defID] then return rangeCache[defID] end
	local r = 0
	for _, w in ipairs(autoWeapons(UnitDefs[defID])) do r = math.max(r, w.wd.range) end
	rangeCache[defID] = r
	return r
end
-- short reach first: a wave's arenas are spaced by its longest reach, so Pawns share a wave with Pawns
table.sort(jobs, function(x, y)
	local rx, ry = rangeOf(x.a), rangeOf(y.a)
	if rx ~= ry then return rx < ry end
	return x.a < y.a
end)
local function cells(cell)
	return math.floor(Game.mapSizeX / cell) * math.floor(Game.mapSizeZ / cell)
end
-- the arenas for the wave starting at job i: as many as fit when spaced by twice the reach of the wave's last job (a cell
-- holds the attacker, the target up to its reach and the run across, and keeps out the next arena's weapons)
local function makeArenas(i)
	local k = 1
	while jobs[i + k] and k + 1 <= cells(2 * rangeOf(jobs[i + k].a) + 200) do k = k + 1 end
	local cell = 2 * rangeOf(jobs[i + k - 1].a) + 200
	arenas = {}
	for x = cell / 2, Game.mapSizeX - cell / 2, cell do
		for z = cell / 2, Game.mapSizeZ - cell / 2, cell do
			if #arenas < k then arenas[#arenas + 1] = { x = x - cell / 4, z = z } end
		end
	end
end

-- every rule a hit depends on, once per weapon and per target, for the offline model check (core-rs example range_check)
local WFIELDS = { "range", "reload", "salvoSize", "salvoDelay", "projectiles", "projectilespeed", "damageAreaOfEffect",
	"edgeEffectiveness", "accuracy", "sprayAngle", "movingAccuracy", "targetMoveError", "beamtime", "beamTTL", "beamburst",
	"dynDamageExp", "dynDamageMin", "dynDamageRange", "dynDamageInverted", "wobble", "dance", "trajectoryHeight",
	"leadLimit", "leadBonus", "predictBoost", "turnRate", "flightTime", "size", "collisionSize", "duration", "myGravity",
	"tracks", "cylinderTargeting", "heightMod", "impactOnly", "noExplode", "burnblow", "largeBeamLaser", "minIntensity",
	"laserHardStop" }
local UFIELDS = { "radius", "height", "speed", "turnRate", "maxAcc", "maxDec", "xsize", "zsize", "armorType",
	"flankingBonusMode", "flankingBonusMax", "flankingBonusMin", "flankingBonusMobilityAdd" }
-- the engine's flanking state of a unit: everything Spring.GetUnitFlanking returns
local function flank(u)
	local r = { Spring.GetUnitFlanking(u) }
	for i = 1, #r do r[i] = type(r[i]) == "number" and string.format("%.3g", r[i]) or tostring(r[i]) end
	return table.concat(r, ",")
end
local function field(d, k)
	local ok, v = pcall(function() return d[k] end)
	if not ok or v == nil then return "-" end
	if type(v) == "number" then return string.format("%.6g", v) end
	return tostring(v)
end
local function dumpDefs()
	local seen = {}
	for _, id in ipairs(attackers) do
		for _, w in ipairs(autoWeapons(UnitDefs[id])) do
			if not seen[w.wd.id] then
				seen[w.wd.id] = true
				local out = { "[RANGE-WDEF] w=" .. w.wd.name, "type=" .. w.wd.type }
				for _, k in ipairs(WFIELDS) do out[#out + 1] = k .. "=" .. field(w.wd, k) end
				local dm = {}
				for a = 0, #(w.wd.damages or {}) do dm[#dm + 1] = string.format("%.6g", w.wd.damages[a] or 0) end
				out[#out + 1] = "damages=" .. table.concat(dm, ",")
				Spring.Echo(table.concat(out, " "))
			end
		end
	end
	for _, id in ipairs(targets) do
		local ud = UnitDefs[id]
		local out = { "[RANGE-UDEF] u=" .. ud.name }
		for _, k in ipairs(UFIELDS) do out[#out + 1] = k .. "=" .. field(ud, k) end
		Spring.Echo(table.concat(out, " "))
	end
end

local DEV = "$dev$:"
local next_job, active, byTarget, pending = 1, {}, {}, {}
local phase, phaseFrame = "init", 0
local done = 0

local function give(name, team, x, z)
	Spring.SendCommands(string.format("give 1 %s %d @%d,%d,%d", name, team, x, Spring.GetGroundHeight(x, z), z))
end

local function startWave(n)
	active, byTarget, pending = {}, {}, {}
	makeArenas(next_job)
	for i = 1, #arenas do
		local j = jobs[next_job]
		if not j then break end
		next_job = next_job + 1
		local ar = arenas[i]
		local ua, ut = UnitDefs[j.a], UnitDefs[j.t]
		local r = 0
		for _, w in ipairs(autoWeapons(ua)) do r = math.max(r, w.wd.range) end
		j.range = r
		j.ax, j.az = ar.x, ar.z
		j.tx, j.tz = ar.x + r * j.frac, ar.z
		j.arena = i
		active[#active + 1] = j
		give(ua.name, 0, j.ax, j.az)
		give(ut.name, 1, j.tx, j.tz)
	end
	phase, phaseFrame = "spawn", n
end

-- spawned units are matched to their arena by position
function widget:UnitCreated(u, defID, team)
	local x, _, z = Spring.GetUnitPosition(u)
	for _, j in ipairs(active) do
		if team == 0 and defID == j.a and not j.au and math.abs(x - j.ax) < 64 and math.abs(z - j.az) < 64 then
			j.au = u
			Spring.GiveOrderToUnit(u, CMD.FIRE_STATE, { 0 }, 0)
			Spring.GiveOrderToUnit(u, CMD.MOVE_STATE, { 0 }, 0)
			return
		elseif team == 1 and defID == j.t and not j.tu and math.abs(x - j.tx) < 64 and math.abs(z - j.tz) < 64 then
			j.tu = u
			byTarget[u] = j
			Spring.GiveOrderToUnit(u, CMD.FIRE_STATE, { 0 }, 0)
			Spring.GiveOrderToUnit(u, CMD.MOVE_STATE, { 0 }, 0)
			Spring.SendLuaRulesMsg(DEV .. "maxhealth " .. u .. ":" .. HP)
			return
		end
	end
	pending[#pending + 1] = u -- not a bout's (a wreck's revival, a spawned drone): removed with the wave
end

function widget:UnitDamaged(u, defID, team, damage, paralyzer, weaponDefID)
	local j = byTarget[u]
	if not j or not j.measuring or paralyzer or damage <= 0 then return end
	local k = weaponDefID or -1
	j.landed[k] = (j.landed[k] or 0) + damage
	j.hits[k] = (j.hits[k] or 0) + 1
end

local function orders(j)
	if not (j.au and j.tu) then return end
	-- the states and health again once settled: a gadget resets the states a unit is born with (range0: targets kept
	-- firestate 2 and shot back), and neither side may die mid-bout
	Spring.GiveOrderToUnit(j.tu, CMD.FIRE_STATE, { 0 }, 0)
	Spring.GiveOrderToUnit(j.tu, CMD.MOVE_STATE, { 0 }, 0)
	Spring.SendLuaRulesMsg(DEV .. "maxhealth " .. j.tu .. ":" .. HP)
	Spring.SendLuaRulesMsg(DEV .. "maxhealth " .. j.au .. ":" .. HP)
	Spring.GiveOrderToUnit(j.au, CMD.FIRE_STATE, { 2 }, 0)
	Spring.GiveOrderToUnit(j.au, CMD.ATTACK, { j.tu }, 0)
	if j.move == 1 then
		-- across the line of fire, as far as half the distance each side: the target keeps crossing the attacker's aim
		local half = math.max(j.range * j.frac * 0.5, 64)
		Spring.GiveOrderToUnit(j.tu, CMD.MOVE, { j.tx, 0, j.tz + half }, 0)
		Spring.GiveOrderToUnit(j.tu, CMD.PATROL, { j.tx, 0, j.tz - half }, { "shift" })
	end
end

-- a bout whose message was lost among hundreds sent that frame (range0: some targets kept their own health or fire
-- state) is fixed once a second while it measures
local colvolSeen = {}
local function colvol(j)
	if colvolSeen[j.t] or not Spring.ValidUnitID(j.tu) then return end
	colvolSeen[j.t] = true
	local sx, sy, sz, ox, oy, oz, vtype, ttype, axis = Spring.GetUnitCollisionVolumeData(j.tu)
	Spring.Echo(string.format("[RANGE-COLVOL] u=%s scale=%.1f,%.1f,%.1f offset=%.1f,%.1f,%.1f vtype=%s test=%s axis=%s",
		UnitDefs[j.t].name, sx or 0, sy or 0, sz or 0, ox or 0, oy or 0, oz or 0, tostring(vtype), tostring(ttype), tostring(axis)))
end

local function keep(j)
	if not (Spring.ValidUnitID(j.au) and Spring.ValidUnitID(j.tu)) then return end
	for _, u in ipairs({ j.au, j.tu }) do
		local _, mhp = Spring.GetUnitHealth(u)
		if mhp and mhp < HP then Spring.SendLuaRulesMsg(DEV .. "maxhealth " .. u .. ":" .. HP) end
	end
	local st = Spring.GetUnitStates(j.tu)
	if st and st.firestate ~= 0 then Spring.GiveOrderToUnit(j.tu, CMD.FIRE_STATE, { 0 }, 0) end
end

local function weaponsOf(j)
	j.ws = autoWeapons(UnitDefs[j.a])
	j.reload, j.shots, j.landed, j.hits = {}, {}, {}, {}
	j.dsum, j.ssum, j.samples = 0, 0, 0
	for _, w in ipairs(j.ws) do
		j.shots[w.idx] = 0
		j.reload[w.idx] = Spring.GetUnitWeaponState(j.au, w.idx, "reloadState") or 0
	end
end

local function sample(j)
	if not (j.au and j.tu) or not Spring.ValidUnitID(j.au) or not Spring.ValidUnitID(j.tu) then return end
	for _, w in ipairs(j.ws) do
		local r = Spring.GetUnitWeaponState(j.au, w.idx, "reloadState") or 0
		if r > j.reload[w.idx] then j.shots[w.idx] = j.shots[w.idx] + 1 end
		j.reload[w.idx] = r
	end
end

local function report(j)
	local ua, ut = UnitDefs[j.a], UnitDefs[j.t]
	if not (j.au and j.tu) then
		Spring.Echo(string.format("[RANGE] att=%s tgt=%s frac=%.2f move=%d spawn=failed", ua.name, ut.name, j.frac, j.move))
		return
	end
	if not Spring.ValidUnitID(j.au) or not Spring.ValidUnitID(j.tu) then
		Spring.Echo(string.format("[RANGE] att=%s tgt=%s frac=%.2f move=%d spawn=died who=%s", ua.name, ut.name, j.frac, j.move,
			Spring.ValidUnitID(j.au) and "target" or "attacker"))
		return
	end
	local dist = j.samples > 0 and j.dsum / j.samples or 0
	local tspd = j.samples > 0 and j.ssum / j.samples or 0
	local secs = SECS
	local tot_l, tot_d = 0, 0
	-- a hit the engine didn't name a weapon for (the commander's laser, range0) is the weapon's that fired, when only one did
	local fired = {}
	for _, w in ipairs(j.ws) do
		if j.shots[w.idx] > 0 then fired[#fired + 1] = w end
	end
	if #fired == 1 and (j.landed[-1] or 0) > 0 then
		local id = fired[1].wd.id
		j.landed[id] = (j.landed[id] or 0) + j.landed[-1]
		j.hits[id] = (j.hits[id] or 0) + j.hits[-1]
		j.landed[-1], j.hits[-1] = 0, 0
	end
	for _, w in ipairs(j.ws) do
		local wd = w.wd
		local hit = (wd.damages[ut.armorType] or wd.damages[0] or 0) * (wd.salvoSize or 1) * (wd.projectiles or 1)
		local shots = j.shots[w.idx]
		local landed = j.landed[wd.id] or 0
		local def = shots * hit
		tot_l, tot_d = tot_l + landed, tot_d + def
		Spring.Echo(string.format(
			"[RANGE] att=%s tgt=%s frac=%.2f move=%d dist=%.0f tspd=%.0f w=%s type=%s range=%.0f vel=%.0f shots=%d hits=%d landed=%.0f def=%.0f share=%s",
			ua.name, ut.name, j.frac, j.move, dist, tspd, wd.name, wd.type, wd.range, wd.projectilespeed * 30,
			shots, j.hits[wd.id] or 0, landed, def, def > 0 and string.format("%.2f", landed / def) or "-"))
	end
	Spring.Echo(string.format("[RANGE-FLANK] att=%s tgt=%s frac=%.2f move=%d start=%s end=%s", ua.name, ut.name, j.frac, j.move,
		j.flank0 or "-", flank(j.tu)))
	local other = j.landed[-1] or 0
	Spring.Echo(string.format("[RANGE-SUM] att=%s tgt=%s frac=%.2f move=%d dist=%.0f tspd=%.0f dps=%.1f defdps=%.1f unattributed=%.0f",
		ua.name, ut.name, j.frac, j.move, dist, tspd, tot_l / secs, tot_d / secs, other))
end

function widget:GameFrame(n)
	if phase == "init" then
		if n == 1 then
			Spring.SendCommands("cheat 1", "globallos", "setmaxspeed 200", "setminspeed 200")
		elseif n == 5 then
			Spring.SendCommands("godmode 3") -- the engine cheat: command every team (1 allies, 2 enemies, 3 all); range0 targets ignored orders
			Spring.SendLuaRulesMsg(DEV .. "godmode 1")
			-- the starting commanders out of the way
			local ids = {}
			for _, t in ipairs({ 0, 1 }) do
				for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do ids[#ids + 1] = u end
			end
			if #ids > 0 then Spring.SendLuaRulesMsg(DEV .. "removeunits " .. table.concat(ids, " ")) end
		elseif n == 15 then
			-- the energy their guns draw, in the far corners: with none no laser ever fired (Sumo, Mammoth: runs/range_six)
			for t = 0, 1 do
				local z = t == 0 and 150 or Game.mapSizeZ - 150
				for _, g in ipairs({ { "armafus", 2, 200 }, { "armestor", 2, Game.mapSizeX - 150 } }) do
					Spring.SendCommands(string.format("give %d %s %d @%d,%d,%d", g[2], g[1], t, g[3], Spring.GetGroundHeight(g[3], z), z))
				end
			end
		elseif n == 30 then
			Spring.Echo(string.format("[RANGE-PLAN] attackers=%d targets=%d jobs=%d maxrange=%.0f secs=%d",
				#attackers, #targets, #jobs, maxRange, SECS))
			dumpDefs()
			startWave(n)
		end
		return
	end
	if phase == "spawn" and n - phaseFrame >= SETTLE then
		for _, j in ipairs(active) do orders(j) end
		phase, phaseFrame = "aim", n
	elseif phase == "aim" and n - phaseFrame >= SETTLE then
		local j = active[1]
		if j and j.au and j.tu and Spring.ValidUnitID(j.tu) then
			local st = Spring.GetUnitStates(j.tu) or {}
			local hp, mhp = Spring.GetUnitHealth(j.tu)
			Spring.Echo(string.format("[RANGE-CHECK] f=%d bouts=%d first: target firestate=%s hp=%s/%s attacker cmds=%d",
				n, #active, tostring(st.firestate), tostring(hp), tostring(mhp), Spring.GetUnitCommandCount(j.au) or -1))
		end
		for _, j in ipairs(active) do
			if j.au and j.tu then weaponsOf(j); j.measuring = true end
		end
		phase, phaseFrame = "measure", n
	elseif phase == "measure" then
		for _, j in ipairs(active) do
			if j.measuring then
				sample(j)
				if n % 15 == 0 and Spring.ValidUnitID(j.au) and Spring.ValidUnitID(j.tu) then
					local ax, _, az = Spring.GetUnitPosition(j.au)
					local tx, _, tz = Spring.GetUnitPosition(j.tu)
					local vx, _, vz = Spring.GetUnitVelocity(j.tu)
					j.dsum = j.dsum + math.sqrt((ax - tx) ^ 2 + (az - tz) ^ 2)
					j.ssum = j.ssum + math.sqrt(vx * vx + vz * vz) * 30
					j.samples = j.samples + 1
				end
			end
		end
		if n - phaseFrame >= SECS * 30 then
			local ids = {}
			for _, j in ipairs(active) do
				j.measuring = false
				report(j)
				done = done + 1
				if j.au then ids[#ids + 1] = j.au end
				if j.tu then ids[#ids + 1] = j.tu end
			end
			for _, u in ipairs(pending) do ids[#ids + 1] = u end
			if #ids > 0 then Spring.SendLuaRulesMsg(DEV .. "removeunits " .. table.concat(ids, " ")) end
			phase, phaseFrame = "clear", n
		end
	elseif phase == "clear" and n - phaseFrame >= 15 then
		if next_job > #jobs then
			Spring.Echo(string.format("[RANGE-DONE] bouts=%d", done))
			Spring.SendCommands("quitforce")
			return
		end
		startWave(n)
	end
	if n % 30 == 0 and VFS.FileExists("LuaUI/STOP", VFS.RAW) then
		Spring.SendCommands("quitforce")
	end
end
