-- Clean up quest items: a small window listing the leftover quest items in the bags (Q.LeftoverSlots, the rule
-- the red border and its tooltip read: every quest tied to the item is handed in), each with its own Delete
-- button. Deleting takes two presses of that button within QuestDB.LEFTOVER_ARM seconds (the first arms the row
-- and its button says so, the second deletes); nothing is ever deleted without both. Opened by the guide window's
-- menu ("Clean up quest items (N)") and /hophopquest questitems; off with the fork.questItemCleanup switch.
-- UI.ShowQuestItemRoom(), UI.QuestItemCount() -> number of leftovers (0 with the switch off).
-- Built on first use; colours are Theme tokens only, rows as the quest log cleanup's (UI/QuestRoom.lua).

local ADDON, ns = ...
local UI, Theme, W, Anim = ns.UI, ns.Theme, ns.Widgets, ns.Anim
local L = ns.L

local WIDTH = 380
local PAD = 24
local HEAD_H = 56
local ROW_H = 36
local ROW_GAP = 6
local MAX_ROWS = 9
local MARGIN = 24
local ICON = 28

local F
local list = {}

local function on()
	return ns.Fork == nil or ns.Fork.On("questItemCleanup")
end

local function Q() return ns.QuestDB end

-- How many leftovers the bags hold now (the menu row's count).
function UI.QuestItemCount()
	if not (on() and Q() and Q().LeftoverSlots) then return 0 end
	return #Q().LeftoverSlots()
end

local function press(self)
	local r = Q().PressLeftover(self.psEntry)
	if r == "deleted" then ns.Print(L["Deleted %s."]:format(self.psEntry.name)) end
	UI.LayoutQuestItemRoom()
	if r == "armed" then C_Timer.After(Q().LEFTOVER_ARM + 0.1, function() UI.LayoutQuestItemRoom() end) end
end

local function build()
	F = CreateFrame("Frame", "HopHopQuestQuestItemRoom", ns.UIParent)
	F:SetFrameStrata("DIALOG")
	F:SetToplevel(true)
	F:SetClampedToScreen(true)
	F:EnableMouse(true)
	F:SetMovable(true)
	F:SetWidth(WIDTH)
	F:SetPoint("CENTER", UIParent, "CENTER", 0, 120)
	F:Hide()
	Theme.Skin(F, "window")

	local head = CreateFrame("Frame", nil, F)
	head:SetPoint("TOPLEFT", F, "TOPLEFT", 1, -1)
	head:SetPoint("TOPRIGHT", F, "TOPRIGHT", -1, -1)
	head:SetHeight(HEAD_H)
	ns.DragWindow(head, F)
	F.Band = Theme.Band(head, "BACKGROUND", -5)
	F.Band:SetAllPoints(head)
	F.Band:SetTexCoord(Theme.BandCoords(WIDTH - 2, HEAD_H))
	F.Close = W.IconButton(head, "close", 28, L["Close"], function() F:Hide() end, 14)
	F.Close:SetPoint("TOPRIGHT", head, "TOPRIGHT", -12, -14)
	W.FrameClose(F, F.Close)
	F.Title = W.Text(head, "title", "text")
	F.Title:SetPoint("LEFT", head, "LEFT", PAD, 0)
	F.Title:SetPoint("RIGHT", F.Close, "LEFT", -8, 0)
	F.Title:SetJustifyH("LEFT")
	F.Title:SetWordWrap(true)
	F.Title:SetMaxLines(2)
	F.Title:SetText(L["Quest items you can delete"])

	F.Hint = W.Text(F, "note", "textDim")
	F.Hint:SetPoint("TOPLEFT", F, "TOPLEFT", PAD, -(HEAD_H + 12))
	F.Hint:SetWidth(WIDTH - PAD * 2)
	F.Hint:SetJustifyH("LEFT")
	F.Hint:SetWordWrap(true)

	F.List = W.Scroll(F)
	F.List.Child:SetWidth(WIDTH - PAD * 2)
	F.rows = {}
	F:SetScript("OnShow", function(self) Anim.To(self, "alpha", 0, 1, Anim.FAST, "out") end)
	ns.CloseOnEscape("HopHopQuestQuestItemRoom")
	if ns.Gamepad and ns.Gamepad.Register then ns.Gamepad.Register(F, {}) end
end

local function rowEnter(self)
	W.Tooltip(self, "ANCHOR_RIGHT", self.psEntry and self.psEntry.name or "", { L["Related quests completed (likely safe to delete)"] })
end

local function row(i)
	local r = F.rows[i]
	if r then return r end
	r = CreateFrame("Frame", nil, F.List.Child)
	r:SetHeight(ROW_H)
	r:EnableMouse(true)
	r:SetScript("OnEnter", rowEnter)
	r:SetScript("OnLeave", function(self) W.HideTooltip(self) end)
	r.Icon = r:CreateTexture(nil, "ARTWORK")
	r.Icon:SetSize(ICON, ICON)
	r.Icon:SetPoint("LEFT", r, "LEFT", 0, 0)
	r.Title = W.Text(r, "label", "text")
	r.Title:SetPoint("TOPLEFT", r.Icon, "TOPRIGHT", 8, 0)
	r.Title:SetJustifyH("LEFT")
	r.Title:SetWordWrap(false)
	r.Why = W.Text(r, "note", "textDim")
	r.Why:SetPoint("TOPLEFT", r.Title, "BOTTOMLEFT", 0, -2)
	r.Why:SetJustifyH("LEFT")
	r.Why:SetWordWrap(false)
	r.Delete = W.Button(r, L["Delete"], press, { ghost = true, danger = true, height = 24 })
	r.Delete:SetPoint("RIGHT", r, "RIGHT", 0, 0)
	F.rows[i] = r
	return r
end

-- Fill the list from the bags as they are now.
function UI.LayoutQuestItemRoom()
	if not (F and F:IsShown()) then return end
	list = on() and Q().LeftoverSlots() or {}
	F.Hint:SetText(#list == 0 and L["No quest item in your bags is finished with."]
		or L["Every quest these items belong to is handed in. Delete asks twice: press it, then press it again within a few seconds."])
	local armed = Q().ArmedLeftover()
	local top = HEAD_H + 12 + F.Hint:GetStringHeight() + 12
	local rowW = WIDTH - PAD * 2
	local y = 0
	for i, e in ipairs(list) do
		local r = row(i)
		r:ClearAllPoints()
		r:SetPoint("TOPLEFT", F.List.Child, "TOPLEFT", 0, -y)
		r:SetWidth(rowW)
		r.psEntry, r.Delete.psEntry = e, e
		r.Icon:SetTexture(e.icon)
		r.Title:SetText(e.count > 1 and (e.name .. " x" .. e.count) or e.name)
		r.Why:SetText(L["Related quests completed (likely safe to delete)"])
		local isArmed = armed ~= nil and armed.bag == e.bag and armed.slot == e.slot and armed.id == e.id and armed.count == e.count
		W.SetButtonText(r.Delete, isArmed and L["Press again to delete"] or L["Delete"])
		local textW = rowW - ICON - 8 - (r.Delete:GetWidth() + 8)
		r.Title:SetWidth(textW)
		r.Why:SetWidth(textW)
		r:Show()
		y = y + ROW_H + ROW_GAP
	end
	for i = #list + 1, #F.rows do F.rows[i]:Hide() end
	local screen = UIParent:GetHeight() or 0
	local view = math.min(y, MAX_ROWS * (ROW_H + ROW_GAP))
	if screen > 0 then view = math.min(view, math.max(ROW_H + ROW_GAP, screen - MARGIN * 2 - top - (PAD - 6))) end
	F.List:ClearAllPoints()
	F.List:SetPoint("TOPLEFT", F, "TOPLEFT", PAD, -top)
	F.List:SetPoint("TOPRIGHT", F, "TOPRIGHT", -1, -top)
	F.List:SetHeight(math.max(1, view))
	F.List.Child:SetWidth(rowW)
	W.SetScrollContent(F.List, y, view)
	F:SetHeight(top + view + PAD - 6)
end

function UI.ShowQuestItemRoom()
	if not on() then return false end
	if not F then build() end
	F:Show()
	F:Raise()
	UI.LayoutQuestItemRoom()
	return true
end

ns.On("LEFTOVERS_ARMED", function() UI.LayoutQuestItemRoom() end)
ns.RegisterEvent("BAG_UPDATE_DELAYED", function() UI.LayoutQuestItemRoom() end)
ns.RegisterCommand("questitems", function() UI.ShowQuestItemRoom() end, L["List the quest items in your bags you can delete"])
