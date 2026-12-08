-- The quest helper heads-up (fork, switch fork.automationClash): one card that tells the player once that another addon
-- also accepts and turns in quests (Core/OtherAutomation.lua: Leatrix Plus, Automate quests) while HopHopQuest's own
-- auto-accept or auto-turn-in is on. The other addon takes every quest an NPC offers, so the quests the guide skips
-- get taken too. The card does not decide: it names the clash and offers the three ways out.
--
-- The card (the heads-up card of UI/ClassToast.lua, as the Cozy Sleeping Bag offer's):
--   Open <addon>             opens the other addon's window, where its option is unticked by hand
--   Turn off HopHopQuest's      turns HopHopQuest's auto-accept and auto-turn-in off (the other addon keeps working)
--   Keep both, stop asking   the card never comes back for that addon
--   Close                    the same: it shows once for each addon
--
-- HopHopQuest never changes another addon's settings (its state is out of reach, and a saved value is overwritten at
-- logout). It shows once for each addon, after the login, and waits for the cards' one rule (Busy.CardWaits).
-- Per account: ns.DB().automationClash = { [id] = "seen" | "opened" | "off" | "keep" }.
--
--   UI.AutomationClash.On() -> bool
--   UI.AutomationClash.Due() -> entry | nil   the first clash not answered yet
--   UI.AutomationClash.Check() -> bool        show the card when one is due and the card is free
--   /hophopquest automation                      show the card again

local ADDON, ns = ...
local UI, Theme = ns.UI, ns.Theme
local L = ns.L
local format = string.format

local AC = {}
UI.AutomationClash = AC

AC.KIND = "automationclash"
AC.DELAY = 12 -- seconds after the login, so the first cards go first

function AC.On() return ns.Fork == nil or ns.Fork.On("automationClash") end

local function CT() return UI.ClassToast end

local function answers()
	local db = ns.DB()
	db.automationClash = db.automationClash or {}
	return db.automationClash
end

-- The first clash with an addon the player has not answered, or nil.
function AC.Due()
	if not AC.On() then return nil end
	local seen = answers()
	for _, entry in ipairs(ns.OtherAutomation.Clashes()) do
		if not seen[entry.id] then return entry end
	end
	return nil
end

local function answer(entry, how) answers()[entry.id] = how end

function AC.Model(entry)
	local m = { kind = AC.KIND, icon = Theme.Media("icon-accept"), iconColor = "accent", titleColor = "text" }
	m.head = L["TWO QUEST HELPERS"]
	m.title = format(L["%s also takes quests for you"], entry.name)
	m.giver = format(L["Its Automate quests option accepts every quest an NPC offers. HopHopQuest accepts only the quests of your guide."], entry.name)
	m.route = L["With both on, the quests your guide skips get taken as well. Keep the one you prefer."]
	if entry.open then
		m.act = { label = format(L["Open %s"], entry.name), run = function()
			answer(entry, "opened")
			if not ns.OtherAutomation.Open(entry) then ns.Print(format(L["%s did not open. Open it yourself and untick Automate quests."], entry.name)) end
		end, tip = format(L["Opens the window of %s. Untick Automate quests there, and HopHopQuest takes the quests alone."], entry.name) }
	end
	m.more = { label = L["Turn off HopHopQuest's"], run = function()
		answer(entry, "off")
		ns.Set("behavior.autoAccept", false)
		ns.Set("behavior.autoTurnin", false)
	end, tip = format(L["Turns off auto-accept and auto-turn-in in HopHopQuest. %s keeps taking quests."], entry.name) }
	m.off = { label = L["Keep both, stop asking"], run = function() answer(entry, "keep") end,
		tip = format(L["The card stays away for %s."], entry.name) }
	m.later = { label = L["Close"], run = function() end }
	return m
end

-- Shows the card when one is due and the card is free; otherwise it waits for the cards' one rule. -> true when shown
function AC.Check()
	local entry = AC.Due()
	if not entry then return false end
	local T = CT()
	if not (T and T.ShowCard) then return false end
	if ns.Busy and ns.Busy.CardWaits and ns.Busy.CardWaits(AC.KIND) then
		if ns.Busy.Later then ns.Busy.Later(AC.KIND, function() AC.Check() end) end
		return false
	end
	local shown = T.ShowCard(AC.Model(entry))
	if shown and not answers()[entry.id] then answer(entry, "seen") end
	return shown and true or false
end

local loggedIn = false
ns.RegisterEvent("PLAYER_ENTERING_WORLD", function()
	if loggedIn then return end
	loggedIn = true
	ns.After(AC.DELAY, function() AC.Check() end)
end)

ns.RegisterCommand("automation", function()
	local list = ns.OtherAutomation.Clashes()
	if #list == 0 then return ns.Print(L["No other addon takes quests for you."]) end
	local T = CT()
	if not (T and T.ShowCard and T.ShowCard(AC.Model(list[1]))) then ns.Print(L["The card cannot show now."]) end
end, L["Show the quest helper card again"])
