-- On the way (fork): what the arrow that takes lines (Engine Own.hereAutoAim) took and why, for the toast
-- (UI/OnTheWayToast.lua) and the routing report. The Engine calls OTW.Took(d) when the arrow takes a line and
-- OTW.Let(why) when the arrow goes back to the guide. Plain tables: no frames, no settings but the switch.
--
--   d = { goal, quest, step, kind, source, xp, secs, view, guide, stops, guideStep, guideGoal, where }
--     goal    the line's goal: the arrow holds the line while it is aimed at it (Engine.HeldLine)
--     kind    "work" (an objective), "turnin" or "take" (a pick-up)
--     source  "later" (a later step of the guide), "passed" (a step the route passed, Own.passedWork),
--             "log" (a quest in the log that no step of the guide has), "next" (an accept of a later guide)
--     xp      the XP the line adds (an objective's share of its quest's reward, a hand-in's whole reward), or nil
--     secs    the seconds its path adds to the guide's way: extra walking, and work the route would not do
--     view    the line's view (Engine.GetWhileHereList's shape), for its words
--     guide   the label of the guide's own stop the arrow left (the advisor, Core/Advice.lua), or nil
--     stops   the better way in short: the line, then the guide's stop and its next stops (Engine Own.adviceWay)
--     guideStep, guideGoal   the step and goal index of that guide's stop (the advisor's log)
--     where   the line's place, { map, x, y, f, quest } (the advisor's clickable name, UI/AdviceLink.lua), or nil
--   OTW.Took(d)          record d and fire ON_THE_WAY_TOOK (the strip); when OTW.Due, mark it told and fire ON_THE_WAY
--                        with it. While a toast is up
--                        (told less than OTW.SECONDS ago, not let go), a new line replaces it on screen.
--   OTW.Let(why)         the arrow went back to the guide: fire ON_THE_WAY_DONE with the reason
--   OTW.Due(d, now)      whether the toast tells d now (below); a line it leaves untold gets d.quiet, the reason
--   OTW.Small(d)         why d is too small for a toast, or nil
--   OTW.Last() -> d      the last decision, with `at`, `told` and, once let go, `let` and `why`; or nil
--   OTW.ClearLast()      forget the last decision only (Clear routing report)
--   OTW.Reset()          forget what was told (Recalibrate)
--
-- The toast tells a decision when the switch fork.onTheWayToast is on, the player is not in combat, Polestar is
-- neither hidden nor paused, at least OTW.GAP seconds passed since the last toast, its line adds more than
-- OTW.QUIET_SECS seconds of walking and pays at least OTW.MIN_PCT percent of the level (OTW.Small; a pick-up pays
-- none by itself, so it never gets a toast), and its quest
-- was not told before, or its line now adds at least OTW.GROW times the XP it was told with. Every other line is
-- taken without a toast: the guide window's strip (UI/RouteStrip.lua) says where the arrow leads.

local ADDON, ns = ...

local OTW = {}
ns.OnTheWay = OTW

OTW.GAP = 20 -- seconds from one toast to the next
OTW.GROW = 1.5 -- a quest told before is told again when its line adds this many times the XP (the toast's own number: the reroute bar, Bar.LEAVE, can change without it)
OTW.SECONDS = 7 -- seconds the toast stays (held while the cursor is on it)
OTW.QUIET_SECS = 10 -- a line with this many seconds of extra walking or fewer is taken without a toast
OTW.MIN_PCT = 2 -- a line that pays less than this percent of the level's XP is taken without a toast

local last
local toldAt = -math.huge
local told = {} -- quest -> the XP it was told with (0: not known)

local function quiet()
	if InCombatLockdown and InCombatLockdown() then return true end
	return (ns.Hidden and ns.Hidden()) or (ns.PauseHides and ns.PauseHides("nagging")) or false
end

-- Why line d is too small for a toast, in words for the routing report, or nil when it is big enough: a few seconds
-- of walking, or a small share of the level. The guide window's strip (UI/RouteStrip.lua) says every line.
function OTW.Small(d)
	if (d.secs or 0) <= OTW.QUIET_SECS then return ("%d s or less of extra walking"):format(OTW.QUIET_SECS) end
	-- A pick-up pays no XP by itself (it has none to count), so the 2% rule below cannot pass it.
	if d.kind == "take" then return "a pick-up pays no XP by itself" end
	local max = UnitXPMax and UnitXPMax("player") or 0
	if d.xp and max > 0 and d.xp < max * OTW.MIN_PCT / 100 then
		return ("pays under %d%% of a level"):format(OTW.MIN_PCT)
	end
	return nil
end

function OTW.Due(d, now)
	if not (ns.Fork and ns.Fork.On("onTheWayToast")) or quiet() then return false end
	-- Autopilot with its hands off decides by itself: the strip says where the arrow leads, nothing to skip (Core/Hands.lua).
	if ns.Hands and ns.Hands.On() then d.quiet = ns.Hands.QUIET return false end
	-- On a flight nothing can be done on the way yet: the toast waits (the strip still says where the arrow leads).
	if ns.FlightHold.Aloft() then d.quiet = "you are on a flight" return false end
	d.quiet = OTW.Small(d)
	if d.quiet then return false end
	if now - toldAt < OTW.GAP then return false end
	local before = d.quest and told[d.quest]
	if before and not (d.xp and before > 0 and d.xp >= before * OTW.GROW) then return false end
	return true
end

function OTW.Took(d)
	local now, prev = GetTime(), last
	d.at, last = now, d
	-- Every line the arrow takes is told to the guide window's strip, with a toast or without.
	ns.Fire("ON_THE_WAY_TOOK", d)
	if not OTW.Due(d, now) then
		-- The arrow moved to another line while the toast is up: the toast follows it, or goes when the new line is
		-- too small for one.
		if prev and prev.told and not prev.let and now - prev.toldAt < OTW.SECONDS and ns.Fork.On("onTheWayToast") then
			if d.quiet then
				ns.Fire("ON_THE_WAY_DONE", "the arrow moved to a line too small for a toast")
			elseif not quiet() then -- hidden, paused or in combat Due returned before it set `quiet`: the toast does not follow
				d.told, d.toldAt = true, prev.toldAt
				ns.Fire("ON_THE_WAY", d)
			end
		end
		return
	end
	d.told, d.toldAt, toldAt = true, now, now
	if d.quest then told[d.quest] = d.xp or 0 end
	ns.Fire("ON_THE_WAY", d)
end

function OTW.Let(why)
	if not last or last.let then return end
	last.let, last.why = GetTime(), why
	ns.Fire("ON_THE_WAY_DONE", why)
end

function OTW.Last() return last end

-- Clear routing report: the record goes; what was told and when stay, so the toast's pacing holds.
function OTW.ClearLast() last = nil end

function OTW.Reset()
	last, toldAt = nil, -math.huge
	for q in pairs(told) do told[q] = nil end
end
