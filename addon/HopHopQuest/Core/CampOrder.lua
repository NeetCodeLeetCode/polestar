-- The camp kind of our own guide (Core/OwnGuide.lua): goals whose primary camps the camp sim picked. The arrow ranks a
-- goal's camps by distance plus the walk a small camp adds (Spots.campYards), from the spawns of the data alone; the
-- camp sim also plays respawns, other players and the step's whole tour, so its pick still narrows the camps. It keeps
-- the camps that finish the step soonest as the goal's camps and turns the others into alternatives (the arrow takes
-- them only on a manual move). The data (Core/CampOrderData.lua) comes from tools/camp-order.js.
--
-- A pick applies only when all of these hold:
--   * the switches "HopHopQuest Plus guide" and "Pick the guide's best camps" are on when the steps are read in;
--   * the goal's packed spots hash to the pick's guard (a regenerated guide keeps its own camps);
--   * every primary index is a spot of the goal.
-- Apply only notes the pick. The goal's packed string stays as it is: when the goal's spots are first read
-- (Guides.OwnSpots, called by the packed reader of Core/Guides.lua), the goal gets its own copy of the shared list with
-- the alternative flags of the pick, so no other goal changes and no string is built. A primary camp the 2 minute camp
-- release leaves (Own.campRelease, Core/Engine.lua) is noted (CampOrder.NoteDry) for the routing report: play data
-- then says whether the data's dense camp is a crowded one.

local ADDON, ns = ...

local CampOrder = { id = "camps" }
ns.CampOrder = CampOrder

local applied = {} -- guide id -> { goals, seconds }
local mine = setmetatable({}, { __mode = "k" }) -- goal -> { [spot index] = true } its primary camps
local dry = {} -- the last DRY_KEEP primary camps left for want of progress: { time, guide, key, spot, seconds }
local DRY_KEEP = 8

-- The same polynomial hash tools/camp-order.js computes over a goal's packed spots.
local function sig(text)
	local h = 7
	for i = 1, #text do h = (h * 31 + text:byte(i)) % 2147483647 end
	return h
end

local function num(v) return tostring(tonumber(v)) end

local function keyOf(goal)
	return tostring(goal.t) .. ":" .. tostring(goal.quest) .. ":" .. tostring(goal.oi or 1)
end

-- The spots in a packed string: its records, split by ";".
local function count(packed)
	local n, at = 1, 0
	while true do
		at = packed:find(";", at + 1, true)
		if not at then return n end
		n = n + 1
	end
end

-- The records of a guide's data string, read by byte so no string is made (the guide pack loads with the collector
-- stopped, and every new string counts): calls fn(t, nums) per record, nums = { quest, objective, sig, seconds,
-- spot index, ... }. tools/camp-order.js writes the format.
local TYPE = { [107] = "kill", [99] = "collect" } -- k, c
local function eachRecord(text, fn)
	local i, len = 1, #text
	while i <= len do
		local t = TYPE[text:byte(i)]
		local nums, v, has = {}, 0, false
		i = i + 1
		while i <= len do
			local b = text:byte(i)
			i = i + 1
			if b >= 48 and b <= 57 then
				v, has = v * 10 + b - 48, true
			else
				if has then nums[#nums + 1] = v end
				v, has = 0, false
				if b == 59 then break end -- ";"
			end
		end
		if has then nums[#nums + 1] = v end
		if t and #nums >= 5 then fn(t, nums) end
	end
end

local function primaryOf(nums)
	local out = {}
	for k = 5, #nums do out[#out + 1] = nums[k] end
	return out
end

-- The picks of guide `id`: { { key, sig, seconds, primary = { index, ... } } }, for the tests and the report.
function CampOrder.Entries(id)
	local out = {}
	eachRecord(ns.CampOrderData and ns.CampOrderData[id] or "", function(t, nums)
		out[#out + 1] = { key = t .. ":" .. nums[1] .. ":" .. nums[2], sig = nums[3], seconds = nums[4], primary = primaryOf(nums) }
	end)
	return out
end

function CampOrder.On()
	return ns.Fork.On("guideOrder") and ns.Fork.On("campOrder")
end

-- Applies the picks of guide `def` to `steps` (in place). Returns how many goals changed.
function CampOrder.Apply(def, steps)
	applied[def.id] = nil
	local text = ns.CampOrderData and ns.CampOrderData[def.id]
	if not text then return 0 end
	local byQuest = {} -- quest -> { nums, ... } with the type in nums.t
	if CampOrder.On() then
		eachRecord(text, function(t, nums)
			nums.t = t
			local list = byQuest[nums[1]] or {}
			list[#list + 1] = nums
			byQuest[nums[1]] = list
		end)
	end
	local n, seconds = 0, 0
	for _, step in ipairs(steps) do
		for _, goal in ipairs(step.goals or {}) do
			if mine[goal] then
				mine[goal] = nil -- a pick of an earlier read, with the switch on then
				if rawget(goal, "spots") ~= nil then rawset(goal, "spots", nil) end
			end
			local packed = rawget(goal, "spotsPacked")
			local list = packed and goal.quest and byQuest[goal.quest]
			for _, e in ipairs(list or {}) do
				if e.t == goal.t and e[2] == (goal.oi or 1) and sig(packed) == e[3] then
					local keep, have, ok = {}, count(packed), true
					for k = 5, #e do
						if e[k] < 1 or e[k] > have then ok = false end
						keep[e[k]] = true
					end
					if ok then
						mine[goal] = keep
						if rawget(goal, "spots") ~= nil then rawset(goal, "spots", nil) end -- read again through Guides.OwnSpots
						n, seconds = n + 1, seconds + e[4]
					end
				end
			end
		end
	end
	if n > 0 then applied[def.id] = { goals = n, seconds = seconds } end
	return n
end

-- The spots of a picked goal: a copy of the shared list `spots` with the pick's alternative flags. nil when the goal
-- has no pick (it keeps the shared list).
function CampOrder.Spots(goal, spots)
	local keep = mine[goal]
	if not keep then return nil end
	local out = {}
	for i, s in ipairs(spots) do
		local c = setmetatable({}, getmetatable(s))
		for k, v in pairs(s) do c[k] = v end
		c.alt = not keep[i] or nil
		out[i] = c
	end
	return out
end
ns.Guides.OwnSpots = CampOrder.Spots

-- Notes a primary camp of `goal` the camp release left after `seconds` with no progress (one line a camp and goal).
function CampOrder.NoteDry(goal, spot, seconds)
	local own = false
	for _, s in ipairs(mine[goal] and goal.spots or {}) do
		if s == spot and not s.alt then own = true end
	end
	if not own then return false end
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	table.insert(dry, 1, { time = GetTime and GetTime() or 0, guide = g and g.id, key = keyOf(goal), spot = num(spot.x) .. "," .. num(spot.y), seconds = seconds })
	dry[DRY_KEEP + 1] = nil
	return true
end

-- What the routing report lists: the guides changed this session { { id, goals, seconds } } and the dry notes.
function CampOrder.Applied()
	local out = {}
	for id, a in pairs(applied) do out[#out + 1] = { id = id, goals = a.goals, seconds = a.seconds } end
	table.sort(out, function(x, y) return x.id < y.id end)
	return out
end

function CampOrder.Dry() return dry end

ns.OwnGuide.AddKind(CampOrder)
