-- The XP a quest opens (fork): its own reward and the rewards of the follow-ups it leads to on the route, at the
-- character's level. One rule for every part of the fork that weighs a quest by its chain: the arrow planner, the
-- passed quests on the way and the guide order work.
--
--   ChainValue.Of(q, level, g) -> xp, quests
--     xp      quest q's XP plus the XP of every follow-up reached from q through the accepts of guide g and the
--             guides after it (Engine.ChainOf: an accept whose `preAll` holds q, or whose `pre` list holds q, the
--             client's "one of"), each quest once, at most ChainValue.DEPTH links deep. A quest already done adds
--             nothing, and nor does a follow-up the character cannot take (its accept's `only`).
--     quests  how many quests added XP (q included).
--   XP of a quest: floor(its Codex XP x Levels.Share(level, Levels.QuestLevel(quest, g))). A quest with no Codex
--   XP adds 0 and does not count. No projection of the level and no seconds: the value is what the quests pay now.
--
-- The guide chain on purpose, not the quest database's follow-ups: the value is what the route will take.

local ADDON, ns = ...
local floor, ipairs, type = math.floor, ipairs, type

local CV = {}
ns.ChainValue = CV

CV.DEPTH = 8

-- Per chain table (Engine.ChainOf's, rebuilt when the chain changes): quest -> { accept goal, ... } it opens.
local followers = setmetatable({}, { __mode = "k" })
local function opensOf(chain)
	local by = followers[chain]
	if by then return by end
	by = {}
	for _, goal in ipairs(chain.accepts or {}) do
		for _, list in ipairs(chain.pres[goal.quest] or {}) do
			for _, p in ipairs(list) do
				local t = by[p]
				if not t then
					t = {}
					by[p] = t
				end
				t[#t + 1] = goal
			end
		end
	end
	followers[chain] = by
	return by
end

-- Quest q's XP at `level`, or nil when the Codex has none.
local function xpOf(q, level, g)
	local Cx, Lv = ns.Codex, ns.Levels
	local rec = Cx and Cx.IsLoaded and Cx.IsLoaded() and Cx.Quest and Cx.Quest(q)
	local xp = type(rec) == "table" and type(rec.xp) == "number" and rec.xp > 0 and rec.xp
	if not xp then return nil end
	return floor(xp * (Lv and Lv.Share and Lv.Share(level, Lv.QuestLevel(q, g)) or 1))
end

function CV.Of(q, level, g)
	local E, C = ns.Engine, ns.Compat
	if not (q and level and g and E and E.ChainOf and C) then return 0, 0 end
	local chain = E.ChainOf(g)
	local opens = chain and opensOf(chain) or {}
	local player = C.GetPlayerInfo and C.GetPlayerInfo()
	local G = ns.Guides
	local seen, xp, quests = { [q] = true }, 0, 0
	local function add(id)
		if C.IsQuestCompleted and C.IsQuestCompleted(id) then return end
		local n = xpOf(id, level, g)
		if n then xp, quests = xp + n, quests + 1 end
	end
	add(q)
	local wave = { q }
	for _ = 1, CV.DEPTH do
		local nextWave = {}
		for _, p in ipairs(wave) do
			for _, goal in ipairs(opens[p] or {}) do
				local f = goal.quest
				if not seen[f] and (not (G and G.Matches and player) or G.Matches(goal.only, player)) then
					seen[f] = true
					add(f)
					nextWave[#nextWave + 1] = f
				end
			end
		end
		if #nextWave == 0 then break end
		wave = nextWave
	end
	return xp, quests
end
