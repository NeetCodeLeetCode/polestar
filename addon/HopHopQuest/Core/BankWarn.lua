-- Bank warning (fork, switch fork.bankWarn): an item the guide needs in the bags, left in the bank. A bag-count goal
-- (`collect`, `use`, an `accept` that starts from an item) counts the bags only: the bank never counts, because the
-- hand-in takes the item from the bags. So an item left in the bank leaves its step open and the arrow leads to a
-- second farm. This says so, quietly, for the live step and the three steps after it that apply to the character.
--
--   Row line   a goal row of the guide window ends with "2 in your bank: take it out first" (UI.GoalSubline).
--   Notice     once per item, a notice at the top of the screen (Nav/Alerts.lua ShowNotice, the one HopHopQuest's own
--              heads-ups use) names the first item and counts the rest. It waits while the player is in combat,
--              dead, in an instance, on a flight or has another card up (Busy.CardWaits), and with Autopilot on it
--              stays quiet (Hands.On: the row line is all that shows). It never repeats for an item until the item
--              left the bank and came back.
--
-- Profession materials already have their own way to the bank ("Take ... from your bank", Core/Materials.lua), so a
-- goal that carries a `materials` view is left out. A `deposit` goal in those steps puts the item in the bank on
-- purpose, so that item is left out too.
--
--   BankWarn.On() -> bool                  the switch
--   BankWarn.Banked(item) -> n             how many the bank holds (open: live; else as at the last visit, else
--                                          what the client reports)
--   BankWarn.Hit(view) -> n | nil          goal view `view` is open, takes the item from the bags, the bags are short
--                                          and the bank holds n
--   BankWarn.Line(view) -> text | nil      the row's words
--   BankWarn.Window() -> { step, ... }     the live step and the next AHEAD steps that apply and are not passed
--   BankWarn.Pending() -> { { item, name, bank, step, title }, ... }   the items to warn about, in step order
--   BankWarn.Check()                       warn now if there is something new to say
--   BankWarn.shown, .key, .cleared         what the scenario rules read (tests/lua/scenario_rules.lua): the notices
--                                          shown, the items of the last one, and the items forgotten since the bank
--                                          held none of them

local _, ns = ...
local L = ns.L
local Compat = ns.Compat
local ipairs, pairs, type, max, format = ipairs, pairs, type, math.max, string.format

local BankWarn = {}
ns.BankWarn = BankWarn

BankWarn.AHEAD = 3 -- steps after the live one that count as upcoming
BankWarn.KINDS = { collect = true, use = true, accept = true } -- goals that need an item in the bags
BankWarn.SECONDS = 12 -- how long the notice stays
BankWarn.RETRY = 10 -- seconds before a look again when the notice banner is busy
BankWarn.SCAN = 80 -- steps looked at most, for the next steps that apply
BankWarn.shown, BankWarn.key, BankWarn.cleared = 0, "", 0

function BankWarn.On()
	return ns.Fork == nil or ns.Fork.On("bankWarn")
end

---------------------------------------------------------------------------
-- The bank's count
---------------------------------------------------------------------------

-- Per character: bank[item] = what the bank held at the last visit, for the items the active guide needs; told[item]
-- once the notice named it (cleared when the bank holds none of it).
local function state()
	local s = ns.CharState()
	local b = s.bankWarn
	if type(b) ~= "table" then
		b = {}
		s.bankWarn = b
	end
	if type(b.bank) ~= "table" then b.bank = {} end
	if type(b.told) ~= "table" then b.told = {} end
	return b
end

local bankOpen = false

local function bagCount(item)
	return Compat.GetItemCount(item) or 0
end

local function liveBank(item, bags)
	return max(0, (Compat.GetItemCount(item, true) or 0) - (bags or bagCount(item)))
end

function BankWarn.Banked(item, bags)
	if not bankOpen then
		local seen = state().bank[item]
		if seen ~= nil then return seen end
	end
	return liveBank(item, bags)
end

-- The items the active guide asks for in the bags (the kinds above), the steps walked once per guide.
local wantedFor = setmetatable({}, { __mode = "k" })
local function wanted()
	local E = ns.Engine
	local guide = E and E.GetGuide and E.GetGuide()
	local steps = guide and guide.steps
	if not steps then return {} end
	local set = wantedFor[steps]
	if set then return set end
	set = {}
	for _, step in ipairs(steps) do
		for _, goal in ipairs(step.goals) do
			if BankWarn.KINDS[goal.t] and type(goal.item) == "number" then set[goal.item] = true end
		end
	end
	wantedFor[steps] = set
	return set
end

-- The bank as it is now, for the items the guide asks for (the other items keep their last count).
local function take()
	local bank = state().bank
	for item in pairs(wanted()) do bank[item] = liveBank(item) end
end

---------------------------------------------------------------------------
-- What to warn about
---------------------------------------------------------------------------

local function open(status)
	return status == "active" or status == "pending"
end

function BankWarn.Hit(view)
	if type(view) ~= "table" or not BankWarn.KINDS[view.t] or type(view.item) ~= "number" then return nil end
	if view.materials or view.folded or not open(view.status) then return nil end
	local bags = bagCount(view.item)
	local p = view.progress
	if bags >= (p and p.max or 1) then return nil end
	local n = BankWarn.Banked(view.item, bags)
	return n > 0 and n or nil
end

function BankWarn.Line(view)
	if not BankWarn.On() then return nil end
	local n = BankWarn.Hit(view)
	return n and format(L["%d in your bank: take it out first"], n) or nil
end

function BankWarn.Window()
	local E = ns.Engine
	local out = {}
	if not (E and E.GetGuide and E.GetLiveStep and E.StepPasses) then return out end
	local guide, live = E.GetGuide(), E.GetLiveStep()
	if not (guide and live) then return out end
	local last = math.min(#guide.steps, live + BankWarn.SCAN)
	for i = live, last do
		if i == live or not E.StepPasses(i) then
			out[#out + 1] = i
			if #out > BankWarn.AHEAD then break end
		end
	end
	return out
end

function BankWarn.Pending()
	local E = ns.Engine
	local out = {}
	if not (E and E.GetStepView) then return out end
	local views, deposits = {}, {}
	for _, i in ipairs(BankWarn.Window()) do
		local sv = E.GetStepView(i, true)
		if sv then
			views[#views + 1] = sv
			for _, gv in ipairs(sv.goals) do
				if gv.t == "deposit" and gv.item and open(gv.status) then deposits[gv.item] = true end
			end
		end
	end
	local seen = {}
	for _, sv in ipairs(views) do
		for _, gv in ipairs(sv.goals) do
			local n = not seen[gv.item] and not deposits[gv.item] and BankWarn.Hit(gv)
			if n then
				seen[gv.item] = true
				local name = ns.Names and ns.Names.Item and ns.Names.Item(gv.item) or gv.subject or ("#" .. gv.item)
				out[#out + 1] = { item = gv.item, name = name, bank = n, step = sv.index, title = sv.title }
			end
		end
	end
	return out
end

---------------------------------------------------------------------------
-- The notice
---------------------------------------------------------------------------

local scheduled, retrying = false, false

local function bannerBusy(alerts)
	local b = alerts.banner
	return b ~= nil and b.IsShown ~= nil and b:IsShown()
end

-- Whether the bank holds any item the active guide asks for: the cheap look before any step view is built (a view
-- ranks the goals' candidates, and that must not run in the air or in a fight for a bank that holds nothing of use).
local function anyBanked()
	for item in pairs(wanted()) do
		if BankWarn.Banked(item) > 0 then return true end
	end
	return false
end

function BankWarn.Check()
	if not BankWarn.On() then return end
	local s = state()
	for item in pairs(s.told) do
		if BankWarn.Banked(item) == 0 then
			s.told[item] = nil
			BankWarn.cleared = BankWarn.cleared + 1
		end
	end
	if not anyBanked() then return end
	-- Autopilot informs through the row line only.
	if ns.Hands and ns.Hands.On() then return end
	-- Before any step view is built: none in a fight, dead, in an instance, on a flight or with a card up.
	local Busy = ns.Busy
	if Busy and Busy.CardWaits() then
		Busy.Later("bankWarn", BankWarn.Check)
		return
	end
	local fresh = {}
	for _, e in ipairs(BankWarn.Pending()) do
		if not s.told[e.item] then fresh[#fresh + 1] = e end
	end
	if #fresh == 0 then return end
	local alerts = ns.Nav and ns.Nav.alerts
	if not (alerts and alerts.ShowNotice) then return end
	if bannerBusy(alerts) then
		if not retrying then
			retrying = true
			ns.After(BankWarn.RETRY, function()
				retrying = false
				BankWarn.Check()
			end)
		end
		return
	end
	local first = fresh[1]
	local line
	if #fresh == 1 then
		line = format(L["%s is in your bank and the guide needs it soon."], first.name)
	else
		line = format(L["%s and %d more are in your bank and the guide needs them soon."], first.name, #fresh - 1)
	end
	alerts.ShowNotice(L["Take it out of your bank"], line, BankWarn.SECONDS)
	local keys = {}
	for _, e in ipairs(fresh) do
		s.told[e.item] = true
		keys[#keys + 1] = e.item
	end
	BankWarn.shown, BankWarn.key = BankWarn.shown + 1, table.concat(keys, ",")
end

-- One look a moment after a burst of changes.
local function soon()
	if scheduled then return end
	scheduled = true
	ns.After(1.5, function()
		scheduled = false
		BankWarn.Check()
	end)
end

for _, msg in ipairs({ "STEP_CHANGED", "GUIDE_CHANGED" }) do
	ns.On(msg, soon)
end

ns.RegisterEvent("BANKFRAME_OPENED", function()
	bankOpen = true
	take()
end)
ns.RegisterEvent("PLAYERBANKSLOTS_CHANGED", function()
	if bankOpen then take() end
end)
ns.RegisterEvent("BANKFRAME_CLOSED", function()
	if bankOpen then take() end
	bankOpen = false
	soon()
end)
ns.RegisterEvent("PLAYER_ENTERING_WORLD", soon)
