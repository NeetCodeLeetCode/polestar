-- What the routing polls cost, kept cheap enough to leave on (fork; follows the switch fork.routingReport). One row per
-- named job: how many times it ran, the milliseconds it took in all, the longest run, the last, and how many runs took
-- more than SLOW, and when the longest happened (`maxAt`, GetTime). A row of plain counts (a poll that was skipped, an answer taken from the last solve) has no time.
-- The routing report's "Planner cost" section reads the rows (UI/RoutingReportCost.lua).
--
--   Stats.Begin() -> t0 | nil         start a timing; nil when the switch is off (End then does nothing)
--   Stats.End(name, t0)               stop it: one run of `name`
--   Stats.Count(name, k)              k more events (default 1) of `name`, no time
--   Stats.Rows() -> { { name, n, total, max, maxAt, last, slow, timed }, ... }   sorted by name; a copy, for the report
--   Stats.Clear()                     the numbers go back to zero (Clear routing report)
--   Stats.Now() -> ms                 the clock the rows use (debugprofilestop; 0 where the client has none)
--
-- A timing is two clock reads and a few additions: no table, no string. The rows are made on first use and reused.

local ADDON, ns = ...
local Course = ns.Course
local sort, ipairs, pairs = table.sort, ipairs, pairs

local Stats = {}
Course.Stats = Stats

Stats.SLOW = 4 -- ms: a run over this is slow (a frame at 60 per second is about 16)

local rows, names = {}, {}
local on = true

local function clock()
	return debugprofilestop and debugprofilestop() or 0
end
Stats.Now = clock

-- The switch is read when it changes, not at each call.
local function refresh()
	on = ns.Fork == nil or ns.Fork.On("routingReport")
end
ns.OnLogin(refresh)
ns.On("SETTING_CHANGED", function(path)
	if path == nil or path == "" or path == "fork" or path == "fork.routingReport" then refresh() end
end)

local function row(name)
	local r = rows[name]
	if not r then
		r = { name = name, n = 0, total = 0, max = 0, last = 0, slow = 0, timed = false }
		rows[name] = r
		names[#names + 1] = name
	end
	return r
end

function Stats.Begin()
	if not on then return nil end
	return clock()
end

function Stats.End(name, t0)
	if not t0 then return end
	local d = clock() - t0
	local r = rows[name] or row(name)
	r.n, r.total, r.last, r.timed = r.n + 1, r.total + d, d, true
	if d > r.max then r.max, r.maxAt = d, GetTime and GetTime() or nil end
	if d > Stats.SLOW then r.slow = r.slow + 1 end
end

function Stats.Count(name, k)
	if not on then return end
	local r = rows[name] or row(name)
	r.n = r.n + (k or 1)
end

function Stats.Rows()
	sort(names)
	local out = {}
	for i, name in ipairs(names) do
		local r = rows[name]
		out[i] = { name = name, n = r.n, total = r.total, max = r.max, maxAt = r.maxAt, last = r.last, slow = r.slow, timed = r.timed }
	end
	return out
end

function Stats.Clear()
	for _, r in pairs(rows) do
		r.n, r.total, r.max, r.maxAt, r.last, r.slow = 0, 0, 0, nil, 0, 0
	end
end
