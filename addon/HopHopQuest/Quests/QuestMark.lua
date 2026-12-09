-- The one marker for "a mob a quest still needs": its shape and its colour, read by every place that draws it, so a
-- choice made once shows the same everywhere (the nameplate icon in Tooltips.lua, the cursor mark in KillMark.lua, the
-- map pins in Maps/MobMarkers.lua). Settings, all under Questing > Quests:
--
--   qol.markIcon    "auto" (a sword for a mob to kill, a bag for a mob that drops a quest item), "skull", "bang" (!),
--                   "immersive" (the game's own attack and pick-up cursor art, in its own colours, a little smaller,
--                   a little see-through, with no frame, glow or pulse; the map pins keep the "auto" shapes)
--   qol.markColour  "quest" (gold), "red" or "white" (the art's own look); the nameplate and the cursor take it, the
--                   map keeps its colour for each quest; "immersive" takes none
--   qol.markFrame   the frame round the health bar     (nameplate, with fork.plateLoud)
--   qol.markGlow    the glow behind the icon           (nameplate, with fork.plateLoud)
--   qol.markPulse   the pulse of the icon and its glow (nameplate, with fork.plateLoud)
--
-- Every shape but the immersive ones is a white mask the callers tint with SetVertexColor. A change fires QUEST_MARK_CHANGED, the one signal a
-- drawer listens to.
--   Q.MarkKind(npcID) -> "kill" | "loot" | nil   what the unit is needed for: a kill objective wins over an item one
--   Q.MarkTexture(kind, surface?) -> path        the texture for "kill" or "loot" (surface "map": the pins' own shapes;
--                                                "plate": the sword and the bag with a dark rim)
--   Q.MarkColour() -> r, g, b                    white for the immersive look (its art keeps its own colours)
--   Q.MarkAlpha() -> a                           the icon's opacity
--   Q.MarkImmersive() -> bool                    the immersive look is chosen: no frame, glow or pulse, a smaller icon
--   Q.MarkIsBag(kind, surface?) -> bool          the shape is the bag (drawn a little smaller)

local ADDON, ns = ...
local Q = ns.QuestDB

ns.RegisterDefaults("qol", { markIcon = "auto", markColour = "quest", markFrame = true, markGlow = true, markPulse = true })

local MEDIA = "Interface\\AddOns\\HopHopQuest\\Media\\"
local SHAPES = {
	sword = MEDIA .. "UI\\icon-kill",
	bag = MEDIA .. "UI\\icon-collect",
	skull = MEDIA .. "Map\\icon-kill",
	bang = MEDIA .. "Map\\icon-quest-available",
}
-- The sword and the bag with a dark rim, so they read on bright ground (upstream 0.4.5, tools/media/ui.js): the
-- nameplate's ("plate").
local RIMMED = {
	sword = MEDIA .. "UI\\plate-kill",
	bag = MEDIA .. "UI\\plate-collect",
}
-- The game's own cursors (Interface\\CURSOR\\Attack.blp and Pickup.blp, in the 1.60.1 client's files too).
local CURSORS = { kill = "Interface\\CURSOR\\Attack", loot = "Interface\\CURSOR\\Pickup" }
local IMMERSIVE_ALPHA = 0.9
local COLOURS = {
	quest = { 1, 0.79, 0.2 },
	red = { 1, 0.16, 0.1 },
	white = { 1, 1, 1 },
}
local KIND_KILL, KIND_ITEM = 1, 2 -- the objective kinds of Quests/Tracker.lua

function Q.MarkImmersive() return ns.Get("qol.markIcon") == "immersive" end

local function shapeFor(kind)
	local icon = ns.Get("qol.markIcon")
	if icon == "skull" or icon == "bang" then return icon end
	return kind == "loot" and "bag" or "sword"
end

local function immersiveHere(surface) return Q.MarkImmersive() and surface ~= "map" end

function Q.MarkTexture(kind, surface)
	if immersiveHere(surface) then return CURSORS[kind == "loot" and "loot" or "kill"] end
	local shape = shapeFor(kind)
	return surface == "plate" and RIMMED[shape] or SHAPES[shape]
end
function Q.MarkIsBag(kind, surface) return not immersiveHere(surface) and shapeFor(kind) == "bag" end

function Q.MarkColour()
	if Q.MarkImmersive() then return 1, 1, 1 end
	local c = COLOURS[ns.Get("qol.markColour")] or COLOURS.quest
	return c[1], c[2], c[3]
end

function Q.MarkAlpha() return Q.MarkImmersive() and IMMERSIVE_ALPHA or 1 end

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
