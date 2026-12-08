-- The new-spells card's verdict (fork feature "spellVerdict", Core/ForkFlags.lua): one line that says "Train now"
-- or "Wait", and an OK button in place of Later (Later only closed the card: it never came back).
-- UI/SpellCards.lua calls SV.Apply(model, notice, canPay) once the card's own lines are built; the card keeps its
-- upstream shape and this file owns the rest.
--
-- The verdict reads what the card already reads: the money against the cost, the guide's next training stop and
-- the class trainer the planner ranks best on the guide's way (Engine.TrainingAdvice). In order:
--   1. you cannot pay all of them:  "Wait: you are short <coins>."  (the where-to-train line stays under it)
--   2. the guide's current step trains you:  "Train now: your guide's current step trains you."
--   3. the guide trains you within LOOKAHEAD steps:  "Wait: your guide trains you in N steps (Title)."
--   4. a trainer within NEAR_SECS of walking, the guide's stop further off or none:
--      "Train now: <name> in <zone> is about N min away."
--   5. a trainer further off:  "Train when you pass <name> in <zone>."
--   6. the guide's far stop with no near trainer:  "Wait: your guide trains you in N steps (Title)."
--   7. nothing known: no verdict, the card as upstream draws it.
-- It reads no spell power: the data has none, so "worth it" is cost and distance only.
--
-- Autopilot on (Core/Hands.lua): the same line, and no Show me: the route decides and the arrow follows it.

local ADDON, ns = ...
local L = ns.L
local format, floor, max = string.format, math.floor, math.max

local SV = {}
ns.UI.SpellVerdict = SV

-- Engine's Own.TRAIN_LOOKAHEAD: a guide stop this many steps ahead or fewer is worth waiting for.
SV.LOOKAHEAD = 4
-- A trainer this many seconds of travel away is worth the walk now.
SV.NEAR_SECS = 180

local function on() return not ns.Fork or ns.Fork.On("spellVerdict") end

-- Seconds of travel to trainer t from where the player stands, or nil when it cannot be told.
function SV.Seconds(t)
	if not (t and t.map and t.x) then return nil end
	local ok, s = pcall(function()
		if ns.TravelCost then return ns.TravelCost(nil, t, true) end
		local here = ns.PlayerPoint and ns.PlayerPoint()
		return here and ns.DirectTravelCost and ns.DirectTravelCost(here, t)
	end)
	return ok and type(s) == "number" and s or nil
end

local function zoneOf(t)
	return t.map and ns.Compat and ns.Compat.GetMapName and ns.Compat.GetMapName(t.map) or nil
end

local function place(t)
	local zone = zoneOf(t)
	return zone and format(L["%s in %s"], t.npcName or L["Class trainer"], zone) or (t.npcName or L["Class trainer"])
end

local function waitForGuide(advice)
	return format(L["Wait: your guide trains you in %d steps"], advice.steps)
		.. (advice.title and advice.title ~= "" and (" (" .. advice.title .. ")") or "") .. "."
end

-- The verdict for a notice. -> text | nil, trainer to aim at | nil, whether the text replaces the card's own
-- where-to-train line
function SV.Verdict(n, advice, can, money)
	if not can then
		return format(L["Wait: you are short %s."], ns.UI.SpellCards.Money((n.cost or 0) - (money or 0))), nil, false
	end
	local steps = advice.guide and advice.steps
	if steps and steps <= 1 then
		return L["Train now: your guide's current step trains you."], nil, true
	end
	if steps and steps <= SV.LOOKAHEAD then
		return waitForGuide(advice), nil, true
	end
	local t = advice.trainer
	if steps and not t and ns.Engine and ns.Engine.NearestClassTrainer then t = ns.Engine.NearestClassTrainer(true) end
	if t and t.npcName then
		local secs = SV.Seconds(t)
		if secs and secs <= SV.NEAR_SECS then
			return format(L["Train now: %s is about %d min away."], place(t), max(1, floor(secs / 60 + 0.5))), t, true
		end
		if not steps then return format(L["Train when you pass %s."], place(t)), t, true end
	end
	if steps then return waitForGuide(advice), nil, true end
	return nil
end

-- The guide window's own training reminder is up: it has a Show of its own.
function SV.BannerUp()
	local GF = ns.UI.GuideFrame
	return GF and GF.BannerNotice and GF.BannerNotice() == "train" or false
end

-- Fit model m (UI/SpellCards.lua's LevelModel) with the verdict and the OK button.
function SV.Apply(m, n, can)
	if not on() then return m end
	local E = ns.Engine
	local advice = E and E.TrainingAdvice and E.TrainingAdvice() or {}
	local text, trainer, replaces = SV.Verdict(n, advice, can, n.money)
	m.later = { label = L["OK"] }
	if not text then return m end
	local SC = ns.UI.SpellCards
	local line = "|c" .. ns.Theme.Hex("text") .. text .. "|r"
	m.route = (replaces or not m.route) and line or (line .. "\n" .. m.route)
	if ns.Hands and ns.Hands.On() then
		m.act, m.noAct = nil, true
	elseif trainer and not m.act and SC.ShowTrainer and not SV.BannerUp() then
		m.act, m.noAct = { label = L["Show me"], run = function() return SC.ShowTrainer(trainer) end }, nil
	end
	return m
end
