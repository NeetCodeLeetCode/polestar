-- Quests the player took by hand that no guide of the route plans (fork). With Autopilot on in a leveling guide, the route
-- is the guide's (and the guides after it); a quest in the log that none of them works or hands in is the player's own
-- business, so the arrow, Take nearby objectives, the On the way list and its areas leave its work alone, unless the
-- live step's own kills do all of that work anyway (Own.hereCovered: a Shadowstalker scalp while the goal kills
-- Shadowstalkers). Only a quest
-- the plan can say nothing about, or one Polestar chose itself, is left as it was. One rule for every reader.
--
--   OffGuide.Ignores(q) -> true, why | false   Autopilot ignores the work of quest q
--   OffGuide.List() -> { q, ... }              the quests in the log it ignores now (the routing report)
--
-- Planned means a guide of the route hands the quest in (RoutePlan.GetTurnIn: this guide ahead, a later guide, another
-- open tab or a dungeon, and the guide's own work of it is already a step). "unplanned" is the plan's word that no
-- guide of the route uses the quest; a choice still to make, a guide not loaded or no guide says nothing, so those quests
-- stay as they are (the data is uncertain: the guide's own lines go on). Never ignored: a quest the plan lists as passed
-- or skipped (the route did plan it), one a step of the loaded guide names, one the player pinned, a dungeon's quest, and one Polestar offered and
-- auto-accept took (a Next stop trip's pick-up, a follow-up: AcceptAllow.Offered).
--
-- Off when the player ticks "Include quests I picked up by hand" (behavior.handPicked), with Autopilot off (the lines are hints the player may take), in Free mode and in any guide that is not a
-- level-range guide: the open guide there is the player's own pick.

local ADDON, ns = ...

local OG = {}
ns.OffGuide = OG

OG.WHY = "no guide of the route takes it"

-- The player's own choice, in Autopilot's rows and Quick settings: off (the default) leaves such quests alone; on brings
-- their work back into the lines as before. The one input the rule reads besides the plan.
ns.RegisterDefaults("behavior", { handPicked = false })
function OG.Included() return ns.Get("behavior.handPicked") == true end

-- Ticking it on asks first (W.FlipSetting reads ns.ConfirmOn): a two-line reason, then OK or Cancel. Cancel leaves it off.
ns.ConfirmOn = ns.ConfirmOn or {}
ns.ConfirmOn["behavior.handPicked"] = {
	title = ns.L["Are you sure?"],
	text = ns.L["This usually makes your leveling slower. Autopilot will detour for quests that no guide of your route plans."],
	action = ns.L["Include them"],
}

-- Whether the rule applies at all now: Autopilot on in a level-range guide.
function OG.On()
	local H, E = ns.Hands, ns.Engine
	return H ~= nil and H.On() and E ~= nil and E.IsLeveling ~= nil and E.IsLeveling() == true
end

local function ownPick(q)
	local E, D, AA = ns.Engine, ns.Dungeons, ns.AcceptAllow
	if E and E.IsPinned and E.IsPinned(q) then return "you pinned it" end
	if D and D.QuestMark and D.QuestMark(q) then return "a dungeon's quest" end
	if ns.FollowUps and ns.FollowUps.Took(q) then return "a follow-up Polestar took" end
	local by = AA and AA.Offered(q)
	if by then return "Polestar offered it (" .. by .. ")" end
	return nil
end

function OG.Ignores(q)
	if not (q and OG.On()) or OG.Included() then return false end
	local P = ns.RoutePlan
	local r = P and P.GetTurnIn(q)
	if not (r and r.status == "unplanned") then return false end
	-- The guide's own steps name it (a work step with no hand-in): the guide plans it.
	if ns.Engine.GuideNames(q) then return false end
	if ownPick(q) then return false end
	return true, OG.WHY
end

function OG.List()
	local out = {}
	if not OG.On() or OG.Included() then return out end
	for _, q in ipairs(ns.Compat.GetLogQuests() or {}) do
		if OG.Ignores(q) then out[#out + 1] = q end
	end
	return out
end
