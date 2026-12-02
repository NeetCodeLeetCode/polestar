-- The On the way list's look and its one-shot shine (fork, switch fork.onTheWayList; UI/OnTheWayList.lua holds the
-- words). The panel gets a bright bar on its left edge, a soft accent glow behind its rows and a fading rule under its
-- header, so the list reads as the route's own block. A row that comes new gets one soft sweep of light in the accent;
-- the row the arrow takes (the held line) gets one in the detour colour (pink: the arrow's row). Nothing loops and
-- nothing runs per frame (the bar and glow also breathe slowly while the list shows, stopped like the sweeps): the client plays each sweep (an AnimationGroup, made on the first play of a row) and then
-- it is idle. No sweep while the window is hidden, while the window catches up after a pause, in combat, or with
-- ui.reduceMotion on; the bar, glow and rule still show then. Plain textures and one frame per row that sweeps.
--
--   UI.WayFx.Fill(here, play)   called by GF.FillHere after its rows are set: dresses the panel, and with `play` true
--                               sweeps the rows that came new and the row the arrow took since the last call
--   UI.WayFx.SWEEP              { seconds, width }: the sweep's pace and its light's width, for the tests

local ADDON, ns = ...
local UI, W, Theme = ns.UI, ns.Widgets, ns.Theme

local Fx = {}
UI.WayFx = Fx
Fx.SWEEP = { seconds = 0.75, width = 64 }
Fx.GLOW = { width = 140, alpha = 0.22 }
Fx.BAR = 3
-- The idle breath: the bar and the glow slowly dim and brighten while the list is on screen, so it does not blend in.
Fx.BREATH = { seconds = 2.2, low = 0.45 }

local function on() return ns.Fork ~= nil and ns.Fork.On("onTheWayList") end

-- A texture lit from one colour at `a0` (left) to the same colour at `a1` (right). The client's gradient call differs:
-- the older clients (Classic among them) have SetGradientAlpha(orientation, r, g, b, a, r, g, b, a) and a SetGradient
-- that takes plain numbers without alpha; the newer have SetGradient(orientation, colorMin, colorMax). Passing the
-- wrong form leaves the texture's white vertex colour solid, a white block over the row (the bug this guards). So the
-- calls run under pcall and, if none takes, the texture gets a flat tint at the mean alpha, never opaque white.
local function fade(t, r, g, b, a0, a1)
	local done = false
	if t.SetGradientAlpha then
		done = pcall(t.SetGradientAlpha, t, "HORIZONTAL", r, g, b, a0, r, g, b, a1)
	elseif t.SetGradient and CreateColor then
		t:SetVertexColor(1, 1, 1, 1)
		done = pcall(t.SetGradient, t, "HORIZONTAL", CreateColor(r, g, b, a0), CreateColor(r, g, b, a1))
	end
	if not done then t:SetVertexColor(r, g, b, (a0 + a1) / 2) end
end
Fx.Fade = fade

local function quiet()
	if ns.Anim and ns.Anim.Reduced and ns.Anim.Reduced() then return true end
	return InCombatLockdown ~= nil and InCombatLockdown() and true or false
end

-- Starts or stops the idle breath: a looping alpha bounce the client runs (no Lua per frame), one group on the bar and
-- one on the glow, made on the first start.
function Fx.Breathe(d, run)
	for _, t in ipairs({ d.bar, d.glow }) do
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
		end
	end
end

local function accent() return Theme.Accent() end
local function pink() return Theme.Color("detour") end

-- The panel's dress: made on the first fill with the switch on, hidden with it off, coloured again each fill (the
-- accent can change with the look).
local function dress(here, show)
	local d = here.psFx
	if not d then
		if not show then return end
		local hb = here.Body
		d = {}
		d.bar = W.Tex(hb, "ARTWORK", nil, nil, 1)
		d.bar:SetPoint("TOPLEFT", here.Panel, "TOPLEFT", 0, 0)
		d.bar:SetPoint("BOTTOMLEFT", here.Panel, "BOTTOMLEFT", 0, 0)
		d.bar:SetWidth(Fx.BAR)
		d.glow = W.Tex(hb, "BACKGROUND", nil, nil, -5)
		d.glow:SetPoint("TOPLEFT", here.Panel, "TOPLEFT", 0, 0)
		d.glow:SetPoint("BOTTOMLEFT", here.Panel, "BOTTOMLEFT", 0, 0)
		d.glow:SetWidth(Fx.GLOW.width)
		d.rule = W.Tex(hb, "ARTWORK", nil, nil, 1)
		d.rule:SetHeight(1)
		d.rule:SetPoint("TOPLEFT", here.Label, "BOTTOMLEFT", 0, -1)
		d.rule:SetPoint("RIGHT", here.Panel, "RIGHT", -8, 0)
		here.psFx = d
	end
	for _, t in pairs({ d.bar, d.glow, d.rule }) do t:SetShown(show) end
	Fx.Breathe(d, show and not quiet())
	if not show then return end
	local r, g, b = accent()
	d.bar:SetVertexColor(r, g, b, 0.95)
	fade(d.glow, r, g, b, Fx.GLOW.alpha, 0)
	fade(d.rule, r, g, b, 0.7, 0)
end

-- One sweep across `frame` in the colour (r, g, b): light entering at the left edge, crossing, gone at the right.
-- Made on its first play; a play in progress restarts.
local function sweep(frame, r, g, b)
	if not frame.CreateAnimationGroup then return end
	local width = frame:GetWidth()
	if not (width and width > 0) then width = 200 end
	local s = frame.psSweep
	if not s then
		local clip = CreateFrame("Frame", nil, frame)
		clip:SetAllPoints(frame)
		clip:SetFrameLevel(frame:GetFrameLevel() + 2)
		if clip.SetClipsChildren then clip:SetClipsChildren(true) end
		local t = clip:CreateTexture(nil, "OVERLAY")
		t:SetTexture(Theme.Media("white"))
		t:SetBlendMode("ADD")
		t:SetWidth(Fx.SWEEP.width)
		t:SetPoint("TOPLEFT", clip, "TOPLEFT", -Fx.SWEEP.width, 0)
		t:SetPoint("BOTTOMLEFT", clip, "BOTTOMLEFT", -Fx.SWEEP.width, 0)
		t:Hide()
		local ag = t:CreateAnimationGroup()
		local move = ag:CreateAnimation("Translation")
		move:SetDuration(Fx.SWEEP.seconds)
		move:SetSmoothing("IN_OUT")
		local fadeOut = ag:CreateAnimation("Alpha")
		fadeOut:SetFromAlpha(1)
		fadeOut:SetToAlpha(0)
		fadeOut:SetDuration(Fx.SWEEP.seconds)
		fadeOut:SetSmoothing("IN")
		ag:SetScript("OnPlay", function() t:Show() end)
		ag:SetScript("OnFinished", function() t:Hide() end)
		ag:SetScript("OnStop", function() t:Hide() end)
		s = { tex = t, group = ag, move = move }
		frame.psSweep = s
	end
	if s.group:IsPlaying() then s.group:Stop() end
	fade(s.tex, r, g, b, 0, 0.45)
	s.move:SetOffset(width + Fx.SWEEP.width, 0)
	s.group:Play()
end
Fx.Sweep = sweep

function Fx.Fill(here, play)
	local show = on()
	dress(here, show)
	local seen, now, heldKey = here.psFxSeen or {}, {}, nil
	local fresh = {}
	for _, r in ipairs(here.Rows) do
		local v = r:IsShown() and r.psView or nil
		if v then
			local key = tostring(v.step) .. ":" .. tostring(v.index)
			now[key] = true
			if not seen[key] then fresh[#fresh + 1] = r end
			if v.wayHeld then heldKey = key end
			r.psFxKey = key
		else
			r.psFxKey = nil
		end
	end
	local held = here.psFxHeld
	here.psFxSeen, here.psFxHeld = now, heldKey
	if not (show and play) or quiet() then return end
	local took
	for _, r in ipairs(here.Rows) do
		if heldKey ~= nil and heldKey ~= held and r.psFxKey == heldKey then took = r end
	end
	-- A row that comes new in the accent; the row the arrow takes, in pink, which wins when it is also new.
	for _, r in ipairs(fresh) do
		if r ~= took then sweep(r, accent()) end
	end
	if took then sweep(took, pink()) end
end
