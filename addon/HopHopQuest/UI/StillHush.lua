-- The Still to do block, quiet (fork, rides on switch fork.worthIt for the verdicts it reads). Two rules, one for each layout
-- of the guide window (Standard's block and Atlas's card):
--
-- 1. A close that holds (UI/CloseHold.lua, the rule the On the way and Optional cards share). The Atlas card's × used to close the
--    card for the step only, so the next step brought it back. Now × hushes the block's rows until a quest comes that the block did
--    not hold ("new quest left behind") or a quest that was not worth the trip becomes worth it ("now worth it"). The block's
--    heading says why it came back until the step changes.
-- 2. Rows not worth the trip fold into one line. "2 more, not worth the trip", or "3 quests, none worth the trip" when no row
--    pays. A click lists them; a click again folds them. A row with no verdict (the switch is off, or none was weighed) is
--    never folded: nothing says it is not worth it.
--
--   Hush.Item(key, worthy) -> item     one Still to do row's key ("b<quest>", "c<quest>") and whether it is worth the trip
--   Hush.Check(items, applies, step) -> hidden, reason   whether the Still to do rows stay shut now (the block's Along the way rows
--                                      stay), and, if they just came back, the reason (until the step changes). `applies`: the live
--                                      window shows Still to do (a guide kind or a switch can turn it off, which leaves the hush as it
--                                      is). A layout with no × (Hush.closes) never hushes.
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

local hold = UI.CloseHold.New("along", L["new quest left behind"])
Hush.closes = UI.CloseHold.closes
Hush.Closable = UI.CloseHold.Closable

function Hush.Item(key, worthy)
	return { key = key, extra = worthy and { { key = "w" .. key, why = L["now worth it"] } } or nil }
end

function Hush.Check(items, applies, step) return hold:Check(items, applies, step) end
function Hush.Close() return hold:Close() end
-- The × has Still to do rows to hush: some show now, and the layout closes them.
function Hush.Has() return hold:Has() end
function Hush.Reason() return hold:Reason() end

local open = false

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
