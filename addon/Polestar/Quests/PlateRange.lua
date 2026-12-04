-- Enemy nameplates at the longest range, for the quest skulls (fork switch fork.plateRange, on by default). A skull
-- rides on a nameplate, and the game draws a plate only for an enemy in range while enemy plates are on, so this file
-- asks the game for both:
--
--   nameplateShowEnemies  "1": enemy plates on (the V key's switch)
--   nameplateMaxDistance  60 yards, or the most the game gives: raised, never lowered
--
-- It asks once when the switch turns on (at login too, while nothing is lent yet), never at a loading screen: the
-- player's own V key and distance win after that. It lends the player's settings, as Toggles.lua does for
-- instantQuestText: the value it replaces is saved (PolestarDB.plateRange), and turning the switch off puts it back, but only for a CVar that still holds the value
-- this file left. Every write waits for the end of a fight. A client without a CVar, or one that keeps its own cap,
-- is left to its answer: the value the game kept is read back and /polestar plates says it. The names the game draws
-- over units' heads are engine text, not frames, so no icon can ride on them: only plates carry skulls.
--   Q.PlateRange.Apply()  Q.PlateRange.Report() -> { { cvar, value, from } ... }  Q.PlateRange.Probe() -> { asked, kept, from }

local ADDON, ns = ...
local L = ns.L
local Q = ns.QuestDB

local Range = {}
Q.PlateRange = Range

local MAX_DISTANCE = 60 -- the most retail gives; a client with a lower cap (Classic: 20 or 41) keeps its own, read back below
local CVARS = { "nameplateShowEnemies", "nameplateMaxDistance" }

local function getCVar(name)
	local get = C_CVar and C_CVar.GetCVar or GetCVar
	if not get then return nil end
	local ok, v = pcall(get, name)
	if ok and v ~= nil then return tostring(v) end
	return nil
end

local function setCVar(name, value)
	local set = C_CVar and C_CVar.SetCVar or SetCVar
	if set then pcall(set, name, value) end
end

local function inFight() return InCombatLockdown and InCombatLockdown() and true or false end

-- Whether the switch asks for the range now: its own, with the icons it serves.
function Range.Wanted()
	return ns.Fork and ns.Fork.On("plateRange") and ns.Get("qol.nameplateIcons") and ns.Get("qol.questDB") and true or false
end

-- The value to write for CVar `name` now holding `cur`, or nil when it already gives what is wanted.
local function want(name, cur)
	if name == "nameplateMaxDistance" then
		local n = tonumber(cur)
		if n and n < MAX_DISTANCE then return tostring(MAX_DISTANCE) end
		return nil
	end
	if cur ~= "1" then return "1" end
	return nil
end

local function lent()
	local db = ns.DB()
	if type(db.plateRange) ~= "table" then db.plateRange = {} end
	return db.plateRange
end

local pending = false

function Range.Apply()
	if inFight() then
		pending = true
		return
	end
	pending = false
	local saved = lent()
	if Range.Wanted() then
		for _, name in ipairs(CVARS) do
			-- Once for each value, when the switch turns on: a value already lent stays the player's to change (the V key
			-- turns enemy plates off and a loading screen never turns them on again).
			local cur = getCVar(name)
			if saved[name] == nil and cur ~= nil then
				local to = want(name, cur)
				saved[name] = { from = cur, left = cur }
				if to then
					setCVar(name, to)
					saved[name].left = getCVar(name) -- what the game kept, its cap included
				end
			end
		end
	else
		for name, rec in pairs(saved) do
			if getCVar(name) == rec.left and rec.from ~= nil then setCVar(name, rec.from) end
			saved[name] = nil
		end
	end
end

-- What the game holds now, for /polestar plates and the tests.
function Range.Report()
	local out, saved = {}, lent()
	for _, name in ipairs(CVARS) do
		out[#out + 1] = { cvar = name, value = getCVar(name), from = saved[name] and saved[name].from or nil }
	end
	return out
end

-- What the report says about the plates: { shows = "1"|"0"|nil, distance = number|nil, asked = MAX_DISTANCE, switch = bool,
-- wanted = bool, capped = bool }. `capped`: the switch asked for the most and the game kept less, so the client's own cap
-- holds the range; with the switch off the value is the game's or the player's own.
function Range.Status()
	local rows = Range.Report()
	local distance = tonumber(rows[2].value)
	local wanted = Range.Wanted()
	return { shows = rows[1].value, distance = distance, asked = MAX_DISTANCE, switch = ns.Fork and ns.Fork.On("plateRange") and true or false,
		wanted = wanted, capped = wanted and distance ~= nil and distance < MAX_DISTANCE }
end

-- Asks the game for more than the range the switch asks for and reads back what it kept, then puts the value back:
-- { asked, kept, from } or nil in a fight or without the CVar. A kept value above the cap is not proof the plates reach
-- that far (a client can keep a number its engine ignores): the report says what the game kept, nothing more.
local PROBE = 100
function Range.Probe()
	if inFight() then return nil end
	local from = getCVar("nameplateMaxDistance")
	if from == nil then return nil end
	setCVar("nameplateMaxDistance", tostring(PROBE))
	local kept = getCVar("nameplateMaxDistance")
	setCVar("nameplateMaxDistance", from)
	return { asked = PROBE, kept = kept, from = from }
end

ns.OnLogin(Range.Apply)
ns.RegisterEvent("PLAYER_REGEN_ENABLED", function()
	if pending then Range.Apply() end
end)
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.plateRange" or path == "qol.nameplateIcons" or path == "qol.questDB" or path == "fork" or path == "qol"
			or path == "" then
		Range.Apply()
	end
end)

ns.RegisterCommand("plates", function(rest)
	if rest == "probe" then
		local p = Range.Probe()
		if not p then
			ns.Print(L["Nameplate range probe: not now (in a fight, or this client has no such setting)."])
		else
			ns.Print(L["Nameplate range probe: asked %d yards, the game kept %s. Your value of %s is back."]:format(p.asked, tostring(p.kept), tostring(p.from)))
		end
		return
	end
	local rows = Range.Report()
	ns.Print(L["Nameplates: enemy plates %s, range %s yards. Quest skulls on %d plates."]:format(
		rows[1].value == "1" and L["on"] or L["off"], rows[2].value or "?", #(Q.NameplateIcons and Q.NameplateIcons() or {})))
end, L["Nameplate range for the quest skulls: what the game holds now (plates probe asks for more)"], true)
