-- rename:keep-start
-- What still answers to the addon's old name, the only part of the old name the addon keeps. Nothing saved
-- under the old name moves: a player starts as on a fresh install, and setup opens.
--   1. The TOC keys old skin, layout and pack addons declare (X-Polestar-Skin) still read.
--   2. The global `Polestar` is the same table as `HopHopQuest`, for add-ons written against it.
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
