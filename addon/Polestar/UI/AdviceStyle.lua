-- The advisor's colour (fork, Core/Advice.lua): the gain in a notice, "Better: ...", the XP a line adds, the pay of a
-- stop, is in the theme's success colour; the cost and the rest stay in the text's own. One helper, so the toast, the
-- Next stop card and the guide window's strip read alike in every look. The words stay (a colour is never the only
-- cue). Plain strings in, strings with a colour escape out: no frames.
--
--   UI.AdviceStyle.Gain(text) -> text in the success colour; nil for nil or ""
--   UI.AdviceStyle.Detour(text) -> text in the detour colour (a modified route: Core/Detour.lua); nil for nil or ""
--   UI.AdviceStyle.Mark(text, part) -> text with its first plain part in the success colour; text itself when it has
--                                      none (a number a language wrote another way)

local ADDON, ns = ...
local UI, Theme = ns.UI, ns.Theme

local AS = {}
UI.AdviceStyle = AS

local function wrap(text, token)
	return "|c" .. Theme.Hex(token or "success") .. text .. "|r"
end

function AS.Gain(text)
	if type(text) ~= "string" or text == "" then return nil end
	return wrap(text)
end

function AS.Detour(text)
	if type(text) ~= "string" or text == "" then return nil end
	return wrap(text, "detour")
end

function AS.Mark(text, part)
	if type(text) ~= "string" then return text end
	part = tostring(part or "")
	local from, to = text:find(part, 1, true)
	if part == "" or not from then return text end
	return text:sub(1, from - 1) .. wrap(part) .. text:sub(to + 1)
end
