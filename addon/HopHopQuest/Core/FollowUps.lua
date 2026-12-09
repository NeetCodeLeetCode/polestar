-- Follow-up pick-up: the quest an NPC hands on right after a quest the player just handed in, which no guide
-- takes. The route builder leaves some chain ends out, and Automation closed their window (behavior.closeSkipped).
-- This takes the follow-up when it fits the character, so the chain goes on at the NPC the player stands at and
-- costs no walking. Its objectives then show among the log's quests (While you are here, the hand-in stop).
--
--   FollowUps.Took(q) -> bool   this file took quest q for the character (Engine.AdviceHold reads it)
--
-- Read by Core/Automation.lua (Automation's accept of a quest the guide takes, and its close of a window the
-- guide skips). Reads the quest database (HopHopQuest.QuestDB), when it is loaded; without it nothing is taken.
--
-- A follow-up is taken when all of these hold:
--   * a quest was handed in at most WINDOW seconds ago and the quest lists it among its prerequisites;
--   * the NPC the player stands at starts it (the quest database says so);
--   * it is open to the character now (QuestDB.CheckAvailable: race, class, level, prerequisites, not grey) and
--     its level is at most the character's level plus ABOVE;
--   * it is no timed quest, no escort the guide knows and not on the slow list (data/codex/slow-quests.json);
--   * the route would drop it (no guide takes it), so it must measure as worth it (RoutePlan.Verdict "keep": good XP
--     now) or measure nothing (no XP data loaded); poor or middling XP and a dungeon's quest are left;
--   * the log keeps SPARE free places after it;
--   * the open guide is not Free mode: there the player picks their own quests.
-- The quest database has no group or elite flag: the level cap is what keeps group quests out.

local ADDON, ns = ...
local L = ns.L

local FollowUps = {}
ns.FollowUps = FollowUps

local WINDOW = 6 -- seconds from a hand-in to the window the game opens for its follow-up (Automation waits at most 2)
local ABOVE = 0  -- levels above the character a follow-up may be
local SPARE = 5  -- free places the log keeps after it

-- The quest just handed in: { quest, at }.
local last

ns.RegisterEvent("QUEST_TURNED_IN", function(_, questID)
	if type(questID) ~= "number" then return end
	last = { quest = questID, at = GetTime() }
end)

-- The feature switch (Core/ForkFlags.lua, "My features").
local function enabled()
	return ns.Fork.On("followUps")
end

local function has(list, v)
	for i = 1, #(list or {}) do
		if list[i] == v then return true end
	end
	return false
end

-- Free mode (Lookup/Free.lua) is the player's own pick of quests: nothing is taken for them there.
local function inFree()
	local E, F = ns.Engine, ns.Free
	local g = E and E.GetGuide and E.GetGuide()
	return F ~= nil and g ~= nil and F.IsGuide(g.id) == true
end

-- Whether quest q, offered at the NPC the player talks to, is the follow-up of the quest just handed in and fits
-- the character. Second result: why not, for the debug log.
function FollowUps.Wants(q)
	if not (q and q ~= 0) then return false, "no quest" end
	if not enabled() then return false, "switched off" end
	if inFree() then return false, "Free mode is the open guide" end
	if not last or GetTime() - last.at > WINDOW then return false, "no hand-in just now" end
	local C, Q = ns.Compat, ns.QuestDB
	if not (Q and Q.IsLoaded and Q.IsLoaded()) then return false, "no quest database" end
	local quest = Q.GetQuest(q)
	if not quest then return false, "unknown quest" end
	if not (has(quest.pre, last.quest) or has(quest.preAll, last.quest)) then return false, "not the follow-up of the quest handed in" end
	local npc = C.GetNpcID("npc")
	if not (npc and has(quest.start.npc, npc)) then return false, "another NPC starts it" end
	if quest.limit then return false, "a timed quest" end
	local E = ns.Engine
	if E and E.EscortQuest and E.EscortQuest(q) then return false, "an escort" end
	if ns.SlowQuestList and ns.SlowQuestList.Slow(q) then return false, "on the slow list" end
	local info = C.GetPlayerInfo()
	if quest.level and info and quest.level > (info.level or 1) + ABOVE then return false, "above the character's level" end
	local ctx = Q.PlayerContext(info)
	local ok, why = Q.CheckAvailable(q, ctx, C.IsQuestCompleted, C.IsOnQuest)
	if not ok then return false, why end
	-- The guide does not take it, so the route will drop it (the Quest Room's "Not handed in on this route"): take it
	-- only when its own measured XP makes it worth it (Verdict "keep") or nothing is measured (no data loaded: as before),
	-- never poor work, middling XP or a dungeon's quest (RoutePlan.Verdict and Worth, the Room's rule).
	local P = ns.RoutePlan
	local group, key
	if P and P.Verdict then group, key = P.Verdict(q) end
	if group == "skip" or group == "dungeon" or key == "mid" then return false, "the route drops it and it is not worth it (" .. tostring(key or group) .. ")" end
	if C.GetLogCap() - #C.GetLogQuests() < SPARE + 1 then return false, "the log is nearly full" end
	return true
end

-- The quests taken for this reason, for the character: Route advice (Engine.AdviceHold) says nothing about them,
-- so it never calls off course a quest this file took a moment ago.
local function taken()
	local st = ns.CharState()
	if type(st.followUps) ~= "table" then st.followUps = {} end
	return st.followUps
end

function FollowUps.Took(q)
	return q ~= nil and taken()[q] == true
end

-- Says the quest was taken for this reason, once (Automation, after its accept).
local told = {}
function FollowUps.Tell(q, title)
	taken()[q] = true
	if told[q] then return end
	told[q] = true
	if not title or title == "" then title = tostring(q) end
	ns.Notice(L["Took %s: it follows the quest you just handed in, and the guide does not take it."]:format(ns.Quoted(title)))
end

-- A follow-up is HopHopQuest's own offer: the accept allow list takes it only where the shared offer rule (Lookup.OfferBlock)
-- agrees too, and with its gate (a quest skipped by hand, a full log).
ns.AcceptAllow.Feed("followUp", function(q) return FollowUps.Wants(q) end, { offer = true })
