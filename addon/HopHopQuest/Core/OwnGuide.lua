-- Our own guide: the leveling guides as the maintainer ships them, plus the fork's change file. The guide files are
-- never edited: each kind of change registers here, and Core/Guides.lua applies the kinds when a guide's steps are read
-- in. So a new maintainer release still reaches the player, and a change whose guard no longer matches is left out.
--
-- Core/Guides.lua calls only OwnGuide.Apply (RegisterGuide, Guides.Steps) and OwnGuide.Legs (Guides.Legs).
-- The switch is "HopHopQuest Plus guide" (fork.guideOrder, Core/ForkFlags.lua); each kind reads it when it applies.
--
-- A kind is a table { id, Apply = function(def, steps) -> changes, Legs = function(id, legs) -> legs }:
--   Apply changes `steps` (the guide's step list) in place and returns how many changes it made;
--   Legs returns the baked legs that fit the steps after its changes (optional).
-- Kinds run in the order they were added. Today: "order" (Core/GuideOrder.lua). Every change a kind ships is proven
-- in the scenario simulator first (docs/FORK-FLAGS.md, guideOrder).

local ADDON, ns = ...

local OwnGuide = { kinds = {} }
ns.OwnGuide = OwnGuide

function OwnGuide.AddKind(kind)
	OwnGuide.kinds[#OwnGuide.kinds + 1] = kind
	return kind
end

-- Applies every kind to guide `def`'s `steps`. Returns the number of changes made.
function OwnGuide.Apply(def, steps)
	local n = 0
	for _, kind in ipairs(OwnGuide.kinds) do
		n = n + (kind.Apply(def, steps) or 0)
	end
	return n
end

-- The baked legs of guide `id` for the steps as the kinds left them.
function OwnGuide.Legs(id, legs)
	for _, kind in ipairs(OwnGuide.kinds) do
		if kind.Legs then legs = kind.Legs(id, legs) end
	end
	return legs
end
