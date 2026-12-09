-- Bar (fork): the numbers a suggestion must clear, kept in one place. The Next stop ranking, the Next stop card, the toast
-- for work on the way and the strip each held a copy; a copy that drifts makes two features judge the same thing two
-- ways. A feature reads its number here and keeps its own name for it (NS.LEAVE_MARGIN, OTW.GROW, ...), so the routing
-- report and the tests still find it. Plain numbers only: no game calls, no settings.
--
--   Bar.FREE_SECS       seconds of extra walking at most for a line that is right on the way: the arrow takes it whatever
--                       it pays, and the toast words it "right on your way". Engine.lua reads it too, at the
--                       place it uses it; tests/addontest/bar.rs holds the routing state's number equal.
--   Bar.LEAVE           a change of place or guide must pay this many times what staying pays (the reroute bar)
--   Bar.NEAR_PLACE_SECS a place this near (the trip in seconds) counts like staying here (Core/NextStop.lua)
--   Bar.NEAR_GUIDE_SECS the guide's own arrow this near: the guide has work here, so no Next stop card (UI/NextStopCard.lua)

local ADDON, ns = ...

local Bar = {}
ns.Bar = Bar

Bar.FREE_SECS = 3
Bar.LEAVE = 1.5
Bar.NEAR_PLACE_SECS = 180
Bar.NEAR_GUIDE_SECS = 300
