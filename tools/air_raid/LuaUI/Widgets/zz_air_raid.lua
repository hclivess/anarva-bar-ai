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
-- The snipers (scenarios.py snipers) are the same seat with Sharpshooters: a party made whole again every so many seconds, that walks at our nearest
-- unit, shoots the dearest it reaches, no more of them at one than it takes to kill it, and steps back from whoever comes near:
--   [AIR] party=1 f=27000 snipers=20 new=20
-- The hilltops (scenarios.py hills) are the same seat with Fatboys and Vanguards, each set on a hilltop we don't see that reaches our dearest buildings
-- no other of its kind reaches. They stay up there and shoot the dearest in reach; the lost come back on other hills every so many seconds:
--   [AIR] hills=1 f=36000 fatboys=6 vanguards=3 new=9 at=armvang@1234,5678+140,...     +: how far the top stands over the land round it
function widget:GetInfo()
	return { name = "Air Raid", desc = "Gives a seat planes and flies them at us", layer = 1, enabled = true }
end

local function cfg(k, d) return tonumber(Spring.GetConfigString(k, "")) or d end
local SEAT, PREY = cfg("AirSeat", 8), cfg("AirPrey", 0) -- the seat that flies, and the ally team it flies at
local FIGHTERS, BOMBERS = cfg("AirFighters", 250), cfg("AirBombers", 60)
local FROM, FULL, EVERY = cfg("AirFrom", 20) * 1800, cfg("AirFull", 30) * 1800, cfg("AirEvery", 120) * 30
local FIGHTER, BOMBER = Spring.GetConfigString("AirFighter", "corvamp"), Spring.GetConfigString("AirBomber", "corhurc")
local SILOS, SILO = cfg("AirSilos", 0), Spring.GetConfigString("AirSilo", "corsilo")
local SNIPERS, SNIPER = cfg("AirSnipers", 0), "armsnipe"
local FATBOYS, VANGUARDS = cfg("AirFatboys", 0), cfg("AirVanguards", 0)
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

-- The snipers' orders, once a second. They are told where we are, as a team with scouts would be; each order is given once
local told = {}
local function order(u, key, cmd, params)
	if told[u] == key then return end
	told[u] = key
	Spring.GiveOrderToUnit(u, cmd, params, 0)
end
local function snipe()
	local wd = WeaponDefs[UnitDefNames[SNIPER].weapons[1].weaponDef]
	local reach, hit, all, due = wd.range, wd.damages[0], {}, {}
	for _, t in ipairs(Spring.GetTeamList(PREY)) do
		for _, e in ipairs(Spring.GetTeamUnits(t)) do
			local d = UnitDefs[Spring.GetUnitDefID(e) or 0]
			local x, _, z = Spring.GetUnitPosition(e)
			if d and x and not d.canFly then all[#all + 1] = { u = e, x = x, z = z, m = d.metalCost, hp = Spring.GetUnitHealth(e) or 0, runs = d.speed > 0 } end
		end
	end
	for _, u in ipairs(planes(SNIPER)) do
		local x, _, z = Spring.GetUnitPosition(u)
		local near, nd, best = nil, math.huge, nil
		for _, a in ipairs(all) do
			local q = (a.x - x) ^ 2 + (a.z - z) ^ 2
			if q < nd then near, nd = a, q end
			if q < reach * reach and (due[a.u] or 0) < a.hp and (not best or a.m > best.m or a.m == best.m and a.u < best.u) then best = a end
		end
		nd = math.sqrt(nd)
		if near and near.runs and nd < reach / 2 then
			-- back along the line from who comes, a step past half its reach
			local k = reach / 2 / math.max(nd, 1)
			order(u, "back" .. math.floor(x / 200) .. ":" .. math.floor(z / 200), CMD.MOVE, { x + (x - near.x) * k, 0, z + (z - near.z) * k })
		elseif best then
			due[best.u] = (due[best.u] or 0) + hit
			order(u, "at" .. best.u, CMD.ATTACK, { best.u })
		elseif near then
			order(u, "to" .. math.floor(near.x / 300) .. ":" .. math.floor(near.z / 300), CMD.MOVE, { near.x, 0, near.z })
		end
	end
end
local function party(f)
	local n = #planes(SNIPER)
	-- their cloaks' energy comes from two reactors at home
	if run == 0 then Spring.SendCommands(string.format("give 2 armafus %d @%d,%d,%d", SEAT, home[1], math.max(0, Spring.GetGroundHeight(home[1], home[2])), home[2])) end
	if n < SNIPERS then give(SNIPER, SNIPERS - n) end
	run = run + 1
	say(string.format("party=%d f=%d snipers=%d new=%d", run, f, SNIPERS, SNIPERS - n))
end

-- Every hilltop: nothing higher within 200 of it, and it stands at least HILL over the land 400 round it (told as tops with +0 to +12 they were
-- flats: runs/hill0). The ground is read once
local HILL = 40 -- about as high as a Fatboy is tall
local tops = nil
local function hilltops()
	if tops then return tops end
	tops = {}
	local h = Spring.GetGroundHeight
	for x = 96, Game.mapSizeX - 96, 96 do
		for z = 96, Game.mapSizeZ - 96, 96 do
			local y, top, round = h(x, z), true, 0
			for k = 0, 7 do
				local a, b = math.cos(k * math.pi / 4), math.sin(k * math.pi / 4)
				if h(x + 100 * a, z + 100 * b) > y or h(x + 200 * a, z + 200 * b) > y then top = false break end
				round = round + h(x + 400 * a, z + 400 * b) / 8
			end
			if top and y > 0 and y > round + HILL then tops[#tops + 1] = { x = x, y = y, z = z, up = y - round } end
		end
	end
	return tops
end

-- `n` of `name`, each on the hilltop we don't see whose reach holds the most of our buildings that no other of them reaches. Places, told
local function climb(name, n, used, told)
	local def, all = UnitDefNames[name], dearest()
	local reach = WeaponDefs[def.weapons[1].weaponDef].range * 0.9
	for _, u in ipairs(planes(name)) do
		local x, _, z = Spring.GetUnitPosition(u)
		for _, a in ipairs(all) do
			local ax, _, az = Spring.GetUnitPosition(a.u)
			if (ax - x) ^ 2 + (az - z) ^ 2 < reach * reach then a.m = 0 end
		end
	end
	for _, a in ipairs(all) do a.x, _, a.z = Spring.GetUnitPosition(a.u) end
	local set = 0
	for _ = 1, n do
		local best, most = nil, 0
		for _, t in ipairs(hilltops()) do
			if not used[t] and not Spring.IsPosInLos(t.x, t.y, t.z, PREY) and Spring.TestMoveOrder(def.id, t.x, t.y, t.z, 0, 0, 0, true, true, true) then
				local m = 0
				for _, a in ipairs(all) do
					if (a.x - t.x) ^ 2 + (a.z - t.z) ^ 2 < reach * reach then m = m + a.m end
				end
				if m > most then best, most = t, m end
			end
		end
		if not best then break end
		used[best], set = true, set + 1
		for _, a in ipairs(all) do
			if (a.x - best.x) ^ 2 + (a.z - best.z) ^ 2 < reach * reach then a.m = 0 end
		end
		Spring.SendCommands(string.format("give 1 %s %d @%d,%d,%d", name, SEAT, best.x, best.y, best.z))
		told[#told + 1] = string.format("%s@%d,%d+%d", name, best.x, best.z, best.up)
	end
	return set
end
local function hills(f)
	local used, at = {}, {}
	local nv, nf = #planes("armvang"), #planes("armfboy")
	local new = climb("armvang", VANGUARDS - nv, used, at) + climb("armfboy", FATBOYS - nf, used, at)
	run = run + 1
	say(string.format("hills=%d f=%d fatboys=%d vanguards=%d new=%d tops=%d at=%s", run, f, nf, nv, new, #hilltops(), table.concat(at, ",")))
end
-- Each shoots our dearest building in its reach, else holds its fire state's own choice: it never leaves its hill for one
local function shell()
	local all = dearest()
	for _, name in ipairs({ "armvang", "armfboy" }) do
		local reach = WeaponDefs[UnitDefNames[name].weapons[1].weaponDef].range * 0.9
		for _, u in ipairs(planes(name)) do
			local x, _, z = Spring.GetUnitPosition(u)
			local aim = nil
			for _, a in ipairs(all) do
				local ax, _, az = Spring.GetUnitPosition(a.u)
				if (ax - x) ^ 2 + (az - z) ^ 2 < reach * reach then aim = a.u break end
			end
			if aim then order(u, "at" .. aim, CMD.ATTACK, { aim }) else order(u, "stay", CMD.STOP, {}) end
		end
	end
end

-- Who last hit each unit: a plane shot down crashes, and its death names nobody
local hitter = {}
function widget:UnitDamaged(u, _, _, _, _, _, _, byDef, byTeam)
	if byDef then hitter[u] = { byDef, byTeam } end
end
function widget:UnitFinished(u, def, team)
	if team == SEAT and UnitDefs[def].name == SNIPER then Spring.GiveOrderToUnit(u, 37382, { 1 }, 0) end -- cloak (BAR's CMD_WANT_CLOAK)
	if team == SEAT and FATBOYS + VANGUARDS > 0 then Spring.GiveOrderToUnit(u, CMD.MOVE_STATE, { 0 }, 0) end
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
	if SNIPERS > 0 then
		if f >= FROM and (f - FROM) % EVERY == 0 then party(f) end
		if f > FROM and f % 30 == 0 then snipe() end
		return
	end
	if FATBOYS + VANGUARDS > 0 then
		if f >= FROM and (f - FROM) % EVERY == 0 then hills(f) end
		if f > FROM then shell() end
		return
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
	if not byDef and hitter[u] then byDef, byTeam = hitter[u][1], hitter[u][2] end
	hitter[u], told[u] = nil, nil
	local d, by = UnitDefs[def], byDef and UnitDefs[byDef]
	if not d or Spring.GetUnitIsBeingBuilt(u) then return end
	local who = by and by.name or "none"
	if team == SEAT then
		say(string.format("lost f=%d kind=%s by=%s run=%d", Spring.GetGameFrame(), d.name, who, run))
	elseif byTeam == SEAT and select(6, Spring.GetTeamInfo(team, false)) == PREY then -- (a blast takes BARb's own too)
		say(string.format("hit f=%d kind=%s m=%d by=%s run=%d", Spring.GetGameFrame(), d.name, d.metalCost, who, run))
	end
end
