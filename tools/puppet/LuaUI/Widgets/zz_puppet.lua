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
local sat = false -- our AI was asked for
local back, named = false, false -- after the handover: asked to watch again, and doing so
local commanding = false -- the cheat that commands both sides is on
-- `PuppetHandover = <frame>:<team>:<AI short name>:<version>`: from that frame the team's record stops and our AI plays it
-- (tools/attack.py: a decisive attack of a real game fought by us; owner, 2026-12-22)
local HO, HT, HAI, HV = (Spring.GetConfigString("PuppetHandover", "") or ""):match("^(%d+):(%d+):([^:]+):(.+)$")
HO, HT = tonumber(HO), tonumber(HT)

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

-- The recorded position at the handover (`LuaUI/puppet_position.txt`, tools/attack.py): `<team> <def> <nth> <x> <z>` for
-- each finished unit alive then, `births <team> <def> <n>` for the numbers given by then. A replay without it had drifted
-- 14-49% from its record by 7:00-11:00 (runs/attacks/18a2_7, 18a2_11, ea25_8, ea25_11): such a fight is not that attack.
local asked = {} -- units asked of the engine and not born yet
local set_at = nil -- when the last board was set
local rising = {} -- the record's units still going up at the last board: begun again here, each keeps its number

local function born(u, defID, team)
	if seen[u] or not team then return end
	seen[u] = true
	local x, _, z = Spring.GetUnitPosition(u)
	for k, a in ipairs(asked) do
		if x and a[1] == team and a[2] == UnitDefs[defID].name and math.abs(a[4] - x) + math.abs(a[5] - z) < 100 then
			ids[team][a[2]][a[3]] = u -- the recorded unit's own number, which its later orders name
			table.remove(asked, k)
			return
		end
	end
	ids[team] = ids[team] or {}
	count[team] = count[team] or {}
	local name = UnitDefs[defID].name
	for k, a in ipairs(rising) do
		if x and a[1] == team and a[2] == name and a[4] and math.abs(a[4] - x) + math.abs(a[5] - z) < 100 and not (ids[team][name] or {})[a[3]] then
			ids[team][name] = ids[team][name] or {}
			ids[team][name][a[3]] = u
			table.remove(rising, k)
			return
		end
	end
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

local function dist(u, w)
	local x, _, z = Spring.GetUnitPosition(u)
	return x and math.sqrt((x - w[4]) ^ 2 + (z - w[5]) ^ 2) or math.huge
end

-- The recorded stores at the handover: `stores <team> <metal> <energy>`. A board set without them left ours with 1,540 metal
-- where the player had 81 (runs/attacks/18a2_s11). What is missing is given by the game's own `Give Command` gadget, one
-- gift a frame (it takes no more); what is too much leaves our team as a gift while the puppet sits on it. The attacker's
-- surplus stays: his orders are the record's.
local stores = {}
local gifts = {}

local function short_stores()
	for t, by in pairs(stores) do
		for what, want in pairs(by) do
			local more = want - (Spring.GetTeamResources(t, what) or want)
			if more >= 1 then gifts[#gifts + 1] = string.format("$g$:%d:%s:%d:0:0", more, what, t) end
		end
	end
end

local function give_away()
	if not stores[HT] or Spring.GetMyTeamID() ~= HT then return Spring.Echo("[PUPPET-SET] stores not set") end
	for what, want in pairs(stores[HT]) do
		local over = (Spring.GetTeamResources(HT, what) or 0) - want
		if over >= 1 then Spring.ShareResources(Spring.GetGaiaTeamID(), what, over) end
	end
end

-- The recorded boards, `at <frame>` before each: one every 10 s and the last 150 frames before the handover. A replay left to
-- itself drifts: ea25036b's was over by 8:30, its Commander dead where the player's lived, before the attack of 11:15
-- (runs/attacks/ea25_t11)
local boards = nil
local FIRST = nil -- the first of them
local function load_boards()
	boards = {}
	local text = VFS.LoadFile("LuaUI/puppet_position.txt", VFS.RAW)
	local now
	for line in (text or ""):gmatch("[^\r\n]+") do
		local q = split(line)
		if q[1] == "at" then now = { want = {}, births = {}, up = {}, stores = {}, wrecks = {}, loaded = {} }; boards[tonumber(q[2])] = now
		elseif q[1] == "stores" then now.stores[tonumber(q[2])] = { metal = tonumber(q[3]), energy = tonumber(q[4]) }
		elseif q[1] == "births" then now.births[#now.births + 1] = { tonumber(q[2]), q[3], tonumber(q[4]) }
		elseif q[1] == "up" then now.up[#now.up + 1] = { tonumber(q[2]), q[3], tonumber(q[4]), tonumber(q[5]), tonumber(q[6]) }
		elseif q[1] == "wreck" then now.wrecks[#now.wrecks + 1] = { q[2], tonumber(q[3]), tonumber(q[4]) }
		elseif q[1] == "loaded" then now.loaded[#now.loaded + 1] = { q[2], q[3], q[4], q[5] }
		else now.want[#now.want + 1] = { tonumber(q[1]), q[2], tonumber(q[3]), tonumber(q[4]), tonumber(q[5]), tonumber(q[6]), q[8] == "still", tonumber(q[7]) or 0 } end
	end
end

-- The starting stores and the Commanders' own income would lie on top of the first board's (1,899 metal where the attacker
-- had 414: runs/attacks/18a2_7_d1), and nothing takes metal from a team. So for the minute before it each Commander puts
-- them into Metal Storages (more metal than energy, near what a start holds of both), and the board takes those off again
local function burn()
	for _, t in ipairs(P) do
		for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
			local name = UnitDefs[Spring.GetUnitDefID(u)].name
			local store = UnitDefNames[name:sub(1, 3) .. "mstor"]
			local x, _, z = Spring.GetUnitPosition(u)
			if name:find("com$") and store then
				for k = 0, 15 do
					local px, pz = x + (k % 4 - 1.5) * 96, z + (math.floor(k / 4) - 1.5) * 96
					Spring.GiveOrderToUnit(u, -store.id, { px, Spring.GetGroundHeight(px, pz), pz, 0 }, CMD.OPT_SHIFT)
				end
			end
		end
	end
end

-- the board set to the record: a unit it lacks is placed, one the record has no more is taken off, one far from its
-- recorded place is put there, each has its recorded health; all keep their orders
local first = true
local function set_position(n)
	local want, births, have = boards[n].want, boards[n].births, {}
	stores = boards[n].stores
	asked = {}
	rising = boards[n].up
	for _, w in ipairs(boards[n].wrecks) do -- the first board's: later ones fall here as they fell there
		Spring.SendCommands(string.format("give 1 %s %d @%d,%d,%d", w[1], Spring.GetGaiaTeamID(), w[2], Spring.GetGroundHeight(w[2], w[3]), w[3]))
	end
	for _, t in ipairs(P) do
		for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
			local _, _, _, _, b = Spring.GetUnitHealth(u)
			if b == 1 or first then have[u] = { t, UnitDefs[Spring.GetUnitDefID(u)].name } end
		end
	end
	first = false
	local new = {}
	local function take(w, u)
		new[w[1]] = new[w[1]] or {}
		new[w[1]][w[2]] = new[w[1]][w[2]] or {}
		new[w[1]][w[2]][w[3]] = u
		have[u] = nil
	end
	local open, moved = {}, 0
	for _, w in ipairs(want) do -- the same unit first
		local u = ref(w[1], w[2], w[3])
		if u and have[u] then
			-- far from its place it is put there, and keeps its orders; one the record has standing still walked off on
			-- an order the record had dropped, and walks off again unless its queue goes too (a Commander 850 elmos
			-- from his place killed at 8:21, in the record alive to 17:49: ea25_11_x)
			if dist(u, w) > 300 then
				moved = moved + 1
				Spring.SendLuaRulesMsg(string.format("%srelocate %d %d %d", DEV, w[4], w[5], u))
				if w[7] then Spring.GiveOrderToUnit(u, CMD.STOP, {}, 0) end
			end
			take(w, u)
		else open[#open + 1] = w end
	end
	local place = {}
	for _, w in ipairs(open) do -- then another of its kind near its place
		local best, d = nil, 300
		for u, h in pairs(have) do
			if h[1] == w[1] and h[2] == w[2] and dist(u, w) < d then best, d = u, dist(u, w) end
		end
		if best then take(w, best) else place[#place + 1] = w end
	end
	for _, w in ipairs(boards[n].up) do -- done here a little before the record's, where it was still going up: kept
		local u = ref(w[1], w[2], w[3])
		if u and have[u] then take(w, u) end
	end
	local gone = {}
	for u in pairs(have) do gone[#gone + 1] = u end
	for t, by in pairs(ids) do -- the numbers: those still going up keep theirs
		for name, us in pairs(by) do
			for k, u in pairs(us) do
				local _, _, _, _, b = Spring.GetUnitHealth(u)
				new[t] = new[t] or {}
				new[t][name] = new[t][name] or {}
				if b and b < 1 and not new[t][name][k] then new[t][name][k] = u end
			end
		end
	end
	ids = new
	for _, b in ipairs(births) do
		count[b[1]] = count[b[1]] or {}
		count[b[1]][b[2]] = b[3]
	end
	-- by the game's own message: the engine's `/remove` never came to its units, and each minute found the last one's
	-- surplus again (1, 7, 10, 17, 29, 31: runs/attacks/18a2_7_u)
	if #gone > 0 then Spring.SendLuaRulesMsg(DEV .. "removeunits " .. table.concat(gone, " ")) end
	for _, w in ipairs(want) do
		local u = ref(w[1], w[2], w[3])
		if u then
			local hp, most = Spring.GetUnitHealth(u)
			if hp and math.abs(hp / most - w[6]) > 0.02 then
				Spring.SendLuaRulesMsg(string.format("%ssethealth %d:%d", DEV, u, math.max(1, math.floor(w[6] * 100 + 0.5))))
			end
		end
	end
	for _, w in ipairs(place) do
		ids[w[1]] = ids[w[1]] or {}
		ids[w[1]][w[2]] = ids[w[1]][w[2]] or {}
		asked[#asked + 1] = w
		-- by the game's Unit Placer, turned as recorded: the engine's `give` turns every lab south, and one whose exit was
		-- then walled in made nothing (18a2_7_d5)
		Spring.SendLuaRulesMsg(string.format("$unit_place$puppet%d|%d|%s,%d,%d,%d", n, w[1], w[2], w[4], w[5], w[8]))
	end
	Spring.Echo(string.format("[PUPPET-SET] f=%d recorded=%d placed=%d taken_off=%d moved=%d", n, #want, #place, #gone, moved))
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
-- an order as the record has it, `x <opt> <name or id> <params>` (tools/attack.py `raw`): `@team:def:nth` is a unit,
-- `%def:x:z` a wreck where it lay. Launchers' targets, stockpiles, cloaks and D-guns were left out before (issue 156's
-- items are used by them)
local function raw(r)
	local c, p = tonumber(r[1]) or CMD[r[1]], {}
	if not c then return nil, "what" end
	for k = 2, #r do
		local t, def, nth = r[k]:match("^@(%d+):([^:]+):(%d+)$")
		local wd, wx, wz = r[k]:match("^%%([^:]+):([^:]+):([^:]+)$")
		if t then
			p[#p + 1] = ref(t, def, nth)
			if not p[#p] or Spring.GetUnitIsDead(p[#p]) ~= false then return nil, "target" end
		elseif wd then
			for _, id in ipairs(Spring.GetFeaturesInCylinder(tonumber(wx), tonumber(wz), 50)) do
				if FeatureDefs[Spring.GetFeatureDefID(id)].name == wd then p[1] = Game.maxUnits + id end
			end
			if not p[1] then return nil, "wreck" end
		else p[#p + 1] = tonumber(r[k]) end
	end
	return c, p
end

local ON = { repair = CMD.REPAIR, guard = CMD.GUARD, attack = CMD.ATTACK, reclaim = CMD.RECLAIM }

-- each finished unit's death after the handover: who, where, by what
-- a Commander's hits: a game that ends before the handover is explained by them (ea25036b ended at 8:21)
function widget:UnitDamaged(u, defID, team, damage, para, weapon, proj, by, byDef)
	if not UnitDefs[defID].customParams.iscommander or para then return end
	local x, _, z = Spring.GetUnitPosition(u)
	Spring.Echo(string.format("[PUPPET-HIT] f=%d team=%d %s at %d,%d hp=%d by %.0f of %s weapon=%s", Spring.GetGameFrame(), team,
		UnitDefs[defID].name, x or 0, z or 0, Spring.GetUnitHealth(u) or 0, damage,
		byDef and UnitDefs[byDef].name or "-", tostring(weapon)))
end

function widget:UnitDestroyed(u, defID, team, by, byDef)
	if HO == nil then return end
	local x, _, z = Spring.GetUnitPosition(u)
	byDef = byDef or (by and Spring.GetUnitDefID(by))
	Spring.Echo(string.format("[PUPPET-DIED] f=%d team=%d %s at %d,%d by %s u=%d", Spring.GetGameFrame(), team, UnitDefs[defID].name,
		x or 0, z or 0, byDef and UnitDefs[byDef].name or "-", u))
end

-- one recorded order as (command, params), or nil and why not
local function command(u, what, r)
	if SIMPLE[what] then return SIMPLE[what], at(r[1], r[2]) end
	if what == "x" then return raw(r) end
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
	if tonumber(q[2]) == HT and not puppet[HT] then return end -- handed over: the record's own later orders, not a loss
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

-- What each side owns, finished, at the handover: set against the record's by tools/attack.py, so a position that drifted
-- from the real game is seen and not judged
local function position(n)
	for _, t in ipairs(P) do
		local m, out = {}, {}
		for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
			if not Spring.GetUnitIsBeingBuilt(u) then
				local name = UnitDefs[Spring.GetUnitDefID(u)].name
				m[name] = (m[name] or 0) + 1
			end
		end
		for name, c in pairs(m) do out[#out + 1] = name .. "=" .. c end
		table.sort(out)
		local mc, ms = Spring.GetTeamResources(t, "metal")
		local ec, es = Spring.GetTeamResources(t, "energy")
		Spring.Echo(string.format("[PUPPET-AT] f=%d team=%d metal=%d/%d energy=%d/%d %s", n, t, mc or 0, ms or 0, ec or 0, es or 0,
			table.concat(out, " ")))
		-- and what each lab is at: an attacker's lab that stands still sends a weaker attack than the recorded one
		for _, u in ipairs(Spring.GetTeamUnits(t) or {}) do
			local ud = UnitDefs[Spring.GetUnitDefID(u)]
			if ud.isFactory and not Spring.GetUnitIsBeingBuilt(u) then
				local b = Spring.GetUnitIsBuilding(u)
				local q = Spring.GetFactoryCommands(u, 2) or {}
				local x, _, z = Spring.GetUnitPosition(u)
				local near = {}
				for _, o in ipairs(Spring.GetUnitsInRectangle(x - 56, z - 56, x + 56, z + 56) or {}) do
					if o ~= u then
						local _, done = Spring.GetUnitIsBeingBuilt(o)
						near[#near + 1] = string.format("%s:%.2f", UnitDefs[Spring.GetUnitDefID(o)].name, done or -1)
					end
				end
				Spring.Echo(string.format("[PUPPET-LAB] f=%d team=%d %s queue=%d first=%s next=%s making=%s in_yard=%s", n, t, ud.name,
					Spring.GetFactoryCommands(u, 0) or -1, q[1] and tostring(q[1].id) or "-", q[2] and tostring(q[2].id) or "-",
					b and UnitDefs[Spring.GetUnitDefID(b)].name or "-", table.concat(near, ",")))
			end
		end
	end
end

-- Our AI takes the team: its recorded orders end, what its units were doing is stopped (they are idle and ask for work), and
-- the engine starts the AI, which tells it every unit the team has (Recoil: an AI made in mid-game)
local function handover(n)
	puppet[HT] = nil
	Spring.Echo(string.format("[PUPPET-SEAT] f=%d team=%d held by %s", n, HT, (select(4, Spring.GetAIInfo(HT))) or "nobody"))
	for _, u in ipairs(Spring.GetTeamUnits(HT) or {}) do Spring.GiveOrderToUnit(u, CMD.STOP, {}, 0) end
	Spring.SendCommands(string.format("aicontrol %d %s %s", HT, HAI, HV))
	Spring.Echo(string.format("[PUPPET-HANDOVER] f=%d team=%d to %s %s", n, HT, HAI, HV))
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
	-- The cheat that commands both sides is on some frames after it is asked for (asked at 2, on at 28: runs/attacks/57d1_5b).
	-- Until then the engine drops every order to a side not our own without a word: both openings' builds, clicked at frame 5,
	-- were "given" and no extractor came. So the record waits for the cheat, and what is due by then is given at once
	if not commanding then
		commanding = Spring.IsGodModeEnabled()
		if not commanding then return end
		Spring.Echo(string.format("[PUPPET] commands both sides from f=%d", n))
	end
	-- The seat is freed first: the engine gives a team no second AI (`already an AI controlling this team`), and only one of
	-- the team may start one (`player 0 not allowed to use /aicontrol`). So the puppet joins the team, and watches again once
	-- ours is seated: a player is told only of the units its own side sees, and those born meanwhile are named then
	-- (`aictrl`: the host's own switch for who may start an AI, off for the puppet at first.) The game runs at its real speed
	-- meanwhile: a command takes a real moment to act, 40-90 frames at full headless speed and a few at this one
	if HO and n == HO - 900 then Spring.SendCommands("setminspeed 1", "setmaxspeed 1") end
	if HO and not boards then
		load_boards()
		for f in pairs(boards) do FIRST = math.min(FIRST or f, f) end
	end
	if HO and n == math.max(60, FIRST - 1800) then burn() end
	if HO and n < HO and boards[n] then
		set_position(n)
		set_at = n
		short_stores()
	end
	if HO and (n == HO - 60 or n == HO - 45) then short_stores() end
	-- missiles in store at the first board: the game's own `loadmissiles` is the only way in, and it gives every launcher on
	-- the map at least 5, the defender's interceptors too: said in the log, so such a fight is read with it
	for f, b in pairs(boards or {}) do
		if n == f + 30 and #b.loaded > 0 then
			Spring.SendLuaRulesMsg(DEV .. "loadmissiles")
			Spring.Echo(string.format("[PUPPET-LOADED] f=%d every launcher has 5 or more; the record's:", n))
			for _, w in ipairs(b.loaded) do Spring.Echo("[PUPPET-LOADED] " .. table.concat(w, " ")) end
		end
	end
	if #gifts > 0 then Spring.SendLuaRulesMsg(table.remove(gifts)) end
	if HO and n == HO - 20 then give_away() end
	if HO and n == HO - 31 then
		for _, a in ipairs(asked) do Spring.Echo("[PUPPET-SET] never came: " .. table.concat(a, " ")) end
		asked = {}
	end
	if HO and n == HO - 30 then
		position(n) -- before joining: one of a team is shown only what that team sees
		Spring.SendCommands("aictrl Puppet", "team " .. HT)
	end
	if HO and n == HO - 15 then Spring.SendCommands("aikill " .. HT) end
	if HO and (n == HO - 2 or n == HO - 31) then
		for t in pairs(stores) do
			Spring.Echo(string.format("[PUPPET-STORES] f=%d team=%d metal=%d/%d energy=%d/%d", n, t, Spring.GetTeamResources(t, "metal") or -1,
				stores[t].metal, Spring.GetTeamResources(t, "energy") or -1, stores[t].energy))
		end
	end
	-- Asked for once the seat is empty, and seated only when it is ours that sits there: at a set frame the null AI was still
	-- in it twice, was taken for ours, and nobody played (runs/attacks/57d1_s8, 18a2_s7)
	if HO and n >= HO and not back then
		local who = (select(4, Spring.GetAIInfo(HT)))
		if who == HAI and sat then
			back = true
			Spring.Echo(string.format("[PUPPET-SEATED] f=%d team=%d by %s", n, HT, who))
			Spring.SendCommands("spectator")
		elseif not who and not sat then
			sat = true
			handover(n)
		end
	end
	if back and not named and Spring.GetSpectatingState() then
		named = true
		for _, t in ipairs(P) do
			local us = Spring.GetTeamUnits(t) or {}
			for _, u in ipairs(us) do born(u, Spring.GetUnitDefID(u), t) end
		end
		Spring.Echo(string.format("[PUPPET] watching again from f=%d", n))
		Spring.SendCommands("setmaxspeed 1000", "setminspeed 1000")
	end
	-- until it watches again the attacker's units can't be seen, and an order to one reads as an order to the dead (72 lost,
	-- runs/attacks/57d1_f3): held, and given together right after
	if HO and n >= HO - 30 and not named then
		return
	end
	-- A unit the board asks for comes 40-90 frames later at full headless speed, and an order to it before that is lost: the
	-- attacker's Vehicle Plant never got its 944 standing Blitzes and stood empty from the first board on (18a2_7_d4). So
	-- the orders wait for the units, and no longer than 150 frames: one the engine never makes must not hold up the rest
	if #asked > 0 and set_at and n < set_at + 150 then return end
	while i <= #orders and tonumber(orders[i][1]) <= n do
		give(orders[i])
		i = i + 1
	end
	if named and n % 900 == 0 then position(n) end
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
