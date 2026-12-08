-- The look a new account starts on: Aurora. An account HopHopQuest knew before (ns.IsNewAccount false) keeps the look it
-- has, the house style when it never picked one, so nothing changes under a player. The skin is written once, as a
-- setting of the account's own (ui.skin), so a pick in Settings, Presets or Install replaces it as any other. Without
-- the Aurora skin installed nothing is written and the house style draws.
-- HopHopQuestDB.skinStarted marks it done either way, as HopHopQuestDB.lineStyleKept does for the route line (Maps/RouteLines.lua).

local ADDON, ns = ...

local START_SKIN = "aurora"

-- Whether an installed skin addon declares `id` (Theme.InstalledSkins reads each addon's X-HopHopQuest-Skin line).
local function installed(id)
	local Theme = ns.Theme
	for _, rec in ipairs(Theme and Theme.InstalledSkins and Theme.InstalledSkins() or {}) do
		for _, have in ipairs(rec.ids) do
			if have == id then return true end
		end
	end
	return false
end

local function start()
	local db = ns.DB()
	if db.skinStarted then return end
	db.skinStarted = true
	if not (ns.IsNewAccount and ns.IsNewAccount() and installed(START_SKIN)) then return end
	if type(db.settings.ui) ~= "table" then db.settings.ui = {} end
	if db.settings.ui.skin == nil then db.settings.ui.skin = START_SKIN end
end

-- Start is public for the tests: it runs at init, once.
ns.UI.NewAccountSkin = { Start = start }
ns.OnInit(start)
