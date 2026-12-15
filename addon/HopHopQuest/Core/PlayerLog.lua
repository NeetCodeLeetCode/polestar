-- The player log (fork; follows the switch fork.routingReport): what the PLAYER did by hand, set against what the guide
-- planned, so a reader can tell a player's own choice from an addon fault without trusting anyone's account.
--
-- Each action is one entry with a plain verdict. The verdict is a pure function of facts (PlayerLog.Verdict), so the
-- wording is one rule for every kind of action and a test can feed it facts directly.
--
--   kind      what the player did                          facts the verdict reads
--   step      Back, Next or a step pick                    from, to, live (guide step indexes), how
--   skip      skipped the step on screen                   step
--   tick      ticked or cleared a goal                     step, goal
--   act       any other hand change of the plan            verb (GuideLog.MOVERS lists them)
--   accept    took a quest by hand                         quest, wanted, listed { guide, step }, why
--   abandon   a quest left the log with no hand-in         quest, listed
--   guide     opened a guide, or switched to one           from, to, expected (the guide the route goes on with)
--   close     closed a guide's tab                         guide (the one closed), now (the guide on screen after it)
--
--   class     what the verdict says about the guide's plan
--   plan      the action matches the plan
--   view      a look only: nothing the guide plans changed
--   choice    the player changed the plan on purpose; the plan takes it as the player's word
--   off       the action is off the guide: no open guide takes it
--
-- A move by the addon on its own is never an entry: a step or guide change is the player's only when GuideLog.Who says a
-- click, a command or a key made it. A quest taken by HopHopQuest's own auto-accept is told apart by PlayerLog.Auto(q),
-- called just before HopHopQuest accepts or hands in quest q.
--
--   PlayerLog.Verdict(kind, facts) -> class, text
--   PlayerLog.Note(kind, facts)         records one action (who must be click or command), fires ROUTING_LOGGED("player", entry)
--   PlayerLog.Entries() -> { entry, ... }   oldest first, the last MAX
--       entry = { at (GetTime), wall (time()), kind, class, text, who, via, guide, step (the step on screen), live }
--   PlayerLog.Summary() -> { n, byClass = { plan, view, choice, off }, moves, netSteps, ... }
--   PlayerLog.Auto(q)                   HopHopQuest is about to accept or hand in quest q itself
--   PlayerLog.Clear()                   forget the log (Clear routing report; the tests)
--
-- Ids and file names only, never a name.

local ADDON, ns = ...
local type, tostring = type, tostring
local remove = table.remove

local PL = {}
ns.PlayerLog = PL

PL.MAX = 24 -- actions kept
PL.AUTO_SECS = 3 -- an accept this soon after HopHopQuest's own for the same quest is HopHopQuest's
PL.CHURN_SECS = 60 -- Back or Next pressed within this long of each other count as one run of moves
PL.CHURN_MIN = 3 -- moves in one run that the summary calls out

function PL.On() return ns.Fork == nil or ns.Fork.On("routingReport") end

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or nil end

local function plural(n, one, many) return n == 1 and one or many end

---------------------------------------------------------------------------
-- The verdict: one rule for every kind
---------------------------------------------------------------------------

local VERBS = { back = "pressed Back", next = "pressed Next", goto = "picked a step" }

-- Every name of a guide or a step reads the change log's one rule (GuideLog.GuideName, GuideLog.StepName): never "nil".
local function guideName(id) return ns.GuideLog.GuideName(id) end
local function stepName(step) return ns.GuideLog.StepName(step) end

local function stepVerdict(f)
	local to, live = f.to, f.live
	local verb = VERBS[f.how] or "moved the view"
	local head = ("you %s: %s to %s"):format(verb, stepName(f.from), stepName(to))
	if not (to and live) then return "view", head .. ". Looking changes nothing the guide plans." end
	if to == live then return "plan", head .. ", the live step. The guide's plan is unchanged." end
	local gap = to < live and live - to or to - live
	return "view", ("%s, %d step%s %s the live step %d. Looking changes nothing: the guide's plan stays at step %d%s."):format(
		head, gap, plural(gap, "", "s"), to < live and "behind" or "ahead of", live, live,
		to < live and ", and Next walks forward again" or ", and nothing between is skipped")
end

local function listedText(l) return l and ("%s lists it at guide step %s"):format(tostring(l.guide), tostring(l.step)) or nil end

-- The route's answer to "does it plan quest q" (RoutePlan.Planned: the one reader), as the verdicts read it: true, "unknown" when
-- the route cannot say (no guide, a choice to make, a guide not loaded) or false. "Off the guide" is claimed only for false.
local function plannedWord(f)
	if f.planned == true then return "planned" end
	if f.planned == "unknown" then return "unknown" end
	return "off"
end

local PLANNED_TEXT = "the route plans it (a guide of the route takes it, works it or hands it in), so taking it now is your choice and the route keeps it"
local UNKNOWN_TEXT = "the route cannot say whether it plans it (no guide is open, a choice is still to make or a guide is not loaded), so it is no fault of the addon"

local function acceptVerdict(f)
	local head = ("quest %s entered the log and HopHopQuest's auto-accept did not take it (you took it by hand, or an item or the game started it)"):format(tostring(f.quest))
	if f.wanted then return "plan", head .. ". The guide takes this quest now." end
	-- The live step lists the accept and waits for the player's answer (a group or dungeon question): the quest is due, and held.
	if f.held then
		return "choice", ("%s. The guide's live step %s lists it, and waits for your answer to its %s question: auto-accept holds the quest until you answer. Taking it first is your choice, and the route keeps it."):format(
			head, tostring(f.heldStep), f.held)
	end
	if f.listed then return "choice", ("%s. It is not due yet: %s. Taking it early is your choice, and the route keeps it."):format(head, listedText(f.listed)) end
	local word = plannedWord(f)
	if word == "planned" then return "choice", ("%s. Not due yet: %s."):format(head, PLANNED_TEXT) end
	if word == "unknown" then return "view", ("%s. %s."):format(head, UNKNOWN_TEXT) end
	return "off", ("%s. Off the guide: no open guide takes this quest, so this is not an addon fault%s."):format(
		head, f.why and (". Auto-accept would have said: " .. f.why) or "")
end

local function abandonVerdict(f)
	local head = ("quest %s left the log with no hand-in (you abandoned it, or a timed quest failed)"):format(tostring(f.quest))
	if f.listed then return "choice", ("%s. %s, so the guide may offer it again."):format(head, listedText(f.listed)) end
	local word = plannedWord(f)
	if word == "planned" then return "choice", ("%s. %s."):format(head, (PLANNED_TEXT:gsub("^the route plans it", "The route still plans it"))) end
	if word == "unknown" then return "view", ("%s. %s."):format(head, UNKNOWN_TEXT) end
	return "off", head .. ". No open guide lists it."
end

-- A guide put on screen by hand: opened with none open, or switched to from another. The route's own next guide is the one the
-- guide before it hands off to, so with none open before there is nothing to set it against.
local function guideVerdict(f)
	if f.from == nil then
		return "choice", ("you opened guide %s by hand, with no guide open before. The route keeps the guide you opened."):format(guideName(f.to))
	end
	local head = ("you switched from guide %s to guide %s by hand"):format(guideName(f.from), guideName(f.to))
	if f.expected and f.expected == f.to then return "plan", head .. ". It is the guide the route goes on with." end
	return "choice", ("%s. The route's own next guide is %s. The route keeps the guide you opened."):format(head, f.expected and guideName(f.expected) or "none")
end

-- A guide's tab closed by hand. With no guide left on screen the arrow has no guide goal until one is opened.
local function closeVerdict(f)
	local head = ("you closed guide %s by hand"):format(guideName(f.guide))
	if f.now == nil then return "choice", head .. ". No guide is open now, so the arrow has no guide goal until you open one." end
	return "choice", ("%s. The guide on screen is now %s."):format(head, guideName(f.now))
end

local VERDICTS = {
	step = stepVerdict,
	skip = function(f) return "choice", ("you skipped %s by hand. The route leaves it out until you unskip it."):format(stepName(f.step)) end,
	tick = function(f) return "choice", ("you ticked or cleared goal %s of %s by hand. The route takes your word over the quest log."):format(tostring(f.goal), stepName(f.step)) end,
	act = function(f) return "choice", ("you %s by hand. The route takes it as your word."):format(f.verb or "changed the plan") end,
	accept = acceptVerdict,
	abandon = abandonVerdict,
	guide = guideVerdict,
	close = closeVerdict,
}

-- -> class, text. A kind it does not know is a look with no claim about the plan.
function PL.Verdict(kind, facts)
	local fn = VERDICTS[kind]
	if not fn then return "view", "an action the log has no rule for" end
	return fn(facts or {})
end

---------------------------------------------------------------------------
-- The log
---------------------------------------------------------------------------

local log, count = {}, 0

function PL.Entries()
	local out = {}
	for i = 1, count do out[i] = log[i] end
	return out
end

function PL.Clear()
	for i = 1, count do log[i] = nil end
	count = 0
end

local function shown()
	local E = ns.Engine
	return E and E.GetStepIndex and E.GetStepIndex() or nil, E and E.GetLiveStep and E.GetLiveStep() or nil
end

-- The step the guide's plan is on now (the live step), or nil.
function PL.Live() return select(2, shown()) end

-- Records one action. `who` comes from the caller's stack (GuideLog.Who) unless the facts hold it: an event has no stack.
function PL.Note(kind, facts, who)
	if not PL.On() then return nil end
	facts = facts or {}
	local w = who or (ns.GuideLog and ns.GuideLog.Who() or { who = "click" })
	if w.who == "auto" then return nil end
	local class, text = PL.Verdict(kind, facts)
	local step, live = shown()
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	local e = { at = now(), wall = wall(), kind = kind, class = class, text = text, who = w.who, via = w.via, guide = g and g.id, step = step, live = live }
	if count >= PL.MAX then
		remove(log, 1)
		count = count - 1
	end
	count = count + 1
	log[count] = e
	ns.Fire("ROUTING_LOGGED", "player", e)
	return e
end

---------------------------------------------------------------------------
-- The summary: the first thing a reader needs
---------------------------------------------------------------------------

-- Counts by class, the longest run of step moves close together (churn) and where the view stands against the live step.
function PL.Summary()
	local s = { n = count, byClass = { plan = 0, view = 0, choice = 0, off = 0 }, run = 0 }
	local run, lastAt = 0, nil
	for i = 1, count do
		local e = log[i]
		s.byClass[e.class] = (s.byClass[e.class] or 0) + 1
		if e.kind == "step" then
			run = (lastAt and e.at - lastAt <= PL.CHURN_SECS) and run + 1 or 1
			lastAt = e.at
			if run > s.run then s.run = run end
		end
	end
	local step, live = shown()
	if step and live and step ~= live then s.netSteps = step - live end
	return s
end

---------------------------------------------------------------------------
-- What HopHopQuest did itself
---------------------------------------------------------------------------

local auto = {} -- [quest] = GetTime() of HopHopQuest's own accept or hand-in

function PL.Auto(q)
	if q then auto[q] = now() end
end

-- Whether HopHopQuest's own auto-accept or hand-in of quest q happened a moment ago.
function PL.ByHopHopQuest(q)
	local at = auto[q]
	return at ~= nil and now() - at <= PL.AUTO_SECS
end

local turned = {} -- [quest] = GetTime() of its hand-in: its QUEST_REMOVED is no abandon

---------------------------------------------------------------------------
-- The hooks
---------------------------------------------------------------------------

local function listedFor(q)
	local E = ns.Engine
	return E and E.GuidesListing and E.GuidesListing(q) or nil
end

-- RoutePlan.Planned(q) as a fact: true, false, or "unknown" when the route cannot say.
local function plannedFor(q)
	local P = ns.RoutePlan
	local p = P and P.Planned and P.Planned(q)
	if p == nil then return "unknown" end
	return p
end

-- Wraps target[name] so the action is noted after it ran: `facts(E, from, result, ...)` -> facts or nil (nil notes nothing).
-- `from` is the step on screen before. Each call keeps the target's own results. Wrapped where the Engine is loaded.
-- One hand action is one entry: a mover that another mover calls (Recalibrate skipping ahead) notes nothing of its own.
local depth = 0
-- The call has run (ok, results...): close its level, pass an error on, note the action at the outermost level, keep the results.
local function finish(E, from, kind, facts, args, n, ok, a, ...)
	depth = depth - 1
	if not ok then error(a, 0) end
	if depth == 0 and PL.On() then
		local f = facts(E, from, a, unpack(args, 1, n))
		if f then PL.Note(kind, f) end
	end
	return a, ...
end

function PL.Wrap(E, name, kind, facts)
	local fn = E and E[name]
	if type(fn) ~= "function" then return end
	E[name] = function(...)
		local from = E.GetStepIndex and E.GetStepIndex()
		depth = depth + 1
		return finish(E, from, kind, facts, { ... }, select("#", ...), pcall(fn, ...))
	end
end

local function moved(how)
	return function(E, from)
		local to = E.GetStepIndex()
		if to == from then return nil end
		return { from = from, to = to, live = E.GetLiveStep and E.GetLiveStep(), how = how }
	end
end

-- What each kind of mover says about the action (GuideLog.MOVERS names the movers and their kind).
local FACTS = {
	step = function(m) return moved(m.how) end,
	skip = function() return function(_, _, skipped) return skipped and { step = skipped } or nil end end,
	tick = function() return function(_, _, changed, step, goal) return changed and { step = step, goal = goal } or nil end end,
	act = function(m) return function() return { verb = m.verb } end end,
}

local E = ns.Engine
for _, m in ipairs(ns.GuideLog.MOVERS) do
	PL.Wrap(E, m.name, m.kind, FACTS[m.kind](m))
end

local function lastNumber(...)
	local id
	for i = 1, select("#", ...) do
		local v = select(i, ...)
		if type(v) == "number" then id = v end
	end
	return id
end

-- Run fn after the engine's waiting evaluation (Engine.WhenSettled): the facts of an accept read the guide after it.
function PL.Settled(fn)
	local E = ns.Engine
	if E and E.WhenSettled then E.WhenSettled(fn) else fn() end
end

-- What the guide says about quest q taken now: the facts PlayerLog.Verdict("accept", ...) reads.
function PL.AcceptFacts(q)
	local E = ns.Engine
	local wanted = E.WantsQuest and E.WantsQuest("accept", q) or false
	local held, heldStep
	if not wanted and E.AcceptHeld then held, heldStep = E.AcceptHeld(q, 120) end
	return { quest = q, wanted = wanted, held = held, heldStep = heldStep, listed = not wanted and listedFor(q) or nil, planned = not wanted and plannedFor(q) or nil,
		why = not wanted and E.AcceptRefusal and E.AcceptRefusal(q) or nil }
end

PL.LastNumber = lastNumber -- an event's quest id (QUEST_ACCEPTED sends the id last), for the quest timeline

ns.RegisterEvent("QUEST_ACCEPTED", function(...)
	local q = lastNumber(...)
	if not (q and PL.On()) or PL.ByHopHopQuest(q) then return end
	PL.Settled(function() PL.Note("accept", PL.AcceptFacts(q), { who = "click" }) end)
end)

-- QUEST_TURNED_IN sends (event, id, xp, money).
ns.RegisterEvent("QUEST_TURNED_IN", function(...)
	local _, q = ...
	if type(q) == "number" then turned[q] = now() end
end)

ns.RegisterEvent("QUEST_REMOVED", function(...)
	local q = lastNumber(...)
	if not (q and PL.On()) then return end
	local t = turned[q]
	if t and now() - t <= PL.AUTO_SECS then return end
	PL.Note("abandon", { quest = q, listed = listedFor(q), planned = plannedFor(q) }, { who = "click" })
end)

-- A guide the player put on screen: the route's own next guide is what the guide before it hands off to. A change to no guide
-- is no guide opened: a tab the player closed is told by TAB_CLOSED below, and HopHopQuest's own quiet close (a generated or
-- pick-up guide reopened rebuilt, Lookup/Guide.lua) is no action of the player's.
ns.On("ROUTING_LOGGED", function(kind, e)
	if kind ~= "guide" or type(e) ~= "table" or e.who == "auto" or e.to == nil then return end
	local E = ns.Engine
	local ok, expected = true, nil
	if e.from ~= nil then ok, expected = pcall(function() return E and E.NextGuide and E.NextGuide(e.from) or nil end) end
	PL.Note("guide", { from = e.from, to = e.to, expected = ok and expected or nil }, { who = e.who, via = e.via })
end)

-- A tab the player closed (Engine.CloseTab, not quiet): who closed it is read from the stack, as for every action.
ns.On("TAB_CLOSED", function(id)
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	PL.Note("close", { guide = id, now = g and g.id or nil })
end)
