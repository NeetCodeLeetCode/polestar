local _, ns = ...

-- Party link (fork, switch fork.partyLink): the party plays one guide, and a yes to it is remembered.
--
-- Sync to my guide (Quests/Party.lua) asked every time, and only from the party panel. The link adds three things:
--   * Remembered: accepting a member's Sync to my guide, or Join on the guide window's party line, makes your guide
--     follow theirs (CharState().partyFollow, their roster key). Their later Sync to my guide moves you with no prompt.
--   * Follows: while you are grouped with them, a new guide of theirs (or theirs at your login or reload, when it is
--     another than yours) opens in yours at their step (Party.MoveTo), once it held SETTLE seconds. Never in a fight,
--     dead, on a flight or while Busy.Why says wait: it waits for that. A guide built for one character (Free mode, a
--     dungeon's pick-up run, Party.Shareable) is never followed. Each guide of theirs is followed once: a guide you
--     pick by hand afterwards stays yours until theirs changes again. On their guide, your step never moves by itself.
--   * Easy: the party line offers one action (PartyLink.Action): "Sync party" when you lead and a member is on another
--     guide or DRIFT steps behind you, "Join <name>" or "Catch up" when another leads and is on another guide or DRIFT
--     steps ahead of you. Who leads: whom you follow; else the party leader, you or a member, on a guide the party can
--     share; else you, then a member, on such a guide.
-- Pressing Sync to my guide yourself, or /hophopquest party unfollow, ends the follow. Off: Party.lua's own behavior.

local PartyLink = {}
ns.PartyLink = PartyLink

PartyLink.DRIFT = 3 -- shared steps apart before the party line offers to sync
PartyLink.SETTLE = 5 -- seconds a member's new guide holds before yours follows it
PartyLink.RETRY = 3 -- seconds between looks while you are busy

local L = ns.L

local function on()
	return ns.Fork ~= nil and ns.Fork.On("partyLink") and ns.Get("party.show") and true or false
end

-- Session state: the guide of each member you last followed or found already yours ([key] = guide id), the guide of
-- the member you follow as first seen ({ key, guide, at }), the request held while you were busy, a look queued.
local followed, seen, held, queued = {}, nil, nil, false

-- The roster key of the member your guide follows, or nil.
function PartyLink.Follows()
	if not on() then return nil end
	local key = ns.CharState().partyFollow
	return type(key) == "string" and key or nil
end

local function setFollow(key)
	ns.CharState().partyFollow = key
	ns.Fire("PARTY_PROGRESS")
end

-- Why your guide may not move now, or nil: a fight, dead, a flight, or Busy.Why (an instance, a timed quest, ...).
function PartyLink.Busy()
	local C = ns.Compat
	if C.InCombat and C.InCombat() then return "combat" end
	if UnitIsDeadOrGhost and UnitIsDeadOrGhost("player") then return "dead" end
	if C.IsOnTaxi and C.IsOnTaxi() then return "flight" end
	return ns.Busy and ns.Busy.Why() or nil
end

local look
local function later(secs)
	if queued then return end
	queued = true
	ns.After(secs, function()
		queued = false
		look()
	end)
end

-- The member under `key` is in your party and runs HopHopQuest.
local function present(key)
	local P = ns.Party
	return key ~= nil and P ~= nil and P.Spoke(key) and P.IsLive() or false
end

-- Follow the member under `key` from now on; `name` for chat. Their guide now counts as followed.
local function follow(key, name, guide)
	local was = PartyLink.Follows()
	setFollow(key)
	if guide then followed[key] = guide end
	if was ~= key then ns.Print(L["Your guide now follows %s's while you play together. Sync to my guide or /hophopquest party unfollow stops it."]:format(name)) end
end

-- Sync to my guide accepted from the member under `key` (Party.AcceptSync).
function PartyLink.Accepted(key, name)
	if not on() then return end
	local w = ns.Party.Where(key)
	follow(key, name, w and w.guide)
end

-- You asked the party to sync to you (Party.RequestSync): you lead, and follow nobody.
function PartyLink.Leading()
	if not on() or not PartyLink.Follows() then return end
	setFollow(nil)
	ns.Print(L["You lead now: your guide no longer follows a party member's."])
end

-- /hophopquest party unfollow.
function PartyLink.Unfollow()
	if not PartyLink.Follows() then
		ns.Print(L["Your guide follows nobody's."])
		return false
	end
	setFollow(nil)
	ns.Print(L["Your guide no longer follows a party member's."])
	return true
end

-- A Sync to my guide request (Party.lua's onSyncRequest, the request on its prompt): from the member you follow it is
-- taken with no prompt, now or once you are free. True when it is taken here.
function PartyLink.Takes(req)
	if not (on() and req and req.key == PartyLink.Follows()) then return false end
	if PartyLink.Busy() then
		held = req
		later(PartyLink.RETRY)
	else
		ns.Party.AcceptSync(req)
	end
	return true
end

-- The prompt's line on what accepting also does, or nil with the link off.
function PartyLink.PromptLine(name)
	if not on() then return nil end
	return L["Accepting also keeps your guide on %s's while you play together, with no more prompts."]:format(name)
end

-- Your guide onto the place of the member under `key` (Party.Where's `w`). True when it moved.
local function moveTo(key, w)
	local ok, code, why = ns.Party.MoveTo(w.at, ns.Party.Who(key), w.name)
	followed[key] = w.guide
	if ok then return true end
	if code == "x" then
		ns.Print(why == "c" and L["Can't follow %s's guide: it isn't for your character."]:format(w.name)
			or why == "s" and L["Can't follow %s's guide: your copy of it lacks their step."]:format(w.name)
			or L["Can't follow %s's guide: you don't have it, or its guide pack is off."]:format(w.name))
	end
	return false
end

-- A look at the member you follow: a request held while you were busy, then their guide.
look = function()
	local key = PartyLink.Follows()
	if not present(key) then return end
	if held then
		if PartyLink.Busy() then return later(PartyLink.RETRY) end
		local req = held
		held = nil
		ns.Party.AcceptSync(req)
		return
	end
	local w = ns.Party.Where(key)
	if not (w and ns.Party.Shareable(w.guide)) or followed[key] == w.guide then return end
	if not w.other then
		-- Their guide is yours already: nothing moves, and your step stays yours.
		followed[key] = w.guide
		return
	end
	local now = GetTime()
	if not (seen and seen.key == key and seen.guide == w.guide) then seen = { key = key, guide = w.guide, at = now } end
	if now - seen.at < PartyLink.SETTLE then return later(PartyLink.SETTLE - (now - seen.at) + 0.1) end
	if PartyLink.Busy() then return later(PartyLink.RETRY) end
	if moveTo(key, w) then ns.Print(L["Following %s: your guide is on theirs now, at their step."]:format(w.name)) end
end
PartyLink.Look = function() look() end

-- Join (the party line): your guide onto the place of the member under `key`, and follow them from now on.
function PartyLink.Join(key)
	local w = on() and present(key) and ns.Party.Where(key)
	if not (w and ns.Party.Shareable(w.guide)) then return false end
	local busy = PartyLink.Busy()
	if busy == "combat" then
		ns.Print(L["You're in a fight: try again after it."])
		return false
	end
	if not moveTo(key, w) then return false end
	follow(key, w.name, w.guide)
	return true
end

-- Who leads the party's guide: the roster key of a member, true for you, or nil. Whom you follow while they are here;
-- else the party leader on a guide the party can share; else you on one, then the first member (by name) on one.
-- A second value: Party.MyPos(), read once for the callers.
local function leaderKey()
	local n = GetNumSubgroupMembers and GetNumSubgroupMembers() or 0
	for i = 1, n do
		local unit = "party" .. i
		if UnitIsGroupLeader and UnitIsGroupLeader(unit) then return ns.Compat.UnitFullName(unit) end
	end
	return nil
end
function PartyLink.Lead()
	local P = ns.Party
	if not (on() and P and P.IsLive()) then return nil end
	local f = PartyLink.Follows()
	if present(f) then return f, P.MyPos() end
	local mine = P.MyPos()
	local iCan = mine ~= nil and mine.step ~= nil and P.Shareable(mine.guide)
	local lk = leaderKey()
	if iCan and UnitIsGroupLeader and UnitIsGroupLeader("player") then return true, mine end
	local function can(key)
		local w = present(key) and P.Where(key, mine)
		return w and P.Shareable(w.guide) or false
	end
	if lk and can(lk) then return lk, mine end
	if iCan then return true, mine end
	for _, m in ipairs(P.Members()) do
		if can(m.key) then return m.key, mine end
	end
	return nil
end

-- The party line's action, or nil: { label, tip, line (what the line says without a party line of its own), run }.
function PartyLink.Action()
	local lead, mine = PartyLink.Lead()
	if not lead then return nil end
	local P = ns.Party
	if lead == true then
		local off
		for _, m in ipairs(P.Members()) do
			local w = present(m.key) and P.Where(m.key, mine)
			if w and (w.other or (w.steps and w.steps <= -PartyLink.DRIFT)) then
				off = w
				break
			end
		end
		if not off then return nil end
		return {
			label = L["Sync party"],
			tip = L["Asks your party to move to your step. A member who said yes before moves at once; the others get a prompt."],
			line = off.other and L["%s: other guide"]:format(off.name) or L["%s: %d steps behind"]:format(off.name, -off.steps),
			run = function() return P.RequestSync() end,
		}
	end
	local w = P.Where(lead, mine)
	if not (w and P.Shareable(w.guide)) then return nil end
	if not (w.other or (w.steps and w.steps >= PartyLink.DRIFT)) then return nil end
	return {
		label = w.other and L["Join %s"]:format(w.name) or L["Catch up"],
		tip = L["Moves your guide to %s's step, opening their guide when needed. Your guide then follows theirs while you play together."]:format(w.name),
		line = w.other and L["%s: other guide"]:format(w.name) or L["%s: %d steps ahead"]:format(w.name, w.steps),
		run = function() return PartyLink.Join(lead) end,
	}
end

-- The party debug line (Party.Debug, the routing report's party block): whom you follow and who leads, by no name
-- (the one you follow can be out of the party, where the report's scrub does not know them), and what is pending.
function PartyLink.Debug()
	local key, lead = PartyLink.Follows(), PartyLink.Lead()
	local follows = not key and "nobody" or present(key) and "a member here" or "someone not in the party"
	local leads = lead == true and "you" or lead == key and lead ~= nil and "the one you follow" or lead and "a member" or "nobody"
	local w = key and present(key) and ns.Party.Where(key)
	return ("link %s: follows %s, lead %s, their guide %s, followed %s, held %s"):format(on() and "on" or "off", follows, leads,
		tostring(w and w.guide), tostring(key and followed[key]), tostring(held ~= nil))
end

for _, msg in ipairs({ "PARTY_PROGRESS", "GUIDE_CHANGED" }) do ns.On(msg, PartyLink.Look) end
ns.RegisterEvent("PLAYER_REGEN_ENABLED", PartyLink.Look)
