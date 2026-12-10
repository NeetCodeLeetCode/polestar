-- env: trailui
-- The Ground trail page's Introduction button (HopHopQuest_Options/Nav/WorldTrailOptions.lua): the trail's
-- introduction window, opened again (HopHopQuest_GroundTrail/Intro.lua).
return {
	probes = {
		["Ground trail:Introduction"] = { press = true, probe = function() return HopHopQuestTrailIntro ~= nil and HopHopQuestTrailIntro:IsShown() end,
			cleanup = function() HopHopQuest.UI.WorldTrailIntro.Hide() end },
	},
}
