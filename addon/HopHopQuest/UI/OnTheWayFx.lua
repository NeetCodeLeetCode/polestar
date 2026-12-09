-- The On the way list's look (fork, switch fork.onTheWayList; UI/OnTheWayList.lua holds the words). The panel gets a
-- bright bar on its left edge and a fading rule under its header, so the list reads as the route's own block. The bar,
-- the rule, the header's words and the edge wear the pink of On the way work (UI.WayToken), the blue staying the main
-- route's. While the list shows, the bar slowly dims and brightens (a looping alpha bounce the client runs: no Lua per
-- frame), stopped in combat and with ui.reduceMotion on.
--
-- Only three textures, the bar (3 px wide), the rule (1 px high) and a faint wash behind the panel (BACKGROUND, under the
-- text), and nothing that covers a row's text: an
-- earlier glow behind the rows and a sweep of light across them showed in game as a solid block over the text, so
-- they are gone. Each texture has an explicit low-risk colour and alpha, and is hidden with the switch off.
--
--   UI.WayFx.Fill(here)   called by GF.FillHere after its rows are set: dresses the panel (made on the first fill with
--                         the switch on, hidden with it off) and starts or stops the breath

local ADDON, ns = ...
local UI, W, Theme = ns.UI, ns.Widgets, ns.Theme

local Fx = {}
UI.WayFx = Fx
Fx.BAR = 3
Fx.BAR_ALPHA = 0.95
Fx.RULE_ALPHA = 0.45
-- A soft pink shade over the whole panel, behind the rows' text, so the block reads as pink at a glance even when no row is
-- picked or on the path (the user, 2026-12-03). BACKGROUND layer only: it never covers text.
Fx.WASH_ALPHA = 0.1
-- The idle breath: the bar slowly dims and brightens while the list is on screen, so it does not blend in.
Fx.BREATH = { seconds = 2.2, low = 0.45 }

local function on() return ns.Fork ~= nil and ns.Fork.On("onTheWayList") end

-- Say to the routing report what the block drew (Course.Paint).
local function paint(surface, list)
	local C = ns.Course
	if C and C.Paint then C.Paint(surface, list) end
end

local function quiet()
	if ns.Anim and ns.Anim.Reduced and ns.Anim.Reduced() then return true end
	return ns.Compat.InCombat() and true or false
end

-- Starts or stops the bar's breath: one looping alpha bounce, made on the first start.
function Fx.Breathe(d, run)
	local t = d.bar
	local ag = t.psBreath
	if run then
		if not ag and t.CreateAnimationGroup then
			ag = t:CreateAnimationGroup()
			ag:SetLooping("BOUNCE")
			local a = ag:CreateAnimation("Alpha")
			a:SetFromAlpha(1)
			a:SetToAlpha(Fx.BREATH.low)
			a:SetDuration(Fx.BREATH.seconds)
			a:SetSmoothing("IN_OUT")
			t.psBreath = ag
		end
		if ag and not ag:IsPlaying() then ag:Play() end
	elseif ag and ag:IsPlaying() then
		ag:Stop()
		t:SetAlpha(1)
	end
end

-- The header's words: the pink of On the way work while the panel holds On the way rows (here.psWay, set by the window as it
-- fills the panel), the accent for a timed quest's panel. Also asked by a layout that sets the label's colour itself (Atlas's
-- caps heading), so the heading is the same colour whichever of the two painted last.
function Fx.PaintLabel(here)
	if not on() or not here.psFx then return end
	local token = UI.WayToken()
	W.Color(here.Label, here.psWay and token or "accent")
end

function Fx.Fill(here)
	local show = on()
	local d = here.psFx
	if not d then
		if not show then return end
		local hb = here.Body
		d = {}
		d.bar = W.Tex(hb, "ARTWORK", nil, nil, 1)
		d.bar:SetPoint("TOPLEFT", here.Panel, "TOPLEFT", 0, 0)
		d.bar:SetPoint("BOTTOMLEFT", here.Panel, "BOTTOMLEFT", 0, 0)
		d.bar:SetWidth(Fx.BAR)
		d.wash = W.Tex(hb, "BACKGROUND", nil, nil, -5)
		d.wash:SetAllPoints(here.Panel)
		d.rule = W.Tex(hb, "ARTWORK", nil, nil, 1)
		d.rule:SetHeight(1)
		d.rule:SetPoint("TOPLEFT", here.Label, "BOTTOMLEFT", 0, -1)
		d.rule:SetPoint("RIGHT", here.Panel, "RIGHT", -8, 0)
		here.psFx = d
	end
	d.bar:SetShown(show)
	d.rule:SetShown(show)
	d.wash:SetShown(show)
	Fx.Breathe(d, show and not quiet())
	if not show then
		W.Color(here.Label, "accent")
		W.Color(here.Edge, "accent", 0.9)
		paint("guide window, On the way block", {})
		paint("guide window, row stripe", {})
		return
	end
	local token, why = UI.WayToken()
	W.Color(d.bar, token, Fx.BAR_ALPHA)
	W.Color(d.rule, token, Fx.RULE_ALPHA)
	W.Color(d.wash, token, Fx.WASH_ALPHA)
	W.Color(here.Edge, token, 0.9)
	-- The header's words (a timed quest's panel says "Timed quest" in the accent as before). The window says which panel it
	-- is (here.psWay): the label's text is not a sign of it, a layout may put the goal after it or set it in capitals.
	if here.psWay == nil then here.psWay = here.Label:GetText() == UI.WayLabel() end
	local way = here.psWay
	Fx.PaintLabel(here)
	paint("guide window, On the way block", way and { { subject = "bar, rule and header", token = token, why = why } } or {})
	-- The row the arrow leads to wears a stripe (UI.WayMark); say which.
	local held = nil
	for _, r in ipairs(here.Rows) do
		if r:IsShown() and UI.WayHeld(r.psView) then held = r.psView end
	end
	paint("guide window, row stripe", held and { {
		subject = held.quest and ("quest " .. held.quest) or ("step " .. tostring(held.step) .. " goal " .. tostring(held.index)),
		token = token, why = "the arrow is on this On the way row",
	} } or {})
end
