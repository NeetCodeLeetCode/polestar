-- Free mode's turn rule (fork): the arrow does not go back to a quest it turned away from while nothing changed
-- but where the player stands. A pick scores every quest from the player's place, and a score can step as the
-- player walks (a quest comes within Order.BALANCED.here, a walk estimate changes). One step turns the arrow
-- from A to B, the next turns it back to A, and the player sees A, B, A within seconds of one walk. The pick's
-- hold (Order.HOLD) only asks for a clear lead, and a step is one. So each turn of a walk is kept: the quest
-- left waits behind the others until the quest log or a setting changes (the plan reads something new), or
-- the player walks away from the quest the arrow leads to (Course.Reach.Away, as every planner hands back).
--
--   Turn.Before(sig, rows)   before a plan: sig is what the plan reads (Free.lua's signature), rows the last plan's
--   Turn.After(rows)         after it: rows the new plan's, its first quest first
--   Turn.Barred() -> { [quest] = true } | nil   the quests that do not come first in the plan made now
--   Turn.Reset()             Free mode stops, or the player chooses (a forced plan, a skip)

local ns = HopHopQuest

local Turn = {}
ns.FreeTurn = Turn

local sig -- what the last plan read
local walk -- whether the plan made now reads what the last one read: only the player's place differs
local first -- the quest that came first in the last plan
local bar -- the quests the arrow turned away from since `sig` changed, nil when none
local near, count -- the nearest the player came to the first quest's place since the last turn (Course.Reach.Away)

-- The player's yards to the first quest's place of a plan's rows, nil when it has no place.
local function yardsTo(rows)
	local r = rows and rows[1]
	local from = ns.PlayerPoint()
	local s = r and r.place and from and ns.DirectTravelCost(from, r.place)
	return s and s * ns.FreeOrder.RUN or nil
end

function Turn.Reset()
	sig, walk, first, bar, near, count = nil, false, nil, nil, nil, nil
end

function Turn.Before(now, rows)
	walk = now == sig
	sig = now
	if not bar then return end
	local yards, away = walk and yardsTo(rows), nil
	if yards then near, count, away = ns.Course.Reach.Away(near, count, yards, 1) end
	if away or not yards then bar, near, count = nil, nil, nil end
end

function Turn.After(rows)
	local quest = rows and rows[1] and rows[1].quest or nil
	if walk and first and quest and quest ~= first then
		bar = bar or {}
		bar[first] = true
		-- A new first quest: the nearest approach starts from here.
		near, count = yardsTo(rows), 1
	end
	first = quest
end

function Turn.Barred()
	return bar
end

-- Free mode stopped: the next start plans from nothing.
ns.On("FREE_MODE", function(on)
	if not on then Turn.Reset() end
end)
-- A skip or its Undo in Free mode's list is the player's own choice, as a forced plan is (Free.Plan).
ns.On("PLAYER_SKIPPED_STEP", Turn.Reset)
