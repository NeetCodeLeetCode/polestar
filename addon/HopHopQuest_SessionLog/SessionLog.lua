-- HopHopQuest Session Log (fork; switch fork.sessionLog, off by default, and it needs fork.routingReport). It keeps a
-- whole play session for the offline tools: a timeline of every arrow, guide and step change, each Next stop card,
-- level, quest, death, zone, flight and mark, and the full routing report (UI/RoutingReport.lua) at times that matter.
-- HopHopQuest loads this folder on demand when the switch is on (UI/RoutingReportSession.lua).
--
-- The game gives addons no files but their saved variables, and HopHopQuest's own file holds the names of the account's
-- characters. So this folder has a saved file of its own, which holds only what the routing report holds: race,
-- class, level, zones, ids and HopHopQuest's own words. Every line goes through RR.Scrub before it is kept. The game writes
-- the file, WTF\Account\<account>\SavedVariables\HopHopQuest_SessionLog.lua, when the player logs out or types /reload.
--
--   HopHopQuestSessionLogDB = { format = 1, sessions = { session, ... } }   oldest session first
--   session = { started, ended?, build, version, who, level, bytes, events = { line, ... },
--               snapshots = { { at, clock, why, ms, text }, ... }, dropped = { events, snapshots } }
--   line = "<time()>\t<HH:MM:SS>\t<kind>\t<text>"   kind: arrow, guide, step, nextstop, level, quest, died, zone,
--          flight, mark, snapshot, session, player, quest, addon
--   An arrow, guide or step line's text is the change line of the routing report without its time
--   (RR.ArrowChangeText, RR.GuideChangeText, RR.StepChangeText), so tools/lib/session-log.js reads it with the
--   routing report's own reader.
--
-- When a snapshot is taken:
--   every SNAPSHOT_EVERY seconds; on a guide change, a Next stop card, a level, a death, and when the arrow turns
--   back to a target it left less than FLIP_SECS ago (at most one each SNAPSHOT_GAP seconds; a request in the gap
--   waits for its end); right away on /hophopquest mark (at most one each MARK_GAP seconds); and at logout or /reload.
--   Never in combat: a snapshot asked for in combat waits for its end. Each snapshot's cost goes to the Planner cost
--   rows (Course.Stats, "session log snapshot") and to its own `ms`.
--
-- Caps: MAX_EVENTS lines and MAX_SNAPSHOTS snapshots in a session (the oldest go first; the first snapshot stays),
-- MAX_SESSIONS sessions, and MAX_BYTES for the whole file (the oldest sessions go first). A /reload within
-- CONTINUE_SECS by the same race, class and level or higher goes on with the same session.
--
--   SessionLog.Start()          begin a session, or go on with the last one (HopHopQuest calls it when the switch turns on)
--   SessionLog.On() -> bool      both switches are on and the saved table is there
--   SessionLog.Event(kind, text) one timeline line
--   SessionLog.Ask(why)          a snapshot soon (see above)
--   SessionLog.Snapshot(why, spread)  a snapshot now (not in combat), spread: one stage of the report a frame -> the snapshot or nil
--   SessionLog.Mark(note)        /hophopquest mark: a mark line and a snapshot
--   SessionLog.Current() -> session | nil
--   SessionLog.Bytes() -> n      what the whole file holds, counted by its strings

local ADDON = ...
local P = HopHopQuest
local RR = P and P.UI and P.UI.RoutingReport
if not RR then return end

local type, tostring, ipairs, floor, remove, concat = type, tostring, ipairs, math.floor, table.remove, table.concat

local SL = {}
P.SessionLog = SL

SL.FORMAT = 1
SL.SNAPSHOT_EVERY = 600
SL.SNAPSHOT_GAP = 120
SL.MARK_GAP = 10
SL.FLIP_SECS = 120
SL.CONTINUE_SECS = 300
SL.MAX_EVENTS = 12000
SL.MAX_SNAPSHOTS = 100
SL.MAX_SESSIONS = 6
SL.MAX_BYTES = 10 * 1024 * 1024
SL.LINE_MAX = 1000
SL.NAMES_SECS = 60

local db, session
local lastSnap, waiting, ticking = nil, nil, false
local names, namesAt

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or 0 end
local function clock() return date and date("%H:%M:%S") or "00:00:00" end

function SL.On()
	local F = P.Fork
	return type(db) == "table" and (F == nil or (F.On("sessionLog") and F.On("routingReport")))
end

function SL.Current() return SL.On() and session or nil end

---------------------------------------------------------------------------
-- Keeping names out and the size down
---------------------------------------------------------------------------

-- RR.Names reads the party and the raid: refreshed once a minute and when the group changes, not for each line.
local function scrub(text)
	if not names or not namesAt or now() - namesAt >= SL.NAMES_SECS then names, namesAt = RR.Names(), now() end
	return RR.Scrub(text, names)
end

local function sessionBytes(s)
	local n = 0
	for _, line in ipairs(s.events or {}) do n = n + #line end
	for _, snap in ipairs(s.snapshots or {}) do n = n + #(snap.text or "") + #(snap.why or "") end
	return n
end

function SL.Bytes()
	local n = 0
	for _, s in ipairs(type(db) == "table" and db.sessions or {}) do n = n + (s.bytes or sessionBytes(s)) end
	return n
end

-- Drops `count` entries of a list (a tenth of it when nil), oldest first, from `first` on: one move for many lines.
-- -> how many went
local function dropOldest(list, first, count)
	local n = #list
	local k = math.min(count or math.max(1, floor((n - first + 1) / 10)), n - first + 1)
	if k <= 0 then return 0 end
	for i = first, n - k do list[i] = list[i + k] end
	for i = n, n - k + 1, -1 do list[i] = nil end
	return k
end

-- The caps: old sessions go first, then the current session's oldest snapshots (the first stays) and lines.
local function trim()
	local sessions = db.sessions
	while #sessions > SL.MAX_SESSIONS or (#sessions > 1 and SL.Bytes() > SL.MAX_BYTES) do
		if sessions[1] == session then break end
		remove(sessions, 1)
	end
	local s = session
	if not s then return end
	if #s.events > SL.MAX_EVENTS then
		s.dropped.events = s.dropped.events + dropOldest(s.events, 1, #s.events - SL.MAX_EVENTS + floor(SL.MAX_EVENTS / 10))
	end
	if #s.snapshots > SL.MAX_SNAPSHOTS then
		s.dropped.snapshots = s.dropped.snapshots + dropOldest(s.snapshots, 2, #s.snapshots - SL.MAX_SNAPSHOTS)
	end
	s.bytes = sessionBytes(s)
	while SL.Bytes() > SL.MAX_BYTES and (#s.snapshots > 2 or #s.events > 100) do
		if #s.snapshots > 2 then
			s.dropped.snapshots = s.dropped.snapshots + dropOldest(s.snapshots, 2, 1)
		else
			s.dropped.events = s.dropped.events + dropOldest(s.events, 1)
		end
		s.bytes = sessionBytes(s)
	end
end

---------------------------------------------------------------------------
-- The timeline
---------------------------------------------------------------------------

function SL.Event(kind, text)
	if not (SL.On() and session) then return end
	text = scrub(tostring(text or "")):gsub("[\t\r\n]+", " ")
	if #text > SL.LINE_MAX then text = text:sub(1, SL.LINE_MAX - 3) .. "..." end
	local line = ("%d\t%s\t%s\t%s"):format(wall(), clock(), kind, text)
	session.events[#session.events + 1] = line
	session.bytes = (session.bytes or 0) + #line
	if #session.events > SL.MAX_EVENTS or SL.Bytes() > SL.MAX_BYTES then trim() end
end

---------------------------------------------------------------------------
-- Snapshots
---------------------------------------------------------------------------

local function stats() return P.Course and P.Course.Stats end

-- Keeps the text of a snapshot taken in `ms` milliseconds: the lines are scrubbed already. -> the snapshot
local function keep(why, text, ms)
	lastSnap = now()
	why = scrub(tostring(why or "no reason"))
	local snap = { at = wall(), clock = clock(), why = why, ms = floor(ms * 10 + 0.5) / 10, text = text }
	session.snapshots[#session.snapshots + 1] = snap
	session.bytes = (session.bytes or 0) + #text + #(why or "")
	SL.Event("snapshot", ("%d · %s · %s ms · %d KB"):format(#session.snapshots + session.dropped.snapshots, tostring(why), tostring(snap.ms), floor(#text / 1024 + 0.5)))
	trim()
	return snap
end

local function clockMs() return debugprofilestop and debugprofilestop() or 0 end

-- Times fn for the Planner cost rows. -> ms
local function timeOf(fn, ...)
	local S = stats()
	local timed = S and S.Begin and S.Begin()
	local t0 = clockMs()
	local r1, r2 = fn(...)
	local ms = clockMs() - t0
	if timed then S.End("session log snapshot", timed) end
	return ms, r1, r2
end

local building = false

-- A snapshot now, or with `spread` one stage of the report a frame (the timed and event-driven ones: the whole report
-- cost 24 ms in one frame, the report of 2026-12-06; a mark and the logout take it at once, as they must) and then
-- nil is returned. Not in combat. -> the snapshot (not spread) or nil
function SL.Snapshot(why, spread)
	if not (SL.On() and session) then return nil end
	if InCombatLockdown and InCombatLockdown() then
		waiting = waiting or why
		return nil
	end
	if spread then
		if building then return nil end
		building = true
		local total = 0
		local function around(fn)
			local ms = timeOf(fn)
			total = total + ms
		end
		local function finish(lines, err)
			building = false
			if not (SL.On() and session) then return end
			if not lines then
				SL.Event("snapshot", "failed: " .. tostring(err))
				return
			end
			if InCombatLockdown and InCombatLockdown() then
				waiting = waiting or why
				return
			end
			local ms, text = timeOf(function() return RR.Scrub(table.concat(lines, "\n")) end)
			keep(why, text, total + ms)
		end
		RR.LinesSpread(function(lines, err) P.After(0, function() finish(lines, err) end) end, around)
		return nil
	end
	local ms, ok, text = timeOf(pcall, RR.Text)
	if not ok then
		SL.Event("snapshot", "failed: " .. tostring(text))
		return nil
	end
	return keep(why, text, ms)
end

-- A snapshot soon: now when the last one is older than the gap, else one at the gap's end for all asks in it.
function SL.Ask(why)
	if not (SL.On() and session) then return end
	local since = lastSnap and now() - lastSnap or math.huge
	if since >= SL.SNAPSHOT_GAP and not (InCombatLockdown and InCombatLockdown()) then
		SL.Snapshot(why, true)
		return
	end
	if waiting then return end
	waiting = why
	if not (InCombatLockdown and InCombatLockdown()) then
		P.After(SL.SNAPSHOT_GAP - since, function()
			local w = waiting
			waiting = nil
			if w then SL.Snapshot(w, true) end
		end)
	end
end

function SL.Mark(note)
	if not (SL.On() and session) then
		P.Print("The session log is off. Turn on Session log on the My features page first.")
		return
	end
	note = (note and note ~= "") and note or "no note"
	SL.Event("mark", note)
	if lastSnap and now() - lastSnap < SL.MARK_GAP then
		P.Print("Marked. The snapshot from a moment ago holds it.")
		return
	end
	if SL.Snapshot("you marked this moment: " .. note) then
		P.Print("Marked. The session log keeps this moment with a routing report.")
	else
		P.Print("Marked. The routing report follows when the fight ends.")
	end
end

---------------------------------------------------------------------------
-- Sessions
---------------------------------------------------------------------------

local function stamp()
	local A = C_AddOns or {}
	local get = A.GetAddOnMetadata or GetAddOnMetadata
	local v = get and get("HopHopQuest", "X-Build")
	local version = get and get("HopHopQuest", "Version")
	return type(v) == "string" and v ~= "" and (v:gsub("[^%w%.%-_+]", "")) or "unknown", type(version) == "string" and version or "unknown"
end

-- Race and class, the words the routing report uses; never a name.
local function who()
	local race = UnitRace and UnitRace("player")
	local class = UnitClass and UnitClass("player")
	return ("%s %s"):format(tostring(race or "?"), tostring(class or "?")), UnitLevel and UnitLevel("player") or 0
end

-- The timed snapshot. The chain stops while the switch is off; Start begins it again.
local function tick()
	if not (SL.On() and session) then
		ticking = false
		return
	end
	local since = lastSnap and now() - lastSnap or math.huge
	if since >= SL.SNAPSHOT_GAP then SL.Snapshot("every " .. floor(SL.SNAPSHOT_EVERY / 60) .. " minutes", true) end
	P.After(SL.SNAPSHOT_EVERY, tick)
end

function SL.Start()
	local Old = HopHopQuest and HopHopQuest.OldName
	if Old then Old.Adopt("HopHopQuestSessionLogDB", nil, true) end
	if type(HopHopQuestSessionLogDB) ~= "table" or HopHopQuestSessionLogDB.format ~= SL.FORMAT then
		HopHopQuestSessionLogDB = { format = SL.FORMAT, sessions = {} }
	end
	db = HopHopQuestSessionLogDB
	if not SL.On() then return end
	local build, version = stamp()
	local race, level = who()
	local last = db.sessions[#db.sessions]
	if session and last == session then
		SL.Event("session", "the switch went on again")
	elseif last and last.ended and wall() - last.ended <= SL.CONTINUE_SECS and last.build == build and last.who == race and level >= (last.level or 0) then
		session = last
		session.ended = nil
		session.level = level
		SL.Event("session", "the game reloaded; the session goes on")
	else
		session = { started = wall(), build = build, version = version, who = race, level = level, bytes = 0,
			events = {}, snapshots = {}, dropped = { events = 0, snapshots = 0 } }
		db.sessions[#db.sessions + 1] = session
		SL.Event("session", ("started · build %s · HopHopQuest %s · %s · level %d"):format(build, version, race, level))
		-- What Core/AddonLog.lua noted at the login, before this session began: one line each.
		local AL = P.AddonLog
		for _, st in ipairs(AL and AL.States() or {}) do SL.Event("addon", RR.AddonEntryText(st) .. " (noted before the log began)") end
	end
	trim()
	-- The first report once the guide has placed itself after the login.
	if not ticking then
		ticking = true
		P.After(10, tick)
	end
end

---------------------------------------------------------------------------
-- What goes on the timeline
---------------------------------------------------------------------------

-- The arrow turned back to a target it left less than FLIP_SECS ago: A, B, A.
local function flipped(entries)
	local n = #entries
	if n < 3 then return false end
	local a, b, c = entries[n - 2], entries[n - 1], entries[n]
	return a.source ~= "none" and b.source ~= "none" and a.key == c.key and a.key ~= b.key and (c.at or 0) - (a.at or 0) <= SL.FLIP_SECS
end

local function placeName(look)
	local r = look and look.ranking
	local top = r and r.top
	local p = top and top.place
	return p and tostring(p.name) or "no place"
end

P.On("ROUTING_LOGGED", function(kind, e)
	if not (SL.On() and session) or type(e) ~= "table" then return end
	if kind == "arrow" then
		SL.Event("arrow", RR.ArrowChangeText(e))
		local AL = P.Nav and P.Nav.ArrowLog
		if AL and flipped(AL.Entries()) then SL.Ask("the arrow turned back to a target it just left") end
	elseif kind == "guide" then
		SL.Event("guide", RR.GuideChangeText(e))
		SL.Ask("the guide changed")
	elseif kind == "step" then
		SL.Event("step", RR.StepChangeText(e))
	elseif kind == "quest" then
		-- Accept, hand-in, abandon and progress, each with who and the guide's verdict (Core/QuestTimeline.lua).
		SL.Event("quest", RR.QuestEntryText(e))
	elseif kind == "player" then
		SL.Event("player", RR.PlayerActionText(e))
	elseif kind == "addon" then
		-- How HopHopQuest meets another addon, and a call or hook that failed with one (Core/AddonLog.lua).
		SL.Event("addon", RR.AddonEntryText(e))
	elseif kind == "nextstop" then
		SL.Event("nextstop", ("card shown · %s · %s"):format(placeName(e), tostring(e.why or "")))
		SL.Ask("the Next stop card showed")
	end
end)

local onTaxi = false
local EVENTS = {
	PLAYER_LEVEL_UP = function(level)
		SL.Event("level", "level " .. tostring(level))
		SL.Ask("level up")
	end,
	PLAYER_DEAD = function()
		SL.Event("died", "died")
		SL.Ask("death")
	end,
	ZONE_CHANGED_NEW_AREA = function()
		local M = C_Map
		local map = M and M.GetBestMapForUnit and M.GetBestMapForUnit("player")
		local info = map and M.GetMapInfo and M.GetMapInfo(map)
		SL.Event("zone", ("%s (map %s)"):format(tostring(info and info.name or "?"), tostring(map)))
	end,
	PLAYER_CONTROL_LOST = function()
		if UnitOnTaxi and UnitOnTaxi("player") then
			onTaxi = true
			SL.Event("flight", "flight started")
		end
	end,
	PLAYER_CONTROL_GAINED = function()
		if onTaxi then
			onTaxi = false
			SL.Event("flight", "landed")
		end
	end,
	PLAYER_REGEN_ENABLED = function()
		local w = waiting
		if w then
			waiting = nil
			SL.Ask(w)
		end
	end,
	GROUP_ROSTER_UPDATE = function() namesAt = nil end,
	-- The last word before the game writes the file.
	PLAYER_LOGOUT = function()
		if not (SL.On() and session) then return end
		local w = waiting
		waiting = nil
		SL.Snapshot("logout or reload" .. (w and (" (and " .. w .. ")") or ""))
		session.ended = wall()
	end,
}

for event, fn in pairs(EVENTS) do
	P.RegisterEvent(event, function(_, ...) fn(...) end)
end

P.RegisterCommand("mark", function(rest) SL.Mark(rest) end, "Note this moment in the session log, with a routing report: /hophopquest mark <what you saw>")

-- The saved table is there once the game has read the file: right after this folder's files ran.
local function loaded(_, name)
	if name ~= ADDON then return end
	P.UnregisterEvent("ADDON_LOADED", loaded)
	SL.Start()
end
P.RegisterEvent("ADDON_LOADED", loaded)
