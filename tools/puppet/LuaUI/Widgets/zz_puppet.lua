-- Puppet: a recorded player's every order given again, at the frame he gave it, in a real engine game against our AI.
-- Only copied into a puppet game's write dir by tools/puppet.py. Owner, 2026-12-20: "write the pupeteer too".
--
-- The orders come from tools/recorded_foe.py, merged by tools/puppet.py into LuaUI/puppet_orders.txt:
-- `<frame> <team> <def> <nth> <what> <opt> ...`, team the game team the order's unit is on. puppet.py seats every recorded
-- team on its own team number and allyteam, so a 3v3 or 5v5 record plays every player's orders at once, each on his team
-- (tools/night_suite.py). A unit is named by its team, its kind and the order of its birth on its team, since this game
-- hands out other ids. Each unit born here takes the name of the recorded unit of its team, kind and number, and an
-- order to a unit not born here (yet, or ever: the game went another way) is lost and counted. Nothing here decides: it
-- carries out what they clicked, so whatever comes of it is the engine's and our AI's. What it can't carry is their
-- answer to what they never saw happen (tools/micro.py: the Liduric replay in memory).
--
-- Logged: [PUPPET] given/lost every game minute, by what was lost; [PUPPET-LOST] the first few of each kind;
-- [PUPPET-MADE] each recorded team's births by kind.

function widget:GetInfo()
	return { name = "Puppet", desc = "Gives a recorded player's orders again", layer = 0, enabled = true }
end

-- the game teams that play a record (PuppetTeams, comma list; the 1v1 games before it set PuppetTeam alone)
local P = {}
for t in (Spring.GetConfigString("PuppetTeams", "") or ""):gmatch("%d+") do P[#P + 1] = tonumber(t) end
if #P == 0 then P[1] = tonumber(Spring.GetConfigString("PuppetTeam", "")) or 0 end
local puppet = {}
for _, t in ipairs(P) do puppet[t] = true end
local DEV = "$dev$:"
local orders, i = {}, 1
local ids = {}   -- game team -> def name -> nth -> unit (every team: an order's target may be any team's unit)
local count = {} -- game team -> def name -> births so far
local seen = {}
local given, lost, why, told = 0, 0, {}, {}
local ready = false

local function split(s)
	local t = {}
	for w in s:gmatch("%S+") do t[#t + 1] = w end
	return t
end

local function load()
	local text = VFS.LoadFile("LuaUI/puppet_orders.txt", VFS.RAW)
	if not text then
		Spring.Echo("[PUPPET] no LuaUI/puppet_orders.txt")
		return
	end
	for line in text:gmatch("[^\r\n]+") do
		local q = split(line)
		if q[1] ~= "start" and tonumber(q[1]) then orders[#orders + 1] = q end
	end
	Spring.Echo(string.format("[PUPPET] %d orders, teams %s play the record", #orders, table.concat(P, ",")))
end

local function born(u, defID, team)
	if seen[u] or not team then return end
	seen[u] = true
	ids[team] = ids[team] or {}
	count[team] = count[team] or {}
	local name = UnitDefs[defID].name
	local n = count[team][name] or 0
	count[team][name] = n + 1
	ids[team][name] = ids[team][name] or {}
	ids[team][name][n] = u
end

function widget:UnitCreated(u, defID, team)
	born(u, defID, team)
end

-- `<game team> <def> <nth>` -> this game's unit
local function ref(t, def, nth)
	local by = (ids[tonumber(t)] or {})[def]
	return by and by[tonumber(nth)]
end

local function lose(k, q)
	lost = lost + 1
	why[k] = (why[k] or 0) + 1
	told[k] = (told[k] or 0) + 1
	if told[k] <= 3 then Spring.Echo("[PUPPET-LOST] " .. k .. ": " .. table.concat(q, " ")) end
end

local function at(x, z)
	x, z = tonumber(x), tonumber(z)
	return { x, Spring.GetGroundHeight(x, z), z }
end

local SIMPLE = { move = CMD.MOVE, fight = CMD.FIGHT, patrol = CMD.PATROL }
local ON = { repair = CMD.REPAIR, guard = CMD.GUARD, attack = CMD.ATTACK, reclaim = CMD.RECLAIM }

-- one recorded order as (command, params), or nil and why not
local function command(u, what, r)
	if SIMPLE[what] then return SIMPLE[what], at(r[1], r[2]) end
	if what == "build" then
		local ud = UnitDefNames[r[1]]
		if not ud then return nil, "kind" end
		local me = UnitDefs[Spring.GetUnitDefID(u)]
		if me and me.isFactory then return -ud.id, {} end -- a lab's queue: built in its yard
		local p = at(r[2], r[3])
		p[4] = tonumber(r[4]) or 0
		return -ud.id, p
	end
	if ON[what] then
		local v = ref(r[1], r[2], r[3])
		if not v then return nil, "target" end
		return ON[what], { v }
	end
	if what == "wait" then return CMD.WAIT, {} end
	if what == "repeat" then return CMD.REPEAT, { tonumber(r[1]) or 0 } end
	-- The recorded command tags: a unit numbers the orders it accepts, so the same orders given to the same unit carry
	-- the same tags here (Liduric's `remove 0 7` at 2146 is his Gator plant, tag 7 in both). 370 of his 400 removes
	-- came within 6 frames of a building of his finishing (liduric1): a widget of his clearing done work, a no-op in his
	-- game. Here his work may run a little behind, and the same remove would cancel the plant still going up (the first
	-- puppet game: no Gator plant, store full from 1:30). So a remove of the build the unit is on now is his finished
	-- work, held back; any other is his own cancel, given.
	if what == "remove" then
		local front = (Spring.GetUnitCommands(u, 1) or {})[1]
		local t = {}
		for k = 1, #r do
			local tag = tonumber(r[k])
			if not (front and front.tag == tag and front.id < 0) then t[#t + 1] = tag end
		end
		if #t == 0 then return nil, "done" end
		return CMD.REMOVE, t
	end
	return nil, "what"
end

local function give(q)
	-- only a recorded team's own units take its orders: our AI's never do (godmode would let them)
	if not puppet[tonumber(q[2])] then return lose("team", q) end
	local u = ref(q[2], q[3], q[4])
	-- two reasons apart: `unborn`, the replay behind its record (a fault of the replay), and `dead`, the unit killed here
	-- (the game went another way: our AI's doing). Counted as one, g4's 10,251 lost could not say which (2026-12-20)
	if not u then return lose("unborn", q) end
	if Spring.GetUnitIsDead(u) ~= false then return lose("dead", q) end
	local what, opt, r = q[5], tonumber(q[6]) or 0, {}
	for k = 7, #q do r[#r + 1] = q[k] end
	if what == "insert" then
		-- `insert <place> <what> ...`: put in the queue before its place-th order (Recoil `ExecuteInsert`)
		local place = opt
		local inner = r[1]
		local rest = {}
		for k = 2, #r do rest[#rest + 1] = r[k] end
		local c, p = command(u, inner, rest)
		if not c then return lose(p, q) end
		local params = { place, c, 0 }
		for k = 1, #p do params[#params + 1] = p[k] end
		-- ALT: the place is a queue position (Recoil `ExecuteInsert`); without it the place is read as a command tag,
		-- tag 0 is none, and the engine drops the order (the first puppet game: 2 radars and 2 nanos by 10:00 against his
		-- 6 and 6, his `insert 0 build` orders lost). Memory reads the place as a position too (`World::insert_at`).
		Spring.GiveOrderToUnit(u, CMD.INSERT, params, CMD.OPT_ALT)
	else
		local c, p = command(u, what, r)
		if not c then return lose(p, q) end
		Spring.GiveOrderToUnit(u, c, p, opt)
	end
	given = given + 1
end

function widget:Initialize()
	load()
end

function widget:GameFrame(n)
	if n == 1 then
		Spring.SendCommands("cheat 1")
	elseif n == 2 then
		-- the engine cheat that lets the one player, a spectator, command the recorded side (firing range: range0's
		-- units ignored orders without it)
		Spring.SendCommands("godmode 3")
		Spring.SendLuaRulesMsg(DEV .. "godmode 1")
	end
	if not ready then
		-- the starting commanders may come before this widget hears of them
		for _, t in ipairs(Spring.GetTeamList() or {}) do
			for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do born(u, Spring.GetUnitDefID(u), t) end
		end
		ready = n >= 2
		if not ready then return end
	end
	while i <= #orders and tonumber(orders[i][1]) <= n do
		give(orders[i])
		i = i + 1
	end
	if n % 1800 == 0 then
		local w = {}
		for k, v in pairs(why) do w[#w + 1] = k .. "=" .. v end
		Spring.Echo(string.format("[PUPPET] f=%d given=%d lost=%d %s left=%d", n, given, lost, table.concat(w, " "), #orders - i + 1))
		-- what his side made by now, kind by kind, to set against the record's (an order to a unit never made is lost)
		for _, t in ipairs(P) do
			local m = {}
			for name, c in pairs(count[t] or {}) do m[#m + 1] = name .. "=" .. c end
			table.sort(m)
			Spring.Echo(string.format("[PUPPET-MADE] f=%d team=%d %s", n, t, table.concat(m, " ")))
		end
	end
end
