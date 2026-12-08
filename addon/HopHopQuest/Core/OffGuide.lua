-- Quests the player took by hand that no guide of the route plans (fork). With Autopilot on, the route is the open
-- guide's (and the guides after it); a quest in the log that none of them works or hands in is the player's own
-- business, so the arrow, Take nearby objectives, the On the way list and its areas leave its work alone, unless the
-- live step's own kills do all of that work anyway (Own.hereCovered: a Shadowstalker scalp while the goal kills
-- Shadowstalkers). Only a quest
-- the plan can say nothing about, or one HopHopQuest chose itself, is left as it was. One rule for every reader.
--
--   OffGuide.Ignores(q) -> true, why | false   Autopilot ignores the work of quest q
--   OffGuide.List() -> { q, ... }              the quests in the log it ignores now (the routing report)
--
-- Whether the route plans a quest is RoutePlan.Planned's word, nothing else: true (a guide of the route hands it in, takes
-- or works it, as the character stands now: a step whose `when` cannot hold plans nothing), false (none does) or nil (it
-- cannot say: a choice still to make, a guide not loaded, no guide; those quests stay as they are). The route is the open
-- guide, the other open tabs and, with a lookup, class, profession or dungeon guide open, the guide for the character's
-- level and the guides after it (RoutePlan.Home). Never ignored: a quest the plan lists as passed or skipped (the route did
-- plan it), one the player pinned, a dungeon's quest, and one HopHopQuest offered and auto-accept took (a Next stop trip's
-- pick-up, a follow-up: AcceptAllow.Offered).
--
-- Off when the player ticks "Include quests I picked up by hand" (behavior.handPicked), with Autopilot off (the lines are
-- hints the player may take), in Free mode, and with no route to judge against.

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

-- Whether the rule applies at all now: Autopilot on and a route to judge against: a level-range guide open, or another kind
-- of guide (lookup, class, profession, dungeon) with the guide for the character's level to go back to (RoutePlan.Home).
function OG.On()
	local H, E, P = ns.Hands, ns.Engine, ns.RoutePlan
	if not (H and H.On() and E and E.GetGuide and E.GetGuide() and P) then return false end
	return (E.IsLeveling and E.IsLeveling() == true) or P.Home() ~= nil
end

local function ownPick(q)
	local E, D, AA = ns.Engine, ns.Dungeons, ns.AcceptAllow
	if E and E.IsPinned and E.IsPinned(q) then return "you pinned it" end
	if D and D.QuestMark and D.QuestMark(q) then return "a dungeon's quest" end
	if ns.FollowUps and ns.FollowUps.Took(q) then return "a follow-up HopHopQuest took" end
	local by = AA and AA.Offered(q)
	if by then return "HopHopQuest offered it (" .. by .. ")" end
	return nil
end

function OG.Ignores(q)
	if not (q and OG.On()) or OG.Included() then return false end
	if ns.RoutePlan.Planned(q) ~= false then return false end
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
