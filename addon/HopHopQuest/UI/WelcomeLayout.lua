-- The layout page of Install (fork, switch fork.setupPage, with the mode page): "Pick a window layout",
-- one card per layout, each the real guide window drawn in that layout with its On the way block filled, and one line
-- on the player it fits. Standard is first and the default; a layout an addon brings (Atlas) follows.
--
-- The page comes after the mode pages (UI/WelcomeSetup.lua). It shows only in the full Install, and only while a layout
-- besides HopHopQuest's own is installed (Theme.LayoutPresets): without one there is nothing to choose. An account that had
-- its Install is not shown it alone: the choice is in Settings, Guide window, Presets, where the same layouts have their
-- cards, and in Install's page list (/hophopquest install).
--
-- There is one setting, ui.layout, written by Theme.SetLayout (it loads the layout's addon). The pictures are drawn by
-- UI.DrawLayoutCard (HopHopQuest_Options/UI/Looks/GuideWindow.lua), the code the Presets row draws its layout cards with. The
-- picture loads when the page first shows (the settings addon and the layout's addon load then, out of combat), so
-- nothing is loaded before it.
--
--   UI.WelcomeLayout.Choice() -> false | id        the layout in use (false: HopHopQuest's own)
--   UI.WelcomeLayout.Choose(id)                    the same as a click on that card (false: Standard)
--   UI.WelcomeLayout.Cards() -> { card, ... }      the cards shown (tests)
--   UI.WelcomeLayout.Owns() -> bool                this page picks the layout in Install (the look page leaves its list out)

local ADDON, ns = ...
local UI, L, W = ns.UI, ns.L, ns.Widgets
local Theme = ns.Theme
local WEL = UI.Welcome
local K = WEL and WEL.Kit
if not (K and K.Pages and K.solid) then return end

local WL = {}
UI.WelcomeLayout = WL

WL.KEY = "layout"
local PER_ROW, GAP, ART_H, PAD = 2, 12, 214, 10

local function on() return ns.Fork == nil or ns.Fork.On("setupPage") end

local function presets()
	return Theme.LayoutPresets and Theme.LayoutPresets() or {}
end

function WL.Owns() return on() and #presets() > 0 end

function WL.Choice()
	return Theme.LayoutId and Theme.LayoutId() or false
end

-- The line each layout gets: the player it fits. A layout without a line here says its own help.
local LINES = {
	[false] = L["Fits most players. The step and its goals come first. The On the way block sits below them."],
	atlas = L["Fits players who plan their route. The On the way card sits on top. A compact guide sits below it."],
}

-- The choices: HopHopQuest's own first, then each installed layout. { id (false: HopHopQuest's own), name, line, stage }
local function choices()
	local out = { { id = false, name = L["Standard"] .. " " .. L["(default)"], line = LINES[false], label = L["Standard"] } }
	for _, lp in ipairs(presets()) do
		local stage = lp.stage == "beta" and L["Beta"] or lp.stage == "alpha" and L["Alpha"] or nil
		out[#out + 1] = { id = lp.id, label = lp.label, stage = stage and lp.label or nil, loaded = lp.loaded,
			name = stage and string.format("%s (%s)", lp.label, stage) or lp.label,
			line = LINES[lp.id] or (type(lp.help) == "string" and lp.help or "") }
	end
	return out
end

local group = {} -- the page's cards
local loaded = false -- the settings addon and the layouts' addons, loaded once the page first shows

function WL.Cards()
	local out = {}
	for _, c in ipairs(group) do
		if c:IsShown() then out[#out + 1] = c end
	end
	return out
end

local function paint(c)
	local sel = WL.Choice() == c.psValue
	c.psSelected = sel
	c.Fill:SetShown(sel)
	c.Dot:SetShown(sel)
	c.Bar:SetShown(sel)
	if sel then
		local r, g, b = Theme.Accent()
		K.paintOutline(c, r, g, b, 1)
		c.Ring:SetVertexColor(r, g, b)
	else
		K.paintOutline(c, Theme.Wash("border"))
		c.Ring:SetVertexColor(Theme.Color("textMuted"))
	end
	W.Color(c.Name, sel and "text" or "textDim")
	W.Color(c.Desc, sel and "textDim" or "textMuted")
end

local function paintAll()
	for _, c in ipairs(group) do
		if c:IsShown() then paint(c) end
	end
end

-- Picks a layout: Theme.SetLayout writes ui.layout and loads the layout's addon. A layout still in alpha or beta says it
-- wants a /reload, as the look page's choice does.
function WL.Choose(id)
	if not Theme.SetLayout then return end
	local want = id or nil
	if (WL.Choice() or nil) ~= want then
		local ok = pcall(Theme.SetLayout, want)
		if ok and want then
			for _, ch in ipairs(choices()) do
				if ch.id == want and ch.stage and ns.Print then ns.Print(string.format(L["%s: /reload after picking it."], ch.stage)) end
			end
		end
	end
	paintAll()
end

-- The picture of each card, drawn once the page has shown (the settings addon, and so UI.DrawLayoutCard, loads then).
local function load()
	if loaded or K.inCombat() then return end
	loaded = true
	if UI.LoadOptions then pcall(UI.LoadOptions) end
	for _, lp in ipairs(presets()) do
		if not lp.loaded and Theme.LoadLayoutAddon then pcall(Theme.LoadLayoutAddon, lp.id) end
	end
end

local function draw()
	if not (loaded and UI.DrawLayoutCard) then return end
	for _, c in ipairs(group) do
		if c:IsShown() and c.psDrawn ~= c.psValue then
			c.psDrawn = c.psValue
			pcall(UI.DrawLayoutCard, c.Art, c.psValue, c.psLabel)
		end
	end
end

local function card(p)
	local c = CreateFrame("Button", nil, p)
	c.Fill = K.solid(c, "BACKGROUND", -6)
	c.Fill:SetAllPoints(c)
	K.outline(c)
	c.Art = CreateFrame("Frame", nil, c)
	c.Art:SetPoint("TOPLEFT", c, "TOPLEFT", 4, -4)
	if c.Art.SetClipsChildren then c.Art:SetClipsChildren(true) end
	c.Bar = K.solid(c, "ARTWORK", 2)
	c.Bar:SetPoint("BOTTOMLEFT", c, "BOTTOMLEFT", 0, 0)
	c.Bar:SetPoint("BOTTOMRIGHT", c, "BOTTOMRIGHT", 0, 0)
	c.Bar:SetHeight(2)
	W.Color(c.Bar, "accent")
	-- The ring and its dot, as the option cards mark the one in use: the pick shows by more than its colour.
	c.Ring = W.Tex(c, "ARTWORK", "skin-ring", nil, 0)
	c.Ring:SetSize(19, 19)
	c.Dot = W.Tex(c, "ARTWORK", "circle", "accent", 2)
	c.Dot:SetSize(7, 7)
	c.Dot:SetPoint("CENTER", c.Ring, "CENTER", 0, 0)
	c.Name = W.Text(c, "label", "text")
	c.Name:SetJustifyH("LEFT")
	c.Name:SetWordWrap(false)
	c.Desc = W.Text(c, "note", "textMuted")
	c.Desc:SetJustifyH("LEFT")
	c.Desc:SetJustifyV("TOP")
	c.Desc:SetWordWrap(true)
	c.Desc:SetSpacing(3)
	-- The picture is a live window copy with frames of its own: a button over it takes the click.
	c.Hit = CreateFrame("Button", nil, c)
	c.Hit:SetAllPoints(c)
	c.Hit:SetFrameLevel(c:GetFrameLevel() + 80)
	c.Hit:RegisterForClicks("LeftButtonUp", "RightButtonUp")
	W.Hover(c.Hit)
	c.Hit:SetScript("OnClick", function(_, button) c:Click(button) end)
	c:RegisterForClicks("LeftButtonUp", "RightButtonUp")
	c:SetScript("OnClick", function(self, button)
		-- A right-click puts the default back, as every option card's does.
		if button == "RightButton" then WL.Choose(false) else WL.Choose(self.psValue) end
	end)
	W.Painter(c, function(self)
		self.Fill:SetVertexColor(Theme.Wash("selected"))
		if self.psValue ~= nil then paint(self) end
	end)
	return c
end

local function pageShown()
	load()
	draw()
end

local function visible()
	return on() and K.Full() and #presets() > 0
end

-- After the mode pages (the setup page, and its Custom page when picked).
local function after()
	for i, pg in ipairs(K.Pages) do
		if pg.key == "setup-rows" then return i + 1 end
	end
	for i, pg in ipairs(K.Pages) do
		if pg.key == "setup" then return i + 1 end
	end
	return 2
end

table.insert(K.Pages, after(), {
	key = WL.KEY,
	shown = visible,
	build = function(P)
		K.compactHero(P.Hero, L["Pick a window layout"],
			L["Both show the same steps. You can change the layout later in Settings, Guide window, Presets."], true)
		local p = P.Body
		p.Settings = W.Link(p, L["Open the layout settings"], function() ns.Fire("SHOW_OPTIONS", "guidewindow") end, { role = "note" })
		p.Settings.psTip = nil
		p.Keep = K.keepLine(p)
		P:HookScript("OnShow", pageShown)
	end,
	layout = function(P)
		local heroH = K.layoutCompactHero(P.Hero)
		local p = P.Body
		local list = choices()
		local cw = math.floor((K.CW - GAP * (PER_ROW - 1)) / PER_ROW)
		local y, rowH = 0, 0
		for i, ch in ipairs(list) do
			local c = group[i]
			if not c then
				c = card(p)
				group[i] = c
			end
			c.psValue, c.psLabel = ch.id, ch.label
			c.Name:SetText(ch.name)
			c.Desc:SetText(ch.line)
			c:SetWidth(cw)
			c.Art:SetSize(cw - 8, ART_H)
			local textX = PAD + 14 + 12
			c.Ring:ClearAllPoints()
			c.Ring:SetPoint("LEFT", c, "TOPLEFT", PAD + 7, -(4 + ART_H + PAD + 8))
			c.Name:ClearAllPoints()
			c.Name:SetPoint("TOPLEFT", c, "TOPLEFT", textX, -(4 + ART_H + PAD))
			c.Name:SetWidth(cw - textX - PAD)
			c.Desc:SetWidth(cw - PAD * 2)
			c.Desc:ClearAllPoints()
			c.Desc:SetPoint("TOPLEFT", c, "TOPLEFT", PAD, -(4 + ART_H + PAD + 22))
			c.psH = 4 + ART_H + PAD + 22 + c.Desc:GetStringHeight() + PAD
			local col = (i - 1) % PER_ROW
			if col == 0 and i > 1 then
				y = y + rowH + GAP
				rowH = 0
			end
			K.place(c, col * (cw + GAP), y)
			rowH = math.max(rowH, c.psH)
			c:Show()
			if col == PER_ROW - 1 or i == #list then
				for k = i - col, i do group[k]:SetHeight(rowH) end
			end
			paint(c)
		end
		for i = #list + 1, #group do group[i]:Hide() end
		y = y + rowH + 14
		K.place(p.Settings, 0, y)
		y = y + 20 + 14
		K.place(p.Keep, 0, y)
		draw()
		return heroH, y + p.Keep:GetStringHeight()
	end,
	title = function(P) return P.Hero.Title:GetText() end,
})

-- The layout changed anywhere (a click here, Settings, What's new): the marks follow.
ns.On("SETTING_CHANGED", function(path)
	if path == "ui.layout" or path == "ui" or path == "" or path == nil then paintAll() end
end)
