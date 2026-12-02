-- The On the way list's look (fork, switch fork.onTheWayList; UI/OnTheWayList.lua holds the words). The panel gets a
-- bright bar on its left edge and a fading rule under its header, so the list reads as the route's own block. While
-- the list shows, the bar slowly dims and brightens (a looping alpha bounce the client runs: no Lua per frame),
-- stopped in combat and with ui.reduceMotion on.
--
-- Only two small textures, the bar (3 px wide) and the rule (1 px high), and nothing that covers a row's text: an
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
-- The idle breath: the bar slowly dims and brightens while the list is on screen, so it does not blend in.
Fx.BREATH = { seconds = 2.2, low = 0.45 }

local function on() return ns.Fork ~= nil and ns.Fork.On("onTheWayList") end

local function quiet()
	if ns.Anim and ns.Anim.Reduced and ns.Anim.Reduced() then return true end
	return InCombatLockdown ~= nil and InCombatLockdown() and true or false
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
		d.rule = W.Tex(hb, "ARTWORK", nil, nil, 1)
		d.rule:SetHeight(1)
		d.rule:SetPoint("TOPLEFT", here.Label, "BOTTOMLEFT", 0, -1)
		d.rule:SetPoint("RIGHT", here.Panel, "RIGHT", -8, 0)
		here.psFx = d
	end
	d.bar:SetShown(show)
	d.rule:SetShown(show)
	Fx.Breathe(d, show and not quiet())
	if not show then return end
	local r, g, b = Theme.Accent()
	d.bar:SetVertexColor(r, g, b, Fx.BAR_ALPHA)
	d.rule:SetVertexColor(r, g, b, Fx.RULE_ALPHA)
end
