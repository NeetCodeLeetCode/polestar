-- env: ui stub_gamepad.lua
-- The Gamepad page (UI/Gamepad.lua, UI/GamepadGuide.lua): the game's gamepad on and plugged in, the keyboard and
-- mouse interface (gamepad.rs). The settings window opened and closed again, read as the gamepad sees it: who
-- holds the buttons, the hint bar, the B chip by its close button; each key binding's row binds a key, which the
-- game then runs the action for and the addon names.
local G, UI
local function options(read)
	UI.ShowOptions("gamepad")
	stub.advance(0.3)
	local out = read()
	HopHopQuestOptions:Hide()
	stub.advance(0.1)
	return out
end
local function holds() return options(function() return { owner = G.owner == HopHopQuestOptions, overrides = stub.overrideCount() } end) end
local function hints() return options(function() return HopHopQuestPadHints ~= nil and HopHopQuestPadHints:IsVisible() or false end) end
-- The B chip by the window's close button: a letter, or the PlayStation's circle.
local function chip()
	return options(function()
		local p = HopHopQuestPadBadge and HopHopQuestPadBadge:IsVisible() and HopHopQuestPadBadge.parts[1]
		return p and { text = p.text:IsShown() and p.text:GetText() or false, tex = p.tex:IsShown() and p.tex:GetTexture() or false } or false
	end)
end
local MOUSE = { ["gamepad.withMouse"] = true }
-- A bound key pressed: the action the game runs for it, and the key the addon shows for the action.
local function bound(action)
	return { bind = "F9", probe = function()
		stub.press("F9")
		local ran = stub.pad.ran[#stub.pad.ran] or false
		for i = #stub.pad.ran, 1, -1 do stub.pad.ran[i] = nil end
		return { ran = ran, shown = G.KeyText(action) or false }
	end }
end
return {
	setup = function()
		G, UI = HopHopQuest.Gamepad, HopHopQuest.UI
		uistub.setGuide(uistub.elwynn, 3)
	end,
	probes = {
		["gamepad.withMouse"] = function() return { active = G.IsActive(), holds = holds(), hints = hints() } end,
		["gamepad.navigate"] = { with = MOUSE, probe = holds },
		["gamepad.hints"] = { with = MOUSE, probe = hints },
		["gamepad.glyphs"] = { with = MOUSE, value = "playstation", probe = chip },
		["action:HOPHOPQUEST_NEXT"] = bound("HOPHOPQUEST_NEXT"),
		["action:HOPHOPQUEST_PREV"] = bound("HOPHOPQUEST_PREV"),
		["action:HOPHOPQUEST_NEXT_WAYPOINT"] = bound("HOPHOPQUEST_NEXT_WAYPOINT"),
		["action:HOPHOPQUEST_PREV_WAYPOINT"] = bound("HOPHOPQUEST_PREV_WAYPOINT"),
		["action:HOPHOPQUEST_FOCUS"] = bound("HOPHOPQUEST_FOCUS"),
		["action:HOPHOPQUEST_TOGGLE"] = bound("HOPHOPQUEST_TOGGLE"),
		["action:HOPHOPQUEST_HIDE"] = bound("HOPHOPQUEST_HIDE"),
		["action:HOPHOPQUEST_REOPEN_TAB"] = bound("HOPHOPQUEST_REOPEN_TAB"),
		-- Run a command (UI/CommandBox.lua): the button opens the command box.
		["Keybinds & Gamepad:Run a command"] = { press = true, probe = function() local f = UI.CommandBox.Frame() return f ~= nil and f:IsShown() end },
		["action:HOPHOPQUEST_MENU"] = bound("HOPHOPQUEST_MENU"),
		["action:HOPHOPQUEST_FREE_QUESTS"] = bound("HOPHOPQUEST_FREE_QUESTS"),
		["action:HOPHOPQUEST_OPTIONS"] = bound("HOPHOPQUEST_OPTIONS"),
		["action:HOPHOPQUEST_REPORT"] = bound("HOPHOPQUEST_REPORT"),
		-- Pause's key binding, on Guide > Window beside its switch (#1937).
		["action:HOPHOPQUEST_PAUSE"] = bound("HOPHOPQUEST_PAUSE"),
		["action:CLICK HopHopQuestQuestItemButton:LeftButton"] = bound("CLICK HopHopQuestQuestItemButton:LeftButton"),
		["action:CLICK HopHopQuestTargetButton:LeftButton"] = bound("CLICK HopHopQuestTargetButton:LeftButton"),
		["action:CLICK HopHopQuestRareButton:LeftButton"] = bound("CLICK HopHopQuestRareButton:LeftButton"),
		["action:CLICK HopHopQuestHearthButton:LeftButton"] = bound("CLICK HopHopQuestHearthButton:LeftButton"),
		["action:CLICK HopHopQuestStepButton:LeftButton"] = bound("CLICK HopHopQuestStepButton:LeftButton"),
		["action:CLICK HopHopQuestTravelButton:LeftButton"] = bound("CLICK HopHopQuestTravelButton:LeftButton"),
	},
}
