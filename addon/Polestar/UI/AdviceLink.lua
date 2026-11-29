-- Clickable names (fork, with the advisor's switch fork.betterWay, Core/Advice.lua): the name an advisor message
-- stands for opens the world map at its place, with a marker there until the map closes. One link for every surface
-- that shows the advisor's words: the On the way toast's line (UI/OnTheWayToast.lua) and the title of a card on the
-- shared card (UI/ClassToast.lua: route advice, Next stop). A surface hands it the change's place (Advice.Where).
--
--   AdviceLink.Bind(owner, fs, where) -> button | nil   text fs of frame owner opens the map at `where` on a click,
--                                       with the house link look under the cursor (UI W.Link); nil (or the switch
--                                       off) takes the click away. The button is made on the first text that links,
--                                       so a card with no place (a class card, a preview) costs nothing.
--                                       where = { map, x, y, f, quest?, label? } | { quest }
--   AdviceLink.Show(where) -> opened    the world map at where's map, its marker at the place (layer
--                                       AdviceLink.LAYER). A quest alone: its work's place (Engine.QuestPlace), else
--                                       the quest log at it (ns.ShowInQuestLog). In combat the map stays shut.
--   AdviceLink.Shown() -> where | nil   the place marked now
--   AdviceLink.Clear()                  the marker goes (the map closed)

local ADDON, ns = ...
local UI, W, Theme = ns.UI, ns.Widgets, ns.Theme
local L = ns.L

local AL = {}
UI.AdviceLink = AL

AL.LAYER = "adviceLink"

local shown

local function on()
	local A = ns.Advice
	return A ~= nil and A.On()
end

function AL.Shown() return shown end

function AL.Clear()
	if not shown then return end
	shown = nil
	local P = ns.Pins
	if P and P.ClearLayer then P.ClearLayer(AL.LAYER) end
end

-- The map closing takes the marker with it (as Maps/Dungeons.lua's entrance).
local hooked = false
local function hookMap()
	if hooked then return end
	local M = ns.MapCanvas
	hooked = M ~= nil and WorldMapFrame ~= nil and M.Watch(WorldMapFrame, function(_, what)
		if what == "hide" then AL.Clear() end
	end) and true or false
end

-- where's own place, else its quest's.
local function placeOf(where)
	if where.map and where.x and where.y then return where end
	local E = ns.Engine
	local p = where.quest and E and E.QuestPlace and E.QuestPlace(where.quest)
	if p then p.label = where.label end
	return p
end

-- The marker's words: the place's own name, else its quest's title.
local function labelOf(p)
	return p.label or (p.quest and ns.Compat.GetQuestTitle(p.quest)) or nil
end

function AL.Show(where)
	if not (type(where) == "table" and on()) then return false end
	local p, C = placeOf(where), ns.Compat
	if not p then
		return where.quest ~= nil and ns.ShowInQuestLog ~= nil and ns.ShowInQuestLog(where.quest) or false
	end
	if C.InCombat() then
		ns.Print(L["The map stays shut in combat."])
		return false
	end
	if not ns.Compat.OpenWorldMap(p.map) then return false end
	hookMap()
	local P = ns.Pins
	if P and P.SetLayer then
		P.SetLayer(AL.LAYER, { {
			map = p.map, x = p.x, y = p.y, f = p.f, icon = "map:pin", state = "focus", glow = true, pulse = true,
			priority = 3, tooltip = labelOf(p),
		} }, { world = true, minimap = false, edge = false })
	end
	shown = p
	return true
end

local function enter(self)
	self.Line:Show()
	W.SimpleTip(self)
end
local function leave(self)
	self.Line:Hide()
	W.HideTip(self)
end
local function click(self) AL.Show(self.psWhere) end

function AL.Bind(owner, fs, where)
	local b, live = fs.psLink, where ~= nil and on() and ns.Compat.CanOpenWorldMap()
	if not (b or live) then return nil end
	if not b then
		b = CreateFrame("Button", nil, owner)
		b:SetAllPoints(fs)
		b.Line = b:CreateTexture(nil, "ARTWORK")
		b.Line:SetTexture(Theme.Media("white"))
		b.Line:SetPoint("TOPLEFT", fs, "BOTTOMLEFT", 0, -2)
		b.Line:SetPoint("TOPRIGHT", fs, "BOTTOMRIGHT", 0, -2)
		W.Painter(b.Line, function(t)
			t:SetHeight(Theme.Pixel(b))
			t:SetVertexColor(Theme.Accent())
		end)
		b.Line:Hide()
		b.psTip = L["Click to see it on the map"]
		b:SetScript("OnEnter", enter)
		b:SetScript("OnLeave", leave)
		b:SetScript("OnClick", click)
		fs.psLink = b
	end
	b.psWhere = where
	b:SetShown(live)
	return b
end
