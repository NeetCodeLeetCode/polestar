-- Next stop: where to go next for the most XP for each minute, at the scale of a hub, a zone or a dungeon.
-- Plain numbers only: no game calls, no writes, no settings read. The caller (the card, UI/NextStopCard.lua) builds the
-- places from the game's data and passes the player's state; this file ranks them.
--
--   NS.Rank(state, places) -> { ranked = { entry, ... }, top = entry | nil, stay = entry | nil }
--
-- state:
--   level          the player's level
--   hardcore       true: leave out quests and places more than NS.HC_ABOVE levels above the player, and escorts the caller marks (Places.Scan has no escort flag yet)
--   group          the players in the party, the player included
--   dungeons       "skip" | anything else: the player's answer to "Dungeons in my route"
--   here           the place the player is in (an entry of `places`), or nil: staying there is the first choice
--   plan           the plan the player is on (Places.Plan: the open guide's steps from the live step, and the log's open
--                  quests in this zone), a place of kind "plan", or nil. Staying is the better of `here` and `plan`, so
--                  "nothing to pick up here" is never "nothing to do here" while the guide or the log has work.
--   guideMap       the map of the zone the open guide plays in, or nil: set only while that guide fits the level
--   levelGuide     the guide for the character's level once the open guide is behind them (Places.LevelGuide), a place
--                  of kind "guide", or nil
-- places: { { id, kind = "hub" | "zone" | "dungeon", name, tripSecs, quests = { quest, ... } }, ... }
-- quest:  { xp, secs, level, escort, count }   xp: percent of a level the quest pays at the player's level (the caller's
--                                       number, so a grey quest is 0); secs: the time its work takes; level: its level;
--                                       count: how many quests it stands for (the plan's guide part sums them), 1 when nil
-- entry:  { place, xp, minutes, rate, reason, quests }   rate: percent of a level for each minute, trip and work together
--
-- Rules:
--   Finish the hub before leaving it: the top is another place only when its rate is NS.LEAVE_MARGIN times the rate of
--   staying or more. With nothing left to do here, any place with a rate beats staying.
--   A place within NS.NEAR_SECS of walking counts like staying: a far best place is the top only when its rate is
--   NS.LEAVE_MARGIN times the rate of the best near place or more.
--   A dungeon is a candidate only with NS.GROUP_MIN players, or when `dungeons` is not "skip".
--   The open guide first: with `guideMap`, a place in another zone is the top only when its rate is NS.LEAVE_MARGIN
--   times the rate of the best place in the guide's zone or more. Else the top is that place, with reason NS.GUIDE, and
--   the card stays quiet: the guide the player chose already leads to a plan that pays about as much.
--   The guide for the level first: with `levelGuide`, a place in the world is the top only when its rate is
--   NS.LEAVE_MARGIN times the guide's or more. Else the guide is the top (reason NS.LEVEL) when it clears staying.
--   Hardcore: the filter above, forced, whatever the caller passes.
-- The numbers are first guesses. The speed test and the in-game test set them.

local ADDON, ns = ...
local ipairs, tostring, table = ipairs, tostring, table

local NS = {}
ns.NextStop = NS

NS.LEAVE_MARGIN = ns.Bar.LEAVE -- the next place must be this many times as good as staying
NS.NEAR_SECS = ns.Bar.NEAR_PLACE_SECS -- a place this near (the trip in seconds) is not left for a far one that pays less than the margin
NS.GROUP_MIN = 3 -- players that make a dungeon a candidate by themselves
NS.HC_ABOVE = 2 -- levels above the player a Hardcore character takes at most

-- reason: why the entry is where it is in the ranking
-- best: the best rate. near: a near place that wins over a far best one. guide: the open guide's own zone.
-- level: the guide for the character's level (state.levelGuide) wins over a place in the world.
NS.STAY, NS.LEAVE, NS.BEST, NS.NEXT, NS.NEAR, NS.GUIDE = "stay", "leave", "best", "next", "near", "guide"
NS.LEVEL = "level"

-- A place's work: the quests that pass the player's filters, in XP and seconds.
local function work(state, place)
	local xp, secs, n = 0, 0, 0
	for _, q in ipairs(place.quests or {}) do
		local ok = (q.xp or 0) > 0
		if ok and state.hardcore then
			ok = not q.escort and (q.level or 0) <= (state.level or 0) + NS.HC_ABOVE
		end
		if ok then
			xp, secs, n = xp + q.xp, secs + (q.secs or 0), n + (q.count or 1)
		end
	end
	return xp, secs, n
end

local function allowed(state, place)
	if place.kind ~= "dungeon" then return true end
	return (state.group or 1) >= NS.GROUP_MIN or state.dungeons ~= "skip"
end

local function entry(state, place, trip)
	local xp, secs, n = work(state, place)
	local minutes = ((trip or place.tripSecs or 0) + secs) / 60
	return { place = place, xp = xp, minutes = minutes, rate = minutes > 0 and xp / minutes or 0, quests = n }
end

-- A place's entry: its work's XP for each minute, the trip included. The hand-over (Places.HandOff) measures by it too.
NS.Entry = entry

-- The best place, or the best near place when the best is far and does not pay NS.LEAVE_MARGIN times as much.
local function nearer(ranked, best)
	if not best or (best.place.tripSecs or 0) <= NS.NEAR_SECS then return best end
	for _, e in ipairs(ranked) do
		if e ~= best and (e.place.tripSecs or 0) <= NS.NEAR_SECS then
			if best.rate < e.rate * NS.LEAVE_MARGIN then return e end
			break
		end
	end
	return best
end

-- The best ranked place in the zone of the open guide (state.guideMap), or nil.
local function guideEntry(state, ranked)
	if not state.guideMap then return nil end
	for _, e in ipairs(ranked) do
		if e.place.map == state.guideMap and e.place.kind ~= "dungeon" then return e end
	end
	return nil
end

function NS.Rank(state, places)
	local ranked = {}
	for _, place in ipairs(places or {}) do
		if place ~= state.here and allowed(state, place) then
			local e = entry(state, place)
			if e.quests > 0 then ranked[#ranked + 1] = e end
		end
	end
	-- A tie goes to the shorter trip, then to the id, so the answer is the same on every machine.
	table.sort(ranked, function(a, b)
		if a.rate ~= b.rate then return a.rate > b.rate end
		if (a.place.tripSecs or 0) ~= (b.place.tripSecs or 0) then return (a.place.tripSecs or 0) < (b.place.tripSecs or 0) end
		return tostring(a.place.id) < tostring(b.place.id)
	end)
	local stay = state.here and entry(state, state.here, 0) or nil
	if stay and stay.quests == 0 then stay = nil end
	-- The plan the player is on counts as staying when it pays more: another place must pay NS.LEAVE_MARGIN times it.
	local plan = state.plan and entry(state, state.plan) or nil
	if plan and plan.quests > 0 and (not stay or plan.rate > stay.rate) then stay = plan end
	local top, how
	if stay then
		stay.reason = NS.STAY
		local best = nearer(ranked, ranked[1])
		if best and best.rate >= stay.rate * NS.LEAVE_MARGIN then top, how = best, NS.LEAVE else top = stay end
	else
		top = nearer(ranked, ranked[1])
		how = top and (top == ranked[1] and NS.BEST or NS.NEAR)
	end
	-- The guide for the level first: a place in the world is the top only when it pays NS.LEAVE_MARGIN times what that
	-- guide pays. Else that guide is, when it clears staying as any place must.
	local level = state.levelGuide and entry(state, state.levelGuide) or nil
	if level and level.quests > 0 then
		ranked[#ranked + 1] = level
		local clears = not stay or level.rate >= stay.rate * NS.LEAVE_MARGIN
		if how and top.rate < level.rate * NS.LEAVE_MARGIN then
			if clears then top, how = level, NS.LEVEL else top, how = stay, nil end
		elseif not how and clears then
			top, how = level, NS.LEVEL
		end
	end
	-- The open guide first: another zone must pay NS.LEAVE_MARGIN times what the guide's own zone pays.
	local own = how and how ~= NS.LEVEL and guideEntry(state, ranked)
	if own and top.place.map ~= state.guideMap and top.rate < own.rate * NS.LEAVE_MARGIN then top, how = own, NS.GUIDE end
	if how then top.reason = how end
	for _, e in ipairs(ranked) do
		if not e.reason then e.reason = NS.NEXT end
	end
	if stay then table.insert(ranked, 1, stay) end
	-- the top first, the rest by rate
	if top and top ~= ranked[1] then
		for i, e in ipairs(ranked) do
			if e == top then table.remove(ranked, i) break end
		end
		table.insert(ranked, 1, top)
	end
	return { ranked = ranked, top = top, stay = stay }
end
