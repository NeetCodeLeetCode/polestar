-- The Course's index of a guide: what the runtime needs to know about the guide's steps and quests, read once from
-- the compiled data and kept (a pure function of the steps; no game calls, no writes). Six places of the Engine
-- and the fork's planners each rebuilt parts of this; they can ask here.
--
--   Index.Of(guide) -> idx        built on the first call, kept until Index.Forget(guide)
--   idx.keys[s]      the stable key of step s: "<kind>:<what>" of its first goal, "#2", "#3" for a repeat
--   idx.byKey[key]   the step with that key
--   idx.quests[q]    { accept = { s, g }, turnin = { s, g }, work = { { s, g }, ... }, pre = { q, ... } }
--                    the first accept and hand-in of quest q in the guide, every goal of its work, its prerequisites
--   idx.walls[s]     why the order cannot move step s: "when", "skipto", "kind <t>", "escort", "timed", "group", "either"
--                    (what the step reorder reads as a step that never moves; nil: the step may move)
--   Index.Key(step, seen) -> key     the key of one step (seen: the keys given so far, to number repeats)
--   Index.Wall(step) -> reason | nil
--
-- The key does not change when the steps around it move, so a saved choice, a baked walk or a Course move can name a
-- step in a way that outlives a reorder of the guide.

local ADDON, ns = ...
local type, tostring, ipairs, pairs = type, tostring, ipairs, pairs

local Index = {}
ns.Course = ns.Course or {}
ns.Course.Index = Index

-- The goals that are work on a quest's objective.
Index.WORK = { kill = true, collect = true, interact = true, use = true, complete = true, cast = true, talk = true, explore = true }
-- The goals a step may hold and still be moved (the step reorder's list, Engine Own.ORDER_KINDS).
Index.MOVES = { accept = true, turnin = true, kill = true, collect = true, interact = true, talk = true, goto = true, note = true, complete = true, use = true }

local cache = setmetatable({}, { __mode = "k" })

function Index.Wall(step)
	if step.when ~= nil then return "when" end
	if step.skipto ~= nil then return "skipto" end
	for _, goal in ipairs(step.goals or {}) do
		if not Index.MOVES[goal.t] then return "kind " .. tostring(goal.t) end
		if goal.escort then return "escort" end
		if goal.limit then return "timed" end
		if goal.group then return "group" end
		if goal.either then return "either" end
	end
	return nil
end

function Index.Key(step, seen)
	local goal = step.goals and step.goals[1]
	local what = goal and (goal.quest or goal.npc or goal.area or goal.node or goal.text or goal.label) or step.title or ""
	local key = (goal and goal.t or "step") .. ":" .. tostring(what)
	if seen then
		local n = (seen[key] or 0) + 1
		seen[key] = n
		if n > 1 then key = key .. "#" .. n end
	end
	return key
end

function Index.Build(guide)
	local idx = { keys = {}, byKey = {}, quests = {}, walls = {} }
	local seen = {}
	for s, step in ipairs(guide.steps or {}) do
		local key = Index.Key(step, seen)
		idx.keys[s], idx.byKey[key] = key, s
		idx.walls[s] = Index.Wall(step) or nil
		for g, goal in ipairs(step.goals or {}) do
			local q = goal.quest
			if q then
				local e = idx.quests[q]
				if not e then
					e = { work = {} }
					idx.quests[q] = e
				end
				if goal.t == "accept" then
					e.accept = e.accept or { s, g }
					if goal.pre and not e.pre then
						e.pre = {}
						for i, p in ipairs(goal.pre) do e.pre[i] = p end
					end
				elseif goal.t == "turnin" then
					e.turnin = e.turnin or { s, g }
				elseif Index.WORK[goal.t] then
					e.work[#e.work + 1] = { s, g }
				end
			end
		end
	end
	return idx
end

function Index.Of(guide)
	if type(guide) ~= "table" then return nil end
	local idx = cache[guide]
	if not idx then
		idx = Index.Build(guide)
		cache[guide] = idx
	end
	return idx
end

function Index.Forget(guide)
	cache[guide] = nil
end
