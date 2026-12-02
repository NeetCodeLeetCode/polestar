-- A skull beside the mouse cursor while it rests on a mob an open quest objective still needs
-- (fork switch fork.killMark, the "My features" page). It tells a kill target at a glance, with no
-- target key and no nameplates. A raid marker would do the same, but SetRaidTarget is protected for addon
-- code (#4201, #4449), so the skull is drawn by this file and never touches the game's markers or a group's.
--
--   * Shown on UPDATE_MOUSEOVER_UNIT for a living, attackable unit whose npc id Quests.NeedsKill accepts;
--     the progress ("3/10") sits beside it when the objective has a count.
--   * Hidden when the mouse leaves the unit, the unit dies, the objective is done, the switch turns off,
--     or Polestar is hidden. It follows the cursor in an OnUpdate that runs only while it shows.
--   * Every API read is guarded: a missing function or a secret value means no skull, never an error.
--   Quests.KillMarkShown() -> bool, text   (tests)

local ADDON, ns = ...
local Q = ns.QuestDB

local CURSOR_DX, CURSOR_DY = 14, -22 -- px from the cursor to the skull's top left
local SIZE = 18

local frame

local function build()
	local f = CreateFrame("Frame", nil, UIParent)
	f:SetSize(SIZE, SIZE)
	f:SetFrameStrata("TOOLTIP")
	f.tex = f:CreateTexture(nil, "OVERLAY")
	f.tex:SetAllPoints(f)
	local skull = ns.Theme and ns.Theme.Media and ns.Theme.Media("icon-skull")
		or "Interface\\TargetingFrame\\UI-RaidTargetingIcon_8"
	f.tex:SetTexture(skull)
	local fs = f:CreateFontString(nil, "OVERLAY")
	local T = ns.Theme
	if T and T.Font then
		T.Font(fs, "small")
		T.SetOutline(fs, true)
	else
		fs:SetFontObject("GameFontHighlightSmall")
	end
	fs:SetPoint("LEFT", f, "RIGHT", 2, 0)
	f.count = fs
	f:Hide()
	return f
end

local function follow(f)
	if not GetCursorPosition then return end
	local x, y = GetCursorPosition()
	local scale = UIParent:GetEffectiveScale()
	if type(x) ~= "number" or type(y) ~= "number" or not scale or scale == 0 then return end
	f:ClearAllPoints()
	f:SetPoint("TOPLEFT", UIParent, "BOTTOMLEFT", x / scale + CURSOR_DX, y / scale + CURSOR_DY)
end

local function hide()
	if frame and frame:IsShown() then
		frame:Hide()
		frame:SetScript("OnUpdate", nil)
	end
end

local function on()
	return ns.Fork and ns.Fork.On("killMark") and Q.IsRunning() and not ns.Hidden()
end

-- The needed npc id under the mouse, or nil.
local function target()
	if not (UnitExists and UnitExists("mouseover")) then return nil end
	if UnitIsDead and UnitIsDead("mouseover") then return nil end
	if UnitCanAttack and not UnitCanAttack("player", "mouseover") then return nil end
	local npc = ns.Compat.GetNpcID("mouseover")
	if npc and Q.NeedsKill(npc) then return npc end
	return nil
end

local function refresh()
	local npc = on() and target()
	if not npc then return hide() end
	frame = frame or build()
	local text = Q.KillCountText(npc)
	frame.count:SetText(text or "")
	follow(frame)
	frame:SetScript("OnUpdate", follow)
	frame:Show()
end

function Q.KillMarkShown()
	if not (frame and frame:IsShown()) then return false, nil end
	return true, frame.count:GetText()
end

ns.RegisterEvent("UPDATE_MOUSEOVER_UNIT", refresh)
ns.On("QUESTDB_UPDATED", refresh)
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.killMark" or path == "fork" or path == "" then refresh() end
end)
ns.On("POLESTAR_HIDDEN", hide)
