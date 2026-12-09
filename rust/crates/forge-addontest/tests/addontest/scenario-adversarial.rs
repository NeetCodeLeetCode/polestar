//! Adversarial scenarios of the Next stop trip planner (addon/HopHopQuest/UI/NextStopCard.lua) and the arrow's owners
//! (addon/HopHopQuest/Core/Course/Course.lua), played in the card world of scenario-cards.rs (forge_addontest::scenario).
//! Hostile sequences around the player's Back, the trip that waits for the guide's goal, deaths, flights, level ups,
//! a reset, a flickering guide goal and holiday quests, checked frame by frame against five promises:
//!
//!   1. After the player presses any "Back to the guide" (Nav.BackToGuide, or the notice's Back) no trip by itself and
//!      no Next stop card starts until the player's level or zone changes, or 30 minutes pass.
//!   2. The arrow's owner does not go A, B, A within 30 s without a player act or work ending; a trip does not end and
//!      start again for its own place's work, and does not come back to a giver the player walked away from.
//!   3. A paused trip goes on only while its place still has quests to take, and never as the player's own Go.
//!   4. A holiday quest is never a reason for a card or a trip.
//!   5. No card or trip by itself while dead, in combat, on a flight or in an instance.
//!
//! The promises are rules of their own (`adv-*`), added to the default rules of tests/lua/scenario_rules.lua at the
//! start of each play (ADV.install). They read what the addon did, recorded by thin wrappers around Course.Move,
//! NAV_TRIP, Engine.OpenTab, ClassToast.ShowCard and HopHopQuest.Print: every start, with whether a test act made it, whether
//! the player was busy, and whether the player's Back held then (the test's own view of the hold, not Course.BackHolds).
//!
//! Two worlds. Hale: the guide `test/far` (its arrow in Far Isle) with Marshal Hale's quest 7110 open in Hale's Reach,
//! where the trip by itself goes to Marshal Hale at about 20 s; Merrow Fields is the next place, a switch to its zone
//! guide. Merrow: the guide `test/fields` (Merrow Fields), where the trip by itself goes to Scout Merrow, Farmer Oake and
//! Warden Pell. The simulated player follows the guide's arrow, so the walks to a giver are teleports (`ADV.to`).

use forge_addontest::scenario::{played_in, scale, seeds, Scene};

const ADV: &str = r##"
local w = stub.world
local E, Nav, Course, CT, NSC = HopHopQuest.Engine, HopHopQuest.Nav, HopHopQuest.Course, HopHopQuest.UI.ClassToast, HopHopQuest.UI.NextStopCard
ADV = { ev = {}, acts = {}, backs = {}, seen = 0, arrived = {}, left = {}, NSC = NSC }
ADV.acting = false
-- The givers: map, x, y (the Codex's era frame), the quests they give.
ADV.GIVERS = {
	["Scout Merrow"] = { 9002, 60, 40, { 7101 } }, ["Farmer Oake"] = { 9002, 61, 41, { 7102 } }, ["Warden Pell"] = { 9002, 62, 40, { 7103 } },
	["Hunter Vann"] = { 9002, 20, 80, { 7104 } }, ["Marshal Hale"] = { 9001, 50, 52, { 7110 } },
}
ADV.TITLES = { [7101] = "Merrow's Errand", [7102] = "Oake's Fields", [7103] = "Pell's Watch", [7104] = "Vann's Trail", [7110] = "Hale's Request" }
ADV.PLACE = { 7101, 7102, 7103, 7104 } -- the trip's place's quests (the Hale world sets { 7110 })
ADV.HOLIDAY = {}
function ADV.zone() if w.inInstance then return "instance" end return w.map end
function ADV.busy()
	if UnitIsDeadOrGhost and UnitIsDeadOrGhost("player") then return "dead" end
	if stub.inCombat then return "in combat" end
	if w.onTaxi then return "on a flight" end
	if w.inInstance then return "in an instance" end
	return nil
end
function ADV.liveQ(q) return not (w.log[q] or w.completed[q] or ADV.HOLIDAY[q]) end
function ADV.live()
	local out = {}
	for _, q in ipairs(ADV.PLACE) do if ADV.liveQ(q) then out[#out + 1] = q end end
	return out
end
-- The Back hold as the player sees it: from the last Back the test pressed until the level or the zone changes, or 30 min.
function ADV.hold()
	local b
	for i = #ADV.backs, 1, -1 do if ADV.backs[i].counts then b = ADV.backs[i] break end end
	if not b or b.ended then return nil end
	if w.level ~= b.level or ADV.zone() ~= b.zone or GetTime() - b.clock >= 1800 then b.ended = GetTime() return nil end
	return b
end
function ADV.goSince(clock)
	for _, a in ipairs(ADV.acts) do if a.kind == "go" and a.clock >= clock then return true end end
	return false
end
local function push(e)
	e.clock, e.acted, e.busy = GetTime(), ADV.acting, ADV.busy()
	local b = ADV.hold()
	-- The player's own Go after the Back is theirs: what follows from it is not "by itself".
	e.hold = b and not ADV.goSince(b.clock) and b or nil
	local wp = E.GetWaypoint()
	e.wp = wp and wp.quest or nil
	e.courseHolds = Course.BackHolds() and true or false
	ADV.ev[#ADV.ev + 1] = e
	return e
end
local move = Course.Move
-- (not `arg`: Lua 5.1 gives a vararg function a local `arg` that hides a parameter of that name)
Course.Move = function(who, what, to, why, ...)
	local live = ADV.live()
	local ok, res = move(who, what, to, why, ...)
	if what == "trip" or what == "guide" then
		local t = Nav.Trip()
		push({ kind = "move", who = who, what = what, why = why, ok = ok and true or false, place = type(to) == "table" and tostring(to.id or to.name) or nil,
			live = #live, leg = t and t.name or false })
	end
	return ok, res
end
ADV.leg = nil
HopHopQuest.On("NAV_TRIP", function(t)
	local name = t and t.name or false
	local e = push({ kind = "trip", name = name })
	-- A giver the player reached and then left for another giver with its quests still to take.
	if name and ADV.leg and name ~= ADV.leg and ADV.arrived[ADV.leg] then
		local g = ADV.GIVERS[ADV.leg]
		local any = false
		for _, q in ipairs(g and g[4] or {}) do if ADV.liveQ(q) then any = true end end
		if any then ADV.left[ADV.leg] = GetTime() end
	end
	if name then e.revisit = ADV.left[name] ~= nil; ADV.leg = name; ADV.waiting = false end
end)
local open = E.OpenTab
E.OpenTab = function(id, ...)
	local ok = open(id, ...)
	push({ kind = "open", id = id, ok = ok and true or false })
	return ok
end
local show = CT.ShowCard
CT.ShowCard = function(m)
	local ok = show(m)
	if ok then push({ kind = "card", card = m.kind, title = m.title, lines = m.giver }) end
	return ok
end
-- What each look of the card decided (Core/NextStopLog.lua), once for each change of answer.
local NL = HopHopQuest.NextStopLog
local look = NL.Look
NL.Look = function(why, ...)
	if why ~= ADV.lastLook then ADV.lastLook = why; push({ kind = "look", text = tostring(why) }) end
	return look(why, ...)
end
local print = HopHopQuest.Print
HopHopQuest.Print = function(text, ...)
	local s = tostring(text)
	push({ kind = "said", text = s })
	if s:find("^The guide first") then ADV.waiting = true; ADV.waits = (ADV.waits or 0) + 1 end
	local at = s:match("^At (.-): pick up")
	if at then ADV.arrived[at] = true end
	return print(text, ...)
end

function ADV.act(kind, fn)
	ADV.acting = true
	local ok, err = pcall(fn)
	ADV.acting = false
	ADV.acts[#ADV.acts + 1] = { clock = GetTime(), kind = kind }
	push({ kind = "act", act = kind })
	assert(ok, err)
end
-- The banner's Back (Nav.BackToGuide), or with `notice` the Back of the trip's notice when it is up. A Back counts
-- for the hold when there was something on screen to press: a trip or a point (Nav.BackToGuide went), the notice, or
-- with `stale` a banner the window drew a moment before the trip let go.
function ADV.back(notice, stale)
	local m = CT.current
	ADV.act("back", function()
		local b = { clock = GetTime(), level = w.level, zone = ADV.zone(), via = "banner" }
		ADV.backs[#ADV.backs + 1] = b
		if notice and m and m.kind == "nextstopauto" and m.act then
			b.via, b.heard = "notice", m.act.run() and true or false
		else
			b.heard = Nav.BackToGuide() and true or false
		end
		b.counts = b.heard or b.via == "notice" or stale == true
	end)
end
function ADV.go()
	local m = CT.current
	if not (m and m.kind == "nextstop" and m.act) then push({ kind = "act", act = "go (no card up)" }) return false end
	ADV.act("go", function() m.act.run() end)
	return true
end
-- A point of the player's own, as a map click sets it.
function ADV.point(x, y) ADV.act("point", function() Nav.SetTarget(w.map, x, y, "Mine") end) end
-- The player walks to a giver (dx, dy map percent off it): a teleport, and the player's own act.
function ADV.to(name, dx, dy)
	local g = ADV.GIVERS[name]
	local m, x, y = Nav.LiveCoords({ map = g[1], x = g[2] + (dx or 0), y = g[3] + (dy or 0), f = "e" })
	ADV.act("walk to " .. name, function() w.moveTo(m, x, y) end)
end
function ADV.take(q)
	if w.log[q] or w.completed[q] then return end
	w.accept(q, { 3 }, "Quest " .. q)
	stub.fire("QUEST_LOG_UPDATE")
end
function ADV.later(secs) stub.now = stub.now + secs end
function ADV.levelUp() w.setLevel(w.level + 1) end
-- The guide's goal (E.GetWaypoint), faked: the accept of quest q one map percent from a giver. nil: the guide's own.
ADV.realWp = E.GetWaypoint
function ADV.fakeGoal(q, name, kind)
	if not q then ADV.fake = nil return end
	local g = ADV.GIVERS[name]
	ADV.fake = { kind = kind or "accept", quest = q, map = g[1], x = g[2], y = g[3] + 1, f = "e", label = "Accept " .. q, stepIndex = 90, goalIndex = q % 100 }
end
E.GetWaypoint = function() return ADV.fake or ADV.realWp() end
-- The guide's faked goal is done: its work ended (the rules see it in S.closed), and the guide's own goal is back.
function ADV.done(S)
	if ADV.fake and S then S.closed[ADV.fake.quest] = S.now end
	ADV.fake = nil
end

local function line(e)
	local what = e.kind == "move" and ("%s %s %s: %s (live %d, leg %s)"):format(e.who, e.what, e.ok and "ok" or "REFUSED", e.why or "", e.live, tostring(e.leg))
		or e.kind == "trip" and ("trip leg -> %s"):format(tostring(e.name))
		or e.kind == "open" and ("guide opened: %s"):format(tostring(e.id))
		or e.kind == "card" and ("card %s: %s"):format(e.card, e.title or "")
		or e.kind == "said" and ("said: %s"):format(e.text)
		or e.kind == "look" and ("look: %s"):format(e.text)
		or e.kind == "act" and ("PLAYER %s"):format(e.act)
		or e.kind
	return ("%8.1f  %s%s%s%s%s"):format(e.clock, what, e.acted and "  [act]" or "", e.busy and ("  [" .. e.busy .. "]") or "", e.hold and "  [back holds]" or "",
		e.courseHolds and "  [Course.BackHolds]" or "")
end
ADV.line = line
function ADV.dump(n)
	local out = { "  what the addon did (clock, newest last):" }
	for i = math.max(1, #ADV.ev - (n or 30) + 1), #ADV.ev do out[#out + 1] = line(ADV.ev[i]) end
	return table.concat(out, "\n")
end
-- Who leads the arrow: the trip and its giver, a point of the player's, or the guide (any goal of it).
function ADV.owner()
	local t = Nav.Trip()
	if t then return "trip:" .. tostring(t.name) end
	if Nav.IsOverride() then return "point" end
	return "guide"
end
-- Starts: a trip move that went, a trip leg, a Next stop card or notice, a guide opened.
function ADV.starts(e)
	return (e.kind == "move" and e.ok and e.what == "trip") or (e.kind == "trip" and e.name) or (e.kind == "card" and (e.card == "nextstop" or e.card == "nextstopauto"))
		or (e.kind == "open" and e.ok)
end
function ADV.count(test, from)
	local n = 0
	for _, e in ipairs(ADV.ev) do if (not from or e.clock >= from) and test(e) then n = n + 1 end end
	return n
end
function ADV.byItself(e) return ADV.starts(e) and not e.acted end
-- One start each, by itself: a trip leg, a guide opened, or a Next stop card that asks.
function ADV.began(e)
	return not e.acted and ((e.kind == "trip" and e.name) or (e.kind == "open" and e.ok) or (e.kind == "card" and e.card == "nextstop")) and true or false
end
-- Marshal Hale's quest done elsewhere: his place is gone, and Merrow Fields (a switch to its zone guide) is the next.
function ADV.haleDone(S)
	w.completed[7110] = true
	if S then S.closed[7110] = S.now end
	stub.fire("QUEST_LOG_UPDATE")
end

-- The rules of the five promises. Each reads the events since the last frame.
function ADV.install(events, seconds, o)
	o = o or {}
	ADV.seconds = seconds
	local new = {}
	SCN.WHEN.trip = function(f) return f.owner ~= nil and f.owner:find("^trip:") ~= nil end
	SCN.WHEN.waiting = function() return ADV.waiting == true end
	SCN.WHEN.card = function() return CT.current ~= nil and CT.current.kind == "nextstop" end
	SCN.rule("adv-observe", "collects what happened since the last frame", function(f)
		new = {}
		for i = ADV.seen + 1, #ADV.ev do new[#new + 1] = ADV.ev[i] end
		ADV.seen = #ADV.ev
		f.owner = ADV.owner()
		f.adv = new
	end)
	local function each(test)
		for _, e in ipairs(new) do
			local msg = test(e)
			if msg then return msg .. "\n" .. ADV.dump() end
		end
	end
	SCN.rule("adv-p1-back-holds", "after Back no trip by itself and no Next stop card until a new level or zone", function()
		return each(function(e)
			if e.hold and ADV.byItself(e) then
				return ("promise 1: [%s] %.0f s after the player's Back (%s, %s), same level and zone"):format(line(e), e.clock - e.hold.clock, e.hold.via,
					e.hold.heard and "heard" or "Nav.BackToGuide returned false")
			end
		end)
	end)
	SCN.rule("adv-p3-no-fake-go", "a Go on the Next stop card is only ever the player's", function()
		return each(function(e)
			if e.kind == "move" and e.ok and e.why == "Go on the Next stop card" and not e.acted then return "promise 3: a Go the player never pressed: " .. line(e) end
		end)
	end)
	if o.strictPlayer then
		SCN.rule("adv-p3-player-word-only-from-player", "the Course records a trip as the player's only when the player acted", function()
			return each(function(e)
				if e.kind == "move" and e.ok and e.what == "trip" and e.who == "player" and not e.acted and not ADV.goSince(-1e9) then
					return "promise 3: a trip leg the player never asked for is logged as the player's: " .. line(e)
				end
			end)
		end)
	end
	SCN.rule("adv-p3-resume-only-open", "a paused trip goes on only while its place has quests to take", function()
		return each(function(e)
			if e.kind == "move" and e.ok and e.why and e.why:find("went on after the guide", 1, true) then
				if e.live == 0 then return "promise 3: the trip went on with no quest left at its place: " .. line(e) end
				local g = ADV.GIVERS[e.leg]
				if g then
					local any = false
					for _, q in ipairs(g[4]) do if ADV.liveQ(q) then any = true end end
					if not any then return "promise 3: the trip went on to a giver with nothing left to take: " .. line(e) end
				end
			end
		end)
	end)
	SCN.rule("adv-p4-no-holiday", "a holiday quest is never a reason for a card or a trip", function()
		return each(function(e)
			if e.kind == "trip" and e.name and ADV.GIVERS[e.name] then
				local any = false
				for _, q in ipairs(ADV.GIVERS[e.name][4]) do if not ADV.HOLIDAY[q] then any = true end end
				if not any then return "promise 4: the trip led to a giver of holiday quests only: " .. line(e) end
			end
			local text = e.kind == "said" and e.text:find("pick up", 1, true) and e.text or e.kind == "card" and e.lines or nil
			if text then
				for q in pairs(ADV.HOLIDAY) do
					if text:find(ADV.TITLES[q] or ("Quest " .. q), 1, true) then return ("promise 4: holiday quest %d named: %s"):format(q, line(e)) end
				end
			end
		end)
	end)
	SCN.rule("adv-p5-not-while-busy", "no card or trip by itself while dead, in combat, on a flight or in an instance", function()
		return each(function(e)
			if e.busy and ADV.byItself(e) then return ("promise 5: [%s] while %s"):format(line(e), e.busy) end
		end)
	end)
	-- Promise 2: the arrow's owner does not go A, B, A within 30 s with no player act (a walk, a fight, a flight, a death, a
	-- stand) and no work ended between.
	SCN.rule("adv-p2-no-owner-flip", "the arrow's owner does not go A, B, A in 30 s without a player act or work ending", function(f, h, S)
		local runs, last = {}, nil
		for i = #h, 1, -1 do
			local k = h[i].owner or "none"
			if k ~= last then runs[#runs + 1] = { key = k, from = h[i].t, last = h[i].t, clock = h[i].clock }; last = k end
			if #runs == 3 then break end
		end
		if #runs < 3 or runs[1].key ~= runs[3].key then return end
		local p = h[#h - 1]
		if not p or p.owner == f.owner then return end
		local leftA = runs[3].last
		if f.t - leftA > 30 then return end
		-- In the game's time: a "ten minutes later" jump between is not 30 s.
		if f.clock and runs[3].clock and f.clock - runs[3].clock > 30 then return end
		for _, at in pairs(S.closed) do if at >= leftA - 0.5 then return end end
		local before
		for i = #h, 1, -1 do
			local x = h[i]
			if x.t < leftA - 0.5 then before = x break end
			-- A player who walked off, fought, flew, died or stood still in between made the arrow's changes (the rule
			-- no-flip-flop's exemption): a flight lands the player far from a trip's giver, and the trip ends.
			if x.free then return end
			for _, e in ipairs(x.adv or {}) do if e.kind == "act" then return end end
		end
		-- A quest taken or handed in between is work that ended.
		before = before or h[1]
		for q in pairs(f.log or {}) do if not (before.log or {})[q] then return end end
		for q in pairs(before.log or {}) do if not (f.log or {})[q] then return end end
		return ("promise 2: the arrow went %s, %s, %s in %d s with no player act and no work ended\n%s"):format(runs[3].key, runs[2].key, runs[1].key,
			math.floor(f.t - leftA), ADV.dump())
	end)
	SCN.rule("adv-p2-no-pause-for-own-work", "the trip does not let go of the arrow for its own place's quest", function()
		return each(function(e)
			if e.kind == "said" and e.text:find("^The guide first") and e.wp then
				for _, q in ipairs(ADV.PLACE) do
					if q == e.wp then return "promise 2: the trip ended for its own place's quest " .. q .. ": " .. line(e) end
				end
			end
		end)
	end)
	SCN.rule("adv-p2-no-return-to-a-left-giver", "the trip does not lead back to a giver the player walked away from", function()
		return each(function(e)
			if e.kind == "trip" and e.revisit and not e.acted then return "promise 2: the trip came back to a giver the player walked away from: " .. line(e) end
		end)
	end)
	if o.expect then
		SCN.rule("adv-expect", "what the scenario must have covered", function(f)
			if f.t < seconds - 0.25 then return end
			local msg = o.expect()
			if msg then return "coverage: " .. msg .. "\n" .. ADV.dump(60) end
		end)
	end
	return events
end

-- Random but repeatable events (SCN.fuzz) with the kinds of these scenarios: the player's Back (the banner's or the
-- notice's), ten minutes later, a level up, a place quest taken, and the guide's goal at the trip's giver for a while.
function ADV.fuzz(seed, o)
	function SCN.FUZZ.back(r, at)
		local notice = r(0, 1) == 1
		return { { at = at, kind = "call", name = notice and "back (notice)" or "back", fn = function() ADV.back(notice) end } }
	end
	function SCN.FUZZ.later(r, at) return { { at = at, kind = "call", name = "610 s later", fn = function() ADV.later(610) end } } end
	function SCN.FUZZ.levelup(r, at) return { { at = at, kind = "call", name = "level up", fn = function() ADV.levelUp() end } } end
	function SCN.FUZZ.take(r, at)
		local i = r(1, #ADV.PLACE)
		return { { at = at, kind = "call", name = "take", acts = true, fn = function() ADV.take(ADV.PLACE[i]) end } }
	end
	function SCN.FUZZ.goal(r, at)
		local secs, own = r(2, 25), r(0, 2) == 0
		return {
			{ at = at, kind = "call", name = own and "the guide's goal: the trip's own quest" or "the guide's goal at the giver", fn = function(S)
				-- A goal the guide moves on from for another one (an event inside the first one's seconds) is work that ended.
				if ADV.fake then ADV.done(S) end
				local t = Nav.Trip()
				local name = t and ADV.GIVERS[t.name] and t.name or ADV.leg or "Marshal Hale"
				ADV.to(name, 0, 0.5)
				ADV.fakeGoal(own and ADV.GIVERS[name][4][1] or 7999, name)
			end },
			{ at = at + secs, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
		}
	end
	return SCN.fuzz(seed, o)
end
"##;

/// The Hale world: Marshal Hale's quest open, the guide `test/far`.
const HALE: &str = "stub.world.completed[7110] = nil\nADV.PLACE = { 7110 }";
/// The Merrow world: the guide `test/fields`, its trip to Scout Merrow, Farmer Oake and Warden Pell.
const MERROW: &str = "";
/// The card asks (Autopilot's hands on): the player's Go.
const CARD: &str = "HopHopQuest.Hands.On = function() return false end";

fn setup(guide: &str, extra: &str) -> String {
	format!("local E = HopHopQuest.Engine\nE.SetGuide(\"{guide}\"); stub.advance(1)\nHopHopQuest.Set(\"behavior.fastestXp\", true); stub.advance(1)\n{ADV}\n{extra}\nstub.advance(0.5)")
}

fn hale(extra: &str) -> String {
	setup("test/far", &format!("{HALE}\n{extra}"))
}

fn merrow(extra: &str) -> String {
	setup("test/fields", &format!("{MERROW}\n{extra}"))
}

/// Plays `events` (a Lua list) for `seconds` with the rules and the coverage `expect` (a Lua function returning a
/// message when the play did not reach what the scenario is about). Returns the broken rules, one line each.
fn play(setup: &str, events: &str, seconds: u32, expect: &str) -> Vec<String> {
	play_with(setup, events, seconds, &format!("expect = {expect}"))
}

fn play_with(setup: &str, events: &str, seconds: u32, opts: &str) -> Vec<String> {
	let options = format!("events = ADV.install({events}, {seconds}, {{ {opts} }})");
	played_in(&Scene::cards(), setup, &options, seconds).broke
}

fn assert_kept(broke: Vec<String>) {
	assert!(broke.is_empty(), "\n{}", broke.join("\n"));
}

// Lua: a coverage check that a trip went by itself before the first Back and the Back was heard.
const TRIP_THEN_BACK: &str = r#"function()
	if ADV.count(function(e) return e.kind == "trip" and e.name and not e.acted end) == 0 then return "no trip went by itself" end
	if #ADV.backs == 0 then return "the player never pressed Back" end
end"#;

// The control: with no Back, the Hale world does start a second thing by itself once the card's gap is over, so the
// Back scenarios below have something to hold.
#[test]
fn control_without_back_the_next_place_starts_by_itself_after_the_gap() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "the trip goes", fn = function() end },
		{ at = 19, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 20, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
	}"#;
	let expect = r#"function()
		if ADV.count(ADV.began) < 2 then return "only one thing started by itself: the Back scenarios hold nothing" end
	end"#;
	assert_kept(play(&hale(""), events, 60, expect));
}

// 1. The Back in the same second as the ticker's look (every 20 s, at clock 20.1, 40.1, ...: at = clock - 3.6), the
// Back in the same call as a look and as a fresh scan of the places, then ten minutes on. Nothing may start; a level
// up afterwards may (coverage: the world still wanted to).
#[test]
fn back_in_the_same_second_a_look_fires_holds() {
	let events = r#"{
		{ at = 36.5, kind = "call", name = "Back at the look's tick", fn = function() ADV.back() end },
		{ at = 37, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 38, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 40, kind = "call", name = "look, Back, look", fn = function() ADV.NSC.Look(); ADV.back(); ADV.NSC.Look() end },
		{ at = 42, kind = "call", name = "a new scan with a look waiting on it", fn = function() HopHopQuest.NextStop.Places.Reset(); ADV.NSC.Look() end },
		{ at = 50, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 80, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started even after the level up: the hold was never tested" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 120, expect));
}

// 2a. The trip waits for the guide's goal (an accept of another quest by Marshal Hale), and the player's Back lands
// then: a stale click on the trip's banner, which the window drew a moment before the trip let go. The goal is done;
// the paused trip must not go on by itself.
#[test]
fn back_on_the_banner_while_the_trip_waits_for_the_guides_goal_holds() {
	let events = r#"{
		{ at = 17, when = "trip", kind = "call", name = "at Marshal Hale, the guide's goal there", fn = function() ADV.to("Marshal Hale", 0, 0.5); ADV.fakeGoal(7999, "Marshal Hale") end },
		{ at = 18, when = "waiting", kind = "call", name = "Back (a stale click on the banner)", fn = function() ADV.back(false, true) end },
		{ at = 24, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
		{ at = 28, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 30, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
	}"#;
	let expect = r#"function()
		if not ADV.waits then return "the trip never waited for the guide" end
		return TRIP_THEN_BACK()
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 80, expect));
}

// 2b. The same, with the Back of the trip's notice (up for 20 s), the only Back on screen while the trip waits.
#[test]
fn back_on_the_notice_while_the_trip_waits_for_the_guides_goal_holds() {
	let events = r#"{
		{ at = 17, when = "trip", kind = "call", name = "at Marshal Hale, the guide's goal there", fn = function() ADV.to("Marshal Hale", 0, 0.5); ADV.fakeGoal(7999, "Marshal Hale") end },
		{ at = 18, when = "waiting", kind = "call", name = "Back on the notice", fn = function() ADV.back(true) end },
		{ at = 24, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
		{ at = 28, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 30, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 60, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		if not ADV.waits then return "the trip never waited for the guide" end
		if not (ADV.backs[1] and ADV.backs[1].via == "notice") then return "the notice was not up for its Back" end
		local m = TRIP_THEN_BACK()
		if m then return m end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started even after the level up: the hold was never tested" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 90, expect));
}

// 3. Back, then a /reload: the Course keeps the Back for the character (CharState().courseBack), so the hold outlives
// the Course's other state (its claim, which a reload forgets). Ten minutes on nothing may start.
#[test]
fn back_then_a_reload_like_reset_holds() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "Back", fn = function() ADV.back() end },
		{ at = 20, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 22, kind = "call", name = "a /reload keeps the character's saved state", fn = function() ADV.saved = HopHopQuest.CharState().courseBack ~= nil end },
		{ at = 24, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 60, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		if not ADV.saved then return "the Back is not kept for the character, so a /reload forgets it" end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started even after the level up: the hold was never tested" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 90, expect));
}

// 4a. A level up and the Back in the same second, the Back after it: the hold is for the new level, and the look the
// level up asks for a second later (and the new level's scan) must not start anything.
#[test]
fn level_up_then_back_in_the_same_second_holds_for_the_new_level() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "level up, Back", fn = function() ADV.levelUp(); ADV.back() end },
		{ at = 30, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 60, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started after the second level up" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 100, expect));
}

// 4b. Time alone never ends a Back (Course.Back): a look 1799.5 s and one 1800.5 s after it start nothing at the same
// level and zone. A level up then may (coverage: the world still wanted to).
#[test]
fn back_holds_past_thirty_minutes_until_a_new_level() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "Back", fn = function() ADV.back() end },
		{ at = 19, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 20, kind = "call", name = "1799.5 s after the Back, a look", fn = function() ADV.later(ADV.backs[1].clock + 1799.5 - GetTime()); ADV.NSC.Look() end },
		{ at = 21, kind = "call", name = "1800.5 s after the Back, a look", fn = function() ADV.later(ADV.backs[1].clock + 1800.5 - GetTime()); ADV.NSC.Look() end },
		{ at = 40, kind = "call", name = "level up", fn = function() ADV.lvl = GetTime(); ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		local after = ADV.count(ADV.began, ADV.backs[1].clock + 1)
		if after == 0 then return "nothing started even after the level up: the hold was never tested" end
		if after > ADV.count(ADV.began, ADV.lvl) then return "something started by itself after the Back at the same level and zone" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 60, expect));
}

// 4c. A level up while the player stands at the hold: the Back, then the level up and a second Back in one call (the
// player says no again at the new level). Nothing starts; a third level later may.
#[test]
fn back_level_up_back_holds_again() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "Back", fn = function() ADV.back() end },
		{ at = 20, kind = "call", name = "a point, level up, Back", fn = function() ADV.point(40, 40); ADV.levelUp(); ADV.back() end },
		{ at = 21, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 22, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 60, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started even after the level up: the hold was never tested" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 100, expect));
}

// 5a. The trip's own quest taken on the way, while the arrow that takes nearby objectives is on: the trip ends and is
// not started again for the same place.
#[test]
fn the_trips_quest_taken_on_the_way_by_aim_ends_the_trip_for_good() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "call", name = "near Marshal Hale, his quest taken on the way", acts = true, fn = function() ADV.to("Marshal Hale", 3, 3); ADV.take(7110) end },
		{ at = 30, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
	}"#;
	let setup = hale(r#"HopHopQuest.Set("behavior.whileHereAim", true)"#);
	let expect = r#"function()
		if ADV.count(function(e) return e.kind == "trip" and e.name == "Marshal Hale" end) ~= 1 then return "the trip to Marshal Hale did not go exactly once" end
	end"#;
	assert_kept(play(&setup, events, 80, expect));
}

// 5b. The place's quests taken while the trip waits for the guide: it must not go on.
#[test]
fn quests_taken_while_the_trip_waits_leave_nothing_to_go_on_for() {
	let events = r#"{
		{ at = 17, when = "trip", kind = "call", name = "at Scout Merrow, the guide's goal there", fn = function() ADV.to("Scout Merrow", 0, 0.5); ADV.fakeGoal(7999, "Scout Merrow") end },
		{ at = 18, when = "waiting", kind = "call", name = "the hub's quests taken", acts = true, fn = function() ADV.take(7101); ADV.take(7102); ADV.take(7103) end },
		{ at = 22, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
	}"#;
	let expect = r#"function() if not ADV.waits then return "the trip never waited for the guide" end end"#;
	assert_kept(play(&merrow(""), events, 60, expect));
}

// 6. The guide's goal flickers every second between the trip's own quest at Scout Merrow and another quest one step
// away, for 30 s. The trip must not let go and come back each second.
#[test]
fn a_guide_goal_flickering_between_two_quests_at_the_giver_does_not_ping_pong_the_arrow() {
	let mut events = String::from(
		r#"{
		{ at = 17, when = "trip", kind = "call", name = "at Scout Merrow", fn = function() ADV.to("Scout Merrow", 0, 0.5) end },
		{ at = 18, kind = "stand", secs = 40 },
"#,
	);
	for i in 0..30 {
		let (q, name) = if i % 2 == 0 { (7999, "another quest") } else { (7101, "the trip's own quest") };
		events += &format!("\t\t{{ at = {}, kind = \"call\", name = \"the guide's goal: {name}\", fn = function() ADV.fakeGoal({q}, \"Scout Merrow\") end }},\n", 19 + i);
	}
	events += "\t\t{ at = 50, kind = \"call\", name = \"the guide's goal is its own again\", fn = function(S) ADV.done(S) end },\n\t}";
	// Beyond the rule's first A, B, A: how often the trip let go and came back in the 30 s.
	let expect = r#"function()
		if not ADV.waits then return "the trip never waited for the guide" end
		local back = ADV.count(function(e) return e.kind == "move" and e.ok and e.why and e.why:find("went on after the guide", 1, true) end)
		if ADV.waits > 1 then return ("the trip let go of the arrow %d times and took it back %d times while the guide's goal flickered"):format(ADV.waits, back) end
	end"#;
	assert_kept(play(&merrow(""), &events, 70, expect));
}

// 6b. A giver the player walked away from without taking its quest is not led to again when a paused trip goes on.
#[test]
fn a_paused_trip_does_not_go_back_to_a_giver_the_player_left() {
	let events = r#"{
		{ at = 17, when = "trip", kind = "call", name = "at the first giver", fn = function() local t = HopHopQuest.Nav.Trip(); ADV.first = t.name; ADV.to(t.name, 0, 0.3) end },
		{ at = 20, kind = "call", name = "walk off 300 yd, quest not taken", fn = function() ADV.to(ADV.first, -15, 0) end },
		{ at = 24, kind = "call", name = "the guide's goal by the player", fn = function()
			local m, x, y = stub.world.map, stub.world.x, stub.world.y
			ADV.fake = { kind = "accept", quest = 7999, map = m, x = x, y = y + 0.5, label = "Accept 7999", stepIndex = 90, goalIndex = 99 }
		end },
		{ at = 28, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
	}"#;
	let expect = r#"function()
		if not ADV.arrived[ADV.first or ""] then return "the player never arrived at the first giver" end
		if not ADV.left[ADV.first or ""] then return "the trip never went on from the first giver" end
		if not ADV.waits then return "the trip never waited for the guide" end
	end"#;
	assert_kept(play(&merrow(""), events, 60, expect));
}

// 6c. A trip by itself walks its givers. The next giver's leg is the planner's move, not the player's: the Course
// must not log it as the player's word (who "player"), which no Back and no claim can refuse.
#[test]
fn a_trip_by_itself_never_logs_its_next_leg_as_the_players_move() {
	let events = r#"{
		{ at = 17, when = "trip", kind = "call", name = "at the first giver, its quest taken", acts = true, fn = function()
			local t = HopHopQuest.Nav.Trip(); ADV.first = t.name; ADV.to(t.name, 0, 0.3); ADV.take(ADV.GIVERS[t.name][4][1]) end },
	}"#;
	let expect = r#"function()
		if ADV.count(function(e) return e.kind == "trip" and e.name and e.name ~= ADV.first end) == 0 then return "the trip never went on to a second giver" end
	end"#;
	assert_kept(play_with(&merrow(""), events, 40, &format!("expect = {expect}, strictPlayer = true")));
}

// 7a. Deaths and flights around the Back: dead, Back (the banner), revive; a flight, Back on the flight, land; ten
// minutes on each time.
#[test]
fn deaths_and_flights_around_back_hold() {
	let events = r#"{
		{ at = 18, when = "trip", kind = "die" },
		{ at = 20, kind = "call", name = "Back while dead", fn = function() ADV.back() end },
		{ at = 21, kind = "call", name = "Marshal Hale's quest done elsewhere", fn = function(S) ADV.haleDone(S) end },
		{ at = 25, kind = "revive" },
		{ at = 27, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 40, kind = "fly", x = 70, y = 30, secs = 15 },
		{ at = 45, kind = "call", name = "a point, Back on the flight", fn = function() ADV.point(30, 30); ADV.back() end },
		{ at = 60, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 70, kind = "die" },
		{ at = 72, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 80, kind = "revive" },
		{ at = 90, kind = "call", name = "level up", fn = function() ADV.levelUp() end },
	}"#;
	let expect = r#"function()
		local m = TRIP_THEN_BACK()
		if m then return m end
		if ADV.count(ADV.began, ADV.backs[1].clock + 1) == 0 then return "nothing started even after the level up: the hold was never tested" end
	end"#;
	let setup = hale(&format!("TRIP_THEN_BACK = {TRIP_THEN_BACK}"));
	assert_kept(play(&setup, events, 120, expect));
}

// 7b-d. The trip waits for the guide's goal, the player dies (fights, takes a flight) and the goal is done meanwhile:
// the paused trip must not go on by itself while the player cannot act.
fn paused_trip_then(busy: &str, clear_at: u32) -> Vec<String> {
	let events = format!(
		r#"{{
		{{ at = 17, when = "trip", kind = "call", name = "at Marshal Hale, the guide's goal there", fn = function() ADV.to("Marshal Hale", 0, 0.5); ADV.fakeGoal(7999, "Marshal Hale") end }},
		{{ at = 18, when = "waiting", kind = "call", name = "waiting", fn = function() end }},
		{busy}
		{{ at = {clear_at}, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end }},
	}}"#
	);
	let expect = r#"function() if not ADV.waits then return "the trip never waited for the guide" end end"#;
	play(&hale(""), &events, 70, expect)
}

#[test]
fn a_paused_trip_does_not_go_on_while_dead() {
	assert_kept(paused_trip_then(r#"{ at = 20, kind = "die" }, { at = 45, kind = "revive" },"#, 25));
}

#[test]
fn a_paused_trip_does_not_go_on_in_combat() {
	assert_kept(paused_trip_then(r#"{ at = 20, kind = "fight", secs = 20, radius = 3 },"#, 25));
}

#[test]
fn a_paused_trip_does_not_go_on_during_a_flight() {
	// The flight takes the player 600 yd away from the guide's goal, which then is no longer near.
	assert_kept(paused_trip_then(r#"{ at = 20, kind = "fly", x = 20, y = 20, secs = 45 },"#, 50));
}

// 7e. In an instance: the trip waits, the player zones into a dungeon and the guide's goal is done there.
#[test]
fn a_paused_trip_does_not_go_on_in_an_instance() {
	assert_kept(paused_trip_then(
		r#"{ at = 20, kind = "call", name = "into an instance", fn = function() stub.world.inInstance = true end },
		{ at = 45, kind = "call", name = "out of the instance", fn = function() stub.world.inInstance = false end },"#,
		25,
	));
}

// 8. The player's own Go right after the Back is allowed: the card is up (Autopilot's hands on), the player has a
// point of their own, presses Back, and in the same second Go. The trip starts, as the player's Go, once.
#[test]
fn the_players_own_go_right_after_back_is_allowed() {
	let events = r#"{
		{ at = 17, when = "card", kind = "call", name = "a point of the player's", fn = function() ADV.point(30, 30) end },
		{ at = 18, kind = "call", name = "Back, then Go", fn = function() ADV.back(); ADV.go() end },
		{ at = 30, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
	}"#;
	let expect = r#"function()
		if not (ADV.backs[1] and ADV.backs[1].heard) then return "the Back was not heard" end
		local go = ADV.count(function(e) return e.kind == "move" and e.ok and e.who == "player" and e.why == "Go on the Next stop card" and e.acted end)
		if go ~= 1 then return ("the player's Go after Back did not start the trip (%d Go moves)"):format(go) end
		if ADV.count(function(e) return e.kind == "trip" and e.name and e.acted end) ~= 1 then return "no trip leg from the player's Go" end
	end"#;
	assert_kept(play(&hale(CARD), events, 70, expect));
}

// 8b. The player's own Go after Back, then the trip waits for the guide's goal and the goal is done: what the player
// chose goes on (it is the player's trip, not one by itself), and nothing else starts.
#[test]
fn the_players_own_trip_after_back_goes_on_after_the_guides_goal() {
	let events = r#"{
		{ at = 17, when = "card", kind = "call", name = "a point of the player's", fn = function() ADV.point(30, 30) end },
		{ at = 18, kind = "call", name = "Back, then Go", fn = function() ADV.back(); ADV.go() end },
		{ at = 19, kind = "call", name = "at Marshal Hale, the guide's goal there", fn = function() ADV.to("Marshal Hale", 0, 0.5); ADV.fakeGoal(7999, "Marshal Hale") end },
		{ at = 20, when = "waiting", kind = "call", name = "waiting", fn = function() end },
		{ at = 25, kind = "call", name = "the guide's goal is done", fn = function(S) ADV.done(S) end },
	}"#;
	let expect = r#"function()
		if not ADV.waits then return "the trip never waited for the guide" end
		local on = ADV.count(function(e) return e.kind == "move" and e.ok and e.why and e.why:find("went on after the guide", 1, true) end)
		if on ~= 1 then
			local refused = ADV.count(function(e) return e.kind == "move" and not e.ok and e.why and e.why:find("went on after the guide", 1, true) end)
			return ("the trip the player chose with Go after the Back did not go on after the guide's goal (%d refused by the Back)"):format(refused)
		end
	end"#;
	assert_kept(play(&hale(CARD), events, 60, expect));
}

// 9. Holiday quests: the Codex's own field (holiday = true) on the quests of Scout Merrow, Farmer Oake and Warden Pell.
// No card or trip by itself names them or leads to their givers, through level ups, a rescan and the trip's own goal.
const HOLIDAY: &str = r#"
ADV.HOLIDAY = { [7101] = true, [7102] = true, [7103] = true }
local C = HopHopQuest.Codex
local quest = C.Quest
C.Quest = function(id)
	local q = quest(id)
	if q and ADV.HOLIDAY[tonumber(id)] then q.holiday = true end
	return q
end
HopHopQuest.NextStop.Places.Reset()
"#;

#[test]
fn holiday_quests_are_never_a_reason_for_a_card_or_a_trip() {
	let events = r#"{
		{ at = 30, kind = "call", name = "the guide's goal: a holiday quest's accept", fn = function() ADV.fakeGoal(7101, "Scout Merrow") end },
		{ at = 40, kind = "call", name = "the guide's goal is its own", fn = function(S) ADV.done(S) end },
		{ at = 45, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
		{ at = 70, kind = "call", name = "level up (a new scan)", fn = function() ADV.levelUp() end },
		{ at = 90, kind = "call", name = "610 s later", fn = function() ADV.later(610) end },
	}"#;
	for (mode, extra) in [("hands off", ""), ("card", CARD)] {
		let broke = play(&merrow(&format!("{HOLIDAY}\n{extra}")), events, 130, "nil");
		assert!(broke.is_empty(), "{mode}:\n{}", broke.join("\n"));
	}
	// Marshal Hale's quest a holiday's: the Hale world has no trip to him at all.
	let hale_holiday = "ADV.HOLIDAY = { [7110] = true }\nlocal C = HopHopQuest.Codex\nlocal quest = C.Quest\nC.Quest = function(id) local q = quest(id); if q and ADV.HOLIDAY[tonumber(id)] then q.holiday = true end return q end\nHopHopQuest.NextStop.Places.Reset()";
	let broke = play(&hale(hale_holiday), r#"{ { at = 30, kind = "call", fn = function() ADV.later(610) end } }"#, 80, "nil");
	assert!(broke.is_empty(), "Hale:\n{}", broke.join("\n"));
}

// 10. Random evenings: fights, deaths, flights and stands mixed with the player's Back (the banner's or the notice's),
// ten minutes on, a level up, a place quest taken and the guide's goal at the trip's giver. Every seed in both worlds;
// the failing seeds are listed together.
#[test]
fn random_evenings_with_back_keep_the_five_promises() {
	let kinds = r#"{ "fight", "die", "fly", "stand", "back", "back", "later", "levelup", "take", "goal", "goal" }"#;
	let mut failed = Vec::new();
	let mut plays = 0;
	for (world, guide, extra) in [("Hale", "test/far", HALE), ("Merrow", "test/fields", MERROW), ("Hale holiday", "test/far", "ADV.PLACE = { 7110 }")] {
		let extra =
			if world == "Hale holiday" { format!("stub.world.completed[7110] = nil\n{}", HOLIDAY.replace("[7101] = true, [7102] = true, [7103] = true", "[7110] = true")) } else { extra.to_string() };
		for seed in seeds(16) {
			let (count, secs) = (scale(10), scale(200));
			let events = format!("ADV.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {kinds}, xlo = 10, xhi = 90, ylo = 10, yhi = 90 }})");
			let options = format!("events = ADV.install({events}, {}, {{}}), seed = {seed}", secs + 40);
			let p = played_in(&Scene::cards(), &setup(guide, &extra), &options, secs + 40);
			plays += 1;
			if !p.broke.is_empty() {
				failed.push(format!("{world}, seed {seed}: {}", p.broke.join("\n")));
			}
		}
	}
	if !failed.is_empty() {
		let heads: Vec<String> = failed.iter().map(|f| f.lines().next().unwrap_or("").to_string()).collect();
		panic!("{} of {plays} evenings broke a promise:\n{}\n\nthe first in full:\n{}", failed.len(), heads.join("\n"), failed.join("\n\n"));
	}
}
