-- Enemy nameplates at the longest range, for the quest skulls (fork switch fork.plateRange, on by default). A skull
-- rides on a nameplate, and the game draws a plate only for an enemy in range while enemy plates are on, so this file
-- asks the game for both:
--
--   nameplateShowEnemies  "1": enemy plates on (the V key's switch)
--   nameplateMaxDistance  60 yards, or the most the game gives: raised, never lowered
--
-- Enemy plates are asked for once, when the switch turns on: the player's own V key wins after that. The distance is
-- asked for again at login, at a reload and when the switch changes (the client puts its own default back then, and an
-- older build's record never stops the ask), never at a zone loading screen: a value the player lowers stays. It lends the player's settings, as Toggles.lua does for
-- instantQuestText: the value it replaces is saved (HopHopQuestDB.plateRange), and turning the switch off puts it back, but only for a CVar that still holds the value
-- this file left. Every write waits for the end of a fight. A client without a CVar, or one that keeps its own cap,
-- is left to its answer: the value the game kept is read back and /hophopquest plates says it. The names the game draws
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

-- One line of the addon log (Core/AddonLog.lua): a CVar this file lends is the one place it meets nameplate addons.
function Range.NoteHeld(cvar, text)
	ns.AddonLog.Note("nameplate CVars", cvar, text)
end

function Range.Apply()
	if inFight() then
		pending = true
		return
	end
	pending = false
	local saved = lent()
	if Range.Wanted() then
		for _, name in ipairs(CVARS) do
			local cur = getCVar(name)
			local rec = saved[name]
			-- Enemy plates: once for each value, when the switch turns on (the V key turns them off and a loading screen
			-- never turns them on again). The distance: every call, raised and never lowered.
			if cur ~= nil and (rec == nil or name == "nameplateMaxDistance") then
				local to = want(name, cur)
				if rec == nil then
					rec = { from = cur, left = cur }
					saved[name] = rec
				elseif cur ~= rec.left then
					rec.from = cur -- changed since: the value that comes back is the player's latest
					Range.NoteHeld(name, ("changed from %s to %s since this addon left it: you or a nameplate addon (Plater, ElvUI and others) set it"):format(tostring(rec.left), cur))
				end
				rec.kept = nil
				if to then
					setCVar(name, to)
					rec.left = getCVar(name) -- what the game kept, its cap included
					if name == "nameplateMaxDistance" then rec.kept = rec.left end
					Range.NoteHeld(name, ("asked for %s, the game holds %s%s"):format(to, tostring(rec.left),
						tonumber(rec.left) and tonumber(to) and tonumber(rec.left) < tonumber(to) and " (the client's own cap, or another addon, keeps it lower)" or ""))
				else
					rec.left = cur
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

-- What the game holds now, for /hophopquest plates and the tests.
function Range.Report()
	local out, saved = {}, lent()
	for _, name in ipairs(CVARS) do
		out[#out + 1] = { cvar = name, value = getCVar(name), from = saved[name] and saved[name].from or nil }
	end
	return out
end

-- What the report says about the plates: { shows = "1"|"0"|nil, distance = number|nil, asked = MAX_DISTANCE, switch = bool,
-- wanted = bool, capped = bool, applied = bool }. `capped`: the last ask for the most read back less, so the client's own
-- cap holds the range. `applied`: the game holds the most now; a lower value that was not asked for just now (a fight,
-- a value the player lowered, a client that put its default back) is neither.
function Range.Status()
	local rows = Range.Report()
	local distance = tonumber(rows[2].value)
	local wanted = Range.Wanted()
	local rec = lent().nameplateMaxDistance
	local kept = rec and tonumber(rec.kept)
	local low = wanted and distance ~= nil and distance < MAX_DISTANCE
	return { shows = rows[1].value, distance = distance, asked = MAX_DISTANCE, switch = ns.Fork and ns.Fork.On("plateRange") and true or false,
		wanted = wanted, capped = low and kept ~= nil and kept < MAX_DISTANCE and kept == distance or false,
		applied = wanted and distance ~= nil and distance >= MAX_DISTANCE or false }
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
-- The first loading screen of a session and a reload, not a zone change: the client puts its own distance back there.
ns.RegisterEvent("PLAYER_ENTERING_WORLD", function(_, initialLogin, reloadingUi)
	if initialLogin or reloadingUi then Range.Apply() end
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
