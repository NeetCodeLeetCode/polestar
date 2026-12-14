-- The setup page of Install (fork, switch fork.setupPage): "How do you want to level?", three modes, each with the
-- player it fits and the defaults it writes.
--
--   Autopilot  Autopilot on (Core/FastestXP.lua writes its settings and keeps the ones it replaces), and the quiet
--              helpers on (WS.HELPERS: drop chances on tooltips; the nameplate skulls are on by default).
--   Free mode  Autopilot off (its settings come back), quests accepted and handed in for you, and Free mode
--              (your own quest log as the route) starts when Install closes. Guides you open later start from your
--              quest log, as they do in every mode (the placement switches).
--   Skip install (the footer's left button, in the first Install of a new account): reads "Skip install and use best
--              settings" and does the Autopilot mode with the Best settings button's function, the other pages skipped,
--              and the guide for the character opened (UI.WelcomeSetup.UseBest). Install opened again later keeps the
--              plain Skip install: it keeps every setting as it is. The line under each page says which one the button does.
--   Custom     no change: a second page with the main choices as switches, Autopilot first.
--
-- The page is page 2 of Install (UI/Welcome.lua, which lends its page list and choice blocks in WEL.Kit). On the
-- first showing of a new account, Autopilot is set when the page shows. Install is one flow: no other window shows
-- this page, and an Install opened again (/hophopquest install) shows it in the same place with the mode in use marked.
-- The mode in use is read from the settings (Autopilot on, and customized or not) and the last pick, so it is never
-- out of step. Per account: HopHopQuestDB.setupChoice (the last pick; the older "recommended" and "power" read as
-- Autopilot and Custom), HopHopQuestDB.setupHelpers (the helpers, below).
--
--   UI.WelcomeSetup.Choice() -> "autopilot" | "free" | "custom"
--   UI.WelcomeSetup.Choose(value)      the same as a click on that card

local ADDON, ns = ...
local UI, L, W = ns.UI, ns.L, ns.Widgets
local WEL = UI.Welcome
local K = WEL and WEL.Kit
if not (K and K.Pages) then return end

local WS = {}
UI.WelcomeSetup = WS

WS.KEY, WS.ROWS_KEY = "setup", "setup-rows"

local function on() return ns.Fork == nil or ns.Fork.On("setupPage") end

local function FX() return ns.FastestXP end

function WS.Choice()
	local fx = FX()
	local pick = ns.DB().setupChoice
	local auto = fx ~= nil and fx.On()
	-- A new account before its first pick: the page sets Autopilot when it shows.
	if pick == nil and ns.IsNewAccount and ns.IsNewAccount() then return "autopilot" end
	if pick == "free" and not auto then return "free" end
	if pick == "custom" or not auto or fx.State() == "customized" then return "custom" end
	return "autopilot"
end

-- Free mode starts once Install closes (the last pick Free mode), not under the window.
local freeDue = false

-- The quiet helpers of the Autopilot mode: more to read where the player looks already, never a popup. A pick of
-- Autopilot turns on each one that still has its default. A pick of Free mode after it puts back the ones that pick
-- turned on, as it puts back Autopilot's own settings; Custom changes nothing. An account that picked a mode before
-- the helpers came keeps its settings as they are.
-- HopHopQuestDB.setupHelpers: nil (a new account before its first pick), "kept" (a mode picked before the helpers came:
-- never written), false (none written now), or the list of paths the last pick of Autopilot turned on.
WS.HELPERS = {
	"qol.questDropChance", -- how often a mob drops the quest item, on its tooltip
}

local function helpersOn(db)
	if db.setupHelpers ~= nil and db.setupHelpers ~= false then return end
	local wrote = {}
	for _, path in ipairs(WS.HELPERS) do
		local default = ns.GetDefault(path)
		if default == false and ns.Get(path) == false then
			ns.Set(path, true)
			wrote[#wrote + 1] = path
		end
	end
	db.setupHelpers = wrote
end

local function helpersBack(db)
	local wrote = db.setupHelpers
	if type(wrote) ~= "table" then return end
	for _, path in ipairs(wrote) do
		if ns.Get(path) == true then ns.Set(path, false) end
	end
	db.setupHelpers = false
end

-- The Autopilot pick: the mode's own turn on, `enable`, then the quiet helpers.
local function pickAutopilot(db, enable)
	db.setupChoice = "autopilot"
	enable()
	helpersOn(db)
end

-- Writes a choice (no relayout).
local function apply(value)
	local fx = FX()
	local db = ns.DB()
	if not fx then return end
	freeDue = false
	if value == "autopilot" then
		pickAutopilot(db, function()
			if fx.On() then fx.Reapply() else ns.Set("behavior.fastestXp", true) end
		end)
	elseif value == "free" then
		db.setupChoice = "free"
		helpersBack(db)
		if fx.On() then ns.Set("behavior.fastestXp", false) end
		ns.Set("behavior.autoAccept", true)
		ns.Set("behavior.autoTurnin", true)
		freeDue = true
	elseif value == "custom" then
		db.setupChoice = "custom"
	end
end

function WS.Choose(value)
	apply(value)
	K.Render() -- the Custom page comes or goes
end

-- "Skip install and use best settings": the Autopilot pick through the Best settings button's own function
-- (FX.Best, My features), so the lever table stays in one place. Then Install ends: a full Install opens the guide
-- for the character (the Start guide button of its last page). The layout stays as it is (Standard on a new account)
-- and the questions the skipped pages ask keep their defaults.
function WS.UseBest()
	local fx = FX()
	if not (fx and fx.Best) then return false end
	freeDue = false
	pickAutopilot(ns.DB(), fx.Best)
	K.Start()
	return true
end

-- The footer's Skip install does this in the account's first Install: nothing was set before, so the best settings
-- take no choice away. Any close of Install ends that, so an Install opened again, even in the same session, keeps
-- its plain Skip.
function WS.SkipDue()
	return on() and K.Full() and K.First() and ns.IsNewAccount ~= nil and ns.IsNewAccount() and FX() ~= nil
end

K.SkipBest = {
	due = WS.SkipDue,
	run = WS.UseBest,
	text = L["Skip install and use best settings"],
	note = L["Skip install and use best settings picks Autopilot and opens your guide."],
	tip = L["Turns Autopilot on with the best mix of settings, skips the other pages and opens your guide. Every choice stays in Settings, and Install opens again from there, or with /hophopquest install."],
}

ns.On("WELCOME_CLOSED", function()
	if not freeDue then return end
	freeDue = false
	local Free = ns.Free
	if WS.Choice() == "free" and Free and not Free.IsOn() then ns.After(0.5, function() Free.Start() end) end
end)

local function visible() return on() and K.Full() end

---------------------------------------------------------------------------
-- Page 1: the three choices
---------------------------------------------------------------------------

local group

-- One list for every read: Install repaints its option cards at each setting change.
local CHOICES = {
	{ value = "autopilot", name = L["Autopilot (recommended)"],
		desc = L["For the fastest way to 60 with no decisions. HopHopQuest picks the route, the order of your steps and the next zone, and the arrow leads. Quests are accepted and handed in for you. Nameplates show your kill counts, and tooltips show drop chances."] },
	{ value = "free", name = L["Free mode"],
		desc = L["For players who pick up their own quests. HopHopQuest orders the quests in your log, nearest first, and the arrow leads. A guide you open later starts from the quests in your log."] },
	{ value = "custom", name = L["Custom"],
		desc = L["For players who know what they want. Nothing changes now. The next page has the main switches, and Settings has the rest."] },
}

-- First shown to a new account: Autopilot is in use, and a pick of another card changes it.
local function shown()
	local db = ns.DB()
	local isNew = ns.IsNewAccount and ns.IsNewAccount()
	if K.Full() and isNew and db.setupChoice == nil then apply("autopilot") end
end

table.insert(K.Pages, 2, {
	key = WS.KEY,
	shown = visible,
	build = function(P)
		K.compactHero(P.Hero, L["How do you want to level?"], L["Pick the mode that fits you. You can change it later in Quick settings and in Settings."], true)
		local p = P.Body
		group = K.optionGroup(p, { title = L["Your mode"], rows = true,
			note = L["Your current settings are saved. Turning Autopilot off puts them back."],
			get = WS.Choice,
			set = function(v) if v then WS.Choose(v) end end,
			choices = function() return CHOICES end })
		p.Keep = K.keepLine(p)
		P:HookScript("OnShow", shown)
	end,
	layout = function(P)
		local heroH = K.layoutCompactHero(P.Hero)
		local p = P.Body
		local y = K.layGroup(group, 0, true) + 14
		K.place(p.Keep, 0, y)
		return heroH, y + p.Keep:GetStringHeight()
	end,
	title = function(P) return P.Hero.Title:GetText() end,
})

---------------------------------------------------------------------------
-- Page 2: the main choices of Custom, each the real setting, Autopilot first
---------------------------------------------------------------------------

local function both(a, b)
	return function() return ns.Get(a) == true and ns.Get(b) == true end,
		function(v) ns.Set(a, v) ns.Set(b, v) end
end

local function rareGet() return ns.Get("behavior.rareDrops") == "hide" end
local function rareSet(v) ns.Set("behavior.rareDrops", v and "hide" or "optional") end

-- The rows: label, the setting that names it, what it does, get and set where it stands for more than one setting.
local function rowSpecs()
	local qGet, qSet = both("behavior.autoAccept", "behavior.autoTurnin")
	local sGet, sSet = both("behavior.skipGrey", "behavior.skipSlow")
	return {
		{ L["Autopilot"], "behavior.fastestXp", L["One switch for the fastest route. Off puts your own settings back."] },
		{ L["Accept and turn in quests for me"], "behavior.autoAccept", L["Only quests of your guide. Hold Shift to skip."], qGet, qSet },
		{ L["Skip grey and slow quests"], "behavior.skipGrey", L["Leaves out quests that cost more time than they pay."], sGet, sSet },
		{ L["Let the arrow take nearby objectives"], "behavior.whileHereAim", L["A short detour when it pays. The window says why."] },
		{ L["Put my next steps in the best order"], "behavior.stepReorder", L["The order that pays XP soonest, with little walking."] },
		{ L["Suggest where to go next"], "behavior.nextStop", L["A card names the best place for XP. Go points the arrow there."] },
		{ L["Route advice cards"], "behavior.routeAdvice", L["Tells you about quests that are far off your route."] },
		{ L["Hide quests that start from a rare drop"], "behavior.rareDrops", L["They come back when the item drops."], rareGet, rareSet },
	}
end

local rows

-- The rows of the Custom page (tests).
function WS.Rows() return rows or {} end

-- The page is built the first time it is laid out, which is when Custom is first picked: a player who never picks it
-- does not carry its rows.
local function buildRows(P)
	K.compactHero(P.Hero, L["Custom"], L["Each switch is the real setting. Settings has the rest."])
	local p = P.Body
	rows = {}
	for i, spec in ipairs(rowSpecs()) do
		local opts = spec[4] and { get = spec[4], set = spec[5] } or nil
		rows[i] = K.toggleRow(p, spec[1], spec[2], spec[3], opts)
	end
	p.Keep = K.keepLine(p)
	P.psBuilt = true
end

-- Custom marked because Autopilot is off, with no pick of Custom, adds no page: the player set things in Settings.
local function rowsDue()
	if WS.Choice() ~= "custom" then return false end
	local fx = FX()
	return ns.DB().setupChoice == "custom" or (fx ~= nil and fx.On())
end

table.insert(K.Pages, 3, {
	key = WS.ROWS_KEY,
	shown = function() return visible() and rowsDue() end,
	build = function() end,
	layout = function(P)
		if not P.psBuilt then buildRows(P) end
		local heroH = K.layoutCompactHero(P.Hero)
		local p = P.Body
		local y = K.layRows(rows, 0) + 14
		K.place(p.Keep, 0, y)
		return heroH, y + p.Keep:GetStringHeight()
	end,
	title = function(P) return P.Hero.Title and P.Hero.Title:GetText() or "" end,
})

-- The maintainer's mode page (Full Mode or Lite Mode, UI/Welcome.lua "mode") stays out while this page shows: Install asks
-- one mode question. Lite Mode stays in Settings and /hophopquest lite.
local function setupListed()
	for _, pg in ipairs(K.Pages) do
		if pg.key == WS.KEY then return true end
	end
	return false
end
for _, pg in ipairs(K.Pages) do
	if pg.key == "mode" then
		local theirs = pg.shown
		pg.shown = function() return not (visible() and setupListed()) and (theirs == nil or theirs()) end
	end
end

-- A setting changed anywhere (Autopilot writes many): the rows read it again.
ns.On("SETTING_CHANGED", function()
	for _, row in ipairs(rows or {}) do
		if row:IsShown() then row:Refresh() end
	end
end)

-- A mode picked before the helpers came: the player's own settings stay as they are.
ns.OnLogin(function()
	local db = ns.DB()
	if db.setupChoice ~= nil and db.setupHelpers == nil then db.setupHelpers = "kept" end
end)
