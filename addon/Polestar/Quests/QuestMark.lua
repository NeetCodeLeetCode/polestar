-- The one marker for "a mob a quest still needs": its shape and its colour, read by every place that draws it, so a
-- choice made once shows the same everywhere (the nameplate icon in Tooltips.lua, the cursor mark in KillMark.lua, the
-- map pins in Maps/MobMarkers.lua). Settings, all under Questing > Quests:
--
--   qol.markIcon    "auto" (a sword for a mob to kill, a bag for a mob that drops a quest item), "skull", "bang" (!)
--   qol.markColour  "quest" (gold), "red" or "white" (the art's own look); the nameplate and the cursor take it, the
--                   map keeps its colour for each quest
--   qol.markFrame   the frame round the health bar     (nameplate, with fork.plateLoud)
--   qol.markGlow    the glow behind the icon           (nameplate, with fork.plateLoud)
--   qol.markPulse   the pulse of the icon and its glow (nameplate, with fork.plateLoud)
--
-- Every shape is a white mask the callers tint with SetVertexColor. A change fires QUEST_MARK_CHANGED, the one signal a
-- drawer listens to.
--   Q.MarkKind(npcID) -> "kill" | "loot" | nil   what the unit is needed for: a kill objective wins over an item one
--   Q.MarkTexture(kind) -> path                  the texture for "kill" or "loot"
--   Q.MarkColour() -> r, g, b
--   Q.MarkIsBag(kind) -> bool                    the shape is the bag (drawn a little smaller)

local ADDON, ns = ...
local Q = ns.QuestDB

ns.RegisterDefaults("qol", { markIcon = "auto", markColour = "quest", markFrame = true, markGlow = true, markPulse = true })

local MEDIA = "Interface\\AddOns\\Polestar\\Media\\"
local SHAPES = {
	sword = MEDIA .. "UI\\icon-kill",
	bag = MEDIA .. "UI\\icon-collect",
	skull = MEDIA .. "Map\\icon-kill",
	bang = MEDIA .. "Map\\icon-quest-available",
}
local COLOURS = {
	quest = { 1, 0.79, 0.2 },
	red = { 1, 0.16, 0.1 },
	white = { 1, 1, 1 },
}
local KIND_KILL, KIND_ITEM = 1, 2 -- the objective kinds of Quests/Tracker.lua

local function shapeFor(kind)
	local icon = ns.Get("qol.markIcon")
	if icon == "skull" or icon == "bang" then return icon end
	return kind == "loot" and "bag" or "sword"
end

function Q.MarkTexture(kind) return SHAPES[shapeFor(kind)] end
function Q.MarkIsBag(kind) return shapeFor(kind) == "bag" end

function Q.MarkColour()
	local c = COLOURS[ns.Get("qol.markColour")] or COLOURS.quest
	return c[1], c[2], c[3]
end

-- What the unit is needed for: the first open kill objective, else the first open item objective.
function Q.MarkKind(npcID)
	local list = npcID and Q.ObjectivesForNpc(npcID)
	if not list then return nil end
	local loot
	for i = 1, #list do
		local o = list[i]
		if not o.done and not o.entry.ready then
			if o.kind == KIND_KILL then return "kill" end
			if o.kind == KIND_ITEM then loot = true end
		end
	end
	return loot and "loot" or nil
end

local PATHS = { ["qol.markIcon"] = true, ["qol.markColour"] = true, ["qol.markFrame"] = true, ["qol.markGlow"] = true, ["qol.markPulse"] = true }
ns.On("SETTING_CHANGED", function(path)
	if PATHS[path] or path == "qol" or path == "" then ns.Fire("QUEST_MARK_CHANGED") end
end)
