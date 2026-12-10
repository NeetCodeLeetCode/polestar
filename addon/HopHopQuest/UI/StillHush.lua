-- The Still to do block, quiet (fork, rides on switch fork.worthIt for the verdicts it reads). Two rules, one for each layout
-- of the guide window (Standard's block and Atlas's card):
--
-- 1. Only rows to act on show. A row not worth the trip does not show at all: no row, no fold line, no count. A list of work
--    the player is told not to do nags like an unfinished to-do list. Its quest stays in the log, and its row comes back by
--    itself once the trip pays (the walk gets short, or the route ahead pays less). A row with no verdict (the switch is off,
--    or none was weighed) always shows: nothing says it is not worth it.
-- 2. A close that holds (UI/CloseHold.lua, the rule the On the way and Optional cards share). × hushes the block's rows until a
--    row shows that the block did not hold: "now worth it" for a quest worth the trip, "new quest left behind" for one with no
--    verdict. The block's heading says why it came back until the step changes.
--
--   Hush.Shows(token) -> bool          whether a row with this verdict token (UI.StillVerdict) shows
--   Hush.Item(key, worthy) -> item     one shown row's key ("b<quest>", "c<quest>") and whether it is worth the trip
--   Hush.Check(items, applies, step) -> hidden, reason   whether the Still to do rows stay shut now (the block's Along the way rows
--                                      stay), and, if they just came back, the reason (until the step changes). `applies`: the live
--                                      window shows Still to do (a guide kind or a switch can turn it off, which leaves the hush as it
--                                      is). A layout with no × (Hush.closes) never hushes.
--   Hush.closes                        layout id -> true: the layout has a × that calls Hush.Close (Atlas registers itself)
--   Hush.Close() -> bool               hush the rows of the last Check; false when the block held no Still to do rows
--   Hush.Has() -> bool                 the last Check saw Still to do rows
--   Hush.Reason() -> text | nil        why the block came back

local ADDON, ns = ...
local UI, L = ns.UI, ns.L
local Hush = {}
UI.StillHush = Hush

local hold = UI.CloseHold.New("along", L["new quest left behind"])
Hush.closes = UI.CloseHold.closes
Hush.Closable = UI.CloseHold.Closable

-- The verdict's token: "success" worth the trip, "textMuted" not worth it, nil no verdict.
function Hush.Shows(token) return token ~= "textMuted" end

function Hush.Item(key, worthy)
	return { key = key, why = worthy and L["now worth it"] or nil }
end

function Hush.Check(items, applies, step) return hold:Check(items, applies, step) end
function Hush.Close() return hold:Close() end
-- The × has Still to do rows to hush: some show now, and the layout closes them.
function Hush.Has() return hold:Has() end
function Hush.Reason() return hold:Reason() end
