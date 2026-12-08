-- Other addons that accept and turn in quests for the player: the one list, and the one answer to "does another addon
-- do what Automation.lua does". Two helpers on one quest window take quests the guide skips (an addon that accepts
-- every quest beside HopHopQuest's accept of the guide's own), so UI/AutomationClash.lua tells the player once.
--
--   OtherAutomation.List() -> { { id, name, open = fn | nil }, ... }
--       the known addons whose quest automation is on now (the addon is there: Compat.AddOnPresent)
--   OtherAutomation.Clashes() -> the same list, while HopHopQuest's own accept or turn-in is on, else {}
--   OtherAutomation.Open(entry) -> bool   opens that addon's window, where it has one
--
-- One row of KNOWN per addon: `isOn` reads the addon's saved option (the addon's local state is out of reach, so a
-- player's change since login shows after the next /reload), `open` opens its window (never with the gamepad interface). HopHopQuest never changes
-- another addon's settings.

local ADDON, ns = ...
local L = ns.L

local OA = {}
ns.OtherAutomation = OA

local function slash(name)
	local list = rawget(_G, "SlashCmdList")
	local fn = type(list) == "table" and list[name]
	return type(fn) == "function" and fn or nil
end

local KNOWN = {
	-- Leatrix Plus, Automate quests (LeaPlusDB.AutomateQuests, "On" or "Off", saved at logout; Leatrix_Plus loads
	-- before HopHopQuest, so at login it is the live value). /ltp opens or closes its window (SlashCmdList.Leatrix_Plus).
	{
		id = "leatrix", addon = "Leatrix_Plus", name = "Leatrix Plus",
		isOn = function()
			local db = rawget(_G, "LeaPlusDB")
			return type(db) == "table" and ns.Compat.Readable(db.AutomateQuests) == "On"
		end,
		open = function()
			local fn = slash("Leatrix_Plus")
			if not fn then
				ns.AddonLog.Note("Leatrix_Plus", "window", "its slash command is missing: the window cannot open from here", true)
				return false
			end
			return ns.AddonLog.Call("Leatrix_Plus", "window", fn, "") and true or false
		end,
	},
}

function OA.List()
	local out = {}
	-- With the gamepad interface the game's focus owns the windows: no button opens another addon's (ns.GamepadUI).
	local keys = not ns.GamepadUI()
	for _, k in ipairs(KNOWN) do
		if ns.Compat.AddOnPresent(k.addon) then
			local on = k.isOn()
			-- A clash is the addon doing what Automation.lua does: only the two together make one (Clashes).
			ns.AddonLog.Note(k.addon, "quest automation", on and "its quest automation is on: it accepts and turns in quests beside this addon's own" or "its quest automation is off")
			if on then out[#out + 1] = { id = k.id, name = k.name, open = keys and k.open or nil } end
		end
	end
	return out
end

function OA.Clashes()
	if not (ns.Get("behavior.autoAccept") or ns.Get("behavior.autoTurnin")) then return {} end
	return OA.List()
end

function OA.Open(entry)
	return type(entry) == "table" and type(entry.open) == "function" and entry.open() or false
end
