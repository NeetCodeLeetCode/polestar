-- The session log's loader (fork; switch fork.sessionLog, off by default, and it needs fork.routingReport). The log
-- itself is the folder HopHopQuest_SessionLog, loaded on demand: with the switch off it costs nothing, and its saved
-- file stays apart from HopHopQuestDB, which holds the names of the account's characters. The folder starts its session
-- when it loads (HopHopQuest_SessionLog/SessionLog.lua); a switch turned on again later starts it again from here.
--
-- Data.Pack refuses to load in combat: the load waits for the fight's end. Any other failure (the folder is missing
-- or turned off in the AddOns list) is said once in the chat.

local ADDON, ns = ...
local L = ns.L

local PART = "HopHopQuest_SessionLog"

local function wanted()
	local F = ns.Fork
	return F ~= nil and F.On("sessionLog") and F.On("routingReport")
end

local told = false
local load

local function afterCombat()
	ns.UnregisterEvent("PLAYER_REGEN_ENABLED", afterCombat)
	load()
end

load = function()
	if not wanted() then return end
	local SL = ns.SessionLog
	if SL then
		SL.Start()
		return
	end
	local ok, why = ns.Data.Pack(PART)
	if ok then return end
	if why == "combat" then
		ns.RegisterEvent("PLAYER_REGEN_ENABLED", afterCombat)
	elseif not told then
		told = true
		ns.Print(L["The session log is on, but the HopHopQuest Session Log addon did not load (%s). Turn it on in the AddOns list."]:format(tostring(why)))
	end
end

-- One line in the chat when the player turns the switch: what happens now, and where the file goes.
local function say(path)
	local F = ns.Fork
	if not (F and (path == "fork.sessionLog" or path == "fork.routingReport")) then return end
	local on = F.On("sessionLog")
	if path == "fork.routingReport" and not on then return end
	if on and F.Needs("sessionLog") then
		ns.Print(L["The session log waits for the Routing report switch. Turn on Routing report on the My features page."])
	elseif on then
		ns.Print(L["Session log on. The game saves it to SavedVariables\\HopHopQuest_SessionLog.lua when you log out or type /reload. Type /hophopquest mark to note a moment."])
	elseif path == "fork.sessionLog" then
		ns.Print(L["Session log off. Its file keeps what it already saved."])
	end
end

ns.OnLogin(load)
ns.On("SETTING_CHANGED", function(path)
	if path == nil or path == "" or path == "fork" or path == "fork.sessionLog" or path == "fork.routingReport" then
		if ns.IsLoggedIn() then
			load()
			say(path)
		end
	end
end)
