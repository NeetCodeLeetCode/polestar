-- Autopilot (named Fastest XP before; the keys keep that name): one switch that sets the leveling settings to their
-- fastest values.
--
-- behavior.fastestXp (a toggle, off by default). Turning it on writes each lever's value into the real setting
-- (FX.LEVERS), after saving the value it replaces (fastest.undo), so the Options rows show what is in use and the
-- engine reads the same keys it always read. Nothing in the engine knows the mode exists.
--
--   FX.On() -> bool                       the switch
--   FX.State() -> "off" | "on" | "customized"   "customized": a setting the mode wrote holds another value now
--   FX.Changed() -> { lever, ... }        the levers whose setting the player changed since the mode wrote it
--   FX.Apply(fresh?) -> { { lever, from, to }, ... }   write the values (fresh: forget the saved ones first)
--   FX.Reapply() -> list                  write the values again, keeping what was saved at turn on
--   FX.Upgrade() -> list                  once per lever-table version: a lever still at an older value takes the new one
--   FX.Release() -> list                  put back the saved value of each setting still at the mode's value
--   FX.Values(skip?) -> { [key] = value } the values the mode writes now, none of a group in `skip` ({ aim = true })
--
-- A hand change leaves the mode on and reads "customized". Turning it off puts back only the settings the player did
-- not change since. A character on Hardcore keeps `hardcore = "leave"` levers as they are (the arrow's own pick of a
-- nearby objective, deathskips, Route advice). Safety that does not depend on this file stays where it was: class quests and
-- chains are never skipped, a quest in the log stays, deathskips stop at level 10 (Core/Engine.lua).

local ADDON, ns = ...
local L = ns.L
local ipairs, pairs, type, tostring = ipairs, pairs, type, tostring

local FX = {}
ns.FastestXP = FX

ns.RegisterDefaults("behavior", { fastestXp = false })

-- The settings the mode writes, in the order the chat lists them. group: what the speed test takes out together.
-- hardcore = "leave": a Hardcore character keeps its own value. A key no module registered (its addon is not
-- loaded) is passed over.
-- The switch's help, the one text Quick settings and the Options row both show.
FX.HELP = L["Sets up your leveling for speed. The arrow takes nearby objectives and work on the way. Slow and grey quests are skipped, and the route moves on to the next place by itself, with a Back button. Off puts back what it changed."]

FX.LEVERS = {
	{ key = "behavior.whileHere", value = true, group = "here", label = L["Dynamic Questing"] },
	{ key = "behavior.whileHereRadius", value = 180, group = "here", label = L["How close"] },
	{ key = "behavior.whileHereTurnins", value = true, group = "here", label = L["Include nearby hand-ins"] },
	{ key = "behavior.whileHereTurninSeconds", value = 20, group = "here", label = L["Hand-ins: how far out of your way"] },
	{ key = "behavior.whileHereFlights", value = true, group = "here", label = L["Flight paths you pass"] },
	{ key = "behavior.whileHereVendors", value = true, group = "here", label = L["Sell and repair reminders"] },
	{ key = "behavior.whileHereSellSlots", value = 4, group = "here", label = L["Sell: fewer free bag slots than"] },
	{ key = "behavior.whileHereRepairPercent", value = 30, group = "here", label = L["Repair: gear worn below"] },
	{ key = "behavior.whileHereAim", value = true, group = "aim", label = L["Take nearby objectives"], hardcore = "leave" },
	{ key = "behavior.whileHereAimSeconds", value = 15, group = "aim", label = L["Objectives: how far out of your way"], hardcore = "leave" },
	-- The best-time mix (Best settings, My features). The sims move these values; change one here, nowhere else.
	-- The step reorder stays on although it gains no time over 30 levels (0.0% at level 30 and 60, ablation 2026-12-03/04):
	-- with it on, the arrow planner leaves the guide's own next stops to the guide's order (Plan.ownFirst), and that
	-- keeps the first hour of a new Durotar character 10% faster (XP a minute, 6 of 6 runs) than the arrow taking them.
	-- The live order (0.11% at level 30) and the order by XP (0.09%) are under the 0.5% bar for a lever, so they stay off.
	{ key = "behavior.stepReorder", value = true, group = "reorder", label = L["Reorder the next steps"] },
	{ key = "fork.liveOrder", value = false, group = "reorder", label = L["Live order"] },
	{ key = "behavior.stepReorderXp", value = false, was = true, group = "reorderXp", label = L["Order the next steps by XP"] },
	{ key = "behavior.autoAccept", value = true, group = "automation", label = L["Auto-accept"] },
	{ key = "behavior.autoTurnin", value = true, group = "automation", label = L["Auto turn-in"] },
	{ key = "behavior.skipGrey", value = true, group = "skips", label = L["Skip grey quests"] },
	{ key = "behavior.skipSlow", value = true, group = "skips", label = L["Skip slow quests"] },
	{ key = "behavior.rareDrops", value = "hide", group = "skips", label = L["Quests started by a rare drop"],
		names = { optional = L["Optional"], chase = L["Chase them"], hide = L["Hide them"] } },
	{ key = "behavior.routeAdvice", value = false, was = true, group = "advice", label = L["Route advice"], hardcore = "leave" },
	{ key = "behavior.nextStop", value = true, group = "nextStop", label = L["Suggest the next stop"] },
	{ key = "fork.onTheWayList", value = true, group = "onTheWay", label = L["One On the way list for work along the route"] },
	{ key = "fork.sharedWork", value = true, group = "onTheWay", label = L["Kills for the guide's goal count for other quests too"] },
	{ key = "fork.onTheWayToast", value = true, group = "onTheWay", label = L["Say on screen why the arrow leaves the guide"] },
	{ key = "fork.worthIt", value = true, group = "onTheWay", label = L["Say if a quest left behind is worth the trip back"] },
	{ key = "fork.landSpeed", value = true, group = "travel", label = L["Count your speed on land in walk times"] },
	-- The camp weight of the spot pick (Spots.campYards): the 2 hour bench 3 to 11 percent more XP a minute in Autopilot.
	{ key = "fork.campPick", value = true, group = "camps", label = L["Go to the camp that finishes the work soonest"] },
	-- The nearest goal first in a camp step (fork.campNearestFirst): the bench up to 4.6 percent faster in Autopilot.
	{ key = "fork.campNearestFirst", value = true, group = "camps", label = L["In a camp step, the nearest work first"] },
	-- The quest skulls on nameplates (Quests/Tooltips.lua, PlateLoud.lua, PlateRange.lua): the data they read, the
	-- icon, its loud look and enemy plates at full range. The marker's own look (shape, colour, frame, glow, pulse) is the
-- player's choice and no lever: Autopilot never resets it; the Best settings button sets it to the defaults once
-- (FX.MARK_LOOK).
	{ key = "qol.questDB", value = true, group = "plates", label = L["Quest data for markers and tooltips"] },
	{ key = "qol.nameplateIcons", value = true, group = "plates", label = L["Nameplate icons"] },
	{ key = "fork.plateLoud", value = true, group = "plates", label = L["Loud quest markers on nameplates"] },
	{ key = "fork.plateRange", value = true, group = "plates", label = L["Enemy nameplates at full range for the quest skulls"] },
	{ key = "behavior.deathskips", value = false, group = "deathskips", label = L["Use deathskips"], hardcore = "leave" },
	{ key = "nav.travel", value = true, group = "travel", label = L["Plan travel routes"] },
	-- Route choices with no opinion in them: the recommended next zone, and the next guide at a guide's end.
	{ key = "behavior.routeChoice", value = "recommended", group = "choices", label = L["Next zone"],
		names = { ask = L["Ask me"], recommended = L["Recommended"] } },
	{ key = "behavior.guideEnd", value = "continue", group = "choices", label = L["At the end of a guide"],
		names = { ask = L["Ask me"], continue = L["Continue automatically"] } },
}

-- FX.VERSION counts the lever table's changes. A lever whose value changed carries the old one (`was`); a character with
-- the mode on since an older build is brought up to date once (FX.Upgrade), so it does not read "customized".
FX.VERSION = 2
local VERSION = "fastest.levers" -- the version the mode last wrote at (saved with the settings; none: the first)
local UNDO = "fastest.undo" -- path -> the value each written setting held before (saved with the settings)
local busy = false -- the mode is writing: its own changes are no turn on or off

local function hardcore()
	local rules = C_GameRules
	return rules and rules.IsHardcoreActive and rules.IsHardcoreActive() and true or false
end

-- The levers in force now: registered, and not left alone on this character.
local function levers(skip)
	local hc, out = hardcore(), {}
	for _, lv in ipairs(FX.LEVERS) do
		if ns.GetDefault(lv.key) ~= nil and not (hc and lv.hardcore == "leave") and not (skip and skip[lv.group]) then
			out[#out + 1] = lv
		end
	end
	return out
end

function FX.Values(skip)
	local out = {}
	for _, lv in ipairs(levers(skip)) do out[lv.key] = lv.value end
	return out
end

-- Whether this character plays Hardcore (the levers marked hardcore = "leave" are not written; Core/NextStop.lua's filter).
FX.Hardcore = hardcore

function FX.On() return ns.Get("behavior.fastestXp") and true or false end

function FX.Changed()
	local out = {}
	for _, lv in ipairs(levers()) do
		if ns.Get(lv.key) ~= lv.value then out[#out + 1] = lv end
	end
	return out
end

function FX.State()
	if not FX.On() then return "off" end
	return #FX.Changed() > 0 and "customized" or "on"
end

local function copyOf(t)
	local out = {}
	if type(t) == "table" then for k, v in pairs(t) do out[k] = v end end
	return out
end

function FX.Apply(fresh)
	local undo = fresh and {} or copyOf(ns.Get(UNDO))
	local done = {}
	busy = true
	for _, lv in ipairs(levers()) do
		local now = ns.Get(lv.key)
		if undo[lv.key] == nil then undo[lv.key] = now end
		if now ~= lv.value then
			ns.Set(lv.key, lv.value)
			done[#done + 1] = { lever = lv, from = now, to = lv.value }
		end
	end
	ns.Set(UNDO, undo)
	ns.Set(VERSION, FX.VERSION)
	busy = false
	return done
end

function FX.Reapply()
	return FX.Apply(false)
end

-- Mode on, written by an older table: each lever still at its old value (`was`) takes the new one, once. A value the
-- player changed by hand is not the old one, so it holds. -> { { lever, from, to }, ... }
function FX.Upgrade()
	local done = {}
	if not FX.On() or (tonumber(ns.Get(VERSION)) or 1) >= FX.VERSION then return done end
	busy = true
	for _, lv in ipairs(levers()) do
		if lv.was ~= nil and ns.Get(lv.key) == lv.was then
			ns.Set(lv.key, lv.value)
			done[#done + 1] = { lever = lv, from = lv.was, to = lv.value }
		end
	end
	ns.Set(VERSION, FX.VERSION)
	busy = false
	return done
end
ns.OnInit(function() FX.Upgrade() end)

function FX.Release()
	local undo = ns.Get(UNDO)
	local done = {}
	busy = true
	if type(undo) == "table" then
		for _, lv in ipairs(FX.LEVERS) do
			local before = undo[lv.key]
			if before ~= nil and ns.GetDefault(lv.key) ~= nil and ns.Get(lv.key) == lv.value then
				ns.Set(lv.key, before)
				done[#done + 1] = { lever = lv, from = lv.value, to = before }
			end
		end
	end
	ns.Set(UNDO, nil)
	busy = false
	return done
end

---------------------------------------------------------------------------
-- What the chat says
---------------------------------------------------------------------------

local function valueText(lv, v)
	if lv.names and lv.names[v] then return lv.names[v] end
	if type(v) == "boolean" then return v and L["on"] or L["off"] end
	return tostring(v)
end

local function lines(done)
	for _, d in ipairs(done) do
		ns.Print(("  %s: %s to %s"):format(d.lever.label, valueText(d.lever, d.from), valueText(d.lever, d.to)))
	end
end

local function say(done)
	if #done == 0 then
		ns.Print(L["Autopilot is on. Every setting it sets already had its value."])
	else
		ns.Print((L["Autopilot is on. It changed %d settings. /hophopquest autopilot lists them."]):format(#done))
	end
	if hardcore() then
		ns.Print(L["Hardcore character: Autopilot leaves Take nearby objectives, Use deathskips and Route advice as they are."])
	end
	FX.SayScope()
end

-- The open guide decides where the mode works: a level-range guide only (Engine Own.fastOut).
function FX.SayScope()
	local E = ns.Engine
	if E and E.IsLeveling and E.GetGuide and E.GetGuide() and not E.IsLeveling() then
		ns.Print(L["The open guide is not a level-range guide, so Autopilot leaves its arrow and step order as the guide has them."])
	end
end

-- Every setting the mode writes, with its value now (and the mode's value where a hand change differs).
local function listLevers()
	for _, lv in ipairs(levers()) do
		local now = ns.Get(lv.key)
		if now == lv.value then
			ns.Print(("  %s: %s"):format(lv.label, valueText(lv, now)))
		else
			ns.Print(("  %s: %s (Autopilot: %s)"):format(lv.label, valueText(lv, now), valueText(lv, lv.value)))
		end
	end
end

function FX.Status()
	local state = FX.State()
	if state == "off" then
		ns.Print(L["Autopilot is off. /hophopquest autopilot on sets the leveling settings to their fastest values."])
		return
	end
	if state == "on" then
		ns.Print(L["Autopilot is on. Every setting it sets has its value."])
		FX.SayScope()
		listLevers()
		return
	end
	ns.Print((L["Autopilot is on, with %d settings you changed:"]):format(#FX.Changed()))
	listLevers()
	ns.Print(L["/hophopquest autopilot restore puts them back."])
	FX.SayScope()
end

---------------------------------------------------------------------------
-- The switch
---------------------------------------------------------------------------

-- The switch changed (the Options row, Quick settings, the command or a profile string that carried it alone):
-- on writes the values, off puts the old ones back. A profile switch or a batch of settings says "" and does neither.
ns.On("SETTING_CHANGED", function(path, value)
	if busy or path ~= "behavior.fastestXp" then return end
	if value then
		say(FX.Apply(true))
	else
		local saved = type(ns.Get(UNDO)) == "table"
		FX.Release()
		if saved then
			ns.Print(L["Autopilot is off. The settings it changed are back as they were, except the ones you changed since."])
		else
			ns.Print(L["Autopilot is off. It has no saved values (the switch came with a profile), so the settings stay as they are."])
		end
	end
end)

local function command(rest)
	local word = (rest or ""):lower()
	if word == "on" then
		if FX.On() then FX.Status() else ns.Set("behavior.fastestXp", true) end
	elseif word == "off" then
		if FX.On() then ns.Set("behavior.fastestXp", false) else FX.Status() end
	elseif word == "restore" then
		if not FX.On() then
			FX.Status()
		else
			local done = FX.Reapply()
			ns.Print((L["Autopilot put %d settings back."]):format(#done))
			lines(done)
		end
	else
		FX.Status()
	end
end
ns.RegisterCommand("autopilot", command, L["Autopilot: on, off, restore, or no word for its state"], true)
ns.RegisterCommand("fast", command, L["Same as /hophopquest autopilot"], true) -- the name it had before it was Autopilot

-- Best settings (the button on My features): every lever at its value in one click. Autopilot off: it turns on and
-- writes them, saving what they replace. Autopilot on: it writes them again over a change by hand, keeping the saved
-- values. Both ways are the commands "on" and "restore".
-- The marker's look settings (Quests/QuestMark.lua): not levers, so Autopilot never writes them, but a click on Best
-- settings puts each at its default once (nil: the default).
FX.MARK_LOOK = { "qol.markIcon", "qol.markColour", "qol.markFrame", "qol.markGlow", "qol.markPulse" }
-- Switches a click on Best settings turns on once. They are not levers either: they carry no routing proof, and a
-- player who turns one off again later does not make Autopilot read "customized". The guide window shows the steps, so
-- the game's quest tracker only repeats them (QoL/Toggles.lua gives it back when the switch is off).
FX.BEST_ON = { "qol.hideQuestTracker" }

function FX.Best()
	command(FX.On() and "restore" or "on")
	for _, key in ipairs(FX.MARK_LOOK) do ns.Set(key, nil) end
	for _, key in ipairs(FX.BEST_ON) do
		if ns.GetDefault(key) ~= nil then ns.Set(key, true) end
	end
end

-- Quick settings (UI/QuickSettings.lua) lists the switch first, and the arrow's Recalibrate under it. Its rows are
-- built when it opens.
ns.OnInit(function()
	local QS = ns.UI and ns.UI.QuickSettings
	if not (QS and QS.ROWS) then return end
	table.insert(QS.ROWS, 1, { kind = "toggle", key = "behavior.fastestXp", label = L["Autopilot"],
		help = FX.HELP })
	table.insert(QS.ROWS, 2, { kind = "toggle", key = "behavior.handPicked", label = L["Hand-picked quests (costs time)"],
		help = L["Costs time: Autopilot detours for quests no guide plans. Needs Autopilot on. Off: Autopilot leaves the work of a quest you took by hand alone when no guide of your route plans it. On: that work joins the route as it did before, when it is close enough to pay."] })
	table.insert(QS.ROWS, 3, { kind = "button", id = "recalibrate", label = L["Recalibrate the arrow"], onClick = function()
		local E = ns.Engine
		local line = E and E.Recalibrate and E.Recalibrate()
		if line then ns.Print(line) end
	end })
end)
