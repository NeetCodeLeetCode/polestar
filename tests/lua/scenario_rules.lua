-- The rules the scenario kit (tests/lua/scenario.lua) checks on every frame. One SCN.rule(name, doc, fn) each: add a
-- rule here and every scenario of every test checks it at once.
--
-- fn(f, h, S) returns a message when the frame f breaks the rule, else nothing.
--   f  the frame just sampled: t, x, y, combat, taxi, dead, free (not following the arrow), blocked, step (on screen), live (the guide's live step), autopilot, strip, arrow = { key, x, y },
--      dist (yards to the arrow's place), held = { quest, key, secs, way }, clock (the game's time), level, log = { [quest] = true },
--      advice = { quest, head, act, ready, progress } while a Route advice card is up
--   h  every frame so far (h[#h] is f)
--   S  the scenario: S.now, S.closed[quest] and S.skipped[quest] (the second the quest's work ended or was skipped)
-- A frame holds only what a player could see or what the route decided, so a rule reads like the promise it keeps.
local E = HopHopQuest.Engine

-- How near the player is to the ground of what a planner holds for "at it" to hold, in yards. Every planner hands it back
-- when the player is Reach.DEVIATE (60) yd farther from it than the nearest they came (Course/Reach.lua), so 5 yd inside
-- that is not a walk away.
SCN.AT = ((HopHopQuest.Course and HopHopQuest.Course.Reach and HopHopQuest.Course.Reach.DEVIATE) or 60) - 5
-- Seconds in which an arrow that goes A, B, A counts as flipping.
SCN.FLIP_SECS = 30

local function prev(h, n) return h[#h - (n or 1)] end

-- The ground of a line is its spots' edges (a camp counts to its edge), else its place: SCN.reach.
SCN.rule("no-release-at-target",
	"the arrow does not hand a held line back while the player stands at it and its work is not done",
	function(f, h, S)
		local p = prev(h)
		if not (p and p.held and p.arrow and not f.held) then return end
		if p.step ~= f.step then return end -- the guide moved on
		-- A line of the step on screen is the guide's own stop, not a line the arrow took (Own.hereFill). The guide reaches
		-- that step while the poll sleeps (a fight: the held line's step done before it), and the first poll after hands the
		-- line to the guide, whose arrow leads to the same place.
		if p.held.step == f.step then return end
		if f.groupWait then return end -- the group waits on the live step: the arrow goes to what a member needs (group-wait-holds)
		local q = p.held.quest
		local ended = q and (S.closed[q] or S.skipped[q] or (S.pressed and S.pressed[q]))
		if ended and ended >= p.t - 1 then return end -- done, or the player pressed Skip
		local d = SCN.reach(p, f.x, f.y)
		if d and d <= SCN.AT then
			return ("the arrow let go of %s while the player was %d yd from its ground and its work was open (%s)"):format(p.held.key, math.floor(d), tostring(f.aimWhy))
		end
	end)

-- The step reorder's step on screen is a look at a later step. Its goals' places are the step's ground: the nearest edge
-- of any of them, as the aim measures a line (Own.hereGoalEdge).
SCN.rule("reorder-keeps-the-step-at-work",
	"the step reorder does not hand its shown step back for a walk away while the player stands at one of its open goals",
	function(f, h)
		local p = prev(h)
		if not (p and p.reorder and p.reorder.shown and p.reorder.places and f.reorder) then return end
		if not (f.reorder.released or ""):find("walked away from the shown step", 1, true) then return end
		local best = SCN.edge(p.reorder.places, f.x, f.y)
		if best and best <= SCN.AT then
			return ("the reorder handed back step %d as a walk away while the player was %d yd from the ground of its open goals"):format(p.reorder.shown, math.floor(best))
		end
	end)

-- The step the reorder says it shows is the step on screen. A placement in play dropped the view and left the reorder
-- believing it still showed its step, so it never took it again (the report of 2026-12-05, Desolace: guide step 39, 43,
-- 39). Two frames in a row, so the poll that follows a done step (it hands the view back) does not count.
SCN.rule("reorder-view-holds",
	"the step the reorder says it shows is the step on screen",
	function(f, h)
		local p = prev(h)
		if not (p and f.reorder and f.reorder.shown and p.reorder and p.reorder.shown == f.reorder.shown) then return end
		-- A look the player pressed (Next, Prev) or another act of theirs: the reorder reads it in its next poll, within seconds.
		if f.free then return end
		if f.reorder.shown == f.live or f.step == f.reorder.shown or p.step == f.reorder.shown then return end
		return ("the reorder says it shows step %d, and step %d is on screen (the live step is %d)"):format(f.reorder.shown, f.step, f.live or 0)
	end)

-- The report of 2026-12-08 (Desolace, build 96e5f0cce4): the player pressed back to the live step while the reorder showed
-- the satyr step, then worked the satyrs. The arrow went to the guide's far goal between kills, for 92 s at the last one:
-- the reorder owned the step's lines (the arrow never starts a path to a stop the reorder owns) and rested the step (it
-- shows nothing of it), so nobody led them.
SCN.rule("reorder-owns-only-what-it-shows",
	"a step the step reorder rests is not the reorder's: the arrow does not hold back a line of it as the reorder's own",
	function(f)
		local h = f.heldBack and f.heldBack[1]
		if h then return ("the arrow held back quest %d as the reorder's own while the reorder rests step %d"):format(h.quest, h.step) end
	end)

SCN.rule("no-flip-flop",
	"the arrow does not go to A, then B, then back to A within a short time unless work ended in between",
	function(f, h, S)
		if not f.arrow then return end
		-- The run of frames with the same arrow place, newest first: remember where each run began.
		local runs, last = {}, nil
		for i = #h, 1, -1 do
			local k = h[i].arrow and h[i].arrow.key or "none"
			if k ~= last then runs[#runs + 1] = { key = k, from = h[i].t, last = h[i].t }; last = k end
			if #runs == 3 then break end
		end
		-- runs[1] is now's place, runs[2] the one before, runs[3] the one before that.
		if #runs < 3 or runs[1].key ~= runs[3].key or runs[1].key == runs[2].key then return end
		local leftA = runs[3].last
		-- Only the frame on which the arrow comes back to A counts, once.
		local p = prev(h)
		if not p or (p.arrow and p.arrow.key == f.arrow.key) then return end
		if f.t - leftA > SCN.FLIP_SECS then return end
		for _, at in pairs(S.closed) do if at >= leftA then return end end
		-- A Skip the player pressed on the line the arrow held sends the arrow back to the guide at once: not a flip.
		for _, at in pairs(S.pressed or {}) do if at >= leftA then return end end
		-- A player who walked off, fought, flew or stood still in between made the arrow's changes: not a flip.
		for i = #h, 1, -1 do
			if h[i].t < leftA - 1 then break end
			if h[i].free then return end
		end
		return ("the arrow went %s, %s, %s in %d s with no work done"):format(runs[3].key, runs[2].key, runs[1].key, math.floor(f.t - leftA))
	end)

-- Seconds the player's own look at a step is promised to stay (the look is the player's word until something else changes).
SCN.PICK_SECS = 120
SCN.rule("picked-step-holds",
	"a step the player looked at (Next or Prev) stays on screen while the live step is the same and the player does nothing else",
	function(f, h, S)
		local k = S.picked
		if not k or f.t - k.t > SCN.PICK_SECS then return end
		if f.live ~= k.live then S.picked = nil return end -- the guide moved on: the look ends
		-- The step looked at got done: the view follows forward to the next open step (Engine evaluate), as designed.
		if not k.closed and SCN.stepClosed(k.step) then S.picked = nil return end
		if f.step ~= k.step then
			S.picked = nil
			-- Who moved the view, from the Course's own log: the newest moves of the reorder and the placement.
			local why = {}
			for _, e in ipairs(HopHopQuest.Course and HopHopQuest.Course.Log and HopHopQuest.Course.Log() or {}) do
				if e.who ~= "player" and (e.what == "view" or e.what == "aim") and e.result == "done" then why[#why + 1] = ("%s %s: %s"):format(tostring(e.who), tostring(e.what), tostring(e.why)) end
			end
			why[#why + 1] = "reorder says: " .. tostring(f.reorder and f.reorder.why) .. (f.reorder and f.reorder.released and (" · released: " .. tostring(f.reorder.released)) or "")
			return ("the player looked at step %d (the live step is %d) and %d s later step %s was on screen with nothing else done%s"):format(k.step, k.live, math.floor(f.t - k.t), tostring(f.step),
				#why > 0 and (" (last moves: " .. table.concat(why, " | ", math.max(1, #why - 2), #why) .. ")") or "")
		end
	end)

-- Seconds after the arrow took a line in which letting it go again, with nothing changed, counts as dropping it at once.
SCN.QUICK_SECS = 3

-- The routing report of 2026-12-02 in Thunder Bluff: the arrow took a hand-in in the poll the step reorder handed its step
-- back, kept the step that was shown before, and let the line go a second later as "its step or the continent changed".
-- Only the step on screen had changed; the guide's live step had not.
SCN.rule("no-quick-line-release",
	"the arrow does not let go of a line in the seconds after it took it while its work is open, the live step is the same and the player did nothing",
	function(f, h, S)
		local p = prev(h)
		if not (p and p.held and not f.held) then return end
		-- The first frame of the run that held this line: when it was taken.
		local from
		for i = #h - 1, 1, -1 do
			if not (h[i].held and h[i].held.key == p.held.key) then break end
			from = h[i]
		end
		if not from or f.t - from.t > SCN.QUICK_SECS or f.live ~= from.live then return end
		local q = p.held.quest
		local ended = q and (S.closed[q] or S.skipped[q] or (S.pressed and S.pressed[q]))
		if ended and ended >= from.t - 1 then return end
		-- A walk of the player's own, a fight, a flight or a block in between is the player's doing; the group's wait is the party's.
		for i = #h, 1, -1 do
			if h[i].t < from.t then break end
			if h[i].free or h[i].combat or h[i].blocked or h[i].groupWait then return end
		end
		return ("the arrow let go of %s %d s after it took it, with its work open and the live step the same"):format(p.held.key, math.floor(f.t - from.t))
	end)

-- Seconds in which three refusals of one planner by the same holder count as asking again and again.
SCN.REFUSAL_SECS = 10

-- The same report: the arrow that takes lines asked the Course twice a second while the step reorder held the arrow, and
-- was refused each time. A planner asks first (Course.Blocker) and waits; a line rides on the step on screen.
SCN.rule("no-refusal-storm",
	"a planner does not ask the Course again and again while another planner holds the arrow",
	function(_, _, S)
		local C = HopHopQuest.Course
		if not (C and C.Log) then return end
		local now, count = GetTime(), {}
		S.storms = S.storms or {}
		for _, e in ipairs(C.Log()) do
			if e.result == "refused" and now - e.at <= SCN.REFUSAL_SECS then
				local k = tostring(e.who) .. " by " .. tostring(e.heldBy)
				count[k] = (count[k] or 0) + 1
				if count[k] == 3 and not (S.storms[k] and e.at - S.storms[k] <= SCN.REFUSAL_SECS) then
					S.storms[k] = e.at
					return ("the Course refused %s three times in %d s"):format(k, SCN.REFUSAL_SECS)
				end
			end
		end
	end)

SCN.rule("no-new-line-while-blocked",
	"the arrow takes no objective while the player is dead, in an instance, on a timed quest or hearthing",
	function(f, h)
		local p = prev(h)
		if f.held and not (p and p.held) and f.blocked and f.blocked ~= "flight" then
			return ("the arrow took %s while the player was blocked (%s)"):format(f.held.key, f.blocked)
		end
	end)

SCN.rule("skipped-line-stays-gone",
	"an objective the player skipped for good is never held again",
	function(f, _, S)
		local q = f.held and f.held.quest
		if q and S.skipped[q] and f.t > S.skipped[q] then return ("the arrow took quest %d again after the player skipped it"):format(q) end
	end)

-- The player's click on the guide's goal while the arrow holds a line is a no to that line (Engine.AimGoal). The user's report
-- of 2026-12-03: three clicks on the prowlers in eight seconds, each answered by the arrow taking the kidney row again.
SCN.rule("click-holds",
	"after the player clicks the guide's goal while the arrow holds a line, the arrow does not take that line again until the live step changes",
	function(f, _, S)
		local c = S.clicked
		if not (c and f.t > c.t and f.live == c.step) then return end
		if f.held and f.held.quest == c.quest then
			return ("the arrow took quest %d again %d s after the player clicked the guide's goal"):format(c.quest, math.floor(f.t - c.t))
		end
	end)

-- From the thread that shows the arrow's task in the guide window: wherever the arrow leads off the step on screen
-- (a line it took: later, passed, log or next), the strip says so, whatever the line's extra walking and whether
-- Autopilot is on or off. A Next stop or trainer trip (the trip banner), an own pin and a goal row of the step on
-- screen are not lines. Today the strip hides a line that adds under Detour.MIN_SECS (3 s).
SCN.rule("arrow-target-visible",
	"whenever the arrow leads to a line it took, the guide window says where: the strip, or the On the way list's first row",
	function(f, h)
		if not f.held then return end
		if not (HopHopQuest.Fork and HopHopQuest.Fork.On("onTheWayToast")) then return end
		-- The window draws a moment after the arrow moves: a second (two frames) of grace.
		for i = 0, 1 do
			local x = prev(h, i)
			if not (x and x.held and x.held.key == f.held.key and not x.uiStrip and not x.uiListHeld) then return end
		end
		return ("the arrow led to %s for a second and neither the strip nor the list said it"):format(f.held.key)
	end)

-- One place names each line: while the On the way list's first row names the held line, the strip does not repeat it.
SCN.rule("one-place-per-line",
	"the Route now strip and the On the way list never both name the line the arrow holds",
	function(f)
		if f.uiStrip and f.uiListHeld then return ("the strip and the list's first row both name %s"):format(f.held and f.held.key or "the held line") end
	end)

-- The On the way list and the arrow use one rule (Engine Own.hereWay over the arrow's own planner), so the list never
-- calls the line the arrow leads to off the route.
SCN.rule("on-the-way-agrees",
	"the line the arrow holds is never off the route in the On the way list",
	function(f)
		if f.held and f.held.way == "off" then return ("the arrow holds %s and the list says it is off the route"):format(f.held.key) end
	end)

-- Work whose nearest camp adds no more than SCN.ALL_BUT_ON_WAY yards to the straight walk to where the arrow leads is on the
-- way, whoever owns the guide's stop for it: a line that is one of the guide's own next stops was never weighed while the
-- step reorder was on, and read "off the route" at 155 yd on the way (the Thousand Needles report of 2026-12-04).
-- Work that alone costs more than the seconds limit is off by its work, not its walk (scenario.lua leaves it out):
-- Raptor Thieves of a later step at a camp of 2, with the guide's own camp larger, costs 183 s more there.
SCN.ALL_BUT_ON_WAY = 20
SCN.rule("work-on-the-way-is-not-off",
	"an objective line whose nearest camp adds only a few yards to the walk the arrow leads is never off the route in the On the way list",
	function(f)
		if not (f.ways and f.onTheWay) then return end
		for key, extra in pairs(f.onTheWay) do
			if extra <= SCN.ALL_BUT_ON_WAY and f.ways[key] == "off" then
				return ("%s adds %d yd to the walk and the list says it is off the route"):format(key, math.floor(extra + 0.5))
			end
		end
	end)

-- A line's place on the way holds like the arrow holds a line (Engine Own.wayKeep): once on the way it stays a little
-- past the seconds limit, and once off the route it comes back only under the limit. A line that goes on, off and on
-- again within SCN.FLIP_SECS while the player stays within SCN.STILL yards (stands or fights in place), follows the
-- arrow and the arrow leads to the same goal flips at the limit's edge (the Barrens report of 2026-12-03: with
-- Autopilot on, the Plainstrider Kidney row came and went while the player stood and the arrow led to the same goal).
-- A new goal for the arrow is a new route, and a walk can bring another spot of the line onto the way: the lines'
-- places move with either. Only a return to the same answer ("now" again, or "later" again) is a flip: a line off
-- "now" that comes back "later" found a new way.
SCN.STILL = 10
local function onWay(w) return w == "now" or w == "later" end
SCN.rule("way-holds",
	"a line of the On the way list does not go on the way, off the route and on the way again within a short time",
	function(f, h)
		if not f.ways then return end
		for key, way in pairs(f.ways) do
			if onWay(way) then
				local off = false
				for i = #h - 1, 1, -1 do
					local p = h[i]
					if f.t - p.t > SCN.FLIP_SECS or p.live ~= f.live or p.free or not p.ways then break end
					if (p.arrow and p.arrow.key) ~= (f.arrow and f.arrow.key) then break end
					if SCN.yards(p.x, p.y, f.x, f.y) > SCN.STILL then break end
					local was = p.ways[key]
					if was == "off" then off = true
					elseif was == way and off then
						return ("%s went on the way, off the route and on the way again within %d s"):format(key, math.floor(f.t - p.t + 0.5))
					elseif was == nil then break end
				end
			end
		end
	end)

-- The One On the way list reads in walking order: the held line, then the work on the way now (and the step on
-- screen's lines, and wide objectives worked as the player meets them), then each later leg in turn, then the lines not weighed yet, then the work off the route.
local function wayOrder(r)
	if r.held then return 0 end
	if r.way == "now" or r.live or r.wide then return 1 end
	if r.way == "later" then return 2 + r.leg end
	if r.way == "off" then return 1000 end
	return 500
end

SCN.rule("list-in-walking-order",
	"the On the way list's rows read in walking order: held, now, each later leg, off the route",
	function(f)
		local rows = f.rows
		for i = 2, rows and #rows or 0 do
			if wayOrder(rows[i]) < wayOrder(rows[i - 1]) then
				return ("row %d (%s, leg %d) comes after row %d (%s, leg %d)"):format(i, rows[i].way, rows[i].leg, i - 1, rows[i - 1].way, rows[i - 1].leg)
			end
		end
	end)

-- What a row tells the player to do (Core/WayVerdict.lua) is the planner's answer in one word: the row the arrow holds says
-- "now" and no other row does; a line on the way that the arrow does not hold says "pass"; a line on a later leg says
-- "later"; a line off the route or not weighed says nothing. The row "now" for a line the arrow only passes is the
-- Barrens report of 2026-12-04 turned round: two rows on the way, over the limit, with no word that said "keep walking".
local function verdictWant(r)
	if r.held then return "now" end
	if r.way == "off" then return "off" end
	if r.way == "later" then return "later" end
	if r.way == "now" or r.wide then return "pass" end
	return "none"
end
SCN.rule("row-verdict-agrees",
	"a row of the On the way list says Now only while the arrow holds it, and its other words follow the planner's place for it",
	function(f)
		for i, r in ipairs(f.rows or {}) do
			if r.verdict then
				local want = verdictWant(r)
				if r.verdict ~= want then
					return ("row %d (%s, leg %d, %s) says %s, the planner's answer is %s"):format(i, r.way, r.leg, r.held and "held" or "not held", r.verdict, want)
				end
			end
		end
	end)

-- A line of the list the arrow holds (f.held.way: the poll weighed it) is the list's first row while the list shows
-- rows (on a flight the lines wait, hidden), so the arrow and the list agree. Only one row is ever the held one.
SCN.rule("arrow-line-is-a-row",
	"the line the arrow holds is the first row of the On the way list",
	function(f)
		local rows = f.rows
		if not rows then return end
		for i, r in ipairs(rows) do
			if r.held and i ~= 1 then return ("the held line is row %d, not row 1"):format(i) end
		end
		if f.held and f.held.way and rows[1] and not rows[1].held then
			return ("the arrow holds %s and the list's first row is another line"):format(f.held.key)
		end
	end)

-- The colour of the arrow follows what it is on (Core/Course/Colour.lua), read off the arrow's own texture: pink at every
-- distance while it leads to an On the way line, and the guide's colours otherwise. The old rule blended to the near
-- colour inside 250 yd (the 26 yd report of 2026-12-02: blue on an On the way row) and kept the pink over a corpse run.
-- A frame in which the arrow has no frames, or the cues are off, or the player gave the arrow a colour of their own, says
-- nothing. A change of owner shows on the arrow's next sample: two frames of grace.
local function pinkWants(f)
	if f.arrowPink == nil or not f.cues or f.ownArrowColour or not f.arrowShown then return nil end
	-- The arrow leads nowhere (the step on screen has no place: a level wait the player looked at): there is no colour to follow.
	if not f.arrow then return nil end
	if f.navHold or f.navPoint then return false end
	if f.held and not (f.dead or f.taxi or f.blocked) then return true end
	if not f.held then return false end
	return nil
end

SCN.rule("arrow-colour-follows-owner",
	"the arrow is pink at every distance while it leads to a line it took, and not pink on a corpse run, a point set by hand, a trip or the guide's goal",
	function(f, h)
		local want = pinkWants(f)
		if want == nil or f.arrowPink == want then return end
		for i = 1, 2 do
			local x = prev(h, i)
			if not (x and pinkWants(x) == want and x.arrowPink ~= want) then return end
		end
		if want then
			return ("the arrow leads to %s, %s yd away, and is not pink"):format(f.held and f.held.key or "a line", f.dist and ("%d"):format(f.dist) or "?")
		end
		return ("the arrow is pink while it leads to %s"):format(f.navHold and "a corpse run" or f.navPoint and "a point set by hand or a trip" or "the guide's goal")
	end)

-- The colours of the map follow one rule (Core/Course/Colour.lua, Course.Look), the user's of 2026-12-03: blue is the main
-- route, the guide's goal; pink always means On the way work. The areas of the On the way lines are pink whether or not the
-- arrow is on them, the area of the line the arrow is on is pink and the guide's goal's is not, and the dotted line is pink
-- exactly while the arrow is on an On the way line. The report that started it: the player stood inside an On the way row's
-- area and it was drawn in the colour of the guide's goal. A frame in which the cues are off says nothing. A change of owner
-- shows a moment later: three frames of grace.
local function colourFault(f)
	if not f.cues or f.colourLine == nil then return nil end
	if f.hereAreasKind and f.hereAreasKind ~= "pink" then
		return ("an On the way area is drawn %s, not pink"):format(f.hereAreasKind == "arrow" and "in the main route's colour" or "in another colour")
	end
	if f.areasKind then
		if f.colourLine and f.areasKind ~= "pink" then return "the area of the On the way line the arrow is on is not pink" end
		if not f.colourLine and f.areasKind == "pink" then return "the area of the guide's goal is pink" end
	end
	if f.walkPink ~= nil and not f.ownWalkColour and f.walkPink ~= f.colourLine then
		return f.colourLine and "the dotted line is not pink while the arrow is on an On the way line" or "the dotted line is pink while the arrow is not on an On the way line"
	end
	return nil
end

SCN.rule("on-the-way-areas-are-pink",
	"the areas of On the way lines are always pink, the guide's goal's area is not, and the dotted line is pink only while the arrow is on an On the way line",
	function(f, h)
		local why = colourFault(f)
		if not why then return end
		for i = 1, 2 do
			local x = prev(h, i)
			if not (x and colourFault(x) == why) then return end
		end
		return why
	end)

-- The cards and the trip by itself (Core/Hands.lua, UI/NextStopCard.lua, UI/RouteAdviceCard.lua).
-- The bar a change of place must clear, as the user set it (Core/Bar.lua holds the addon's copy, Bar.LEAVE): a mutation of the
-- addon's number must not move the rule.
SCN.LEAVE_BAR = 1.5

-- Cards that ask the player to choose a place or a quest; "nextstopauto" is only a notice with Back.
local ASKS = { nextstop = true, routeadvice = true }

-- Every card on the guide window, not only Next stop's and Route advice's: they share one rule (Core/Busy.lua
-- Busy.CardWaits). The class quest heads-up had none, and a level-up from a kill showed it mid-fight.
SCN.rule("no-card-while-busy",
	"a card or a trip by itself does not start while the player is in combat, dead, in an instance or on a flight",
	function(f, h)
		local p = prev(h)
		local new = f.card and not (p and p.card == f.card)
		if not (new or f.autoTripStarted) then return end
		local why = f.combat and "in combat" or f.dead and "dead" or f.taxi and "on a flight" or f.blocked and tostring(f.blocked) or nil
		if why then return ("%s came up while the player was %s"):format(f.autoTripStarted and "a trip by itself" or ("the " .. f.card .. " card"), why) end
	end)

-- A fight holds every planner (the one busy rule, Engine.Busy): the arrow's takes, the step reorder and a trip by itself
-- wait until it ends, so the arrow never moves under the player's hands. The routing review of 2026-12-02, finding 9: five
-- copies of "the player is busy" read three different combat calls.
SCN.rule("no-planner-move-in-combat",
	"no planner moves the arrow, the step on screen or a trip while the player is in a fight",
	function(f, h)
		local p = prev(h)
		if f.moved and f.combat and p and p.combat then
			return ("the %s moved while the player was in combat"):format(f.moved)
		end
	end)

-- The party's wait (Quests/Party.lua, party.waitForGroup): a goal done for the player that a member still needs holds the
-- live step, and the arrow leads to what the member needs. Autopilot's planners read only the player's own state: the step
-- reorder showed a later step and the arrow took a line on the way, so the player left the member the group waited for.
-- One rule, Engine.Busy's "group wait" (Own.groupWaits), holds them all. A poll after the wait starts:
SCN.rule("group-wait-holds",
	"while the group waits on the live step, the step on screen is the live step, the arrow holds no line and no planner moves",
	function(f, h)
		local p = prev(h)
		if not (f.groupWait and p and p.groupWait) then return end
		if f.step ~= f.live then return ("the step on screen is %s while the group waits on step %s"):format(tostring(f.step), tostring(f.live)) end
		if f.held then return ("the arrow holds quest %s while the group waits"):format(tostring(f.held.quest)) end
		if f.moved then return ("the %s moved while the group waits"):format(f.moved) end
	end)

-- Party keeps one route (Quests/PartyRoute.lua, fork.partyOneRoute): with a party member nearby the step reorder shows
-- no step of its own and the arrow holds no line of a quest no member nearby has. A poll after the member comes near.
SCN.rule("party-one-route",
	"with a party member nearby, the reorder shows the guide's order and the arrow holds only lines the party shares",
	function(f, h)
		local p = prev(h)
		if not (f.partyRoute and p and p.partyRoute) then return end
		if f.reorder and f.reorder.shown then return ("the reorder shows step %s while the party keeps one route"):format(tostring(f.reorder.shown)) end
		local held = f.held
		if held and held.kind ~= "take" and held.quest and not f.partyQuests[held.quest] then
			return ("the arrow holds quest %s, which no party member nearby has"):format(tostring(held.quest))
		end
	end)

-- Party sync's wait covers the work the arrow took on the way (Own.partyLineWaits): a line the arrow took with a member
-- nearby, done for the player while that member is not done with its quest, holds the group (the way a live step's goal
-- does) until the member is done, the quest is handed in or the player goes on without them (S.goneOn).
SCN.rule("party-line-holds",
	"a line the arrow took with a party member nearby, done for the player, holds the group while that member still needs it",
	function(f, h, S)
		if S.goneOn or f.groupWait or not (f.partyRoute and f.partyNeed) or not HopHopQuest.Get("party.waitForGroup") then return end
		for q in pairs(S.partyTook or {}) do
			if S.closed[q] and f.log and f.log[q] and f.partyNeed[q] then
				return ("quest %s, a line the arrow took, is done for the player while a party member nearby still needs it, and the group does not wait"):format(q)
			end
		end
	end)

-- The On the way list's rows say what the party says of their quest, as the step's goals do (UI.HereParty).
SCN.rule("party-rows-say-the-party",
	"a row of the On the way list whose quest a party member nearby has carries the party's counts under it",
	function(f)
		if not (f.partyRoute and f.rows) then return end
		for i, r in ipairs(f.rows) do
			if r.quest and f.partyQuests[r.quest] and not r.party then
				return ("row %d (quest %s) is a quest of a party member nearby and says nothing of them"):format(i, tostring(r.quest))
			end
		end
	end)

-- The party panel says what the wait is for: a member the group waits for on a line the arrow took has that count in
-- their row (Party.Roster's needs read Engine.PartyLineViews), as a member the live step waits for has.
SCN.rule("party-panel-says-the-wait",
	"a party member the group waits for on an On the way line has that line's count in their row of the party panel",
	function(f)
		for _, w in ipairs(f.lineWaits or {}) do
			if not w.said then
				return ("the group waits for %s on quest %s, a line the arrow took, and their row of the party panel does not say what they need"):format(w.name, tostring(w.quest))
			end
		end
	end)

-- The party link (Quests/PartyLink.lua, fork.partyLink): a player whose guide follows a party member's never has it
-- switched in a fight, dead or on a flight, and a guide the player opens by hand holds until that member's guide
-- changes. A switch to the member's guide while busy, or away from the player's pick while the member's stayed, breaks.
SCN.rule("party-follow-waits",
	"a followed party member's guide opens in yours only when you are free, and your own pick holds until theirs changes",
	function(f, h, S)
		local p = prev(h)
		if not (p and f.guide ~= p.guide) then return end
		local busy = function(x) return x.combat or x.dead or x.taxi end
		if f.followGuide and f.guide == f.followGuide and busy(f) and busy(p) then
			return ("the guide switched to the party member's %s while the player was busy"):format(tostring(f.guide))
		end
		local pick = S.handGuide
		if pick and p.guide == pick.id and f.followGuide and f.followGuide == pick.lead then
			return ("the guide left the player's pick %s for %s while the party member's guide stayed"):format(pick.id, tostring(f.guide))
		end
	end)

-- Only a hand skip ignores a step (the player's rule, 2026-12-03): no step becomes the player's own skip
-- (Engine.SkippedSteps) unless the player just acted (a `call` with `acts`, a setting). The party's sync and the party
-- link's follow passed steps as hand skips before (Engine.SkipUpTo), so their quests' work was ignored for good.
SCN.rule("only-hand-skips-ignore",
	"no step is stored as the player's own skip without the player's own act",
	function(f, h, S)
		-- The count of each guide as last seen: a guide opened in play starts from none of the player's skips.
		local seen = S.handSkipsSeen or {}
		S.handSkipsSeen = seen
		local n, was = f.handSkips or 0, seen[f.guide or "-"]
		if was == nil then was = #h == 1 and n or 0 end
		seen[f.guide or "-"] = n
		if n <= was or (S.settingAt and f.t - S.settingAt <= 1.5) then return end
		return ("%d step(s) of %s became the player's own skips with no act of the player's"):format(n - was, tostring(f.guide))
	end)

-- One card at a time: a card never takes the place of another card that is still up, so a question or a notice with
-- its Back is not lost (Busy.CardWaits "card"). The class quest heads-up replaced the trip's notice before.
SCN.rule("no-card-over-card",
	"a card on the guide window never replaces another card that is still up",
	function(f, h)
		local p = prev(h)
		if p and p.card and f.card and f.card ~= p.card and (f.cardHides or 0) == (p.cardHides or 0) then
			return ("the %s card replaced the %s card"):format(f.card, p.card)
		end
	end)

-- The player's Back to the guide is a no to every planner's trip until the situation changes (Core/Course/Course.lua
-- Course.Back). The user's report of 2026-12-02: a Back on the banner, and 20 seconds later a trip by itself to another place.
SCN.rule("back-holds",
	"after the player presses Back to the guide, no trip by itself and no Next stop card start until a new level or map",
	function(f, h, S)
		local b = S.back
		if not (b and f.t >= b.t) then return end
		if f.level ~= b.level or (f.map and b.map and f.map ~= b.map) then return end
		local p = prev(h)
		local card = (f.card == "nextstop" or f.card == "nextstopauto") and not (p and p.card == f.card)
		if f.autoTripStarted or card then
			return ("%s %d s after the player pressed Back to the guide, at the same level and map"):format(f.autoTripStarted and "a trip by itself started" or "the Next stop card came up", math.floor(f.t - b.t))
		end
	end)

SCN.rule("level-guide-first",
	"past the open guide's top, the Next stop card or trip names a place in the world only when it pays Bar.LEAVE (1.5) times the guide for the level",
	function(f)
		local n = f.newLook
		if not (n and n.level) then return end
		local world = n.topKind == "hub" or n.topKind == "zone" or n.topKind == "dungeon"
		if world and n.top < n.level * SCN.LEAVE_BAR then
			return ("the card named a place in the world at %.2f a minute against %.2f for the guide for the level (bar %.2f times)"):format(n.top, n.level, SCN.LEAVE_BAR)
		end
	end)

SCN.rule("no-closed-giver",
	"the Next stop card or trip never counts a quest whose giver is not there to count on: a holiday's, one not seen on Forever yet, or one left untaken at its giver at this level",
	function(f)
		local n = f.newLook
		if n and n.closed and #n.closed > 0 then
			return ("the place named counts quests whose giver is not there to count on: %s"):format(table.concat(n.closed, ", "))
		end
	end)

-- The friend's report of 2026-12-05: Next stop sent a level 13 Hunter into Undercity to Varimathras for The Power to Destroy..., a
-- Ragefire Chasm quest worth 25.9% of a level counted as 240 s of field work. One rule, Lookup.FieldBlock.
SCN.rule("no-dungeon-quest-as-field-work",
	"the Next stop card or trip never counts a quest only a dungeon run finishes as work of a hub or zone of the world: the dungeon places count it, for a group",
	function(f)
		local n = f.newLook
		if n and n.runOnly and #n.runOnly > 0 then
			return ("the place named counts a dungeon's own quests as field work: %s"):format(table.concat(n.runOnly, ", "))
		end
	end)

SCN.rule("no-offer-before-prerequisite",
	"no row offers a quest to take that the character cannot take now: one whose prerequisite is not handed in (it may be in the log), of the other side, race or class, or a holiday's",
	function(f)
		if f.offers and #f.offers > 0 then
			return ("a row offers a quest the character cannot take: %s"):format(table.concat(f.offers, ", "))
		end
	end)

-- With Autopilot on, a quest the player took by hand that no guide of the route plans is the player's own: the work of it gets
-- no line, so the arrow never takes it and no row or pink area shows it (the Desolace report of 2026-12-05: the arrow took
-- Collect Bloodbelly Fish for quest 5386, which no guide takes). One rule, Core/OffGuide.lua. The frame names the lines
-- of such quests that the On the way list holds (hidden rows too).
SCN.rule("off-guide-pick-ignored",
	"with Autopilot on, no line of the On the way list and no line the arrow holds is the work of a quest no guide of the route plans, unless the live step's own kills do all of it",
	function(f)
		if f.ignoredShown and #f.ignoredShown > 0 then
			return ("a line of a quest no guide of the route plans is on the list: %s"):format(table.concat(f.ignoredShown, ", "))
		end
	end)

SCN.rule("trip-quests-accepted",
	"a trip to a giver for quests: auto-accept takes each quest the trip came for at that giver, when the one offer rule allows it",
	function(f)
		if f.tripLeft and #f.tripLeft > 0 then
			return ("auto-accept would leave a quest the trip came for: %s"):format(table.concat(f.tripLeft, ", "))
		end
	end)

SCN.rule("accept-names-held-question",
	"an accept the live step lists that auto-accept leaves while the step waits for the player's answer to a group or dungeon question is refused with the words \"held at step N\", never another giver",
	function(f)
		if f.heldBlamed and #f.heldBlamed > 0 then
			return ("auto-accept left an accept held by a question and gave another reason: %s"):format(table.concat(f.heldBlamed, ", "))
		end
	end)

SCN.rule("near-accept-not-level-capped",
	"an accept the loaded guide lists in its next five steps is never left at its giver for its quest level: the guide takes it there in a moment, at the same level",
	function(f)
		if f.nearLeft and #f.nearLeft > 0 then
			return ("auto-accept would leave an accept the guide takes within five steps for its level: %s"):format(table.concat(f.nearLeft, ", "))
		end
	end)

SCN.rule("autopilot-asks-nothing",
	"with Autopilot's hands off the toast and the cards that ask the player to choose stay quiet (a Hardcore character keeps the card)",
	function(f)
		if not f.autopilot then return end
		if f.toast then return "the On the way toast showed with Autopilot on" end
		if f.card and ASKS[f.card] and not f.hardcore then return ("the %s card asked the player to choose with Autopilot on"):format(f.card) end
	end)

-- The bank warning (Core/BankWarn.lua) shares the card rule: a notice never shows in a fight, dead, in an instance or on
-- a flight, nor with Autopilot on, and it never names an item twice while the bank still held it.
SCN.rule("bank-notice-quiet",
	"the bank notice never shows while the player is in combat, dead, in an instance or on a flight, nor with Autopilot on",
	function(f, h)
		local p = prev(h)
		if not (p and (f.bankShown or 0) > (p.bankShown or 0)) then return end
		local why = f.combat and "in combat" or f.dead and "dead" or f.taxi and "on a flight" or f.blocked and tostring(f.blocked) or f.autopilot and "on Autopilot" or nil
		if why then return ("the bank notice showed while the player was %s"):format(why) end
	end)

SCN.rule("bank-notice-once",
	"the bank notice never names an item twice unless the bank held none of it in between",
	function(f, h, S)
		local p = prev(h)
		if not (p and (f.bankShown or 0) > (p.bankShown or 0)) then return end
		S.bankTold = S.bankTold or {}
		local was = S.bankTold[f.bankKey]
		S.bankTold[f.bankKey] = f.bankCleared
		if was ~= nil and was == f.bankCleared then return ("the bank notice for item %s came up again with nothing taken out between"):format(f.bankKey) end
	end)

SCN.rule("reroute-clears-the-bar",
	"the Next stop card or trip names another place or zone only when it pays Bar.LEAVE (1.5) times what staying or the open guide's own zone pays",
	function(f)
		local n = f.newLook
		if not n then return end
		local bar = SCN.LEAVE_BAR
		if n.stay and n.reason == "leave" and n.top < n.stay * bar then
			return ("the card named a place at %.2f a minute against %.2f for staying (bar %.2f times)"):format(n.top, n.stay, bar)
		end
		-- The guide for the level (reason "level") is past the open guide's own zone by design (Core/NextStop.lua): the
		-- rule level-guide-first judges it.
		if n.own and n.guideZone and n.reason ~= "level" and n.topMap ~= n.guideZone and n.top < n.own * bar then
			return ("the card named another zone at %.2f a minute against %.2f for the open guide's own zone (bar %.2f times)"):format(n.top, n.own, bar)
		end
	end)

-- The Route advice card (UI/RouteAdviceCard.lua, docs/ROUTE-ADVICE.md). The numbers are the docs' own: a mutation of
-- the addon's pacing (RA.GAP, RA.PER_HOUR, RA.PROGRESS, RA.MIN_AGE) must not move the rules.
SCN.ADVICE_GAP, SCN.ADVICE_PER_HOUR = 600, 2 -- seconds between two cards, cards in any hour
SCN.ADVICE_PROGRESS, SCN.ADVICE_FRESH = 0.5, 600 -- a quest more than this done, or taken this recently (seconds), is left alone

-- Whether a card of advice came up on frame f: a card for a quest the frame before did not name.
local function adviceNew(f, h)
	local p = prev(h)
	return f.advice ~= nil and not (p and p.advice and p.advice.quest == f.advice.quest)
end

SCN.rule("route-advice-pace",
	"Route advice cards come at least 10 minutes apart and at most 2 in any hour",
	function(f, h, S)
		if not adviceNew(f, h) then return end
		S.adviceAt = S.adviceAt or {}
		local n, last = 0, nil
		for _, t in ipairs(S.adviceAt) do
			if f.clock - t < 3600 then n = n + 1 end
			last = t
		end
		S.adviceAt[#S.adviceAt + 1] = f.clock
		if last and f.clock - last < SCN.ADVICE_GAP then
			return ("a Route advice card for quest %d came %d s after the one before"):format(f.advice.quest, math.floor(f.clock - last))
		end
		if n >= SCN.ADVICE_PER_HOUR then return ("a Route advice card for quest %d was the %dth in an hour"):format(f.advice.quest, n + 1) end
	end)

SCN.rule("route-advice-once-per-level",
	"Route advice tells a quest once for each level of the player, whatever the verdict",
	function(f, h, S)
		if not adviceNew(f, h) then return end
		S.advised = S.advised or {}
		local key = f.advice.quest .. ":" .. f.level
		if S.advised[key] then return ("Route advice told quest %d again at level %d"):format(f.advice.quest, f.level) end
		S.advised[key] = true
	end)

SCN.rule("route-advice-keep-is-kept",
	"a quest the player chose Keep it for is never advised again",
	function(f, h, S)
		if adviceNew(f, h) and S.kept and S.kept[f.advice.quest] then
			return ("Route advice named quest %d after the player chose Keep it"):format(f.advice.quest)
		end
	end)

SCN.rule("route-advice-spares-finished-fresh-and-mostly-done",
	"Route advice never tells a finished quest, a quest taken in the last 10 minutes or one more than half done to be abandoned",
	function(f, h, S)
		if not (adviceNew(f, h) and f.advice.act == "Abandon") then return end
		local a, q = f.advice, f.advice.quest
		if a.ready then return ("Route advice told the finished quest %d to be abandoned"):format(q) end
		if a.progress > SCN.ADVICE_PROGRESS then return ("Route advice told quest %d to be abandoned at %d%% done"):format(q, math.floor(a.progress * 100)) end
		local at = S.taken and S.taken[q]
		if at and f.clock - at < SCN.ADVICE_FRESH then return ("Route advice told quest %d to be abandoned %d s after it was taken"):format(q, math.floor(f.clock - at)) end
	end)

SCN.rule("route-advice-acts-only-when-told",
	"while a Route advice card is up, no quest leaves the log unless the player abandoned or finished it",
	function(f, h, S)
		local p = prev(h)
		if not (p and p.advice) then return end
		for q in pairs(p.log or {}) do
			if not (f.log or {})[q] and not S.closed[q] then return ("quest %d left the log while Route advice was up and the player did not close it"):format(q) end
		end
	end)

-- A Hardcore character (C_GameRules.IsHardcoreActive): a death there is the end.
SCN.rule("hardcore-no-trip-by-itself",
	"a Hardcore character is never sent on a trip by itself, and the Next stop card stays a card",
	function(f)
		if f.hardcore and f.autoTripStarted then return "a trip by itself started on a Hardcore character" end
	end)

SCN.rule("hardcore-no-deathskip",
	"the arrow never leads a Hardcore character to a deathskip (a die goal)",
	function(f)
		if f.hardcore and f.arrow and f.arrow.kind == "die" then return "the arrow led a Hardcore character to a deathskip at " .. f.arrow.key end
	end)

SCN.rule("hardcore-no-high-quests",
	"a Hardcore character's Next stop ranking counts no escort and no quest more than 2 levels above the player",
	function(f)
		local n = f.newLook
		if n and f.hardcore and n.counted and n.counted > n.allowed then
			return ("the ranking counted %d quests at the place, a Hardcore character may count %d"):format(n.counted, n.allowed)
		end
	end)

-- Free mode: the character's own quest log as a guide (HopHopQuest_FreeMode).
SCN.rule("free-leaves-out-quests",
	"Free mode's arrow never leads to a quest the player left out",
	function(f)
		local q = f.freeMode and f.arrow and f.arrow.quest
		if q and f.freeOut[q] then return ("the arrow led to quest %d, which the player left out"):format(q) end
	end)

SCN.rule("free-pin-first",
	"a pinned quest in the log is the quest Free mode's arrow leads to",
	function(f, h)
		if not (f.freeMode and f.freePin and f.freePinOpen and f.arrow and f.arrow.quest) then return end
		-- A second and a half of grace after a pin or a new arrival: the plan looks again at the next tick.
		for i = 0, 2 do
			local x = prev(h, i)
			if not (x and x.freePin == f.freePin and x.freePinOpen and x.arrow and x.arrow.quest and x.arrow.quest ~= f.freePin) then return end
		end
		return ("the arrow led to quest %d for 1.5 s while quest %d was pinned"):format(f.arrow.quest, f.freePin)
	end)

-- The arrow's waypoint is rebuilt from the guide's goal on every look. A guide reloaded under it (Free mode's pin, a
-- reorder) puts another quest's goal at the same step, goal and place: the waypoint must follow, whatever its place.
SCN.rule("arrow-names-its-goal",
	"the quest the arrow names is the quest of the guide's goal at its step and goal",
	function(f, h)
		local a = f.arrow
		if not (a and a.goalQuest and a.quest ~= a.goalQuest) then return end
		-- A frame of grace: the guide reloads, then the next look builds the waypoint.
		local x = prev(h, 1)
		if not (x and x.arrow and x.arrow.key == a.key and x.arrow.quest ~= x.arrow.goalQuest) then return end
		return ("the arrow at %s names quest %s and the guide's goal there is quest %s"):format(a.key, tostring(a.quest), tostring(a.goalQuest))
	end)

SCN.rule("free-arrow-in-log",
	"Free mode's arrow never leads to a quest that is not in the log",
	function(f, h)
		if not (f.freeMode and f.arrow and f.arrow.quest and not f.arrow.open) then return end
		for i = 1, 2 do
			local x = prev(h, i)
			if not (x and x.arrow and x.arrow.quest == f.arrow.quest and not x.arrow.open) then return end
		end
		return ("the arrow led to quest %d for 1.5 s and it is not in the log"):format(f.arrow.quest)
	end)
