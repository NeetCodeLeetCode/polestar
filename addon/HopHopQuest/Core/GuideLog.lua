-- The change log (fork; follows the switch fork.routingReport): the last times the guide on screen changed, the last
-- times the step changed, and for each one WHO caused it: you (a click on a window, a typed command or a key) or the
-- addon on its own (a timer, a game event), and which part of the addon it was.
--
-- Every way to change the guide (a tab click, the guide picker, a hand-off at the guide's end, a route choice, a Next
-- stop Go, a pack that reloaded, the login) fires GUIDE_CHANGED, and every step change fires STEP_CHANGED, so one
-- listener sees them all. Who caused it is read from the call stack, once per change (a change is rare, so the log costs
-- nothing between changes):
--   click    the outermost HopHopQuest code on the stack is a window, a widget or a map (UI, Theme, Maps, Lookup, QoL):
--            the game called it because you used the mouse or a key on that window
--   command  the outermost code is the slash commands or a key binding (Core/Commands.lua)
--   auto     the outermost code is Core/Init.lua: a game event or a timer ran it, no input from you
-- A caller that knows more says so with GuideLog.Because(text), set just before the change.
-- The routing report reads the log (UI/RoutingReportGuides.lua). Ids and file names only, never a name.
--
--   GuideLog.Who() -> { who, via }       who: "click" | "command" | "auto"; via: "UI/GuideFrameTabs.lua:46 < Core/Engine.lua:11940 SelectTab"
--   GuideLog.WhoText(who) -> text        "you (a click)" | "you (a command or a key)" | "the addon on its own"
--   GuideLog.Because(text)               what the next change is for ("the guide ended, the next one opened by itself")
--   GuideLog.Entries() -> { entry, ... } guide changes, oldest first, the last GuideLog.MAX
--       entry = { at (GetTime), wall (time()), from, to (guide ids; from is nil for the first), who, via, why, n }
--   GuideLog.StepEntries() -> { entry, ... }   step changes, same shape: { at, wall, guide, from, to (the guide's step index), who, via, why, n }
--   GuideLog.Recent() -> entry | nil     the guide change of the last REASON_SECS seconds
--   GuideLog.Describe(entry) -> text     "from <from> to <to>, <who>, <why or via>"
--   GuideLog.GuideName(id) -> text       the guide's id, or "no guide": every log line names a guide with it
--   GuideLog.StepName(step) -> text      "guide step N" (the guide's own index), or "no step": every log line names a step with it
--   GuideLog.Clear()                     forget both logs (Clear routing report; the tests)
-- Each new entry (not a repeat that folds into the last) fires ROUTING_LOGGED("guide" | "step", entry): the session log
-- (HopHopQuest_SessionLog) keeps them all.
--
-- Plain tables only.

local ADDON, ns = ...
local type = type
local concat, remove = table.concat, table.remove

local GL = {}
ns.GuideLog = GL

GL.MAX = 40 -- changes kept in each log
GL.REASON_SECS = 2 -- a reason older than this belongs to an earlier change
GL.FRAMES = 3 -- frames of the call stack kept in `via`

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or nil end

function GL.On() return ns.Fork == nil or ns.Fork.On("routingReport") end

---------------------------------------------------------------------------
-- Who
---------------------------------------------------------------------------

-- The folders whose code answers to the mouse and the keyboard.
local INPUT = { UI = true, Theme = true, Maps = true, Lookup = true, QoL = true, Dungeons = true, Rares = true, Talents = true, Alts = true }
local SKIP = { [ADDON .. "/Core/Init.lua"] = true, [ADDON .. "/Core/GuideLog.lua"] = true }

-- The HopHopQuest frames of a debugstack() text, innermost first: { path ("UI/GuideFrameTabs.lua"), line, fn }. A function the
-- stack names comes in `fn`.
function GL.Frames(stack)
	local out, n = {}, 0
	for line in (stack or ""):gmatch("[^\n]+") do
		local path, row = line:match("AddOns[/\\](HopHopQuest[%w_]*[/\\][^:\"%]]-%.lua)\"?%]?:(%d+)")
		if path then
			path = path:gsub("\\", "/")
			n = n + 1
			out[n] = { path = path, line = row, fn = line:match("in function [`'<]([%w_%.:]+)[`'>]") }
		end
	end
	return out
end

-- Who caused the change running now, from the frames of a stack: see the header. `via` lists the first FRAMES lines of
-- HopHopQuest's code past the files that only pass a change on.
function GL.Classify(frames)
	local n = #frames
	if n == 0 then return { who = "auto" } end
	local outer = frames[n].path
	local who = "auto"
	if outer == ADDON .. "/Core/Commands.lua" then
		who = "command"
	elseif outer ~= ADDON .. "/Core/Init.lua" then
		local folder = outer:match("^HopHopQuest[%w_]*/([%w_]+)/")
		if folder and INPUT[folder] then who = "click" end
	end
	local out, k = {}, 0
	for _, f in ipairs(frames) do
		if not SKIP[f.path] then
			k = k + 1
			out[k] = f.path:gsub("^" .. ADDON .. "/", "") .. ":" .. f.line .. (f.fn and (" " .. f.fn) or "")
			if k >= GL.FRAMES then break end
		end
	end
	return { who = who, via = k > 0 and concat(out, " < ") or nil }
end

-- The hand input that is running now, said by its entry point (GL.As) and read before the stack: the stack tells a click
-- from the addon only by the file of its outermost frame, and a slash command's outermost frame is the dispatcher
-- (Core/Init.lua), a file that only passes a change on.
local origin

-- Run fn(...) as a hand input of kind ("click" | "command"): every change it makes reads as the player's own. Errors pass on.
function GL.As(kind, fn, ...)
	local prev = origin
	origin = kind
	local ok, err = pcall(fn, ...)
	origin = prev
	if not ok then error(err, 0) end
end

function GL.Who()
	local r
	if type(debugstack) ~= "function" then
		r = { who = "auto" }
	else
		r = GL.Classify(GL.Frames(debugstack(1, 30, 0)))
	end
	if origin then r.who = origin end
	return r
end

-- The Engine's hand actions that change what the guide plans or shows, in one list. Everything that has to know "what can a
-- player do by hand to the route" reads it: the player log wraps each one (Core/PlayerLog.lua), and the tests check the list
-- against the Engine (tests/mover-registry.test.js) and the UI for tail calls (tests/click-frames.test.js).
--   kind "step": the step on screen moved (how: back | next | goto); "skip" and "tick": a step skipped, a goal ticked;
--   kind "act": any other change of the plan, said by `verb` ("you <verb> by hand").
-- A new Engine function of this job is added here, or named in the test's exempt list with its reason.
GL.MOVERS = {
	{ name = "Prev", kind = "step", how = "back" },
	{ name = "Next", kind = "step", how = "next" },
	{ name = "Goto", kind = "step", how = "goto" },
	{ name = "Skip", kind = "skip" },
	{ name = "ToggleGoal", kind = "tick" },
	{ name = "SkipQuest", kind = "act", verb = "skipped a quest" },
	{ name = "SkipGoal", kind = "act", verb = "skipped a goal" },
	{ name = "SkipUpTo", kind = "act", verb = "skipped ahead to a step" },
	{ name = "SkipHeldLine", kind = "act", verb = "skipped the line the arrow held" },
	{ name = "Unskip", kind = "act", verb = "unskipped a step" },
	{ name = "UnskipAll", kind = "act", verb = "unskipped every skipped step" },
	{ name = "Recalibrate", kind = "act", verb = "recalibrated the guide to your quest log" },
	{ name = "SyncPlacement", kind = "act", verb = "placed the guide again" },
	{ name = "UndoPlacement", kind = "act", verb = "undid the placement" },
	{ name = "RedoPlacement", kind = "act", verb = "redid the placement" },
	{ name = "ResetProgress", kind = "act", verb = "reset the guide's progress" },
	{ name = "ChooseRoute", kind = "act", verb = "chose a route" },
	{ name = "ChooseDungeon", kind = "act", verb = "answered a dungeon offer" },
	{ name = "SkipDungeon", kind = "act", verb = "skipped a dungeon" },
	{ name = "StartNext", kind = "act", verb = "started the next guide" },
}

local WORDS = { click = "you (a click)", command = "you (a command or a key)", auto = "the addon on its own" }
function GL.WhoText(who) return WORDS[who] or WORDS.auto end

---------------------------------------------------------------------------
-- The logs: two rings of the same shape
---------------------------------------------------------------------------

local because = { at = nil, text = nil }

function GL.Because(text)
	because.at, because.text = now(), text
end

local function newRing()
	return { log = {}, count = 0 }
end
local guides, steps = newRing(), newRing()

-- One more change in `ring`; the same change again and again folds into one entry (n). -> the entry
local function push(ring, e)
	local log, count = ring.log, ring.count
	local last = log[count]
	if last and last.from == e.from and last.to == e.to and last.guide == e.guide and last.who == e.who and last.via == e.via and last.why == e.why then
		last.n, last.at, last.wall = last.n + 1, e.at, e.wall
		return last
	end
	if count >= GL.MAX then
		remove(log, 1)
		count = count - 1
	end
	count = count + 1
	log[count], ring.count = e, count
	return e
end

local function entries(ring)
	local out = {}
	for i = 1, ring.count do out[i] = ring.log[i] end
	return out
end

function GL.Entries() return entries(guides) end
function GL.StepEntries() return entries(steps) end

function GL.Recent()
	local e = guides.log[guides.count]
	if e and now() - e.at <= GL.REASON_SECS then return e end
	return nil
end

-- One way to name a guide or a step in every log line: a change to or from none says so, never "nil".
function GL.GuideName(id) return id ~= nil and tostring(id) or "no guide" end
function GL.StepName(step) return step ~= nil and ("guide step " .. tostring(step)) or "no step" end

function GL.Describe(e)
	return ("from %s to %s, %s%s"):format(GL.GuideName(e.from), GL.GuideName(e.to), GL.WhoText(e.who), e.why and (", " .. e.why) or (e.via and (", from " .. e.via) or ""))
end

function GL.Clear()
	for _, r in ipairs({ guides, steps }) do
		for i = 1, r.count do r.log[i] = nil end
		r.count = 0
	end
	because.at, because.text = nil, nil
end

-- The caller's reason when it is fresh, taken (it belongs to one change).
local function reason()
	local why = because.text and because.at and now() - because.at <= GL.REASON_SECS and because.text or nil
	because.at, because.text = nil, nil
	return why
end

---------------------------------------------------------------------------
-- The listeners
---------------------------------------------------------------------------

local lastGuide, lastStep, lastStepGuide

ns.On("GUIDE_CHANGED", function(id)
	local from = lastGuide
	lastGuide = id
	if not GL.On() then return end
	local w = GL.Who()
	local e = push(guides, { at = now(), wall = wall(), from = from, to = id, who = w.who, via = w.via, why = reason(), n = 1 })
	if e.n == 1 then ns.Fire("ROUTING_LOGGED", "guide", e) end
	-- The arrow goes without a target while the guide is placed: its log says what the change was.
	local AL = ns.Nav and ns.Nav.ArrowLog
	if AL and AL.Because then AL.Because("the guide changed: " .. GL.Describe(e)) end
end)

ns.On("STEP_CHANGED", function(step)
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	local gid = g and g.id
	local from = lastStepGuide == gid and lastStep or nil
	lastStep, lastStepGuide = step, gid
	if not GL.On() then return end
	local w = GL.Who()
	-- A step that changed because the guide did is the guide's change, not a second one to explain: the guide's
	-- change took the reason, so this one has none. Otherwise a caller's reason (a reset, a planner's move) goes here.
	local e = push(steps, { at = now(), wall = wall(), guide = gid, from = from, to = step, who = w.who, via = w.via, why = reason(), n = 1 })
	if e.n == 1 then ns.Fire("ROUTING_LOGGED", "step", e) end
end)
