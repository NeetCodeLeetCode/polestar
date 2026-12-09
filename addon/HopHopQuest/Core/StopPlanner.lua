-- The best order of a few nearby stops for the arrow's take-an-objective mode
-- (Engine Own.hereAutoAim). World yards only: no game calls and no writes. It
-- tries every order of every subset of at most MAX stops (at most 64 paths
-- for four stops), each one done now or after any of the guide's next stops
-- (the lookahead), and scores a path by what it is worth for each minute of
-- extra walking it adds to the way the guide leads.
local ADDON, ns = ...
local Plan = {}
ns.StopPlanner = Plan

local MAX = 4 -- stops tried: more are left out (the Engine passes the best own legs first, Plan.Legs)
local AHEAD = 4 -- the guide's stops the way is measured through: more are left out
Plan.MAX, Plan.AHEAD = MAX, AHEAD

-- Filled by the caller before Plan.Best (reused, so a plan allocates nothing):
--   x[i], y[i]    where stop i is (world yards, one continent)
--   value[i]      what visiting it is worth (any one unit: the Engine uses percent of a level)
--   allow[i]      the extra walking, in seconds, a path that visits it may add, when that is more than the
--                 limit (a hand-in's own seconds); nil: the limit
--   work[i]       the seconds of work a path that visits it adds (fork: work the route would not do otherwise,
--                 such as a passed step's, Engine Own.passedWork); nil or 0: none, the route does that work anyway
--   gx[k], gy[k]  where the guide's k-th next stop is, in order (the first is where the arrow leads now)
--   gown[k]       the stop i whose work the guide's k-th stop is (0: none): a path that visits i
--                 leaves the guide's stop out, as the guide then reads it done
--   keep[i]       fork: how much past its seconds limit stop i's own leg (Plan.leg) may go, as a factor (the Engine's
--                 hold for a line the route already passed, so its place on the way does not flip at the limit's edge);
--                 nil: none. It changes the leg only, never a score, so the arrow takes nothing it would not take
Plan.x, Plan.y, Plan.value, Plan.allow, Plan.work, Plan.keep = {}, {}, {}, {}, {}, {}
-- ownFirst: whether a stop that is one of the guide's next stops (gown) may come first. The Engine sets it false
-- while the step reorder orders the guide's own stops, so the two do not take turns with the arrow.
-- loose[i]: stop i is one of those stops, but nobody orders it: the reorder will not show its step (the player went back
-- to the live step by hand), so the arrow may start a path to it as to any other work.
Plan.ownFirst = true
Plan.gx, Plan.gy, Plan.gown, Plan.loose = {}, {}, {}, {}
-- The result for each first stop i of a path done now: the best such path, or nil when none fits the limit.
--   score[i]  its value for each minute of extra walking
--   secs[i]   the extra walking, in seconds, and the work of its stops (Plan.work)
Plan.score, Plan.secs = {}, {}
-- For each stop i on its own (fork, the On the way list): the cheapest leg that visits only i within the limit, or nil.
--   leg[i]      0: done now, from the player; k: done after the guide's k-th next stop (the earliest leg of equal cost)
--   legSecs[i]  the extra walking of that path, in seconds, and the work of i (Plan.work)
Plan.leg, Plan.legSecs = {}, {}

local X, Y, V, ALLOW, GX, GY, GOWN, SCORE, SECS = Plan.x, Plan.y, Plan.value, Plan.allow, Plan.gx, Plan.gy, Plan.gown, Plan.score, Plan.secs
local WORK, LEG, LEGSECS, KEEP = Plan.work, Plan.leg, Plan.legSecs, Plan.keep
local USED, OWNED, FX, FY, PL, SL = {}, {}, {}, {}, {}, {}
local LOOSE = Plan.loose
local N, M, PX, PY, PER, FLOOR, BASE
local bestFirst, bestScore, bestSecs, laterScore
local legsOnly = false -- Plan.Legs: each stop's own leg only, no scores

local function leg(ax, ay, bx, by)
	return ((ax - bx) ^ 2 + (ay - by) ^ 2) ^ 0.5
end

-- A path of stops first ... last (`inner` yards between them, `value` in all), done after the guide's
-- stop k (k = 0: now, from the player), then on to the guide's stop k + 1: score it. The guide's stops
-- the path visits (Plan.gown) are left out of the way on, which is walked as it stands without the path:
-- doing a stop of the guide early saves going back for it. Extra walking under 0 counts as none.
-- Headed nowhere (M = 0) the path comes back to the player, as a hand-in's detour counts it.
-- `limit`: the most extra seconds of walking the path may add (the limit, or more for a stop with its own allow).
-- `work`: the seconds of work its stops add (Plan.work); they count in its score and its seconds, not in the limit.
local function close(first, last, inner, value, limit, work)
	local f = 0
	for k = 1, M do
		local own = GOWN[k]
		if own == 0 or not USED[own] then
			f = f + 1
			FX[f], FY[f] = GX[k], GY[k]
		end
	end
	PL[0] = 0
	for k = 1, f do
		PL[k] = PL[k - 1] + (k == 1 and leg(PX, PY, FX[1], FY[1]) or leg(FX[k - 1], FY[k - 1], FX[k], FY[k]))
	end
	SL[f] = 0
	for k = f - 1, 1, -1 do SL[k] = SL[k + 1] + leg(FX[k], FY[k], FX[k + 1], FY[k + 1]) end
	for k = 0, f do
		local sx, sy = PX, PY
		if k > 0 then sx, sy = FX[k], FY[k] end
		local cost = PL[k] + leg(sx, sy, X[first], Y[first]) + inner
		if k < f then
			cost = cost + leg(X[last], Y[last], FX[k + 1], FY[k + 1]) + SL[k + 1]
		elseif M == 0 then
			cost = cost + leg(X[last], Y[last], PX, PY)
		end
		local extra = cost - BASE
		if extra < 0 then extra = 0 end
		local secs = extra * PER
		local fits = secs <= limit
		-- A path of one stop: the stop's cheapest leg (strictly cheaper only, so the earliest of equal legs stays), within
		-- the limit, or within its hold (Plan.keep) for a stop the route already passed.
		if first == last and (fits or (KEEP[first] and secs <= limit * KEEP[first])) then
			local own = secs + work
			if not LEGSECS[first] or own < LEGSECS[first] then LEG[first], LEGSECS[first] = k, own end
		end
		if fits then
			secs = secs + work
			-- A path done now that starts at `first` puts it on the way now, even when `first` alone is over the limit: the path
			-- may hold a stop with an allow of its own (a hand-in), which lifts the limit for the whole path. The list and the
			-- arrow then read one answer: a line that scores (SCORE) is never "off" (no leg).
			if k == 0 and first ~= last and not LEGSECS[first] then LEG[first], LEGSECS[first] = 0, secs end
			local score = not legsOnly and value / ((secs + FLOOR) / 60)
			if legsOnly then
				-- Plan.Legs: the leg is all it asks.
			elseif k == 0 then
				-- Strictly better only: of equal paths the one found first (fewer stops, then lower index) stays.
				if not SCORE[first] or score > SCORE[first] then SCORE[first], SECS[first] = score, secs end
				if not bestScore or score > bestScore then bestFirst, bestScore, bestSecs = first, score, secs end
			elseif not laterScore or score > laterScore then
				laterScore = score
			end
		end
	end
end

local function extend(first, last, inner, value, limit, work)
	close(first, last, inner, value, limit, work)
	for j = 1, N do
		if not USED[j] then
			USED[j] = true
			local a = ALLOW[j]
			extend(first, j, inner + leg(X[last], Y[last], X[j], Y[j]), value + V[j], a and a > limit and a or limit, work + (WORK[j] or 0))
			USED[j] = false
		end
	end
end

-- The best path over stops 1..n (n at most MAX) from the player at px, py, with the guide's m next
-- stops (gx, gy, gown; m at most AHEAD) ahead of it, where `perYard` turns yards into seconds and `floor`
-- seconds keep a stop on the way from scoring without end. Only paths whose extra walking, over
-- walking the guide's stops straight, is at most `limit` seconds count (more for a stop's own allow). -> the first stop of the
-- best path done now, its score, its extra seconds, and the best score of any path done later (after
-- one of the guide's stops; nil when none fits). The first is nil when no path done now fits.
-- Plan.score and Plan.secs hold the best path done now of each first stop; Plan.leg and Plan.legSecs each stop's
-- cheapest path of its own, on any leg.
local function setUp(n, m, px, py, perYard, floor)
	if m > AHEAD then m = AHEAD end
	N, M, PX, PY, PER, FLOOR = n, m, px, py, perYard, floor
	BASE = 0
	for k = 1, m do BASE = BASE + (k == 1 and leg(px, py, GX[1], GY[1]) or leg(GX[k - 1], GY[k - 1], GX[k], GY[k])) end
end

-- Each of stops 1..n on its own (n may pass MAX: no order is searched): its cheapest leg within the limit, in Plan.leg
-- and Plan.legSecs, the same answer Plan.Best gives a stop of its first MAX. The Engine ranks the lines it shows by it,
-- so the MAX that Plan.Best searches are the ones the route passes, not the nearest, and every shown line has an answer
-- (the routing review of 2026-12-02, finding 4).
function Plan.Legs(n, m, px, py, perYard, limit)
	setUp(n, m, px, py, perYard, 0)
	for i = 1, n do LEG[i], LEGSECS[i], USED[i] = nil, nil, false end
	legsOnly = true
	for i = 1, n do
		USED[i] = true
		local a = ALLOW[i]
		close(i, i, 0, V[i], a and a > limit and a or limit, WORK[i] or 0)
		USED[i] = false
	end
	legsOnly = false
end

function Plan.Best(n, m, px, py, perYard, floor, limit)
	if n > MAX then n = MAX end
	setUp(n, m, px, py, perYard, floor)
	bestFirst, bestScore, bestSecs, laterScore = nil, nil, nil, nil
	for i = 1, MAX do SCORE[i], SECS[i], USED[i], OWNED[i], LEG[i], LEGSECS[i] = nil, nil, false, false, nil, nil end
	if not Plan.ownFirst then
		for k = 1, m do
			local own = GOWN[k]
			if own and own > 0 and not LOOSE[own] then OWNED[own] = true end
		end
	end
	for i = 1, n do
		if not OWNED[i] then
			USED[i] = true
			local a = ALLOW[i]
			extend(i, i, 0, V[i], a and a > limit and a or limit, WORK[i] or 0)
			USED[i] = false
		end
	end
	-- A stop the guide owns never starts a path the arrow takes, but where it lies on the way is a plain measure (the
	-- list, the maps and the report read it): its own leg, with no score. Left unmeasured it read "off the route" even
	-- when the work lay right on the way (the Thousand Needles report of 2026-12-04).
	legsOnly = true
	for i = 1, n do
		if OWNED[i] then
			USED[i] = true
			local a = ALLOW[i]
			close(i, i, 0, V[i], a and a > limit and a or limit, WORK[i] or 0)
			USED[i] = false
		end
	end
	legsOnly = false
	return bestFirst, bestScore, bestSecs, laterScore
end

-- Whether stop i (of the last Plan.Best) is one the guide owns: it never starts a path (Plan.ownFirst false).
function Plan.Owned(i)
	return OWNED[i] == true
end
