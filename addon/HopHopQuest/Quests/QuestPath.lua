-- Where a quest in the log stands against the route (docs/QUEST-PATH.md): five states, one word and one icon each.
-- The rules live here, the quest log and tracker drawing in QuestPathMarks.lua.
--
--   QuestPath.On() -> bool            the fork switch (fork.questPath, "My features")
--   QuestPath.State(q) -> st | nil    quest q's standing, or nil when the route cannot say (no guide, a guide still
--                                     loading, a route choice ahead): the quest log then shows nothing, never a guess.
--     st = { state, code, step, guide, dungeon, level, text, pct }
--       state  "on"       the route hands it in (this guide, now or ahead), or a later pick-up needs it first
--              "later"    a later guide or another open tab's route hands it in
--              "dungeon"  only a dungeon run uses it (the dungeon route is held back, or the dungeon is skipped)
--              "off"      the route does not hand it in (passed, skipped or never in it) but it is still worth something
--              "skip"     the route does not hand it in and it is not worth it: grey for the character, a rare drop,
--                         low XP for the walk. These are what the Quest Room offers to abandon.
--       code   the reason: "now" | "future" | "opens" | "later" | "other" | "held" | "mark" | "missed" | "skipped"
--              | "unplanned" | "followup" | "grey" | "rare" | "low"
--       step   the step number the player counts (state "on", code "future"), else nil
--       guide  the title of the guide that hands it in later ("later"), or of the dungeon ("dungeon")
--       level  the character's level (code "grey")
--       text   Plan.Worth's own words for "skip" and "off" (already in the player's language), else nil
--       pct    percent of the character's level it pays now ("off"), else nil
--   QuestPath.Label(st) -> word       "on route" | "later" | "dungeon" | "off route" | "skip"
--   QuestPath.Icon(st, size) -> "|T...|t"   the state's icon at `size`, in the state's colour
--   QuestPath.Hover(st, q) -> { line, ... } the hover lines: the state and its reason, the ∞ line, the legend
--   QuestPath.Legend() -> text        the five icons and words, one line
--   QuestPath.Owns(q) -> bool         the switch is on and the state is known: the older "guide" mark and the
--                                     "kept for" text step back for q in the log and the tracker (the icon says more)
--   QuestPath.Invalidate()            forget the answers (the route, the level or the log changed)
--
-- Only the route's own answers are read (RoutePlan.GetTurnIn, LeftOut, Worth, Dungeons.QuestMark); nothing is
-- written and nothing is decided here that the Quest Room does not decide the same way (Plan.LeftOut is the one
-- reading of "the route leaves it out" for both). A change of the route only ever gives "off" ("skip" depends on the
-- quest alone and a level only goes up), so a reroute and its Back button never flip a verdict.

local ADDON, ns = ...
local L = ns.L

local QP = {}
ns.QuestPath = QP

local ipairs, type, floor, format, concat = ipairs, type, math.floor, string.format, table.concat

local NONE = {}

-- state -> { icon art in Media/UI, Theme colour, word }. The art is the addon's own; no new image.
local LOOK = {
	on = { art = "check", color = "success", word = function() return L["on route"] end },
	later = { art = "chevron-right", color = "accent", word = function() return L["later"] end },
	dungeon = { art = "icon-dungeon", color = "dungeon", word = function() return L["dungeon"] end },
	off = { art = "ring", color = "textDim", word = function() return L["off route"] end },
	skip = { art = "skip", color = "warning", word = function() return L["skip"] end },
}
local ORDER = { "on", "later", "dungeon", "off", "skip" }

function QP.On()
	return not ns.Fork or ns.Fork.On("questPath")
end

---------------------------------------------------------------------------
-- The rules
---------------------------------------------------------------------------

-- Whether the step the route hands q in at is held by a `when dungeon` answer (the dungeon route is held back, or the
-- player skipped that dungeon; or a `when !dungeon` step of a dungeon the player runs).
local function held(r)
	local g = r.guide and ns.Guides.Get(r.guide)
	local step = g and g.steps and g.steps[r.step]
	local E = ns.Engine
	for _, p in ipairs(step and step.when or NONE) do
		if p.k == "dungeon" and E and E.DungeonChosen and E.DungeonChosen(p.map) == (p.neg == true) then return true end
	end
	return false
end

local function dungeonName(mark)
	local D = ns.Dungeons
	local d = mark and D and D.Get and D.Get(mark.key)
	return d and d.name or nil
end

local function stepNumber(r)
	local E, g = ns.Engine, r.guide and ns.Guides.Get(r.guide)
	local n = r.step and E and E.StepNumberOf and g and E.StepNumberOf(g, r.step)
	return n or r.step
end

local function compute(q)
	local P, C, D = ns.RoutePlan, ns.Compat, ns.Dungeons
	if not (P and P.GetTurnIn and P.LeftOut) then return nil end
	local r = P.GetTurnIn(q)
	local s = r.status
	if s == "noGuide" or s == "choice" or s == "unloaded" then return nil end
	if s == "other" and (r.dungeon or r.pickupOnly) then return { state = "dungeon", code = "other", guide = r.title } end
	if s == "now" or s == "future" or s == "later" or s == "other" then
		if s ~= "other" and held(r) then return { state = "dungeon", code = "held", guide = dungeonName(D and D.QuestMark and D.QuestMark(q)) } end
		if s == "later" or s == "other" then return { state = "later", code = s, guide = r.title or r.guide } end
		return { state = "on", code = s, step = s == "future" and stepNumber(r) or nil }
	end
	local level = (C.GetPlayerInfo() or {}).level
	local why = P.LeftOut(q, r, level)
	if not why then return { state = "on", code = "opens" } end
	-- The Quest Room's own grouping (Plan.Verdict): one reading for both.
	local group, key, text, xp, mark = P.Verdict(q, why)
	if group == "dungeon" then return { state = "dungeon", code = "mark", guide = dungeonName(mark) } end
	if key == "grey" then return { state = "skip", code = "grey", level = level } end
	if group == "skip" then return { state = "skip", code = key, text = text } end
	local need = xp and ns.Levels and ns.Levels.LEVEL_XP and ns.Levels.LEVEL_XP[level]
	return { state = "off", code = why, text = text, pct = need and need > 0 and floor(xp / need * 100 + 0.5) or nil }
end

local cache = {} -- quest -> st | false (the route could not say), until QuestPath.Invalidate

function QP.State(q)
	if type(q) ~= "number" then return nil end
	local st = cache[q]
	if st == nil then
		st = compute(q) or false
		cache[q] = st
	end
	return st or nil
end

function QP.Invalidate()
	for q in pairs(cache) do cache[q] = nil end
end

function QP.Owns(q)
	return QP.On() and QP.State(q) ~= nil
end

---------------------------------------------------------------------------
-- The words
---------------------------------------------------------------------------

function QP.Label(st)
	local look = st and LOOK[st.state]
	return look and look.word() or ""
end

function QP.Icon(st, size)
	local look = st and LOOK[st.state]
	if not look then return "" end
	local r, g, b = ns.Theme.Color(look.color)
	return format("|T%s:%d:%d:0:0:32:32:0:32:0:32:%d:%d:%d|t", ns.Theme.Media(look.art), size, size, floor(r * 255 + 0.5), floor(g * 255 + 0.5), floor(b * 255 + 0.5))
end

local OFF_WHY = {
	missed = function() return L["The route passed its hand-in"] end,
	skipped = function() return L["You skipped its hand-in"] end,
	unplanned = function() return L["Not handed in on this route"] end,
	followup = function() return L["You took it as a follow-up. No guide of your route hands it in."] end,
}

-- The sentence under the state's word.
local function reason(st)
	local code = st.code
	if st.state == "on" then
		if code == "future" and st.step then return format(L["On your route. Step %d hands it in."], st.step) end
		if code == "opens" then return L["On your route. A later pick-up needs it first."] end
		return L["On your route. This step hands it in."]
	elseif st.state == "later" then
		if st.guide then return format(L["Later: %s hands it in. Keep carrying it."], st.guide) end
		return L["Later: a later guide hands it in. Keep carrying it."]
	elseif st.state == "dungeon" then
		if st.guide then return format(L["Dungeon quest (%s). Not on your route unless you run the dungeon."], st.guide) end
		return L["Dungeon quest. Not on your route unless you run the dungeon."]
	elseif st.state == "off" then
		local why = OFF_WHY[code] and OFF_WHY[code]() or ""
		local pay = st.pct and st.pct > 0 and format(L["It pays %d%% of a level. Finish it if you pass by."], st.pct) or nil
		return pay and (why .. " " .. pay) or why
	end
	if code == "grey" then return format(L["Outgrown: grey at level %d, no XP any more. The route will not use it."], st.level or 0) end
	return format(L["Not worth it: %s. The route will not use it."], st.text or "")
end

-- The hover: the state first, its reason under it, then the "New in Forever" line when the quest has it (the ∞), and
-- the legend of the five icons.
function QP.Hover(st, q)
	if not st then return NONE end
	local out = { QP.Icon(st, 12) .. " " .. QP.Label(st), reason(st) }
	local NQ = ns.NewQuests
	local new = NQ and NQ.TooltipText(q)
	if new then out[#out + 1] = new end
	out[#out + 1] = QP.Legend()
	return out
end

function QP.Legend()
	local parts = {}
	for _, key in ipairs(ORDER) do
		local st = { state = key }
		parts[#parts + 1] = QP.Icon(st, 10) .. " " .. QP.Label(st)
	end
	return concat(parts, "  ")
end

---------------------------------------------------------------------------
-- When the answers change
---------------------------------------------------------------------------

local watchers = {}

-- fn() runs after the answers were forgotten (the icons redraw themselves, QuestPathMarks.lua).
function QP.Watch(fn)
	watchers[#watchers + 1] = fn
end

local function changed()
	QP.Invalidate()
	for i = 1, #watchers do watchers[i]() end
end

-- What the answers read: the route and its live step, the open tabs and routes, the dungeon answers, the level, the
-- settings (Skip grey quests, the dungeon answer) and the Codex (XP, drops).
for _, event in ipairs({ "STEP_UPDATED", "GUIDE_CHANGED", "TABS_CHANGED", "ROUTE_CHOSEN", "DUNGEON_ANSWERED",
	"GUIDES_REGISTERED", "PACKS_CHANGED", "CODEX_LOADED", "SETTING_CHANGED" }) do
	ns.On(event, changed)
end
ns.RegisterEvent("PLAYER_LEVEL_UP", changed)
