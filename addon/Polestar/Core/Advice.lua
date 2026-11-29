-- The advisor (fork, switch fork.betterWay): one voice for every notice that leaves the guide's way. It says what
-- the guide says, the better way with its next stops, and why, in plain words. Plain tables and strings: no frames,
-- no game calls, no writes. The caller decides the size of a change and its reason code: today the arrow that takes
-- lines (Engine Own.onTheWayTook, the toast UI/OnTheWayToast.lua) and the Next stop card (UI/NextStopCard.lua);
-- with the Course, its Render. Advice only words them.
--
--   change = { size, source, guide, stops, reason, xp, secs, quest?, step?, guideStep?, guideGoal?, place? }
--     size    "free" (a reason line), "choice" (the toast, with Take and Skip), "course" (a card, with Go and Stay)
--     guide   what the guide says now: its next stop, a short text; nil when it says nothing here
--     stops   the better way, in order, short texts (its first is what to do now); at most Advice.STOPS are said
--     reason  { code = <one of Advice.CODES>, ... }: the code's numbers, as Advice.WHY says (an unknown code: no words)
--     xp      the XP the change adds; secs: the seconds it costs (extra walking and work)
--     quest, step              the quest and the step of what it suggests (the log's ids, for the routing report)
--     guideStep, guideGoal     the step and goal index of the guide's own stop; place: a Next stop place's id
--     where   the place its name stands for, { map, x, y, f, quest?, label? }, or nil: its quest's place
--             (UI/AdviceLink.lua makes the name a click that opens the map there); label: the name, for the marker
--   Advice.Says(change) -> "The guide says: Kill Young Wolf" | nil
--   Advice.Path(change) -> "Kobold Vermin, then Young Wolf, then Goldshire" | nil (no stop)
--   Advice.Better(change) -> "Better: Kobold Vermin, then Young Wolf, then Goldshire" | nil (fewer than 2 stops)
--   Advice.Why(change) -> a sentence | nil
--   Advice.Lines(change) -> { says, better, why }
--   Advice.Where(change) -> where | nil   change.where, else { quest, label } for its quest, else nil
--   Advice.On() -> bool                the switch
--
-- The log, for the routing report (UI/RoutingReportAdvice.lua): every advice said, newest last, at most Advice.LOG.
-- Ids, codes and numbers only, never titles (the report's rule).
--   Advice.Told(change, said) -> entry log a notice shown (said: the advisor's words were on it; false with the
--                                      switch off). A newer one of the same size while one is open ends it "replaced".
--   Advice.Answer(how, why?, entry?)   how entry (default: the newest) ended, once: "take", "skip", "timeout" (nobody
--                                      pressed) or "let go" (the arrow went back to the guide by itself; why: the
--                                      Engine's words)
--   Advice.Log() -> { entry, ... }     entry = { at, size, source, code, args, xp, secs, stops, guide, said, quest,
--                                      step, guideStep, guideGoal, place, answer, why, answeredAt }
--   Advice.Last() -> entry | nil       the newest
--   Advice.ClearLast()                 Clear routing report: the log goes

local ADDON, ns = ...
local L = ns.L
local floor, min, type, pairs, ipairs = math.floor, math.min, type, pairs, ipairs

local Advice = {}
ns.Advice = Advice

Advice.STOPS = 3

-- Seconds as the player reads them: "40 s" under 90 s, else whole minutes.
local function span(secs)
	secs = floor((secs or 0) + 0.5)
	if secs < 90 then return L["%d s"]:format(secs) end
	return L["%d min"]:format(floor(secs / 60 + 0.5))
end
Advice.Span = span

-- The reason codes and their words. The list is the Course's (Core/Course/Course.lua once it lands); the words are
-- the advisor's. Each takes the reason and the change and returns a sentence, or nil when a number it needs is missing.
Advice.WHY = {
	onway = function() return L["It is right on your way."] end,
	detour = function(_, c)
		if not c.secs then return nil end
		if c.xp and c.xp > 0 then return L["It costs about %s more, for about %d XP."]:format(span(c.secs), c.xp) end
		return L["It costs about %s more."]:format(span(c.secs))
	end,
	passed = function() return L["You passed its step earlier, and it is on your way now."] end,
	later = function() return L["A later step does it, and it is on your way now."] end,
	log = function() return L["It is in your quest log, and no step of the guide does it."] end,
	next = function() return L["The next guide takes it, and it is here now."] end,
	pays = function(r)
		if not (r.ratio and r.ratio > 0) then return nil end
		return L["It pays %.1f times the XP a minute of staying here."]:format(r.ratio)
	end,
	nothing = function() return L["Nothing near you pays more for the time."] end,
	outleveled = function(r)
		if not r.guide then return nil end
		return L["You have outleveled %s."]:format(r.guide)
	end,
	chain = function(r)
		if not (r.xp and r.quests) then return nil end
		return L["It opens about %d XP over %d more quests."]:format(r.xp, r.quests)
	end,
	order = function(r)
		if not r.saves then return nil end
		return L["This order saves about %s of walking."]:format(span(r.saves))
	end,
}
Advice.CODES = { "onway", "detour", "passed", "later", "log", "next", "pays", "nothing", "outleveled", "chain", "order" }

function Advice.On() return ns.Fork ~= nil and ns.Fork.On("betterWay") end

function Advice.Says(c)
	if type(c) ~= "table" or type(c.guide) ~= "string" or c.guide == "" then return nil end
	return L["The guide says: %s"]:format(c.guide)
end

-- The stops in order, at most Advice.STOPS: "Kobold Vermin, then Young Wolf"; nil with no stop.
function Advice.Path(c)
	local stops = type(c) == "table" and c.stops
	if type(stops) ~= "table" or #stops < 1 then return nil end
	local n = stops[1]
	for i = 2, min(#stops, Advice.STOPS) do n = L["%s, then %s"]:format(n, stops[i]) end
	return n
end

function Advice.Better(c)
	local stops = type(c) == "table" and c.stops
	if type(stops) ~= "table" or #stops < 2 then return nil end
	return L["Better: %s"]:format(Advice.Path(c))
end

function Advice.Why(c)
	local r = type(c) == "table" and c.reason
	local say = type(r) == "table" and Advice.WHY[r.code]
	return say and say(r, c) or nil
end

function Advice.Where(c)
	if type(c) ~= "table" then return nil end
	if type(c.where) == "table" then return c.where end
	return type(c.quest) == "number" and { quest = c.quest, label = c.label } or nil
end

function Advice.Lines(c)
	return { says = Advice.Says(c), better = Advice.Better(c), why = Advice.Why(c) }
end

---------------------------------------------------------------------------
-- The log of the advice said: ids, codes and numbers only (the routing report's rule).
---------------------------------------------------------------------------
Advice.LOG = 30
local log = {}

-- The reason's numbers (ratio, saves, xp, quests, guide), without its code.
local function argsOf(r)
	if type(r) ~= "table" then return nil end
	local out, any = {}, false
	for k, v in pairs(r) do
		if k ~= "code" and (type(v) == "number" or type(v) == "boolean") then out[k], any = v, true end
	end
	return any and out or nil
end

function Advice.Told(c, said)
	if type(c) ~= "table" then return end
	local r = type(c.reason) == "table" and c.reason or nil
	for _, open in ipairs(log) do
		if not open.answer and open.size == c.size then open.answer, open.answeredAt = "replaced", GetTime() end
	end
	local e = {
		said = said == true,
		at = GetTime(), size = c.size, source = c.source, code = r and r.code, args = argsOf(r), xp = c.xp, secs = c.secs,
		stops = type(c.stops) == "table" and #c.stops or 0, guide = c.guide ~= nil and c.guide ~= "",
		quest = c.quest, step = c.step, guideStep = c.guideStep, guideGoal = c.guideGoal, place = c.place,
	}
	log[#log + 1] = e
	if #log > Advice.LOG then table.remove(log, 1) end
	return e
end

function Advice.Answer(how, why, e)
	e = e or log[#log]
	if not e or e.answer then return end
	e.answer, e.why, e.answeredAt = how, why, GetTime()
end

function Advice.Log() return log end
function Advice.Last() return log[#log] end
function Advice.ClearLast()
	for i = #log, 1, -1 do log[i] = nil end
end
