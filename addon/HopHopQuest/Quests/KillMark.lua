-- The quest mark (a sword, a bag, a skull or a !: Quests/QuestMark.lua) beside the mouse cursor while it rests on a mob an open quest objective still needs
-- (fork switch fork.killMark, the "My features" page). It tells a kill target at a glance, with no
-- target key and no nameplates. A raid marker would do the same, but SetRaidTarget is protected for addon
-- code (#4201, #4449), so the skull is drawn by this file and never touches the game's markers or a group's.
--
--   * One rule says which unit the player aims at (Aimed): with the mouse in free mode, the unit under the cursor
--     ("mouseover"); in mouselook (Action Combat Mode and other action cameras, where the cursor is hidden and
--     mouseover does not follow the crosshair), the soft enemy target under the crosshair, else the target.
--     In mouselook the skull sits beside the crosshair: where the game holds the hidden cursor, which an action
--     camera setup can move off the screen centre.
--   * Shown on a change of the aimed unit (mouseover, soft enemy or target) for a living, attackable unit whose npc id Quests.NeedsKill accepts;
--     the progress ("3/10") sits beside it when the objective has a count.
--   * Hidden when the mouse leaves the unit, the unit dies, the objective is done, the switch turns off,
--     or HopHopQuest is hidden. It follows the cursor in an OnUpdate that runs only while it shows.
--   * Every API read is guarded: a missing function or a secret value means no skull, never an error.
--   * The ping (fork.killPing) is a quiet sound, with a short pulse of the skull, once per mob the aim lands on;
--     one second apart at most, never in a fight. Skull and ping are two switches, so each, both or neither.
--   Quests.KillMarkShown() -> bool, text   (tests)

local ADDON, ns = ...
local Q = ns.QuestDB

local CURSOR_DX, CURSOR_DY = 14, -22 -- px from the cursor to the skull's top left
local SIZE = 18

local frame

local function build()
	local f = CreateFrame("Frame", nil, UIParent)
	f:SetSize(SIZE, SIZE)
	f:SetFrameStrata("TOOLTIP")
	f.tex = f:CreateTexture(nil, "OVERLAY")
	f.tex:SetAllPoints(f)
	local fs = f:CreateFontString(nil, "OVERLAY")
	local T = ns.Theme
	if T and T.Font then
		T.Font(fs, "small")
		T.SetOutline(fs, true)
	else
		fs:SetFontObject("GameFontHighlightSmall")
	end
	fs:SetPoint("LEFT", f, "RIGHT", 2, 0)
	f.count = fs
	f:Hide()
	return f
end

-- The unit the player aims at now: its token and whether the camera is in mouselook.
local UNITS_LOOK = { "softenemy", "target" }
local function aimed()
	local look = IsMouselooking and IsMouselooking() and true or false
	if not look then return "mouseover", false end
	for i = 1, #UNITS_LOOK do
		local u = UNITS_LOOK[i]
		if UnitExists and UnitExists(u) then return u, true end
	end
	return nil, true
end
Q.KillMarkAimed = aimed -- (tests)

local LOOK_DX, LOOK_DY = 22, -26 -- px from the crosshair to the mark's top left in mouselook

-- The game's CVar for where its centred cursor and reticle sit: 0 to 1 of the screen height from the bottom.
local function centredY()
	local get = C_CVar and C_CVar.GetCVar or GetCVar
	local ok, v = pcall(get or function() end, "CursorCenteredYPos")
	v = ok and tonumber(v) or nil
	if v and v >= 0 and v <= 1 then return v end
	return 0.5
end

-- Where the crosshair is, in UIParent units from the bottom left. In mouselook the game holds the hidden cursor on
-- the crosshair, so the cursor is the crosshair wherever an action camera setup put it (not always the screen centre:
-- the game's own reticle sits at CursorCenteredYPos of the height, and an addon can move it). With no cursor to read,
-- the centre column at that height.
local function crosshair()
	local scale = UIParent:GetEffectiveScale()
	if GetCursorPosition and scale and scale ~= 0 then
		local x, y = GetCursorPosition()
		if type(x) == "number" and type(y) == "number" then return x / scale, y / scale end
	end
	local w, h = UIParent:GetWidth(), UIParent:GetHeight()
	if type(w) == "number" and type(h) == "number" and w > 0 and h > 0 then return w / 2, h * centredY() end
	return nil
end

local function follow(f)
	local x, y = crosshair()
	if not x then return end
	local look = IsMouselooking and IsMouselooking()
	f:ClearAllPoints()
	f:SetPoint("TOPLEFT", UIParent, "BOTTOMLEFT", x + (look and LOOK_DX or CURSOR_DX), y + (look and LOOK_DY or CURSOR_DY))
end

local function hide()
	if frame and frame:IsShown() then
		frame:Hide()
		frame:SetScript("OnUpdate", nil)
	end
end

local function running()
	return Q.IsRunning() and not ns.Hidden()
end
local function skullOn() return ns.Fork and ns.Fork.On("killMark") and running() end
local function pingOn() return ns.Fork and ns.Fork.On("killPing") and running() end

-- The ping (fork.killPing): one quiet sound when the aim first lands on a needed mob, and a short pulse of the
-- skull when it shows. Once per mob (by GUID), at least PING_GAP seconds apart, never in a fight, so a pack or
-- a mouse sweeping over mobs cannot spam it.
local PING_GAP = 1
local lastGuid, lastAt = nil, -10
local function ping(unit)
	if not pingOn() then return end
	if UnitAffectingCombat and UnitAffectingCombat("player") then return end
	local guid = ns.Compat.Readable(UnitGUID and UnitGUID(unit))
	if not guid or guid == lastGuid then return end
	local now = GetTime and GetTime() or 0
	lastGuid = guid -- a mob skipped by the gap is not pinged later: the next one is
	if now - lastAt < PING_GAP then return end
	lastAt = now
	ns.PlaySound((SOUNDKIT and SOUNDKIT.MAP_PING) or 3175, "SFX")
	if frame and frame:IsShown() then
		frame:SetScale(1.6)
		ns.After(0.15, function() if frame then frame:SetScale(1) end end)
	end
end

-- The needed npc id under the mouse, or nil.
local function target()
	local unit = aimed()
	if not (unit and UnitExists and UnitExists(unit)) then return nil end
	if Q.IsCorpse(unit) then return nil end
	if UnitCanAttack and not UnitCanAttack("player", unit) then return nil end
	local npc = ns.Compat.GetNpcID(unit)
	if npc and Q.NeedsKill(npc) then return npc end
	return nil
end

local refresh
function refresh()
	local npc = (skullOn() or pingOn()) and target()
	if not npc then
		lastGuid = nil
		return hide()
	end
	if not skullOn() then
		hide()
		return ping(aimed())
	end
	frame = frame or build()
	-- The shared marker (Quests/QuestMark.lua), the one the nameplate icon and the map pins show.
	frame.tex:SetTexture(Q.MarkTexture(Q.MarkKind(npc) or "kill"))
	local r, g, b = Q.MarkColour()
	frame.tex:SetVertexColor(r, g, b, Q.MarkAlpha())
	local text = Q.KillCountText(npc)
	frame.count:SetText(text or "")
	follow(frame)
	frame:SetScript("OnUpdate", function(f, dt)
		follow(f)
		-- Mouselook starts and stops without an event: look again twice a second.
		f.since = (f.since or 0) + (dt or 0)
		if f.since >= 0.5 then
			f.since = 0
			refresh()
		end
	end)
	frame:Show()
	ping(aimed()) -- once per mob: it knows the one it pinged last
end

function Q.KillMarkFrame() return frame end -- (tests)

function Q.KillMarkShown()
	if not (frame and frame:IsShown()) then return false, nil end
	return true, frame.count:GetText()
end

-- PLAYER_SOFT_ENEMY_CHANGED is not in every client: a name the client lacks must not raise.
for _, event in ipairs({ "UPDATE_MOUSEOVER_UNIT", "PLAYER_SOFT_ENEMY_CHANGED", "PLAYER_TARGET_CHANGED" }) do
	ns.RegisterEvent(event, refresh) -- an event the client lacks is skipped there
end
ns.On("QUESTDB_UPDATED", refresh)
ns.On("QUEST_MARK_CHANGED", refresh)
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.killMark" or path == "fork.killPing" or path == "fork" or path == "" then refresh() end
end)
ns.On("HOPHOPQUEST_HIDDEN", hide)
