-- rename:keep-start
-- What still answers to the addon's old name, the only part of the old name the addon keeps. Nothing saved
-- under the old name moves: a player starts as on a fresh install, and setup opens.
--   1. The TOC keys old skin, layout and pack addons declare (X-Polestar-Skin) still read.
--   2. The global `Polestar` is the same table as `HopHopQuest`, for add-ons written against it.
--   3. One chat line when a first-party folder with the old name is still installed beside the new one: a package
--      manager can leave old folders. They are switched off for the next load and the line tells the player to delete them.
-- Contract: docs/RENAME.md, "Player data".
-- rename:keep-end
local _, ns = ...

local OldName = {}
ns.OldName = OldName

-- rename:keep-start
local OLD = "Polestar"
-- The TOC key prefix old skin and pack addons use.
local OLD_META = "X-" .. OLD .. "-"
-- rename:keep-end

local NEW = ns.Brand.NAME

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

-- rename:keep
_G[OLD] = ns
-- The alias's name, for checks that tell it from a stray global (the taint probe).
OldName.GLOBAL = OLD

-- The first-party folders still installed under the old name: an installed addon whose name is the old name or the old
-- name and a suffix, and whose twin (the new name and the same suffix) is installed too (Data.Installed, the one answer
-- to "is that folder there", which also reads a client that names a missing addon with the reason MISSING). A skin or pack written by
-- someone else under the old name has no twin and is left alone: Meta and the global keep it working.
-- -> { name, ... }
function OldName.Folders()
	local C = C_AddOns
	local out = {}
	if not (C and C.GetNumAddOns and C.GetAddOnInfo) then return out end
	for i = 1, C.GetNumAddOns() do
		local name = C.GetAddOnInfo(i)
		if type(name) == "string" and (name == OLD or name:sub(1, #OLD + 1) == OLD .. "_") and ns.Data.Installed(NEW .. name:sub(#OLD + 1)) then
			out[#out + 1] = name
		end
	end
	return out
end

-- At login: switch the old first-party folders off (they apply at the next load) and say so once. -> the folders
function OldName.Guard()
	local found = OldName.Folders()
	if #found == 0 then return found end
	for _, name in ipairs(found) do
		if C_AddOns.DisableAddOn then pcall(C_AddOns.DisableAddOn, name) end
	end
	ns.Print(ns.L["Old folders of this addon are still installed: %s. Delete them from Interface\\AddOns, then type /reload."]:format(table.concat(found, ", ")))
	return found
end

ns.OnLogin(function() pcall(OldName.Guard) end)

