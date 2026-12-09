-- The Course's one scorer: what a piece of work pays and what it costs, for every planner and every kind of work.
-- Plain numbers in, plain numbers out; the callers (the step reorder, the objective arrow, later the Course's own
-- head) read the game and pass what they read.
--
--   Score.Work(kills, ends, extra) -> seconds
--       The time model of data/codex/slow-quests.json (Core/SlowQuestList.lua): `kills` units of work (a kill, an item,
--       a use, a click) at KILL_MINUTES each, and the talk at the ends of a quest at half of BASE_MINUTES each. `extra`:
--       seconds more for each unit, the walk of a small camp (Course/CampModel.lua, through Own.workSecs), else 0.
--   Score.Units(kind, count) -> kills, ends
--       What one goal counts as: a hand-in or a pick-up is one end; a kill or a collect is `count` units (1 when the
--       goal has no count); a use, an interaction or a completion is one unit.
--   Score.Remaining(objectives) -> units
--       The units the open objectives of a quest still need: the count left of each, at least one each. A drop
--       objective (an item some creature carries) counts its items, as the guide's collect goals do.
--   Score.QuestXp(q, level, guide) -> xp | nil
--       The XP quest q pays a character of `level`: what the client says for a quest in the log, else the Codex's XP
--       at the share the quest's level leaves (Core/Levels.lua). One reading for every planner.
--   Score.Value(xp, xpMax, left, neutral, chain, finish) -> value, share
--       What finishing the work is worth in percent of a level: the quest's XP share (`neutral` when the XP is not
--       known), split over the objectives `left`; the last one also carries `chain` (the quest opens a pick-up the
--       guide takes soon) and `finish` (the log is nearly full) as multipliers. The second result is the share alone,
--       as the quest pays it: percent of a level, no split and no multiplier (what a toast says, as XP: share x xpMax / 100).
--
-- No game calls and no writes.

local ADDON, ns = ...
local Course = ns.Course
local tonumber, max, type, pcall = tonumber, math.max, type, pcall

local Score = {}
Course.Score = Score

function Score.Work(kills, ends, extra)
	local List = ns.SlowQuestList
	local kill, base = List and List.KILL_MINUTES or 0.25, List and List.BASE_MINUTES or 1
	return (kills * kill + ends * base / 2) * 60 + kills * (extra or 0)
end

function Score.Units(kind, count)
	if kind == "accept" or kind == "turnin" then return 0, 1 end
	if kind == "kill" or kind == "collect" then return tonumber(count) or 1, 0 end
	if kind == "use" or kind == "interact" or kind == "complete" then return 1, 0 end
	return 0, 0
end

function Score.Remaining(objectives)
	local units = 0
	for i = 1, objectives and #objectives or 0 do
		local o = objectives[i]
		if not o.finished then units = units + max(1, (tonumber(o.numRequired) or 1) - (tonumber(o.numFulfilled) or 0)) end
	end
	return max(1, units)
end

function Score.QuestXp(q, level, guide)
	if type(GetQuestLogRewardXP) == "function" then
		local ok, n = pcall(GetQuestLogRewardXP, q)
		if ok and type(n) == "number" and n > 0 then return n end
	end
	local Cx, Lv = ns.Codex, ns.Levels
	local rec = Cx and Cx.IsLoaded and Cx.IsLoaded() and Cx.Quest and Cx.Quest(q)
	if type(rec) == "table" and type(rec.xp) == "number" and rec.xp > 0 then
		local share = Lv and Lv.Share and Lv.Share(level or 1, Lv.QuestLevel(q, guide)) or 1
		return math.floor(rec.xp * share)
	end
	return nil
end

function Score.Value(xp, xpMax, left, neutral, chain, finish)
	local share = neutral
	if xp and xpMax > 0 then share = xp / xpMax * 100 end
	local value = share / left
	if left == 1 then value = value * (chain or 1) * (finish or 1) end
	return value, share
end
