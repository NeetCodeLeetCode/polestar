-- The dungeon offer (fork, switch fork.dungeonOffer): the dungeon heads-up (UI/DungeonToast.lua) asks once for each
-- dungeon and keeps the answer, Install asks the standing answer once, and a pick-up left halfway says so once.
--
-- The card (DT.Model, wrapped; the heads-up's own gates decide when it shows):
--   Pick up the quests       the pick-up guide in a new tab, as before; Dungeons.PickUp saves Run for the dungeon
--   Not this one             saves Skip for the dungeon: the card never comes back for it
--   Ask me later             back once, at the next level-up (the heads-up's own "later" mark); the close button too
--   No more dungeon offers   dungeons.headsUp off, as the heads-up's "Turn these off"
-- A dungeon asked about once already (Ask me later) shows Close in place of Ask me later, and closing it saves Skip, so
-- a dungeon is asked at most twice. A dungeon with an answer is no longer a candidate for the card. A way in through
-- the other faction's land keeps "Open in Dungeons" first, as the heads-up has it, and the pick-up is on that page.
-- The answer is the route's per-dungeon answer (CharState().dungeons[map]: true Run, false Skip): Engine.ChooseDungeon
-- writes it while dungeons in the route are on (ns.dungeonRoute), and this file writes the same entry while they are
-- held back, so the route reads it as it is once they are on. A pick-up from the dungeon's page saves Run too.
--
-- Install's Groups page (UI/Welcome.lua's page spec, wrapped here): a "Dungeon quests" row, Offer each dungeon or Not
-- for me, that writes dungeons.headsUp. It shows on a new account's full Install while the Dungeons module is on, and
-- hides once the route's own "Dungeons in my route" row shows (ns.dungeonRoute).
--
-- A pick-up guide closed with quests still to take while some of them are in the log: the guide window's "Closed"
-- notice says how many, and stays until it is closed or the tab opens again. Once for each dungeon.
--
-- Per character: CharState().dungeonOffer = { [key] = "later" } (asked once, back once), and
-- CharState().dungeonOfferHalf = { [key] = true } (the halfway notice was shown).
--
--   UI.DungeonOffer.On() -> bool
--   UI.DungeonOffer.Answer(key) -> true | false | nil   the saved answer for a dungeon (its Codex key)
--   UI.DungeonOffer.Save(key, answer)                    true Run, false Skip
--   UI.DungeonOffer.Halfway(key) -> have, left | nil     the page's quests in the log, and the ones still to pick up

local ADDON, ns = ...
local UI, L = ns.UI, ns.L
local format, ipairs, type = string.format, ipairs, type

local DT = UI.DungeonToast
if not DT then return end

local DO = {}
UI.DungeonOffer = DO

DO.SECOND = "later" -- CharState().dungeonOffer[key]: asked once, put off

local SIDE = { Alliance = "A", Horde = "H" }

local function D() return ns.Dungeons end
local function CT() return UI.ClassToast end

function DO.On() return ns.Fork == nil or ns.Fork.On("dungeonOffer") end

local function offers()
	local st = ns.CharState()
	st.dungeonOffer = st.dungeonOffer or {}
	return st.dungeonOffer
end

local function mapOf(key)
	local Dg = D()
	local d = Dg and Dg.Get and Dg.Get(key)
	return d and type(d.map) == "number" and d.map or nil
end

function DO.Answer(key)
	local map = mapOf(key)
	local all = map and ns.CharState().dungeons
	if not all then return nil end
	return all[map]
end

function DO.Save(key, answer)
	local map = mapOf(key)
	if not map or (answer ~= true and answer ~= false) then return end
	local E = ns.Engine
	if ns.dungeonRoute and E and E.ChooseDungeon then
		-- Not `return E.ChooseDungeon(...)`: a tail call drops this handler's frame and the report reads the click as the addon's own.
		local chosen = E.ChooseDungeon(map, answer)
		return chosen
	end
	if answer == true and E and E.EnemyCityDungeon and E.EnemyCityDungeon(map) then return end
	local st = ns.CharState()
	st.dungeons = st.dungeons or {}
	st.dungeons[map] = answer
end

---------------------------------------------------------------------------
-- The card
---------------------------------------------------------------------------

-- A dungeon with an answer is not asked about again (the command, "any", still shows it).
local baseCandidates = DT.Candidates
function DT.Candidates(level, mode, questId)
	local list = baseCandidates(level, mode, questId)
	if mode == "any" or not DO.On() then return list end
	local out = {}
	for _, c in ipairs(list) do
		if DO.Answer(c.key) == nil then out[#out + 1] = c end
	end
	return out
end

local function answered(m)
	m.psAnswered = true
	m.backAtBest = nil
end

local baseModel = DT.Model
function DT.Model(c)
	local m = baseModel(c)
	if not DO.On() then return m end
	local key = c.key
	local second = offers()[key] == DO.SECOND
	m.psOffer, m.psSecond = true, second
	-- Put off (Ask me later, the close button): the heads-up's "later" mark, back at the next level-up.
	m.backAtBest = not second or nil
	local enemy = m.act and m.act.label == L["Open in Dungeons"]
	local lead = m.act
	m.act = { label = lead.label, run = function(shown)
		answered(shown)
		local ok = lead.run(shown)
		-- Not opened (six tabs, nothing to pick up): the card stays as it was.
		if not ok and CT().current == shown then shown.psAnswered, shown.backAtBest = nil, not second or nil end
		return ok
	end }
	if enemy then m.act.run = function(shown) answered(shown) return lead.run(shown) end end
	m.more = { label = L["Not this one"], run = function(shown)
		answered(shown)
		DO.Save(key, false)
		CT().Hide()
		return true
	end }
	local off = m.off
	m.off = { label = L["No more dungeon offers"], run = function(shown)
		answered(shown)
		if off and off.run then off.run(shown) end
	end }
	-- The card has its Later button always: on the second card it closes, and closing it saves Skip.
	m.later = { label = second and L["Close"] or L["Ask me later"], run = function() end }
	if not enemy then m.route = L["A quest guide picks them up on a short route and ends at the door."] end
	return m
end

-- Runs after the heads-up's own handler (this file loads after it): the card put off is asked once more, and the
-- second card closed without an answer saves Skip.
ns.On("HEADS_UP_HIDDEN", function(m)
	if type(m) ~= "table" or not (m.dungeon and m.psOffer) or m.psAnswered then return end
	if m.psSecond then
		offers()[m.dungeon] = nil
		DO.Save(m.dungeon, false)
	else
		offers()[m.dungeon] = DO.SECOND
	end
end)

-- The pick-up guide, from the card or from the dungeon's page: the player chose the run.
do
	local Dg = D()
	local basePickUp = Dg and Dg.PickUp
	if basePickUp then
		function Dg.PickUp(key, ...)
			local gid, reason = basePickUp(key, ...)
			if gid and DO.On() then DO.Save(key, true) end
			return gid, reason
		end
	end
end

---------------------------------------------------------------------------
-- Halfway: the pick-up guide closed with quests still to take
---------------------------------------------------------------------------

-- The page's quests in the log, and the quests the pick-up guide still has to take; nil without a plan.
function DO.Halfway(key)
	local Dg, C = D(), ns.Compat
	if not (Dg and Dg.PickupPlan and Dg.Quests and C and C.IsOnQuest) then return nil end
	local p = C.GetPlayerInfo and C.GetPlayerInfo() or {}
	local have = 0
	for _, q in ipairs(Dg.Quests(key, SIDE[p.faction or ""])) do
		if q.id and C.IsOnQuest(q.id) then have = have + 1 end
	end
	local plan = Dg.PickupPlan(key)
	if not plan then return nil end
	return have, #(plan.take or {})
end

local function halfSeen()
	local st = ns.CharState()
	st.dungeonOfferHalf = st.dungeonOfferHalf or {}
	return st.dungeonOfferHalf
end

-- After the banner's own TAB_CLOSED handler made its notice: the same notice, in its words for a pick-up left
-- halfway, as a new table so the banner's timer leaves it up.
local function halfway(guideId)
	local key = type(guideId) == "string" and guideId:match("^lookup/pickup/(.+)$")
	local GF = UI.GuideFrame
	local n = GF and GF.notices and GF.notices.closedTab
	if not (key and n and n.guideId == guideId and DO.On()) or halfSeen()[key] then return end
	local have, left = DO.Halfway(key)
	if not (have and have > 0 and left > 0) then return end
	halfSeen()[key] = true
	local d = D().Get(key)
	GF.notices.closedTab = { guideId = guideId, title = format(L["%s quests: %d picked up, %d to go"], d and d.name or key, have, left), psHalfway = true }
	if GF.Layout and ns.IsLoggedIn() then GF.Layout() end
end

ns.On("TAB_CLOSED", function(guideId) ns.After(0, function() halfway(guideId) end) end)

---------------------------------------------------------------------------
-- Install's Groups page: the standing answer
---------------------------------------------------------------------------

local WEL = UI.Welcome
local K = WEL and WEL.Kit
local page
for _, pg in ipairs(K and K.Pages or {}) do
	if pg.key == "groups" then page = pg end
end
if not page then return end

local row

-- The row's own rule: a full Install out of Lite Mode, the Dungeons module on, and the route's own dungeon row held back.
function DO.RowShown()
	local Dg = D()
	-- K.Full() first: the page list is read at every setting change, and only a full Install reads on.
	return K.Full() and not (ns.LiteMode and ns.LiteMode()) and not ns.dungeonRoute and DO.On() and ns.GetDefault("dungeons.headsUp") ~= nil
		and Dg ~= nil and Dg.IsEnabled ~= nil and Dg.IsEnabled() == true
end

-- One list for every read: Install repaints its option groups at each setting change.
local CHOICES = {
	{ value = "offer", name = L["Offer each dungeon"], desc = L["At a good level, a card offers its quests. You answer once for each dungeon."] },
	{ value = "off", name = L["Not for me"], desc = L["No dungeon cards. The route stays solo."] },
}

local baseShown, baseBuild, baseLayout = page.shown, page.build, page.layout

page.shown = function(...) return baseShown(...) or DO.RowShown() end

page.build = function(P, ...)
	baseBuild(P, ...)
	row = K.optionGroup(P.Body, { title = L["Dungeon quests"], rows = true,
		get = function() return ns.Get("dungeons.headsUp") and "offer" or "off" end,
		set = function(v) ns.Set("dungeons.headsUp", v == "offer") end,
		choices = function() return CHOICES end })
	P.psDungeonRow = row
	-- Install repaints every shown option card at each setting change: the row's cards are shown only while its page is.
	P:HookScript("OnHide", function() K.layGroup(row, 0, false) end)
	P:HookScript("OnShow", function() if P.psDungeonY then K.layGroup(row, P.psDungeonY, true) end end)
end

page.layout = function(P, extra)
	local heroH, h = baseLayout(P, extra)
	if not (row and DO.RowShown()) then
		P.psDungeonY = nil
		if row then K.layGroup(row, 0, false) end
		return heroH, h
	end
	-- The maintainer's own words for the page with dungeons on it (they name no dungeon while the route holds them back).
	P.Hero.Title:SetText(L["Groups and dungeons"])
	P.Hero.Sub:SetText(L["Leveling guides can take you through dungeons and group quests on your way. Choose how much of that you want."])
	heroH = K.layoutCompactHero(P.Hero)
	local p = P.Body
	local keepH = p.Keep:GetStringHeight()
	-- The page ends on its Keep line, 14 under what is above it.
	local above = h - keepH - 14
	P.psDungeonY = above > 0 and above + 18 or 0
	local y = K.layGroup(row, P.psDungeonY, true) + 14
	if not P:IsShown() then K.layGroup(row, 0, false) end -- measured; its OnShow shows it
	K.place(p.Keep, 0, y)
	return heroH, y + keepH
end
