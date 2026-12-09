-- rename:keep-start
-- The bridge from the addon's old name. The addon was called Polestar until the rename, and the
-- client keeps a player's settings in files named after the addon folder. The shipped stub folders
-- (legacy/addons) keep the old saved variable names; this file reads them once and moves what they
-- hold to the new names, moves key binds, and lets old skin and pack TOCs keep working.
-- Contract: docs/RENAME.md, "Player data".
--
-- The one rule: an old value is adopted only when the new variable is nil (a fresh name). An
-- existing new table, even an empty one, always wins, so nothing a player set after the rename is lost.
-- rename:keep-end
local _, ns = ...

local OldName = {}
ns.OldName = OldName

-- rename:keep-start
local OLD, OLD_UPPER, OLD_LOWER = "Polestar", "POLESTAR", "polestar"
-- Folders of the stubs that hold the old saved variables.
local STUBS = { OLD, OLD .. "_Recorder", OLD .. "_Diagnostics", OLD .. "_SessionLog", OLD .. "_Arcade" }
-- Names of the maintainer's project that stay in saved text.
local KEPT = { "fitzforge/polestar", "NeetCodeLeetCode/polestar", "discord.gg/polestar", "polestar.guide",
	"Polestar Client", "Polestar Forge", "Polestar Discord", "Polestar's Discord" }
-- The TOC key prefix old skin and pack addons use.
local OLD_META = "X-" .. OLD .. "-"
-- rename:keep-end

local NEW, NEW_UPPER, NEW_LOWER = ns.Brand.NAME, ns.Brand.NAME:upper(), ns.Brand.NAME:lower()

local function plain(s) return (s:gsub("%p", "%%%0")) end

-- Text with the old name as the new name; the names that point at the maintainer's project stay.
local function convert(s)
	if not s:lower():find(OLD_LOWER, 1, true) then return s end
	local held = {}
	for _, p in ipairs(KEPT) do
		s = s:gsub(plain(p), function(m)
			held[#held + 1] = m
			return "\1" .. #held .. "\1"
		end)
	end
	s = s:gsub(OLD, NEW):gsub(OLD_UPPER, NEW_UPPER):gsub(OLD_LOWER, NEW_LOWER)
	return (s:gsub("\1(%d+)\1", function(i) return held[tonumber(i)] end))
end
OldName.Convert = convert

-- A copy of a saved value with every string key and value converted (a skin id "polestar", a pack -- rename:keep
-- id "polestar-experimental"). The old table stays as it was, for a way back. -- rename:keep
local function copy(v, depth)
	local kind = type(v)
	if kind == "string" then return convert(v) end
	if kind ~= "table" or depth > 40 then return v end
	local out = {}
	for k, x in pairs(v) do
		if type(k) == "string" then k = convert(k) end
		out[k] = copy(x, depth + 1)
	end
	return out
end

local adopted = {}

-- The saved variable `name` (new spelling) from the old one, when `name` is still nil or is the table
-- `placeholder` (what a file made while loading). `raw` keeps the old text as it is (a log). -> adopted
function OldName.Adopt(name, placeholder, raw)
	local current = _G[name]
	if current ~= nil and current ~= placeholder then return false end
	local old = _G[(name:gsub(NEW, OLD))]
	if old == nil then return false end
	local value = old
	if raw and type(old) == "table" then
		value = {}
		for k, x in pairs(old) do value[k] = x end
	elseif not raw then
		value = copy(old, 0)
	end
	_G[name] = value
	adopted[#adopted + 1] = name
	return true
end

-- The saved variables moved this session, for the report.
function OldName.Adopted() return adopted end

-- The stubs load at file load, never inside ADDON_LOADED, so their saved variables are in place
-- before this addon's ADDON_LOADED runs. A folder that is not there is skipped.
function OldName.LoadStubs()
	local load = C_AddOns and C_AddOns.LoadAddOn
	local info = C_AddOns and C_AddOns.GetAddOnInfo
	if not (load and info) then return end
	for _, folder in ipairs(STUBS) do
		if info(folder) then ns.LoadNoted(load, folder) end
	end
end

-- An addon's TOC value for `key`. A key of this addon's own form ("X-HopHopQuest-Pack") also reads the
-- old spelling when the new one is empty, so skin, layout and pack addons written before the rename
-- keep working. Any other key reads as it is.
function OldName.Meta(addon, key)
	local get = C_AddOns and C_AddOns.GetAddOnMetadata
	if not get then return nil end
	local v = get(addon, key)
	local own = "X-" .. NEW .. "-"
	if (type(v) ~= "string" or v == "") and key:sub(1, #own) == own then
		v = get(addon, OLD_META .. key:sub(#own + 1))
	end
	return v
end

-- Key binds: the binding names changed with the addon's name. Each key bound to an old name moves to
-- the new one, once per character (the version flag in the character's saved table).
local ACTIONS = {
	"HOPHOPQUEST_TOGGLE", "HOPHOPQUEST_HIDE", "HOPHOPQUEST_NEXT", "HOPHOPQUEST_PREV", "HOPHOPQUEST_FOCUS",
	"HOPHOPQUEST_MENU", "HOPHOPQUEST_OPTIONS", "HOPHOPQUEST_REPORT", "HOPHOPQUEST_NEXT_WAYPOINT",
	"HOPHOPQUEST_PREV_WAYPOINT", "HOPHOPQUEST_REOPEN_TAB", "HOPHOPQUEST_PAUSE", "HOPHOPQUEST_MARK_JUNK",
	"HOPHOPQUEST_MARK_KEEP", "HOPHOPQUEST_RECORDER_TRAIL", "HOPHOPQUEST_RECORDER_WINDOW",
	"CLICK HopHopQuestQuestItemButton:LeftButton", "CLICK HopHopQuestTargetButton:LeftButton",
	"CLICK HopHopQuestTargetButton:RightButton", "CLICK HopHopQuestRareButton:LeftButton",
	"CLICK HopHopQuestHearthButton:LeftButton", "CLICK HopHopQuestStepButton:LeftButton",
	"CLICK HopHopQuestStepButton:RightButton", "CLICK HopHopQuestTravelButton:LeftButton",
	"CLICK HopHopQuestBagButton:LeftButton",
}
OldName.ACTIONS = ACTIONS
local BINDINGS_VERSION = 1

local function oldAction(action)
	return (action:gsub(NEW_UPPER, OLD_UPPER):gsub(NEW, OLD))
end
OldName.OldAction = oldAction

-- -> how many keys moved, or nil when the client could not move binds yet
function OldName.MoveBindings()
	if not (GetBindingKey and GetBindingAction and SetBinding and SaveBindings and GetCurrentBindingSet) then return nil end
	if InCombatLockdown and InCombatLockdown() then return nil end
	local char = ns.CharState()
	if char.bindingsMoved == BINDINGS_VERSION then return 0 end
	local moved = 0
	for _, action in ipairs(ACTIONS) do
		local old = oldAction(action)
		for _, key in ipairs({ GetBindingKey(old) }) do
			if GetBindingAction(key) == old and SetBinding(key, action) then moved = moved + 1 end
		end
	end
	if moved > 0 then SaveBindings(GetCurrentBindingSet()) end
	char.bindingsMoved = BINDINGS_VERSION
	return moved
end

-- The old global name, for add-ons written against it.
-- rename:keep
_G[OLD] = ns

OldName.LoadStubs()

ns.OnLogin(function()
	if OldName.MoveBindings() == nil and ns.RegisterEvent then
		-- in combat: once it ends
		local function again()
			ns.UnregisterEvent("PLAYER_REGEN_ENABLED", again)
			OldName.MoveBindings()
		end
		ns.RegisterEvent("PLAYER_REGEN_ENABLED", again)
	end
end)
