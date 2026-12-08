-- The order kind of our own guide (Core/OwnGuide.lua): runs of plain steps in the leveling guides whose written order walks farther than an order
-- that keeps every quest rule. tools/guide-order.js finds the runs and checks them for every race and class; its
-- Lua data (Core/GuideOrderData.lua) lists, per guide, each run's new order and the races it covers.
--
-- Core/OwnGuide.lua runs this kind: RegisterGuide (and Guides.Steps for a deferred guide) applies it once a guide's steps
-- are in, and Guides.Legs asks it for the baked legs, because a leg is the walk into a step from the step before it.
--
-- A run is moved only when all of these hold:
--   * the switch "HopHopQuest Plus guide" is on (Core/ForkFlags.lua) when the steps are read in;
--   * the guide still has the step count the tool saw, and every step of the run still has the goal types and ids
--     the tool saw (the guard: a regenerated guide keeps its written order);
--   * the character's race is one the run was checked for.
-- Only the order of the guide's steps changes; the steps themselves are the same tables. A switch turned off now
-- takes effect the next time the guide's steps are read in (a reload).

local ADDON, ns = ...

local GuideOrder = {}
ns.GuideOrder = GuideOrder

-- guide id -> { runs = { { from, to, order = { original index per position } } }, legs = filtered legs or nil }
local applied = {}

-- A step's signature: its goal types and ids, as tools/lib/guide-order/steps.js writes it.
local function signature(step)
	local parts = {}
	for i, goal in ipairs(step.goals or {}) do
		parts[i] = tostring(goal.t) .. tostring(goal.quest or goal.npc or goal.item or "")
	end
	return table.concat(parts, ",")
end

local function covers(run, race)
	for _, r in ipairs(run.races) do
		if r == race then return true end
	end
	return false
end

-- The guard of a run: the same polynomial hash tools/lib/guide-order/steps.js computes over its steps' signatures.
local function intact(run, steps)
	local h = 7
	for k = 1, #run.order do
		local step = steps[run.from + k - 1]
		if not step then return false end
		local text = (k > 1 and "|" or "") .. signature(step)
		for i = 1, #text do h = (h * 31 + text:byte(i)) % 2147483647 end
	end
	return h == run.sig
end

-- The runs of guide `id` that fit a character of `race` and still match `steps` (the guard), as
-- { { from, to, order, seconds } }. Reads only: GuideOrder.Apply moves them.
function GuideOrder.Runs(id, race, steps)
	local data = ns.GuideOrderData and ns.GuideOrderData[id]
	local out = {}
	if not data or data.n ~= #steps then return out end
	for _, run in ipairs(data.runs) do
		if covers(run, race) and intact(run, steps) then
			out[#out + 1] = { from = run.from, to = run.from + #run.order - 1, order = run.order, seconds = run.seconds }
		end
	end
	return out
end

-- Moves the runs that fit the character in `steps` (the guide's step list, changed in place). Returns how many
-- runs it moved.
function GuideOrder.Apply(def, steps)
	applied[def.id] = nil
	if not (ns.GuideOrderData and ns.GuideOrderData[def.id]) or not ns.Fork.On("guideOrder") then return 0 end
	-- A registration before the game knows the character (or in a test world without one) keeps the written order.
	local ok, info = pcall(ns.Compat.GetPlayerInfo)
	local moved = ok and info and GuideOrder.Runs(def.id, info.race, steps) or {}
	for _, run in ipairs(moved) do
		local first = {}
		for k = 1, #run.order do first[k] = steps[run.order[k]] end
		for k = 1, #run.order do steps[run.from + k - 1] = first[k] end
	end
	if #moved == 0 then return 0 end
	applied[def.id] = { runs = moved }
	return #moved
end

-- The baked legs of guide `id` for the order in use: a leg belongs to the step it was baked for, from the step
-- before it. A moved step keeps its leg only when the step before it is the one it had, and the step after a run
-- has a leg only when the run still ends on the step it ended on.
function GuideOrder.Legs(id, legs)
	local a = applied[id]
	if not (a and type(legs) == "table") then return legs end
	if a.legs then return a.legs end
	local kept = {}
	for s, leg in pairs(legs) do kept[s] = leg end
	for _, run in ipairs(a.runs) do
		for k, o in ipairs(run.order) do
			local p = run.from + k - 1
			local before = k > 1 and run.order[k - 1] or run.from - 1
			kept[p] = (before == o - 1) and legs[o] or nil
		end
		local last = run.order[#run.order]
		if last ~= run.to then kept[run.to + 1] = nil end
	end
	a.legs = kept
	return kept
end

-- What the routing report lists: { { id, runs, seconds } } for the guides moved this session.
function GuideOrder.Moved()
	local out = {}
	for id, a in pairs(applied) do
		local seconds = 0
		for _, run in ipairs(a.runs) do seconds = seconds + run.seconds end
		out[#out + 1] = { id = id, runs = #a.runs, seconds = seconds }
	end
	table.sort(out, function(x, y) return x.id < y.id end)
	return out
end

GuideOrder.id = "order"
ns.OwnGuide.AddKind(GuideOrder)
