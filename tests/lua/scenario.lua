-- The scenario kit (forge_addontest::scenario): replay a player's evening against the real route code and check rules
-- on every frame. A scenario is a list of timed events (a fight, a death, a flight, quest progress, a setting
-- flipped, a click on Skip). A simulated player follows the arrow between the events. After each tick the kit
-- samples a frame (where the player is, what the arrow, the held line and the Route now strip say) and runs every
-- rule of tests/lua/scenario_rules.lua on it. A rule that finds a fault names the second and the frame.
--
--   SCN.config{ map, sx, sy }       the map the player walks on and the yards of a map percent (30 and 20 for the
--                                   3000 by 2000 yd Elwynn of the tests)
--   SCN.play{ events, seconds, quest, work }  -> result
--       seconds  how long to play (default 120)
--       dt       seconds a tick takes (default 0.5)
--       speed    yards a second on foot (default 7)
--       quest    { ["step:goal"] = quest }: the quest whose work is done at that goal
--       work     seconds the work at a goal takes (default 4); the player stands there meanwhile
--       events   { { at = seconds, kind = ..., ... } }, see EVENTS below (`party`: a member of the party, `guide`: a
--                guide opened by hand)
--       rules    names of the rules to check (default all)
--   result = { violations = { { rule, t, msg } ... }, frames = n, trace = function(from, to) -> text }
--   SCN.fuzz(seed, o) -> events     a random but repeatable list of events (o.count, o.seconds, o.kinds)
--   SCN.describe(events) -> text    the events as one line each, for a failure's message
--
-- The rules are in tests/lua/scenario_rules.lua: one `SCN.rule(name, doc, fn)` each.
local E, w = HopHopQuest.Engine, stub.world

SCN = SCN or {}
SCN.map, SCN.sx, SCN.sy = 1429, 30, 20
SCN.rules, SCN.order = {}, {}

function SCN.config(o)
	SCN.map, SCN.sx, SCN.sy = o.map or SCN.map, o.sx or SCN.sx, o.sy or SCN.sy
end

-- A rule: fn(f, h, S) -> message | nil. f is the frame just sampled, h all frames so far (f is h[#h]), S the
-- scenario state (S.closed, S.skipped, S.now).
-- A rule with `pending` (a text saying what must land first) is a promise not kept yet: it runs only where a test
-- names it (`rules = { "name" }`), so the default set stays green. The fix that keeps the promise removes `pending`.
function SCN.rule(name, doc, fn, opts)
	local pending = opts and opts.pending or nil
	if not SCN.rules[name] and not pending then SCN.order[#SCN.order + 1] = name end
	SCN.rules[name] = { name = name, doc = doc, fn = fn, pending = pending }
end

-- Yards between two points of the map, in map percent.
function SCN.yards(ax, ay, bx, by)
	local dx, dy = (ax - bx) * SCN.sx, (ay - by) * SCN.sy
	return (dx * dx + dy * dy) ^ 0.5
end

-- The key of an On the way line in f.ways and f.onTheWay: quest, step, objective and kind. Two objectives of one quest
-- in one step are two lines: keyed without the objective, one line's yards met the other line's place on the way (the
-- Elwynn Harvester Gyrostabilizer beside the player and its other camp 225 yd off the route).
function SCN.lineKey(v)
	return tostring(v.quest or "?") .. ":" .. tostring(v.step) .. ":" .. tostring(v.index or "-") .. ":" .. tostring(v.here)
end

-- A small repeatable random generator (no math.random: the seed must give the same list everywhere).
local function rng(seed)
	local s = seed % 2147483647
	if s <= 0 then s = s + 2147483646 end
	return function(lo, hi)
		s = (s * 48271) % 2147483647
		if not lo then return s / 2147483647 end
		return lo + math.floor(s / 2147483647 * (hi - lo + 1))
	end
end

local function questOf(goal) return goal and goal.quest or nil end

-- How many cards went so far (HEADS_UP_HIDDEN, UI/ClassToast.lua CT.Hide): a card that comes up after the other one
-- went, between two frames, replaced nothing (the rule no-card-over-card).
local hides, hideHooked = 0, false
local function cardHides()
	if not hideHooked and HopHopQuest.On then
		hideHooked = true
		HopHopQuest.On("HEADS_UP_HIDDEN", function() hides = hides + 1 end)
	end
	return hides
end

-- The guide of the party member the player's guide follows (Quests/PartyLink.lua), or false.
function SCN.followGuide()
	local PL, P = HopHopQuest.PartyLink, HopHopQuest.Party
	local key = PL and PL.Follows()
	local where = key and P.Where(key)
	return where and where.guide or false
end

-- What the player and the route show now.
local function sample(S)
	local wp = E.GetWaypoint()
	local held = E.HeldLine and E.HeldLine() or nil
	local D = HopHopQuest.Detour
	local f = {
		t = S.now, x = w.x, y = w.y, map = w.map,
		combat = stub.inCombat and true or false,
		taxi = w.onTaxi and true or false,
		dead = S.dead and true or false,
		-- The player is not following the arrow (a walk of its own, standing, a fight, a flight, dead), or a setting just
		-- changed (the route looks again, and the arrow can blink for a frame: see the fuzz test's notes).
		free = (S.wander or S.fight or S.flight or S.dead or (S.standUntil and S.now < S.standUntil) or (S.settingAt and S.now - S.settingAt < 3)) and true or false,
		blocked = E.Blocked and E.Blocked() or false,
		-- The live step waits for a party member (Engine.GroupWaits, the party's wait of Quests/Party.lua).
		groupWait = E.GroupWaits and E.GroupWaits() or false,
		-- The party keeps one route (Quests/PartyRoute.lua): a party member is nearby; partyQuests, the quests they have.
		partyRoute = false,
		step = E.GetStepIndex(),
		live = E.GetLiveStep and E.GetLiveStep() or nil,
		-- The active guide, and the guide of the party member it follows (Quests/PartyLink.lua; false: none heard).
		guide = E.GetGuide() and E.GetGuide().id or false,
		followGuide = SCN.followGuide(),
		-- How many steps of the active guide are stored as the player's own skips (Engine.SkippedSteps).
		handSkips = E.SkippedSteps and #E.SkippedSteps() or 0,
		autopilot = HopHopQuest.Hands and HopHopQuest.Hands.On() or false,
		strip = D and D.Line() ~= nil or false,
	}
	local near = HopHopQuest.PartyRoute and HopHopQuest.PartyRoute.Near()
	if near then
		f.partyRoute, f.partyQuests, f.partyNeed = true, {}, {}
		for _, m in ipairs(near) do
			for q, counts in pairs(m.quests or {}) do
				f.partyQuests[q] = true
				-- A member nearby is not done with the quest's objectives.
				for _, c in ipairs(counts) do
					if c[1] < c[2] then f.partyNeed[q] = true end
				end
			end
		end
	end
	-- The On the way lines the group waits for (Engine.PartyLineGoals): who the wait names for each with their count,
	-- and whether the party panel's row of that member says it (Party.Roster's needs).
	for _, goal in ipairs(E.PartyLineGoals and E.PartyLineGoals() or {}) do
		local P, rows = HopHopQuest.Party, {}
		for _, row in ipairs(P.Roster()) do rows[row.name] = row end
		for _, who in ipairs(P.Waiting(goal) or {}) do
			local said = false
			for _, n in ipairs(rows[who.name] and rows[who.name].needs or {}) do
				if n.cur == who.cur and n.max == who.max then said = true end
			end
			f.lineWaits = f.lineWaits or {}
			f.lineWaits[#f.lineWaits + 1] = { name = who.name, quest = goal.quest, said = said }
		end
	end
	-- The cards and the trip: the card on the guide window (a kind such as "nextstop", "nextstopauto", "routeadvice",
	-- "reroute"), the On the way toast, the trip the arrow leads, and who started the newest trip (the Course's log:
	-- "trip" is a trip by itself, "player" one the player chose).
	local CT = HopHopQuest.UI and HopHopQuest.UI.ClassToast
	local cur = CT and CT.current
	-- A card with no kind of its own is the class quest heads-up (UI/ClassToast.lua CT.Model).
	f.card = cur and (cur.kind or "classquest") or false
	f.cardHides = cardHides()
	f.cardTitle = cur and cur.title or false
	-- The guide window's banner notice (UI/GuideFrameBanner.lua): its kind, or false.
	local GF = HopHopQuest.UI and HopHopQuest.UI.GuideFrame
	f.banner = GF and GF.BannerNotice and (GF.BannerNotice()) or false
	f.clock, f.level = GetTime(), UnitLevel("player")
	-- The quests in the log, and what a Route advice card says (UI/RouteAdviceCard.lua): the quest it names, the button
	-- that acts, whether the quest is finished and how far along it is.
	f.log = {}
	for q in pairs(w.log) do f.log[q] = true end
	local about = f.card == "routeadvice" and cur.where and cur.where.quest or nil
	if about then
		local have, need = 0, 0
		for _, o in ipairs(HopHopQuest.Compat.GetQuestObjectives(about) or {}) do have, need = have + (o.numFulfilled or 0), need + (o.numRequired or 0) end
		f.advice = { quest = about, head = cur.head, act = cur.act and cur.act.label or false, ready = HopHopQuest.Compat.IsQuestReadyForTurnIn(about) or false,
			progress = need > 0 and have / need or 0 }
	end
	local toast = _G.HopHopQuestOnTheWayToast
	f.toast = toast and toast:IsShown() and true or false
	-- The newest move a planner made since the last frame (Course log: a done move, not the player's): who and what. A
	-- fight holds every planner (the rule no-planner-move-in-combat).
	local C = HopHopQuest.Course
	local since = S.moveAt or -1
	S.moveAt = GetTime()
	f.moved = false
	for _, e in ipairs(C and C.Log and C.Log() or {}) do
		if e.at > since and e.result == "done" and e.who ~= "player" and (e.what == "aim" or e.what == "view" or e.what == "trip") then
			f.moved = e.who .. " " .. e.what
		end
	end
	local Nav = HopHopQuest.Nav
	local trip = Nav and Nav.Trip and Nav.Trip()
	f.trip = trip and true or false
	local entry = HopHopQuest.Course and HopHopQuest.Course.Last and HopHopQuest.Course.Last("trip") or nil
	local mine = HopHopQuest.Course and HopHopQuest.Course.Last and HopHopQuest.Course.Last("player") or nil
	if entry ~= S.lastAutoTrip then S.lastAutoTrip, f.autoTripStarted = entry, entry ~= nil and entry.what == "trip" and entry.result == "done" end
	if mine ~= S.lastOwnTrip then S.lastOwnTrip = mine end
	-- The bank warning's notices (Core/BankWarn.lua): how many showed, the items of the last, the items forgotten since.
	local BW = HopHopQuest.BankWarn
	f.bankShown, f.bankKey, f.bankCleared = BW and BW.shown or 0, BW and BW.key or "", BW and BW.cleared or 0
	f.hardcore = HopHopQuest.FastestXP and HopHopQuest.FastestXP.Hardcore and HopHopQuest.FastestXP.Hardcore() or false
	-- What the card weighed when it last showed (Core/NextStopLog.lua): the rate of the top place and of staying.
	local NL = HopHopQuest.NextStopLog
	local look = NL and NL.Shown and NL.Shown() or nil
	if look ~= S.lastLook then
		S.lastLook = look
		local r = look and look.ranking
		if r and r.top then
			-- The open guide's own zone (Core/NextStop.lua guideEntry): the best entry of the ranking in it.
			local NSC = HopHopQuest.UI.NextStopCard
			local zone = NSC and NSC.GuideZone and NSC.GuideZone() or nil
			local own
			for _, e in ipairs(r.ranked or {}) do
				if zone and e.place.map == zone and e.place.kind ~= "dungeon" and e ~= r.stay then own = e break end
			end
			-- What a Hardcore character may count at the place (Core/NextStop.lua work): a quest with XP, no escort, at most
			-- NS.HC_ABOVE (2) levels above the player. `counted` is what the ranking counted.
			local allowed = 0
			for _, q in ipairs(r.top.place and r.top.place.quests or {}) do
				if (q.xp or 0) > 0 and not q.escort and (q.level or 0) <= (UnitLevel("player") or 1) + 2 then allowed = allowed + 1 end
			end
			-- Quests of the place whose giver a player cannot count on: a holiday's, one no recording has shown on Forever
			-- (the Codex's `unseen`), or one whose giver a trip reached at this level and left untaken (Places.LeftIds).
			local left = {}
			local Places = HopHopQuest.NextStop and HopHopQuest.NextStop.Places
			for _, id in ipairs(Places and Places.LeftIds and Places.LeftIds() or {}) do left[id] = true end
			local closed = {}
			for _, q in ipairs(r.top.place and r.top.place.quests or {}) do
				local rec = q.id and HopHopQuest.Codex.Quest(q.id)
				local why = left[q.id] and "left" or (rec and not w.log[q.id] and ((HopHopQuest.Lookup.Holiday(rec) and "holiday") or (rec.unseen and "unseen")))
				if why then closed[#closed + 1] = ("%d (%s)"):format(q.id, why) end
			end
			-- Quests of the place that only a dungeon run finishes (Lookup.DungeonOwn): a place of the world never counts them as field work.
			local runOnly = {}
			if r.top.place and (r.top.place.kind == "hub" or r.top.place.kind == "zone") then
				for _, q in ipairs(r.top.place.quests or {}) do
					local key = q.id and HopHopQuest.Lookup.DungeonOwn(q.id)
					if key then runOnly[#runOnly + 1] = ("%d (%s)"):format(q.id, key) end
				end
			end
			-- The guide for the level (Places.LevelGuide), when the ranking weighed it: what a place in the world must beat.
			local level
			for _, e in ipairs(r.ranked or {}) do
				if e.place.kind == "guide" then level = e break end
			end
			f.newLook = { counted = r.top.quests, allowed = allowed, top = r.top.rate, stay = r.stay and r.stay.rate or nil, reason = r.top.reason, hardcore = look.hardcore,
				topMap = r.top.place and r.top.place.map, guideZone = zone, own = own and own.rate or nil, closed = closed, runOnly = runOnly,
				topKind = r.top.place and r.top.place.kind, level = level and level.rate or nil }
		end
	end
	-- Free mode (HopHopQuest_FreeMode): the tab is open, the quest pinned first, and the quests left out.
	local Free = HopHopQuest.Free
	if Free and Free.IsOn and Free.IsOn() then
		f.freeMode = true
		f.freePin = Free.Pinned and Free.Pinned() or nil
		f.freePinOpen = f.freePin ~= nil and w.log[f.freePin] ~= nil
		f.freeOut = {}
		for q, on in pairs(Free.State().out or {}) do if on then f.freeOut[q] = true end end
	end
	-- The step reorder (Engine.RoutingState): the step it shows, what it last said, and where the shown step's open goals
	-- are worked (a camp counts to its edge), for the rule that it does not hand the step back at the work.
	local RO = E.RoutingState and E.RoutingState().reorder
	if RO then
		f.reorder = { shown = RO.shown, why = RO.why }
		-- The reorder handed its step back since the last frame, and why (the Course's log: the polls after it overwrite `why`).
		local log = HopHopQuest.Course and HopHopQuest.Course.Log and HopHopQuest.Course.Log() or {}
		for i = #log, 1, -1 do
			local e = log[i]
			if e.who == "reorder" and e.result == "released" then
				if e ~= S.lastRelease then S.lastRelease, f.reorder.released = e, e.why end
				break
			end
		end
		local guide = RO.shown and E.GetGuide()
		local step = guide and guide.steps[RO.shown]
		if step then
			f.reorder.places = {}
			for _, goal in ipairs(step.goals) do
				if goal.x and goal.y and (not goal.quest or w.log[goal.quest]) then
					for _, sp in ipairs(goal.spots or { { x = goal.x, y = goal.y, r = goal.r } }) do
						f.reorder.places[#f.reorder.places + 1] = { x = sp.x, y = sp.y, r = sp.r or 0 }
					end
				end
			end
		end
	end
	-- The lines the arrow's last weigh held back as the step reorder's own (Plan.Owned), by quest, with the steps the player went
	-- back from by hand (the Course's rests "reorder:<guide>:<step>:hand"): a quest of such a step that is held back has nobody
	-- to lead it.
	f.heldBack = {}
	local aimLast = E.RoutingState and E.RoutingState().aim
	aimLast = aimLast and aimLast.last
	local rested = {}
	for _, r in ipairs(HopHopQuest.Course and HopHopQuest.Course.Rests and HopHopQuest.Course.Rests() or {}) do
		local s = r.id:match("^reorder:.+:(%d+):hand$")
		if s then rested[tonumber(s)] = true end
	end
	f.handRest = next(rested) ~= nil
	local gd = E.GetGuide and E.GetGuide()
	for _, l in ipairs(aimLast and aimLast.lines or {}) do
		if l.owned and l.quest then
			for s in pairs(rested) do
				for _, goal in ipairs(gd and gd.steps[s] and gd.steps[s].goals or {}) do
					if goal.quest == l.quest then f.heldBack[#f.heldBack + 1] = { quest = l.quest, step = s } end
				end
			end
		end
	end
	-- The strip as the window shows it (UI/RouteStrip.lua): its text, or false while hidden.
	local RS = HopHopQuest.UI and HopHopQuest.UI.RouteStrip
	local frame = RS and RS.Frame and RS.Frame()
	f.uiStrip = frame and frame:IsShown() and (frame.Text and frame.Text:GetText() or "") ~= "" or false
	-- The open window's On the way list names the held line in its first row (UI/OnTheWayList.lua).
	f.uiListHeld = HopHopQuest.UI and HopHopQuest.UI.WayNames and HopHopQuest.UI.WayNames() or false
	if wp then
		f.arrow = { key = wp.stepIndex .. ":" .. wp.goalIndex, x = wp.x, y = wp.y, step = wp.stepIndex, kind = wp.kind, quest = wp.quest, open = wp.quest ~= nil and w.log[wp.quest] ~= nil }
		-- The quest of the guide's own goal at the arrow's step and goal: the arrow must name the same one.
		local g = E.GetGuide and E.GetGuide()
		local goal = g and g.steps and g.steps[wp.stepIndex] and g.steps[wp.stepIndex].goals and g.steps[wp.stepIndex].goals[wp.goalIndex]
		f.arrow.goalQuest = goal and goal.quest or nil
		f.dist = SCN.yards(w.x, w.y, wp.x, wp.y)
	end
	-- Every pick-up row of HopHopQuest's own (Own.DUNGEON_STEP -5, a dungeon quest from the Codex; Own.NEXT_STEP -3, a later guide's accept) whose quest the one
	-- offer rule (Lookup.OfferBlock) shuts: "quest (why)". A guide's own accept is the guide's word (Own.aheadOk).
	f.offers = {}
	if E.GetWhileHereList and HopHopQuest.Lookup and HopHopQuest.Lookup.OfferBlock then
		local Lk = HopHopQuest.Lookup
		local info = Lk.PlayerInfo()
		for _, v in ipairs(E.GetWhileHereList(true)) do
			local rec = v.here == "take" and (v.step == -5 or v.step == -3) and v.quest and HopHopQuest.Codex.Quest(v.quest)
			local why = rec and Lk.OfferBlock(rec, info)
			if why then f.offers[#f.offers + 1] = ("%s (%s)"):format(tostring(v.quest), why) end
		end
	end
	-- Every quest the On the way list holds a line for (hidden rows too) or the arrow holds that Autopilot ignores
	-- (Core/OffGuide.lua: a quest taken by hand that no guide of the route plans), by quest. The one rule answers. A line shown only because the live step's own kills do all its work (`ownFree`) is fine.
	f.ignoredShown = {}
	local OG = HopHopQuest.OffGuide
	if OG and E.GetWhileHereList then
		local seen = {}
		for _, v in ipairs(E.GetWhileHereList(true)) do
			if v.quest and not seen[v.quest] and v.step == -4 and not v.ownFree and OG.Ignores(v.quest) then
				seen[v.quest] = true
				f.ignoredShown[#f.ignoredShown + 1] = tostring(v.quest)
			end
		end
	end
	-- Every quest a trip to a giver came for (Nav.StartTrip's `gives`) that the one offer rule allows and that auto-accept
	-- would still leave at that giver's window (Engine.WantsQuest): "quest (why)". The accept allow list takes what the arrow
	-- was sent for.
	f.tripLeft = {}
	local gives = trip and trip.gives
	if gives and gives.npc and HopHopQuest.Lookup and HopHopQuest.Lookup.OfferBlock and HopHopQuest.Codex then
		local Lk = HopHopQuest.Lookup
		local info = Lk.PlayerInfo()
		local was = w.units.npc
		w.units.npc = w.npcGUID(gives.npc)
		for _, q in ipairs(gives.quests or {}) do
			local rec = HopHopQuest.Codex.Quest(q)
			if rec and not Lk.OfferBlock(rec, info) and not E.WantsQuest("accept", q) then
				f.tripLeft[#f.tripLeft + 1] = ("%s (%s)"):format(tostring(q), tostring(E.AcceptRefusal(q)))
			end
		end
		w.units.npc = was
	end
	-- Every accept the loaded guide lists in its next five steps (the live one's own aside) that auto-accept would still
	-- leave at that giver's window (Engine.WantsQuest): "quest (why)". The guide takes each of them in a moment, so a
	-- level cap on the early take only sends the player back (Tauren Druid 32: quest 1111, level 36, step 27 of 25).
	f.nearLeft = {}
	local ng, live = E.GetGuide and E.GetGuide(), E.GetLiveStep and E.GetLiveStep()
	if ng and live and ng.steps then
		local was = w.units.npc
		local seen, k = {}, 0
		for i = live + 1, #ng.steps do
			local step = ng.steps[i]
			if step and k < 5 then
				k = k + 1
				for _, a in ipairs(step.goals or {}) do
					if a.t == "accept" and a.quest and a.npc and not seen[a.quest] and not a.optional and not a.group and not a.either
							and not a.limit and not a.escort and not a.minLevel and not step.when then
						seen[a.quest] = true
						w.units.npc = w.npcGUID(a.npc)
						if not E.WantsQuest("accept", a.quest) then
							local why = tostring(E.AcceptRefusal(a.quest))
							if why:find("too high", 1, true) then f.nearLeft[#f.nearLeft + 1] = ("%s (%s)"):format(tostring(a.quest), why) end
						end
					end
				end
			end
		end
		w.units.npc = was
	end
	-- Every accept of the live step that auto-accept leaves at its giver while the step waits for the player's answer to a
	-- question (Engine.AcceptHeld), with the refusal it gives: "quest (why)". The reason must name the question.
	f.heldBlamed = {}
	if ng and live and ng.steps and ng.steps[live] then
		local was = w.units.npc
		for _, a in ipairs(ng.steps[live].goals or {}) do
			if a.t == "accept" and a.quest and a.npc and E.AcceptHeld and E.AcceptHeld(a.quest) then
				w.units.npc = w.npcGUID(a.npc)
				local why = tostring(E.AcceptRefusal(a.quest))
				if not E.WantsQuest("accept", a.quest) and not why:find("held at step", 1, true) then
					f.heldBlamed[#f.heldBlamed + 1] = ("%s (%s)"):format(tostring(a.quest), why)
				end
			end
		end
		w.units.npc = was
	end
	-- The On the way list as the window reads it (Engine.GetWhileHereList with the switch on): each row's place on the
	-- way ("now", "later", "off" or "none") and leg, which row is the held line, and what the row tells the player to do
	-- (Core/WayVerdict.lua: "now", "pass", "later", "off" or "none").
	if HopHopQuest.Fork and HopHopQuest.Fork.On("onTheWayList") and E.GetWhileHereList then
		f.rows = {}
		for i, v in ipairs(E.GetWhileHereList()) do
			f.rows[i] = { way = v.way or "none", leg = v.wayLeg or 0, held = v.wayHeld == true, live = v.step == f.step, wide = v.wayWide == true,
				verdict = HopHopQuest.WayVerdict and HopHopQuest.WayVerdict.Of(v) or "none", quest = v.quest,
				-- What the party says under the row (UI.HereParty), as the window draws it.
				party = HopHopQuest.UI.HereParty and HopHopQuest.UI.HereParty(v) or nil }
		end
		-- Every line's place on the way, hidden rows too (Autopilot leaves a line off the route out of the rows), by line.
		f.ways = {}
		for _, v in ipairs(E.GetWhileHereList(true)) do
			f.ways[SCN.lineKey(v)] = v.way or "none"
		end
		-- Each objective line whose camp, the one its row measures to (the row's yards reach its centre), lies all but on the
		-- straight way to where the arrow leads, measured here with plain geometry and not by the planner: the yards the
		-- walk through the edge of that camp adds, by line. Several camps can lie at the row's yards: the line is measured by
		-- the one that adds most, so only a line whose every such camp lies on the way is named. A row whose yards match no
		-- camp (a mob seen, a camp left) is not measured.
		-- A line whose work alone costs more than the seconds limit (Own.hereWork: a later step's work at a camp smaller
		-- than the guide's own) is off the route by its work, not its walk: not measured.
		f.onTheWay = {}
		local from = wp and wp.x and wp.y and E.AlongGoal and E.GetWhileHereList(true)
		local limit = tonumber(HopHopQuest.Get("behavior.whileHereAimSeconds")) or 15
		for _, v in ipairs(from or {}) do
			local goal = v.here == "work" and v.yards and not ((v.wayWork or 0) > limit) and E.AlongGoal(v.step, v.index)
			local worst
			for _, sp in ipairs(goal and goal.spots or {}) do
				local d = SCN.yards(w.x, w.y, sp.x, sp.y)
				if math.abs(d - v.yards) < 2 then
					-- The point of the camp's edge nearest the player (inside it: the player's own place).
					local r = sp.r or 0
					local k = d > r and (d - r) / d or 0
					local ex, ey = w.x + (sp.x - w.x) * k, w.y + (sp.y - w.y) * k
					local extra = SCN.yards(w.x, w.y, ex, ey) + SCN.yards(ex, ey, wp.x, wp.y) - SCN.yards(w.x, w.y, wp.x, wp.y)
					if not worst or extra > worst then worst = extra end
				end
			end
			if worst then f.onTheWay[SCN.lineKey(v)] = worst end
		end
	end
	-- Why the arrow that takes nearby objectives last took or let go of a line (the Course's log).
	local CL = HopHopQuest.Course and HopHopQuest.Course.Last and HopHopQuest.Course.Last("aim")
	f.aimWhy = CL and CL.why or false
	if held then
		f.held = { quest = questOf(held.goal) or held.quest, secs = held.secs or 0, step = held.step, spots = held.goal and held.goal.spots, goal = held.goal, r = held.goal and held.goal.r, kind = held.kind }
		f.held.key = f.held.quest and ("q" .. f.held.quest) or tostring(held.goal)
		-- Lines the arrow took with a party member nearby (rule party-line-holds).
		if f.partyRoute and f.held.quest then
			S.partyTook = S.partyTook or {}
			S.partyTook[f.held.quest] = true
		end
		-- Where the On the way list puts the held line (Engine Own.hereWay): "now", "later", "off" or nil.
		f.held.way = E.HeldWay and E.HeldWay() or nil
	end
	-- The colour the live arrow draws (Core/Course/Colour.lua): whether its body is the detour pink now, read off the
	-- arrow's own texture, not off Nav.RGB, and what holds the arrow over the guide's goals (a corpse run, a point set by
	-- hand or a trip). Without the arrow's frames (the kit's fabricated frames) the fields stay nil.
	local A = Nav and Nav.arrow
	local body = A and (A.sheet and A.sheet:IsShown() and A.sheet or A.body)
	if body and body.GetVertexColor and HopHopQuest.Theme then
		local r, g, b = body:GetVertexColor()
		local pr, pg, pb = HopHopQuest.Theme.Color("detour")
		f.arrowPink = math.abs(r - pr) < 0.02 and math.abs(g - pg) < 0.02 and math.abs(b - pb) < 0.02
		-- The body is drawn only while the arrow travels: inside the arrival radius the dial shows the arrival ring and the body keeps its last colour.
		-- A flight hides the arrow's frame (Nav.IsHiddenState) and its body keeps the colour it had; it is drawn again
		-- on landing. The frame's own flag counts too: a body whose frame is hidden shows nothing to judge.
		f.arrowShown = (A.frame:IsShown() and (A.sheet:IsShown() or A.body:IsShown())) and true or false
	end
	-- The colours of the map's areas and the dotted line (Core/Course/Colour.lua, Course.Look), read off the pins and the route
	-- line themselves, not off the rule: the colour class of the arrow (a line), the kind of colour the areas of On the way
	-- lines (nav.hereAreas) and of the target's goal (nav.areas) wear ("pink", "arrow" or "other"; nil: none drawn), and
	-- whether the dotted line wears the pink.
	local Pins, Co, Th = HopHopQuest.Pins, HopHopQuest.Course, HopHopQuest.Theme
	if Pins and Co and Co.Colour and Th and Nav and Nav.RGB then
		local pk, ar = { Th.Color("detour") }, { Nav.RGB("arrow") }
		local function eq(c, k) return math.abs(c[1] - k[1]) < 0.02 and math.abs(c[2] - k[2]) < 0.02 and math.abs(c[3] - k[3]) < 0.02 end
		local function kind(layer)
			local out
			for _, p in ipairs(Pins.GetLayer(layer) or {}) do
				if p.areaOnly then
					local k = eq(p.color, pk) and "pink" or eq(p.color, ar) and "arrow" or "other"
					out = (out and out ~= k) and "other" or k
				end
			end
			return out
		end
		f.colourLine = Co.Colour() == "line"
		f.hereAreasKind, f.areasKind = kind("nav.hereAreas"), kind("nav.areas")
		local RL = HopHopQuest.RouteLines
		if RL and RL.WalkColor then f.walkPink = eq({ RL.WalkColor() }, pk) end
		f.ownWalkColour = type(HopHopQuest.Get("nav.walkColor")) == "table"
	end
	f.navHold = Nav and Nav.IsHeld and Nav.IsHeld() or false
	f.navPoint = Nav and ((Nav.IsOverride and Nav.IsOverride()) or (Nav.Trip and Nav.Trip())) and true or false
	f.ownArrowColour = type(HopHopQuest.Get("nav.arrowColor")) == "table"
	local Fork = HopHopQuest.Fork
	f.cues = Fork ~= nil and (Fork.On("onTheWayToast") or Fork.On("onTheWayList")) or false
	return f
end

-- The sampler for a player other than SCN.play's (the arrow player of the real-data evenings, realworld.rs).
SCN.sample = sample

-- Yards from (x, y) to the ground a held line's work is done on: the nearest edge of any of its spots (a camp counts to
-- its edge, 0 inside), else the arrow's place. A player on that ground is at the line.
function SCN.reach(f, x, y)
	local held = f.held
	local spots = held and held.spots
	-- A camp the arrow left as cleared (Engine.SpotLeft, Own.wayDwell) holds no work: it is no ground of the line, and
	-- with every camp cleared the line has none left to stand at.
	if spots and E.SpotLeft then
		local open = {}
		for _, sp in ipairs(spots) do
			if not E.SpotLeft(held.goal, sp) then open[#open + 1] = sp end
		end
		if not open[1] then return nil end
		spots = open
	end
	local best = spots and SCN.edge(spots, x, y) or nil
	if not best and f.arrow then best = math.max(0, SCN.yards(x, y, f.arrow.x, f.arrow.y) - ((held and held.r) or 0)) end
	return best
end

-- Yards from (x, y) to the nearest edge of a list of places { x, y, r } (a camp counts to its edge, 0 inside): the
-- ground of anything a planner holds, line or step. Nil with no place.
function SCN.edge(places, x, y)
	local best
	for _, pl in ipairs(places) do
		local d = math.max(0, SCN.yards(x, y, pl.x, pl.y) - (pl.r or 0))
		if not best or d < best then best = d end
	end
	return best
end

local function arrowKeyOf(f) return f.arrow and f.arrow.key or "none" end

-- One line of a frame for a failure's trace.
local function line(f)
	return ("%6.1f  at %.1f,%.1f  arrow %s%s (%s yd)  held %s  strip %s%s%s%s%s"):format(
		f.t, f.x, f.y, arrowKeyOf(f), f.arrow and f.arrow.quest and (" q" .. f.arrow.quest) or "", f.dist and ("%d"):format(f.dist) or "-",
		f.held and f.held.key or "-", f.strip and "yes" or "no",
		f.combat and "  combat" or "", f.dead and "  dead" or "", f.taxi and "  flying" or "", f.freePin and ("  pin q" .. f.freePin) or "")
end

-- EVENTS: what the kit does at `at` seconds. Each takes the state S and its own event e.
local EVENTS = {}

-- { kind = "fight", secs = 10, radius = 12 }: in combat, moving about within `radius` yards of where it began.
function EVENTS.fight(S, e)
	stub.inCombat = true
	S.fight = { untilT = S.now + (e.secs or 10), r = e.radius or 12, x = w.x, y = w.y }
end
-- { kind = "die" } / { kind = "revive" }
function EVENTS.die(S) S.dead = true; stub.inCombat = false; S.fight = nil end
function EVENTS.revive(S) S.dead = false end
-- { kind = "fly", x = 47.6, y = 20, secs = 30 }: a taxi to (x, y).
function EVENTS.fly(S, e)
	w.onTaxi = true
	S.flight = { fromX = w.x, fromY = w.y, toX = e.x, toY = e.y, t0 = S.now, secs = e.secs or 30 }
end
-- { kind = "wander", x = 47.6, y = 40, secs = 20 }: walks to (x, y) whatever the arrow says, then goes on.
function EVENTS.wander(S, e)
	S.picked = nil -- the player walked off: the reorder may hand a shown step back
	S.wander = { x = e.x, y = e.y, untilT = S.now + (e.secs or 20) }
end
-- { kind = "stand", secs = 10 }: does nothing.
function EVENTS.stand(S, e) S.standUntil = S.now + (e.secs or 10) end
-- { kind = "progress", quest = 7, n = 9 }: the first objective of the quest is at n.
function EVENTS.progress(S, e) S.picked = nil; w.progress(e.quest, e.obj or 1, e.n) end
-- { kind = "finish", quest = 7 }: the quest's work is done (a rule that sees the line go will not blame it).
function EVENTS.finish(S, e)
	S.picked = nil
	w.finish(e.quest)
	S.closed[e.quest] = S.now
	stub.fire("QUEST_LOG_UPDATE")
end
-- { kind = "abandon", quest = 7 }
function EVENTS.abandon(S, e)
	S.picked = nil
	w.log[e.quest] = nil
	S.closed[e.quest] = S.now
	stub.fire("QUEST_LOG_UPDATE")
end
-- { kind = "skip" }: the player presses the Skip that is on screen. With Autopilot on that is the Route now strip's
-- (the line goes for good); with it off it is the toast's (the line is muted near here, not for good), so only the
-- first is a promise the rule `skipped-line-stays-gone` can hold.
function EVENTS.skip(S)
	S.picked = nil
	local held = E.HeldLine and E.HeldLine()
	local q = held and questOf(held.goal)
	local forever = HopHopQuest.Hands ~= nil and HopHopQuest.Hands.On() == true
	if E.SkipHeldLine(forever) and q then
		-- Either skip lets the line go on purpose (`pressed`); only the strip's goes for good (`skipped`).
		S.pressed = S.pressed or {}
		S.pressed[q] = S.now
		if forever then S.skipped[q] = S.now end
	end
end
-- { kind = "click" }: the player clicks the goal the guide's arrow leads to while the arrow holds a line it took (a click on
-- the goal row of the step on screen). The rule `click-holds` reads S.clicked: the line stays off until the live step changes.
function EVENTS.click(S)
	S.picked = nil
	local held = E.HeldLine and E.HeldLine()
	local q = held and questOf(held.goal)
	local gw = E.GuideWaypoint and E.GuideWaypoint()
	if not (q and gw and gw.stepIndex and E.AimGoal(gw.stepIndex, gw.goalIndex)) then return end
	S.clicked = { t = S.now, quest = q, step = E.GetLiveStep() }
	-- The click lets the line go on purpose, as a Skip does (`pressed`).
	S.pressed = S.pressed or {}
	S.pressed[q] = S.now
	S.settingAt = S.now
end
-- { kind = "back" }: the player presses Back to the guide (the banner's, the arrow's menu, the journey's: Nav.BackToGuide).
-- The rule `back-holds` reads S.back: no trip by itself and no Next stop card until a new level or map.
function EVENTS.back(S)
	S.picked = nil
	if not HopHopQuest.Nav.BackToGuide() then return end -- nothing to go back from: no Back was pressed
	S.back = { t = S.now, level = UnitLevel("player"), map = w.map }
	S.settingAt = S.now
end
-- True when every goal that counts of step i is done, not applicable or skipped (the step needs nothing more).
function SCN.stepClosed(i)
	local v = E.GetStepView(i)
	if not v then return true end
	for _, g in ipairs(v.goals) do
		if g.status ~= "done" and g.status ~= "na" and g.status ~= "skipped" and not g.optional and g.t ~= "note" then return false end
	end
	return true
end
-- { kind = "next" } / { kind = "prev" }: the player presses the guide window's step arrows (Engine.Next, Engine.Prev), a look
-- at another step than the live one. The rule `picked-step-holds` reads S.picked: that step stays on screen while the live
-- step is the same and the player does nothing else.
local function look(S, press)
	press()
	S.settingAt = S.now
	local shown, live = E.GetStepIndex(), E.GetLiveStep()
	-- A look pressed while the player walks off on their own is not held to the rule: the reorder hands a shown step back then.
	local walking = S.wander or S.fight or S.flight or S.dead or (S.standUntil and S.now < S.standUntil)
	S.picked = not walking and shown and live and shown ~= live and { t = S.now, step = shown, live = live, closed = SCN.stepClosed(shown) } or nil
end
function EVENTS.next(S) look(S, E.Next) end
function EVENTS.prev(S) look(S, E.Prev) end
-- { kind = "zone" }: the player enters a new zone. The addon places the open guide again when the quest log changed since
-- (Own.placeIfMoved): the player's own look at a step must survive it. A quest event comes first, as in play.
function EVENTS.zone(S)
	stub.fire("QUEST_LOG_UPDATE")
	stub.fire("ZONE_CHANGED_NEW_AREA")
	S.settingAt = S.now
end
-- { kind = "set", key = "behavior.fastestXp", value = true }
function EVENTS.set(S, e)
	S.picked = nil
	S.settingAt = S.now
	HopHopQuest.Set(e.key, e.value)
	stub.advance(0.05)
end
-- { kind = "call", fn = function(S) ... end }: anything else. `acts = true` says the player did it on purpose (a pin, a
-- quest left out, a quest taken): the route looks again and the arrow may turn, as after a setting.
-- A party member who runs HopHopQuest (tests/lua/stub_party.lua): `name` joins the party the first time, `on` is the
-- set of quests in their log ({ [7] = true }), `text` the addon message they send ("1|7:3/10": quest 7 at 3 of 10).
function EVENTS.party(S, e)
	local p = assert(stub.party, "the party event needs tests/lua/stub_party.lua")
	S.party = S.party or {}
	if not S.party[e.name] then
		S.party[e.name] = true
		p.join(e.name)
	end
	if e.on then p.onQuest[e.name] = e.on end
	if e.text then p.receive(e.name .. "-TestRealm", e.text) end
end

-- { kind = "guide", id = "test/way" }: the player opens a guide by hand. While their guide follows a party member's
-- (Quests/PartyLink.lua), the pick holds until that member's guide changes (the rule party-follow-waits).
function EVENTS.guide(S, e)
	S.settingAt, S.picked = S.now, nil
	E.SetGuide(e.id)
	S.handGuide = { id = e.id, lead = SCN.followGuide() }
	stub.advance(0.05)
end

function EVENTS.call(S, e)
	if e.acts then S.settingAt, S.picked = S.now, nil end
	e.fn(S)
end

SCN.EVENTS = EVENTS

-- An event with `when = name` waits for its moment after `at`: the first frame on which the condition holds.
SCN.WHEN = {
	-- the arrow holds a line and the player is within 15 yd of it
	["near-held"] = function(f) return f.held ~= nil and f.dist ~= nil and f.dist <= 15 end,
	-- a trip leads the arrow (Next stop's, or another)
	["on-trip"] = function(f) return f.trip == true end,
	-- the step reorder shows a step and the player is within 15 yd of the arrow's place
	["reorder-shown"] = function(f) return f.reorder ~= nil and f.reorder.shown ~= nil and f.dist ~= nil and f.dist <= 15 end,
}

-- Runs the rules over a frame (the last of h). Returns { { rule, t, msg } ... } for the rules that broke on it and
-- were not reported yet (`seen`).
local function check(f, h, S, names, seen, out)
	for _, name in ipairs(names) do
		local r = SCN.rules[name]
		local msg = r.fn(f, h, S)
		if msg and not seen[name] then
			seen[name] = true
			out[#out + 1] = { rule = name, t = f.t, msg = msg }
		end
	end
end

-- The rules over a list of frames made by hand (the tests of the rules themselves): frames { t, x, y, arrow, held,
-- strip, ... } in order, S = { closed, skipped }. Returns the violations.
function SCN.check(frames, S, names)
	local step, out = SCN.checker(S, names)
	for _, f in ipairs(frames) do step(f) end
	return out
end

-- The rules frame by frame, as frames come: step(f) checks f against the frames before it. A player on real maps
-- (realworld.rs) checks each frame while SCN.sx and SCN.sy are its map's. -> step, violations
function SCN.checker(S, names)
	S = S or {}
	S.closed, S.skipped = S.closed or {}, S.skipped or {}
	local h, out, seen = {}, {}, {}
	return function(f)
		h[#h + 1] = f
		S.now = f.t
		check(f, h, S, names or SCN.order, seen, out)
	end, out
end

-- One player step: where the player goes in this tick. Returns nothing; moves the world.
local function move(S, o)
	local dt, speed = o.dt, o.speed
	if S.flight then
		local fl = S.flight
		local k = math.min(1, (S.now - fl.t0) / fl.secs)
		w.moveTo(SCN.map, fl.fromX + (fl.toX - fl.fromX) * k, fl.fromY + (fl.toY - fl.fromY) * k)
		if k >= 1 then S.flight, w.onTaxi = nil, false end
		return
	end
	if S.dead or (S.standUntil and S.now < S.standUntil) then return end
	if S.fight then
		local f = S.fight
		if S.now >= f.untilT then S.fight, stub.inCombat = nil, false else
			w.moveTo(SCN.map, f.x + (S.rand(-100, 100) / 100) * f.r / SCN.sx, f.y + (S.rand(-100, 100) / 100) * f.r / SCN.sy)
			return
		end
	end
	local gx, gy
	if S.wander then
		if S.now >= S.wander.untilT then S.wander = nil else gx, gy = S.wander.x, S.wander.y end
	end
	local wp = E.GetWaypoint()
	if wp and wp.map and wp.map ~= SCN.map then wp = nil end -- an arrow on another map: the player stays
	if not gx and wp then gx, gy = wp.x, wp.y end
	if not gx then return end
	local d = SCN.yards(w.x, w.y, gx, gy)
	if d <= 5 then
		-- At the place: on the arrow's goal the quest's work is done, the player standing there meanwhile.
		if wp and not S.wander then
			local key = wp.stepIndex .. ":" .. wp.goalIndex
			local q = o.quest and o.quest[key]
			if o.byQuest and wp.quest and w.log[wp.quest] then
				-- A guide whose steps change as the log does (Free mode): the work of the quest the arrow names is done
				-- at its place, and its hand-in turns it in.
				local wq = wp.quest
				S.working = S.working or { key = key, untilT = S.now + o.work }
				if S.now >= S.working.untilT then
					S.working = nil
					-- The first end of work counts: the work done, then the hand-in.
					S.closed[wq] = S.closed[wq] or S.now
					if wp.kind == "turnin" then
						w.turnIn(wq, 100)
					else
						w.finish(wq)
					end
					stub.fire("QUEST_LOG_UPDATE")
				end
			elseif q and w.log[q] then
				S.working = S.working or { key = key, untilT = S.now + o.work }
				if S.now >= S.working.untilT then
					w.finish(q)
					S.closed[q] = S.now
					S.working = nil
					stub.fire("QUEST_LOG_UPDATE")
				end
			end
		end
		return
	end
	S.working = nil
	local step = math.min(d, speed * dt)
	w.moveTo(SCN.map, w.x + (gx - w.x) * step / d, w.y + (gy - w.y) * step / d)
end

function SCN.play(o)
	o.dt, o.speed, o.work = o.dt or 0.5, o.speed or 7, o.work or 4
	local limit = o.seconds or 120
	local S = { now = 0, closed = {}, skipped = {}, rand = rng(o.seed or 1), dead = false }
	local deadBefore = UnitIsDeadOrGhost
	UnitIsDeadOrGhost = function() return S.dead end
	local events = {}
	for i, e in ipairs(o.events or {}) do events[i] = e end
	table.sort(events, function(a, b) return a.at < b.at end)
	local nextEvent = 1
	local frames, violations, seen = {}, {}, {}
	local names = o.rules or SCN.order
	stub.advance(0.6)
	while S.now < limit do
		while events[nextEvent] and events[nextEvent].at <= S.now do
			local e = events[nextEvent]
			if e.when and not (frames[#frames] and SCN.WHEN[e.when](frames[#frames])) then break end
			nextEvent = nextEvent + 1
			assert(EVENTS[e.kind], "unknown scenario event " .. tostring(e.kind))
			EVENTS[e.kind](S, e)
		end
		move(S, o)
		stub.advance(o.dt)
		S.now = S.now + o.dt
		local f = sample(S)
		frames[#frames + 1] = f
		check(f, frames, S, names, seen, violations)
	end
	stub.inCombat, w.onTaxi, UnitIsDeadOrGhost = false, false, deadBefore
	-- What the play covered, so a test can see it was not empty: frames with a held line, with the strip, the arrow's
	-- places in order, and the quests whose work ended.
	local stats, last = { held = 0, strip = 0, combat = 0, freeMode = 0, cards = 0, asks = 0, trips = 0, places = {}, closed = {}, kinds = {}, advised = 0, heads = {}, ways = {} }, nil
	for i, f in ipairs(frames) do
		if f.held then stats.held = stats.held + 1 end
		-- The On the way list's answers for the held line, by kind ("now", "later", "off", "none").
		if f.held then stats.ways[f.held.way or "none"] = (stats.ways[f.held.way or "none"] or 0) + 1 end
		if f.reorder and f.reorder.shown then stats.reorder = (stats.reorder or 0) + 1 end
		if f.handRest then stats.handRest = true end
		if f.strip then stats.strip = stats.strip + 1 end
		if f.groupWait then stats.groupWait = (stats.groupWait or 0) + 1 end
		if f.partyRoute then stats.partyRoute = (stats.partyRoute or 0) + 1 end
		if f.lineWaits then stats.lineNeeds = (stats.lineNeeds or 0) + 1 end
		if f.followGuide and f.guide == f.followGuide then stats.followed = (stats.followed or 0) + 1 end
		for _, r in ipairs(f.rows or {}) do
			if r.party then stats.partyRows = (stats.partyRows or 0) + 1 end
		end
		if f.combat then stats.combat = stats.combat + 1 end
		if f.card then stats.cards = stats.cards + 1 end
		-- Route advice cards that came up, and the heads they carried (OFF COURSE, SLOW QUEST, MISSED PICKUP).
		local before = frames[i - 1]
		if f.advice and not (before and before.advice and before.advice.quest == f.advice.quest) then
			stats.advised = stats.advised + 1
			stats.heads[f.advice.head or "?"] = true
		end
		if f.freeMode then stats.freeMode = stats.freeMode + 1 end
		if f.card == "nextstop" or f.card == "routeadvice" then stats.asks = stats.asks + 1 end
		if f.autoTripStarted then stats.trips = stats.trips + 1 end
		if f.arrow and f.arrow.kind then stats.kinds[f.arrow.kind] = true end
		local k = arrowKeyOf(f)
		if k ~= last then stats.places[#stats.places + 1] = k; last = k end
	end
	for q in pairs(S.closed) do stats.closed[#stats.closed + 1] = q end
	-- In the order the work ended.
	table.sort(stats.closed, function(a, b) if S.closed[a] ~= S.closed[b] then return S.closed[a] < S.closed[b] end return a < b end)
	stats.places = table.concat(stats.places, " ")
	stats.clicked = S.clicked ~= nil
	return {
		stats = stats,
		events = events,
		violations = violations,
		frames = #frames,
		state = S,
		trace = function(from, to)
			local out = {}
			for _, f in ipairs(frames) do
				if f.t >= (from or 0) and f.t <= (to or limit) then out[#out + 1] = line(f) end
			end
			return table.concat(out, "\n")
		end,
	}
end

-- The violations as plain values for emit: { "rule at 12.5s: message" ... }
function SCN.report(result, around, after)
	local out = {}
	for _, v in ipairs(result.violations) do
		out[#out + 1] = ("%s at %.1fs: %s"):format(v.rule, v.t, v.msg)
		if around then out[#out + 1] = result.trace(v.t - around, v.t + (after or 2)) end
	end
	if #out > 0 then out[#out + 1] = "the events:\n" .. SCN.describe(result.events) end
	return out
end

-- A random but repeatable list of events: the same seed gives the same list. o.kinds names the kinds it may use. A kind
-- is a function in SCN.FUZZ: fn(r, at, o) -> list of events; r is the random generator (r(lo, hi) or r() in 0..1).
-- A scene adds kinds of its own (a scene's quests to pin, to leave out, to take).
SCN.FUZZ = {}
local function spot(r, o) return r(o.xlo or 44, o.xhi or 52), r(o.ylo or 30, o.yhi or 80) end
function SCN.FUZZ.fight(r, at) return { { at = at, kind = "fight", secs = r(4, 20), radius = r(5, 40) } } end
function SCN.FUZZ.die(r, at) return { { at = at, kind = "die" }, { at = at + r(5, 20), kind = "revive" } } end
function SCN.FUZZ.fly(r, at, o) local x, y = spot(r, o) return { { at = at, kind = "fly", x = x, y = y, secs = r(10, 30) } } end
function SCN.FUZZ.wander(r, at, o) local x, y = spot(r, o) return { { at = at, kind = "wander", x = x, y = y, secs = r(5, 25) } } end
function SCN.FUZZ.stand(r, at) return { { at = at, kind = "stand", secs = r(3, 15) } } end
function SCN.FUZZ.autopilot(r, at) return { { at = at, kind = "set", key = "behavior.fastestXp", value = r(0, 1) == 1 } } end
function SCN.FUZZ.skip(r, at) return { { at = at, kind = "skip" } } end
function SCN.FUZZ.next(r, at) return { { at = at, kind = "next" } } end
function SCN.FUZZ.prev(r, at) return { { at = at, kind = "prev" } } end
function SCN.FUZZ.zone(r, at) return { { at = at, kind = "zone" } } end

local FUZZ_KINDS = { "fight", "fight", "die", "fly", "wander", "wander", "stand", "autopilot", "skip" }
function SCN.fuzz(seed, o)
	o = o or {}
	local r, out = rng(seed), {}
	local kinds = o.kinds or FUZZ_KINDS
	local n, span = o.count or 8, o.seconds or 120
	for _ = 1, n do
		local at = r(2, span - 10)
		local kind = kinds[r(1, #kinds)]
		for _, e in ipairs(assert(SCN.FUZZ[kind], "unknown fuzz kind " .. tostring(kind))(r, at, o)) do out[#out + 1] = e end
	end
	table.sort(out, function(a, b) return a.at < b.at end)
	return out
end

function SCN.describe(events)
	local out = {}
	for _, e in ipairs(events) do
		local parts = {}
		for k, v in pairs(e) do if k ~= "at" and k ~= "kind" and k ~= "name" and k ~= "acts" and type(v) ~= "function" then parts[#parts + 1] = k .. "=" .. tostring(v) end end
		table.sort(parts)
		out[#out + 1] = ("%5.1fs %s %s"):format(e.at, e.name or e.kind, table.concat(parts, " "))
	end
	return table.concat(out, "\n")
end
