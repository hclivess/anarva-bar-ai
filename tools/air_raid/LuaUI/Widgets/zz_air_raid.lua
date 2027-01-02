-- The air raid scenario (tools/scenarios.py air). Only copied into a game's write dir by tools/run_match.py --air.
-- A seat of its own on their side has no AI: this widget gives it fighters and bombers, evenly from one minute to another as if plants made
-- them, parked at its start, where a scout can see them. From then on all of them fly a run every so many seconds: the bombers at our dearest
-- buildings one after another, the fighters with them. What is lost is not replaced. Logged:
--   [AIR] run=1 f=54000 fighters=250 bombers=60 first=armafus at=1234,5678      a run sets off
--   [AIR] lost f=54321 kind=corhurc by=armmercury run=1                         a plane fell (by=none: no killer told)
--   [AIR] hit f=54321 kind=armfus m=4300 by=corhurc run=1                       one of ours fell to a plane, its metal
--   [AIR] over f=.. fighters=.. bombers=..                                      no bomber is left
-- The nuke scenario (scenarios.py nukes) is the same seat with silos in place of planes: given one by one, filled with all the missiles they
-- hold once the last stands, then all of them fire every so many seconds, each at the place where its blast takes the most metal of ours that
-- the others of the salvo leave:
--   [AIR] salvo=1 f=54090 silos=8 loaded=80 guards=3 stock=12 aims=armafus@1234,5678:61000,...   guards: our anti-nukes, and their missiles
function widget:GetInfo()
	return { name = "Air Raid", desc = "Gives a seat planes and flies them at us", layer = 1, enabled = true }
end

local function cfg(k, d) return tonumber(Spring.GetConfigString(k, "")) or d end
local SEAT, PREY = cfg("AirSeat", 8), cfg("AirPrey", 0) -- the seat that flies, and the ally team it flies at
local FIGHTERS, BOMBERS = cfg("AirFighters", 250), cfg("AirBombers", 60)
local FROM, FULL, EVERY = cfg("AirFrom", 20) * 1800, cfg("AirFull", 30) * 1800, cfg("AirEvery", 120) * 30
local FIGHTER, BOMBER = Spring.GetConfigString("AirFighter", "corvamp"), Spring.GetConfigString("AirBomber", "corhurc")
local SILOS, SILO = cfg("AirSilos", 0), Spring.GetConfigString("AirSilo", "corsilo")
local PREYS = 5 -- the buildings one run is queued at
local given, run, over, home = { f = 0, b = 0, s = 0 }, 0, false, nil

local function say(s) Spring.Echo("[AIR] " .. s) end

local function planes(name)
	local d = UnitDefNames[name]
	return d and Spring.GetTeamUnitsByDefs(SEAT, d.id) or {}
end

local function give(name, n)
	local x, z = home[1], home[2]
	Spring.SendCommands(string.format("give %d %s %d @%d,%d,%d", n, name, SEAT, x, math.max(0, Spring.GetGroundHeight(x, z)), z))
end

-- Our dearest finished buildings, energy at BAR's own converter rate of 70 a metal
local function dearest()
	local all = {}
	for _, t in ipairs(Spring.GetTeamList(PREY)) do
		for _, u in ipairs(Spring.GetTeamUnits(t)) do
			local d = UnitDefs[Spring.GetUnitDefID(u) or 0]
			if d and d.isImmobile and not Spring.GetUnitIsBeingBuilt(u) then
				all[#all + 1] = { u = u, d = d, m = d.metalCost + d.energyCost / 70 }
			end
		end
	end
	table.sort(all, function(a, b) return a.m == b.m and a.u < b.u or a.m > b.m end)
	return all
end

local function fly(f)
	local fs, bs, at = planes(FIGHTER), planes(BOMBER), dearest()
	if #bs == 0 or #at == 0 then
		over = true
		say(string.format("over f=%d fighters=%d bombers=%d", f, #fs, #bs))
		return
	end
	run = run + 1
	for i = 1, math.min(PREYS, #at) do
		local x, y, z = Spring.GetUnitPosition(at[i].u)
		local o = i > 1 and { "shift" } or {}
		Spring.GiveOrderToUnitArray(bs, CMD.ATTACK, { at[i].u }, o)
		if #fs > 0 then Spring.GiveOrderToUnitArray(fs, CMD.FIGHT, { x, y, z }, o) end
		if i == 1 then
			say(string.format("run=%d f=%d fighters=%d bombers=%d first=%s at=%d,%d", run, f, #fs, #bs, at[1].d.name, x, z))
		end
	end
	local back = { home[1], Spring.GetGroundHeight(home[1], home[2]), home[2] }
	Spring.GiveOrderToUnitArray(bs, CMD.MOVE, back, { "shift" })
	if #fs > 0 then Spring.GiveOrderToUnitArray(fs, CMD.MOVE, back, { "shift" }) end
end

-- The missiles in these units, all together
local function stock(us)
	local n = 0
	for _, u in ipairs(us) do n = n + (Spring.GetUnitStockpile(u) or 0) end
	return n
end

-- The blast's radius and the units of ours that stop a nuke
local function blast()
	for _, w in ipairs(UnitDefNames[SILO].weapons) do
		local wd = WeaponDefs[w.weaponDef]
		if wd.targetable and wd.targetable ~= 0 then return wd.damageAreaOfEffect end
	end
	return 960
end
local function guards()
	local out = {}
	for _, t in ipairs(Spring.GetTeamList(PREY)) do
		for _, u in ipairs(Spring.GetTeamUnits(t)) do
			local d = UnitDefs[Spring.GetUnitDefID(u) or 0]
			for _, w in ipairs(d and d.weapons or {}) do
				local wd = WeaponDefs[w.weaponDef]
				if wd.interceptor and wd.interceptor ~= 0 and wd.coverageRange > 0 and not Spring.GetUnitIsBeingBuilt(u) then out[#out + 1] = u break end
			end
		end
	end
	return out
end

-- The `n` places where a blast of radius `r` takes the most of ours, each of what the ones before it leave
local function aims(n, r)
	local all, out = {}, {}
	for _, t in ipairs(Spring.GetTeamList(PREY)) do
		for _, u in ipairs(Spring.GetTeamUnits(t)) do
			local d = UnitDefs[Spring.GetUnitDefID(u) or 0]
			local x, y, z = Spring.GetUnitPosition(u)
			if d and x then all[#all + 1] = { x = x, y = y, z = z, m = d.metalCost + d.energyCost / 70, k = d.name } end
		end
	end
	for _ = 1, n do
		-- one place asked a square of half a blast, its dearest unit
		local cell, best = {}, nil
		for _, a in ipairs(all) do
			local k = math.floor(a.x * 2 / r) .. ":" .. math.floor(a.z * 2 / r)
			if a.m > 0 and (not cell[k] or a.m > cell[k].m) then cell[k] = a end
		end
		for _, c in pairs(cell) do
			local m = 0
			for _, a in ipairs(all) do
				if (a.x - c.x) ^ 2 + (a.z - c.z) ^ 2 < r * r then m = m + a.m end
			end
			if not best or m > best.m or m == best.m and c.x < best.c.x then best = { c = c, m = m } end
		end
		if not best then break end
		out[#out + 1] = { x = best.c.x, y = best.c.y, z = best.c.z, k = best.c.k, m = best.m }
		for _, a in ipairs(all) do
			if (a.x - best.c.x) ^ 2 + (a.z - best.c.z) ^ 2 < r * r then a.m = 0 end
		end
	end
	return out
end

local function fire(f)
	local ss, gs = planes(SILO), guards()
	local loaded = stock(ss)
	if #ss == 0 or loaded == 0 then
		over = true
		say(string.format("over f=%d silos=%d loaded=%d guards=%d stock=%d", f, #ss, loaded, #gs, stock(gs)))
		return
	end
	run = run + 1
	local at, told = aims(#ss, blast()), {}
	for i, u in ipairs(ss) do
		local a = at[i]
		if a then
			Spring.GiveOrderToUnit(u, CMD.ATTACK, { a.x, a.y, a.z }, 0)
			told[#told + 1] = string.format("%s@%d,%d:%d", a.k, a.x, a.z, a.m)
		end
	end
	say(string.format("salvo=%d f=%d silos=%d loaded=%d guards=%d stock=%d aims=%s", run, f, #ss, loaded, #gs, stock(gs), table.concat(told, ",")))
end

-- The silos, one by one, in two rows by the seat's start
local function silo(i)
	local x = math.max(300, math.min(Game.mapSizeX - 300, home[1] + ((i - 1) % 4 - 1.5) * 320))
	local z = math.max(300, math.min(Game.mapSizeZ - 300, home[2] + (i > 4 and 320 or -320)))
	Spring.SendCommands(string.format("give 1 %s %d @%d,%d,%d", SILO, SEAT, x, math.max(0, Spring.GetGroundHeight(x, z)), z))
end

function widget:GameFrame(f)
	if f == 30 then
		Spring.SendCommands("cheat 1")
		Spring.SendCommands("godmode 3") -- the engine cheat: orders to every team's units
	end
	if f < 60 or f % 30 ~= 0 or over then return end
	if not home then
		local u = Spring.GetTeamUnits(SEAT)[1]
		if not u then return end
		local x, _, z = Spring.GetUnitPosition(u)
		home = { x, z }
		say(string.format("seat=%d at=%d,%d", SEAT, x, z))
	end
	if SILOS > 0 then
		local due = f < FROM and 0 or math.floor(SILOS * math.min(1, (f - FROM) / math.max(1, FULL - FROM)))
		for i = given.s + 1, due do silo(i) end
		given.s = math.max(given.s, due)
		-- BAR's own test command fills every silo and anti-nuke on the map, ours too
		if f == FULL + 60 then Spring.SendLuaRulesMsg("$dev$:loadmissiles") end
		if f >= FULL + 120 and (f - FULL - 120) % EVERY == 0 then fire(f) end
		return
	end
	if f >= FROM then
		local part = math.min(1, (f - FROM) / math.max(1, FULL - FROM))
		local nf, nb = math.floor(FIGHTERS * part) - given.f, math.floor(BOMBERS * part) - given.b
		if nf > 0 then give(FIGHTER, nf) end
		if nb > 0 then give(BOMBER, nb) end
		given.f, given.b = given.f + nf, given.b + nb
	end
	-- (the last given appear a moment after they are asked for)
	if f >= FULL + 90 and (f - FULL - 90) % EVERY == 0 then fly(f) end
end

function widget:UnitDestroyed(u, def, team, _, byDef, byTeam)
	local d, by = UnitDefs[def], byDef and UnitDefs[byDef]
	if not d or Spring.GetUnitIsBeingBuilt(u) then return end
	local who = by and by.name or "none"
	if team == SEAT then
		say(string.format("lost f=%d kind=%s by=%s run=%d", Spring.GetGameFrame(), d.name, who, run))
	elseif byTeam == SEAT then
		say(string.format("hit f=%d kind=%s m=%d by=%s run=%d", Spring.GetGameFrame(), d.name, d.metalCost, who, run))
	end
end
