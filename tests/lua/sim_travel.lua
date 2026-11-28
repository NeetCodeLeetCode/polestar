-- Flights, boats, zeppelins and the Hearthstone for the simulated arrow player (tests/lua/arrow_player.lua), from the
-- shipped travel data (addon/Polestar/Nav/TravelData.lua) read as data only: the travel planner is not loaded. The
-- costs are Forge's time model (docs/forge/model.md): a flight is its path's yards at 30 yards a second plus 20
-- seconds, a boat or zeppelin its ride plus its wait, a Hearthstone 10 seconds plus the loading screen.
--
--   SIM_TRAVEL.load(path)                     -> true when the data was read
--   SIM_TRAVEL.zones()                        -> { [uiMapID] = frame } of the maps the era frames do not hold
--   SIM_TRAVEL.flight(c, a, b, node, faction) -> yards, landing { c, wx, wy, map, x, y } (nil: no path)
--   SIM_TRAVEL.inn(name)                      -> { c, wx, wy, map, x, y, f } of the inn a name names, or nil
--   SIM_TRAVEL.crossing(c, a, b, toC, faction) -> seconds, landing { c, wx, wy, map, x, y, f }: the boat, zeppelin or
--                                               airship that leaves within NEAR yards of (c, a, b) for continent toC
--   SIM_TRAVEL.plan(p)                        -> the best way of a leg, as the travel planner leads (below)
SIM_TRAVEL = SIM_TRAVEL or {}
local T = SIM_TRAVEL

T.FLIGHT_SPEED, T.FLIGHT_OVERHEAD = 30, 20
T.HEARTH_CAST, T.LOADING = 10, 5
T.NEAR = 300 -- yards: how far a dock or a flight master may be from the player who takes it
-- The travel planner's rules (addon/Polestar/Nav/Travel.lua): straight lines are walked WALK_DETOUR times longer; the
-- Hearthstone is taken when the way without it takes HEARTH_MIN_TRIP or more and it saves HEARTH_MARGIN or more after
-- its HEARTH_SECONDS (a cooldown still running counts with its wait). Flights are tried on legs of FLY_MIN yards or
-- more, from the FLY_PICK known flight masters nearest each end (Forge's model, docs/forge/model.md).
T.WALK_DETOUR, T.HEARTH_SECONDS, T.HEARTH_MARGIN, T.HEARTH_MIN_TRIP = 1.25, 15, 120, 180
T.FLY_MIN, T.FLY_PICK = 400, 3

local data, nodes, edges, inns

local function hypot(a, b) return (a * a + b * b) ^ 0.5 end

function T.load(path)
	if data ~= nil then return data ~= false end
	data = false
	local chunk = path and loadfile(path)
	if not chunk then return false end
	-- Every Nav.Register* call of the file is kept by its name (RegisterTravelData, RegisterCrossings, ...).
	local calls = {}
	local nav = setmetatable({}, { __index = function(_, k) return function(t) calls[k] = t end end })
	pcall(chunk, "Polestar", { Nav = nav })
	local got = calls.RegisterTravelData
	if type(got) ~= "table" then return false end
	got.zones = calls.RegisterCrossings and calls.RegisterCrossings.zones
	data, nodes, edges, inns = got, {}, {}, {}
	for _, n in ipairs(got.taxi or {}) do
		nodes[n[1]] = { id = n[1], c = n[2], wx = n[3], wy = n[4], map = n[5], x = n[6], y = n[7], mask = n[8] }
	end
	local f = got.flights or {}
	for i = 1, #f - 2, 3 do
		local from, to, yd = f[i], f[i + 1], f[i + 2]
		edges[from] = edges[from] or {}
		edges[from][#edges[from] + 1] = { to, yd }
	end
	for _, inn in ipairs(got.inns or {}) do
		for _, name in ipairs(inn.names or {}) do inns[name] = inn end
		if inn.area then inns["area:" .. inn.area] = inn end
	end
	return true
end

function T.zones()
	return data and data.zones or {}
end

local function serves(n, faction)
	local bit = faction == "Horde" and 2 or 1
	return n.mask == nil or n.mask == 3 or n.mask == bit
end

-- The flight master nearest (c, a, b) that serves the faction, within NEAR yards.
local function nearestNode(c, a, b, faction)
	local best, bd
	for _, n in pairs(nodes or {}) do
		if n.c == c and serves(n, faction) then
			local d = hypot(n.wx - a, n.wy - b)
			if not bd or d < bd then best, bd = n, d end
		end
	end
	if best and bd <= T.NEAR then return best end
	return nil
end

-- The shortest chain of flights from node `from` to node `to` (Dijkstra on the yards flown), through the nodes
-- `known` holds when it is given.
local function flown(from, to, faction, known)
	local dist, done = { [from] = 0 }, {}
	while true do
		local u, du
		for k, d in pairs(dist) do
			if not done[k] and (not du or d < du) then u, du = k, d end
		end
		if not u then return nil end
		if u == to then return du end
		done[u] = true
		for _, e in ipairs(edges[u] or {}) do
			local v = nodes[e[1]]
			if v and serves(v, faction) and not done[e[1]] and (not known or known[e[1]]) then
				local nd = du + e[2]
				if not dist[e[1]] or nd < dist[e[1]] then dist[e[1]] = nd end
			end
		end
	end
end

function T.flight(c, a, b, node, faction)
	if not data then return nil end
	local land = nodes[node]
	local from = nearestNode(c, a, b, faction)
	if not (land and from) then return nil end
	if from.id == land.id then return 0, land end
	local yd = flown(from.id, land.id, faction)
	if not yd then return nil end
	return yd, land
end

function T.inn(name, area)
	if not inns then return nil end
	return (area and inns["area:" .. area]) or (name and (inns[name] or inns[(name:gsub("^The ", ""))])) or nil
end

-- The inn nearest (c, a, b) within r yards, or nil.
function T.innNear(c, a, b, r)
	local best, bd
	for _, inn in ipairs(data and data.inns or {}) do
		if inn.c == c and inn.wx then
			local d = hypot(inn.wx - a, inn.wy - b)
			if d <= r and (not bd or d < bd) then best, bd = inn, d end
		end
	end
	return best
end

function T.node(id)
	return nodes and nodes[id]
end

-- The `n` known flight masters on continent c nearest (a, b).
local function nearestKnown(c, a, b, known, faction, n)
	local list = {}
	for id in pairs(known) do
		local v = nodes[id]
		if v and v.c == c and serves(v, faction) then list[#list + 1] = { v, hypot(v.wx - a, v.wy - b) } end
	end
	table.sort(list, function(x, y) return x[2] < y[2] end)
	local out = {}
	for i = 1, math.min(n, #list) do out[i] = list[i] end
	return out
end

-- p = { c, a, b (the player), tc, ta, tb (the leg's end), speed (yards a second on foot), known (flight nodes learned),
-- inn (the bound inn or nil), wait (seconds until the Hearthstone is ready), other (seconds of the way to another
-- continent without the Hearthstone), faction }. -> { mode = "walk" | "fly" | "hearth", secs, from, to, walk1 }
-- (fly: walk1 the seconds to the flight master `from`, then the flight to `to`, whose walk on is the player's own).
function T.plan(p)
	local function walk(a1, b1, a2, b2) return hypot(a2 - a1, b2 - b1) * T.WALK_DETOUR / p.speed end
	local best
	if p.c == p.tc then
		best = { mode = "walk", secs = walk(p.a, p.b, p.ta, p.tb) }
		if data and hypot(p.ta - p.a, p.tb - p.b) >= T.FLY_MIN then
			for _, A in ipairs(nearestKnown(p.c, p.a, p.b, p.known, p.faction, T.FLY_PICK)) do
				for _, B in ipairs(nearestKnown(p.tc, p.ta, p.tb, p.known, p.faction, T.FLY_PICK)) do
					if A[1] ~= B[1] then
						local yd = flown(A[1].id, B[1].id, p.faction, p.known)
						if yd then
							local w1 = A[2] * T.WALK_DETOUR / p.speed
							local secs = w1 + yd / T.FLIGHT_SPEED + T.FLIGHT_OVERHEAD + B[2] * T.WALK_DETOUR / p.speed
							if secs < best.secs then best = { mode = "fly", secs = secs, from = A[1], to = B[1], walk1 = w1, yd = yd } end
						end
					end
				end
			end
		end
	elseif p.other then
		best = { mode = "other", secs = p.other }
	end
	local inn = p.inn
	if best and inn and inn.c == p.tc and best.secs >= T.HEARTH_MIN_TRIP then
		local secs = (p.wait or 0) + T.HEARTH_SECONDS + walk(inn.wx, inn.wy, p.ta, p.tb)
		if best.secs - secs >= T.HEARTH_MARGIN then best = { mode = "hearth", secs = secs, wait = p.wait or 0 } end
	end
	return best
end

function T.crossing(c, a, b, toC, faction)
	if not data then return nil end
	local mask = faction == "Horde" and 2 or 1
	for _, tr in ipairs(data.transports or {}) do
		if tr.faction == 3 or tr.faction == mask then
			for _, dir in ipairs({ { tr.a, tr.b, tr.ab, tr.waitA }, { tr.b, tr.a, tr.ba, tr.waitB } }) do
				local from, to, ride, wait = dir[1], dir[2], dir[3], dir[4]
				if from[2] == c and to[2] == toC and hypot(from[3] - a, from[4] - b) <= T.NEAR then
					return (ride or 0) + (wait or 0), { c = to[2], wx = to[3], wy = to[4], map = to[5], x = to[6], y = to[7], f = to[8] }
				end
			end
		end
	end
	return nil
end
