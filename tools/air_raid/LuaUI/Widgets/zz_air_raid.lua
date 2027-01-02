-- The air raid scenario (tools/scenarios.py air). Only copied into a game's write dir by tools/run_match.py --air.
-- A seat of its own on their side has no AI: this widget gives it fighters and bombers, evenly from one minute to another as if plants made
-- them, parked at its start, where a scout can see them. From then on all of them fly a run every so many seconds: the bombers at our dearest
-- buildings one after another, the fighters with them. What is lost is not replaced. Logged:
--   [AIR] run=1 f=54000 fighters=250 bombers=60 first=armafus at=1234,5678      a run sets off
--   [AIR] lost f=54321 kind=corhurc by=armmercury run=1                         a plane fell (by=none: no killer told)
--   [AIR] hit f=54321 kind=armfus m=4300 by=corhurc run=1                       one of ours fell to a plane, its metal
--   [AIR] over f=.. fighters=.. bombers=..                                      no bomber is left
function widget:GetInfo()
	return { name = "Air Raid", desc = "Gives a seat planes and flies them at us", layer = 1, enabled = true }
end

local function cfg(k, d) return tonumber(Spring.GetConfigString(k, "")) or d end
local SEAT, PREY = cfg("AirSeat", 8), cfg("AirPrey", 0) -- the seat that flies, and the ally team it flies at
local FIGHTERS, BOMBERS = cfg("AirFighters", 250), cfg("AirBombers", 60)
local FROM, FULL, EVERY = cfg("AirFrom", 20) * 1800, cfg("AirFull", 30) * 1800, cfg("AirEvery", 120) * 30
local FIGHTER, BOMBER = Spring.GetConfigString("AirFighter", "corvamp"), Spring.GetConfigString("AirBomber", "corhurc")
local PREYS = 5 -- the buildings one run is queued at
local given, run, over, home = { f = 0, b = 0 }, 0, false, nil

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
