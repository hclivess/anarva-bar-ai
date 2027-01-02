-- Duels: two groups of units fight on open ground, neither run by an AI. Only copied into a duel game's write dir by tools/duel.py, in our own local test games.
-- `Duel0`, `Duel1`, ... (a setting each: the engine cuts a long one off, runs/duel_sm5): "<number>;<style>;<side a>;<side b>", a side "kind:count,kind:count". Styles: "march": both walk at each other and shoot;
-- "kite": a unit that reaches farther and is faster than every foe left backs off whenever one comes within its reach less a tenth. Four duels at once, one in each quarter of the map. Logged:
--   [DUEL] id=3 style=kite secs=41 over=1 a=0.62 b=0.00      what is left of each side, each unit at the health it has left, as a share of its metal
function widget:GetInfo()
	return { name = "Duels", desc = "Fights two groups of units against each other", layer = 0, enabled = true }
end

local SECS = 120 -- a duel nobody has won by then is told as it stands
local SPEED = 10 -- orders arrive late by the clock: at 200 times the speed they came 3 s of the game after they were given (runs/duel_sm1)
local jobs, waves, active, phase, since = {}, 0, {}, "init", 0
for i = 0, 9999 do
	local id, style, a, b = Spring.GetConfigString("Duel" .. i, ""):match("([^;]+);([^;]+);([^;]+);([^;]+)")
	if not id then break end
	local j = { id = id, style = style, sides = { {}, {} }, reach = 0 }
	for s, text in ipairs({ a, b }) do
		for kind, n in text:gmatch("([%w_]+):(%d+)") do
			local ud = UnitDefNames[kind]
			j.sides[s][#j.sides[s] + 1] = { ud = ud, n = tonumber(n) }
			j.reach = math.max(j.reach, ud.maxWeaponRange)
		end
	end
	jobs[#jobs + 1] = j
end

local function give(kind, n, team, x, z)
	Spring.SendCommands(string.format("give %d %s %d @%d,%d,%d", n, kind, team, x, Spring.GetGroundHeight(x, z), z))
end

local function start(n)
	active = {}
	local w, h = Game.mapSizeX, Game.mapSizeZ
	for q = 0, 3 do
		local j = table.remove(jobs, 1)
		if not j then break end
		j.x, j.z = w * (0.25 + 0.5 * (q % 2)), h * (0.25 + 0.5 * math.floor(q / 2))
		j.units, j.at = { {}, {} }, {}
		-- out of each other's reach at the start
		local half = math.min(j.reach * 0.65 + 100, w / 4 - 300)
		for s = 1, 2 do
			j.at[s] = j.x + (s == 1 and -half or half)
			for k, g in ipairs(j.sides[s]) do give(g.ud.name, g.n, s - 1, j.at[s], j.z + (k - (#j.sides[s] + 1) / 2) * 260) end
		end
		active[#active + 1] = j
	end
	phase, since = "spawn", n
end

-- a unit belongs to the duel of the quarter it was born in
function widget:UnitCreated(u, defID, team)
	local x, _, z = Spring.GetUnitPosition(u)
	for _, j in ipairs(active) do
		if phase == "spawn" and math.abs(x - j.x) < Game.mapSizeX / 4 and math.abs(z - j.z) < Game.mapSizeZ / 4 then
			for _, g in ipairs(j.sides[team + 1]) do
				if g.ud.id == defID then j.units[team + 1][u] = UnitDefs[defID] end
			end
		end
	end
end

-- who lives of a side: {unit = its def}, and the share of the side's metal that is left
local function left(j, s)
	local live, have, all = {}, 0, 0
	for _, g in ipairs(j.sides[s]) do all = all + g.n * g.ud.metalCost end
	for u, ud in pairs(j.units[s]) do
		local hp, max = Spring.GetUnitHealth(u)
		if hp and hp > 0 and not Spring.GetUnitIsDead(u) then
			live[u] = ud
			have = have + ud.metalCost * math.min(hp / max, 1)
		end
	end
	return live, have / all
end

local function orders(j, live)
	for s = 1, 2 do
		for u, ud in pairs(live[s]) do
			local x, _, z = Spring.GetUnitPosition(u)
			local best, bx, bz, free = math.huge, nil, nil, true
			for e, ed in pairs(live[3 - s]) do
				local ex, _, ez = Spring.GetUnitPosition(e)
				local d = math.sqrt((ex - x) ^ 2 + (ez - z) ^ 2)
				if d < best then best, bx, bz = d, ex, ez end
				free = free and ud.maxWeaponRange > ed.maxWeaponRange and ud.speed > ed.speed
			end
			if bx and j.style == "kite" and free and best < ud.maxWeaponRange * 0.9 then
				-- straight away from the nearest, inside its own quarter
				local k = 200 / math.max(best, 1)
				local tx = math.max(j.x - Game.mapSizeX / 4 + 100, math.min(j.x + Game.mapSizeX / 4 - 100, x + (x - bx) * k))
				local tz = math.max(j.z - Game.mapSizeZ / 4 + 100, math.min(j.z + Game.mapSizeZ / 4 - 100, z + (z - bz) * k))
				Spring.GiveOrderToUnit(u, CMD.MOVE, { tx, Spring.GetGroundHeight(tx, tz), tz }, 0)
			elseif bx then
				Spring.GiveOrderToUnit(u, CMD.FIGHT, { bx, Spring.GetGroundHeight(bx, bz), bz }, 0)
			end
		end
	end
end

-- whether everyone ordered is there: a duel begun before read two empty sides as its end
local function arrived()
	for _, j in ipairs(active) do
		for s = 1, 2 do
			local want = 0
			for _, g in ipairs(j.sides[s]) do want = want + g.n end
			for _ in pairs(j.units[s]) do want = want - 1 end
			if want > 0 then return false end
		end
	end
	return true
end

local function clear()
	local ids = {}
	for t = 0, 1 do
		for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
			if not UnitDefs[Spring.GetUnitDefID(u)].isBuilding then ids[#ids + 1] = u end
		end
	end
	if #ids > 0 then Spring.SendLuaRulesMsg("$dev$:removeunits " .. table.concat(ids, " ")) end
	return #ids > 0
end

function widget:GameFrame(n)
	if phase == "init" then
		if n == 1 then
			Spring.SendCommands("cheat 1", "globallos", "setmaxspeed " .. SPEED, "setminspeed " .. SPEED)
		elseif n == 5 then
			Spring.SendCommands("godmode 3")
			clear()
		elseif n == 15 then
			-- the energy their guns draw, in the far corners
			for t = 0, 1 do
				give("armafus", 2, t, 200, t == 0 and 200 or Game.mapSizeZ - 200)
				give("armestor", 2, t, Game.mapSizeX - 150, t == 0 and 150 or Game.mapSizeZ - 150)
			end
		elseif n == 60 then
			Spring.Echo("[DUEL] planned=" .. #jobs)
			start(n)
		end
	elseif phase == "spawn" and n - since >= 60 and (n - since >= 900 or arrived()) then
		for _, j in ipairs(active) do
			for s = 1, 2 do
				local want, got = 0, 0
				for _, g in ipairs(j.sides[s]) do want = want + g.n end
				for u in pairs(j.units[s]) do
					got = got + 1
					Spring.GiveOrderToUnit(u, CMD.FIRE_STATE, { 2 }, 0)
				end
				if got ~= want then Spring.Echo(string.format("[DUEL] short id=%s side=%d want=%d got=%d", j.id, s, want, got)) end
			end
		end
		phase, since = "fight", n
	elseif phase == "fight" and (n - since) % 15 == 0 then
		local on = false
		for _, j in ipairs(active) do
			if not j.told then
				local la, a = left(j, 1)
				local lb, b = left(j, 2)
				local over = a <= 0 or b <= 0
				if over or n - since >= SECS * 30 then
					j.told = true
					Spring.Echo(string.format("[DUEL] id=%s style=%s secs=%d over=%d a=%.3f b=%.3f", j.id, j.style, (n - since) / 30, over and 1 or 0, a, b))
				else
					on = true
					orders(j, { la, lb })
				end
			end
		end
		if not on then
			clear()
			phase, since = "clear", n
		end
	elseif phase == "clear" and n - since >= 30 and (n - since) % 30 == 0 then
		if n - since > 300 then
			-- (one that stays would shoot in the next round: runs/duel_sm3 read a mix 95 % whole for it)
			Spring.Echo("[DUEL] short units of the last round stay: stopped")
			Spring.SendCommands("quitforce")
		elseif clear() then
			return -- (some of the last round still stand: asked again)
		elseif #jobs == 0 then
			Spring.Echo("[DUEL] done")
			Spring.SendCommands("quitforce")
		else
			start(n)
		end
	end
	if n % 30 == 0 and VFS.FileExists("LuaUI/STOP", VFS.RAW) then Spring.SendCommands("quitforce") end
end
