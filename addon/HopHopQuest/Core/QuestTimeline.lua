-- The quest timeline (fork; follows the switch fork.routingReport): one clock-timed line for each thing that happened to
-- a quest, so a reader sees the order of play without asking the player. Accepts say who took the quest (auto-accept or the
-- player's hand) and, for a hand accept, what the guide's plan says (the player log's verdict, Core/PlayerLog.lua). A hand-in
-- says who made it and the XP it paid. A quest that left the log with no hand-in is an abandon or a failure. Objective
-- progress (a kill, a looted quest item, a counted objective) is one line per change, from a diff of the quest log.
--
--   QuestTimeline.Entries() -> { entry, ... }   oldest first, the last MAX
--       entry = { at (GetTime), wall (time()), quest, kind, text, class }
--       kind: "accepted" | "progress" | "ready" | "turnin" | "left"
--       class: the player log's class for a hand accept or abandon ("plan" | "choice" | "off"), else nil
--   QuestTimeline.Counts() -> { accepted, progress, ready, turnin, left, byHand }
--   QuestTimeline.Clear()
-- Each entry fires ROUTING_LOGGED("quest", entry): the session log (HopHopQuest_SessionLog) keeps it. Ids and objective text
-- the game wrote, never a character name.

local ADDON, ns = ...
local type, tostring, pairs, ipairs = type, tostring, pairs, ipairs
local remove = table.remove

local QT = {}
ns.QuestTimeline = QT

QT.MAX = 120 -- lines kept
QT.SETTLE = 0.5 -- seconds a burst of quest log updates waits before one diff

local function now() return GetTime and GetTime() or 0 end
local function wall() return time and time() or nil end

local log, count = {}, 0
local counts = { accepted = 0, progress = 0, ready = 0, turnin = 0, left = 0, byHand = 0 }

function QT.Entries()
	local out = {}
	for i = 1, count do out[i] = log[i] end
	return out
end

function QT.Counts()
	local c = {}
	for k, v in pairs(counts) do c[k] = v end
	return c
end

function QT.Clear()
	for i = 1, count do log[i] = nil end
	count = 0
	for k in pairs(counts) do counts[k] = 0 end
end

function QT.On() return ns.Fork == nil or ns.Fork.On("routingReport") end

local function note(quest, kind, text, class, byHand)
	if not QT.On() then return nil end
	local e = { at = now(), wall = wall(), quest = quest, kind = kind, text = text, class = class }
	if count >= QT.MAX then
		remove(log, 1)
		count = count - 1
	end
	count = count + 1
	log[count] = e
	counts[kind] = counts[kind] + 1
	if byHand then counts.byHand = counts.byHand + 1 end
	ns.Fire("ROUTING_LOGGED", "quest", e)
	return e
end
QT.Note = note

---------------------------------------------------------------------------
-- Accept, hand-in, leave
---------------------------------------------------------------------------

local LABELS = { plan = "on the plan", choice = "your choice", off = "off the guide" }

ns.RegisterEvent("QUEST_ACCEPTED", function(...)
	local PL = ns.PlayerLog
	local q = PL and PL.LastNumber(...)
	if not q then return end
	if PL.ByHopHopQuest(q) then
		note(q, "accepted", ("quest %d accepted by auto-accept"):format(q))
		return
	end
	PL.Settled(function()
		local class = PL.Verdict("accept", PL.AcceptFacts(q))
		note(q, "accepted", ("quest %d accepted by hand, or started by an item or the game · %s"):format(q, LABELS[class] or class), class, true)
	end)
end)

-- QUEST_TURNED_IN sends (event, id, xp, money).
local turned = {}
ns.RegisterEvent("QUEST_TURNED_IN", function(...)
	local _, q, xp = ...
	if type(q) ~= "number" then return end
	turned[q] = now()
	local PL = ns.PlayerLog
	local auto = PL and PL.ByHopHopQuest(q)
	note(q, "turnin", ("quest %d handed in %s · %s XP"):format(q, auto and "by auto turn-in" or "by hand", tostring(type(xp) == "number" and xp or 0)), nil, not auto)
end)

ns.RegisterEvent("QUEST_REMOVED", function(_, q)
	if type(q) ~= "number" then return end
	local t = turned[q]
	if t and now() - t <= 3 then return end
	local PL = ns.PlayerLog
	local class = PL and PL.Verdict("abandon", { quest = q, listed = ns.Engine and ns.Engine.GuidesListing and ns.Engine.GuidesListing(q) or nil })
	note(q, "left", ("quest %d left the log with no hand-in (abandoned, or a timed quest failed)%s"):format(q, class and (" · " .. (LABELS[class] or class)) or ""), class, true)
end)

---------------------------------------------------------------------------
-- Progress: a diff of the quest log after each burst of updates
---------------------------------------------------------------------------

local last = nil -- [quest] = { ready = bool, [i] = numFulfilled }

local KIND = { monster = "kill", item = "item" }

local function snapshot()
	local C = ns.Compat
	local ids = C and C.GetLogQuests and C.GetLogQuests() or {}
	local now_ = {}
	for _, q in ipairs(ids) do
		local row = { ready = C.IsQuestReadyForTurnIn and C.IsQuestReadyForTurnIn(q) and true or false, objs = {} }
		for i, o in ipairs(C.GetQuestObjectives(q) or {}) do
			row.objs[i] = { have = o.numFulfilled, need = o.numRequired, text = o.text, type = o.type }
		end
		now_[q] = row
	end
	return now_
end

-- Compares the log with the last look: each objective that moved is one line, each quest that became ready another.
function QT.Diff()
	if not QT.On() then return end
	local nowLog = snapshot()
	local before = last
	last = nowLog
	if not before then return end
	for q, row in pairs(nowLog) do
		local old = before[q]
		if old then
			for i, o in ipairs(row.objs) do
				local was = old.objs[i]
				if was and o.have ~= was.have then
					note(q, "progress", ("quest %d · %s %s/%s%s"):format(q, KIND[o.type] or o.type or "objective", tostring(o.have), tostring(o.need),
						(o.text and o.text ~= "") and (" · " .. o.text) or ""))
				end
			end
			if row.ready and not old.ready then note(q, "ready", ("quest %d · every objective done, ready to hand in"):format(q)) end
		end
	end
end

local pending = false
local function soon()
	if pending or not QT.On() then return end
	pending = true
	ns.After(QT.SETTLE, function()
		pending = false
		QT.Diff()
	end)
end

for _, event in ipairs({ "QUEST_LOG_UPDATE", "UNIT_QUEST_LOG_CHANGED", "QUEST_WATCH_UPDATE", "QUEST_ACCEPTED" }) do ns.RegisterEvent(event, soon) end
