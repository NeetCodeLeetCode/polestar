-- The Still to do block, quiet (fork, rides on switch fork.worthIt for the verdicts it reads). Two rules, one for each layout
-- of the guide window (Standard's block and Atlas's card):
--
-- 1. A close that holds. The Atlas card's × used to close the card for the step only, so the next step brought it back (the player
--    pressed × again and again). Now × hushes the block's rows. It stays shut until something real changes:
--      a quest comes that the block did not hold when it was closed ("new quest left behind"), or
--      a quest that was not worth the trip when it was closed becomes worth it ("now worth it").
--    A quest that goes away, or a worth that falls, brings nothing back. The hush is kept per character. When the block comes
--    back, its heading says why until the player closes it again.
-- 2. Rows not worth the trip fold into one line. "2 more, not worth the trip", or "3 quests, none worth the trip" when no row
--    pays. A click lists them; a click again folds them. A row with no verdict (the switch is off, or none was weighed) is
--    never folded: nothing says it is not worth it.
--
--   Hush.Item(key, worthy) -> item     one Still to do row's key ("b<quest>", "c<quest>") and whether it is worth the trip
--   Hush.Check(items, applies, step) -> hidden, reason   whether the Still to do rows stay shut now (the block's Along the way rows
--                                      stay), and, if they just came back, the reason (until the step changes). `applies`: the live
--                                      window shows Still to do (a guide kind or a switch can turn it off, which leaves the hush as it
--                                      is). No items with `applies` clear the hush. A layout with no × (Hush.closes) never hushes.
--   Hush.closes                        layout id -> true: the layout has a × that calls Hush.Close (Atlas registers itself)
--   Hush.Close() -> bool               hush the rows of the last Check; false when the block held no Still to do rows
--   Hush.Has() -> bool                 the last Check saw Still to do rows
--   Hush.Reason() -> text | nil        why the block came back
--   Hush.Split(entries, open) -> shown, folded   entries: { notWorth = bool }; open: show them all
--   Hush.Open(), Hush.Toggle()         the fold's state (this session)

local ADDON, ns = ...
local UI, L = ns.UI, ns.L
local Hush = {}
UI.StillHush = Hush

local last, reason, reasonStep, open, hushed = {}, nil, nil, false, false
Hush.closes = {}

function Hush.Closable()
	return ns.Theme ~= nil and Hush.closes[ns.Theme.LayoutId()] == true
end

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

function Hush.Check(items, applies, step)
	last, hushed = items, false
	if reasonStep ~= nil and step ~= reasonStep then reason, reasonStep = nil, nil end
	if not applies or not Hush.Closable() then return false, reason end
	local s = saved(false)
	if #items == 0 then
		if s then ns.CharState().stillHush = nil end
		reason, reasonStep = nil, nil
		return false, nil
	end
	if not s then return false, reason end
	local now, newWorth, newOne = keysOf(items), false, false
	for k in pairs(now) do
		if not s[k] then
			if k:sub(1, 1) == "w" then newWorth = true else newOne = true end
		end
	end
	if newWorth or newOne then
		ns.CharState().stillHush = nil
		reason, reasonStep = newWorth and L["now worth it"] or L["new quest left behind"], step
		return false, reason
	end
	-- A row that went away leaves the hush: if it comes back, that is new. A worth that fell stays in it (the row is still here),
	-- so a worth that flickers around the bar brings nothing back.
	for k in pairs(s) do
		if not now[k:sub(1, 1) == "w" and k:sub(2) or k] then s[k] = nil end
	end
	hushed = true
	return true, nil
end

function Hush.Close()
	if #last == 0 then return false end
	ns.CharState().stillHush = keysOf(last)
	reason, reasonStep = nil, nil
	return true
end

-- The × has Still to do rows to hush: some show now, and the layout closes them.
function Hush.Has() return #last > 0 and not hushed and Hush.Closable() end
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

-- The fold's line, in the row verdict's own words: "2 more, not worth it" or, when no row pays, "3 quests, none worth it". Open: how
-- to fold them again.
function Hush.FoldText(folded, shown)
	if open then return L["Hide these again"] end
	if shown == 0 then
		return folded == 1 and L["1 quest, not worth it"] or L["%d quests, none worth it"]:format(folded)
	end
	return L["%d more, not worth it"]:format(folded)
end
