-- The next-stop heads-up (behavior.nextStop; the ranking: Core/NextStop.lua, the places: Core/NextStopPlaces.lua).
-- A card on the guide window, as the Liminal Passage card's, that names the best place for XP for each minute
-- when there is nothing left to do here, with "Go": the arrow takes the trip (Nav.StartTrip, so "Back to the
-- guide" ends it). It never changes the player's ticks, and with Autopilot off never moves the arrow by itself (with it on, NSC.Auto goes for the player). Go switches the guide
-- and the route together when the place is in another zone than the open guide's, or the open guide is outgrown
-- (Engine.Outgrown): the place's zone guide for the level opens (NSC.SwitchTo), and its own arrow leads there, so
-- the arrow never leads back to the old guide's work. The card says so, with the reason, before Go. Quests left in
-- the old guide come back only on the way: the While-here lines of finished and open log quests (Engine.lua,
-- Own.hereStranded and Own.hereOffRoute), which the arrow that takes objectives weighs like any other.
-- When the guide's own arrow is already in the place's zone and nearer than the zone's richest hub, that arrow is the
-- way in (place.viaGuide, Core/NextStopPlaces.lua): the trip's seconds are the guide's own, and Go starts no trip, so
-- the arrow stays on the guide.
--
-- The trip walks the place's pick-ups: one stop for each giver of its quests, the nearest first (Places.Stops). The arrow
-- stays on a giver (Nav.StartTrip "owner": the arrival does not end the trip) and a chat line says what to pick up there.
-- A stop is done when its quests are in the log, NSC.STOP_WAIT seconds after the arrival, or once the player walks off
-- (NSC.LEFT_SECS); then the arrow goes to the next giver, and back to the guide after the last one. A place with no
-- giver (a dungeon) is one point that ends at the arrival.
--
-- Shown in a level-range guide, with Autopilot on or off (on, it goes by itself: NSC.Auto), with the guide's own arrow at least
-- NSC.NEAR_SECS away (nearer, the guide has work here), never in combat or while HopHopQuest is hidden, and once
-- for each place and level, and not within NSC.GAP seconds of a card for another place (unless the level or the zone
-- changed). An answer holds longer: Go, Later or the close button for a place holds for the levels of
-- the place's zone guide (NSC.Band), so the card does not ask again at the next level. What was shown and answered
-- is kept for the character (CharState().nextStop), so a reload or a new login does not ask again either.
-- A Hardcore character gets the filter of Core/NextStop.lua. Never while the guide
-- leads on in the player's zone (NSC.GuideLeads): it still fits the level and its arrow is in this zone, however
-- far its next goal is.
--
-- The guide first: on the trip, when the guide's own arrow points at a quest goal (NSC.GUIDE_FIRST: a pick-up, a
-- hand-in or the work) that is near or little out of the way, the trip waits and the arrow takes that goal. Near and
-- little are the While-here seconds: behavior.whileHereTurninSeconds for a pick-up or a hand-in, else
-- behavior.whileHereAimSeconds. The hand-in of a finished quest may cost more: the time its XP is worth at the
-- place's own rate (XP for each minute), so a hand-in that pays more than the minutes it costs comes first. Once
-- the goal is done, or no longer worth it, the trip goes on. A point the player picks while it waits, or
-- NSC.WAIT_MAX seconds, ends the trip.
--
--   UI.NextStopCard.Look()     work out the ranking now and show the card when it is due
--   UI.NextStopCard.Enabled() -> bool   the setting and a level-range guide
--   UI.NextStopCard.Model(entry, stay?) -> card model   entry: an entry of NextStop.Rank's ranked list; stay: its
--                                                         `stay` entry (the rate of staying here), for the advisor
--   UI.NextStopCard.Change(entry, stay?) -> change        the advisor's change (Core/Advice.lua): the guide's own
--                                                         stop and how far, the place and its best givers, and why
--                                                         with its numbers. Its words lead the card with the switch
--                                                         fork.betterWay on; every card shown goes in its log.
--   UI.NextStopCard.Stops(place) -> { place, giver, ... } the place, then the givers of its best-paying quests

local ADDON, ns = ...
local UI = ns.UI
local L = ns.L
local format = string.format

local NSC = {}
UI.NextStopCard = NSC

NSC.KIND = "nextstop"
NSC.AUTO_KIND = "nextstopauto" -- the notice of a trip that went by itself (hands off with Autopilot)
NSC.AUTO_SECONDS = 20 -- how long that notice stays when nobody presses
NSC.ICON = "Interface\\AddOns\\" .. ADDON .. "\\Media\\Map\\icon-flightmaster"
NSC.EVERY = 20 -- seconds between looks
NSC.NEAR_SECS = ns.Bar.NEAR_GUIDE_SECS -- the guide's arrow this near: the guide has work here, so no card
NSC.GAP = 600 -- seconds after a card before the card for another place, unless the level or the zone changed

ns.RegisterDefaults("behavior", { nextStop = true })

NSC.HOLD_EVERY = 1 -- seconds between looks at the guide's arrow while a trip is on or waits (from Go on)
NSC.WAIT_MAX = 900 -- seconds a trip waits for the guide at most
NSC.RESUME_SECS = 5 -- seconds the guide's goal must be gone, in a row, before a waiting trip goes on
NSC.STOP_WAIT = 90 -- seconds a trip waits at a giver for the quests to be taken, once it has arrived
NSC.AT_SECS = 3 -- seconds of walking from a giver at which the player is there
NSC.LEFT_SECS = 12 -- seconds of walking from a giver, once there, at which the player has left it
NSC.GUIDE_FIRST = { accept = true, turnin = true, complete = true, kill = true, collect = true, interact = true, use = true }

local lastCard -- the last card shown this session: { at, level, zone }
local trip -- the trip Go started: { place, rate, target, waiting = GetTime() while it waits for the guide,
-- stops: its pick-up stops (Places.Stops) when it has any, stop: the one under way, seen: the stops done, arrived:
-- GetTime() at the stop's arrival }
local holding -- NSC.Hold's ticker while a trip is on, or nil: with no trip it does not tick

-- What the card showed and was answered, for the character (CharState().nextStop):
--   shown[place id]    the level the card last showed the place at
--   answered[place id] { lo, hi, how }: the answer ("go" | "later") holds for levels lo to hi
local function store()
	local st = ns.CharState()
	local s = st.nextStop
	if type(s) ~= "table" then
		s = {}
		st.nextStop = s
	end
	if type(s.shown) ~= "table" then s.shown = {} end
	if type(s.answered) ~= "table" then s.answered = {} end
	return s
end

-- Forget the places told and answered (a new session of the card; the tests).
function NSC.Reset()
	local st = ns.CharState()
	st.nextStop = nil
	trip, lastCard = nil, nil
end

-- The places shown, "level:place" keys (the routing report).
function NSC.ToldKeys()
	local out = {}
	for id, level in pairs(store().shown) do out[#out + 1] = format("%d:%s", level, tostring(id)) end
	table.sort(out)
	return out
end

-- The answers kept, { id, lo, hi, how } sorted by id (the routing report).
function NSC.Answers()
	local out = {}
	for id, a in pairs(store().answered) do out[#out + 1] = { id = id, lo = a.lo, hi = a.hi, how = a.how } end
	table.sort(out, function(a, b) return tostring(a.id) < tostring(b.id) end)
	return out
end

local function CT() return UI.ClassToast end

-- The guide's own arrow and the seconds to it, or nil. coarse: the plan kept for the player's 50 yards of ground for a
-- minute (the look, which asks every 20 seconds, plans it once; the card's words are exact).
local function guideStop(coarse)
	local E = ns.Engine
	local wp = E and E.GetWaypoint and E.GetWaypoint()
	if not (wp and wp.map and wp.x and wp.y) then return nil end
	return wp, ns.TravelCost and ns.TravelCost(nil, { map = wp.map, x = wp.x, y = wp.y, f = wp.f }, coarse)
end

local function turnOff()
	ns.Set("behavior.nextStop", false)
	ns.Print(L["Next-stop tips are off. Turn them back on under Settings > Guide > Automation > Autopilot."])
end

-- The leveling guide of a place's zone that fits the character (the first of Guides.Suggestions there), or nil.
function NSC.ZoneGuide(place)
	if place.kind == "dungeon" then return nil end
	if place.kind == "guide" then return place.guide end
	local G = ns.Guides
	for _, id in ipairs(G.Suggestions()) do
		local g = G.Get(id)
		if g and g.zone == place.map then return id end
	end
	return nil
end

-- The levels an answer for a place holds for: the level range of the place's zone guide for the player's level, so one
-- answer covers the zone for the whole range. Without such a guide (a dungeon) the level alone. -> lo, hi
function NSC.Band(place, level)
	local G = ns.Guides
	local id = NSC.ZoneGuide(place)
	local lo, hi = G.Levels(id and G.Get(id))
	if not (lo and hi) then return level, level end
	return math.min(lo, level), math.max(hi, level)
end

-- Why the card says no more about a place at this level, or nil when it may show it: "answered" (the player's answer
-- holds for this level; the answer is the second value) or "shown" (the card showed it at this level).
function NSC.Heard(place, level)
	local s = store()
	local a = s.answered[place.id]
	if type(a) == "table" and level >= (a.lo or level) and level <= (a.hi or level) then return "answered", a end
	if s.shown[place.id] == level then return "shown" end
	return nil
end

-- Keep the player's answer (how: "go" or "later") for the place and its band of levels.
local function answer(place, how)
	local level = ns.Lookup.PlayerInfo().level
	if not level then return end
	local lo, hi = NSC.Band(place, level)
	store().answered[place.id] = { lo = lo, hi = hi, how = how }
end

-- The guide Go switches to for a place, and whether the open guide is outgrown: the place's zone guide for the level
-- (NSC.ZoneGuide) when it is not the open guide, and the place is in another zone than the open guide's or the open
-- guide is outgrown. nil (no switch) else. -> id, outgrown
function NSC.SwitchTo(place)
	-- The guide for the level (Places.LevelGuide) is a guide to switch to by itself: the open one is behind the character.
	if place and place.kind == "guide" then return place.guide, true end
	local E = ns.Engine
	local g = E.GetGuide and E.GetGuide()
	local id = NSC.ZoneGuide(place)
	if not (g and id and id ~= g.id) then return nil end
	local outgrown = E.Outgrown(g, ns.Compat.GetPlayerInfo())
	if not outgrown and g.zone == place.map then return nil end
	return id, outgrown
end

-- Open the guide a switch goes to. A guide the character is past is done with: its tab takes the new guide, as the end
-- of a guide hands on (Engine.StartNext), so Autopilot leaves no outgrown tabs behind and a full row of tabs never stops
-- the switch (Engine.OpenTab refuses a seventh tab). While the open guide still fits, another zone's guide opens in a tab
-- of its own, or in the open tab when there is no room. Back opens the old guide the same way (`past` true): the tab it
-- left, or its own tab when it is still open. -> true when the guide is open
function NSC.OpenGuide(id, past)
	local E = ns.Engine
	if not past and E.OpenTab and E.OpenTab(id) then return true end
	return E.SetGuide ~= nil and E.SetGuide(id) == true and E.GetGuide and E.GetGuide() ~= nil and E.GetGuide().id == id
end

-- Go for a place the guide's own arrow already leads into: no trip. A point or trip that holds the arrow lets go, so the
-- arrow is on the guide (the player's word, recorded by the Course).
local function goGuide(place)
	local Nav = ns.Nav
	local function apply()
		if Nav.BackToGuide then Nav.BackToGuide(true) end
		return true
	end
	if ns.Course then
		ns.Course.Move("player", "guide", place, "Go on the Next stop card: the guide's own arrow already leads into the zone", apply, function() return false end)
	else
		apply()
	end
	ns.Print(format(L["The guide's own arrow already leads into %s. It stays on the guide."], place.name))
	local T = CT()
	if T and T.Hide then T.Hide() end
	return true
end

-- A stop's key: the NPC, so one giver is one stop.
local function stopKey(s) return tostring(s.npc or s.name) end

-- One leg of a trip: the arrow to `stop`. A giver's stop (`pickUp`) is a trip the owner ends ("owner": the arrival does
-- not end it, NSC.Hold does once the quests are taken); the place itself ends at the arrival. -> Nav's target, or nil
function NSC.Leg(stop, pickUp)
	local Nav = ns.Nav
	local target = Nav.SetTarget(stop.map, stop.x, stop.y, stop.name, stop.f)
	if not target then return nil end
	-- A giver's stop says which quests it came for, so auto-accept takes them there (Nav.StartTrip's `gives`).
	local gives
	if pickUp then
		gives = { npc = stop.npc, quests = {} }
		for _, q in ipairs(stop.quests or {}) do gives.quests[#gives.quests + 1] = q.id end
	end
	if not Nav.StartTrip(target, stop.name, L["Next stop"], pickUp and "owner" or "arrive", nil, gives) then return nil end
	return target
end

-- The quests' titles for a line, as many as three.
local function titles(quests)
	local out = {}
	for _, q in ipairs(quests) do
		local name = q.title or ns.Names.Quest(q.id)
		if name then out[#out + 1] = name end
		if #out >= 3 then break end
	end
	if #out > 0 then return table.concat(out, ", ") end
	return #quests == 1 and L["a quest"] or format(L["%d quests"], #quests)
end

-- Seconds of walking from the player to a stop, or nil.
local function secsTo(stop)
	local at, cost = ns.PlayerPoint(), ns.DirectTravelCost
	return at and cost and cost(at, stop) or nil
end

-- The player reached the stop the trip is at: say what to pick up there. Once for each stop.
local function arrive(t)
	if t.arrived then return end
	t.arrived = GetTime()
	ns.Notice(format(L["At %s: pick up %s."], t.stop.name, titles(ns.NextStop.Places.Live(t.stop.quests))))
end
ns.On("NAV_ARRIVED", function(target)
	if trip and trip.stop and trip.target == target then arrive(trip) end
end)

-- Whether the stop is done: its quests are taken, or the player has been there for NSC.STOP_WAIT seconds, or has left.
-- The arrow's own arrival is not the only sign of being there: a giver on another floor may never count as reached.
-- Reached and left with quests still to take: the giver was not there, or the player said no to them. Either way those
-- quests count for no place again at this level (Places.Left), so no look and no trip sends the player back for them.
local function stopDone(t)
	local Places = ns.NextStop.Places
	local live = Places.Live(t.stop.quests)
	if #live == 0 then return true end
	local secs = secsTo(t.stop)
	if not t.arrived and secs and secs <= NSC.AT_SECS then arrive(t) end
	if not t.arrived then return false end
	local done = GetTime() - t.arrived > NSC.STOP_WAIT or (secs ~= nil and secs > NSC.LEFT_SECS)
	if done then Places.Left(live) end
	return done
end

-- The stop is done: the arrow goes to the next giver of the place that still has quests, or the trip ends there.
-- The next leg is the move of whoever started the trip (t.who): a trip by itself waits while the player cannot act.
local function nextStop(t)
	local Nav = ns.Nav
	local who = t.who or "player"
	local waits = ns.Course and ns.Course.TripWaits(who)
	if waits and waits ~= "back" then return end
	t.seen[stopKey(t.stop)] = true
	for _, s in ipairs(ns.NextStop.Places.Stops(t.place, t.stop)) do
		if not t.seen[stopKey(s)] then
			local target
			local function apply()
				target = NSC.Leg(s, true)
				return target ~= nil
			end
			local moved
			if ns.Course then
				moved = ns.Course.Move(who, "trip", t.place, "Next stop: the next pick-up", apply, function() return Nav.Trip and Nav.Trip() ~= nil end)
			else
				moved = apply()
			end
			if not moved then break end
			t.stop, t.target, t.arrived = s, target, nil
			return
		end
	end
	trip = nil
	Nav.EndTrip(true)
end

-- Who asks for a trip, and the Course's words for it. Only the card's Go is the player's word, which the Course never
-- refuses; a trip by itself and a trip that goes on after the guide's goal are the "trip" planner's, which another
-- planner holding the arrow, or the player's Back (Course.BackHolds), can refuse.
local ASKS = {
	card = { who = "player", why = "Go on the Next stop card" },
	auto = { who = "trip", why = "Next stop went by itself (Autopilot, hands off)" },
	resume = { who = "trip", why = "Next stop went on after the guide's goal on the way" },
}

-- rate: the place's percent of a level for each minute (an entry's rate), or nil. With a guide to switch to, Go opens
-- it and its arrow leads: no trip. by: who asks (ASKS: "card", the default, "auto" or "resume"). was: the trip that
-- goes on ("resume"): its planner stays (a trip the player's Go began is still the player's), and the givers it already
-- led to are not led to again.
-- -> true, how ("switch" | "guide" | "trip"), the guide left (for "switch"), or false
local function go(place, rate, by, was)
	local ask = ASKS[by or "card"]
	local who = was and was.who or ask.who
	local seen = was and was.seen or {}
	local E = ns.Engine
	-- A trip that goes on after the guide's goal only goes on: it never opens another guide behind the Course's back.
	local switch, past
	if by ~= "resume" then switch, past = NSC.SwitchTo(place) end
	if switch and ns.GuideLog then ns.GuideLog.Because("Go on the Next stop card: the place is in another zone, or the open guide is outgrown") end
	local left = switch and E.GetGuide and E.GetGuide()
	if switch and NSC.OpenGuide(switch, past) then
		local T = CT()
		if T and T.Hide then T.Hide() end
		return true, "switch", left and left.id
	end
	local Nav = ns.Nav
	if place.viaGuide and Nav then return goGuide(place), "guide" end
	if not (Nav and Nav.SetTarget and Nav.StartTrip) then return false end
	-- The trip takes the player to each giver of the place's quests, so Go delivers what the card names (NSC.Leg).
	local first
	for _, s in ipairs(ns.NextStop.Places.Stops(place, place)) do
		if not seen[stopKey(s)] then
			first = s
			break
		end
	end
	local function start()
		local target = NSC.Leg(first or place, first ~= nil)
		if not target then return false end
		trip = { place = place, rate = rate, target = target, stop = first, seen = seen, who = who }
		return true
	end
	-- Go is the player's word: the Course records it and never refuses it (Core/Course/Course.lua).
	local started
	if ns.Course then
		started = ns.Course.Move(who, "trip", place, ask.why, start, function() return Nav.Trip and Nav.Trip() ~= nil end)
	else
		started = start()
	end
	if not started then return false end
	if not holding then holding = ns.NewTicker(NSC.HOLD_EVERY, NSC.Hold) end
	local T = CT()
	if T and T.Hide then T.Hide() end
	return true, "trip"
end

function NSC.Stops(place)
	local A = ns.Advice
	local most, stops, seen, list = A and A.STOPS or 3, { place.name }, { [place.name] = true }, {}
	for _, q in ipairs(place.quests or {}) do
		if q.giver and q.giver.name and (q.xp or 0) > 0 then list[#list + 1] = q end
	end
	table.sort(list, function(a, b)
		if a.xp ~= b.xp then return a.xp > b.xp end
		return (a.id or 0) < (b.id or 0)
	end)
	for _, q in ipairs(list) do
		if #stops >= most then break end
		local name = q.giver.name
		if not seen[name] then seen[name], stops[#stops + 1] = true, name end
	end
	return stops
end

function NSC.Change(e, stay)
	local A, NS = ns.Advice, ns.NextStop
	local wp, secs = guideStop()
	local says = wp and wp.label and (secs and A and L["%s, %s away"]:format(wp.label, A.Span(secs)) or wp.label) or nil
	local reason = { code = "nothing" }
	if e.reason == NS.LEAVE then
		reason = { code = "pays", ratio = stay and stay.rate and stay.rate > 0 and e.rate and e.rate / stay.rate or nil }
	end
	local p = e.place
	return { size = "course", source = "nextstop", guide = says, stops = NSC.Stops(p), reason = reason,
		place = p.id, secs = secs, guideStep = wp and wp.stepIndex, guideGoal = wp and wp.goalIndex,
		where = p.map and p.x and p.y and { map = p.map, x = p.x, y = p.y, f = p.f, label = p.name } or nil }
end

function NSC.Model(e, stay)
	local place, NS = e.place, ns.NextStop
	local m = { kind = NSC.KIND, icon = NSC.ICON, iconColor = "accent", titleColor = "text", head = L["NEXT STOP"] }
	local A, change = ns.Advice, NSC.Change(e, stay)
	local advice = A and A.On() and change or nil -- the advisor's words lead the card (fork.betterWay)
	m.where = A and A.Where(change) -- the place's name opens the map there (UI/AdviceLink.lua)
	if place.kind == "dungeon" then
		m.title = format(L["Go do %s now"], place.name)
		m.giver = format(L["%d quests inside are ready for you. About %.0f%% of a level in %s, not counting kills."], place.count or e.quests, e.xp, ns.Advice.Span(e.minutes * 60))
	else
		m.title = format(L["Go to %s"], place.name)
		local where = place.kind == "zone" and place.name or format(L["%s, in %s"], place.name, place.zone)
		local time = ns.Advice.Span(e.minutes * 60)
		if e.quests == 1 then
			m.giver = format(L["1 quest for your level at %s. About %.0f%% of a level in %s."], where, e.xp, time)
		else
			m.giver = format(L["%d quests for your level at %s. About %.0f%% of a level in %s."], e.quests, where, e.xp, time)
		end
	end
	if e.reason == NS.LEAVE then
		-- "It pays 1.8 times the XP a minute of staying here": the gain, in the advisor's colour (UI/AdviceStyle.lua).
		local why = advice and A.Why(advice)
		m.route = why and UI.AdviceStyle.Gain(why) or L["This pays much better than staying here."]
	else
		m.route = L["Nothing near you pays more for the time."]
	end
	m.why = m.route -- the reason alone, for the notice of a trip that went by itself (NSC.Auto)
	local switch, outgrown = NSC.SwitchTo(place)
	local to = switch and ns.Guides.Get(switch)
	if to then
		local E = ns.Engine
		local from = E.GetGuide()
		if outgrown then
			m.route = format(L["You have outleveled %s. Go opens %s, the guide for your level there."], from.title or from.id, to.title or to.id)
		else
			m.route = m.route .. " " .. format(L["Go opens %s, the guide for your level there."], to.title or to.id)
		end
	end
	if place.viaGuide and not switch then m.route = m.route .. " " .. L["The guide's own arrow is on the way in, so Go keeps it."] end
	-- The advisor: what the guide says and the better way lead the card (fork.betterWay).
	local says, better = advice and A.Says(advice), advice and A.Better(advice)
	if better then m.giver = UI.AdviceStyle.Gain(better) .. ". " .. m.giver end
	if says then m.giver = says .. ". " .. m.giver end
	m.advice, m.said = change, advice ~= nil
	m.act = { label = L["Go"], tip = L["The arrow leads you to this stop."], run = function()
		if A then A.Answer("take", nil, m.logged) end
		local ok = go(place, e.rate)
		if ok then answer(place, "go") end
		return ok
	end }
	-- Later and the close button: the answer holds for the zone's levels, so the card does not come back at the next level.
	m.later = { label = L["Later"], tip = L["Not now. The card does not ask about this stop again at your levels here."], run = function() answer(place, "later") end }
	m.off = { label = L["Turn these off"], tip = L["Stops every Next stop card. Settings > Guide > Automation > Autopilot turns them back on."], run = function()
		if A then A.Answer("skip", nil, m.logged) end
		return turnOff()
	end }
	return m
end

-- Autopilot is not a condition: with it off the card asks once with its reason, and Go switches the guide and the route
-- together (the routing review of 2026-12-02, finding 8). With it on, NSC.Look hands the same answer over by itself.
function NSC.Enabled()
	local E = ns.Engine
	return ns.Get("behavior.nextStop") == true and E ~= nil and E.IsLeveling ~= nil and E.IsLeveling() == true
end

-- Party keeps one route (Quests/PartyRoute.lua): with a party member nearby a trip or a guide switch is the party's
-- choice, so Next stop asks, as with Autopilot off.
function NSC.PartyAsks()
	return ns.PartyRoute ~= nil and ns.PartyRoute.Together()
end

-- Whether Autopilot hands an outgrown guide over by itself: Next stop is on, its hands are off (Core/Hands.lua) and the
-- character is not on Hardcore. The switch then comes with its notice and Back (NSC.Auto), so the guide window's
-- outleveled banner, Jump or Stay, is a question already answered and stays quiet: one answer to one question.
-- leveling: true when the caller already knows the guide in question is a leveling guide (the login's pick, with no
-- guide open yet); else the open guide must be one (NSC.Enabled).
function NSC.HandsOver(leveling)
	local FX = ns.FastestXP
	if not (ns.Get("behavior.nextStop") == true and FX and FX.On() and ns.Hands and ns.Hands.On() and not FX.Hardcore()) then return false end
	if NSC.PartyAsks() then return false end
	return leveling == true or NSC.Enabled()
end

-- Whether the guide leads on here: it still fits the character's level and its own arrow is in the zone the player
-- stands in (Course.Standing.Leads). Its order is then the plan, however far its next goal is: the card is for a
-- guide with nothing here (outgrown, or its next goal in another zone).
function NSC.GuideLeads()
	local E, C = ns.Engine, ns.Compat
	local g = E and E.GetGuide and E.GetGuide()
	local wp = g and E.GetWaypoint and E.GetWaypoint()
	return (ns.Course.Standing.Leads(g, C.GetPlayerInfo(), wp, C.GetUnitZone and C.GetUnitZone("player"), E))
end

-- The zone the open guide plays in, while the guide fits the level (Course.Standing.Fits: in its range or at its top
-- level), else nil: the guide the player chose is the plan another zone has to beat (Core/NextStop.lua, state.guideMap).
function NSC.GuideZone()
	local E, C = ns.Engine, ns.Compat
	local g = E and E.GetGuide and E.GetGuide()
	if not (g and g.zone) then return nil end
	local St = ns.Course.Standing
	return St.Fits(St.Level(g, C.GetPlayerInfo())) and g.zone or nil
end

local function hideOurs()
	local T = CT()
	if T and T.current and T.current.kind == NSC.KIND then T.Hide() end
end

-- Writes what a look saw and decided to the log (Core/NextStopLog.lua), for the routing report.
local function note(why, ctx, shown)
	local Log = ns.NextStopLog
	if Log then Log.Look(why, ctx, shown) end
end

-- Back on a trip that went by itself: the arrow is the guide's again (a trip), or the guide Go left opens again (a
-- switch, at the step it was left at). The answer for the place holds for its levels, so it does not come back.
function NSC.Back(place, how, from)
	local Nav = ns.Nav
	local ok
	if how == "switch" then
		ok = from ~= nil and NSC.OpenGuide(from, true) or false
		-- The guide Go left opens again: the player's Back as much as the banner's (Course.Back).
		if ns.Course then ns.Course.Back("Back on the Next stop notice: the guide it left opens again") end
	else
		trip = nil
		-- A trip that waits for the guide's goal holds no arrow: Nav has nothing to end, and tells the Back all the same.
		if Nav and Nav.BackToGuide then
			Nav.BackToGuide()
			ok = true
		end
	end
	answer(place, "back")
	local T = CT()
	if T and T.Hide then T.Hide() end
	return ok
end

-- The notice of a trip that went by itself: the card's own words (the reason, Model's `why`) in the past tense, with Back.
local function autoModel(m, place, how, from, outgrownTitle)
	local E = ns.Engine
	m.kind, m.quiet, m.hideAfter, m.off = NSC.AUTO_KIND, true, NSC.AUTO_SECONDS, nil
	m.title = format(L["Heading to %s"], place.name)
	m.route = outgrownTitle and format(L["You have outleveled %s."], outgrownTitle) or m.why
	if how == "switch" then
		local to = E.GetGuide and E.GetGuide()
		if to then m.route = m.route .. " " .. format(L["Opened %s, the guide for your level there."], to.title or to.id) end
	end
	m.act = { label = L["Back"], tip = L["Ends the trip. The arrow goes back to the guide, and a guide it switched from opens again."], run = function() return NSC.Back(place, how, from) end }
	m.later = { label = L["Got it"], run = function() end }
	return m
end

-- Hands off with Autopilot (Core/Hands.lua): the card's Go, taken by itself with the same gates, and a notice with Back
-- in place of the card. Not for a Hardcore character, and not over a trip or a point the player has. The answer for the
-- place is kept as the card's Go is, so one place gets one trip for its levels. -> true when the trip went.
function NSC.Auto(top, stay, level, zone, ctx)
	local Nav = ns.Nav
	-- A trip by itself never starts while the player is dead, on a flight, in an instance or otherwise cannot act, whether
	-- or not the switches that hold the cards (Core/FlightHold.lua, Core/Busy.lua) are on: no card is there to wait.
	local blocked = ns.Course and ns.Course.Busy()
	if blocked then
		note("no trip by itself: you cannot act now (" .. blocked .. "), it looks again in a few seconds", ctx)
		return false
	end
	if trip or (Nav and ((Nav.Trip and Nav.Trip()) or (Nav.IsOverride and Nav.IsOverride()))) then
		note("no trip by itself: a trip or a point of yours is on", ctx)
		return false
	end
	local m = NSC.Model(top, stay) -- before the trip: its words are of the plan as it stood
	local E = ns.Engine
	local _, outgrown = NSC.SwitchTo(top.place)
	local open = outgrown and E.GetGuide and E.GetGuide()
	local ok, how, from = go(top.place, top.rate, "auto")
	if not ok then
		note("the trip by itself did not start (the arrow is held, or the place cannot be led to)", ctx)
		return false
	end
	answer(top.place, "go")
	store().shown[top.place.id] = level
	lastCard = { at = GetTime(), level = level, zone = zone }
	local T = CT()
	if how ~= "guide" and T and T.ShowCard then
		autoModel(m, top.place, how, from, open and (open.title or open.id) or nil)
		if T.ShowCard(m) and ns.Advice then
			m.logged = ns.Advice.Told(m.advice, m.said)
			ns.Advice.Answer("take", nil, m.logged)
		end
	end
	note("the trip went by itself (hands off)", ctx, true)
	return true
end

-- What a look does with the places: rank them, and show, hand over or say why not.
local function rank(places, here, gwp, secs, ctx, levelGuide)
	local T = CT()
	local Places, NS = ns.NextStop.Places, ns.NextStop
	if not places then return note("no places built", ctx) end
	local p = ns.Lookup.PlayerInfo()
	-- The plan the player is on (the open guide from its live step, the log's quests here) is what a place must beat:
	-- nothing to pick up here is not nothing to do here (the report of 2026-12-02 left a guide on pace and 20 log quests).
	local state = { level = p.level, hardcore = ns.FastestXP.Hardcore(), group = GetNumGroupMembers and GetNumGroupMembers() or 1,
		dungeons = ns.Get("behavior.dungeons"), here = here, guideMap = NSC.GuideZone(), plan = Places.Plan(secs), levelGuide = levelGuide }
	local r = NS.Rank(state, places)
	ctx.level, ctx.hardcore, ctx.group, ctx.dungeons, ctx.here, ctx.places, ctx.ranking = state.level, state.hardcore, state.group, state.dungeons, here, places, r
	ctx.plan = state.plan
	local top = r.top
	if top and top.reason == NS.STAY and top.place.kind == "plan" then
		note("no card: going on with the guide and your log pays enough; another place must pay 1.5 times as much", ctx)
		return hideOurs()
	end
	if not top or top.reason == NS.STAY then note("no card: staying here pays the most", ctx) return hideOurs() end
	if top.reason == NS.GUIDE then note("no card: no other zone pays enough more than the open guide's own zone", ctx) return hideOurs() end
	ctx.key = format("%d:%s", p.level, tostring(top.place.id))
	local heard, a = NSC.Heard(top.place, p.level)
	ctx.told = heard ~= nil
	if heard == "answered" then
		return note(format("no card: you answered (%s) for this place, good for levels %d to %d", a.how, a.lo, a.hi), ctx)
	end
	if heard == "shown" then return note("no card: this place was shown at this level", ctx) end
	local cur = T.current
	if cur and cur.kind ~= NSC.KIND then return note("no card: another card is showing", ctx) end
	-- The ranking moves as the player walks: one card for a place, then a wait, so two places do not take turns.
	local zone = ns.Compat.GetUnitZone and ns.Compat.GetUnitZone("player")
	if lastCard and lastCard.level == p.level and lastCard.zone == zone and GetTime() - lastCard.at < NSC.GAP then
		return note(format("no card: another place was shown %d s ago", math.floor(GetTime() - lastCard.at)), ctx)
	end
	-- Autopilot with its hands off: the card's Go by itself, never for a Hardcore character (Core/Hands.lua), and never
	-- a dungeon trip while the dungeon offer is on (UI/DungeonOffer.lua): a group run is the group's choice, so it asks.
	local askDungeon = top.place.kind == "dungeon" and ns.Fork.On("dungeonOffer")
	-- With a party member nearby it asks too (NSC.PartyAsks).
	if ns.Hands.On() and not state.hardcore and not askDungeon and not NSC.PartyAsks() then return NSC.Auto(top, r.stay, p.level, zone, ctx) end
	-- The guide for the level is said on the guide window's banner, as an outlevelled guide is (GUIDE_OUTLEVELED), with
	-- its Jump and its close for Stay: shown once for each level, so Stay holds until the next one.
	if top.place.kind == "guide" then
		lastCard = { at = GetTime(), level = p.level, zone = zone }
		store().shown[top.place.id] = p.level
		ns.Fire("GUIDE_OUTLEVELED", top.place.from, top.place.guide)
		return note("the guide for your level is suggested on the guide window's banner", ctx, true)
	end
	local m = NSC.Model(top, r.stay)
	if T.ShowCard(m) then
		lastCard = { at = GetTime(), level = p.level, zone = zone }
		store().shown[top.place.id] = p.level
		if ns.Advice then m.logged = ns.Advice.Told(m.advice, m.said) end
		note("card shown", ctx, true)
	else
		note("the card was refused", ctx)
	end
end

function NSC.Look()
	if not NSC.Enabled() then note("off") return hideOurs() end
	local T = CT()
	if not (T and T.ShowCard) then return note("waiting: no card to show") end
	-- The cards' one rule (Busy.CardWaits): hidden or paused, combat, a flight, the player cannot act, or another card.
	local wait = ns.Busy.CardWaits(NSC.KIND)
	if wait then return note("waiting: " .. wait .. ", it looks again later") end
	-- The guide's own arrow is near, or the guide leads on in this zone: its work is here.
	local gwp, secs = guideStop(true)
	local ctx = { guideSecs = secs }
	local Places, NS = ns.NextStop.Places, ns.NextStop
	-- Past the open guide's levels, the guide for the level is weighed against it, however near its arrow is; and an
	-- outgrown guide's near arrow is no reason to stay quiet, since the card is how an outgrown guide hands over
	-- (NSC.SwitchTo). The real-data evenings of 2026-12-02: 185 of 187 looks of a level 16 on Durotar stopped here.
	local levelGuide = Places.LevelGuide()
	local open = ns.Engine.GetGuide and ns.Engine.GetGuide()
	local outgrown = open and ns.Engine.Outgrown(open, ns.Compat.GetPlayerInfo())
	if not (levelGuide or outgrown) then
		if secs ~= nil and secs < NSC.NEAR_SECS then note("no card: the guide has work here", ctx) return hideOurs() end
		if NSC.GuideLeads() then note("no card: the guide fits your level and its next goal is in this zone", ctx) return hideOurs() end
	end
	-- The player pressed Back to the guide: that holds for every place until a new level or zone (Course.Back).
	if ns.Course and ns.Course.BackHolds() then note("no card: you went back to the guide, it waits for a new level or zone", ctx) return hideOurs() end
	if not Places.Ready() then note("scanning the Codex for places", ctx) return Places.Scan(NSC.Look) end
	-- The places' trips are planned a few a frame (Core/PlanSpread.lua): twelve in one frame was a hitch of 100 ms or more.
	local guide = gwp and secs and { map = gwp.map, x = gwp.x, y = gwp.y, f = gwp.f, secs = secs } or nil
	ns.PlanSpread.Run("nextstop", function() return Places.Build(nil, guide) end, function(places, here)
		-- The frames the plans took may have started a fight, a flight or another card: the gates again.
		if not NSC.Enabled() then note("off") return hideOurs() end
		local wait = ns.Busy.CardWaits(NSC.KIND)
		if wait then return note("waiting: " .. wait .. ", it looks again later") end
		rank(places, here, gwp, secs, ctx, levelGuide)
	end)
end

-- Seconds the hand-in of finished quest q is worth on a trip whose place pays `rate` (percent of a level for each
-- minute): its XP as a percent of the level's bar, at that rate. 0 when a figure is missing.
local function worth(q, rate)
	if not (q and rate and rate > 0 and type(GetQuestLogRewardXP) == "function") then return 0 end
	local C = ns.Compat
	if not (C.IsQuestReadyForTurnIn and C.IsQuestReadyForTurnIn(q)) then return 0 end
	local ok, xp = pcall(GetQuestLogRewardXP, q)
	local lv = ns.Levels
	local bar = lv and lv.LEVEL_XP and lv.LEVEL_XP[ns.Lookup.PlayerInfo().level]
	if not (ok and type(xp) == "number" and xp > 0 and bar and bar > 0) then return 0 end
	return xp / bar * 100 / rate * 60
end

-- The guide's own arrow when it points at a quest goal (NSC.GUIDE_FIRST) within its seconds of the player, or that
-- many seconds out of the way to the trip's place; else nil. Its seconds: the While-here seconds, and for the
-- hand-in of a finished quest the time its XP is worth when that is more.
local function guideFirst(t)
	local E = ns.Engine
	local wp = E and E.GetWaypoint and E.GetWaypoint()
	if not (wp and wp.map and wp.x and wp.y and NSC.GUIDE_FIRST[wp.kind]) then return nil end
	-- A goal of the trip's own quests is the trip's work, not the guide's: the stop is done once they are taken
	-- (stopDone). Before, the trip let go for it, the arrow took it, and the trip came back once it was taken: four
	-- owners in 50 seconds for one quest (the routing report of 2026-12-02).
	if NSC.TripQuest(t, wp.quest) then return nil end
	local talk = wp.kind == "accept" or wp.kind == "turnin"
	local budget = tonumber(ns.Get(talk and "behavior.whileHereTurninSeconds" or "behavior.whileHereAimSeconds")) or 0
	if wp.kind == "turnin" then budget = math.max(budget, worth(wp.quest, t.rate)) end
	local place = t.place
	local at = { map = wp.map, x = wp.x, y = wp.y, f = wp.f }
	local near = ns.TravelCost(nil, at)
	if not near then return nil end
	if near <= budget then return wp end
	local to = { map = place.map, x = place.x, y = place.y, f = place.f }
	local after, direct = ns.TravelCost(at, to), ns.TravelCost(nil, to)
	if after and direct and near + after - direct <= budget then return wp end
	return nil
end

-- Whether quest q is one the trip picks up: the quests of the givers it walks to (place.stops; a zone place's other
-- hubs are not on the trip, so their goals still come first).
function NSC.TripQuest(t, q)
	if not (t and q and t.place) then return false end
	for _, pq in ipairs(t.place.stops or {}) do
		if pq.id == q then return true end
	end
	return false
end

-- Whether a place still has a quest to pick up: its stops' quests, or its own. A dungeon place (no quest ids) is open.
-- seen: the givers a trip already led to (stopKey -> true), which do not count.
function NSC.PlaceOpen(place, seen)
	if place and place.stops and seen then
		for _, s in ipairs(ns.NextStop.Places.Stops(place, place)) do
			if not seen[stopKey(s)] then return true end
		end
		return false
	end
	local quests = place and (place.stops or place.quests)
	if not quests or place.kind == "dungeon" then return true end
	return #ns.NextStop.Places.Live(quests) > 0
end

-- The trip and the guide: wait for a quest goal of the guide's on the way, go on once it is done.
function NSC.Hold()
	if not trip then
		if holding then holding:Cancel() end
		holding = nil
		return
	end
	local Nav = ns.Nav
	if trip.waiting then
		-- The player picked a point of their own, or it waited long enough: the trip is over.
		if Nav.IsOverride() or GetTime() - trip.waiting > NSC.WAIT_MAX then
			trip = nil
			return
		end
		-- The guide's goal must be gone for NSC.RESUME_SECS in a row: a goal that flickers does not ping-pong the arrow.
		if guideFirst(trip) then
			trip.clear = nil
			return
		end
		trip.clear = trip.clear or GetTime()
		if GetTime() - trip.clear < NSC.RESUME_SECS then return end
		-- Not while the player cannot act, whoever began the trip: it goes on once they can.
		if ns.Course and ns.Course.Busy() then return end
		-- Another planner holds the arrow for now (a step the reorder shows): the trip waits on, up to NSC.WAIT_MAX, and
		-- does not ask the Course again at every tick (Course.Blocker, the rule Course.Move refuses by).
		if ns.Course and ns.Course.Blocker(trip.who or "player", "trip") then return end
		local waited = trip
		trip = nil
		-- Its quests were taken meanwhile: nothing is left to go for. The going on is the planner's, not the player's Go,
		-- so a Back or another planner holding the arrow refuses it.
		if not NSC.PlaceOpen(waited.place, waited.seen) then return end
		if go(waited.place, waited.rate, "resume", waited) then
			ns.Notice(format(L["Back on the way to %s (Next stop)."], waited.place.name))
		elseif not (ns.Course and ns.Course.BackHolds()) then
			-- Another planner holds the arrow for now (a step the reorder shows): the trip waits on, up to NSC.WAIT_MAX.
			trip = waited
		end
		return
	end
	local on = Nav.Trip()
	-- Ended: at the place, Back to the guide, or another point.
	if not (on and on.target == trip.target) then
		trip = nil
		return
	end
	local wp = guideFirst(trip)
	if not wp then
		-- A pick-up stop is done once its quests are taken: the next giver, or back to the guide.
		if trip.stop and stopDone(trip) then nextStop(trip) end
		return
	end
	trip.waiting = GetTime()
	Nav.EndTrip()
	ns.Notice(format(L["The guide first: %s. Then the arrow goes on to %s."], wp.label or L["its next goal"], trip.place.name))
end

-- The next look: on a level up (the scan is for a level), a Recalibrate, a new zone and every NSC.EVERY seconds.
ns.On("RECALIBRATED", NSC.Look)
-- The player's Back (Nav.BackToGuide) ends the trip, the one that waits for the guide's goal too.
ns.On("NAV_BACK", function() trip = nil end)
ns.RegisterEvent("PLAYER_LEVEL_UP", function() ns.After(1, NSC.Look) end)
ns.RegisterEvent("ZONE_CHANGED_NEW_AREA", function() ns.After(1, NSC.Look) end)
ns.OnInit(function() ns.NewTicker(NSC.EVERY, NSC.Look) end)
ns.FlightHold.OnLanding(NSC.Look)

---------------------------------------------------------------------------
-- UI.RerouteCard, in this file with the Next stop card: the first-login card of a character that has played
-- (Core/Reroute.lua's pick). When HopHopQuest opened the guide that holds the character's log quests, or the guide
-- for its level past its first zones (Engine.StartingGuide: the login with no guide open, Start guide), a card on the
-- guide window says what HopHopQuest read and where the character goes on, with the choice of another guide. It is
-- the Next stop card's kind of card.
--
--   Go on here            keeps the guide; the card goes
--   Choose another guide  the guide menu (UI.ShowPicker)
--   Later                 as on every card
--
-- Due for RC.WINDOW seconds after the pick, while the guide open is the pick, and shown once for each character
-- (CharState().rerouteCard). Never in combat, while HopHopQuest is hidden, over the install window or over another card.
--
--   UI.RerouteCard.Look()                show the card when it is due
--   UI.RerouteCard.Model(pick, facts) -> card model
--       pick: Reroute.Last()'s { id, held, share, level }; facts = { level, zone, log, title }
--       log: the quests in the character's log; title: the guide's name
---------------------------------------------------------------------------

local RC = {}
UI.RerouteCard = RC

RC.KIND = "reroute"
RC.EVERY = 5 -- seconds between looks while a pick is due
RC.WINDOW = 300 -- seconds after the pick the card can still show

-- A guide's name for the card: its title, or its zone's name when the title still holds a token.
local function nameOf(g)
	local t = g and g.title
	if type(t) == "string" and t ~= "" and not t:find("{", 1, true) then return t end
	local zone = g and g.zone and ns.Compat.GetMapName(g.zone)
	return zone or L["this guide"]
end

function RC.Model(pick, facts)
	local m = { kind = RC.KIND, icon = NSC.ICON, iconColor = "accent", titleColor = "text", head = L["WHERE TO START"] }
	local log = facts.log == 1 and L["1 quest in your log"] or format(L["%d quests in your log"], facts.log)
	m.facts = facts.zone and format(L["Level %d, %s, %s"], facts.level, facts.zone, log) or format(L["Level %d, %s"], facts.level, log)
	m.title = format(L["Go on in %s"], facts.title)
	if pick.level then
		m.giver = format(L["You are past your first zones, and this guide fits level %d, so HopHopQuest opened it for you."], facts.level)
	else
		m.giver = format(L["%d of your quests are in this guide, so HopHopQuest opened it for you."], pick.held)
	end
	local done = math.floor((pick.share or 0) * 100 + 0.5)
	local back = L["Starting from your first zone would send you back for quests you left."]
	m.route = done > 0 and format(L["You have done about %d%% of it."], done) .. " " .. back or back
	m.act = { label = L["Go on here"], run = function()
		CT().Hide()
		return true
	end }
	m.more = { label = L["Choose another guide"], run = function()
		CT().Hide()
		if UI.ShowPicker then UI.ShowPicker() end
		return true
	end }
	return m
end

-- The card's look: the pick still due, the guide open is the pick, nothing in the way.
function RC.Look()
	local R, E = ns.Reroute, ns.Engine
	local pick = R and R.Last()
	if not pick or pick.told or GetTime() - pick.at > RC.WINDOW then return end
	local st = ns.CharState()
	if st.rerouteCard then return end
	local g = E and E.GetGuide and E.GetGuide()
	if not (g and g.id == pick.id) then return end
	local T = CT()
	if not (T and T.ShowCard) or ns.Busy.CardWaits() then return end
	local welcome = _G.HopHopQuestWelcome
	if welcome and welcome:IsShown() then return end
	local level = ns.Compat.GetPlayerInfo().level or 1
	local facts = { level = level, zone = ns.Compat.GetZoneText(), log = #ns.Compat.GetLogQuests(), title = nameOf(g) }
	if facts.zone == "" then facts.zone = nil end
	if T.ShowCard(RC.Model(pick, facts)) then
		pick.told = true
		st.rerouteCard = true
	end
end

ns.OnInit(function() ns.NewTicker(RC.EVERY, RC.Look) end)
