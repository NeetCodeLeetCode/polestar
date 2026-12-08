-- Next stop, the places: what ns.NextStop.Rank ranks, built from the Codex for the character.
--
--   Places.Scan(done?)       judge the Codex quests for the character's level, a slice a frame (done() when it ends)
--   Places.Ready() -> bool   the scan for the character's level has ended
--   Places.Reset()           forget it (a level up, or another character)
--   Places.Live(quests) -> quests   the quests still to pick up: not in the log, not done, not left at their giver
--   Places.Left(quests)      the player reached the givers of `quests` and took none of them: none counts again at this
--                            level, in any place (the hub and the zone both). A giver that was not there (an event's,
--                            a data error) costs one trip, not one for each place it stands in.
--   Places.LeftIds() -> { quest, ... }   what Left marked at this level (the routing report, the tests)
--   Places.Stops(place, from?) -> stops   the pick-up stops of a hub or zone place, one for each giver, nearest
--                            first from `from` (the place's own point when none): { npc, name, map, x, y, f, quests }
--   Places.LevelGuideFor(g) -> id, ... | nil   once guide g is behind the character's level, the guide to go on with
--   Places.LevelGuide() -> place | nil   once the open guide is behind the character's level, the guide to go on with
--                            (Engine.SuggestFor) as a place of kind "guide": its quests left for the level and the trip to
--                            the first. ns.NextStop.Rank weighs it before any place in the world.
--   Places.Plan(guideSecs?) -> place | nil   the plan the player is on, a place of kind "plan" for ns.NextStop.Rank's
--                            state.plan: the open guide's quests from its live step (one entry, `count` quests, valued
--                            at the character's level, outgrown or not) and the log's open quests in the player's zone
--                            that the guide does not name. guideSecs: the seconds to the guide's own arrow, its trip. nil when there is nothing.
--   Places.Build(from?, guide?) -> places, here   the places for ns.NextStop.Rank: a zone each, and in the zone the
--                            player is in a hub each; `here`: the hub the player stands at (an entry of `places`), or nil
--                            guide: { map, x, y, f, secs } the guide's own arrow and the seconds to it. A zone place
--                            the guide's arrow is in takes it as its way in when it is nearer than the richest hub
--                            (place.viaGuide): the guide already leads into the zone, so no trip is needed.
--
-- A quest counts when the character may take it now (not grey, up to Places.ABOVE levels above the character,
-- its prerequisites done, not in the log, not blocked by race, class or faction) and its giver stands on a map.
-- Its XP is the Codex reward for the character's level, as a percent of the level's bar. Its work is a flat
-- Places.WORK_SECS: the Codex has no times. The trip is the planner's own estimate (ns.TravelCost).
-- Rules of the maintainer's Free mode (HopHopQuest_FreeMode/Free.lua, a zone hint) are read, not changed.

local ADDON, ns = ...
local ipairs, pairs, pcall, tostring, min = ipairs, pairs, pcall, tostring, math.min
local sort = table.sort

local Places = {}
ns.NextStop.Places = Places

Places.ABOVE = 3 -- levels above the character a quest counts
Places.HUB_YARDS = 150 -- givers this close to one another make one hub
Places.WORK_SECS = 240 -- seconds of work for one quest: a first guess
Places.SLICE = 300 -- Codex quests judged a frame
Places.DUNGEON_SECS = 2400 -- seconds a dungeon run takes: a first guess
Places.DUNGEON_ABOVE = 2 -- levels above the character a dungeon's lowest level may be
Places.NEAREST = 12 -- the zones whose trip is worked out in full: the nearest by the straight walk

local RUN = 7 -- yards a second, as Guides' travel estimate runs

local state = { level = nil, busy = false, zones = nil }

local function Codex() return ns.Codex end

local function located(p)
	return p and p.map and p.x and p.y
end

local function direct(a, b)
	local cost = ns.DirectTravelCost
	return located(a) and located(b) and cost and cost(a, b) or nil
end

local function greyLevel(level)
	local Q = ns.QuestDB
	return Q and Q.GreyLevel and Q.GreyLevel(level) or 0
end

local function takeable(q, p, grey)
	if type(q) ~= "table" or not q.level then return false end
	if q.level <= grey or q.level > p.level + Places.ABOVE then return false end
	return not ns.Lookup.FieldBlock(q, p) -- the one rule for work done in the world
end

-- Quest q's giver for the character, at its spawn on the quest's zone (else its first), or nil.
local function giverOf(q, p)
	local C = Codex()
	for _, id in ipairs(q.start and q.start.npc or {}) do
		local npc = C.Npc(id)
		if npc and npc.spawns and #npc.spawns > 0 and ns.Lookup.SideOK(npc.faction, p) then
			local at = npc.spawns[1]
			for _, s in ipairs(npc.spawns) do
				if s.map == q.zone then
					at = s
					break
				end
			end
			if located(at) then return { npc = id, name = npc.name, map = at.map, x = at.x, y = at.y, f = at.f == "e" and "e" or nil } end
		end
	end
	return nil
end

-- A quest's XP as a percent of the character's level bar, or nil when the Codex gives none.
local function percent(rec, level)
	if not (rec and type(rec.xp) == "number" and rec.xp > 0) then return nil end
	local lv = ns.Levels
	local bar = lv and lv.LEVEL_XP and lv.LEVEL_XP[level]
	if not bar or bar <= 0 then return nil end
	local share = lv.Share and lv.Share(level, rec.level) or 1
	return rec.xp * share / bar * 100
end

---------------------------------------------------------------------------
-- The scan
---------------------------------------------------------------------------

function Places.Reset()
	state.level, state.zones = nil, nil
end

function Places.Ready()
	local p = ns.Lookup.PlayerInfo()
	return state.zones ~= nil and state.level == p.level
end

function Places.Scan(done)
	local C = Codex()
	local p = ns.Lookup.PlayerInfo()
	if state.busy or Places.Ready() or not (C and C.IsLoaded()) then return false end
	state.busy = true
	local ids = {}
	C.Each("quest", function(id) ids[#ids + 1] = id end)
	local grey, zones, k = greyLevel(p.level), {}, 1
	local sets = {} -- "<giver>:<set>" -> true: a set its giver offers one at a time counts once (Codex `rotation`)
	local function slice()
		local stop = min(#ids, k + Places.SLICE - 1)
		for i = k, stop do
			local q = C.Quest(ids[i])
			if takeable(q, p, grey) then
				local xp = percent(q, p.level)
				local giver = xp and giverOf(q, p)
				local set = giver and q.rotation and (tostring(giver.npc) .. ":" .. q.rotation)
				if set and sets[set] then
					giver = nil
				elseif set then
					sets[set] = true
				end
				if giver then
					local z = zones[giver.map]
					if not z then
						z = { map = giver.map, givers = {}, quests = {} }
						zones[giver.map] = z
					end
					z.givers[#z.givers + 1] = giver
					z.quests[#z.quests + 1] = { xp = xp, secs = Places.WORK_SECS, level = q.level, id = q.id, title = q.title, giver = giver }
				end
			end
		end
		k = stop + 1
		if k <= #ids then return ns.After(0, slice) end
		state.zones, state.level, state.busy = zones, p.level, false
		if done then done() end
	end
	-- Never inside the call that asked.
	ns.After(0, slice)
	return true
end

-- The quests left at their giver at this level (Places.Left), kept for the character: { level, [quest] = true }.
local function leftStore()
	local st = ns.CharState()
	local level = ns.Lookup.PlayerInfo().level
	local s = st.nextStopLeft
	if type(s) ~= "table" or s.level ~= level then
		s = { level = level }
		st.nextStopLeft = s
	end
	return s
end

function Places.Left(quests)
	local s = leftStore()
	for _, q in ipairs(quests or {}) do
		if q.id then s[q.id] = true end
	end
end

function Places.LeftIds()
	local out = {}
	for k in pairs(leftStore()) do
		if type(k) == "number" then out[#out + 1] = k end
	end
	table.sort(out)
	return out
end

-- The quests of `quests` the character can still pick up: not in the log, not done, and not left at their giver at this
-- level. The scan keeps a place's quests until the next level, so the ranking and the trip read them through this.
function Places.Live(quests)
	local K, out, left = ns.Compat, {}, leftStore()
	for _, q in ipairs(quests or {}) do
		if not (q.id and (K.IsOnQuest(q.id) or K.IsQuestCompleted(q.id) or left[q.id])) then out[#out + 1] = q end
	end
	return out
end

-- The stops a trip to a hub or zone place makes to pick its quests up: one for each giver (an NPC), the nearest to
-- `from` first and each next one the nearest to the last (a dungeon place has none). place.stops: the quests the trip
-- is for (a hub's own, or the richest hub of a zone). -> { { npc, name, map, x, y, f, quests = { quest, ... } }, ... }
function Places.Stops(place, from)
	local by, stops = {}, {}
	for _, q in ipairs(Places.Live(place.stops)) do
		local g = q.giver
		if located(g) then
			local key = tostring(g.npc or g.name)
			local s = by[key]
			if not s then
				s = { npc = g.npc, name = g.name, map = g.map, x = g.x, y = g.y, f = g.f, quests = {} }
				by[key], stops[#stops + 1] = s, s
			end
			s.quests[#s.quests + 1] = q
		end
	end
	local at, out = from or place, {}
	while #stops > 0 do
		local best, bestAt
		for i, s in ipairs(stops) do
			local d = direct(at, s) or math.huge
			if not best or d < best then best, bestAt = d, i end
		end
		local s = table.remove(stops, bestAt)
		out[#out + 1], at = s, s
	end
	return out
end

---------------------------------------------------------------------------
-- The plan the player is on
---------------------------------------------------------------------------

Places.HANDIN_SECS = 60 -- seconds to hand in a finished quest of the log: a first guess, as WORK_SECS is

local function goalsOf(step)
	return type(step) == "table" and type(step.goals) == "table" and step.goals or {}
end

-- The work guide g holds for the character from step `from` on (the first by default): { quest, ... } as Places.Scan's
-- (XP for the level, Places.WORK_SECS each), its quests not done, not grey, at most Places.ABOVE levels above and not
-- blocked for a planner (Lookup.PlannerBlock); and where its first such quest's goal stands { map, x, y, f }. The one
-- yardstick for a guide: the open one (Places.Plan) and the guide for the level (Places.LevelGuide).
local function guideWork(g, p, from)
	local C, K, Lk = Codex(), ns.Compat, ns.Lookup
	local quests, seen, at = {}, {}, nil
	local grey = greyLevel(p.level)
	-- The guide's work is what it starts, and what the player already carries: a quest it only hands in or works was
	-- given elsewhere (Sample for Helbrim in Undercity, on the Barrens guide), and cannot be picked up on the way in.
	local starts = {}
	for _, step in ipairs(g.steps or {}) do
		for _, goal in ipairs(goalsOf(step)) do
			if goal.t == "accept" and goal.quest then starts[goal.quest] = true end
		end
	end
	local steps = g.steps or {}
	for si = from or 1, #steps do
		for _, goal in ipairs(goalsOf(steps[si])) do
			local id = goal.quest
			local rec = id and not seen[id] and (starts[id] or K.IsOnQuest(id)) and C and C.Quest and C.Quest(id)
			if rec then
				seen[id] = true
				local xp = not K.IsQuestCompleted(id) and rec.level and rec.level > grey and rec.level <= p.level + Places.ABOVE
					and not Lk.PlannerBlock(rec, p) and percent(rec, p.level)
				if xp then
					quests[#quests + 1] = { xp = xp, secs = Places.WORK_SECS, level = rec.level, id = id }
					if not at and goal.map and goal.x and goal.y then at = { map = goal.map, x = goal.x, y = goal.y, f = goal.f } end
				end
			end
		end
	end
	return quests, at
end

-- The quests guide g names from step `from` on (its accepts, works and hand-ins): { [quest] = true }.
local function guideQuests(g, from)
	local out = {}
	for si = from or 1, #(g.steps or {}) do
		local step = g.steps[si]
		for _, goal in ipairs(type(step) == "table" and type(step.goals) == "table" and step.goals or {}) do
			if goal.quest then out[goal.quest] = true end
		end
	end
	return out
end

function Places.Plan(guideSecs)
	local E, Lv, K = ns.Engine, ns.Levels, ns.Compat
	local p = ns.Lookup.PlayerInfo()
	local bar = Lv and Lv.LEVEL_XP and Lv.LEVEL_XP[p.level]
	if not (bar and bar > 0) then return nil end
	local quests, named = {}, {}
	local g = E and E.GetGuide and E.GetGuide()
	local live = g and E.GetLiveStep and E.GetLiveStep()
	local G = ns.Guides
	local full = g and live and G and G.Get and G.Get(g.id) or g
	-- The open guide, outgrown or not, by the yardstick of the guide for the level (guideWork): its quests from the live
	-- step that Skip grey quests keeps. An outgrown guide's quests that still pay are a plan to beat, so the guide for the
	-- level must pay NextStop.LEAVE_MARGIN times them (Durotar's level 15 quests at 16, the real-data evenings).
	if full and live and not (E.Outgrown and E.Outgrown(g, K.GetPlayerInfo())) then
		local work, xp = guideWork(full, p, live), 0
		for _, q in ipairs(work) do xp = xp + q.xp end
		if xp > 0 then quests[#quests + 1] = { xp = xp, secs = #work * Places.WORK_SECS, count = #work, guide = true } end
		named = guideQuests(full, live)
	end
	-- The log's own open quests here, that the guide does not name: their work is here too.
	local C, zone = Codex(), K.GetUnitZone and K.GetUnitZone("player")
	for _, id in ipairs(K.GetLogQuests and K.GetLogQuests() or {}) do
		id = type(id) == "table" and id.id or id
		local rec = C and C.Quest and C.Quest(id)
		local xp = rec and percent(rec, p.level)
		-- A quest no guide of the route plans is the player's own with Autopilot on (Core/OffGuide.lua): its work is no
		-- work of the route here. Its hand-in, once finished, still pays and stays.
		-- Nor is a dungeon's own quest unfinished: a run inside finishes it (Lookup.DungeonOwn), not time spent here.
		local OG = ns.OffGuide
		local ready = K.IsQuestReadyForTurnIn and K.IsQuestReadyForTurnIn(id)
		if xp and not named[id] and zone and rec.zone == zone and (ready or not ((OG and OG.Ignores(id)) or ns.Lookup.DungeonOwn(id))) then
			quests[#quests + 1] = { xp = xp, secs = ready and Places.HANDIN_SECS or Places.WORK_SECS, level = rec.level, id = id }
		end
	end
	if #quests == 0 then return nil end
	local name = g and (g.title or g.id) or "your quests"
	return { id = "plan", kind = "plan", name = name, tripSecs = quests[1].guide and guideSecs or 0, quests = quests }
end

---------------------------------------------------------------------------
-- The places
---------------------------------------------------------------------------

-- Hubs of one zone: the giver with the most others within HUB_YARDS and everyone near it make a hub, the rest
-- go on. -> { { at = giver, quests = { ... } }, ... }, richest first
local function hubsOf(z)
	local left = {}
	for _, q in ipairs(z.quests) do left[#left + 1] = q end
	local hubs = {}
	while #left > 0 do
		local best, bestN
		for _, a in ipairs(left) do
			local n = 0
			for _, b in ipairs(left) do
				local d = direct(a.giver, b.giver)
				if d and d * RUN <= Places.HUB_YARDS then n = n + 1 end
			end
			if not bestN or n > bestN then best, bestN = a, n end
		end
		local hub, rest = { at = best.giver, quests = {} }, {}
		for _, q in ipairs(left) do
			local d = direct(best.giver, q.giver)
			if d and d * RUN <= Places.HUB_YARDS then
				hub.quests[#hub.quests + 1] = q
			else
				rest[#rest + 1] = q
			end
		end
		if #hub.quests == 0 then hub.quests, rest = { best }, {} end
		hubs[#hubs + 1] = hub
		left = rest
	end
	sort(hubs, function(a, b) return #a.quests > #b.quests end)
	return hubs
end

-- Coarse: a trip from the same 50 yards of ground within a minute is the plan already made (Nav.EstimateTravelCoarse),
-- so a look that ranks the same places from where the last one stood plans nothing (the Next stop look ran every 20
-- seconds, 12 plans each, in the StutterAlert report of 2026-12-04).
local function trip(from, to)
	if ns.TravelCost then
		local s = ns.TravelCost(nil, to, true)
		if s then return s end
	end
	return direct(from, to)
end

---------------------------------------------------------------------------
-- The guide for the level
---------------------------------------------------------------------------

-- The guide for the character's level once the open guide is behind them (Course.Standing.Behind), and the guide to
-- go on with (Engine.SuggestFor) is another one with work. A place of kind "guide" for ns.NextStop.Rank:
-- { id, kind, guide, name, zone, map, x, y, f, tripSecs, quests, from, lo, top, level }.
-- The one rule for "the character is past guide g, go on with this one": g is behind the character
-- (Course.Standing.Behind: past its top level, or outgrown), and the guide to go on with (Engine.SuggestFor) is another
-- one with work. Next stop's guide for the level (Places.LevelGuide) and the hand-over (Places.HandOff) read it.
-- -> id, guide, quests, at, lo, top, player | nil
function Places.LevelGuideFor(g)
	local E, St, G = ns.Engine, ns.Course and ns.Course.Standing, ns.Guides
	if not (g and St and E and E.SuggestFor and G and G.Get) then return nil end
	local p = ns.Compat.GetPlayerInfo()
	local state, lo, top = St.Level(g, p)
	if not St.Behind(state) then return nil end
	local id = E.SuggestFor(g)
	local to = id and id ~= g.id and G.Get(id)
	if not to then return nil end
	local quests, at = guideWork(to, ns.Lookup.PlayerInfo())
	if #quests == 0 or not at then return nil end
	return id, to, quests, at, lo, top, p
end

-- The one hand-over rule for a guide that opens by itself (the routing review of 2026-12-02, finding 6): the login's
-- pick (Engine.StartingGuide) and the guide a finished guide hands off to (Engine.lua, the guide end) read it. Next
-- stop applies the same bar in its ranking (NextStop.Rank: the guide for the level against the plan).
-- The guide for the level (Places.LevelGuideFor) replaces g when g is outgrown, or g has no work left, or the guide
-- for the level pays NextStop.LEAVE_MARGIN times what g's own work pays. Both are measured by one yardstick
-- (guideWork, NextStop.Entry). So a pick that holds the character's quests and still pays is kept, and the login
-- never opens a guide that Next stop leaves a moment later. -> id | nil
function Places.HandOff(g)
	local id, _, quests, at, _, _, p = Places.LevelGuideFor(g)
	if not id then return nil end
	if ns.Engine.Outgrown(g, p) then return id end
	local NS, me = ns.NextStop, ns.PlayerPoint and ns.PlayerPoint() or nil
	local info = ns.Lookup.PlayerInfo()
	local mine, mineAt = guideWork(g, info)
	if #mine == 0 or not mineAt then return id end
	local state = { level = info.level, hardcore = ns.FastestXP and ns.FastestXP.Hardcore() }
	local keep = NS.Entry(state, { quests = mine }, trip(me, mineAt) or 0)
	local go = NS.Entry(state, { quests = quests }, trip(me, at) or 0)
	return go.rate >= keep.rate * NS.LEAVE_MARGIN and id or nil
end

function Places.LevelGuide()
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	local id, to, quests, at, lo, top, p = Places.LevelGuideFor(g)
	if not id then return nil end
	return { id = "guide:" .. id, kind = "guide", guide = id, name = to.title or id, zone = ns.Compat.GetMapName(at.map) or "?",
		map = at.map, x = at.x, y = at.y, f = at.f,
		tripSecs = trip(ns.PlayerPoint and ns.PlayerPoint() or nil, at) or 0, quests = quests, from = g.id, lo = lo, top = top,
		level = p.level }
end

local function mapName(map)
	return ns.Compat.GetMapName(map) or "?"
end

-- The dungeons the character can run for their quests (Dungeons/XP.lua: the quests ready to take or in the log, in
-- levels; kills are not counted, so the XP is a floor), each a place with one "quest" of that XP. The dungeon list is
-- the maintainer's, read only; Rank leaves them out when the player has no group and "Dungeons in my route" is Skip.
local function dungeonPlaces(p, from)
	local D = ns.Dungeons
	if not (D and D.List and D.QuestXP and D.Entrance) then return {} end
	local ok, list = pcall(D.List)
	if not ok then return {} end
	local out = {}
	for _, d in ipairs(list) do
		local low = d.minLevel or 99
		if d.kind == "dungeon" and low <= p.level + Places.DUNGEON_ABOVE and (d.maxLevel or 99) >= p.level then
			local okq, sum = pcall(D.QuestXP, d.key, p)
			local ready = okq and sum and sum.ready
			local n = sum and sum.groups and sum.groups.ready and sum.groups.ready.n or 0
			local map, x, y, f = D.Entrance(d.key)
			if ready and (ready.levels or 0) > 0 and map and x and y then
				local at = { map = map, x = x, y = y, f = f }
				local secs = trip(from, at)
				if secs then
					out[#out + 1] = {
						id = "dungeon:" .. tostring(d.key), kind = "dungeon", name = d.name, map = map, x = x, y = y, f = f,
						tripSecs = secs, zone = mapName(map), count = n,
						quests = { { xp = ready.levels * 100, secs = Places.DUNGEON_SECS, level = d.minLevel or p.level } },
					}
				end
			end
		end
	end
	return out
end

function Places.Build(from, guide)
	if not Places.Ready() then return nil end
	from = from or ns.PlayerPoint()
	local out, here = {}, nil
	local mine = from and from.map
	local ranked = {}
	for _, z in pairs(state.zones) do
		-- A zone's quests do not change until the next scan, so its hubs are built once (z.hubs) and read after.
		local hubs = z.hubs or hubsOf(z)
		z.hubs = hubs
		ranked[#ranked + 1] = { z = z, hubs = hubs, d = from and direct(from, hubs[1].at) or 0 }
	end
	sort(ranked, function(a, b)
		if a.d ~= b.d then return (a.d or 0) < (b.d or 0) end
		return a.z.map < b.z.map
	end)
	for i, e in ipairs(ranked) do
		local z, hubs = e.z, e.hubs
		-- Quests the player took since the scan are not offered again; a hub or zone with none left is not a place.
		local live = Places.Live(z.quests)
		if #live == 0 then
			hubs = {}
		elseif #live < #z.quests then
			local kept = {}
			for n, hub in ipairs(hubs) do
				local q = Places.Live(hub.quests)
				if #q > 0 then kept[#kept + 1] = { at = hub.at, quests = q, n = n } end
			end
			hubs = kept
		end
		if #hubs == 0 then
			-- Nothing left to pick up here.
		elseif z.map == mine then
			-- The zone the player is in: a place for each hub, so the next hub is a candidate.
			for h, hub in ipairs(hubs) do
				local d = from and direct(from, hub.at)
				local place = {
					id = "hub:" .. z.map .. ":" .. (hub.n or h), kind = "hub", name = hub.at.name, map = z.map, x = hub.at.x, y = hub.at.y,
					f = hub.at.f, tripSecs = d or 0, quests = hub.quests, stops = hub.quests, zone = mapName(z.map),
				}
				if d and d * RUN <= Places.HUB_YARDS then
					place.tripSecs = 0
					here = place
				end
				out[#out + 1] = place
			end
		else
			local at = hubs[1].at
			local secs = i <= Places.NEAREST and trip(from, at) or e.d
			-- The guide's own arrow is in this zone and nearer than the richest hub: it is the way in.
			local via = guide and guide.map == z.map and located(guide) and guide.secs and (not secs or guide.secs < secs)
			if via then at, secs = guide, guide.secs end
			if secs then
				-- What the trip delivers is the richest hub's quests: the place is ranked by them, and the card counts them
				-- (the routing review of 2026-12-02, finding 7). The walk between this zone's other hubs is not free, so
				-- their quests are not counted until the player is there and each hub is its own place.
				out[#out + 1] = {
					id = "zone:" .. z.map, kind = "zone", name = mapName(z.map), map = z.map, x = at.x, y = at.y, f = at.f,
					tripSecs = secs, quests = hubs[1].quests, stops = hubs[1].quests, zone = mapName(z.map), viaGuide = via or nil,
				}
			end
		end
	end
	for _, d in ipairs(dungeonPlaces(ns.Lookup.PlayerInfo(), from)) do out[#out + 1] = d end
	return out, here
end
