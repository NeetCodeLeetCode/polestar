-- The route strip (fork, switch fork.onTheWayToast): while the arrow leads to a line off the guide's own next stop (a
-- modified route, Core/Detour.lua), a one-line strip in the guide window, over the step's goals, says where the arrow
-- leads now: "Route now: Kobold Vermin, then Young Wolf", in the detour colour. The step the window shows stays the
-- guide's; this line is the only place in the window that says the arrow is elsewhere.
--
-- It says every line the arrow holds, of any size, so the arrow never points at something the window does not name (a
-- pick-up a foot away included: the window is the one place that says what the arrow leads to). It writes nothing: it
-- reads Detour.Line() (the line, held Detour.HOLD seconds after the arrow lets it go, so it does not blink) and the
-- stops the advisor worded (Core/Advice.lua, Advice.Path). It is laid out by the window (UI/GuideFrameLayout.lua, one
-- call) and the window lays out again when the detour comes, changes or goes (DETOUR_CHANGED). No text is kept: it is
-- read at each layout, so it never says a line the arrow let go.
--
-- With Autopilot on (Core/Hands.lua) the toast and the rows stay quiet, so the strip holds the one way to say no: a
-- Skip at its end. It sends the arrow back to the guide, and the objective is never offered again on this character
-- (Engine.SkipHeldLine(true)). The guide's own step for it stays.
--
--   UI.RouteStrip.Layout(width, y) -> height     place it y down the guide window's card; 0 while there is no detour
--   UI.RouteStrip.Wants() -> bool                the window is open and a detour is on (the toast then leaves out
--                                                the words the strip says)
--   UI.RouteStrip.Frame()

local ADDON, ns = ...
local UI, Theme, W, Anim, L = ns.UI, ns.Theme, ns.Widgets, ns.Anim, ns.L
local max, floor = math.max, math.floor

local RS = {}
UI.RouteStrip = RS

local INSET, STRIPE, GAP = 8, 3, 6
local SKIP_W, SKIP_H = 44, 18

local f
local laidFor = false -- the detour the last layout read (active()), or false: the strip lays out again when it changes

local function window() return UI.GuideFrame end

-- The detour the strip says, or nil. The On the way list's first row names a line the arrow holds of its own (fork,
-- UI/OnTheWayList.lua): the strip leaves that line to the row, so one place names it.
local function active()
	if UI.WayNames and UI.WayNames() then return nil end
	return ns.Detour and ns.Detour.Line() or nil
end

local function textOf(d)
	local A, AS = ns.Advice, UI.AdviceStyle
	local path = A and A.Path(d)
	if not path then return nil end
	return (AS and AS.Detour(L["Route now"]) or L["Route now"]) .. ": " .. path
end

function RS.Wants()
	local G = window()
	return active() ~= nil and G ~= nil and G.frame ~= nil and G.frame:IsVisible() and true or false
end

function RS.Frame() return f end

local function build(card)
	if f or not card then return f end
	f = CreateFrame("Frame", nil, card)
	f:Hide()
	f.Stripe = W.Tex(f, "ARTWORK", nil, "detour")
	f.Stripe:SetPoint("TOPLEFT", f, "TOPLEFT", 0, 0)
	f.Stripe:SetPoint("BOTTOMLEFT", f, "BOTTOMLEFT", 0, 0)
	f.Stripe:SetWidth(STRIPE)
	local G = window()
	f.Text = (G and G.Text or W.Text)(f, "small", "text")
	f.Text:SetWordWrap(true)
	f.Text:SetMaxLines(2)
	f.Skip = W.Button(f, L["Skip"], RS.Skip, { ghost = true, height = SKIP_H })
	f.Skip:SetScript("OnEnter", function(b)
		W.Tooltip(b, "ANCHOR_TOP", L["Skip"], { L["The arrow goes back to the guide and does not take this objective again on this character. The guide's own step for it stays."] })
	end)
	f.Skip:SetScript("OnLeave", function(b) W.HideTooltip(b) end)
	f.Skip:Hide()
	return f
end

-- With Autopilot on, the arrow took a line by itself: the strip offers Skip (the toast and rows are quiet).
local function skips()
	local H, E = ns.Hands, ns.Engine
	return H ~= nil and H.On() and E ~= nil and E.HeldLine ~= nil and E.HeldLine() ~= nil
end

-- The Skip on the strip: the arrow goes back to the guide, the objective for good.
function RS.Skip()
	local E = ns.Engine
	if E and E.SkipHeldLine then E.SkipHeldLine(true) end
	if ns.Detour then ns.Detour.Clear() end
end

function RS.Layout(width, y)
	local G = window()
	local d = active()
	laidFor = d or false
	local text = d and textOf(d)
	if not text then
		if f then f:Hide() end
		return 0
	end
	if not build(G and G.parts and G.parts.card) then return 0 end
	local w = width - INSET * 2
	local x = STRIPE + 8
	local skip = skips()
	-- As wide as its label in the client's language ("Überspringen"), at least SKIP_W.
	local bw = max(SKIP_W, floor(f.Skip.Label:GetStringWidth() + 16 + 0.5))
	f.Skip.psFixedWidth = bw
	f.Skip:SetWidth(bw)
	f.Text:SetWidth(max(40, w - x - 6 - (skip and bw + 6 or 0)))
	f.Text:SetText(text)
	f.Text:ClearAllPoints()
	f.Text:SetPoint("TOPLEFT", f, "TOPLEFT", x, -4)
	local h = floor(max(8 + f.Text:GetStringHeight(), skip and SKIP_H + 4 or 0) + 0.5)
	f.Skip:ClearAllPoints()
	f.Skip:SetPoint("RIGHT", f, "RIGHT", -4, 0)
	f.Skip:SetShown(skip)
	f:SetSize(w, h)
	f:ClearAllPoints()
	f:SetPoint("TOPLEFT", f:GetParent(), "TOPLEFT", INSET, -(y + GAP))
	local fresh = not f:IsShown()
	f:Show()
	if fresh then Anim.To(f, "alpha", 0, 1, Anim.BASE, "out") end
	return h + GAP * 2 -- the same gap above and below, so the strip never touches the goal row
end

-- The detour came, changed or went: the window lays out again. A hidden window does not: its OnShow renders it afresh.
ns.On("DETOUR_CHANGED", function()
	local G = window()
	if G and G.Layout and G.frame and G.frame:IsShown() then G.Layout() end
end)

-- Who names the held line changed (fork): the On the way list's lines changed, the arrow took or let go of a line, or
-- the list was switched. The list's first row can take the line the strip says, or give it back; the strip lays out
-- again at once when its own answer changed, so the strip and the row never both name a line, not for one frame (the
-- Human rogue evening of 2026-12-02, one-place-per-line). The list redraws only itself when its height stays.
local function lookAgain()
	local G = window()
	if not (G and G.Layout and G.frame and G.frame:IsShown()) then return end
	if (active() or false) ~= laidFor then G.Layout() end
end
for _, event in ipairs({ "WHILE_HERE_CHANGED", "ON_THE_WAY_TOOK", "ON_THE_WAY_DONE" }) do ns.On(event, lookAgain) end
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.onTheWayList" or path == "fork" or path == "" then lookAgain() end
end)
