-- Recalibrate (the guide menu, Quick settings, /hophopquest recalibrate) chooses the arrow's target again from where the
-- player stands. Free mode's order (HopHopQuest_FreeMode/Free.lua) is read from where the player stood when it was last
-- planned, and it plans again only when the quest log, the level, the map or a setting moves, so Recalibrate left it
-- as it was. Here it plans again too. A plan closes and opens the Free tab, so it runs one tick after the Engine's
-- own pick and the tab ends up on the new order.

local ADDON, ns = ...

local DELAY = 0.1 -- seconds

ns.On("RECALIBRATED", function()
	ns.After(DELAY, function()
		local Free = ns.Free
		if Free and Free.IsOn() and Free.Plan then Free.Plan(true) end
	end)
end)
