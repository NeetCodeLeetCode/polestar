-- Free mode's look-ahead for the "most XP a minute" pick (Free.lua's pick rule calls it). The best rate is a
-- good first pick on its own, but it can strand the quests after it: a first quest away from the rest costs
-- a walk back. For each of the first few candidates this plays the whole log out (the player takes that quest
-- first, then the best rate from stop to stop, hand-ins included) and keeps the candidate whose log pays its XP
-- soonest: the XP-weighted mean second of its hand-ins. The rate's own first quest stays unless another saves
-- MARGIN seconds. Walking is the straight-line estimate Free.lua ranks with (ns.DirectTravelCost); the real
-- route to the first quest is the Engine's.
--
--   Tour.Order(rows, from, last, handSeconds, bar) -> rows in the order that plays out | nil
--     rows: the quests of one tier, the rate's order, each { quest, xp, effort, ready, place, endp }
--           (place: its next stop; endp: where it is handed in, nil when ready or unknown)
--     from: the player's point; last: the quest that was first in the last plan (it keeps its place unless
--     another saves more than HOLD seconds); handSeconds: the work of a hand-in; bar: the quests that do not
--     come first now (Turn.lua), a set by quest.

local ns = HopHopQuest

local Tour = {}
ns.FreeTour = Tour

local table, min, max = table, math.min, math.max
local direct = ns.DirectTravelCost
local CROSS = ns.TRAVEL_CROSS_CONTINENT or 3600

local CANDIDATES = 8 -- first quests played out
local HOLD = 10 -- seconds
local MARGIN = 30 -- seconds

-- Seconds between two points, as Free.lua's walk estimate falls back to; kept per call, as a plan asks the
-- same pairs many times.
local function distance(memo, a, b)
	if not (a and b) then return CROSS end
	local from = memo[a]
	if not from then
		from = {}
		memo[a] = from
	end
	local d = from[b]
	if d == nil then
		d = direct(a, b) or CROSS
		from[b] = d
	end
	return d
end

-- The XP-weighted mean second the quests are handed in, with quest `first` taken first, and the quests in
-- the order the player reaches them.
local function playOut(rows, first, from, hand, memo)
	local tasks, weight, seq, seen = {}, 0, {}, {}
	for _, r in ipairs(rows) do
		tasks[#tasks + 1] = { r = r, at = r.place, work = r.ready and hand or r.effort, last = r.ready or not r.endp, next = r.endp }
		weight = weight + (r.xp or 0) + 1
	end
	local at, t, cost, forced = from, 0, 0, first
	while #tasks > 0 do
		local pick, best
		for i, k in ipairs(tasks) do
			if not forced or k.r == forced then
				local rate = (k.r.xp or 0) * 60 / max(1, distance(memo, at, k.at) + k.work)
				if not best or rate > best then pick, best = i, rate end
			end
		end
		forced = nil
		local k = table.remove(tasks, pick)
		t = t + distance(memo, at, k.at) + k.work
		at = k.at
		if not seen[k.r] then
			seen[k.r] = true
			seq[#seq + 1] = k.r
		end
		if k.last then
			cost = cost + ((k.r.xp or 0) + 1) * t / weight
		else
			tasks[#tasks + 1] = { r = k.r, at = k.next, work = hand, last = true }
		end
	end
	return cost, seq
end

function Tour.Order(rows, from, last, hand, bar)
	if not from or #rows < 2 then return nil end
	local memo, costs, seqs, bestRow, best = {}, {}, {}, nil, nil
	for i = 1, min(#rows, CANDIDATES) do
		-- A barred quest is no candidate for first (the rate's own first quest always is: Order.Sort put it there).
		if i == 1 or not (bar and bar[rows[i].quest]) then
			local c, seq = playOut(rows, rows[i], from, hand, memo)
			costs[rows[i]], seqs[rows[i]] = c, seq
			if not best or c < best then bestRow, best = rows[i], c end
		end
	end
	if costs[rows[1]] - best <= MARGIN then bestRow, best = rows[1], costs[rows[1]] end
	for r, c in pairs(costs) do
		if r.quest == last and c <= best + HOLD then return seqs[r] end
	end
	return seqs[bestRow]
end

-- The rows Order.Sort ordered, with the first tier's quests in the order that plays out (Tour.Order); the pinned
-- quest stays first. Free.lua calls it for the most XP a minute order only.
function Tour.Sort(rows, from, last, pin, bar)
	local top = rows[1]
	if not (top and top.tier == 0) then return rows end -- Order.tierOf: 0 is a quest placed on this continent (upstream 0.5.1 has no level tier)
	local group, rest = {}, {}
	for _, r in ipairs(rows) do
		if r.tier == top.tier then group[#group + 1] = r else rest[#rest + 1] = r end
	end
	local looked = Tour.Order(group, from, last, ns.FreeOrder.EFFORT.ready, bar)
	if not looked then return rows end
	for _, r in ipairs(rest) do looked[#looked + 1] = r end
	if pin then
		for i, r in ipairs(looked) do
			if r.quest == pin then
				table.remove(looked, i)
				table.insert(looked, 1, r)
				break
			end
		end
	end
	return looked
end
