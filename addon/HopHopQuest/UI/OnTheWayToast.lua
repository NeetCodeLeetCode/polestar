-- The "On the way" toast (fork, HopHopQuestOnTheWayToast): when the arrow that takes lines (Engine Own.hereAutoAim)
-- leaves the guide's next stop for work on the way, this card says what the work is, why the arrow took it, the
-- XP it adds and the time it adds (extra walking, and the work of a quest the route would not do), with Skip. The
-- arrow has taken the line already: the toast tells, and nothing needs a press. It shows whether or not the guide
-- window is open, for OTW.SECONDS (held while the cursor is on it), and goes as soon as the arrow lets the line go.
-- The decision and its pacing are Core/OnTheWay.lua's (ON_THE_WAY, ON_THE_WAY_DONE): a small line gets no toast.
--
--   Skip  the line goes, muted near here, twice: for the zone (Engine.SkipHeldLine).
--
-- With the advisor's switch on (fork.betterWay, Core/Advice.lua), two lines follow: what the guide says (its own
-- stop the arrow left) and the better way with its next stops: "Better: Kobold Vermin, then Young Wolf". The guide
-- window's strip (UI/RouteStrip.lua) says the same stops, so while the window is open the toast leaves them out. The
-- line that names the work is a click that opens the map at its place (UI/AdviceLink.lua). The gain is in the
-- advisor's colour (UI/AdviceStyle.lua).
--
-- It wears the shared toast look (UI/Toasts.lua, kind "whilehere", `shared`) and lines up with the alerts while
-- they stack; else it sits under the While you're here toast's place.
--
--   UI.OnTheWayToast.Show(d), .Hide(), .Text(d) -> head, body, .Advice(d) -> change, .frame (once built)

local ADDON, ns = ...
local UI, Theme, W, Anim = ns.UI, ns.Theme, ns.Widgets, ns.Anim
local L = ns.L
local AS = UI.AdviceStyle
local max, ceil = math.max, math.ceil

local T = {}
UI.OnTheWayToast = T

local WIDTH, PAD, ICON, BUTTON_H, BUTTON_W = 340, 12, 16, 22, 72
local TEXT_X = PAD + 2 + ICON + 10
local TOP_Y = -214 -- under the While you're here toast (its TOP_Y -150, 56 tall at most in its card look)
local ON_WAY = ns.Bar.FREE_SECS -- seconds of extra walking at most for a line that is right on the way (the arrow reads it too)

local HEADS = {
	later = L["Later in the guide, on your way"],
	passed = L["Passed earlier, on your way"],
	log = L["Not in the guide, on your way"],
	next = L["From the next guide, on your way"],
}

local f
local token = 0 -- the current show; a timer or fade of an older one does nothing

-- The toast's two lines for decision d: its header (why), and what to do with what it pays and costs.
function T.Text(d)
	local head = HEADS[d.source] or HEADS.later
	local what = d.view and UI.HereText and UI.HereText(d.view) or ""
	local onWay, xp = (d.secs or 0) <= ON_WAY, d.xp and d.xp > 0 and d.xp
	local cost
	if onWay then
		cost = xp and AS.Mark(L["about %d XP, right on your way"]:format(xp), xp) or L["right on your way"]
	else
		local time = ns.Advice.Span(d.secs)
		cost = xp and AS.Mark(L["about %d XP for %s more"]:format(xp, time), xp) or L["%s more"]:format(time)
	end
	return head, what ~= "" and (what .. "  \194\183  " .. cost) or cost
end

-- Decision d as the advisor's change (Core/Advice.lua): a Choice, its reason the line's source.
function T.Advice(d)
	return { size = "choice", source = d.source, guide = d.guide, stops = d.stops, reason = { code = d.source },
		xp = d.xp, secs = d.secs, quest = d.quest, step = d.step, guideStep = d.guideStep, guideGoal = d.guideGoal,
		where = d.where }
end

-- The advisor's two lines, or nil for each one it has no words for (or with its switch off).
local function adviceLines(d)
	local A = ns.Advice
	if not (A and A.On()) then return nil, nil end
	local c = T.Advice(d)
	-- The strip in the open window says the same stops.
	local RS = UI.RouteStrip
	if RS and RS.Wants() then return nil, nil end
	return A.Says(c), AS.Gain(A.Better(c))
end

local function setLine(fs, text)
	fs:SetText(text or "")
	fs:SetShown(text ~= nil)
	return text and (4 + fs:GetStringHeight()) or 0
end

local function layout(c)
	local d = c.psDecision
	if not d then return end
	local head, body = T.Text(d)
	c.Head:SetText(head)
	c.Text:SetText(body)
	local A, AL = ns.Advice, UI.AdviceLink
	if A and AL then AL.Bind(c, c.Text, A.Where(T.Advice(d))) end
	c.Icon:SetTexture(Theme.VerbIcon(d.kind == "turnin" and "turnin" or (d.view and d.view.t) or "goto"))
	local says, better = adviceLines(d)
	local extra = setLine(c.Says, says) + setLine(c.Better, better)
	local h = 8 + c.Head:GetStringHeight() + 4 + c.Text:GetStringHeight() + extra + 8 + BUTTON_H + 8
	c:SetSize(WIDTH, max(72, ceil(h)))
end

local function looks() return UI.Toasts end

local function ownPlace()
	Anim.Anchor(f, "TOP", UIParent, "TOP", 0, TOP_Y)
end

local function place()
	local TS = looks()
	if TS and TS.Place("whilehere", f, ownPlace) then return end
	ownPlace()
end

local function answered(how, why)
	local A = ns.Advice
	if A and f then A.Answer(how, why, f.psLogged) end
end

local function skip()
	answered("skip")
	local E = ns.Engine
	if E and E.SkipHeldLine then E.SkipHeldLine() end
	if ns.Detour then ns.Detour.Clear() end
	T.Hide()
end

local function build()
	local c = CreateFrame("Frame", "HopHopQuestOnTheWayToast", ns.UIParent)
	c:SetSize(WIDTH, 72)
	c.psLight = true
	Theme.Skin(c, "window")
	c:SetFrameStrata("HIGH")
	c:SetClampedToScreen(true)
	c:EnableMouse(true)
	c.Edge = W.Tex(c, "ARTWORK", nil, "detour") -- the modified route's colour (Core/Detour.lua)
	c.Edge:SetPoint("TOPLEFT", c, "TOPLEFT", 1, -1)
	c.Edge:SetPoint("BOTTOMLEFT", c, "BOTTOMLEFT", 1, 1)
	c.Edge:SetWidth(2)
	c.Icon = c:CreateTexture(nil, "ARTWORK")
	c.Icon:SetSize(ICON, ICON)
	W.Color(c.Icon, "accent")
	c.Icon:SetPoint("TOPLEFT", c, "TOPLEFT", PAD + 2, -10)
	c.Head = W.Text(c, "small", "accent")
	c.Head:SetPoint("TOPLEFT", c, "TOPLEFT", TEXT_X, -8)
	c.Head:SetWidth(WIDTH - TEXT_X - PAD)
	c.Text = W.Text(c, "label", "text")
	c.Text:SetPoint("TOPLEFT", c.Head, "BOTTOMLEFT", 0, -4)
	c.Text:SetWidth(WIDTH - TEXT_X - PAD)
	c.Text:SetWordWrap(true)
	c.Text:SetMaxLines(3)
	c.Says = W.Text(c, "small", "textDim")
	c.Says:SetPoint("TOPLEFT", c.Text, "BOTTOMLEFT", 0, -4)
	c.Says:SetWidth(WIDTH - TEXT_X - PAD)
	c.Says:SetWordWrap(true)
	c.Says:SetMaxLines(2)
	c.Better = W.Text(c, "small", "text")
	c.Better:SetPoint("TOPLEFT", c.Says, "BOTTOMLEFT", 0, -4)
	c.Better:SetWidth(WIDTH - TEXT_X - PAD)
	c.Better:SetWordWrap(true)
	c.Better:SetMaxLines(2)
	c.Skip = W.Button(c, L["Skip"], skip, { ghost = true, width = BUTTON_W, height = BUTTON_H })
	c.Skip:SetPoint("BOTTOMRIGHT", c, "BOTTOMRIGHT", -PAD, 8)
	c.Skip.psTip = L["Skip"]
	c.Skip.psTipLines = { L["The arrow goes back to the guide and leaves this objective alone around here. Skip it again and it stays away for the whole zone. The guide's own step for it stays."] }
	local TS = looks()
	if TS then TS.Attach("whilehere", c, { shared = true, hide = function() T.Hide() end, relayout = layout }) end
	c:Hide()
	f = c
	T.frame = c
	place()
end

local function expire(mine)
	if mine ~= token or not (f and f:IsShown()) then return end
	if f:IsMouseOver() then
		ns.After(2, function() expire(mine) end)
		return
	end
	answered("timeout")
	T.Hide()
end

function T.Show(d)
	-- The open window's On the way list names the line in its first row (UI/OnTheWayList.lua): no second place says it.
	if UI.WayNames and UI.WayNames() then return end
	if not f then build() end
	token = token + 1
	local mine = token
	f.psDecision = d
	layout(f)
	-- Every toast goes in the advisor's log (the routing report), with whether its words were on it.
	local A = ns.Advice
	if A then f.psLogged = A.Told(T.Advice(d), A.On() and (f.Says:IsShown() or f.Better:IsShown())) end
	local was = f:IsShown()
	place()
	f:Show()
	-- The While you're here toast would say the same line with less: this one stands for it.
	if UI.WhileHereToast and UI.WhileHereToast.Hide then UI.WhileHereToast.Hide() end
	local TS = looks()
	if TS then
		TS.Enter("whilehere", f, 8, Anim.BASE, was and f:GetAlpha() or 0)
	else
		Anim.To(f, "alpha", was and f:GetAlpha() or 0, 1, Anim.BASE, "out")
	end
	local OTW = ns.OnTheWay
	ns.After(OTW and OTW.SECONDS or 10, function() expire(mine) end)
end

function T.Hide()
	if not (f and f:IsShown()) then return end
	token = token + 1
	local mine = token
	local function gone()
		if mine == token then f:Hide() end
	end
	local TS = looks()
	if TS then
		TS.Leave("whilehere", f, 6, Anim.FAST, gone)
		return
	end
	Anim.To(f, "alpha", f:GetAlpha(), 0, Anim.FAST, "out", gone)
end

ns.On("ON_THE_WAY", function(d) T.Show(d) end)
ns.On("ON_THE_WAY_DONE", function(why)
	if f and f:IsShown() then answered("let go", why) end
	T.Hide()
end)

-- The open window's On the way list took the line in its first row (fork): the row says it, so the toast goes.
ns.On("WHILE_HERE_CHANGED", function()
	if not (f and f:IsShown() and UI.WayNames and UI.WayNames()) then return end
	answered("let go", "the On the way list names it")
	T.Hide()
end)

-- Autopilot's hands off turned on with the toast up: the arrow and the strip decide, nothing is left to skip.
ns.On("SETTING_CHANGED", function(path)
	if (path == "" or path == "behavior.fastestXp") and ns.Hands and ns.Hands.On() then T.Hide() end
end)

-- Hiding or pausing HopHopQuest takes the toast down at once.
local function drop()
	if not (f and f:IsShown()) then return end
	token = token + 1
	f:Hide()
end
ns.On("HOPHOPQUEST_HIDDEN", function(hidden) if hidden then drop() end end)
ns.On("HOPHOPQUEST_PAUSED", function() if ns.PauseHides("nagging") then drop() end end)
