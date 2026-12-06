-- The camp kind of our own guide (Core/OwnGuide.lua): goals whose primary camps the camp sim picked. The arrow ranks a
-- goal's camps by distance only, so a sparse camp near the player beats a dense one a little farther. The pick keeps
-- the camps that finish the step soonest as the goal's camps and turns the others into alternatives (the arrow takes
-- them only on a manual move). The data (Core/CampOrderData.lua) comes from tools/camp-order.js.
--
-- A pick applies only when all of these hold:
--   * the switches "Polestar Plus guide" and "Pick the guide's best camps" are on when the steps are read in;
--   * the goal's packed spots hash to the pick's guard (a regenerated guide keeps its own camps);
--   * every primary spot is still among the goal's spots.
-- The goal gets its own packed string (spot lists are shared by string), so no other goal changes. A primary camp the
-- 2 minute camp release leaves (Own.campRelease, Core/Engine.lua) is noted (CampOrder.NoteDry) for the routing report:
-- play data then says whether the data's dense camp is a crowded one.

local ADDON, ns = ...

local CampOrder = { id = "camps" }
ns.CampOrder = CampOrder

local applied = {} -- guide id -> { goals, seconds }
local mine = setmetatable({}, { __mode = "k" }) -- goal -> { ["x,y"] = true } its primary camps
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

-- The packed spots with the alternative field set from `primary` ("x,y" -> true); nil when a primary is missing.
local function repack(packed, primary)
	local out, found, want = {}, 0, 0
	for _ in pairs(primary) do want = want + 1 end
	for rec in packed:gmatch("[^;]+") do
		local f = {}
		for v in (rec .. ","):gmatch("([^,]*),") do f[#f + 1] = v end
		local own = primary[num(f[1]) .. "," .. num(f[2])]
		if own then found = found + 1 end
		for i = #f + 1, 6 do f[i] = "" end
		f[6] = own and "" or "1"
		while #f > 0 and f[#f] == "" do f[#f] = nil end
		out[#out + 1] = table.concat(f, ",")
	end
	if found ~= want then return nil end
	return table.concat(out, ";")
end

function CampOrder.On()
	return ns.Fork.On("guideOrder") and ns.Fork.On("campOrder")
end

-- Applies the picks of guide `def` to `steps` (in place). Returns how many goals changed.
function CampOrder.Apply(def, steps)
	applied[def.id] = nil
	local data = ns.CampOrderData and ns.CampOrderData[def.id]
	if not data or not CampOrder.On() then return 0 end
	local byKey = {}
	for _, e in ipairs(data) do byKey[e.key] = e end
	local n, seconds = 0, 0
	for _, step in ipairs(steps) do
		for _, goal in ipairs(step.goals or {}) do
			local packed = rawget(goal, "spotsPacked")
			local e = packed and byKey[keyOf(goal)]
			if e and sig(packed) == e.sig then
				local primary = {}
				for _, p in ipairs(e.primary) do primary[p] = true end
				local new = repack(packed, primary)
				if new then
					rawset(goal, "spotsPacked", new)
					rawset(goal, "spots", nil)
					mine[goal] = primary
					n, seconds = n + 1, seconds + (e.seconds or 0)
				end
			end
		end
	end
	if n > 0 then applied[def.id] = { goals = n, seconds = seconds } end
	return n
end

-- Notes a primary camp of `goal` the camp release left after `seconds` with no progress (one line a camp and goal).
function CampOrder.NoteDry(goal, spot, seconds)
	local own = mine[goal]
	if not (own and spot and spot.x and own[num(spot.x) .. "," .. num(spot.y)]) then return false end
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
