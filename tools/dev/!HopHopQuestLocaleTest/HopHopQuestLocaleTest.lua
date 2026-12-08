-- !HopHopQuestLocaleTest: a developer's addon, never shipped. On an English
-- client it makes HopHopQuest load as on a client in another language, through
-- the same path a real one takes: Core/Names.lua reads GetLocale() at load,
-- so Core/Locale.lua asks for HopHopQuest_<locale> with C_AddOns.LoadAddOn while
-- HopHopQuest's own files are still loading (#1295), and the folder's files
-- check GetLocale() themselves.
--
-- GetLocale() answers LOCALE only to HopHopQuest's files (Interface/AddOns/
-- HopHopQuest/...) and the language folders (HopHopQuest_xxXX/...); everything
-- else, the Recorder, Blizzard's UI and other addons, gets the client's own.
-- The "!" makes the client load it before HopHopQuest.
--
-- Try it: copy this folder into Interface/AddOns, keep HopHopQuest_deDE
-- installed and enabled, start the game (or /reload) and check:
--   /dump HopHopQuest.Names.PackName()      -> "HopHopQuest_deDE" (the test is on)
--   /dump BINDING_NAME_HOPHOPQUEST_NEXT     -> "Nächster Schritt": the early
--      load worked. "Next step" while guide texts are German: the client
--      refused the load during HopHopQuest's own (key bindings and the options'
--      labels stay English); HopHopQuest's debug log has "Locale: HopHopQuest_deDE
--      not loaded: <reason>".
-- Then delete the folder and /reload: it replaces the global GetLocale, which
-- taints it for the session.

local LOCALE = "deDE"

local real = GetLocale
local function hophopquests(where)
	return where:find("[/\\]HopHopQuest[/\\]") ~= nil or where:find("[/\\]HopHopQuest_%a%a%u%u[/\\]") ~= nil
end

function GetLocale()
	local where = debugstack and debugstack(2, 1, 0) or ""
	if hophopquests(where) then return LOCALE end
	return real()
end
