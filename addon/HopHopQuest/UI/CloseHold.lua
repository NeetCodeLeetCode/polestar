-- A close that holds (fork). One rule for every card whose × the player presses again and again because the card comes back at
-- the next step: Still to do, On the way and Optional (Atlas). A close hushes the rows the card held. The card stays shut until
-- something real changes:
--   a row comes that the card did not hold when it was closed (the hold's own words, "new quest left behind" and the like), or
--   a row's extra signal turns on (an item's `extra`: "now worth it" for a Still to do row that was not worth the trip).
-- A row that goes away brings nothing back, and a signal that falls brings nothing back. A row that is away for longer than
-- `grace` seconds is forgotten, so it counts as new when it returns (an On the way row you walked past). A hold of the
-- player's own is kept per character (ns.CharState().closeHold[id]). When the card comes back, its heading says why until the
-- step changes.
--
--   Hold.For(id, newWhy, grace) -> hold   the card's hold, made once (Hold.New makes one of its own)
--   Hold.New(id, newWhy, grace) -> hold   `newWhy`: the words for a new row; `grace`: seconds a row may be away (default 120)
--   hold:Check(items, applies, step) -> hidden, why
--       items    { key = "<row>", why = "<words>" | nil, extra = { { key = "<signal>", why = "<words>" } } | nil } for each row the card
--                holds now; `why`: the row's own words when it is new (else the hold's `newWhy`)
--       applies  the live window shows the card; false leaves the hold as it is
--       step     the guide step on screen, which ends the reason
--       hidden   the card's rows stay shut now; why: the words of a return, until the step changes
--   hold:Close() -> bool   hush the rows of the last Check (false: the card held none)
--   hold:Has() -> bool     the last Check saw rows the × can hush
--   hold:Reason() -> text | nil
--   Hold.closes            layout id -> true: the layout has a × that calls Close (Atlas registers itself)
--
-- A layout with no × (Hold.closes) never hushes: its card cannot be closed, so nothing hides.

local ADDON, ns = ...
local UI = ns.UI
local Hold = {}
UI.CloseHold = Hold
Hold.closes = {}
Hold.GRACE = 120

local Class = {}
Class.__index = Class

function Hold.Closable()
	return ns.Theme ~= nil and Hold.closes[ns.Theme.LayoutId()] == true
end

function Hold.New(id, newWhy, grace)
	return setmetatable({ id = id, newWhy = newWhy, grace = grace or Hold.GRACE, items = {}, hushed = false }, Class)
end

-- The hold of a card, made once: the card's fill, its layout and its × all reach it by `id`.
local made = {}
function Hold.For(id, newWhy, grace)
	if not made[id] then made[id] = Hold.New(id, newWhy, grace) end
	return made[id]
end

function Class:saved(make)
	local s = ns.CharState()
	if type(s.closeHold) ~= "table" then
		if not make then return nil end
		s.closeHold = {}
	end
	local mine = s.closeHold[self.id]
	if type(mine) ~= "table" and make then
		mine = {}
		s.closeHold[self.id] = mine
	end
	return mine
end

function Class:forget()
	local s = ns.CharState()
	if type(s.closeHold) == "table" then s.closeHold[self.id] = nil end
end

function Class:Check(items, applies, step)
	self.items, self.hushed = items, false
	if self.reasonStep ~= nil and step ~= self.reasonStep then self.reason, self.reasonStep = nil, nil end
	if not applies or not Hold.Closable() then return false, self.reason end
	local s = self:saved(false)
	if not s then return false, self.reason end
	local present, newBase, newExtra = {}, false, nil
	for _, it in ipairs(items) do
		present[it.key] = true
		if not s[it.key] then newBase = newBase or it.why or true end
		for _, x in ipairs(it.extra or {}) do
			if not s[x.key] then newExtra = newExtra or x.why end
		end
	end
	if newBase or newExtra then
		self:forget()
		self.reason, self.reasonStep = newExtra or (type(newBase) == "string" and newBase) or self.newWhy, step
		return false, self.reason
	end
	-- A row that is away is forgotten after the grace. A row that is here keeps its signals: a worth that flickers around
	-- the bar brings nothing back.
	local now, any = GetTime(), false
	for k, rec in pairs(s) do
		if present[rec.base] then
			rec.seen = now
		else
			if rec.seen > now then rec.seen = now end -- a clock from before a restart
			if now - rec.seen > self.grace then s[k] = nil end
		end
		if s[k] then any = true end
	end
	if not any then
		self:forget()
		return false, self.reason
	end
	self.hushed = true
	return true, nil
end

function Class:Close()
	if #self.items == 0 then return false end
	local s, now = self:saved(true), GetTime()
	for k in pairs(s) do s[k] = nil end
	for _, it in ipairs(self.items) do
		s[it.key] = { base = it.key, seen = now }
		for _, x in ipairs(it.extra or {}) do s[x.key] = { base = it.key, seen = now } end
	end
	self.reason, self.reasonStep = nil, nil
	return true
end

-- The × has rows to hush: some show now, and the layout closes them.
function Class:Has() return #self.items > 0 and not self.hushed and Hold.Closable() end
function Class:Reason() return self.reason end
