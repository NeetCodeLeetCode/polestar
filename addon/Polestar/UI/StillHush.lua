-- The Still to do block, quiet (fork, rides on switch fork.worthIt for the verdicts it reads). Two rules, one for each layout
-- of the guide window (Standard's block and Atlas's card):
--
-- 1. A close that holds. The Atlas card's × used to close the card for the step only, so the next step brought it back (the player
--    pressed × again and again). Now × hushes the block's rows. It stays shut until something real changes:
--      a quest comes that the block did not hold when it was closed ("new quest"), or
--      a quest that was not worth the trip when it was closed becomes worth it ("worth the trip").
--    A quest that goes away, or a worth that falls, brings nothing back. The hush is kept per character. When the block comes
--    back, its heading says why until the player closes it again.
-- 2. Rows not worth the trip fold into one line. "2 more, not worth the trip", or "3 quests, none worth the trip" when no row
--    pays. A click lists them; a click again folds them. A row with no verdict (the switch is off, or none was weighed) is
--    never folded: nothing says it is not worth it.
--
--   Hush.Item(key, worthy) -> item     one Still to do row's key ("b<quest>", "c<n>") and whether it is worth the trip
--   Hush.Check(items) -> hidden, reason  whether the block stays shut now (and, if it just came back, the reason). No items clear the hush.
--   Hush.Close() -> bool               hush the rows of the last Check; false when the block held no Still to do rows
--   Hush.Has() -> bool                 the last Check saw Still to do rows
--   Hush.Reason() -> text | nil        why the block came back
--   Hush.Split(entries, open) -> shown, folded   entries: { notWorth = bool }; open: show them all
--   Hush.Open(), Hush.Toggle()         the fold's state (this session)

local ADDON, ns = ...
local UI, L = ns.UI, ns.L
local Hush = {}
UI.StillHush = Hush

local last, reason, open = {}, nil, false

local function saved(make)
	local s = ns.CharState()
	if type(s.stillHush) ~= "table" and make then s.stillHush = {} end
	return s.stillHush
end

function Hush.Item(key, worthy)
	return { key = key, worthy = worthy == true }
end

local function keysOf(items)
	local set = {}
	for _, it in ipairs(items) do
		set[it.key] = true
		if it.worthy then set["w" .. it.key] = true end
	end
	return set
end

function Hush.Check(items)
	last = items
	if #items == 0 then
		local s = saved(false)
		if s then ns.CharState().stillHush = nil end
		reason = nil
		return false, nil
	end
	local s = saved(false)
	if not s then return false, reason end
	local now, newWorth, newOne = keysOf(items), false, false
	for k in pairs(now) do
		if not s[k] then
			if k:sub(1, 1) == "w" then newWorth = true else newOne = true end
		end
	end
	if newWorth or newOne then
		ns.CharState().stillHush = nil
		reason = newWorth and L["worth the trip"] or L["new quest"]
		return false, reason
	end
	-- A row that went away leaves the hush: if it comes back, that is new. A worth that fell stays in it (the row is still here),
	-- so a worth that flickers around the bar brings nothing back.
	for k in pairs(s) do
		if not now[k:sub(1, 1) == "w" and k:sub(2) or k] then s[k] = nil end
	end
	return true, nil
end

function Hush.Close()
	if #last == 0 then return false end
	ns.CharState().stillHush = keysOf(last)
	reason = nil
	return true
end

function Hush.Has() return #last > 0 end
function Hush.Reason() return reason end

function Hush.Split(entries, show)
	if show then return #entries, 0 end
	local shown, folded = 0, 0
	for _, e in ipairs(entries) do
		if e.notWorth then folded = folded + 1 else shown = shown + 1 end
	end
	return shown, folded
end

function Hush.Open() return open end
function Hush.Toggle() open = not open end

-- The fold's line: "2 more, not worth the trip" or, when no row pays, "3 quests, none worth the trip". Open: how to fold them again.
function Hush.FoldText(folded, shown)
	if open then return L["Hide the ones not worth the trip"] end
	if shown == 0 then
		return folded == 1 and L["1 quest, not worth the trip"] or L["%d quests, none worth the trip"]:format(folded)
	end
	return L["%d more, not worth the trip"]:format(folded)
end
