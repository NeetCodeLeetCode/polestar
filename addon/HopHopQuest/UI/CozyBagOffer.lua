-- The Cozy Sleeping Bag offer (fork, switch fork.cozyBag): one card that asks a Horde character, at the right level,
-- to start the bag's quest chain (the guide forever/miscellaneous/cozy-sleeping-bag). The bag gives 3% more XP from
-- kills and quest hand-ins for 2 hours at a time, so for the rest of the leveling it is worth the trip.
--
-- Why level 27 (sim of the addon's own travel planner, notes in the fork's research folder): below 27 the Mountaineers
-- at the Stonewrought Dam kill nearly every Horde character (33 of 35 recorded), the chain's quests of level 22 and 24
-- pay half from level 30, and the Barrens, where the trip costs least (about 40 minutes), ends the route at 27.
-- Later asks (30, 33, 36) say the trip costs more now.
--
-- The card (the heads-up card of UI/ClassToast.lua, as the dungeon offer's):
--   Start the chain     the chain's guide in a new tab; the offer never comes back
--   Ask me later        the next ask level; the close button is the same
--   Never ask me again  the offer never comes back for this character
-- The last ask has Close in place of Ask me later.
--
-- It shows once for each ask level the character has reached, and only when the character: is Horde, is not Hardcore,
-- has not started the chain (no chain quest in the log or done) and does not own the bag, and has not answered. It
-- waits for the cards' one rule (Busy.CardWaits).
--
-- Per character: CharState().cozyBag = { asked = <ask index shown>, answer = "run" | "never" | "started" }.
--
--   UI.CozyBagOffer.On() -> bool
--   UI.CozyBagOffer.Due(level) -> ask index | nil   the ask the card is due for
--   UI.CozyBagOffer.Started() -> bool               the bag is owned or a chain quest is taken or done
--   UI.CozyBagOffer.Check(level) -> bool            show the card when it is due and free
--   /hophopquest cozybag                               show the card again

local ADDON, ns = ...
local UI, Theme = ns.UI, ns.Theme
local L = ns.L
local format, ipairs, tostring = string.format, ipairs, tostring

local CB = {}
UI.CozyBagOffer = CB

CB.KIND = "cozybag"
CB.CHAIN = "forever/miscellaneous/cozy-sleeping-bag"
CB.BAG = 211527
-- The chain's quests (forever-db): the two notes (Horde and Alliance), Stepping Stones, Scramble, Wet Job, Eagle's Fist
-- and This Must Be The Place. They pay 10,950 XP in all.
CB.QUESTS = { 79007, 79008, 79192, 79980, 79974, 79975, 79976 }
CB.XP = 10950
-- The trip from the Barrens near Crossroads to Tarren Mill by the chain, less the route's own way there, with its
-- hand-ins and jumps: about 40 minutes.
CB.MINUTES = 40
-- The levels the card asks at, by faction. Only a faction whose trip is measured has a list.
CB.ASK = { Horde = { 27, 30, 33, 36 } }
CB.DELAY = 3 -- seconds after a level-up, so the class and dungeon cards go first

function CB.On() return ns.Fork == nil or ns.Fork.On("cozyBag") end

local function CT() return UI.ClassToast end

local function state()
	local st = ns.CharState()
	st.cozyBag = st.cozyBag or {}
	return st.cozyBag
end

local function hardcore()
	local rules = C_GameRules
	return rules and rules.IsHardcoreActive and rules.IsHardcoreActive() and true or false
end

local function player() return ns.Compat.GetPlayerInfo() end

-- The bag is owned, or a quest of the chain is taken or done: the character is on it already.
function CB.Started()
	local C = ns.Compat
	if (C.GetItemCount(CB.BAG, true) or 0) > 0 then return true end
	for _, q in ipairs(CB.QUESTS) do
		if C.IsQuestCompleted(q) or C.IsOnQuest(q) then return true end
	end
	return false
end

-- The number of ask levels of `list` that `level` has reached.
local function reached(list, level)
	local n = 0
	for i, l in ipairs(list) do
		if level >= l then n = i end
	end
	return n
end

-- The ask the card is due for at `level`, or nil: not off, not Hardcore, a faction with a list, not answered, an ask
-- level reached that was not shown, the chain's guide there.
function CB.Due(level)
	if not CB.On() or hardcore() then return nil end
	local list = CB.ASK[player().faction or ""]
	local s = state()
	if not list or s.answer or type(level) ~= "number" then return nil end
	local n = reached(list, level)
	if n == 0 or n <= (s.asked or 0) then return nil end
	local G = ns.Guides
	if not (G and G.Get and G.Get(CB.CHAIN)) then return nil end
	return n
end

local function thousands(n)
	local s = tostring(n)
	return (s:reverse():gsub("(%d%d%d)", "%1,"):reverse():gsub("^,", ""))
end

function CB.Model(n, level)
	local list = CB.ASK[player().faction or ""] or CB.ASK.Horde
	local m = { kind = CB.KIND, icon = Theme.Media("icon-collect"), iconColor = "accent", titleColor = "text" }
	m.head = format(L["LEVEL %d · COZY SLEEPING BAG"], level)
	m.facts = format(L["Level %d · Quest chain"], level)
	m.title = L["Get the Cozy Sleeping Bag"]
	m.giver = L["+3% XP from every kill and quest hand-in, for the rest of your leveling."]
	if n == 1 then
		m.route = format(L["The chain takes about %d minutes and pays %s XP. Rest in the bag for 3 minutes every 2 hours, best while you would wait anyway."], CB.MINUTES, thousands(CB.XP))
	else
		m.route = L["The trip costs more now than at level 27, and the older quests pay half. The bag still gives 3% XP for the rest of your leveling."]
	end
	m.act = { label = L["Start the chain"], tip = L["Opens the Cozy Sleeping Bag guide in a new tab. Your leveling guide stays in its own tab."], run = CB.Start }
	local last = n >= #list
	m.later = { label = last and L["Close"] or L["Ask me later"], tip = not last and L["Asks again at a later level, up to level 36."] or nil, run = function() end }
	m.off = { label = L["Never ask me again"], tip = L["The Cozy Sleeping Bag card stays away for this character."], run = CB.Never }
	return m
end

-- "Start the chain": the chain's guide in a new tab; the offer is answered.
function CB.Start()
	local E = ns.Engine
	if not (E and E.OpenTab and E.OpenTab(CB.CHAIN, true)) then
		ns.Print(L["Six tabs is the limit. Close one to open another."])
		return nil
	end
	state().answer = "run"
	ns.Set("ui.shown", true)
	CT().Hide()
	return CB.CHAIN
end

function CB.Never()
	state().answer = "never"
end

-- Shows the card when it is due and the card is free; otherwise it waits for the cards' one rule. -> true when shown
function CB.Check(level)
	level = level or player().level
	local n = CB.Due(level)
	if not n then return false end
	local s = state()
	if CB.Started() then
		s.answer = "started"
		return false
	end
	local T = CT()
	if not (T and T.ShowCard) then return false end
	if ns.Busy and ns.Busy.CardWaits and ns.Busy.CardWaits() then
		if ns.Busy.Later then ns.Busy.Later(CB.KIND, function() CB.Check() end) end
		return false
	end
	local shown = T.ShowCard(CB.Model(n, level))
	if shown then s.asked = n end
	return shown and true or false
end

-- A level-up, after the class and dungeon cards had their turn; and the login, for a character that is past an ask.
local loggedIn = false
ns.RegisterEvent("PLAYER_LEVEL_UP", function(_, level)
	local n = tonumber(level)
	if n then ns.After(CB.DELAY, function() CB.Check(n) end) end
end)
ns.RegisterEvent("PLAYER_ENTERING_WORLD", function()
	if loggedIn then return end
	loggedIn = true
	ns.After(8, function() CB.Check() end)
end)

ns.RegisterCommand("cozybag", function()
	local p = player()
	local list = CB.ASK[p.faction or ""]
	if not list then return ns.Print(L["No Cozy Sleeping Bag card for this character yet."]) end
	local T = CT()
	if not (T and T.ShowCard and T.ShowCard(CB.Model(1, p.level or 1))) then ns.Print(L["The card cannot show now."]) end
end, L["Show the Cozy Sleeping Bag card again"])
