-- env: world
-- The My features page (HopHopQuest_Options/UI/ForkFeatures.lua, Core/ForkFlags.lua): each switch of a feature that
-- always ran is read where its hook reads it (HopHopQuest.Fork.On). What each hook does with the switch off is checked
-- in fork-flags.rs and in the engine tests the hook belongs to (engine-route-picks.rs, engine-objectives-first.rs,
-- engine-while-here.rs, engine-shared-drops.rs). The deathskip cap is also read as the step it passes (engine-die.rs's guide, level 20).
local w, E
local function on(id) return function() return HopHopQuest.Fork.On(id) end end
-- How many switches read on.
local function count()
	local n = 0
	for _, s in ipairs(HopHopQuest.Fork.List()) do if HopHopQuest.Fork.On(s.id) then n = n + 1 end end
	return n
end
return {
	setup = function()
		w, E = stub.world, HopHopQuest.Engine
		w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
		w.setLevel(20)
		w.moveTo(1429, 48, 42)
		HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
		HopHopQuest.RegisterGuide({ id = "test/die", pack = "test", title = "Die", minLevel = 1, maxLevel = 30, steps = {
			{ title = "Deathskip", goals = { { t = "die", location = "Sen'jin Village", map = 1429, x = 57.2, y = 73.3, f = "e" } } },
			{ title = "Next", goals = { { t = "goto", map = 1429, x = 20, y = 20, label = "Town" } } },
		} })
		E.SetGuide("test/die")
		stub.fire("QUEST_LOG_UPDATE")
		stub.advance(1.1)
	end,
	settle = 0.3,
	probes = {
		["fork.routePicks"] = { probe = on("routePicks") },
		["fork.spellVerdict"] = { probe = on("spellVerdict") },
		["fork.objectivesFirst"] = { probe = on("objectivesFirst") },
		["fork.capitalHandins"] = { probe = on("capitalHandins") },
		["fork.followUps"] = { probe = on("followUps") },
		["fork.guideOrder"] = { probe = on("guideOrder") },
		["fork.campOrder"] = { probe = function() return HopHopQuest.CampOrder.On() end },
		["fork.travelShown"] = { probe = on("travelShown") },
		["fork.questAnswers"] = { probe = on("questAnswers") },
		["fork.passedWork"] = { probe = on("passedWork") },
		["fork.sharedWork"] = { probe = on("sharedWork") },
		["fork.worthIt"] = { probe = on("worthIt") },
		["fork.minimapGoalAreas"] = { probe = on("minimapGoalAreas") },
		["fork.bestSettings"] = { probe = on("bestSettings") },
		["fork.onTheWayToast"] = { probe = on("onTheWayToast") },
		-- The panel's name: "On the way" with the switch on, "While you're here" with it off (UI/OnTheWayList.lua).
		["fork.onTheWayList"] = { probe = function() return HopHopQuest.UI.WayLabel() end },
		["fork.betterWay"] = { probe = on("betterWay") },
		["fork.campRelease"] = { probe = on("campRelease") },
		["fork.campPick"] = { probe = on("campPick") },
		["fork.campNearestFirst"] = { probe = on("campNearestFirst") },
		["fork.landSpeed"] = { probe = on("landSpeed") },
		["fork.liveOrder"] = { probe = on("liveOrder") },
		["fork.partyOneRoute"] = { probe = on("partyOneRoute") },
		["fork.partyLink"] = { probe = on("partyLink") },
		["fork.deathskipCap"] = { with = { ["behavior.deathskips"] = true }, probe = function()
			stub.advance(1.1)
			return E.GetStepIndex()
		end },
		-- On a taxi the hold reads true with the switch on, false with it off.
		["fork.holdOnFlights"] = { probe = function()
			w.onTaxi = true
			local aloft = HopHopQuest.FlightHold.Aloft()
			w.onTaxi = false
			return aloft
		end },
		-- Dead, the wait reads "dead" with the switch on and nothing with it off.
		["fork.holdWhenBusy"] = { probe = function()
			local keep = UnitIsDeadOrGhost
			UnitIsDeadOrGhost = function() return true end
			local why = HopHopQuest.Busy.Why()
			UnitIsDeadOrGhost = keep
			return why or false
		end },
		["fork.placementHistory"] = { probe = on("placementHistory") },
		["fork.placeWhilePlaying"] = { probe = on("placeWhilePlaying") },
		["fork.placementTools"] = { probe = on("placementTools") },
		["fork.prereqHandoff"] = { probe = on("prereqHandoff") },
		["fork.firstLoginPick"] = { probe = on("firstLoginPick") },
		["fork.resetEverything"] = { probe = on("resetEverything") },
		["fork.routingReport"] = { probe = on("routingReport") },
		-- The session log's folder loads when the switch turns on (UI/RoutingReportSession.lua); the switch reads as set.
		["fork.sessionLog"] = { probe = on("sessionLog") },
		["fork.courseClaims"] = { probe = on("courseClaims") },
		["fork.setupPage"] = { probe = on("setupPage") },
		["fork.menuGroups"] = { probe = on("menuGroups") },
		["fork.questPath"] = { probe = on("questPath") },
		["fork.cozyBag"] = { probe = on("cozyBag") },
		["fork.automationClash"] = { probe = on("automationClash") },
		["fork.addonLog"] = { probe = on("addonLog") },
		["fork.dungeonOffer"] = { probe = on("dungeonOffer") },
		["fork.bankWarn"] = { probe = on("bankWarn") },
		["fork.partyOldName"] = { probe = function() return HopHopQuest.PartyWire.Reads(HopHopQuest.PartyWire.LEGACY) end },
		["fork.questItemCleanup"] = { probe = on("questItemCleanup") },
		["fork.killMark"] = { probe = on("killMark") },
		["fork.killPing"] = { probe = on("killPing") },
		["fork.plateLoud"] = { probe = on("plateLoud") },
		["fork.plateRange"] = { probe = on("plateRange") },
		["fork.noteHover"] = { probe = on("noteHover") },
		["fork.dragAnywhere"] = { probe = on("dragAnywhere") },
		-- Best settings: pressed, Autopilot is on and the live order is off.
		["My features:Best settings"] = { press = true, prepare = function() HopHopQuest.Set("fork.liveOrder", true) end,
			probe = function() return { HopHopQuest.FastestXP.On(), HopHopQuest.Fork.On("liveOrder") } end,
			cleanup = function()
				HopHopQuest.Set("behavior.fastestXp", false)
				HopHopQuest.Set("fork.liveOrder", nil)
			end },
		["My features:All my features off"] = { press = true, probe = count },
		["My features:Back to the defaults"] = { press = true, prepare = function() HopHopQuest.Set("fork.routePicks", false) end, probe = count },
	},
}
