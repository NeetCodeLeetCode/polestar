-- Autopilot (Polestar/Core/FastestXP.lua): the switch, in Guide > Automation, and the button that puts its settings
-- back. Part of the settings' addon.

local ns = Polestar
local L = ns.L
local FX = ns.FastestXP

if not (FX and ns.RegisterOptions) then return end

local ok, err = ns.RegisterOptions({
	page = L["Guide"], tab = L["Automation"], section = L["Autopilot"],
	controls = {
		{ kind = "toggle", key = "behavior.fastestXp", label = L["Autopilot"], new = "0.4.4",
			help = FX.HELP .. " " .. L["Solo or group, dungeons and gathering stay yours. A Hardcore character keeps Take nearby objectives, Use deathskips and Route advice as they are."],
			search = "autopilot, auto pilot, fastest xp, fastest leveling, speed, quickest, preset, one click, best settings, recommended, level faster" },
		{ kind = "toggle", key = "behavior.handPicked", label = L["Include quests I picked up by hand (slower)"], child = true,
			disabled = function() return not FX.On() end,
			help = L["Slower: Autopilot detours for quests no guide plans, which usually costs time. Needs Autopilot on. Off: Autopilot leaves the work of a quest you took by hand alone when no guide of your route plans it. On: that work joins the route as it did before, when it is close enough to pay."],
			search = "hand picked, picked up by hand, my own quests, off guide, not in the guide, ignore, include, extra quests, side quests" },
		{ kind = "toggle", key = "behavior.nextStop", label = L["Suggest the next stop"], new = "0.4.4", child = true,
			disabled = function() return not FX.On() end,
			help = L["Needs Autopilot on. When nothing is left to do here, a card names the best place to go next for XP. Go points the arrow there. It never moves the arrow by itself."],
			search = "next stop, where to go next, next zone, next hub, suggest, go do this dungeon" },
		{ kind = "toggle", key = "behavior.routeAdvice", label = L["Route advice"], new = "0.4.4",
			help = L["A card tells you when a quest in your log is far off your route, when you did not pick up a quest on it, or when a quest players skip is in your log. It only advises: Abandon asks the game first, and it never abandons by itself. Autopilot leaves it off."],
			search = "route advice, off course, abandon quest, missed pickup, running back and forth" },
		{ kind = "button", wide = true, button = L["Restore"], label = L["Put Autopilot's settings back"],
			help = L["Writes its values again into the settings you changed by hand since you turned it on."],
			disabled = function() return FX.State() ~= "customized" end,
			onClick = function() FX.Reapply() end },
	},
})
if not ok and geterrorhandler then geterrorhandler()(err) end
