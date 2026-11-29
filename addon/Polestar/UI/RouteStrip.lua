-- The route strip (fork, switch fork.onTheWayToast): while the arrow holds a line off the guide's own next stop (work
-- on the way: Core/OnTheWay.lua), a one-line strip in the guide window, over the step's goals, says where the arrow
-- leads now: "Route now: Kobold Vermin, then Young Wolf". The step the window shows stays the guide's; this line is
-- the only place that says the arrow is elsewhere, also when no toast came (a small detour is taken without one).
--
-- It writes nothing: it reads Engine.HeldLine() (the line the arrow still holds, or nil) and the stops the advisor
-- worded (Core/Advice.lua, Advice.Path). It is laid out by the window (UI/GuideFrameLayout.lua, one call) and made
-- again when the held line comes, changes or goes. No text is kept: it is read at each layout, so it never says a
-- line the arrow let go.
--
--   UI.RouteStrip.Layout(width, y) -> height     place it y down the guide window's card; 0 while there is no line
--   UI.RouteStrip.Wants() -> bool                the window is open and the arrow holds a line (the toast then
--                                                leaves out the words the strip says)
--   UI.RouteStrip.Frame()

local ADDON, ns = ...
local UI, Theme, W, Anim, L = ns.UI, ns.Theme, ns.Widgets, ns.Anim, ns.L
local max, floor = math.max, math.floor

local RS = {}
UI.RouteStrip = RS

local INSET, STRIPE, GAP = 8, 3, 6

local f
local key -- the held line's key on screen: relaid out when it changes
local pending = false

local function window() return UI.GuideFrame end

-- The line the arrow holds, when the strip may say it: the switch is on.
local function held()
	if not (ns.Fork and ns.Fork.On("onTheWayToast")) then return nil end
	local E = ns.Engine
	return E and E.HeldLine and E.HeldLine() or nil
end

local function keyOf(d)
	return d and (tostring(d.goal) .. "|" .. table.concat(d.stops or {}, "|")) or nil
end

local function textOf(d)
	local A, AS = ns.Advice, UI.AdviceStyle
	local path = A and A.Path(d)
	if not path then return nil end
	return (AS and AS.Gain(L["Route now"]) or L["Route now"]) .. ": " .. path
end

function RS.Wants()
	local G = window()
	return held() ~= nil and G ~= nil and G.frame ~= nil and G.frame:IsVisible() and true or false
end

function RS.Frame() return f end

local function build(card)
	if f or not card then return f end
	f = CreateFrame("Frame", nil, card)
	f:Hide()
	f.Stripe = W.Tex(f, "ARTWORK", nil, "success")
	f.Stripe:SetPoint("TOPLEFT", f, "TOPLEFT", 0, 0)
	f.Stripe:SetPoint("BOTTOMLEFT", f, "BOTTOMLEFT", 0, 0)
	f.Stripe:SetWidth(STRIPE)
	local G = window()
	f.Text = (G and G.Text or W.Text)(f, "small", "text")
	f.Text:SetWordWrap(true)
	f.Text:SetMaxLines(2)
	return f
end

function RS.Layout(width, y)
	local G = window()
	local d = held()
	local text = d and textOf(d)
	if not text then
		if f then f:Hide() end
		return 0
	end
	if not build(G and G.parts and G.parts.card) then return 0 end
	local w = width - INSET * 2
	local x = STRIPE + 8
	f.Text:SetWidth(max(40, w - x - 6))
	f.Text:SetText(text)
	f.Text:ClearAllPoints()
	f.Text:SetPoint("TOPLEFT", f, "TOPLEFT", x, -4)
	local h = floor(8 + f.Text:GetStringHeight() + 0.5)
	f:SetSize(w, h)
	f:ClearAllPoints()
	f:SetPoint("TOPLEFT", f:GetParent(), "TOPLEFT", INSET, -(y + GAP))
	local fresh = not f:IsShown()
	f:Show()
	if fresh then Anim.To(f, "alpha", 0, 1, Anim.BASE, "out") end
	key = keyOf(d)
	return h + GAP
end

-- The held line came, changed or went: the window lays out again, once, a moment later (the arrow plans inside the
-- event that tells of it).
local function refresh()
	if pending then return end
	pending = true
	ns.After(0.05, function()
		pending = false
		local d = held()
		if keyOf(d) == key then return end
		key = keyOf(d)
		local G = window()
		if G and G.Layout and G.frame then G.Layout() end
	end)
end

for _, event in ipairs({ "ON_THE_WAY_TOOK", "ON_THE_WAY_DONE", "WAYPOINT_CHANGED", "STEP_CHANGED", "GUIDE_CHANGED" }) do
	ns.On(event, refresh)
end
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.onTheWayToast" then refresh() end
end)
