-- A simulated player that follows only the arrow, with a clock, XP, levels and events (forge_addontest::arrowplayer).
-- It plays the open guide on the stub world (stub_world.lua): it walks to the place the arrow leads to, does the
-- goal there (accept, work, hand in, vendor, flight, ...), and the quest rewards and kills pay XP, so the character
-- levels as it plays and the guide reacts as it does for a person (grey quests, level gates, new quests). Events
-- (a death, a detour away, an abandoned quest, a setting flipped, a level jump) come at set times.
--
-- ARROW.run(o) -> metrics. Options (o):
--   seconds   the clock limit of the run (default 3600)
--   level     stop at this level (default none)
--   dt        seconds a step of the clock takes (default 1)
--   speed     yards a second on foot (default 7; x1.6 at level 40 and up with o.mount)
--   events    { { at = seconds, kind = "die" | "wander" | "afk" | "abandon" | "set" | "recalibrate" | "level" | "xp" |
--             "call", ... } } (see EVENTS below)
--   known     flight masters the character knows from before (node ids), for a returning character
--   bound     the inn its Hearthstone is bound to from before (a SIM_TRAVEL inn, or its name)
--   runes     the Runes of Teleportation a mage carries (default 20); a Hearthstone is always in the bags
-- The way of every leg is the addon's own travel planner's (HopHopQuest.Nav, see travelLeg): the player rides what it leads.
--   snapAt    take m.snap (the state, as m.final) when the character reaches this level
--   arrowLog  keep every change of the arrow in m.arrowLog (the bench's trace, docs/BENCH.md)
-- The metrics are in `m` below: time, XP, yards, the arrow's reversals, stuck states, rule breaks, CPU and memory.
local E, w, C = HopHopQuest.Engine, stub.world, HopHopQuest.Compat
local LV = HopHopQuest.Levels
local FRAMES = HopHopQuest.MapFrames.era

ARROW = ARROW or {}

-- The most arrow changes `o.arrowLog` keeps (m.arrowLog).
ARROW_LOG_CAP = 5000

-- The costs are the priors of Forge's time model (docs/forge/model.md, rust/crates/forge-sim/src/params.rs), so the
-- simulated hours read on the same ruler as the guides' model hours: a kill takes 11 s at level 1 to 30 s at level 60
-- for a mob of the character's level (10% more for each level above, 5% less for each below, never under half), plus
-- the walk to the next mob and 4.3% extra pulls; a talk 6 s, an object 8 s, a training stop 60 s. Walking is the
-- straight line times DETOUR at 7 yards a second (1.6 times that mounted, from level 40). Grinding at a level step
-- kills mobs of the character's level at GRIND_EFF of that rate. An item from mobs needs 1 / 0.6 kills (no drop
-- chances are known here).
local COST = {
	killSec1 = 11, killSec60 = 30, killUp = 0.1, killDown = 0.05, extraKill = 0.043, gap = 10,
	talk = 6, interact = 8, train = 60, vendor = 25, drop = 0.6,
}
local WORK = { kill = true, collect = true, use = true, interact = true, talk = true } -- the quest work a goal can be
local ACT = { accept = COST.talk, turnin = COST.talk, vendor = COST.vendor, train = COST.train, sethome = COST.talk, getfp = COST.talk } -- a stop
local DETOUR, GRIND_EFF = 1.3, 0.7
local DEATHSKIP_SECONDS = 60 -- release, the Spirit Healer's wait and the stone's cast: what a deathskip costs instead of the walk

-- Seconds of one kill of a level-M mob at character level L.
local function killSecs(L, M)
	local base = COST.killSec1 + (COST.killSec60 - COST.killSec1) * (math.max(1, L) - 1) / 59
	local d = (M or L) - L
	local f = d >= 0 and (1 + COST.killUp * d) or math.max(0.5, 1 + COST.killDown * d)
	return base * f + COST.gap / 7
end
-- The buckets of the clock (m.buckets), by what the player does in that second:
--   walk.<purpose>  on foot to the arrow's goal; purpose is accept, work, turnin, service (vendor, trainer, inn, flight
--                   master), travel (goto, fly, hearth, enter) or other
--   flight          on a flight path; hearth: the Hearthstone's cast and loading; boat: a boat, zeppelin or airship
--                   with its wait; jump: another continent the travel data has no ride for; deathskip: a deathskip
--   wait.hearth     waiting for the Hearthstone's cooldown at a hearth step
--   talk.accept, talk.turnin   at the quest's NPC
--   work            kills, loot and uses of quest work; work.slow: the extra time of a quest of the slow list
--   gate            grinding at a level step until the level is there
--   wait            no arrow and nothing open: grinding until a level or a quest turns up
--   service.<t>     the act at a vendor, trainer, inn or flight master; travel.act: the act of a travel goal
--   event.<kind>    the scenario's events (a death's run back, a detour, time away)
--   engine          the rest: ticks while the arrow has no place, check-offs, answers
local SERVICE = { vendor = true, train = true, sethome = true, getfp = true, buy = true }
local TRAVEL = { ["goto"] = true, fly = true, hearth = true, enter = true, die = true, explore = true }
local function purposeOf(t)
	if t == "accept" or t == "turnin" then return t end
	if WORK[t] or t == "level" then return "work" end
	if SERVICE[t] then return "service" end
	if TRAVEL[t] then return "travel" end
	return "other"
end
local BACK_NEAR, BACK_AWAY = 100, 600 -- a leg goes back: to within this of a place done before and left by that much
local KIND = { kill = "monster", collect = "item", interact = "object", talk = "monster" }

-- The full reward of a quest of level `lv`: a share of the level's XP, more for a low level (the client's tables are
-- not here). The same in every run, so a difference between runs is the route's.
local function reward(lv)
	lv = math.max(1, math.min(lv or w.level, LV.MAX_LEVEL - 1))
	return math.floor((LV.LEVEL_XP[lv] or 1000) * math.max(0.06, 0.2 - 0.0066 * lv))
end
ARROW.reward = reward

local function hypot(a, b) return (a * a + b * b) ^ 0.5 end
local speed0 -- set in run: the yards a second on foot now

function ARROW.run(o)
	local dt, limit = o.dt or 1, o.seconds or 3600
	-- The open trainer's list, as the client gives it (GetNumTrainerServices, GetTrainerServiceInfo). The arrow player
	-- trains all a trainer has at a visit, so the list holds nothing new to learn: a class trainer's visit counts for the
	-- level (Engine.lua, Own.trainerChecked), as it does in the game. A stub that has a list keeps it.
	if not GetNumTrainerServices then
		function GetNumTrainerServices() return 0 end
		function GetTrainerServiceInfo() return nil end
	end
	-- The client's cooldowns, which the travel planner reads (Nav/Travel.lua hearthWait, Nav/Transit.lua cooldown): a
	-- cast of the Hearthstone or a travel spell starts one, as the game's does. `cool` is { [id] = { start, duration } }
	-- in the client's clock (GetTime), items and spells apart. A stub that has these keeps them.
	local cool = { item = {}, spell = {} }
	if not GetItemCooldown then
		function GetItemCooldown(id)
			local c = cool.item[id]
			if c then return c[1], c[2], 1 end
			return 0, 0, 1
		end
	end
	if not GetSpellCooldown then
		function GetSpellCooldown(id)
			local c = cool.spell[id]
			if c then return c[1], c[2], 1 end
			return 0, 0, 1
		end
	end
	if not GetSpellBaseCooldown then
		function GetSpellBaseCooldown(id) return (SIM_TRAVEL.COOLDOWN[id] or 0) * 1000, 0 end
	end
	if not GetItemSpell then
		function GetItemSpell(id) if id == SIM_TRAVEL.HEARTHSTONE then return "Hearthstone", SIM_TRAVEL.HEARTHSTONE_SPELL end end
	end
	-- The travel data, and the frames of the maps the era frames do not hold (Forever's zones), so the player can stand
	-- and walk there.
	SIM_TRAVEL.load(TRAVEL_DATA_FILE)
	-- Experiments switched from the environment: SIM_BIND_BACK=1 (bindBack below).
	if o.bindBack == nil and os and os.getenv then o.bindBack = os.getenv("SIM_BIND_BACK") == "1" end
	if o.npcVisit == nil and os and os.getenv then o.npcVisit = os.getenv("SIM_NPC_VISIT") ~= "0" end
	if o.campModel == nil and os and os.getenv then o.campModel = os.getenv("SIM_CAMP_MODEL") ~= "0" end
	for id, fr in pairs(SIM_TRAVEL.zones()) do
		if not w.maps[id] then w.addMap(id, fr) end
	end
	local now, yards = 0, 0
	local m = {
		xp = 0, kills = 0, level0 = w.level, guideSecs = {}, quests = {}, questLevels = {}, levelAt = {}, handins = 0, stuck = nil, breaks = {}, reversals = 0, arrows = 0,
		cpuMax = 0, cpu = 0, ticks = 0, jumps = 0, work = 0, idle = 0, events = {}, trace = {}, left = nil,
		-- Where the time went: every second of the clock is in exactly one bucket (BUCKETS below), so they add up to
		-- `seconds`. `back` is an overlay, not a bucket: the walking seconds of legs that go back to a place the player
		-- did a goal at and then left (more than BACK_AWAY yards away), within BACK_NEAR yards of it.
		buckets = {}, back = 0, backLegs = 0, legs = 0,
		arrowLog = {},
	}
	local qlvl, qxp, objs, kinds, preOf, handAt = {}, {}, {}, {}, {}, {}
	local G
	local function trace(s)
		local t = m.trace
		t[#t + 1] = ("%d %s"):format(now, s)
		if #t > (TRACE_CAP or 60) then table.remove(t, 1) end
	end

	-- What the open guide tells about its quests: objectives for the log, the level and the prerequisites.
	-- The open guide's goals with a place, in cells of PASS_CELL yards, for the passes (m.passes below).
	-- SIM_PASS_NEAR=<yards> measures the passes at another distance.
	local PASS_NEAR, PASS_CELL = tonumber(os and os.getenv and os.getenv("SIM_PASS_NEAR") or "") or 50, 100
	local PASS_SPAN = math.ceil(PASS_NEAR / PASS_CELL)
	-- SIM_SLOW_FACTOR=<n>: what a slow quest costs, in times its work (3 by default, an assumption: docs/SIM-TIME.md).
	local SLOW_TIMES = tonumber(os and os.getenv and os.getenv("SIM_SLOW_FACTOR") or "") or SLOW_FACTOR or 3
	local cells = {}
	local atNpc = {} -- npc -> { { step, goal index, goal }, ... }: the open guide's accepts and hand-ins at that NPC
	local function cellKey(c, a, b) return c .. ":" .. math.floor(a / PASS_CELL) .. ":" .. math.floor(b / PASS_CELL) end
	local function learn(g)
		if G == g then return end
		G = g
		cells, atNpc = {}, {}
		for si, st in ipairs(g.steps) do
			for gi, goal in ipairs(st.goals) do
				if goal.quest and goal.npc and (goal.t == "accept" or goal.t == "turnin") then
					atNpc[goal.npc] = atNpc[goal.npc] or {}
					table.insert(atNpc[goal.npc], { si, gi, goal })
				end
				if goal.quest and goal.map and goal.x and (goal.t == "accept" or goal.t == "turnin" or WORK[goal.t]) then
					local c, a, b = C.MapToWorld(goal.map, goal.x, goal.y, goal.f)
					if c then
						local k = cellKey(c, a, b)
						cells[k] = cells[k] or {}
						table.insert(cells[k], { si, gi, c, a, b, goal })
					end
				end
			end
		end
		for _, s in ipairs(g.steps) do
			for _, goal in ipairs(s.goals) do
				local q = goal.quest
				if q then
					if goal.qlvl then qlvl[q] = tonumber(goal.qlvl) end
					if goal.t == "accept" then preOf[q] = preOf[q] or goal end
					if goal.t == "turnin" and goal.map and goal.x then
						local c, a, b = C.MapToWorld(goal.map, goal.x, goal.y, goal.f)
						if c then handAt[q] = { c, a, b } end
					end
					if goal.oi then
						objs[q] = objs[q] or {}
						objs[q][goal.oi] = math.max(objs[q][goal.oi] or 1, goal.count or 1)
						kinds[q] = kinds[q] or {}
						kinds[q][goal.oi] = kinds[q][goal.oi] or KIND[goal.t]
					end
				end
			end
		end
	end
	local function objectivesFor(q)
		local list, n = {}, 0
		for i in pairs(objs[q] or {}) do if i > n then n = i end end
		for i = 1, n do list[i] = { required = objs[q][i] or 1, type = kinds[q][i] or "event" } end
		return list
	end
	-- A quest taken in an earlier guide that did not write its objective lines has fewer lines in the log than the game
	-- gives it: the lines a later guide writes are added when that guide opens (as the game had them all along).
	local function fillLog()
		local grew = false
		for q, e in pairs(w.log) do
			local want = objectivesFor(q)
			for i = #e.objectives + 1, #want do
				e.objectives[i] = { text = "Objective " .. i, type = want[i].type, numRequired = want[i].required, numFulfilled = 0, finished = false }
				grew = true
			end
		end
		if grew then stub.fire("QUEST_LOG_UPDATE") end
	end

	-- XP: it levels the character as the client does, and the clock of the rate counts it.
	local function gain(n)
		n = math.floor(n)
		if n <= 0 then return end
		m.xp = m.xp + n
		local xp = w.xp + n
		while xp >= w.xpMax and w.level < LV.MAX_LEVEL do
			xp = xp - w.xpMax
			w.setLevel(w.level + 1)
			w.xpMax = LV.LEVEL_XP[w.level] or w.xpMax
			m.levelAt[w.level] = math.floor(now)
			trace("level " .. w.level)
		end
		w.setXP(xp)
	end
	local function mobXp(lv, count)
		return LV.MobXP(w.level, lv or w.level, false) * count
	end

	-- Where the player stands, in world yards (c, a, b as Compat.MapToWorld gives them).
	local pc, pa, pb
	local function here()
		local c, a, b = C.GetPlayerWorldPosition()
		if c then pc, pa, pb = c, a, b end
		return pc, pa, pb
	end
	-- A map's frame: the era frames, the travel data's (Forever's zones), else a frame of its own (a zone no shipped
	-- data places in the world: Forever's Shen'dralas, Mount Hyjal): SIZE yards wide, alone on a continent of its own,
	-- so its goals are walked at a plausible scale and reaching it is a ride (m.ownFrames counts them).
	local OWN_SIZE = { 3000, 2000 }
	local own = {}
	local function frameOf(map)
		local fr = map and (FRAMES[map] or SIM_TRAVEL.zones()[map] or own[map])
		if fr or not map then return fr end
		fr = { name = "Map " .. map, c = 9000 + map, top = 0, bottom = -OWN_SIZE[2], left = 0, right = -OWN_SIZE[1] }
		own[map] = fr
		w.addMap(map, fr)
		m.ownFrames = (m.ownFrames or 0) + 1
		return fr
	end
	local function put(map, a, b)
		local fr = frameOf(map)
		if not fr then return end
		local x = (b - fr.left) / (fr.right - fr.left) * 100
		local y = (a - fr.top) / (fr.bottom - fr.top) * 100
		w.moveTo(map, x, y)
		pa, pb = a, b
	end
	-- The places goals were done at, for the overlay of legs that go back (m.back): each is { continent, a, b, left },
	-- left once an arrival BACK_AWAY yards from it came after it.
	local places, legBack, legPurpose, legWalk = {}, false, "other", 0
	-- The walking seconds of legs by how long each leg's walk took (m.legHist, m.backHist: "<1m", "1-3m", "3-6m", "6m+").
	local function closeLeg()
		if legWalk > 0 then
			local k = legWalk < 60 and "<1m" or legWalk < 180 and "1-3m" or legWalk < 360 and "3-6m" or "6m+"
			m.legHist = m.legHist or {}
			m.legHist[k] = (m.legHist[k] or 0) + legWalk
			if legBack then
				m.backHist = m.backHist or {}
				m.backHist[k] = (m.backHist[k] or 0) + legWalk
			end
		end
		legWalk = 0
	end
	-- Passes: the player walks within PASS_NEAR yards of a goal it could do then (an accept it may take, work of a
	-- quest in the log, a hand-in of a finished one) and goes BACK_AWAY yards away with it still not done (m.passes).
	-- When the player later comes back for it, the walk of that leg counts in m.passBack: time a pass cost, at most.
	local passed = {} -- "guide|step:goal" -> { c, a, b, left, goal }
	-- The prerequisites an accept needs, as the guide writes them.
	local function preMet(goal)
		if type(goal.preAll) == "table" then
			for _, p in ipairs(goal.preAll) do if not w.completed[p] then return false end end
		end
		if type(goal.pre) == "table" and #goal.pre > 0 then
			for _, p in ipairs(goal.pre) do if w.completed[p] then return true end end
			return false
		end
		return true
	end
	local function doable(goal)
		local q, l = goal.quest, w.log[goal.quest]
		if goal.t == "accept" then return not l and not w.completed[q] and preMet(goal) end
		if not l then return false end
		if goal.t == "turnin" then
			for _, ob in ipairs(l.objectives) do if not ob.finished then return false end end
			return true
		end
		local ob = goal.oi and l.objectives[goal.oi]
		return ob ~= nil and not ob.finished
	end
	-- A step the player looked at (Next or Prev) can hold an accept the giver does not offer yet: its prerequisite is
	-- handed in on a step that is still ahead. The player talks to the giver and gets no offer, so nothing is accepted and
	-- the goal stays open (m.notOffered). On the live step the same accept is the guide's own fault: act() records it.
	local function notOffered(goal, si)
		if goal.t ~= "accept" or preMet(goal) or si == E.GetLiveStep() then return false end
		m.notOffered = (m.notOffered or 0) + 1
		trace(("not offered: accept %s on the looked-at step %s (its prerequisite is not handed in)"):format(tostring(goal.quest), tostring(si)))
		return true
	end
	local function bump(t, k, v)
		m[t] = m[t] or {}
		m[t][k] = (m[t][k] or 0) + (v or 1)
	end
	local function notePasses(gid, targetKey)
		if not pa then return end
		local views = {}
		for da = -PASS_SPAN, PASS_SPAN do
			for db = -PASS_SPAN, PASS_SPAN do
				for _, e in ipairs(cells[cellKey(pc, pa + da * PASS_CELL, pb + db * PASS_CELL)] or {}) do
					local key = e[1] .. ":" .. e[2]
					local id = gid .. "|" .. key
					if key ~= targetKey and not passed[id] and hypot(e[4] - pa, e[5] - pb) <= PASS_NEAR and doable(e[6]) then
						views[e[1]] = views[e[1]] or E.GetStepView(e[1])
						local vg = views[e[1]] and views[e[1]].goals[e[2]]
						local st = vg and vg.status
						if vg and not vg.unavailable and st ~= "done" and st ~= "skipped" and st ~= "na" and not vg.optional then
							passed[id] = { e[3], e[4], e[5], false, e[6] }
						end
					end
				end
			end
		end
	end
	-- A goal passed and then done before the player went far is no pass; one still open when the player is BACK_AWAY
	-- yards from it is.
	local function settlePasses(a, b)
		for id, p in pairs(passed) do
			if not p[4] then
				if not doable(p[5]) then
					passed[id] = nil
				elseif p[1] ~= pc or hypot(a - p[2], b - p[3]) > BACK_AWAY then
					p[4] = true
					m.passes = (m.passes or 0) + 1
					trace(("passed %s %s q%s"):format(id, tostring(p[5].t), tostring(p[5].quest)))
					bump("passesBy", p[5].t == "accept" and "accept" or p[5].t == "turnin" and "turnin" or "work")
				end
			end
		end
	end
	-- A goal the player is at now: if it was passed and left, the leg that came back for it is the pass's cost.
	local function passReturn(id, t)
		local p = passed[id]
		if not p then return end
		passed[id] = nil
		if not p[4] then return end
		local k = t == "accept" and "accept" or t == "turnin" and "turnin" or "work"
		m.passBack = (m.passBack or 0) + legWalk
		m.passBackLegs = (m.passBackLegs or 0) + 1
		bump("passBackBy", k, legWalk)
	end
	-- On a new guide: the passes left in the old one that the player never came back for.
	local function dropPasses()
		for _, p in pairs(passed) do
			if p[4] then m.passedNever = (m.passedNever or 0) + 1 end
		end
		passed = {}
	end
	local function arrivedAt(a, b)
		for _, p in ipairs(places) do
			if not p[4] and p[1] == pc and hypot(a - p[2], b - p[3]) > BACK_AWAY then p[4] = true end
		end
		places[#places + 1] = { pc, a, b, false }
		if #places > 400 then table.remove(places, 1) end
		settlePasses(a, b)
	end
	local function goesBack(c, a, b)
		for _, p in ipairs(places) do
			if p[4] and p[1] == c and hypot(a - p[2], b - p[3]) <= BACK_NEAR then return true end
		end
		return false
	end
	local function tick(secs, bucket)
		local b = bucket or "engine"
		m.buckets[b] = (m.buckets[b] or 0) + secs
		-- The seconds of each guide: the guide open while the second passes (a guide's pick is judged by its own).
		local g = E.GetGuide()
		if g then m.guideSecs[g.id] = (m.guideSecs[g.id] or 0) + secs end
		local t0 = os.clock()
		stub.advance(secs)
		local used = os.clock() - t0
		m.cpu, m.ticks = m.cpu + used, m.ticks + 1
		if used > m.cpuMax then m.cpuMax = used end
		now = now + secs
		-- An observer of every tick (realworld.rs samples the scenario kit's frames): the clock and what the second was.
		if ARROW.onTick then ARROW.onTick(now, b) end
	end
	-- The kill XP of the work being done (act): it comes kill by kill as the work's seconds pass, not all as it starts,
	-- so a run cut while the player still works (o.seconds) counts only the kills done by then (the rest is m.xpCut).
	local owed
	local function spend(secs, kind, bucket)
		m[kind or "work"] = m[kind or "work"] + secs
		local x, paid = owed or 0, 0
		owed = nil
		local left = secs
		while left > 0 do
			local s = math.min(left, 5)
			tick(s, bucket or kind)
			left = left - s
			local due = secs > 0 and math.floor(x * (secs - left) / secs) - paid or 0
			if due > 0 and now <= limit then gain(due) paid = paid + due end
		end
		if now <= limit and x > paid then gain(x - paid) paid = x end
		if x > paid then m.xpCut = (m.xpCut or 0) + x - paid end
	end

	-- The Hearthstone, the travel spells and the flight paths the character has, as the travel planner reads them: the
	-- bags, the spell book, the bind location and the flight masters learned (HopHopQuest.CharState().flags.taxi).
	local bound, known = type(o.bound) == "string" and SIM_TRAVEL.inn(o.bound) or o.bound, {}
	for _, id in ipairs(o.known or {}) do known[id] = true end
	local HEARTH, RUNE = SIM_TRAVEL.HEARTHSTONE, 17031
	local seen = false
	local function syncTravel()
		w.items[HEARTH] = 1
		w.bindLocation = bound and bound.names and bound.names[1] or ""
		for _, id in ipairs(SIM_TRAVEL.book(w.className or w.class, w.faction, w.level)) do
			w.spells[id] = true
			if SIM_TRAVEL.CITY_TELEPORTS[w.faction] and id ~= 18960 and (w.items[RUNE] or 0) < 1 then w.items[RUNE] = o.runes or 20 end
		end
		local flags = HopHopQuest.CharState().flags
		flags.taxi = flags.taxi or {}
		for id in pairs(known) do flags.taxi[id] = true end
		if not seen then
			seen = true
			flags.taxiSeen = flags.taxiSeen or {}
			for c in pairs(SIM_TRAVEL.continents()) do flags.taxiSeen[c] = true end
		end
		if o.mount and w.level >= 40 then w.skills[762] = w.skills[762] or { name = "Riding", rank = 75, maxRank = 75 } end
	end
	-- The seconds until a cooldown the client holds is over (0: ready).
	local function cooling(kind, id)
		local c = cool[kind][id]
		return c and math.max(0, c[1] + c[2] - stub.now) or 0
	end
	local function startCooldown(kind, id)
		local secs = SIM_TRAVEL.COOLDOWN[id]
		if secs then cool[kind][id] = { stub.now, secs } end
	end
	local landed
	-- Where the player stands once a ride ends at `pt` (a point of a leg: c, wx, wy and, where the data places it, the
	-- map and its x and y), and the game gives control back.
	local function stand(pt)
		if pt.map and pt.x and pt.f ~= "e" then
			w.moveTo(pt.map, pt.x, pt.y)
			pa, pb = pt.wx, pt.wy
		elseif pt.map then
			put(pt.map, pt.wx, pt.wy)
		else
			m.unplaced = (m.unplaced or 0) + 1
			put(w.map, pt.wx, pt.wy)
		end
		pc = pt.c
	end
	-- A flight the guide writes (`fly <place>`): the player learns the flight master it stands at and the one it flies
	-- to, so the planner may fly them on the next leg (the planner, not the guide, picks the ride).
	local function fly(goal)
		local c, a, b = here()
		local from = SIM_TRAVEL.nodeNear(c, a, b, w.faction)
		if from then known[from.id] = true end
		if goal.node then known[goal.node] = true end
		return from ~= nil
	end
	-- A hearth step: the Hearthstone takes the player to the inn it is bound at, after the cooldown if it is not ready.
	-- False when no inn is known: done as before, in place.
	local function hearth(goal)
		local inn = bound or SIM_TRAVEL.inn(goal.location, goal.area)
		if not inn then
			m.hearthsMissed = (m.hearthsMissed or 0) + 1
			return false
		end
		local wait = cooling("item", HEARTH)
		if wait > 0 then spend(wait, "idle", "wait.hearth") end
		spend(10 + 5, "work", "hearth")
		startCooldown("item", HEARTH)
		w.moveTo(inn.map, inn.x, inn.y)
		pc, pa, pb = inn.c, inn.wx, inn.wy
		m.hearths = (m.hearths or 0) + 1
		return true
	end


	-- The camp the player works in (addon/HopHopQuest/Core/Course/CampModel.lua): the spawns of the goal's spots near the player, less the
	-- same mobs killed there in the last respawn time. A small camp costs more walk a kill. -> the seconds of `kills`
	-- kills of `each` seconds in a typical camp; m.campWait sums the seconds that small camps add. A goal with no spots
	-- costs `each` a kill. Option campModel = false (SIM_CAMP_MODEL=0): every camp is typical, as before.
	local campKills = {}
	local function mobsOf(goal)
		local f = goal.fromNpcs and goal.fromNpcs[1]
		return goal.t == "kill" and goal.npc or f and (f.npc or f) or goal.item or goal.quest
	end
	local function campPrice(goal, kills, each)
		local spots = o.campModel ~= false and kills > 0 and goal.map and goal.spots
		local c, x, y = here()
		if not (spots and c) then return kills * each end
		local list = {}
		for _, s in ipairs(spots) do
			local sc, a, b = C.MapToWorld(goal.map, s.x, s.y)
			if sc == c then list[#list + 1] = { wx = a, wy = b, r = s.r, n = s.n } end
		end
		local n, recent, mobs = CAMP_MODEL.size(list, x, y), 0, mobsOf(goal)
		for _, k in ipairs(campKills) do
			if k.mobs == mobs and k.c == c and now - k.t < CAMP_MODEL.respawn and hypot(k.x - x, k.y - y) <= CAMP_MODEL.cluster then recent = recent + k.k end
		end
		local secs = CAMP_MODEL.seconds(kills, n, recent, each, DETOUR / speed0())
		if secs > kills * each then trace(("camp of %d spawns (%d killed lately): %d kills cost %.0f s more"):format(n, recent, kills, secs - kills * each)) end
		campKills[#campKills + 1] = { t = now, c = c, x = x, y = y, k = kills, mobs = mobs }
		m.campWait = (m.campWait or 0) + secs - kills * each
		return secs
	end

	-- Items in the bags count for every quest in the log that collects them, as the game's quest log counts them: a
	-- collect of the loaded guide names the item, its quest and objective line. Without this a shared item (the
	-- Blasted Lands bloodmages' parts, five quests) filled only the line the arrow led to, and the other quests read
	-- unready until the hand-in finished them.
	local function creditItem(item)
		local g = E.GetGuide()
		local have = w.items[item] or 0
		for _, step in ipairs(g and g.steps or {}) do
			for _, c in ipairs(step.goals) do
				local entry = c.t == "collect" and c.item == item and c.quest and c.oi and w.log[c.quest]
				local o = entry and entry.objectives[c.oi]
				if o and not o.finished then w.progress(c.quest, c.oi, math.min(have, o.numRequired)) end
			end
		end
	end

	-- What a goal does where it is. -> seconds of work, and the bucket they go to. Accepting, handing in and the field work are played here (they
	-- carry the clock, the XP and the checks); the rest is the simulated player's own act (tests/lua/simulate.lua).
	-- `view` is the goal as the step's view gives it (the NPC the engine picked), `i` its step.
	local function act(goal, view, i)
		local t, q = goal.t, goal.quest
		local secs = ACT[t] or 2
		local bucket = SERVICE[t] and ("service." .. t) or TRAVEL[t] and "travel.act" or "engine"
		-- A flight or a hearth moves the player (its time is spent there), then the goal is done in place as before.
		if t == "fly" then fly(goal) end
		if t == "hearth" and hearth(goal) then secs, bucket = 0, "hearth" end
		if t == "sethome" then bound = SIM_TRAVEL.inn(goal.location, goal.area) or bound end
		if t == "getfp" and goal.node then known[goal.node] = true end
		if t == "accept" then
			bucket = "talk.accept"
			if not preMet(goal) then
				local g = E.GetGuide()
				m.breaks[#m.breaks + 1] = ("t=%d accept %s with its prerequisites not handed in (guide %s step %s, all of %s, any of %s)"):format(now, tostring(q), tostring(g and g.id), tostring(E.GetStepIndex()), table.concat(goal.preAll or {}, ","), table.concat(goal.pre or {}, ","))
				for _, list in ipairs({ goal.preAll or {}, goal.pre or {} }) do
					for _, p in ipairs(list) do m.breaks[#m.breaks] = m.breaks[#m.breaks] .. (" [%s: %s]"):format(p, w.completed[p] and "done" or w.log[p] and "in the log" or "never taken") end
				end
			end
			if not w.log[q] and not w.completed[q] then w.accept(q, objectivesFor(q), goal.subject) end
		elseif t == "turnin" then
			bucket = "talk.turnin"
			-- A quest that is offered and taken back in one talk was never in the log.
			if not w.completed[q] then
				local xp = math.floor(reward(qlvl[q] or w.level) * LV.Share(w.level, qlvl[q] or w.level))
				-- A hand-in the game would refuse (a line still open) is counted: the sim finishes the quest anyway, so a
				-- route that reaches the NPC early is not charged for the work it skipped.
				if w.log[q] and not C_QuestLog.ReadyForTurnIn(q) then
					m.forcedTurnins = (m.forcedTurnins or 0) + 1
					m.forced = m.forced or {}
					m.forced[#m.forced + 1] = q
				end
				if w.log[q] then w.finish(q) end
				w.turnIn(q, xp)
				m.handins = m.handins + 1
				m.quests[#m.quests + 1] = q
				m.questLevels[#m.quests] = w.level
				gain(xp)
			end
		elseif t == "level" then
			-- A hold until a level: the player grinds kills at their own level until it is there.
			local want = tonumber((goal.subject or ""):match("%d+")) or (w.level + 1)
			bucket = "gate"
			while w.level < want and now < limit do
				spend(killSecs(w.level, w.level) / GRIND_EFF, "work", "gate")
				gain(mobXp(w.level, 1))
				m.kills = m.kills + 1
			end
		elseif WORK[t] and (not q or w.log[q]) then
			-- Kills and loot: the work takes time and pays kill XP; the quest's line (or the bags) fill.
			local n = goal.count or 1
			local mobLv = qlvl[q] or w.level
			local fromMobs = t == "kill" or (t == "collect" and goal.fromKind ~= "object")
			local kills = t == "collect" and fromMobs and math.ceil(n / COST.drop) or t == "kill" and n or 0
			secs = fromMobs and campPrice(goal, kills, (1 + COST.extraKill) * killSecs(w.level, tonumber(goal.lvl) or mobLv)) or n * (t == "talk" and COST.talk or COST.interact)
			bucket = "work"
			-- A quest of the slow list pays its price here too: slow respawns and rare drops cost a multiple of the time.
			local List = HopHopQuest.SlowQuestList
			local why = q and List and List.Slow(q)
			if why == "slow-respawn" or why == "low-drop" then spend(secs * (SLOW_TIMES - 1), "work", "work.slow") end
			m.kills = m.kills + kills
			owed = (owed or 0) + mobXp(tonumber(goal.lvl) or mobLv, kills)
			if goal.item and t == "collect" then w.addItem(goal.item, n); creditItem(goal.item) end
			if q then
				if goal.oi and w.log[q].objectives[goal.oi] then w.progress(q, goal.oi, w.log[q].objectives[goal.oi].numRequired) else w.finish(q) end
			end
		else
			SIM_ACT(i, view or { index = 0, t = t, quest = q, npc = goal.npc, subject = goal.location or goal.subject }, goal)
		end
		return secs, bucket
	end

	-- Flights, boats, zeppelins, the Hearthstone, class teleports: the arrow leads to a place, and the way there is the
	-- travel planner's (HopHopQuest.Nav, Nav/Travel.lua), the planner of the game: the same legs, seconds and choices, from
	-- the character's own bags, spell book, cooldowns, bind location and flight paths (syncTravel above). A ride moves
	-- the player at once, its time spent; the walk on to the arrow's place is the loop's.
	-- The game gives the player control again after a flight, a boat or zeppelin ride, a jump, a teleport or a hearth:
	-- PLAYER_CONTROL_GAINED, on which the Engine picks the goals' places again from where the player stands (Engine.lua,
	-- contextGen). SIM_NO_LANDING=1: not fired, as before.
	landed = function()
		if os and os.getenv and os.getenv("SIM_NO_LANDING") == "1" then return end
		m.landings = (m.landings or 0) + 1
		stub.fire("PLAYER_CONTROL_GAINED")
	end
	local RIDES = { fly = "flight", boat = "boat", zeppelin = "boat", airship = "boat", tram = "boat", portal = "boat", hearth = "hearth", teleport = "hearth" }
	-- The planner's route to the place (c, a, b) the arrow leads to, or nil when the planner holds none for it.
	local function plannedRoute(c, a, b)
		local N = HopHopQuest.Nav
		if not (N and N.travel and N.GetTarget) then return nil end
		syncTravel()
		N.travel.Replan()
		local t = N.GetTarget()
		local tc, ta, tb = C.MapToWorld(t and t.map, t and t.x, t and t.y, t and t.f)
		if not (tc == c and hypot(ta - a, tb - b) < 30) then
			m.planMissed = (m.planMissed or 0) + 1
			return nil
		end
		return N.GetRoute()
	end
	local function travelLeg(c, a, b)
		local legs, ci = plannedRoute(c, a, b)
		if not legs then return end
		local last = 0
		for i = ci or 1, #legs do
			if RIDES[legs[i].kind] then last = i end
		end
		for i = ci or 1, last do
			local l = legs[i]
			local bucket = RIDES[l.kind]
			if not bucket then
				-- The walk to a ride (and a lift's): on foot at its price.
				yards = yards + l.seconds * speed0() / 1.25
				spend(l.seconds, "work", "walk." .. legPurpose)
			else
				if l.kind == "hearth" then
					startCooldown("item", HEARTH)
					m.hearths = (m.hearths or 0) + 1
				elseif l.kind == "teleport" then
					startCooldown("spell", l.spell)
					m.teleports = (m.teleports or 0) + 1
					bump("teleportsBy", tostring(l.spell))
				elseif l.kind == "fly" then
					local from = l.stops and l.stops[1]
					if from and (from.id or from.node) then known[from.id or from.node] = true end
					m.flights = (m.flights or 0) + 1
				else
					m.rides = (m.rides or 0) + 1
				end
				spend(l.seconds, "work", bucket)
				m.rideLegs = (m.rideLegs or 0) + 1
				trace(("%s: %s"):format(l.kind, tostring(l.label)))
				stand(l.to)
				landed()
			end
		end
	end

	local function jump(c, a, b, map)
		m.jumps = m.jumps + 1
		-- No way the planner holds (a zone the travel data does not join): a time that goes with the distance.
		spend(60 + math.min(240, (pa and hypot(a - pa, b - pb) or 2000) / 25), "work", "jump")
		trace(("jump to map %s (frame %s) zone before %s"):format(tostring(map), tostring(FRAMES[map] ~= nil), tostring(w.zone)))
		put(map, a, b)
		landed()
		pc = c
	end

	speed0 = function() return (o.speed or 7) * ((o.mount and w.level >= 40) and 1.6 or 1) end

	-- The events.
	local events = o.events or {}
	table.sort(events, function(x, y) return x.at < y.at end)
	local nextEvent = 1
	local EVENTS = {}
	local looked = false -- the player looked at another step (next, prev): the arrow's change is theirs, not a reversal
	function EVENTS.die(ev)
		-- Killed: a ghost at the graveyard `yards` away, runs back to the corpse, lives again. The arrow is the corpse's.
		local cx, ca, cb = here()
		local map = w.map
		DEAD = true
		stub.fire("PLAYER_DEAD")
		local gy = ev.yards or 700
		local angle = (ev.angle or 0.7)
		put(map, ca + math.sin(angle) * gy, cb + math.cos(angle) * gy)
		tick(2, "event.die")
		local left = gy
		while left > 0 do
			local s = math.min(left, speed0() * 2)
			left = left - s
			put(map, pa - math.sin(angle) * s, pb - math.cos(angle) * s)
			yards = yards + s
			tick(2, "event.die")
		end
		put(map, ca, cb)
		DEAD = false
		stub.fire("PLAYER_UNGHOST")
		stub.fire("PLAYER_ALIVE")
		tick(1, "event.die")
		m.deaths = (m.deaths or 0) + 1
	end
	function EVENTS.wander(ev)
		-- Off the route for a while (the auction house, a fishing spot, a friend): `yards` away and back.
		local map = w.map
		local _, ca, cb = here()
		local gy = ev.yards or 600
		local angle = ev.angle or 2
		local left = gy
		while left > 0 do
			local s = math.min(left, speed0() * 2)
			left = left - s
			put(map, pa + math.sin(angle) * s, pb + math.cos(angle) * s)
			yards = yards + s
			tick(2, "event.wander")
		end
		spend(ev.secs or 60, "idle", "event.wander")
		left = gy
		while left > 0 do
			local s = math.min(left, speed0() * 2)
			left = left - s
			put(map, pa - math.sin(angle) * s, pb - math.cos(angle) * s)
			yards = yards + s
			tick(2, "event.wander")
		end
	end
	function EVENTS.shift(ev)
		-- The player starts somewhere else in the zone: moved, not walked.
		local map = w.map
		here()
		put(map, pa + math.sin(ev.angle or 1) * (ev.yards or 300), pb + math.cos(ev.angle or 1) * (ev.yards or 300))
		tick(1, "event.other")
	end
	function EVENTS.afk(ev) spend(ev.secs or 300, "idle", "event.afk") end
	function EVENTS.abandon(ev)
		-- The quest in the log that the seed names (the ev.n-th of the sorted ids).
		local ids = {}
		for q in pairs(w.log) do ids[#ids + 1] = q end
		table.sort(ids)
		if #ids > 0 then
			local q = ids[(ev.n or 1) % #ids + 1]
			w.abandon(q)
			m.abandoned = (m.abandoned or 0) + 1
			trace("abandon " .. q)
		end
	end
	function EVENTS.set(ev) HopHopQuest.Set(ev.key, ev.value); tick(1, "event.other") end
	-- The player enters a new zone (a border, a flight's landing, a loading screen): the addon places the open guide again
	-- when the quest log changed since (Own.placeIfMoved). A real evening has dozens; the flip-flop of 2026-12-05 came from one.
	function EVENTS.zone(ev)
		stub.fire("ZONE_CHANGED_NEW_AREA")
		tick(ev.gap or 0.6, "event.other")
	end
	-- The player's own look at the next or the previous step (the guide window's arrows). The arrow may change because of it
	-- and the change is the player's, so the reversal count starts over (before/last are reset in the loop below).
	function EVENTS.next(ev) E.Next(); tick(0.6, "event.other"); m.stepLooks = (m.stepLooks or 0) + 1; looked = true end
	function EVENTS.prev(ev) E.Prev(); tick(0.6, "event.other"); m.stepLooks = (m.stepLooks or 0) + 1; looked = true end
	-- The player goes back to the live step after a look (the step on screen is the live one again), as a player who looked at a
	-- later step and did not want it. Without it a look at a step the sim cannot do (no quest for it yet) holds the sim for good.
	function EVENTS.live(ev)
		local live = E.GetLiveStep()
		if live then E.Goto(live) end
		tick(0.6, "event.other")
		looked = true
	end
	function EVENTS.recalibrate(ev) for _ = 1, ev.n or 1 do E.Recalibrate(); tick(ev.gap or 0.3, "event.other") end end
	-- A level from elsewhere (a dungeon, a friend's run): one level's XP, the same in every arm. The rest of the level
	-- the player is in would give an arm that is further into its level less, and the route's score (m.eventXp left out)
	-- would read that arm's own XP as the event's (a Durotar evening of 2026-12-06: equal arms read 193 and 248).
	function EVENTS.level(ev)
		-- The XP an event gave, not the route (m.eventXp): a score of the route leaves it out (realworld.rs).
		local x0 = m.xp
		for _ = 1, ev.n or 1 do gain(w.xpMax) end
		m.eventXp = (m.eventXp or 0) + (m.xp - x0)
	end
	function EVENTS.xp(ev) gain(ev.n or 1000) end
	function EVENTS.call(ev) ARROW.say = trace; ev.fn(); tick(1, "event.other") end


	-- The run.
	local last, before, finished = nil, nil, {}
	-- At the arrow's place: do its goal, then tick a check-off the game gives no event for (learn new spells).
	-- Experiment (o.bindBack): at an inn, bind there when BIND_QUESTS or more quests in the log are handed in within
	-- BIND_NEAR yards of it, so the travel planner's Hearthstone brings the player back for them.
	local BIND_AT, BIND_NEAR, BIND_QUESTS = 60, 250, 2
	local function bindBack()
		local inn = SIM_TRAVEL.innNear(pc, pa, pb, BIND_AT)
		if not inn or inn == bound then return end
		local n = 0
		for q in pairs(w.log) do
			local h = handAt[q]
			if h and h[1] == inn.c and hypot(h[2] - inn.wx, h[3] - inn.wy) <= BIND_NEAR then n = n + 1 end
		end
		if n < BIND_QUESTS then return end
		spend(COST.talk, "work", "service.sethome")
		bound = inn
		m.binds = (m.binds or 0) + 1
		trace(("bound at %s for %d hand-ins"):format(tostring(inn.names and inn.names[1]), n))
	end
	-- At an NPC, the addon's automation does more than the arrow's goal (Core/Automation.lua): with auto-accept on it
	-- takes every quest of the NPC that Engine.WantsQuest wants (the live step's, the next steps' within their
	-- guards), and with auto turn-in on it hands in each finished quest of the NPC that it wants (a While-here line).
	-- The player does the same here, at the same talk price each, so a later visit for them is not needed.
	-- SIM_NPC_VISIT=0 turns it off.
	local function npcVisit(g, npc)
		local list = atNpc[npc]
		if not list or o.npcVisit == false then return end
		local takes, hands = HopHopQuest.Get("behavior.autoAccept"), HopHopQuest.Get("behavior.autoTurnin")
		if not (takes or hands) then return end
		w.units.npc = w.npcGUID(npc)
		for _, e in ipairs(list) do
			local si, gi, goal = e[1], e[2], e[3]
			local q = goal.quest
			if E.GetGuide() ~= g then break end
			local on = goal.t == "accept" and takes or goal.t == "turnin" and hands
			if on and doable(goal) and E.WantsQuest(goal.t, q) then
				local view = E.GetStepView(si)
				local secs, bucket = act(goal, view and view.goals[gi], si)
				spend(secs, "work", bucket)
				bump("npcVisit", goal.t)
				trace(("at npc %s also %s q%s (step %d)"):format(tostring(npc), goal.t, tostring(q), si))
			end
		end
		w.units.npc = nil
	end
	local function arrive(g, wp, key, a, b)
		-- The time a flight or a hearth spent on the way may have moved the guide on: act only on the arrow as it is.
		local now_wp = E.GetWaypoint()
		if E.GetGuide() ~= g or not now_wp or now_wp.stepIndex ~= wp.stepIndex or now_wp.goalIndex ~= wp.goalIndex then return end
		local goal = g.steps[wp.stepIndex] and g.steps[wp.stepIndex].goals[wp.goalIndex]
		-- A While-here line that no step of the guide holds (a stranded hand-in, a later guide's pick-up, a held
		-- quest's work off the route: a step below 1): the goal is what the arrow says.
		if not goal and wp.stepIndex < 1 and wp.quest and (wp.kind == "accept" or wp.kind == "turnin" or WORK[wp.kind]) then
			goal = { t = wp.kind, quest = wp.quest, map = wp.map, x = wp.x, y = wp.y }
			m.lineGoals = (m.lineGoals or 0) + 1
		end
		if not goal then return end
		if notOffered(goal, wp.stepIndex) then
			spend(ACT.accept or 6, "work", "talk.accept")
			return false
		end
		local view = wp.stepIndex >= 1 and E.GetStepView(wp.stepIndex) or nil
		local vg = view and view.goals[wp.goalIndex]
		-- Work of a quest whose accept has no place (an item that starts it, used from the bags): the player takes it
		-- here first.
		if goal.quest and WORK[goal.t] and not w.log[goal.quest] and not w.completed[goal.quest] then
			for gi, other in ipairs(g.steps[wp.stepIndex].goals) do
				local ov = view and view.goals[gi]
				if other.t == "accept" and other.quest == goal.quest and not (other.map and other.x) and ov and ov.status ~= "done" then
					local secs, bucket = act(other, ov, wp.stepIndex)
					spend(secs, "work", bucket)
					break
				end
			end
		end
		local acted = false
		passReturn(g.id .. "|" .. key, goal.t)
		local secs, bucket = act(goal, vg, wp.stepIndex)
		finished[key] = true
		if a then arrivedAt(a, b) end
		spend(secs, "work", bucket)
		acted = true
		if (goal.t == "accept" or goal.t == "turnin") and (vg and vg.npc or goal.npc) then npcVisit(g, vg and vg.npc or goal.npc) end
		if o.bindBack then bindBack() end
		view = wp.stepIndex >= 1 and E.GetStepView(wp.stepIndex) or nil
		vg = view and view.goals[wp.goalIndex]
		if vg and vg.manual and vg.status ~= "done" then
			E.ToggleGoal(wp.stepIndex, wp.goalIndex)
			tick(0.6, "engine")
			-- The check-off may have moved the guide on: the view of the step may be gone.
			local v2 = E.GetStepView(wp.stepIndex)
			trace(("ticked %s: %s"):format(key, tostring(v2 and v2.goals[wp.goalIndex] and v2.goals[wp.goalIndex].status)))
		end
		return acted
	end
	local same, lastProgress = 0, 0
	local lastTarget
	local mem0
	collectgarbage(); collectgarbage()
	mem0 = collectgarbage("count")
	local progressKey, realKey, revAt = "", "", 0
	-- The character's state now, for a later start from it (a returning character, engine-returning.rs): the level,
	-- the place, the quests done, the log with each line's count, the bags, the flight masters and the inn, and the
	-- hand-ins of the last RECENT levels with their objective lines (the ones a returning character may not have done).
	-- Where the run starts: the guide, its step and the arrow's first place (a returning character's first login).
	do
		local g, wp = E.GetGuide(), E.GetWaypoint()
		m.guide0, m.step0, m.arrow0 = g and g.id, E.GetStepIndex(), wp and wp.label
	end
	local RECENT = 6
	-- The quests a quest needs, as its accept in the guides gives them (all of them and any one of them, in one list).
	local function needs(q)
		local g, out = preOf[q], {}
		for _, key in ipairs({ "preAll", "pre" }) do
			if g and type(g[key]) == "table" then for _, p in ipairs(g[key]) do out[#out + 1] = p end end
		end
		return out
	end
	local function snap()
		local s = { level = w.level, xp = w.xp, xpMax = w.xpMax, map = w.map, x = w.x, y = w.y, at = math.floor(now),
			done = {}, log = {}, items = {}, known = {}, recent = {}, bound = bound, guide = E.GetGuide() and E.GetGuide().id, step = E.GetStepIndex() }
		for q in pairs(w.completed) do s.done[#s.done + 1] = q end
		table.sort(s.done)
		for q, e in pairs(w.log) do
			local lines = {}
			for i, ob in ipairs(e.objectives) do lines[i] = { ob.numFulfilled or 0, ob.numRequired or 1, ob.type or "event" } end
			s.log[#s.log + 1] = { q = q, title = e.title, lines = lines, pre = needs(q) }
		end
		table.sort(s.log, function(a, b) return a.q < b.q end)
		for id, n in pairs(w.items) do if n > 0 then s.items[#s.items + 1] = { id, n } end end
		table.sort(s.items, function(a, b) return a[1] < b[1] end)
		for id in pairs(known) do s.known[#s.known + 1] = id end
		table.sort(s.known, function(a, b) return tostring(a) < tostring(b) end)
		for i, q in ipairs(m.quests) do
			if (m.questLevels[i] or 0) > w.level - RECENT and not w.repeatable[q] then
				local lines = {}
				for k, l in ipairs(objectivesFor(q)) do lines[k] = { 0, l.required, l.type } end
				s.recent[#s.recent + 1] = { q = q, level = m.questLevels[i], lines = lines, pre = needs(q), title = w.titles[q] }
			end
		end
		return s
	end
	-- The quest XP the log holds: each quest's hand-in XP times the share of its objectives done. A run's progress
	-- (m.progressXpPerMin) is the XP it earned plus what it added to the log: work done for a hand-in after the end
	-- counts as work done, so two arms that hand in at different times compare fairly.
	local function banked()
		local x = 0
		for q, e in pairs(w.log) do
			local done, n = 0, 0
			for _, ob in ipairs(e.objectives or {}) do
				n = n + 1
				done = done + math.min(1, (ob.numFulfilled or 0) / math.max(1, ob.numRequired or 1))
			end
			if n > 0 and done > 0 then x = x + math.floor(reward(qlvl[q] or w.level) * LV.Share(w.level, qlvl[q] or w.level) * done / n) end
		end
		return x
	end
	-- o.dropQuests = { quest, ... }: quests the route never does, for every player (done in the world before the play): the sim's
	-- stand-in for a guide change that drops them (the Skip slow quests list, a Plus guide change).
	if o.dropQuests then
		for _, q in ipairs(o.dropQuests) do w.completed[q] = true end
		stub.fire("QUEST_LOG_UPDATE")
		tick(0.6, "event.other")
	end
	local bank0 = banked()
	while now < limit do
		if o.snapAt and not m.snap and w.level >= o.snapAt then m.snap = snap() end
		if o.level and w.level >= o.level then m.reachedLevel = true; break end
		while events[nextEvent] and events[nextEvent].at <= now do
			local ev = events[nextEvent]
			nextEvent = nextEvent + 1
			trace("event " .. ev.kind)
			m.events[#m.events + 1] = ev.kind .. "@" .. math.floor(now)
			EVENTS[ev.kind](ev)
		end
		if looked then before, last, looked = nil, nil, false end
		-- o.replaceEvery = seconds: a zone event that often (the placement in play, Own.placeIfMoved, as reopening a guide's tab does).
		if o.replaceEvery and now >= (m.nextReplace or o.replaceEvery) then
			m.nextReplace = now + o.replaceEvery
			stub.fire("ZONE_CHANGED_NEW_AREA")
			m.replaces = (m.replaces or 0) + 1
		end
		-- Probe (o.probePlace = seconds): the loaded guide placed again from the quest log, as the player's Sync does, to see
		-- whether the live step and the arrow are where a fresh placement puts them. Each difference is one line of m.probes.
		if o.probePlace and now >= (m.nextProbe or o.probePlace) then
			m.nextProbe = now + o.probePlace
			local function where()
				local wp = E.GetWaypoint()
				return E.GetLiveStep(), wp and (wp.stepIndex .. ":" .. wp.goalIndex .. ":" .. tostring(wp.quest)) or "none"
			end
			local s0, a0 = where()
			E.SyncPlacement()
			tick(0.6, "event.other")
			local s1, a1 = where()
			m.probeCount = (m.probeCount or 0) + 1
			if s0 ~= s1 or a0 ~= a1 then
				m.probeDiff = (m.probeDiff or 0) + 1
				m.probes = m.probes or {}
				if #m.probes < 40 then m.probes[#m.probes + 1] = { t = math.floor(now), level = w.level, live = { s0, s1 }, arrow = { a0, a1 } } end
			end
		end
		local g = E.GetGuide()
		if not g then m.left = "no guide"; break end
		-- oneGuide: play the opening guide to its end and stop where the next guide loads (a guide against its own change).
		if o.oneGuide then
			m.firstGuide = m.firstGuide or g.id
			if g.id ~= m.firstGuide then m.endedBy = "guide"; break end
		end
		if G ~= g then dropPasses(); learn(g); fillLog() end
		local wp = E.GetWaypoint()
		if not wp then
			-- No arrow: a goal without a place (a level to reach, a check-off), or the guide is at its end.
			local i = E.GetStepIndex()
			if not i then m.ended = true; break end
			local asked = E.GroupQuestion and E.GroupQuestion()
			if asked then
				-- A group quest the guide asks about holds the route until it is answered: a solo player skips it.
				E.AnswerGroup(asked, "skip")
				tick(0.6)
				m.groupAnswers = (m.groupAnswers or 0) + 1
				trace("answered group quest " .. tostring(asked) .. ": skip")
			else
				local view = E.GetStepView(i)
				local open
				for _, goal in ipairs(view.goals) do
					if goal.status ~= "done" and goal.status ~= "na" and goal.status ~= "skipped" and not goal.optional and not goal.side and goal.t ~= "note" then open = goal; break end
				end
				local openGoal = open and g.steps[i].goals[open.index]
				if open and not open.unavailable and open.t ~= "goto" and openGoal and notOffered(openGoal, i) then
					spend(ACT.accept or 6, "work", "talk.accept")
				elseif open and not open.unavailable and open.t ~= "goto" then
					local secs, bucket = act(openGoal, open, i)
					spend(secs, "work", bucket)
				else
					-- Nothing to do here until a level or a quest turns up: grind.
					m.grinds = (m.grinds or 0) + 1
					if m.grinds == 1 or m.grinds == 30 then
						local why = {}
						for _, goal in ipairs(view.goals) do why[#why + 1] = ("%s %s %s %s"):format(tostring(goal.t), tostring(goal.status), tostring(goal.text), tostring(goal.unavailable or "")) end
						m.grindWhy = (m.grindWhy or "") .. ("[t=%d step %s: %s] "):format(now, tostring(i), table.concat(why, "; "))
					end
					local g0 = m.xp
					gain(mobXp(w.level, 1))
					m.grindXp = (m.grindXp or 0) + (m.xp - g0)
					m.kills = m.kills + 1
					spend(killSecs(w.level, w.level) / GRIND_EFF, "idle", "wait")
				end
			end
			same = same + 1
		else
			m.arrows = m.arrows + 1
			local key = wp.stepIndex .. ":" .. wp.goalIndex
			if key ~= last then
				if before == key and not finished[key] and not finished[last] then
					m.reversals = m.reversals + 1
					trace("reversal " .. last .. " -> " .. key)
					-- Who moved the arrow to the goal it just left, and who moved it back, for the first few reversals.
					local head = HopHopQuest.Course and HopHopQuest.Course.Head and HopHopQuest.Course.Head()
					m.reversalLog = m.reversalLog or {}
					if #m.reversalLog < 20 then
						m.reversalLog[#m.reversalLog + 1] = { t = math.floor(now), level = w.level, was = last, to = key, kind = wp.kind, quest = wp.quest, who = head and head.who, why = head and head.why }
					end
				end
				before, last = last, key
				trace("arrow " .. key .. " " .. tostring(wp.kind) .. " q" .. tostring(wp.quest))
				if o.arrowLog and #m.arrowLog >= ARROW_LOG_CAP then m.arrowLogCapped = true end
				if o.arrowLog and #m.arrowLog < ARROW_LOG_CAP then
					-- The bench's trace (docs/BENCH.md): every change of the arrow, in plain words and numbers, whole.
					local st = E.RoutingState and E.RoutingState()
					local head = HopHopQuest.Course and HopHopQuest.Course.Head and HopHopQuest.Course.Head()
					m.arrowLog[#m.arrowLog + 1] = {
						t = math.floor(now), key = key, kind = wp.kind, quest = wp.quest, level = w.level,
						from = st and st.arrowFrom, who = head and head.who, why = head and head.why,
						reorder = st and st.reorder and st.reorder.why, aim = st and st.aim and st.aim.why,
					}
				end
				if o.explain and E.RoutingState then
					-- Why the engine chose it: the reorder's and the aim's own words (the routing report).
					local r = E.RoutingState()
					trace(("   reorder live=%s shown=%s rest=%s: %s | aim: %s | arrow from %s"):format(tostring(r.reorder.live), tostring(r.reorder.shown), tostring(r.reorder.rest), tostring(r.reorder.why), tostring(r.aim.why), tostring(r.arrowFrom)))
				end
			end
			frameOf(wp.map)
			frameOf(w.map)
			local c, a, b = C.MapToWorld(wp.map, wp.x, wp.y, wp.f)
			local pc0 = here()
			if c and (not lastTarget or hypot(a - lastTarget[1], b - lastTarget[2]) > 5) then
				if lastTarget and pa then
					m.hops = (m.hops or 0) + 1
					trace(("target %s moved to %.0f,%.0f, %.0f yd from me, r %s"):format(key, a, b, hypot(a - pa, b - pb), tostring(wp.r)))
				end
				lastTarget = { a, b }
				closeLeg()
				legBack = goesBack(c, a, b)
				local tg = g.steps[wp.stepIndex] and g.steps[wp.stepIndex].goals[wp.goalIndex]
				legPurpose = purposeOf(tg and tg.t)
				m.legs = m.legs + 1
				if legBack then m.backLegs = m.backLegs + 1 end
				if pa and wp.kind ~= "die" then travelLeg(c, a, b) end
				pc0 = here()
			end
			if not c then
				-- A place the map cannot place (a zone the era frames do not hold): go there as it is and do the goal.
				w.moveTo(wp.map, wp.x, wp.y)
				tick(dt, "engine")
				if E.GetWaypoint() and E.GetWaypoint().stepIndex == wp.stepIndex and E.GetWaypoint().goalIndex == wp.goalIndex then
					if not arrive(g, wp, key, nil, nil) then tick(dt, "engine") end
				end
				same = same + 1
			elseif pc0 and pc0 ~= c then
				jump(c, a, b, wp.map)
			elseif wp.kind == "die" and hypot(a - pa, b - pb) > 40 then
				-- A deathskip: the player dies where they stand and wakes at the Spirit Healer, after the corpse-free
				-- release and the healer's wait. Nothing is walked.
				m.deathskips = (m.deathskips or 0) + 1
				spend(DEATHSKIP_SECONDS, "work", "deathskip")
				put(wp.map, a, b)
			else
				local d = hypot(a - pa, b - pb)
				local r = math.max(4, math.min(wp.r or 10, 25))
				if d > r then
					local step = math.min(d - r + 1, speed0() * dt / DETOUR)
					put(wp.map, pa + (a - pa) / d * step, pb + (b - pb) / d * step)
					yards = yards + step
					d = hypot(a - pa, b - pb)
				end
				if d <= r then
					-- Arrived: the work is done at once, before the engine's next look (a point that is only checked
					-- moves the arrow on the moment the player is on it).
					-- Nothing done there (the arrow moved on meanwhile, or leads to what the player cannot do): the
					-- clock still runs, so a loop on it ends as stuck.
					if not arrive(g, wp, key, a, b) then tick(dt, "engine") end
					same = same + 1
				else
					tick(dt, "walk." .. legPurpose)
					legWalk = legWalk + dt
					notePasses(g.id, key)
					if legBack then
						m.back = m.back + dt
						m.backBy = m.backBy or {}
						m.backBy[legPurpose] = (m.backBy[legPurpose] or 0) + dt
					end
				end
			end
		end
		-- Progress: XP, a kill, a hand-in, a step, or 300 yards walked. Nothing of these for a long time is stuck (a long
		-- walk is not; an arrow that sends the player back and forth is the reversals count). Kills count on their own:
		-- the kill XP of a long work comes as it ends (spend), after the run's end when the run is cut during it.
		-- Walking back and forth between two goals (reversals) is no progress, however far it walks.
		local real = m.xp .. ":" .. m.kills .. ":" .. m.handins .. ":" .. tostring(E.GetStepIndex()) .. ":" .. tostring(E.GetGuide() and E.GetGuide().id)
		if real ~= realKey then realKey, revAt = real, m.reversals end
		-- A ride the planner led (a flight, a boat, the Hearthstone with the wait for its cooldown) is progress too: the clock
		-- of a long one runs in one go.
		local pk = real .. ":" .. (m.reversals - revAt > 10 and "flip" or tostring(math.floor(yards / 300))) .. ":" .. (m.rideLegs or 0)
		if pk ~= progressKey then progressKey, lastProgress = pk, now end
		if now - lastProgress > (o.stuckSecs or 900) then
			local i = E.GetStepIndex()
			local goals = {}
			if i then
				for _, goal in ipairs(E.GetStepView(i).goals) do
					goals[#goals + 1] = ("%s %s %s%s"):format(tostring(goal.t), tostring(goal.status), tostring(goal.text), goal.unavailable and (" [" .. tostring(goal.unavailable) .. "]") or "")
				end
			end
			local log = {}
			for q, e in pairs(w.log) do
				local parts = {}
				for _, ob in ipairs(e.objectives) do parts[#parts + 1] = ob.numFulfilled .. "/" .. ob.numRequired end
				log[#log + 1] = q .. " " .. table.concat(parts, ",")
			end
			local vgoal
			do
				local wp = E.GetWaypoint()
				local vg = wp and E.GetStepView(wp.stepIndex).goals[wp.goalIndex]
				if vg then
					local f = {}
					for k, v in pairs(vg) do if type(v) ~= "table" then f[#f + 1] = k .. "=" .. tostring(v) end end
					table.sort(f)
					vgoal = table.concat(f, " ")
				end
			end
			m.stuck = { zone = w.zone, map = w.map, pos = { here() }, view = vgoal, log = log, bag = w.items, at = math.floor(now), step = i, guide = E.GetGuide() and E.GetGuide().id, goals = goals, wp = E.GetWaypoint() and (("%s kind=%s step=%s goal=%s quest=%s"):format(tostring(E.GetWaypoint().label), tostring(E.GetWaypoint().kind), tostring(E.GetWaypoint().stepIndex), tostring(E.GetWaypoint().goalIndex), tostring(E.GetWaypoint().quest))), goal = (function()
				local wp = E.GetWaypoint()
				local gl = wp and E.GetGuide().steps[wp.stepIndex].goals[wp.goalIndex]
				if not gl then return nil end
				local f = {}
				for k, v in pairs(gl) do if type(v) ~= "table" then f[#f + 1] = k .. "=" .. tostring(v) end end
				table.sort(f)
				return table.concat(f, " ")
			end)(), trace = m.trace }
			break
		end
	end
	-- What the route left out: the steps this character's class owns, and how each ended (done, skipped, still ahead).
	do
		local g = E.GetGuide()
		local cls = tostring(w.className or w.class or ""):upper()
		m.classSteps = { done = 0, skipped = 0, ahead = 0, skippedTitles = {} }
		for i, st in ipairs(g and g.steps or {}) do
			local mine = false
			for _, c in ipairs(st.only and st.only.classes or {}) do
				if tostring(c):upper() == cls then mine = true end
			end
			if mine then
				local view = E.GetStepView(i)
				local done, skipped, open = 0, 0, 0
				for _, goal in ipairs(view and view.goals or {}) do
					if goal.status == "done" then done = done + 1 elseif goal.status == "skipped" then skipped = skipped + 1 elseif goal.status ~= "na" then open = open + 1 end
				end
				if skipped > 0 and done == 0 then
					m.classSteps.skipped = m.classSteps.skipped + 1
					m.classSteps.skippedTitles[#m.classSteps.skippedTitles + 1] = tostring(st.title)
				elseif open > 0 then
					m.classSteps.ahead = m.classSteps.ahead + 1
				else
					m.classSteps.done = m.classSteps.done + 1
				end
			end
		end
	end
	collectgarbage(); collectgarbage()
	m.mem = collectgarbage("count") - mem0
	closeLeg()
	dropPasses()
	m.seconds, m.yards, m.level = math.floor(now), math.floor(yards), w.level
	m.xpPerMin = m.xp / math.max(1, now / 60)
	m.routeXpPerMin = (m.xp - (m.eventXp or 0)) / math.max(1, now / 60)
	m.bankedXp = banked() - bank0
	m.progressXpPerMin = (m.xp - (m.eventXp or 0) + m.bankedXp) / math.max(1, now / 60)
	m.guide = E.GetGuide() and E.GetGuide().id
	m.step = E.GetStepIndex()
	if o.snapAt then m.final = snap() end
	-- A returning character's start, as the scene set it (engine-returning.rs: the wander).
	m.wander = o.wander
	return m
end
