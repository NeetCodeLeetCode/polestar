-- The setup page of Install (fork, switch fork.setupPage): how the player wants to play, as three choices.
--
--   Recommended  Autopilot on (Core/FastestXP.lua writes its settings and keeps the ones it replaces).
--   Customize    Autopilot on, and a second page with the main choices as switches.
--   Power user   no change: the player sets each setting, and My features lists every switch.
--
-- The page is page 2 of Install (UI/Welcome.lua, which lends its page list and choice blocks in WEL.Kit). On the
-- first showing of a new account, Recommended is set when the page shows. An account that had its Install before
-- sees the page alone once, a while after login: Power user is the one in use, so closing it changes nothing.
-- The choice in use is read from the settings (Autopilot on, and customized or not), so it is never out of step.
-- Per account: PolestarDB.setupSeen (the page was shown), PolestarDB.setupChoice (the last pick).
--
--   UI.WelcomeSetup.Choice() -> "recommended" | "custom" | "power"
--   UI.WelcomeSetup.Choose(value)      the same as a click on that card
--   UI.WelcomeSetup.Due() -> bool      an account that had its Install, with the page not shown yet

local ADDON, ns = ...
local UI, L, W = ns.UI, ns.L, ns.Widgets
local WEL = UI.Welcome
local K = WEL and WEL.Kit
if not (K and K.Pages) then return end

local WS = {}
UI.WelcomeSetup = WS

WS.KEY, WS.ROWS_KEY = "setup", "setup-rows"
WS.WAIT = 30 -- seconds after login before the page can show alone
WS.EVERY = 15 -- seconds between looks while it is due

local function on() return ns.Fork == nil or ns.Fork.On("setupPage") end

local function FX() return ns.FastestXP end

function WS.Choice()
	local fx = FX()
	if not (fx and fx.On()) then return "power" end
	if fx.State() == "customized" or ns.DB().setupChoice == "custom" then return "custom" end
	return "recommended"
end

-- Writes a choice (no relayout).
local function apply(value)
	local fx = FX()
	local db = ns.DB()
	if not fx then return end
	if value == "recommended" then
		db.setupChoice = "recommended"
		if fx.On() then fx.Reapply() else ns.Set("behavior.fastestXp", true) end
	elseif value == "custom" then
		db.setupChoice = "custom"
		if not fx.On() then ns.Set("behavior.fastestXp", true) end
	elseif value == "power" then
		db.setupChoice = "power"
		if fx.On() then ns.Set("behavior.fastestXp", false) end
	end
end

function WS.Choose(value)
	apply(value)
	K.Render() -- the Customize page comes or goes
end

local function visible() return on() and (K.Full() or K.Only()) end

---------------------------------------------------------------------------
-- Page 1: the three choices
---------------------------------------------------------------------------

local group

-- First shown to a new account: Recommended is in use, and a pick of another card changes it.
local function shown()
	local db = ns.DB()
	db.setupSeen = true
	local isNew = ns.IsNewAccount and ns.IsNewAccount()
	if K.Full() and not K.Only() and isNew and db.setupChoice == nil then apply("recommended") end
end

table.insert(K.Pages, 2, {
	key = WS.KEY,
	shown = visible,
	build = function(P)
		K.compactHero(P.Hero, L["How do you want to play?"], L["Pick a setup. You can change it later in Quick settings and in Settings."], true)
		local p = P.Body
		group = K.optionGroup(p, { title = L["Your setup"], rows = true,
			note = L["Your current settings are saved. Turning Autopilot off puts them back."],
			get = WS.Choice,
			set = function(v) if v then WS.Choose(v) end end,
			choices = function()
				return {
					{ value = "recommended", name = L["Recommended"],
						desc = L["Autopilot plays the fast route for you. The arrow takes nearby objectives, your next steps go in the order that pays XP soonest, and the route moves on to the next place by itself, with a Back button."] },
					{ value = "custom", name = L["Customize"],
						desc = L["Start from Recommended. The next page lists the main choices."] },
					{ value = "power", name = L["Power user"],
						desc = L["No change. You set everything yourself in Settings, and My features lists every switch."] },
				}
			end })
		p.Settings = W.Link(p, L["Open settings"], function() ns.Fire("SHOW_OPTIONS") end, { role = "note" })
		p.Settings.psTip = nil
		p.Features = W.Link(p, L["Open My features"], function() ns.Fire("SHOW_OPTIONS", "myfeatures") end, { role = "note" })
		p.Features.psTip = nil
		p.Keep = K.keepLine(p)
		P:HookScript("OnShow", shown)
	end,
	layout = function(P)
		local heroH = K.layoutCompactHero(P.Hero)
		local p = P.Body
		local y = K.layGroup(group, 0, true) + 12
		K.place(p.Settings, 0, y)
		K.place(p.Features, p.Settings:GetWidth() + 20, y)
		y = y + 20 + 14
		K.place(p.Keep, 0, y)
		return heroH, y + p.Keep:GetStringHeight()
	end,
	title = function(P) return P.Hero.Title:GetText() end,
})

---------------------------------------------------------------------------
-- Page 2: the main choices of Customize, each the real setting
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
	local oGet, oSet = both("behavior.stepReorder", "behavior.stepReorderXp")
	return {
		{ L["Accept and turn in quests for me"], "behavior.autoAccept", L["Only quests of your guide. Hold Shift to skip."], qGet, qSet },
		{ L["Skip grey and slow quests"], "behavior.skipGrey", L["Leaves out quests that cost more time than they pay."], sGet, sSet },
		{ L["Let the arrow take nearby objectives"], "behavior.whileHereAim", L["A short detour when it pays. The window says why."] },
		{ L["Put my next steps in the best order"], "behavior.stepReorder", L["The order that pays XP soonest, with little walking."], oGet, oSet },
		{ L["Suggest where to go next"], "behavior.nextStop", L["A card names the best place for XP. Go points the arrow there."] },
		{ L["Route advice cards"], "behavior.routeAdvice", L["Tells you about quests that are far off your route."] },
		{ L["Hide quests that start from a rare drop"], "behavior.rareDrops", L["They come back when the item drops."], rareGet, rareSet },
	}
end

local rows

-- The rows of the Customize page (tests).
function WS.Rows() return rows or {} end

-- The page is built the first time it is laid out, which is when Customize is first picked: a player who never picks it
-- does not carry its rows.
local function buildRows(P)
	K.compactHero(P.Hero, L["Customize"], L["Autopilot is on. Change what you want."])
	local p = P.Body
	rows = {}
	for i, spec in ipairs(rowSpecs()) do
		local opts = spec[4] and { get = spec[4], set = spec[5] } or nil
		rows[i] = K.toggleRow(p, spec[1], spec[2], spec[3], opts)
	end
	p.Keep = K.keepLine(p)
	P.psBuilt = true
end

table.insert(K.Pages, 3, {
	key = WS.ROWS_KEY,
	shown = function() return visible() and WS.Choice() == "custom" end,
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

-- A setting changed anywhere (Autopilot writes many): the rows read it again.
ns.On("SETTING_CHANGED", function()
	for _, row in ipairs(rows or {}) do
		if row:IsShown() then row:Refresh() end
	end
end)

---------------------------------------------------------------------------
-- An account that had its Install: the page alone, once
---------------------------------------------------------------------------

local loginAt = 0

function WS.Due()
	if not on() then return false end
	if ns.IsNewAccount and ns.IsNewAccount() then return false end
	return not ns.DB().setupSeen
end

local function blocked()
	if InCombatLockdown() or ns.Hidden() then return true end
	if (InCinematic and InCinematic()) or (IsInCinematicScene and IsInCinematicScene()) then return true end
	if IsInInstance and IsInInstance() then return true end
	if WEL.Busy() then return true end
	local WN = UI.WhatsNew
	if WN and WN.IsShown and WN.IsShown() then return true end
	local RC = UI.RouteChoice
	return RC and RC.IsShown and RC.IsShown() or false
end

function WS.Look()
	if not WS.Due() or GetTime() - loginAt < WS.WAIT or blocked() then return end
	WEL.ShowOnly(WS.KEY, WS.ROWS_KEY)
end

ns.OnLogin(function() loginAt = GetTime() end)
ns.OnInit(function() ns.NewTicker(WS.EVERY, WS.Look) end)
