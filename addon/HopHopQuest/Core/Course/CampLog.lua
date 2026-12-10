-- The camp pick's notes for the routing report: each time the camp weight (Spots.campYards, Core/Engine.lua) sends the
-- arrow to a camp other than the nearest fresh one, one note says which camp, how many spawns it holds, the nearest
-- camp passed over, and the seconds the camp model expects at each. When the player reaches the camp the note starts a
-- clock; when the arrow leaves the camp or the report reads it, the note says the seconds a kill took there, how many
-- mobs the player targeted that another player had tapped, and whether the camp release left it for no progress.
-- So play shows whether the denser camp paid off, or was crowded. Switch fork.campPick off: no camp weight, no notes;
-- the routing report's switch off: no notes.
--
--   CampLog.Pick(goal, note, now)   the arrow took note.spot over note.near (one open note a goal; the last one closes)
--   CampLog.At(goal, now)           the player is at the goal's picked camp: the clock starts once
--   CampLog.Leave(goal, now, why, left)   the arrow left the camp (why: "moved", "no progress"; left: units still open)
--   CampLog.Entries(unitsOf, now)   newest first, each with its measured numbers so far (unitsOf(goal): units open now)

local ADDON, ns = ...
ns.Course = ns.Course or {}

local CampLog = {}
ns.Course.CampLog = CampLog

local KEEP = 12 -- notes kept
local list = {} -- newest first
local open = setmetatable({}, { __mode = "k" }) -- goal -> its open note

function CampLog.Pick(goal, note, now)
	CampLog.Leave(goal, now, "moved")
	-- The routing report is the only reader: with its switch off nothing records.
	local GL = ns.GuideLog
	if GL and GL.On and not GL.On() then return end
	note.at, note.tapped = now, 0
	table.insert(list, 1, note)
	list[KEEP + 1] = nil
	open[goal] = note
end

function CampLog.At(goal, now)
	local n = open[goal]
	if n and not n.arrived then n.arrived = now end
end

function CampLog.Leave(goal, now, why, left)
	local n = open[goal]
	if not n then return end
	n.left, n.why, n.unitsLeft = now, why, left
	open[goal] = nil
end

-- A target another player tapped, while a note's clock runs at its camp: a sign of a crowded camp.
function CampLog.Tapped()
	for _, n in pairs(open) do
		if n.arrived and not n.left then n.tapped = n.tapped + 1 end
	end
end

-- The notes with what play measured: secsHere (from reaching the camp to leaving it, or to now), kills (units done
-- there), perKill (secsHere a kill, nil before the first). Open notes read their goal's units through unitsOf.
function CampLog.Entries(unitsOf, now)
	local live = {}
	for goal, n in pairs(open) do live[n] = goal end
	local out = {}
	for i, n in ipairs(list) do
		local goal = live[n]
		local left = n.unitsLeft
		if left == nil and goal and unitsOf then left = unitsOf(goal) end
		local kills = left and math.max(0, n.units - left) or nil
		local secs = n.arrived and ((n.left or now) - n.arrived) or nil
		out[i] = setmetatable({ secsHere = secs, kills = kills, perKill = secs and kills and kills > 0 and secs / kills or nil,
			open = goal ~= nil }, { __index = n })
	end
	return out
end

function CampLog.Clear()
	for i = #list, 1, -1 do list[i] = nil end
	for g in pairs(open) do open[g] = nil end
end

if ns.RegisterEvent then
	ns.RegisterEvent("PLAYER_TARGET_CHANGED", function()
		if not next(open) then return end
		if UnitIsTapDenied and UnitExists and UnitExists("target") and not (UnitIsPlayer and UnitIsPlayer("target"))
			and UnitIsTapDenied("target") then
			CampLog.Tapped()
		end
	end)
end
