-- The accept allow list: the quests auto-accept takes at the NPC whose window is open. One list for every feature
-- that sends the player to a giver, so auto-accept takes exactly what the arrow was sent for, and nothing else.
--
--   AcceptAllow.Feed(name, claims, opts?)   a feature says which quests it sent the player to take.
--       claims(quest, npc) -> true | false, why   quest: the id offered; npc: the id of the NPC whose window is open.
--       opts.offer: Polestar made the offer, so the quest must also pass the shared offer rule (Lookup.OfferBlock).
--       A guide's own rows (opts.offer unset) are the guide's word: the guide wins.
--   AcceptAllow.Wants(quest) -> true, name | false, why   whether some feed claims the quest (and the rule allows it)
--   AcceptAllow.Names() -> { name, ... }    the feeds, in the order they are asked (the routing report)
--
-- Feeds: the guides (Core/Engine.lua: accepts ahead, a later guide's, the While-you're-here pick-up lines, a quest
-- kept from an earlier guide), a trip to a giver (Nav.StartTrip's `gives`: Next stop's pick-up stops, "Show me").

local ADDON, ns = ...

local AA = {}
ns.AcceptAllow = AA

local feeds = {}

function AA.Feed(name, claims, opts)
	for _, f in ipairs(feeds) do
		if f.name == name then
			f.claims, f.offer = claims, opts and opts.offer or false
			return
		end
	end
	feeds[#feeds + 1] = { name = name, claims = claims, offer = opts and opts.offer or false }
end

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

function AA.Wants(q)
	local npc = ns.Compat.GetNpcID("npc")
	local blocked, refused
	for _, f in ipairs(feeds) do
		local ok, why = f.claims(q, npc)
		if ok then
			local block = f.offer and AA.OfferWhy(q)
			if not block then return true, f.name end
			blocked = blocked or ("%s sent the player here, but the offer rule says %s"):format(f.name, block)
		end
		refused = refused or why
	end
	-- A feed that named the quest and was blocked says why before a feed that never named it.
	return false, blocked or refused
end

-- The feed for a trip to a giver (Nav.StartTrip's `gives`): a quest the trip under way came for, at the giver it came to.
-- A trip that ended, or another target the arrow took, claims nothing. Polestar made the offer, so it passes the offer rule.
AA.Feed("trip", function(q, npc)
	local Nav = ns.Nav
	local t = Nav and Nav.Trip and Nav.Trip()
	local g = t and t.gives
	if not g then return false end
	if g.npc and g.npc ~= npc then return false, "the trip came to another giver" end
	for _, id in ipairs(g.quests or {}) do
		if id == q then return true end
	end
	return false
end, { offer = true })
