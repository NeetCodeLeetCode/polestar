-- Land speed (fork, switch fork.landSpeed): the speed the player keeps on land, for the travel planner's walks
-- (Nav/Travel.lua hands it to Nav.PlanRoute as p.land). Every SAMPLE seconds while the player moves on land (not on
-- a taxi, not swimming, not a ghost), it reads the run speed the client gives (Compat.GetRunSpeed). That speed has
-- cat form and Feline Swiftness, travel form, an aspect, a mount and boots in it. The median of the last KEEP
-- readings is the speed kept on land, so a short dash or a slow spell does not move it. A speed held for the last
-- STREAK readings in a row (16 s of moving: a druid who shifted to cat form, a rider who mounted or got off) is the
-- speed kept at once: the median alone takes minutes to follow a change of form. The run speed, its plain figure and
-- its top are the travel planner's (Nav/Travel.lua: Travel.RunSpeed, RUN_SPEED, MAX_SPEED).
--
-- The walking engine's measured walks keep to land (water blocks them, Nav/Walk.lua), so they take that speed in full.
-- Straight lines and learned paths can cross water, so they take at most STRAIGHT_MAX times the plain run speed. That
-- keeps most of the planner's own guard: a mount's speed must not make a swim across a sea look faster than the boat.
-- While HopHopQuest is hidden it takes no readings.
--
--   LandSpeed.Get() -> yd/s | nil                 the speed kept on land; nil: switch off, or under MIN readings yet
--   LandSpeed.Speeds() -> { walk, straight } | nil the plan's speeds (yd/s); nil: every walk at the plain run speed
--   LandSpeed.State() -> { on, samples, need, land, run, walk, straight, streak, streakSpeed, faster }   for the routing report
--   LandSpeed.Sample()                            one reading (the ticker's; tests call it)
--   LandSpeed.Clear()                             forget the readings

local ADDON, ns = ...
local Nav = ns.Nav
local type, sort = type, table.sort

local LandSpeed = {}
Nav.LandSpeed = LandSpeed
local Travel = Nav.travel

LandSpeed.RUN = Travel.RUN_SPEED -- yd/s: the plain run speed (Nav/Travel.lua loads first)
LandSpeed.STRAIGHT_MAX = 1.4 -- straight lines and learned paths: at most 40% faster than a plain run
LandSpeed.SAMPLE, LandSpeed.KEEP, LandSpeed.MIN = 2, 90, 15 -- a reading every 2 s; the last 3 min of moving; 30 s first
LandSpeed.MOVED = 3 -- yards between two readings that count as moving
LandSpeed.FASTER = 0.2 -- yd/s over the plain run speed before the plan counts it
LandSpeed.STREAK = 8 -- readings in a row at one speed that replace the median

local readings, count, head = {}, 0, 0 -- a ring of the last KEEP readings
local sorted, land = {}, nil -- the median, worked out once per reading
local speeds = { walk = LandSpeed.RUN, straight = LandSpeed.RUN }
local lastC, lastX, lastY
local streakV, streakN = 0, 0 -- the speed of the latest readings and how many in a row held it

local function on()
	return ns.Fork ~= nil and ns.Fork.On("landSpeed")
end

local function median()
	for i = 1, count do sorted[i] = readings[i] end
	for i = count + 1, #sorted do sorted[i] = nil end
	sort(sorted)
	if count % 2 == 1 then return sorted[(count + 1) / 2] end
	return (sorted[count / 2] + sorted[count / 2 + 1]) / 2
end

function LandSpeed.Sample()
	if not on() then return end
	local C = ns.Compat
	local c, x, y
	if C and C.GetPlayerWorldPosition then c, x, y = C.GetPlayerWorldPosition() end
	local pc, px, py = lastC, lastX, lastY
	lastC, lastX, lastY = c, x, y
	if not (c and pc == c and type(x) == "number" and type(px) == "number") then return end
	local dx, dy = x - px, y - py
	if dx * dx + dy * dy < LandSpeed.MOVED * LandSpeed.MOVED then return end
	if (C.IsOnTaxi and C.IsOnTaxi()) or (C.IsSwimming and C.IsSwimming()) then return end
	if UnitIsGhost and UnitIsGhost("player") then return end
	local run = Travel.RunSpeed() -- the client's run speed, at most the planner's top; a plain run while unknown
	if run < LandSpeed.RUN then run = LandSpeed.RUN end
	head = head % LandSpeed.KEEP + 1
	readings[head] = run
	if count < LandSpeed.KEEP then count = count + 1 end
	if run - streakV < 0.05 and streakV - run < 0.05 then streakN = streakN + 1 else streakV, streakN = run, 1 end
	land = count >= LandSpeed.MIN and (streakN >= LandSpeed.STREAK and streakV or median()) or nil
end

function LandSpeed.Get()
	if not on() then return nil end
	return land
end

function LandSpeed.Speeds()
	local s = LandSpeed.Get()
	if not s or s < LandSpeed.RUN + LandSpeed.FASTER then return nil end
	local cap = LandSpeed.RUN * LandSpeed.STRAIGHT_MAX
	speeds.walk, speeds.straight = s, s < cap and s or cap
	return speeds
end

function LandSpeed.State()
	local s = LandSpeed.Speeds()
	local C = ns.Compat
	local faster = 0
	for i = 1, count do
		if readings[i] >= LandSpeed.RUN + LandSpeed.FASTER then faster = faster + 1 end
	end
	return {
		on = on(), samples = count, need = LandSpeed.MIN, land = land,
		streak = streakN, streakSpeed = streakV, faster = faster,
		run = C and C.GetRunSpeed and C.GetRunSpeed() or nil,
		walk = s and s.walk or LandSpeed.RUN, straight = s and s.straight or LandSpeed.RUN,
	}
end

function LandSpeed.Clear()
	for i = 1, count do readings[i] = nil end
	count, head, land = 0, 0, nil
	streakV, streakN = 0, 0
	lastC, lastX, lastY = nil, nil, nil
end

-- The readings tick while HopHopQuest shows; hidden, nothing of it ticks (the speed kept so far stays for the planner).
local ticker
local function tick()
	local want = not (ns.Hidden and ns.Hidden()) and C_Timer ~= nil and C_Timer.NewTicker ~= nil
	if want and not ticker then
		ticker = ns.NewTicker(LandSpeed.SAMPLE, LandSpeed.Sample)
	elseif not want and ticker then
		ticker:Cancel()
		ticker, lastC, lastX, lastY = nil, nil, nil, nil
	end
end
ns.OnLogin(tick)
ns.On("HOPHOPQUEST_HIDDEN", tick)
