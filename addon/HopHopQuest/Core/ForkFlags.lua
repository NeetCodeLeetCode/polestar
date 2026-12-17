-- The fork's own features, each behind one switch (the "My features" page of the settings window).
--
-- Two kinds of entry:
--   a feature with a setting of its own (`key`): the page's row writes that same setting, so the feature is
--   off when the setting is off and no hook is needed. `off` is the value that means off (default false).
--   a feature that always runs: a setting fork.<id> (on by default). Its hook asks Fork.On("<id>") and
--   keeps the behavior of upstream when it reads false.
--
--   Fork.Add(spec) -> spec   spec = { id, group, label, help, search, order, key?, off?, kind?, default?, needs? }
--                            default = false: a switch with no setting of its own that starts off
--                            needs = "<id>": the switch works only while that switch is on; the page greys its row
--                            out and says so (Fork.Needs)
--   Fork.On(id) -> bool      the feature is on; an id nobody registered reads on
--   Fork.StartsOff(id) -> bool   the feature is off at its default (the page tags its row)
--   Fork.List(group?) -> { spec, ... }   in order, all or one group's
--   Fork.GROUPS              { { key, label }, ... } the page's sections
--   Fork.AllOff() / Fork.Defaults()      the page's two buttons
--
-- A new fork feature registers its switch in the same change that adds the feature.

local ADDON, ns = ...
local L = ns.L
local ipairs, type, table = ipairs, type, table

local Fork = {}
ns.Fork = Fork

Fork.GROUPS = {
	{ key = "routing", label = L["Routing and arrow"] },
	{ key = "fixes", label = L["Small fixes, on by default"] },
	{ key = "placement", label = L["Placement"] },
	{ key = "window", label = L["Guide window and tools"] },
}

local list, byId = {}, {}

-- The setting a flag without a `key` of its own keeps.
local function pathOf(spec) return "fork." .. spec.id end

function Fork.Add(spec)
	if type(spec) ~= "table" or type(spec.id) ~= "string" then return nil end
	spec.kind = spec.kind or "toggle"
	if not spec.key then
		spec.path = pathOf(spec)
		ns.RegisterDefaults("fork", { [spec.id] = spec.default ~= false })
	else
		spec.path = spec.key
	end
	if byId[spec.id] then
		for i, s in ipairs(list) do if s == byId[spec.id] then table.remove(list, i) break end end
	end
	byId[spec.id] = spec
	list[#list + 1] = spec
	table.sort(list, function(a, b)
		if (a.order or 50) ~= (b.order or 50) then return (a.order or 50) < (b.order or 50) end
		return a.id < b.id
	end)
	return spec
end

-- Whether value v of the switch's setting means the feature is on. The one place that says what on means.
local function onValue(s, v)
	if s.key then
		if s.off ~= nil then return v ~= s.off end
		return v and true or false
	end
	if s.default == false then return v == true end
	return v ~= false
end

function Fork.On(id)
	local s = byId[id]
	if not s then return true end
	return onValue(s, ns.Get(s.path))
end

-- The feature is off until the player turns it on: the default its setting goes back to reads off.
-- An id nobody registered is on, so it does not start off.
function Fork.StartsOff(id)
	local s = byId[id]
	if not s then return false end
	return not onValue(s, ns.GetDefault(s.path))
end

-- The switch `id` waits for, when that one is off: its spec. nil when `id` needs none or that one is on.
function Fork.Needs(id)
	local s = byId[id]
	local need = s and s.needs and byId[s.needs]
	if need and not Fork.On(s.needs) then return need end
	return nil
end

function Fork.List(group)
	if not group then return list end
	local out = {}
	for _, s in ipairs(list) do
		if s.group == group then out[#out + 1] = s end
	end
	return out
end

-- Fastest XP writes settings no row of this page names, and puts them back only when its own switch changes alone:
-- a batch of many settings reports an empty path, which it does not read. So it goes off first, outside the batch.
local function fastestOff()
	local FX = ns.FastestXP
	if FX and FX.On() then ns.Set("behavior.fastestXp", false) end
end

-- Every switch off: the game acts as upstream acts. Fastest XP goes first, so it puts back what it wrote
-- before the settings it wrote are switched off one by one.
function Fork.AllOff()
	fastestOff()
	ns.Batch(function()
		for _, s in ipairs(list) do
			if s.key then
				if s.off ~= nil then ns.Set(s.key, s.off) else ns.Set(s.key, false) end
			else
				ns.Set(s.path, false)
			end
		end
	end)
end

-- Every switch back to the default its setting has.
function Fork.Defaults()
	fastestOff()
	ns.Batch(function()
		for _, s in ipairs(list) do ns.Set(s.path, nil) end
	end)
end

---------------------------------------------------------------------------
-- The fork's features. Order puts a feature's own setting before the ones that depend on it.
---------------------------------------------------------------------------

-- With a setting of their own: the row is a reference to the home of that setting.
Fork.Add({ id = "fastestXp", group = "routing", order = 10, key = "behavior.fastestXp" })
Fork.Add({ id = "nextStop", group = "routing", order = 11, key = "behavior.nextStop" })
Fork.Add({ id = "routeAdvice", group = "routing", order = 19, key = "behavior.routeAdvice" })
Fork.Add({ id = "stepReorder", group = "routing", order = 12, key = "behavior.stepReorder" })
Fork.Add({ id = "stepReorderXp", group = "routing", order = 13, key = "behavior.stepReorderXp" })
Fork.Add({ id = "whileHereAim", group = "routing", order = 15, key = "behavior.whileHereAim" })
Fork.Add({ id = "handPicked", group = "routing", order = 16, key = "behavior.handPicked" })
Fork.Add({ id = "skipSlow", group = "routing", order = 20, key = "behavior.skipSlow" })
Fork.Add({ id = "rareDrops", group = "routing", order = 21, key = "behavior.rareDrops", kind = "dropdown", off = "optional" })
Fork.Add({ id = "liminalScroll", group = "fixes", order = 32, key = "nav.liminalScroll" })
Fork.Add({ id = "hideButtonsWithGuide", group = "window", order = 40, key = "qol.hideButtonsWithGuide", off = true })

-- Always on: a setting fork.<id>, read by the hook named in the help text's feature.
Fork.Add({ id = "routePicks", group = "fixes", order = 20, label = L["Route-aware vendor, inn and trainer picks"],
	help = L["A vendor, inn or trainer the guide leaves to the nearest one is the one on your way. Off: the nearest one."],
	search = "vendor, inn, trainer, nearest, on the way, route, pick" })
Fork.Add({ id = "objectivesFirst", group = "fixes", order = 21, label = L["Objectives before the hand-in"],
	help = L["Before a hand-in that is not ready, the arrow leads to any open objective of the quest in your log. Off: only to work the guide lists along the way."],
	search = "arrow, objective, hand-in, turn in, open objective" })
Fork.Add({ id = "followUps", group = "fixes", order = 22, label = L["Take the follow-up of the quest you just handed in"],
	help = L["After a hand-in, the guide takes the quest's follow-up from the same giver if no guide step does. Off: only the guide's own steps."],
	search = "follow-up, follow up, next quest, hand-in, chain, pick up" })
Fork.Add({ id = "capitalHandins", group = "fixes", order = 24, label = L["Hand-ins across a capital"],
	help = L["In a capital, While you are here shows a hand-in or a pick-up anywhere in the city. Off: only within 250 yards."],
	search = "while you are here, capital, city, hand-in, pick-up" })
Fork.Add({ id = "travelShown", group = "fixes", order = 25, label = L["Show the way the arrow takes on a flight step"],
	help = L["On a flight step, a walk to a flight master the arrow does not take reads as not needed, with why. Off: the step reads as the guide writes it."],
	search = "flight, fly, flight master, walk, travel, route, not needed" })
Fork.Add({ id = "passedWork", group = "fixes", order = 23, label = L["Passed quests come back on the way"],
	help = L["Work of a quest in your log whose step the route already passed shows in While you're here when you come near it, so the arrow can take it on the way. Quests you skipped by hand stay skipped. Off: the route leaves it."],
	search = "passed, left out, quest log, on the way, while you're here, catch-up" })
Fork.Add({ id = "sharedWork", group = "routing", order = 16, label = L["Kills for the guide's goal count for other quests too"],
	help = L["A quest item that the creatures you are killing for the guide's goal also drop costs no extra work while that goal is open, so the arrow takes the line at once. Off: the line costs its whole work."],
	search = "shared, same creature, mob, drops, kills, free, on the way, objective, quest log" })
Fork.Add({ id = "worthIt", group = "routing", order = 16, label = L["Say if a quest left behind is worth the trip back"],
	help = L["Each Still to do row says if going back pays more than the route ahead: the quest's XP a minute, with the walk there and back and its work, against the XP a minute of the guide's next steps. At 1.5 times or more it reads worth the trip. A quest below that does not show until the trip pays. Off: every row shows and says only where the quest is."],
	search = "worth it, worth the trip, still to do, left behind, detour, off the route, xp a minute" })
Fork.Add({ id = "onTheWayToast", group = "routing", order = 17, label = L["Say on screen why the arrow leaves the guide"],
	help = L["When the arrow leaves the guide's next stop for work on the way, a line at the top of the guide window says where the arrow leads now, and the arrow turns pink at any distance. With an arrow color of your own, the arrow keeps it and the ring and the map line turn pink. A bigger detour also gets a toast with the work, why, the XP and the extra walking, and Skip. Off: the arrow takes it without a word."],
	search = "toast, on the way, why, detour, while you're here, skip, arrow, strip, route now, auto accept, take" })
Fork.Add({ id = "onTheWayList", group = "routing", order = 16, label = L["One On the way list for work along the route"],
	help = L["The While you're here panel becomes On the way: the work your route passes, in the order you meet it, with the seconds each adds. With Autopilot on it lists only what the route passes. With Autopilot off, work close by but off the route shows dimmed at the end. Off: the panel works as before."],
	search = "on the way, while you're here, list, rows, walking order, route, nearby, objectives, autopilot" })
Fork.Add({ id = "betterWay", group = "routing", order = 18, label = L["Say what the guide says and the better way"],
	help = L["The toast for work on the way and the Next stop card say what the guide says, the better way with its next 2 or 3 stops, and why. Off: they say only what they take."],
	search = "advice, advisor, better way, guide says, why, next stops, toast, next stop, reroute" })
Fork.Add({ id = "landSpeed", group = "routing", order = 22, label = L["Count your speed on land in walk times"],
	help = L["The arrow's travel planner times its walks at the speed you keep on land: cat form, travel form, an aspect or a mount. Walks it measured count that speed in full. Straight lines, which can cross water, count at most 40% faster than a plain run. Off: every walk counts a plain run."],
	search = "speed, run speed, travel form, cat form, feline swiftness, ghost wolf, cheetah, mount, walk, fly, travel planner" })
Fork.Add({ id = "campRelease", group = "routing", order = 23, label = L["Leave a camp that gives no progress"],
	help = L["When a camp you fought at gives no progress for 2 minutes (longer for rare drops), the arrow moves to a fresh camp of the same goal within 400 yards. Off: the arrow waits at a camp fought at in the last 5 minutes."],
	search = "camp, empty, dry, respawn, other players, contested, spot, kill, drop, wait, arrow" })
Fork.Add({ id = "campPick", group = "routing", order = 23, label = L["Go to the camp that finishes the work soonest"],
	help = L["For kill and loot goals, the arrow weighs how many mobs each camp holds against the walk there, so it skips a small camp for a larger one a little farther away. A camp you pass on the way still comes first. Off: the nearest camp."],
	search = "camp, spot, spawn, mobs, dense, small camp, nearest, kill, drop, arrow, autopilot" })
Fork.Add({ id = "campNearestFirst", group = "routing", order = 23, label = L["In a camp step, the nearest work first"],
	help = L["In a step with several goals at one camp, the arrow leads to the nearest goal, single items and mobs included. Off: it leads to each single item or mob first, then the kills."],
	search = "camp, named, unique, item, kill, trash, nearest, order, arrow, step" })
Fork.Add({ id = "holdOnFlights", group = "fixes", order = 28, label = L["Hold route suggestions during a flight"],
	help = L["While you ride a flight master's taxi, the Next stop card, Route advice and the toast for work on the way wait. A look from where you land decides if they still apply. Off: they can show in flight."],
	search = "flight, taxi, gryphon, wind rider, fly, land, suggestion, card, toast, next stop, route advice, hold" })
Fork.Add({ id = "holdWhenBusy", group = "fixes", order = 29, label = L["Hold route suggestions while you cannot act"],
	help = L["While you are dead, in a dungeon, on a timed quest, escorting, or casting a Hearthstone, the Next stop card, Route advice and the first-login card wait. Off: they can show then."],
	search = "dead, ghost, instance, dungeon, timed quest, escort, hearthstone, suggestion, card, next stop, route advice, hold, busy" })
Fork.Add({ id = "questAnswers", group = "fixes", order = 33, label = L["Answer quest questions"],
	help = L["At an NPC who asks a quest's question, Test of Lore's Braug Dimspirit and Parqual Fintallas, the right answer is picked for you. English game clients only; Shift stops it. Off: you pick the answer."],
	search = "answer, question, test of lore, braug dimspirit, parqual fintallas, neltharion, ner'zhul, gossip, quiz" })
Fork.Add({ id = "deathskipCap", group = "fixes", order = 30, label = L["Deathskips stop at level 10"],
	help = L["Use deathskips passes a death step above level 10. Off: deathskips run at any level."],
	search = "deathskip, death, spirit healer, level 10, resurrection sickness" })
Fork.Add({ id = "guideOrder", group = "fixes", order = 27, label = L["HopHopQuest Plus guide"],
	help = L["The leveling guides with the fork's own changes, each proven faster in the simulator. Today: runs of steps in a shorter order that keeps every quest rule. Takes effect when the guide is read in again (a reload). Off: the guides as written."],
	search = "hophopquest plus, own guide, guide order, step order, reorder, back and forth, walking, route" })
Fork.Add({ id = "campOrder", group = "fixes", order = 27, needs = "guideOrder", label = L["Pick the guide's best camps"],
	help = L["Some kill and loot goals of the HopHopQuest Plus guide keep only the camps that finish the step soonest in the simulator, from the mob spawns there. The arrow goes to the other camps only when you move it by hand. Takes effect when the guide is read in again (a reload). Off: every camp of the goal, nearest first."],
	search = "camp, spot, spawn, mobs, dense, best camp, kill, drop, arrow, hophopquest plus, guide" })
Fork.Add({ id = "liveOrder", group = "routing", order = 14, default = false, label = L["Live order"],
	help = L["The arrow puts the next goals of the guide in the order that pays XP soonest, built from your level, your quests and where you stand: a quest's pick-up, work and hand-in stay in order and the log stays under its room. It takes no longer in all than the guide's order. Off: the guide's order, with the step reorder if that is on."],
	search = "live order, reorder, quest order, all over the place, back and forth, walking, route, goal, xp" })
Fork.Add({ id = "placementHistory", group = "placement", order = 30, label = L["Start guides where your finished quests leave off"],
	help = L["A guide starts where your turned-in quests reach, and lists the quests placement passed as skipped earlier. Off: placement as before."],
	search = "placement, quest history, skipped earlier, start, where am I" })
Fork.Add({ id = "placeWhilePlaying", group = "placement", order = 31, label = L["Place again while you play"],
	help = L["A tab you come back to and the open guide in a new zone are placed again from your quest log. Off: only a login, a reload or a reset places a guide."],
	search = "placement, zone change, tab, place again, quest log" })
Fork.Add({ id = "placementTools", group = "placement", order = 32, label = L["Placement Undo and Sync with my quests"],
	help = L["The window says what placement marked, with an Undo. Sync with my quests places the guide again. Off: neither shows."],
	search = "placement, undo, redo, sync, my quests, marked" })
Fork.Add({ id = "prereqHandoff", group = "placement", order = 33, label = L["Open the earlier guide at the right step"],
	help = L["/hophopquest prereq opens the earlier guide at the first step you can start. Off: at its first step."],
	search = "prerequisite, earlier guide, hand-off, prereq, fresh start" })
Fork.Add({ id = "firstLoginPick", group = "placement", order = 34, label = L["Start where your quest log is"],
	help = L["With no guide open, the login and Start guide open the guide that holds the most of your log quests, and a card says why. Off: the addon's own pick, from the first guide."],
	search = "start guide, first login, quest log, where to start, returning character, reroute" })
Fork.Add({ id = "resetEverything", group = "window", order = 41, label = L["Reset everything"],
	help = L["The guide menu has a Reset everything row, and /ps reset means it. Off: /ps reset is Reset from here, as before."],
	search = "reset, reset everything, reset from here, clear progress" })
Fork.Add({ id = "routingReport", group = "window", order = 42, label = L["Routing report"],
	help = L["Copy routing report in the guide menu and /hophopquest routing. Off: neither is there."],
	search = "routing report, report, arrow log, next stop log, debug, copy" })
Fork.Add({ id = "sessionLog", group = "window", order = 42, default = false, needs = "routingReport", label = L["Session log"],
	help = L["Keeps a play session's routing reports and a timeline of each arrow, guide and step change in a file of its own, with no character name. The game writes the file when you log out or type /reload. /hophopquest mark notes a moment. Off: nothing is kept."],
	search = "session log, record, recorder, file, saved variables, routing report, timeline, mark, long session" })
Fork.Add({ id = "courseClaims", group = "fixes", order = 26, label = L["Only one feature moves the arrow at a time"],
	help = L["While one feature leads the arrow (the step order or a nearby objective), another waits. Off: each moves the arrow as it did."],
	search = "course, claim, planner, reorder, flip, arrow, hold" })
Fork.Add({ id = "setupPage", group = "window", order = 43, label = L["Setup page in Install"],
	help = L["Install asks how you want to level: Autopilot, Free mode or Custom. An account that had its Install sees that page once. Off: neither shows."],
	search = "setup, install, welcome, mode, autopilot, free mode, custom, recommended, first run" })
Fork.Add({ id = "menuGroups", group = "window", order = 44, label = L["Short guide menu"],
	help = L["The guide window's menu keeps the rows you use while questing in view and puts quest log tools, window tools, extras and the resets on one More page. Off: one flat list."],
	search = "menu, guide window, short, more, fold, collapse, group, tools, reset, clean" })
Fork.Add({ id = "spellVerdict", group = "fixes", order = 31, label = L["Train now or wait on the new spells card"],
	help = L["The new spells card has an OK button and a line that says Train now or Wait, from your money, your guide's next training stop and the nearest class trainer. Off: the card as before, with Later."],
	search = "spells, train, trainer, new spells, level up, card, ok, wait, later" })
Fork.Add({ id = "questPath", group = "window", order = 45, label = L["Route icons in the quest log"],
	help = L["Each quest in the quest log and the tracker shows an icon: on your route, later, a dungeon quest, off your route, or skip. The hover says why. Off: the older guide mark and kept text."],
	search = "quest log, tracker, icon, route, on route, later, dungeon, off route, skip, outgrown, kept, guide mark" })
Fork.Add({ id = "killMark", group = "window", order = 48, label = L["Quest marker beside the cursor on kill targets"],
	help = L["While the mouse rests on a mob an open quest objective still needs, the quest marker (a sword or bag, or the shape and colour you chose in Questing) with the count (3/10) shows beside the cursor. It needs no target key and no nameplates, and it never changes your raid markers. In mouselook it reads the soft enemy target. Off: nothing shows."],
	search = "skull, mouseover, kill, target, quest mob, cursor, mark, marker, count, nameplate" })
Fork.Add({ id = "killPing", group = "window", order = 49, default = false, label = L["Quiet ping when you aim at a quest kill target"],
	help = L["A short quiet sound, and a small pulse of the marker, the first time the mouse or the crosshair lands on a mob an open quest objective still needs. It plays once for each mob, at most once a second, and never in a fight. Works with or without the cursor marker."],
	search = "ping, sound, beep, chime, kill, target, quest mob, aim, crosshair, mouseover, skull" })
Fork.Add({ id = "plateLoud", group = "window", order = 50, label = L["Loud quest markers on nameplates"],
	help = L["The marker on the nameplate of a mob a quest still needs gets bigger, glows, pulses and gets a frame round the health bar, all in the marker colour (quest gold unless you chose another in Questing), so you see it without a target or the mouse. It follows the Nameplate icons switch (Questing, Quests) and works with Plater, ElvUI, Kui, Threat Plates, EllesmereUI, FlareUI and the game's own plates. It needs enemy nameplates on in the game. Off: the small icon."],
	search = "skull, nameplate, plate, quest mob, kill, loud, glow, pulse, big, mark, marker, count, plater, elvui, flareui" })
Fork.Add({ id = "plateRange", group = "window", order = 51, label = L["Enemy nameplates at full range for the quest markers"],
	help = L["Turns enemy nameplates on and raises their range to the most the game gives, so the quest marker shows on mobs farther away. A marker rides on a nameplate, and the game draws a nameplate only for a mob in that range. While it is on, a loading screen turns enemy plates on again. It puts your own two values back when you turn this off, and it waits for the end of a fight. /hophopquest plates says what the game holds, and /hophopquest plates probe asks for more and says what it kept. Needs Nameplate icons."],
	search = "nameplate, plate, range, distance, enemy plates, v key, quest skull, far, longer, max distance" })
Fork.Add({ id = "noteHover", group = "window", order = 52, label = L["Full step note on hover"],
	help = L["When a step's note is cut short in the guide window, hovering it shows the whole note, and clicking keeps it open. A short note shows no tooltip. Off: only the click opens it."],
	search = "note, tip, step note, hover, tooltip, truncated, cut, ellipsis, read more, guide window" })
Fork.Add({ id = "addonLog", group = "window", order = 54, label = L["Note how HopHopQuest meets your other addons"],
	help = L["The routing report and the session log say which other addons HopHopQuest found, how it works beside each (TomTom, Shortest Path Forever, Questie, Leatrix Plus and more), and every call or hook that failed with one. It keeps only addon folder names and HopHopQuest's own words. Off: nothing is noted."],
	search = "addon, other addons, clash, conflict, tomtom, questie, shortest path forever, leatrix, log, report, session log, error, taint, blocked" })
Fork.Add({ id = "dragAnywhere", group = "window", order = 53, label = L["Move the window from anywhere"],
	help = L["Press and drag on a tab, on the blank of the window, or on a card of the Atlas layout to move the whole window, as the title area already does. A click on a tab still switches to it. A locked window says it is locked when you try. Off: only the tab strip's blank, the navigator and the foot move it."],
	search = "move, drag, window, tab, card, atlas, lock, locked, reposition, grab, handle" })
Fork.Add({ id = "dungeonOffer", group = "window", order = 46, label = L["Dungeon offer answers"],
	help = L["The dungeon card keeps your answer for each dungeon: Pick up the quests, Not this one, or Ask me later, which asks once more. Install asks whether to offer dungeons at all, and Autopilot never starts a dungeon trip by itself. Off: the card as it was."],
	search = "dungeon, offer, heads-up, card, quests, pick up, later, group, install, setup" })
Fork.Add({ id = "cozyBag", group = "window", order = 46, label = L["Cozy Sleeping Bag card"],
	help = L["At level 27 a Horde character gets one card that recommends the Cozy Sleeping Bag quest chain: 3% more XP from kills and quest hand-ins for the rest of your leveling. Ask me later asks again at levels 30, 33 and 36, and Never ask me again stops it. Off: no card."],
	search = "cozy sleeping bag, sleeping bag, bag, xp, experience, buff, quest chain, offer, card, later, never ask" })
Fork.Add({ id = "automationClash", group = "window", order = 46, label = L["Tell me when another addon takes quests too"],
	help = L["When Leatrix Plus has Automate quests on while HopHopQuest's auto-accept or auto-turn-in is on, one card says so, once for that addon. It takes every quest an NPC offers, and HopHopQuest takes only your guide's. The card offers to open Leatrix Plus, to turn off HopHopQuest's, or to keep both. HopHopQuest never changes another addon's settings. Off: no card."],
	search = "leatrix, automate quests, auto accept, auto turn in, questie, two addons, clash, conflict, quest helper, card" })
Fork.Add({ id = "minimapGoalAreas", group = "window", order = 52, label = L["Shade the step's other goals on the minimap"],
	help = L["The map areas of the step's other goals, the faint ones, also show on the minimap, so you see the area you stand in. Marks of exact places stay on the world map. Off: the minimap shows only the arrow's goal and the On the way work."],
	search = "minimap, areas, shading, other goals, step, kill as you meet them, pink, faint" })
Fork.Add({ id = "questItemCleanup", group = "window", order = 48, label = L["Clean up quest items"],
	help = L["A list of the quest items in your bags that every quest of theirs is finished with, the ones the red border marks. The guide window's menu shows Clean up quest items (N) while there are any, and /hophopquest questitems opens it. Each row has its own Delete button, and deleting asks twice: press it, then press it again within a few seconds. Nothing is deleted on its own. Off: no list."],
	search = "quest items, bags, delete, leftover, clean up, cleanup, red border, junk, space, safe to delete" })
Fork.Add({ id = "bankWarn", group = "window", order = 47, label = L["Warn about quest items left in the bank"],
	help = L["When the current step or one of the next three needs an item that is in your bank and not in your bags, its row says so, and one notice names it. Autopilot shows the row only. Off: neither shows."],
	search = "bank, quest item, bags, warn, left, forgot, take out, deposit, notice, step" })
Fork.Add({ id = "partyOneRoute", group = "routing", order = 24, label = L["Party keeps one route"],
	help = L["With a party member nearby whose progress you see, the route keeps to what the party shares. The steps stay in the guide's order, the arrow takes only work of quests a member nearby has too, and Next stop asks before a trip or a guide switch, even with Autopilot. Off: the route plans for you alone."],
	search = "party, group, friend, together, one route, same step, sync, shared, autopilot, next stop, reorder" })
Fork.Add({ id = "partyLink", group = "routing", order = 25, label = L["Party plays one guide"],
	help = L["Say yes to a party member's Sync to my guide once, or press Join on the party line, and your guide follows theirs while you play together. When they switch guides, yours switches too, at their step, never in a fight, dead or on a flight. A guide you pick by hand stays yours until theirs changes again. The party line offers Sync party, Join or Catch up when someone is on another guide or 3 steps apart. Off: every Sync to my guide asks, and the party line offers nothing."],
	search = "party, group, friend, duo, sync, share, follow, join, catch up, same guide, leader, together, remember" })
-- rename:keep-start (the help names the addon's old name, which players know)
Fork.Add({ id = "partyOldName", group = "window", order = 49, label = L["Party sync with friends on the old addon name"],
	help = L["Party sync also talks to party members who still run Polestar, the addon's old name. You see their progress, they see yours, and the group waits for them as for anyone. Off: only party members on HopHopQuest."],
	search = "party, group, sync, friend, polestar, old name, together, duo, progress" })
-- rename:keep-end
Fork.Add({ id = "bestSettings", group = "routing", order = 9, label = L["Best settings button"],
	help = L["The Best settings row at the top of this section turns Autopilot on and sets the routing switches to the mix Autopilot uses. Click it again after a change by hand to put the mix back. Off: the row is not there."],
	search = "best settings, preset, one click, recommended, fastest, autopilot, mix, routing switches, reset routing" })
