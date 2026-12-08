-- The loud look of the quest icon on nameplates (fork switch fork.plateLoud, the "My features" page). The icon
-- itself, where it sits and which mobs get one are Quests/Tooltips.lua's, its shape and colour Quests/QuestMark.lua's;
-- this file only restyles it, so a mob a quest still needs reads from across the pull without a target or the mouse:
--
--   * the icon grows to 26-34 px (about 1.7 times the health bar) and keeps its place beside the bar;
--   * in the mark colour: a glow behind it (qol.markGlow), a frame round the health bar (qol.markFrame), and a pulse
--     (qol.markPulse), each its own switch;
--   * it ignores its plate's fade, so a plate dimmed as not the target, or far away, still shows it.
--
-- Everything drawn is a region of the icon frame (HopHopQuest's own, never protected): nothing is written into another
-- addon's bar, colour or name, so no plate addon fights it and a protected plate cannot be tainted. Tooltips.lua calls
-- Q.PlateStyle.Place(f, bar) after it places an icon; with the switch off the icon is as it was. Every call is guarded.
--   Q.PlateLoudState(f) -> { size, edges, glow, pulse, pulsing, strata }   (tests)

local ADDON, ns = ...
local Q = ns.QuestDB

local GROW = 1.7 -- icon size per health bar height
local SIZE_MIN, SIZE_MAX, SIZE_NO_BAR = 26, 34, 30
local GROW_QUIET, SIZE_QUIET_MIN, SIZE_QUIET_MAX = 1.15, 18, 24 -- the immersive look: a smaller icon, no extras
local EDGE, EDGE_GAP = 2, 1 -- px: thickness of the frame round the bar, and its gap to the bar
local GLOW_TEXTURE = "Interface\\Buttons\\UI-ActionButton-Border" -- the action button glow, in every client
local GLOW_SCALE = 1.9 -- the glow's size per icon size
local PULSE_FROM, PULSE_TO, PULSE_TIME = 1, 1.22, 0.45

local Style = {}
Q.PlateStyle = Style

function Style.On()
	return ns.Fork and ns.Fork.On("plateLoud") and true or false
end

local function clamp(v, lo, hi)
	if v < lo then return lo elseif v > hi then return hi end
	return v
end

-- A repeating animation on `region`: its scale (PULSE_FROM to PULSE_TO) or its alpha, there and back.
local function pulse(region, kind)
	if not region.CreateAnimationGroup then return nil end
	local g = region:CreateAnimationGroup()
	g:SetLooping("BOUNCE")
	local a = g:CreateAnimation(kind)
	a:SetDuration(PULSE_TIME)
	a:SetSmoothing("IN_OUT")
	if kind == "Scale" then
		if a.SetScaleFrom then
			a:SetScaleFrom(PULSE_FROM, PULSE_FROM)
			a:SetScaleTo(PULSE_TO, PULSE_TO)
		elseif a.SetScale then
			a:SetScale(PULSE_TO, PULSE_TO)
		end
	else
		a:SetFromAlpha(1)
		a:SetToAlpha(0.45)
	end
	return g
end

local ALPHA = 0.9

-- What the loud look adds to an icon frame, made once for each pooled frame. A client missing one of the calls
-- leaves that part out, never half a build: the frame's `loud` is set first, and each part is guarded alone.
local function build(f)
	local extra = { edges = {} }
	f.loud = extra
	pcall(function()
		local glow = f:CreateTexture(nil, "BACKGROUND")
		glow:SetTexture(GLOW_TEXTURE)
		glow:SetBlendMode("ADD")
		glow:SetPoint("CENTER", f, "CENTER", 0, 0)
		extra.glow = glow
		extra.pulseGlow = pulse(glow, "Alpha")
	end)
	pcall(function()
		for i = 1, 4 do
			extra.edges[i] = f:CreateTexture(nil, "BACKGROUND")
		end
	end)
	pcall(function() extra.pulseSkull = pulse(f.tex, "Scale") end)
	if f.HookScript then
		f:HookScript("OnShow", function(self)
			local x = self.loud
			if x and x.on and x.pulsing then
				if x.pulseSkull then x.pulseSkull:Play() end
				if x.pulseGlow then x.pulseGlow:Play() end
			end
		end)
	end
	return extra
end

-- The frame round the bar: four lines, each hugging one side at EDGE_GAP.
local function frameRound(extra, bar)
	local e = extra.edges
	local g, t = EDGE_GAP, EDGE
	e[1]:ClearAllPoints()
	e[1]:SetPoint("BOTTOMLEFT", bar, "TOPLEFT", -g - t, g)
	e[1]:SetPoint("BOTTOMRIGHT", bar, "TOPRIGHT", g + t, g)
	e[1]:SetHeight(t)
	e[2]:ClearAllPoints()
	e[2]:SetPoint("TOPLEFT", bar, "BOTTOMLEFT", -g - t, -g)
	e[2]:SetPoint("TOPRIGHT", bar, "BOTTOMRIGHT", g + t, -g)
	e[2]:SetHeight(t)
	e[3]:ClearAllPoints()
	e[3]:SetPoint("TOPRIGHT", bar, "TOPLEFT", -g, g)
	e[3]:SetPoint("BOTTOMRIGHT", bar, "BOTTOMLEFT", -g, -g)
	e[3]:SetWidth(t)
	e[4]:ClearAllPoints()
	e[4]:SetPoint("TOPLEFT", bar, "TOPRIGHT", g, g)
	e[4]:SetPoint("BOTTOMLEFT", bar, "BOTTOMRIGHT", g, -g)
	e[4]:SetWidth(t)
end

local function setEdges(extra, shown, bar)
	if #extra.edges < 4 then return end
	if shown and bar then frameRound(extra, bar) end
	for i = 1, #extra.edges do extra.edges[i]:SetShown(shown and bar ~= nil) end
end

local function stop(extra)
	if extra.pulseSkull then extra.pulseSkull:Stop() end
	if extra.pulseGlow then extra.pulseGlow:Stop() end
end

local function on(path) return ns.Get(path) ~= false end

-- Called by Tooltips.lua after it sizes and anchors icon `f` (bar: the health bar it sits beside, or nil).
function Style.Place(f, bar)
	local x = f.loud
	if not Style.On() then
		if x and x.on then
			x.on, x.pulsing = false, false
			stop(x)
			if x.glow then x.glow:Hide() end
			setEdges(x, false)
			if f.SetIgnoreParentAlpha then f:SetIgnoreParentAlpha(false) end
		end
		return
	end
	x = x or build(f)
	x.on = true
	local quiet = Q.MarkImmersive and Q.MarkImmersive() -- the immersive look: the icon alone, in the plate's own light
	local size = SIZE_NO_BAR
	local h = bar and bar.GetHeight and bar:GetHeight()
	if quiet then
		size = SIZE_QUIET_MAX
		if type(h) == "number" and h > 0 then size = clamp(math.floor(h * GROW_QUIET + 0.5), SIZE_QUIET_MIN, SIZE_QUIET_MAX) end
	elseif type(h) == "number" and h > 0 then
		size = clamp(math.floor(h * GROW + 0.5), SIZE_MIN, SIZE_MAX)
	end
	f:SetSize(size, size)
	f:SetFrameStrata("HIGH")
	if f.SetIgnoreParentAlpha then f:SetIgnoreParentAlpha(not quiet) end
	local r, g, b = Q.MarkColour()
	if x.glow then
		x.glow:SetVertexColor(r, g, b, ALPHA)
		x.glow:SetSize(size * GLOW_SCALE, size * GLOW_SCALE)
		x.glow:SetShown(not quiet and on("qol.markGlow"))
	end
	for i = 1, #x.edges do x.edges[i]:SetColorTexture(r, g, b, ALPHA) end
	setEdges(x, not quiet and on("qol.markFrame"), bar)
	x.pulsing = not quiet and on("qol.markPulse")
	if x.pulsing and f:IsShown() then
		if x.pulseSkull then x.pulseSkull:Play() end
		if x.pulseGlow then x.pulseGlow:Play() end
	elseif not x.pulsing then
		stop(x)
	end
end

-- (tests, debugging)
function Q.PlateLoudState(f)
	local x = f and f.loud
	if not (x and x.on) then return nil end
	local edges = 0
	for i = 1, #x.edges do if x.edges[i]:IsShown() then edges = edges + 1 end end
	return { size = f:GetWidth(), edges = edges, glow = x.glow ~= nil and x.glow:IsShown(), pulse = x.pulseSkull ~= nil and x.pulseGlow ~= nil, pulsing = x.pulsing == true,
		strata = f:GetFrameStrata() }
end
