-- Route plans spread over frames: one pass of work that prices many trips (ns.TravelCost) makes its plans a few a
-- frame instead of all in one.
--
-- A route plan costs milliseconds, and a ranking prices a dozen places. In one frame that is a hitch the player feels
-- (the Next stop look made 12 plans every 20 seconds: 100 ms or more in the report of 2026-12-04, and the pattern
-- the StutterAlert showed for HopHopQuest in every capital city). Here a pass runs again and again on the answers kept
-- so far, with at most PER_FRAME new plans a frame; the plans it had to refuse queue and are made on the next frames.
-- A pass that needs no new plan is the last: its result goes to `done`.
--
--   PlanSpread.Run(owner, pass, done)
--     owner  a name: one run for each owner is under way, and a new one replaces the old (its `done` never runs)
--     pass() reads ns.TravelCost as it likes and has no effect of its own; it may run many times; its results are kept
--     done(...) gets the results of the last pass. ns.TravelCost still answers from the kept answers while it runs.
--   PlanSpread.PER_FRAME  new plans a frame (1: a plan of the walking router costs milliseconds, and the frame also holds the pass)
--
-- A trip is kept by its two ends and whether it is coarse (ns.TravelCost's third argument). Without Nav's estimate
-- (the stub, a client without the walking maps) the pass runs once, at once, and `done` runs inside the call.

local ADDON, ns = ...
local select, pcall, tostring, error, unpack = select, pcall, tostring, error, unpack
local remove = table.remove

local function pack(...)
	return { n = select("#", ...), ... }
end

local Spread = {}
ns.PlanSpread = Spread

Spread.PER_FRAME = 1
Spread.MAX_PASSES = 30 -- passes before the rest is made in one go: a run never waits for ever

local running = {} -- owner -> the token of the run under way

local function pointKey(p)
	if p == nil then return "player" end
	return tostring(p.map) .. ":" .. tostring(p.x) .. ":" .. tostring(p.y) .. ":" .. tostring(p.f) .. ":" .. tostring(p.z)
end

local function known(Nav, from, to, coarse)
	if coarse and from == nil and Nav.EstimateKnownCoarse then return Nav.EstimateKnownCoarse(to) end
	return Nav.EstimateKnown(from, to)
end

-- fn(...) with ns.TravelCost answering from `kept` (costs: key -> seconds or false; queue; queued). `planning`: at most
-- `quota` new plans, the rest queued and answered nil; without it every estimate is made. -> whole (no plan was
-- refused), the results of fn.
local function withKept(kept, planning, quota, fn, ...)
	local real, Nav = ns.TravelCost, ns.Nav
	local planned, refused = 0, 0
	ns.TravelCost = function(from, to, coarse)
		local key = pointKey(from) .. ">" .. pointKey(to) .. (coarse and ":c" or "")
		local v = kept.costs[key]
		if v ~= nil then return v or nil end
		if planning and not known(Nav, from, to, coarse) then
			if planned >= quota then
				refused = refused + 1
				if not kept.queued[key] then
					kept.queued[key] = true
					kept.queue[#kept.queue + 1] = { key, from, to, coarse }
				end
				return nil
			end
			planned = planned + 1
		end
		v = real(from, to, coarse)
		kept.costs[key] = v or false
		return v
	end
	local out = pack(pcall(fn, ...))
	ns.TravelCost = real
	if not out[1] then error(out[2], 0) end
	return refused == 0, unpack(out, 2, out.n)
end

-- The queued plans, PER_FRAME of them.
local function planQueued(kept)
	local real = ns.TravelCost
	for _ = 1, Spread.PER_FRAME do
		local e = remove(kept.queue, 1)
		if not e then break end
		local v = real(e[2], e[3], e[4])
		kept.costs[e[1]] = v or false
	end
end

-- `done` reads the kept answers too: what the last pass priced is not planned again.
local function finish(kept, done, _, ...)
	withKept(kept, false, 0, done, ...)
end

function Spread.Run(owner, pass, done)
	local Nav = ns.Nav
	local token = {}
	running[owner] = token
	if not (Nav and Nav.EstimateKnown and Nav.EstimateTravel and ns.TravelCost) then
		return done(pass())
	end
	local kept = { costs = {}, queue = {}, queued = {} }
	local passes = 0
	local function step()
		if running[owner] ~= token then return end
		if #kept.queue > 0 then
			planQueued(kept)
			return ns.After(0, step)
		end
		passes = passes + 1
		local planning = passes < Spread.MAX_PASSES
		-- The first pass only finds what is to plan (the plans the Nav cache holds it answers): its frame holds the
		-- pass itself, and every plan after it has a frame of its own.
		local out = pack(withKept(kept, planning, passes == 1 and 0 or Spread.PER_FRAME, pass))
		if planning and not out[1] then return ns.After(0, step) end
		running[owner] = nil
		finish(kept, done, unpack(out, 1, out.n))
	end
	step()
end

-- Whether a run for `owner` is under way (tests).
function Spread.Busy(owner)
	return running[owner] ~= nil
end
