-- The Course's snapshot: what the game says right now, read once and handed to every source as a plain table. The
-- only file of the Course that calls the game (through Compat and the Engine).
--
--   Snapshot.Take() -> { at, c, x, y, level, xp, xpMax, inCombat, log, guideId, step }
--       c, x, y   the player's continent and world position (nil when the map is not readable)
--       log       { [questID] = true } the quests in the log
--       guideId, step   the guide in the active tab and the step on screen (nil without a guide)

local ADDON, ns = ...
local ipairs = ipairs

local Snapshot = {}
ns.Course = ns.Course or {}
ns.Course.Snapshot = Snapshot

function Snapshot.Take()
	local C, E = ns.Compat, ns.Engine
	local s = { at = GetTime and GetTime() or 0, log = {} }
	if C then
		s.c, s.x, s.y = C.GetPlayerWorldPosition()
		local p = C.GetPlayerInfo and C.GetPlayerInfo()
		if p then s.level, s.xp, s.xpMax = p.level, p.xp, p.xpMax end
		for _, q in ipairs(C.GetLogQuests and C.GetLogQuests() or {}) do s.log[q] = true end
	end
	s.inCombat = UnitAffectingCombat and UnitAffectingCombat("player") and true or false
	local g = E and E.GetGuide and E.GetGuide()
	if g then
		s.guideId = g.id
		s.step = E.GetStepIndex and E.GetStepIndex() or nil
	end
	return s
end
