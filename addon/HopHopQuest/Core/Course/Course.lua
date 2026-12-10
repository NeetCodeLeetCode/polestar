-- The Course: the one door for the fork's planned moves of the arrow and of the step on screen (design:
-- docs/COURSE.md). A module that plans (the step reorder, the arrow that takes nearby objectives, a Next stop
-- trip) does not write `pin`, `aim` or the arrow's override itself. It calls Course.Move, which runs the write,
-- records who made it and why, and, with the switch fork.courseClaims on, lets one planner at a time hold the
-- arrow.
--
--   Course.Move(who, what, arg, why, apply, alive, detail) -> ok, result
--       who    "reorder" | "aim" | "trip" | "player": the module that moves
--       what   "view" (the step on screen) | "aim" (the goal the arrow leads to) | "trip" (a place the arrow is led to)
--       arg    what it is set to (a step, a goal, a place); nil lets go
--       why    one short line for the routing report
--       apply  the write itself: a function; it returns false when it could not write
--       alive  optional: returns whether the move still holds; a claim whose move is gone is dropped
--       detail optional: what the planner weighed, see "A decision" below
--     With the claims on, a planner that moves while another holds the arrow is refused (apply does not run). The
--     player is never refused, and a release always runs.
--   Course.Note(who, why, detail, result, arg)    a decision that moved nothing: the planner kept things as they are, and why.
--                                        `detail` may be a function, called as detail(arg) only when the numbers are
--                                        wanted: for a new entry, and for a repeat at most every DETAIL_SECS. A planner
--                                        asked twice a second builds nothing between.
--   Course.Rest(id, scope, why, secs)   offer `id` rests. scope "time" (secs, default REST_SECS), "step" (until the live
--                                        step changes) or "area" (until the zone changes); a rest never gets weaker
--   Course.Walked(id, why)               the player walked away from offer `id`: with the claims on it rests until the
--                                        live step changes, and for the zone after a second time; off: REST_SECS only
--   Course.Rested(id) -> rested, scope   whether offer `id` rests now ("q:<quest>:<role>" or a line key)
--   Course.Rests() -> { { id, scope, secs } }   what rests now
--   Course.Last(who) -> entry | nil   the latest decision of one planner
--   Course.Log() -> { entry, ... }   oldest first, the last Course.MAX decisions
--       entry = { at, wall, who, what, arg, why, result, heldBy, n, offers, score, wrote }
--       wall    time() of the latest poll; Course.Clock(entry) writes it as "14:05:09" (a repeat only stores the number)
--       result: "done" | "failed" | "refused" | "released" | "kept" | "offered" | "rested"
--       n       how many polls in a row gave this same answer ("kept" entries fold into one)
--
-- A decision (the `detail` of Move and Note, copied into the entry; numbers and ids only, never a name):
--   offers  { { source, id, xp, work, walk, chain, score, rank, verdict }, ... } at most Course.OFFERS
--           source   who listed it ("aim", "reorder", a source id)
--           id       "q:<quest>" or "s:<step>"
--           xp       what the work pays (the planner's own unit: a line's value, a step's XP)
--           work     seconds of work at the place
--           walk     seconds of walking it adds
--           chain    the score after one of the guide's next stops, when the planner measured it
--           score    the planner's score for it
--           rank     its place in the order the planner chose (1 is first)
--           verdict  "won" | "lost" | "held" | "first" | "later"
--   score   the numbers of the choice as a whole (best, saved, base, cost, later, limit ...)
--   wrote   what was written, filled by the Course from `arg` and `detail.wrote`: { step, quest, kind, released }
--   Course.Back(why)                 the player said "back to the guide" (a Back press, Nav.BackToGuide): no planner
--                                    starts a trip until the player's level or zone changes (time alone never ends it)
--   Course.BackHolds() -> holds, back   whether that Back still holds, and { level, zone, at, why }
--   Course.Busy() -> why | nil       why the player cannot act now: Engine.Blocked's reason, "combat", "group wait" (the
--                                    live step waits for a party member) or "paused"
--   Course.TripWaits(who) -> why | nil   why a planner's trip waits now: "back", or Course.Busy's reason
--   Course.Holder() -> { who, what, since } | nil   the claim now
--   Course.Blocker(who, what) -> claim | nil   the claim that refuses that move now (Course.Move's rule); a line ("aim")
--                                    rides on the step on screen ("view"), and the step's claim is back when the line goes
--   Course.Head() -> { who, what, since, why, step, quest, kind, line, yards } | nil   where the Course leads now and why
--                                    (a copy of the holder's last move; the same with the log or the claims switched off)
--   Course.ClearLog()                forget the decisions (Clear routing report); the claim stays
--   Course.Reset()                   forget the claim (a trip under way keeps its own), the Back, the rests and the
--                                    walk-away counts (Recalibrate)
--   Course.Clear()                   forget the decisions and the claim (the tests)
--   Course.On() / Course.ClaimsOn()  the switches fork.routingReport (the log) and fork.courseClaims
--
-- Plain tables only; the log never holds a name.

local ADDON, ns = ...
local type, tostring, ipairs, pairs = type, tostring, ipairs, pairs

local Course = {}
ns.Course = Course

Course.MAX = 32 -- decisions kept
Course.OFFERS = 8 -- offers kept in one decision
Course.CLAIM_SECS = 60 -- a claim with no `alive` check is dropped after this; one with a check lives as long as its move
Course.DETAIL_SECS = 2 -- a repeated answer takes new numbers at most this often
Course.PLAYER = "player"

local log, count = {}, 0
local claim -- { who, what, since, alive }

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or nil end

-- The wall clock of an entry's latest poll: "14:05:09", or nil. Written when the report asks, not at each poll.
function Course.Clock(e)
	return e and e.wall and date and date("%H:%M:%S", e.wall) or nil
end

-- The decision log is part of the routing report: its switch (fork.routingReport) turns the log on and off.
function Course.On() return ns.Fork == nil or ns.Fork.On("routingReport") end
function Course.ClaimsOn() return ns.Fork ~= nil and ns.Fork.On("courseClaims") end

-- A short, name-free word for what a move was set to.
local function describe(arg)
	local t = type(arg)
	if t == "number" or t == "boolean" or t == "string" then return tostring(arg) end
	if t == "table" then
		if arg.quest then return "quest " .. tostring(arg.quest) end
		if arg.name then return "place" end
		return "goal"
	end
	return nil
end

-- A plain copy of what a planner weighed: only the known number and word fields, so no table of the game stays here.
local NUMS = { "xp", "work", "walk", "chain", "score", "rank" }
local WORDS = { "source", "id", "verdict" }
local function copyOffers(offers)
	if type(offers) ~= "table" then return nil end
	local out = {}
	for i = 1, #offers do
		if i > Course.OFFERS then break end
		local o, c = offers[i], {}
		for _, k in ipairs(NUMS) do
			if type(o[k]) == "number" then c[k] = o[k] end
		end
		for _, k in ipairs(WORDS) do
			if type(o[k]) == "string" then c[k] = o[k] end
		end
		out[i] = c
	end
	return out
end

local function copyScore(score)
	if type(score) ~= "table" then return nil end
	local out = {}
	for k, v in pairs(score) do
		if type(k) == "string" and (type(v) == "number" or type(v) == "string" or type(v) == "boolean") then out[k] = v end
	end
	return out
end

-- What a move wrote, from what it was set to: a step, a goal (its quest) or nothing (the arrow went back to the guide).
local function wroteOf(arg, detail)
	local w = {}
	if arg == nil then
		w.released = true
	elseif type(arg) == "number" then
		w.step = arg
	elseif type(arg) == "table" then
		w.quest = arg.quest
		w.kind = arg.t
	end
	local d = detail and detail.wrote
	if type(d) == "table" then
		for k, v in pairs(d) do
			if type(v) == "number" or type(v) == "string" or type(v) == "boolean" then w[k] = v end
		end
	end
	return w
end

local function push(e)
	if count >= Course.MAX then
		table.remove(log, 1)
		count = count - 1
	end
	count = count + 1
	log[count] = e
end

local function record(who, what, arg, why, result, heldBy, detail)
	if not Course.On() then return end
	push({
		at = now(), wall = wall(), who = who, what = what, arg = describe(arg),
		why = why, result = result, heldBy = heldBy, n = 1,
		offers = detail and copyOffers(detail.offers) or nil, score = detail and copyScore(detail.score) or nil,
		wrote = (result == "done" or result == "released") and wroteOf(arg, detail) or nil,
	})
end

-- A decision that moved nothing. The same answer from the same planner as its last one folds into that entry
-- (n counts the polls), so a planner asked every second does not push the moves out of the ring.
function Course.Note(who, why, detail, result, arg)
	result = result or "kept"
	if not Course.On() then return end
	local t = now()
	for i = count, 1, -1 do
		local e = log[i]
		if e.who == who then
			if e.result == result and e.why == why then
				e.n, e.at, e.wall = e.n + 1, t, wall()
				if type(detail) == "function" then
					-- The numbers are rebuilt now and then, not at each poll.
					if t - (e.numbersAt or 0) < Course.DETAIL_SECS then return end
					detail = detail(arg)
				end
				e.numbersAt = t
				e.offers = detail and copyOffers(detail.offers) or e.offers
				e.score = detail and copyScore(detail.score) or e.score
				return
			end
			break
		end
	end
	if type(detail) == "function" then detail = detail(arg) end
	record(who, nil, nil, why, result, nil, detail)
	if log[count] then log[count].numbersAt = t end
end

-- A claim lives exactly as long as its move (the routing review of 2026-12-02): a planner's `alive` says so. A trip
-- of minutes or a camp held longer than a minute keeps its claim, so no other planner moves the arrow under it. Only a
-- claim with no check ends by the clock.
local function live(c)
	if c.alive then return c.alive() and true or false end
	return now() - c.since <= Course.CLAIM_SECS
end

-- The claim now, dropped when it is old or its move is gone. A detour's claim that is dropped gives the arrow back to
-- the claim it rode on (Course.Blocker), when that one still holds.
function Course.Holder()
	while claim and not live(claim) do claim = claim.under end
	return claim
end

-- The claim that refuses a move of `who` setting `what` now, or nil. One rule for Course.Move and for a planner that
-- asks before it weighs, so a planner does not ask again at every poll while another holds the arrow (the routing
-- report of 2026-12-02: the arrow that takes lines was refused twice a second in Thunder Bluff). The player is never
-- refused, nor a planner by its own claim. A line the arrow takes ("aim") rides on the step on screen ("view"): the step
-- reorder orders the guide's own stops and the arrow adds other work on the way to the step it shows (Plan.ownFirst
-- in Core/StopPlanner.lua), so the two do not fight. The step stays shown, and its claim is back when the line goes.
function Course.Blocker(who, what)
	if who == Course.PLAYER or not Course.ClaimsOn() then return nil end
	local held = Course.Holder()
	if not held or held.who == who then return nil end
	if what == "aim" and held.what == "view" then return nil end
	return held
end

-- The head: what the Course leads the player to now and why, from the move that holds the arrow. Plain numbers and
-- words, a copy: { who, what, since, why, step, quest, kind, line, yards }. nil when no planned move holds. It does
-- not depend on the log, so the routing report switch does not change it.
function Course.Head()
	local c = Course.Holder()
	if not c then return nil end
	local w = c.wrote or {}
	return { who = c.who, what = c.what, since = c.since, why = c.why, step = w.step, quest = w.quest, kind = w.kind, line = w.line, yards = w.yards }
end

-- The player's Back: a no to every planner's trip, not only to the one place it led to. Before, Next stop recorded the
-- Back for one place from its own notice only, so a Back on the banner was not heard and the next look sent the arrow
-- to another place 20 seconds later (the routing report of 2026-12-02). It holds until the player's situation changes:
-- a new level or a new zone. Time alone never ends it, as a thermostat's manual hold lasts to the next schedule change
-- (research: hophopquest-research/arrow-ownership-research-2026-12-02.md). Recalibrate ends it too. It is kept for the
-- character (CharState().courseBack), so a /reload does not undo it.
local function getBack()
	local st = ns.CharState and ns.CharState()
	return st and st.courseBack or nil
end

local function setBack(b)
	local st = ns.CharState and ns.CharState()
	if st then st.courseBack = b end
end

local function situation()
	local C = ns.Compat
	local level = C and C.GetPlayerInfo and C.GetPlayerInfo().level or (UnitLevel and UnitLevel("player")) or nil
	local zone = C and C.GetUnitZone and C.GetUnitZone("player") or nil
	return level, zone
end

-- The level and the zone a hold of the player's own (the Back, a manual pick of the arrow) lasts for: it ends when
-- either changes. One reading for every such hold (Engine.AimHoldTick).
Course.Situation = situation

function Course.Back(why)
	local level, zone = situation()
	setBack({ level = level, zone = zone, at = now(), why = why })
	-- A planner's trip let go with the Back; the other planners' claims (the reorder's step, the aim's line) stay.
	if claim and claim.what == "trip" and claim.who ~= Course.PLAYER then claim = nil end
	record(Course.PLAYER, "trip", nil, why or "Back to the guide", "released", nil, nil)
end

function Course.BackHolds()
	local back = getBack()
	if not back then return false end
	local level, zone = situation()
	if back.level == level and back.zone == zone then return true, back end
	setBack(nil)
	return false
end

-- Why a planner's trip waits now, or nil: the player's Back holds ("back"), or the player cannot act (Engine.Blocked:
-- dead, an instance, a flight, a timed quest, an escort, a Hearthstone; or combat). One rule for every planner's trip:
-- the one by itself, the one that goes on after the guide's goal, and each next pick-up. The player's own Go never waits.
function Course.Busy()
	local E = ns.Engine
	local why = E and E.Busy and E.Busy()
	if why then return why end
	-- Paused (Core/Pause.lua): the arrow and the window are away, so no trip starts that the player cannot see or undo.
	if ns.PauseHides and ns.PauseHides("arrow") then return "paused" end
	return nil
end

function Course.TripWaits(who)
	if who == Course.PLAYER then return nil end
	if Course.BackHolds() then return "back" end
	return Course.Busy()
end

function Course.Move(who, what, arg, why, apply, alive, detail)
	local release = arg == nil
	local held = Course.Holder()
	local blocker = not release and Course.Blocker(who, what)
	if blocker then
		record(who, what, arg, why, "refused", blocker.who, detail)
		return false
	end
	-- A planner's trip after the player's Back waits for a new level or zone, with the claims on or off: a Back is the
	-- player's word, as a Go is. Nor does one start while the player cannot act (Course.TripWaits).
	local waits = not release and what == "trip" and Course.TripWaits(who)
	if waits then
		record(who, what, arg, why, "refused", waits == "back" and Course.PLAYER or ("busy: " .. waits), detail)
		return false
	end
	-- The step on screen changes because of this planner: the routing report's step log says so, not only who ran it.
	if what == "view" and not release and ns.GuideLog and why then ns.GuideLog.Because("the " .. tostring(who) .. " planner: " .. tostring(why)) end
	local res = apply and apply()
	if res == false then
		record(who, what, arg, why, "failed", held and held.who or nil, detail)
		return false, res
	end
	if release then
		if claim and claim.who == who then
			claim = claim.under
		elseif claim and claim.under and claim.under.who == who then
			claim.under = nil
		end
		record(who, what, arg, why, "released", nil, detail)
	else
		-- A line taken on the way to the step on screen rides on the step's claim (Course.Blocker). The same planner
		-- moving again (the arrow from one line to the next) keeps the claim its last move rode on.
		local under
		if held and held.who == who then
			under = held.under
		elseif held and what == "aim" and held.what == "view" then
			under = held
		end
		claim = { who = who, what = what, since = now(), alive = alive, why = why, wrote = wroteOf(arg, detail), under = under }
		record(who, what, arg, why, "done", held and held.who ~= who and held.who or nil, detail)
	end
	return true, res
end

-- Rests: offer id -> { scope, step, zone, till }; strikes: offer id -> walk-aways in this zone. One store for every
-- planner. Scopes: "time" (till a time), "step" (till the live step changes), "area" (till the zone changes).
local rests, strikes = {}, {}
local zoneOf
Course.REST_SECS = 30 -- how long a "time" rest holds when nothing else is said (the arrow's and the reorder's own rest)

local function zone()
	return GetRealZoneText and GetRealZoneText() or ""
end

local function liveStep()
	local E = ns.Engine
	-- The live step (what the guide computes), not the shown one: a pin or a Next press moves the shown step only.
	return E and (E.GetLiveStep or E.GetStepIndex) and (E.GetLiveStep or E.GetStepIndex)() or nil
end

-- A new zone starts the counts again and ends the area rests.
local function enter(z)
	if zoneOf == z then return end
	zoneOf = z
	for k in pairs(strikes) do strikes[k] = nil end
	for k, r in pairs(rests) do
		if r.scope == "area" then rests[k] = nil end
	end
end

local STRENGTH = { time = 1, step = 2, area = 3 }

-- Offer `id` rests: Course.Rest(id, "time", why, secs), Course.Rest(id, "step", why) or Course.Rest(id, "area", why).
-- A rest never gets weaker: a "time" rest does not replace a "step" one.
function Course.Rest(id, scope, why, secs)
	if type(id) ~= "string" or not STRENGTH[scope] then return false end
	local z = zone()
	enter(z)
	local old = rests[id]
	if old and Course.Rested(id) and STRENGTH[old.scope] > STRENGTH[scope] then return false end
	rests[id] = {
		scope = scope, step = scope == "step" and liveStep() or nil, zone = z,
		till = scope == "time" and now() + (secs or Course.REST_SECS) or nil,
	}
	Course.Note("course", ("%s rests %s%s"):format(id, scope == "time" and ("for %d s"):format(secs or Course.REST_SECS) or scope == "step" and "until the live step changes" or "until the zone changes", why and (": " .. why) or ""),
		{ offers = { { id = id, verdict = "rested" } }, score = { strikes = strikes[id] or 0 } }, "rested")
	return true
end

-- The player walked away from offer `id`. With the claims on it rests until the live step changes, and for the zone
-- after a second time; with them off it rests for REST_SECS only, as it did.
function Course.Walked(id, why)
	if not Course.ClaimsOn() then return Course.Rest(id, "time", why) end
	enter(zone())
	local n = (strikes[id] or 0) + 1
	strikes[id] = n
	return Course.Rest(id, n >= 2 and "area" or "step", why)
end

-- Forget the rests whose id starts with `prefix` (a planner's reset: Recalibrate), and how long a "time" rest has left.
function Course.Unrest(prefix)
	for id in pairs(rests) do
		if id:sub(1, #prefix) == prefix then rests[id] = nil end
	end
end

function Course.RestLeft(id)
	local r = id and rests[id]
	return r and r.till and Course.Rested(id) and math.max(0, r.till - now()) or 0
end

function Course.Rested(id)
	local r = id and rests[id]
	if not r then return false end
	local over
	if r.scope == "time" then
		over = now() >= r.till
	elseif r.scope == "area" then
		over = zone() ~= r.zone
	else
		over = liveStep() ~= r.step
	end
	if over then
		rests[id] = nil
		return false
	end
	return true, r.scope
end

-- What rests now, for the routing report: { { id, scope, secs }, ... } sorted by id.
function Course.Rests()
	local out = {}
	for id in pairs(rests) do
		local on, scope = Course.Rested(id)
		if on then out[#out + 1] = { id = id, scope = scope, secs = scope == "time" and math.max(0, math.floor(rests[id].till - now() + 0.5)) or nil } end
	end
	table.sort(out, function(a, b) return a.id < b.id end)
	return out
end

-- The latest entry of one planner, or nil.
function Course.Last(who)
	for i = count, 1, -1 do
		if log[i].who == who then return log[i] end
	end
	return nil
end

function Course.Log()
	local out = {}
	for i = 1, count do out[i] = log[i] end
	return out
end

-- Forget the decisions only: what the report shows of the past, never who holds the arrow (Clear routing report).
function Course.ClearLog()
	for i = 1, count do log[i] = nil end
	count = 0
end

-- Forget the claim, the player's Back, the rests and the walk-away counts: a Recalibrate chooses again from scratch.
-- Engine.Recalibrate calls it before its planners choose, so the step and the line they choose in the same call keep
-- their claims. (Before, the Course cleared the claims when RECALIBRATED fired, after the planners had chosen, so the new
-- step was held by nobody; and the counts stayed, so one walk-away after a Recalibrate rested a line for the zone.)
function Course.Reset()
	-- A trip under way keeps its claim: Nav still leads to it, and a claim dropped under it let other planners move the
	-- arrow while the trip ran on (the routing review of 2026-12-02). Its owner or the player's Back ends it.
	local trip = Course.Holder()
	while trip and trip.what ~= "trip" do trip = trip.under end
	claim = trip and { who = trip.who, what = trip.what, since = trip.since, alive = trip.alive, why = trip.why, wrote = trip.wrote } or nil
	setBack(nil)
	for k in pairs(rests) do rests[k] = nil end
	for k in pairs(strikes) do strikes[k] = nil end
end

function Course.Clear()
	Course.ClearLog()
	Course.Reset()
	claim = nil
end

-- Every "Back to the guide" the player presses goes through Nav.BackToGuide, which fires NAV_BACK.
ns.On("NAV_BACK", function(why) Course.Back(why) end)
