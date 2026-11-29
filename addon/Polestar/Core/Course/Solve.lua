-- The Course's solver: the best order of the next units of work, for the live order (fork.liveOrder). It has the
-- interface of ns.StepOrder (the step reorder's exact search over at most 8 steps), so the same poll drives
-- either, and a unit is a goal of a step as well as a whole step. It handles more of them (at most MAX): the order
-- is found by moving runs of one to three units to better places from the guide's own order, never from nothing, so
-- the guide's order wins every tie and the result is never worse than it. World yards and seconds only: no game calls
-- and no writes.
--
-- Filled by the caller before Solve.Best (reused, so a plan allocates nothing); unit 1 is the first of the window,
-- the others follow in the guide's order:
--   ex[i], ey[i]    where unit i is entered (world yards, one continent)
--   ox[i], oy[i]    where it is left
--   need[i][j]      true when unit i cannot be done before unit j
--   xp[i], work[i]  the XP unit i pays when it is done (a hand-in's reward) and the seconds its work takes
--   delta[i]        what unit i does to the quest log: 1 an accept, -1 a hand-in, 0 else (optional)
--   room            how many more quests the log takes when the window starts (optional: no limit)
--   per             seconds a yard takes (nil: 1)
--   held            nil, or the unit the player is on: Solve.first[held] is the best score of an order that starts with it
--   stamp, now      what the window was built for, and the time: while the stamp, the count, `held` are the same and the
--                   player has moved under MOVE yards and AGE seconds from the last solve, the last answer stands
-- The score is XP-weighted: the seconds an XP point waits on average, the sum over units of XP times the time the
-- unit is done at (walking, the walk inside the unit and its work), over the XP in all. With no XP anywhere the
-- score is the time of the whole order. The best order takes no longer in all than the guide's own.
-- The result:
--   order[k]   the unit done k-th in the best order (1 = the first of the window)
--   cost, base the score of the best order and of the guide's own, in yards (seconds over `per`), so
--              (base - cost) * per is the seconds saved either way
--   first[i]   the score of the best order that starts with unit i, for the unit `held` only
--   mode       "xp" or "walk": what the scores are
--   forced     always false (the guide's own order is always one the best may take)
-- Solve.Best(n, px, py) -> the best order's first unit; nil for n under 2.

local ADDON, ns = ...
local Course = ns.Course
local sqrt, floor = math.sqrt, math.floor

local Solve = {}
Course.Solve = Solve

Solve.MAX = 14 -- units tried: more are left out (the Engine passes the first of the window)
Solve.PASSES = 8 -- at most this many sweeps of moves
Solve.RUN = 3 -- the longest run of units moved at once
Solve.EPS = 1e-9
Solve.MOVE, Solve.AGE = 25, 3 -- yards and seconds the last answer stands for (see `stamp`)
Solve.stamp, Solve.now = nil, 0

Solve.ex, Solve.ey, Solve.ox, Solve.oy, Solve.need = {}, {}, {}, {}, {}
Solve.xp, Solve.work, Solve.delta = {}, {}, {}
Solve.per, Solve.room, Solve.held, Solve.byXp, Solve.keep = nil, nil, nil, true, nil
Solve.order, Solve.first = {}, {}
Solve.cost, Solve.base, Solve.mode, Solve.forced = 0, 0, "walk", false
Solve.evals = 0 -- the orders measured by the last Best (the routing report)

local EX, EY, OX, OY, NEED, XP, WORK, DELTA = Solve.ex, Solve.ey, Solve.ox, Solve.oy, Solve.need, Solve.xp, Solve.work, Solve.delta
local ORDER, FIRST = Solve.order, Solve.first

local N = 0
local LEG, FROM, INNER, NEEDL = {}, {}, {}, {} -- seconds between units, from the player, inside a unit; the units each needs
local DONE, STAMP = {}, 0
local W, XPMODE, TOTALW, ROOM = {}, false, 0, nil
local CUR, CAND, BASE, BEST = {}, {}, {}, {}
local LAST = {} -- the last solve: stamp, n, held, px, py, at

local function dist(ax, ay, bx, by)
	return sqrt((ax - bx) ^ 2 + (ay - by) ^ 2)
end

local function prepare(n, px, py)
	local per = Solve.per or 1
	N = n
	TOTALW = 0
	for i = 1, n do
		INNER[i] = dist(EX[i], EY[i], OX[i], OY[i]) * per + (WORK[i] or 0)
		FROM[i] = dist(px, py, EX[i], EY[i]) * per
		W[i] = XP[i] or 0
		TOTALW = TOTALW + W[i]
		for j = 1, n do LEG[(i - 1) * n + j] = dist(OX[i], OY[i], EX[j], EY[j]) * per end
		local list = NEEDL[i] or {}
		NEEDL[i] = list
		local m, need = 0, NEED[i]
		for j = 1, n do
			if need and need[j] and j ~= i then
				m = m + 1
				list[m] = j
			end
		end
		for k = m + 1, #list do list[k] = nil end
	end
	XPMODE = TOTALW > 0
	ROOM = Solve.room
end

-- The score of the units in the order `ord` and the time it takes in all; nil when it breaks a rule: a unit before
-- one it needs, or more quests in the log than it has room for.
local function measure(ord, n)
	STAMP = STAMP + 1
	Solve.evals = Solve.evals + 1
	local t, score, last, log = 0, 0, 0, 0
	for k = 1, n do
		local i = ord[k]
		local need = NEEDL[i]
		for m = 1, #need do
			if DONE[need[m]] ~= STAMP then return nil end
		end
		local d = DELTA[i]
		if d and d ~= 0 and ROOM then
			log = log + d
			if log > ROOM then return nil end
		end
		t = t + (last == 0 and FROM[i] or LEG[(last - 1) * n + i]) + INNER[i]
		if XPMODE then score = score + W[i] * t end
		DONE[i] = STAMP
		last = i
	end
	if not XPMODE then score = t end
	return score, t
end

-- Moves of runs of 1..RUN units to another place, kept when the order is valid, takes no longer in all than the
-- guide's and scores lower. `lock`: the first unit stays where it is (an order that starts with it).
local function improve(n, cap, lock)
	local cur, cand = CUR, CAND
	local score, t0 = measure(cur, n)
	-- A start that takes longer than `cap` is no answer yet: any order within it, found by a move, beats it.
	if score and t0 > cap + 1e-9 then score = math.huge end
	local lo = lock and 2 or 1
	for _ = 1, Solve.PASSES do
		local better = false
		for len = 1, Solve.RUN do
			if len > n - lo + 1 then break end
			for i = lo, n - len + 1 do
				for j = lo - 1, n - len do
					if j ~= i - 1 then
						-- Take the run cur[i .. i+len-1] out and put it back after the unit at place j of the rest.
						local m = 0
						for k = 1, n do
							if k < i or k >= i + len then
								m = m + 1
								cand[m] = cur[k]
							end
						end
						for k = n, j + len + 1, -1 do cand[k] = cand[k - len] end
						for k = 1, len do cand[j + k] = cur[i + k - 1] end
						local s, t = measure(cand, n)
						if s and t <= cap + 1e-9 and (score == math.huge or s < score - Solve.EPS * (1 + score)) then
							for k = 1, n do cur[k] = cand[k] end
							score, better = s, true
						end
					end
				end
			end
		end
		if not better then break end
	end
	return score
end

local function identity(n)
	for i = 1, n do BASE[i] = i end
end

-- A second start for the search: Smith's rule with set-up times. Of the units that may come next, the one that
-- pays its weight soonest per second goes first. A unit's weight is its XP and a share of the weight of the units
-- that need it (a unit that opens a hand-in is worth part of the hand-in). The guide's order is a valid order, so
-- every unit needs only units before it.
local WEFF = {}
local function greedy(n, out)
	for i = 1, n do WEFF[i] = W[i] end
	for i = n, 1, -1 do
		local need = NEEDL[i]
		for m = 1, #need do WEFF[need[m]] = WEFF[need[m]] + WEFF[i] / #need end
	end
	STAMP = STAMP + 1
	local stamp, last = STAMP, 0
	for k = 1, n do
		local pick, best = nil, math.huge
		for i = 1, n do
			if DONE[i] ~= stamp then
				local need, ready = NEEDL[i], true
				for m = 1, #need do
					if DONE[need[m]] ~= stamp then ready = false break end
				end
				if ready then
					local secs = (last == 0 and FROM[i] or LEG[(last - 1) * n + i]) + INNER[i]
					local r = XPMODE and secs / (WEFF[i] + 1e-6) or secs
					if r < best - 1e-12 then pick, best = i, r end
				end
			end
		end
		if not pick then return false end
		out[k] = pick
		DONE[pick], last = stamp, pick
	end
	return true
end

-- The best order that starts with unit h: the guide's order with h moved to the front, improved. nil when no
-- order starts with it.
local function startingWith(n, h, cap)
	local m = 1
	CUR[1] = h
	for i = 1, n do
		if i ~= h then
			m = m + 1
			CUR[m] = i
		end
	end
	-- The guide's order with h first breaks a rule, or no order that starts with h takes no longer than `cap`: none.
	if not measure(CUR, n) then return nil end
	local s = improve(n, cap, true)
	return s < math.huge and s or nil
end

-- The search itself. -> the first unit, and true when the last answer stood (nothing was measured)
local function best(n, px, py)
	if n > Solve.MAX then n = Solve.MAX end
	Solve.mode, Solve.forced, Solve.evals = "walk", false, 0
	if n < 2 then
		for i = 1, Solve.MAX do FIRST[i] = nil end
		Solve.cost, Solve.base = 0, 0
		return nil
	end
	local stamp, held = Solve.stamp, Solve.held
	if stamp and LAST.stamp == stamp and LAST.n == n and LAST.held == held and Solve.now - LAST.at < Solve.AGE
		and dist(px, py, LAST.px, LAST.py) < Solve.MOVE then
		Solve.mode = LAST.mode
		return ORDER[1], true -- Solve.first, cost and base stand as the last solve left them (the same `held`)
	end
	for i = 1, Solve.MAX do FIRST[i] = nil end
	LAST.stamp, LAST.n, LAST.held, LAST.px, LAST.py, LAST.at = stamp, n, held, px, py, Solve.now
	prepare(n, px, py)
	local per = Solve.per or 1
	identity(n)
	local baseScore, baseT = measure(BASE, n)
	if not baseScore then
		-- The guide's own order breaks a rule (the log is fuller than its order allows): nothing to improve.
		for i = 1, n do ORDER[i] = i end
		Solve.cost, Solve.base, LAST.mode = 0, 0, "walk"
		return ORDER[1]
	end
	for i = 1, n do CUR[i] = BASE[i] end
	local score = improve(n, baseT, false)
	-- Another start: the greedy order, kept only when it takes no longer in all than the guide's.
	if greedy(n, CAND) then
		local s0, t0 = measure(CAND, n)
		if s0 and t0 <= baseT + 1e-9 then
			for i = 1, n do BEST[i] = CUR[i] end
			for i = 1, n do CUR[i] = CAND[i] end
			local s1 = improve(n, baseT, false)
			if s1 < score - Solve.EPS * (1 + score) then
				score = s1
			else
				for i = 1, n do CUR[i] = BEST[i] end
			end
		end
	end
	local unit = XPMODE and TOTALW * per or per
	Solve.mode = XPMODE and "xp" or "walk"
	LAST.mode = Solve.mode
	if score < baseScore - Solve.EPS * (1 + baseScore) then
		for i = 1, n do ORDER[i] = CUR[i] end
		Solve.cost, Solve.base = score / unit, baseScore / unit
	else
		for i = 1, n do ORDER[i] = i end
		Solve.cost, Solve.base = baseScore / unit, baseScore / unit
	end
	local h = Solve.held
	if h and h >= 1 and h <= n then
		if ORDER[1] == h then
			FIRST[h] = Solve.cost
		else
			local s = startingWith(n, h, baseT)
			FIRST[h] = s and s / unit or nil
		end
	end
	return ORDER[1]
end

-- The routing report's "Planner cost" says how often it solved, how often the last answer stood, and what a solve took.
function Solve.Best(n, px, py)
	local Stats = Course.Stats
	local t0 = Stats.Begin()
	local first, cached = best(n, px, py)
	if cached then
		Stats.Count("live answer kept from the last solve")
	else
		Stats.End("live solve", t0)
	end
	return first
end

-- The score of one order of units 1..n (a list), in the same units as Solve.cost; nil when it breaks a rule. For
-- tests and the routing report: the unit tables must be as Solve.Best was last given them.
function Solve.Score(list, n, px, py)
	prepare(n, px, py)
	local s = measure(list, n)
	if not s then return nil end
	return s / (XPMODE and TOTALW * (Solve.per or 1) or (Solve.per or 1))
end
