-- The accept allow list: the quests auto-accept takes at the NPC whose window is open. One list for every feature
-- that sends the player to a giver, so auto-accept takes exactly what the arrow was sent for, and nothing else.
--
--   AcceptAllow.Feed(name, claims, opts?)   a feature says which quests it sent the player to take.
--       claims(quest, npc) -> true | false, why   quest: the id offered; npc: the id of the NPC whose window is open.
--       opts.offer: Polestar made the offer, so the quest must also pass the shared offer rule (Lookup.OfferBlock).
--       A guide's own rows (opts.offer unset) are the guide's word: the guide wins.
--   AcceptAllow.Gate(fn)   one check every feed shares: fn(quest) -> why the quest may not be taken now, or nil.
--   AcceptAllow.Wants(quest) -> true, name | false, why   whether some feed claims the quest (and the rule allows it)
--   AcceptAllow.Names() -> { name, ... }    the feeds, in the order they are asked (the routing report)
--
--   AcceptAllow.Took(quest, name)   auto-accept took the quest for feed `name`; kept when Polestar made the offer.
--   AcceptAllow.TookByHand(quest, npc) -> name | nil   the player took the quest by hand, and an offer feed claimed it: kept the same way.
--   AcceptAllow.Offered(quest) -> name | nil   the feed whose offer Polestar made and was taken, by auto-accept or by hand (a trip, a follow-up).
--
-- Feeds: the guides (Core/Engine.lua: accepts ahead, a later guide's, the While-you're-here pick-up lines, a quest
-- kept from an earlier guide), a trip to a giver (Nav.StartTrip's `gives`: Next stop's pick-up stops, "Show me").

local ADDON, ns = ...

local AA = {}
ns.AcceptAllow = AA

local feeds = {}
local gate -- fn(q) -> why | nil, set by the Engine (a hand skip, the quest log's room)

function AA.Feed(name, claims, opts)
	for _, f in ipairs(feeds) do
		if f.name == name then
			f.claims, f.offer = claims, opts and opts.offer or false
			return
		end
	end
	feeds[#feeds + 1] = { name = name, claims = claims, offer = opts and opts.offer or false }
end

function AA.Gate(fn) gate = fn end

function AA.Names()
	local out = {}
	for i, f in ipairs(feeds) do out[i] = f.name end
	return out
end

-- Why Polestar may not offer quest q now (Lookup.OfferBlock), or nil. A quest with no Codex record is not offered:
-- the data is uncertain, so the guide's own rows stay the only word.
function AA.OfferWhy(q)
	local C, Lk = ns.Codex, ns.Lookup
	local rec = C and C.Quest and C.Quest(q)
	if not (rec and Lk and Lk.OfferBlock) then return "no Codex record" end
	return Lk.OfferBlock(rec, Lk.PlayerInfo())
end

-- Quests auto-accept took for a feed Polestar made the offer for (opts.offer), by quest, for the character: the route
-- may not plan them (a follow-up the guide leaves out, a trip's pick-up), yet Polestar chose them, so no rule that
-- ignores quests no guide plans (Core/OffGuide.lua) touches them. A quest that left the log leaves the list.
local function offered()
	local st = ns.CharState()
	if type(st.offered) ~= "table" then st.offered = {} end
	return st.offered
end

function AA.Took(q, name)
	if not (q and name) then return end
	local made = false
	for _, f in ipairs(feeds) do
		if f.name == name then made = f.offer end
	end
	if not made then return end
	local list, C = offered(), ns.Compat
	for id in pairs(list) do
		if not C.IsOnQuest(id) then list[id] = nil end
	end
	list[q] = name
end

-- The player took quest q by hand: when a feed whose offer Polestar made claims it (a trip came to this giver for it), the
-- offer was taken all the same, so it is kept like one auto-accept took. Auto-accept off, Shift held or a paused automation
-- must not turn Polestar's own pick into "a quest no guide plans". -> the feed's name | nil
function AA.TookByHand(q, npc)
	if not q then return nil end
	for _, f in ipairs(feeds) do
		if f.offer and f.claims(q, npc) then
			AA.Took(q, f.name)
			return f.name
		end
	end
	return nil
end

-- QUEST_ACCEPTED sends the quest id last. Auto-accept records its own accept through AA.Took already.
ns.RegisterEvent("QUEST_ACCEPTED", function(...)
	local n = select("#", ...)
	local q = n > 0 and select(n, ...) or nil
	if type(q) ~= "number" or (ns.PlayerLog and ns.PlayerLog.ByPolestar(q)) or AA.Offered(q) then return end
	AA.TookByHand(q, ns.Compat.GetNpcID("npc"))
end)

function AA.Offered(q)
	local st = ns.CharState()
	return type(st.offered) == "table" and st.offered[q] or nil
end

function AA.Wants(q)
	local npc = ns.Compat.GetNpcID("npc")
	local blocked, refused
	for _, f in ipairs(feeds) do
		local ok, why = f.claims(q, npc)
		if ok then
			local gated = gate and gate(q)
			local block = gated or f.offer and AA.OfferWhy(q)
			if not block then return true, f.name end
			blocked = blocked or ("%s sent the player here, but %s"):format(f.name, gated or "the offer rule says " .. block)
		end
		refused = refused or why
	end
	-- A feed that named the quest and was blocked says why before a feed that never named it.
	return false, blocked or refused
end

-- The feed for a trip to a giver (Nav.StartTrip's `gives`): a quest the trip under way came for, at the giver it came to.
-- A trip that ended by Back, or another target the arrow took, claims nothing (one that ended on arrival keeps its claim for a short while: Nav.Gives). Polestar made the offer, so it passes the offer rule.
AA.Feed("trip", function(q, npc)
	local Nav = ns.Nav
	local g = Nav and Nav.Gives and Nav.Gives()
	if not g then return false end
	for _, id in ipairs(g.quests or {}) do
		if id == q then
			if g.npc and g.npc ~= npc then return false, "the trip came to another giver" end
			return true
		end
	end
	return false
end, { offer = true })
