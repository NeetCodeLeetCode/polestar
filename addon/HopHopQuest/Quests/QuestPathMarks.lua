-- The route icons in the quest log and the objective tracker (docs/QUEST-PATH.md): after each quest title an icon and
-- a dim word say where the quest stands against the route (QuestPath.lua: on route, later, dungeon, off route, skip),
-- and the hover says why. The older "guide" mark and "kept for" text step back for a quest the icon covers
-- (QuestPath.Owns, one line in Quests/QuestGuides.lua and Quests/KeptFor.lua).
-- Setting: the fork switch fork.questPath (the "My features" page).
--
-- Surfaces, post-hooks as KeptFor.lua's and QuestGuides.lua's (written after them, so their text goes first; every
-- write is SetText on an unprotected FontString or a line on the tooltip just shown, so it works in combat):
--   * Quest log: global QuestLogQuests_Update, then QuestScrollFrame.titleFramePool:EnumerateActive(); button.Text,
--     button.questID. Tooltip: global QuestMapLogTitleButton_OnEnter.
--   * Tracker: the QuestObjectiveTracker and CampaignQuestObjectiveTracker UpdateSingle(quest), then the block's
--     HeaderText; its hover is HookScript on the header button.
-- The word goes after the icon when it adds no line to the title, else the icon alone, else nothing (the hover says
-- it whole). Off while HopHopQuest is hidden and with the gamepad interface (QuestLevels.lua's reasons).
--
-- A change of the route, the level or the log redraws the icons of the titles in view once, after a short wait; a
-- title whose answer did not change is left alone.

local ADDON, ns = ...
local QP = ns.QuestPath
local L = ns.L

local readable = ns.Compat.Readable
local textOf = ns.Compat.TextOf
local type, pairs = type, pairs

local weak = { __mode = "k" }
local questOf = setmetatable({}, weak) -- obj -> questID of the title Blizzard drew last
local origText = setmetatable({}, weak) -- obj -> text before this file's icon
local ourText = setmetatable({}, weak) -- obj -> text this file set
local drawn = setmetatable({}, weak) -- obj -> the answer it shows ("state:code")

local enabled = false
local REFRESH_WAIT = 0.3

local function wanted()
	return QP.On() and not ns.Hidden() and not ns.GamepadUI()
end

local function key(st)
	return st and (st.state .. ":" .. st.code) or nil
end

---------------------------------------------------------------------------
-- Titles
---------------------------------------------------------------------------

local function dim(s)
	return "|c" .. ns.Theme.Hex("textDim") .. s .. "|r"
end

local function apply(obj)
	local q = questOf[obj]
	if not q then return end
	local text = textOf(obj)
	if type(text) ~= "string" or text == "" or text == ourText[obj] then return end
	local st = QP.State(q)
	if not st then return end
	local lines = obj:GetNumLines()
	local icon = QP.Icon(st, 12)
	local new = text .. " " .. icon .. " " .. dim(QP.Label(st))
	obj:SetText(new)
	if obj:GetNumLines() > lines then
		new = text .. " " .. icon
		obj:SetText(new)
		if obj:GetNumLines() > lines then
			obj:SetText(text)
			return
		end
	end
	origText[obj], ourText[obj], drawn[obj] = text, new, key(st)
end

local function restore(obj)
	local ours = ourText[obj]
	if ours and textOf(obj) == ours then obj:SetText(origText[obj]) end
	ourText[obj], origText[obj], drawn[obj] = nil, nil, nil
end

-- Blizzard just drew quest q's title into obj.
local function mark(obj, q)
	if not obj then return end
	ourText[obj], origText[obj], drawn[obj] = nil, nil, nil
	q = readable(q)
	if type(q) ~= "number" or q <= 0 then
		questOf[obj] = nil
		return
	end
	questOf[obj] = q
	if enabled then apply(obj) end
end

-- The route, the level or the log changed: draw again the titles in view whose answer is not the one they show.
local function refresh()
	if not enabled then return end
	for obj, q in pairs(questOf) do
		if obj.IsVisible and obj:IsVisible() and key(QP.State(q)) ~= drawn[obj] then
			restore(obj)
			apply(obj)
		end
	end
end

local queued = false
local function schedule()
	if queued or not enabled then return end
	queued = true
	ns.After(REFRESH_WAIT, function()
		queued = false
		refresh()
	end)
end

---------------------------------------------------------------------------
-- Hover
---------------------------------------------------------------------------

-- The state, its reason, the ∞ line and the legend, on a tooltip that is showing. -> true when lines were added.
local function addLines(tip, q)
	local st = enabled and QP.State(q)
	if not st then return false end
	local T = ns.Theme
	local lines = QP.Hover(st, q)
	tip:AddLine(" ")
	tip:AddLine(lines[1], T.Color("text"))
	for i = 2, #lines - 1 do tip:AddLine(lines[i], T.Color("textDim"), true) end
	local r, g, b = T.Color("textMuted")
	tip:AddLine(lines[#lines], r, g, b, true)
	return true
end

local function onLogEnter(button)
	if not enabled or type(button) ~= "table" or not GameTooltip or GameTooltip:GetOwner() ~= button then return end
	local q = readable(button.questID)
	if type(q) == "number" and addLines(GameTooltip, q) then
		ns.Theme.TipDots(GameTooltip)
		GameTooltip:Show()
	end
end

local hovered = setmetatable({}, weak) -- frame -> the quest it speaks for
local ownTip = setmetatable({}, weak) -- frame -> true when the tooltip is this file's own

local function onEnter(frame)
	local q = hovered[frame]
	if not (enabled and q and GameTooltip) then return end
	if GameTooltip:IsShown() and GameTooltip:GetOwner() == frame then
		addLines(GameTooltip, q)
	else
		GameTooltip:SetOwner(frame, "ANCHOR_LEFT")
		GameTooltip:SetText(ns.UI.QuestTitle(q) or (L["Quest"] .. " " .. q), 1, 1, 1, 1, true)
		if not addLines(GameTooltip, q) then
			GameTooltip:Hide()
			return
		end
		ownTip[frame] = true
	end
	ns.Theme.TipDots(GameTooltip)
	GameTooltip:Show()
end

local function onLeave(frame)
	if ownTip[frame] then
		ownTip[frame] = nil
		if GameTooltip and GameTooltip:GetOwner() == frame then GameTooltip:Hide() end
	end
end

local function hoverable(frame, q)
	if type(frame) ~= "table" or not frame.HookScript then return end
	if hovered[frame] == nil then
		frame:HookScript("OnEnter", onEnter)
		frame:HookScript("OnLeave", onLeave)
	end
	hovered[frame] = q
end

---------------------------------------------------------------------------
-- Surfaces
---------------------------------------------------------------------------

local function onLogUpdate()
	local pool = QuestScrollFrame and QuestScrollFrame.titleFramePool
	if not pool then return end
	for button in pool:EnumerateActive() do mark(button.Text, button.questID) end
end

local function onTrackerUpdate(module, quest)
	if not (quest and quest.GetID and module.GetExistingBlock) then return end
	local q = readable(quest:GetID())
	if type(q) ~= "number" then return end
	local block = module:GetExistingBlock(q)
	if not block then return end
	if block.HeaderText then mark(block.HeaderText, q) end
	local header = block.HeaderButton
	hoverable(type(header) == "table" and header or block, q)
end

-- Each: ready() -> true once the client defines what install() hooks.
local SURFACES = {
	{
		ready = function() return type(QuestLogQuests_Update) == "function" and QuestScrollFrame ~= nil end,
		install = function() hooksecurefunc("QuestLogQuests_Update", onLogUpdate) end,
	},
	{
		ready = function() return type(QuestObjectiveTracker) == "table" and QuestObjectiveTracker.UpdateSingle ~= nil end,
		install = function() hooksecurefunc(QuestObjectiveTracker, "UpdateSingle", onTrackerUpdate) end,
	},
	{
		ready = function()
			return type(CampaignQuestObjectiveTracker) == "table" and CampaignQuestObjectiveTracker.UpdateSingle ~= nil
		end,
		install = function() hooksecurefunc(CampaignQuestObjectiveTracker, "UpdateSingle", onTrackerUpdate) end,
	},
	{
		ready = function() return type(QuestMapLogTitleButton_OnEnter) == "function" end,
		install = function() hooksecurefunc("QuestMapLogTitleButton_OnEnter", onLogEnter) end,
	},
}

local pending = #SURFACES

local function installReady()
	for i = 1, #SURFACES do
		local s = SURFACES[i]
		if not s.done and s.ready() then
			s.done = true
			pending = pending - 1
			s.install()
		end
	end
	return pending == 0
end

local function onAddonLoaded()
	if installReady() then ns.UnregisterEvent("ADDON_LOADED", onAddonLoaded) end
end

local function sync()
	local on = wanted()
	if on == enabled then return end
	enabled = on
	if on then
		for obj in pairs(questOf) do apply(obj) end
	else
		for obj in pairs(ourText) do restore(obj) end
	end
end

ns.On("SETTING_CHANGED", function(path)
	if path == "fork.questPath" or path == "fork" or path == "" or path == nil then sync() end
end)
ns.On("HOPHOPQUEST_HIDDEN", sync)
QP.Watch(schedule)

ns.OnInit(function()
	enabled = wanted()
	if ns.GamepadUI() then return end
	if not installReady() then ns.RegisterEvent("ADDON_LOADED", onAddonLoaded) end
end)
