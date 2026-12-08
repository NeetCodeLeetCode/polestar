-- The addon log (fork; switch fork.addonLog, on by default): what HopHopQuest did beside another addon, and what went wrong
-- with one. The one door every bridge, hook and clash check writes through, so a report or a session log shows in one
-- block which addons were there, how HopHopQuest met each, and every call or hook that failed.
--
-- A line is a STATE, not an event: "TomTom · waypoint · mirrors the target". A bridge calls Note each time it looks, and
-- the log writes a line only when the text for that addon and topic changed. A bridge may call it from a frame loop.
--
--   AddonLog.Note(addon, topic, text[, problem]) -> entry | nil
--       addon: the other addon's folder name ("TomTom", "Questie"); topic: a short word for the part ("waypoint");
--       text: the state in one plain sentence; problem: true for a fault or a failed call. nil when nothing changed.
--   AddonLog.Call(addon, topic, fn, ...) -> ok, results...
--       pcall of fn. A failure is noted as a problem (the error's first line) and never raised: the other addon's fault
--       must not stop HopHopQuest. Call it for every call into another addon's code that can fail.
--   AddonLog.Present(addon, present)    the answer of Compat.AddOnPresent, noted when it changes (Compat calls it)
--   AddonLog.Entries() -> { entry, ... }  oldest first, the last MAX lines
--       entry = { at (GetTime), wall (time()), addon, topic, text, problem, repeats }
--   AddonLog.States() -> { entry, ... }   the latest line of each addon and topic: problems first, then A to Z
--   AddonLog.Summary() -> { n, problems, addons }
--   AddonLog.Clear()
--
-- Each new line fires ROUTING_LOGGED("addon", entry): the session log (HopHopQuest_SessionLog) keeps it. A topic that
-- changes more than FLAP_MAX times in FLAP_SECS writes one line that says so, then only its state; that is the sign of a
-- fight between two addons. Addon folder names, ids and HopHopQuest's own words only: never a character name.

local ADDON, ns = ...
local type, tostring, pairs, ipairs, select = type, tostring, pairs, ipairs, select
local remove, sort = table.remove, table.sort

local AL = ns.AddonLog -- Core/Init.lua made the table with no-ops: this file fills it in

AL.MAX = 80 -- lines kept
AL.MAX_TOPICS = 60 -- addon and topic pairs kept
AL.FLAP_MAX = 6 -- changes of one topic in FLAP_SECS before its lines are held back
AL.FLAP_SECS = 60
AL.TEXT_MAX = 240

function AL.On() return ns.Fork == nil or ns.Fork.On("addonLog") end

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or nil end

local log, count = {}, 0
local states, topics = {}, 0 -- [addon .. "\t" .. topic] = state
local flaps = {} -- [key] = { first (GetTime), n, held }

local function first(text)
	text = tostring(text or ""):match("^[^\n]*") or ""
	if #text > AL.TEXT_MAX then text = text:sub(1, AL.TEXT_MAX - 3) .. "..." end
	return text
end

local function keep(entry)
	if count >= AL.MAX then
		remove(log, 1)
		count = count - 1
	end
	count = count + 1
	log[count] = entry
	ns.Fire("ROUTING_LOGGED", "addon", entry)
	return entry
end

-- A held-back topic writes one line when its changes start, and the state keeps the latest text.
local function flapping(key, state, t)
	local f = flaps[key]
	if not f or t - f.first > AL.FLAP_SECS then
		flaps[key] = { first = t, n = 1, held = 0 }
		return false
	end
	f.n = f.n + 1
	if f.n <= AL.FLAP_MAX then return false end
	f.held = f.held + 1
	return true, f.held == 1
end

function AL.Note(addon, topic, text, problem)
	if not AL.On() or type(addon) ~= "string" then return nil end
	topic = tostring(topic or "state")
	local key = addon .. "\t" .. topic
	local s = states[key]
	problem = problem and true or false
	-- The same words again (a bridge asks from a frame loop): one comparison, no new string.
	if s and s.raw == text and s.problem == problem then
		s.repeats = s.repeats + 1
		return nil
	end
	local raw = text
	text = first(text)
	if s and s.text == text and s.problem == problem then
		s.raw, s.repeats = raw, s.repeats + 1
		return nil
	end
	if not s then
		if topics >= AL.MAX_TOPICS then return nil end
		topics = topics + 1
	end
	local t = now()
	local entry = { at = t, wall = wall(), addon = addon, topic = topic, text = text, problem = problem, repeats = 1, raw = raw }
	states[key] = entry
	local held, firstHeld = flapping(key, entry, t)
	if held then
		if not firstHeld then return nil end
		entry = { at = t, wall = wall(), addon = addon, topic = topic, problem = true, repeats = 1,
			text = ("changes more than %d times in %d s; the lines are held back and the report shows the latest state"):format(AL.FLAP_MAX, AL.FLAP_SECS) }
	end
	return keep(entry)
end

-- pcall that notes a failure and gives the results on success.
local function result(addon, topic, ok, ...)
	if not ok then
		AL.Note(addon, topic, "call failed: " .. first((...)), true)
		return false
	end
	return true, ...
end

function AL.Call(addon, topic, fn, ...)
	if type(fn) ~= "function" then
		AL.Note(addon, topic, "call failed: no function there", true)
		return false
	end
	return result(addon, topic, pcall(fn, ...))
end

function AL.Present(addon, present)
	AL.Note(addon, "installed", present and "installed and enabled" or "not installed, or turned off")
end

function AL.Entries()
	local out = {}
	for i = 1, count do out[i] = log[i] end
	return out
end

function AL.States()
	local out = {}
	for _, s in pairs(states) do out[#out + 1] = s end
	sort(out, function(a, b)
		if a.problem ~= b.problem then return a.problem end
		if a.addon ~= b.addon then return a.addon:lower() < b.addon:lower() end
		return a.topic < b.topic
	end)
	return out
end

function AL.Summary()
	local s = { n = count, problems = 0, addons = 0 }
	local seen = {}
	for _, st in pairs(states) do
		if st.problem then s.problems = s.problems + 1 end
		if st.topic ~= "installed" and not seen[st.addon] then
			seen[st.addon] = true
			s.addons = s.addons + 1
		end
	end
	return s
end

function AL.Clear()
	for i = 1, count do log[i] = nil end
	count = 0
	for k in pairs(states) do states[k] = nil end
	for k in pairs(flaps) do flaps[k] = nil end
	topics = 0
end

---------------------------------------------------------------------------
-- A call the game blocked: the other addons' too
---------------------------------------------------------------------------

-- Taint is no Lua error. The game says which addon it blamed (ADDON_ACTION_BLOCKED, ADDON_ACTION_FORBIDDEN). HopHopQuest's own
-- go to the report's error lines (Core/Init.lua: ns.NoteBlocked); a call blamed on another addon shows here, so a report
-- tells a HopHopQuest fault from the other addon's. The same addon and function again is one state, not a new line.
local function onBlocked(_, addon, fn)
	if type(addon) ~= "string" then return end
	local ours = ns.OwnAddon and ns.OwnAddon(addon)
	AL.Note(addon, "blocked call", ("the game blocked %s%s"):format(tostring(fn or "?"), ours and " (ours)" or " (not ours)"), true)
end
ns.RegisterEvent("ADDON_ACTION_BLOCKED", onBlocked)
ns.RegisterEvent("ADDON_ACTION_FORBIDDEN", onBlocked)
