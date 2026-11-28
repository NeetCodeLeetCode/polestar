-- Reroute: where a character that has played goes on in the guides when Polestar opens one for it (the login with no
-- guide open, the guide window's and the welcome's Start guide: Engine.StartingGuide). A first install on a level 34,
-- or a return after a while, has quests in its log. The leveling guide that holds the most of them, in reach of the
-- character's level, is where it was, and it goes on there. The addon's own pick (the race's first guide, caught up
-- from there, or the guide for the level) starts a character like that in a zone it left long ago, and it walks back
-- for quests it skipped. With fewer than R.MIN_HELD quests of one guide in the log, a character past its race's first
-- guide (Engine.Outgrown) with a log quest of a guide it outgrew starts in the guide for its level (Guides.Suggest):
-- the addon's own pick starts from the first guide, and its catch-up stops in that outgrown guide (a finished quest to
-- hand in), so the arrow leads back there. Else the addon's own pick stands, and its catch-up goes through the guides
-- to where the character is.
--
--   R.Starts(player, engine, guides) -> { entry, ... }   most held first, then the most left to do
--   R.Start(player, engine, guides) -> id | nil          the first of Starts when it holds R.MIN_HELD quests or more,
--                                                         else the guide for the level when the first guide is outgrown
--                                                         and an outgrown guide holds a log quest
--   R.Last() -> entry | nil   the last pick of Start, with `at` (GetTime()) and `level` (the guide for the level):
--                             the first-login card tells it
--
-- player: Compat.GetPlayerInfo()'s { level, faction, race, class }. engine, guides: the Engine (its ProgressOf and
-- Outgrown) and the guide registry (Guides), as the Engine holds them.
-- entry:  { id, held, share }   held: the character's log quests the guide has a goal for; share: how much of its
--                               route is done or in the log (Engine.ProgressOf)
--
-- A guide is in reach when its level range starts at most R.ABOVE levels above the character and the character has
-- not outgrown it (Engine.Outgrown), and it is a leveling guide for the character with quests left, of the pack the
-- suggestions come from (Guides.SuggestSource) or of ours.

local ADDON, ns = ...
local ipairs = ipairs

local R = {}
ns.Reroute = R

R.MIN_HELD = 3
R.ABOVE = 1

-- The quests a guide has a goal for, for the character: { quest, ... }, kept per guide and character.
local questsOf = setmetatable({}, { __mode = "k" })
local function quests(g, player, G)
	local key = (player.race or "") .. ":" .. (player.class or "")
	local c = questsOf[g]
	if c and c.key == key then return c.list end
	local list, seen = {}, {}
	for _, step in ipairs(G.Steps(g) or {}) do
		if G.Matches(step.only, player) then
			for _, goal in ipairs(step.goals or {}) do
				local q = goal.quest
				if q and not seen[q] and G.Matches(goal.only, player) then
					seen[q] = true
					list[#list + 1] = q
				end
			end
		end
	end
	questsOf[g] = { key = key, list = list }
	return list
end

-- A leveling guide for the character, of the suggestions' pack or of ours.
local function leveling(g, player, source, G)
	if g.pack ~= source and g.pack ~= "guides" then return false end
	return (g.category == nil or g.category == "Leveling") and G.GuideMatches(g, player)
end

local function inReach(g, player, source, E, G)
	if not leveling(g, player, source, G) then return false end
	local lo = G.Levels(g, player.faction)
	if (lo or 1) > (player.level or 1) + R.ABOVE then return false end
	return not E.Outgrown(g, player)
end

-- Whether a leveling guide the character outgrew has a goal for a quest in its log: the catch-up would stop there.
local function outgrownHolds(player, E, G)
	local C, source = ns.Compat, G.SuggestSource()
	for _, h in ipairs(G.List()) do
		local g = G.Get(h.id)
		if g and leveling(g, player, source, G) and E.Outgrown(g, player) then
			for _, q in ipairs(quests(g, player, G)) do
				if C.IsOnQuest(q) then return true end
			end
		end
	end
	return false
end

function R.Starts(player, E, G)
	local C = ns.Compat
	local out, source = {}, G.SuggestSource()
	for _, h in ipairs(G.List()) do
		local g = G.Get(h.id)
		if g and inReach(g, player, source, E, G) then
			local share, finished = E.ProgressOf(g)
			if not finished then
				local held = 0
				for _, q in ipairs(quests(g, player, G)) do
					if C.IsOnQuest(q) then held = held + 1 end
				end
				out[#out + 1] = { id = g.id, held = held, share = share, order = #out + 1 }
			end
		end
	end
	table.sort(out, function(a, b)
		if a.held ~= b.held then return a.held > b.held end
		if a.share ~= b.share then return a.share < b.share end
		return a.order < b.order
	end)
	return out
end

local last

function R.Start(player, engine, guides)
	local list = R.Starts(player, engine, guides)
	local top = list[1]
	if not (top and top.held >= R.MIN_HELD) then
		local first = guides.Get(guides.FirstGuide() or "")
		local fit = first and engine.Outgrown(first, player) and outgrownHolds(player, engine, guides) and guides.Suggest()
		local g = fit and guides.Get(fit)
		if not g then return nil end
		top = nil
		for _, e in ipairs(list) do
			if e.id == fit then top = e end
		end
		top = top or { id = fit, held = 0, share = (engine.ProgressOf(g)) }
		top.level = true
	end
	top.at = GetTime()
	last = top
	return top.id
end

function R.Last() return last end
