-- The leftover quest items in the bags, for the cleanup list (UI/QuestItemRoom.lua; switch
-- fork.questItemCleanup: with it off a press does nothing). "Leftover" is one rule, Q.IsObsoleteQuestItem (Quests/BagMarks.lua): the rule the red
-- border and its tooltip read. This file only walks the bags and asks it, so a change to the rule (a grey or
-- abandoned quest's item, upstream's wider one) reaches the border and the list together.
--
--   Q.LeftoverSlots() -> { { bag, slot, id, count, link, name, icon, quality }, ... }
--       every bag slot that holds a leftover, by name; none when the quest database is not running. An item that
--       begins a quest (Client.SlotStartsQuest) is never listed.
--   Q.PressLeftover(entry) -> "armed" | "deleted" | "changed"
--       the player's press on one row. The first press arms that slot for ARM seconds; the second deletes it, only
--       while the slot still holds the same item and count and the item is still a leftover. A changed slot (moved,
--       used, or a quest in the log asks for the item now) answers "changed" and deletes nothing. Nothing here
--       deletes without a press.
--   Q.ArmedLeftover() -> entry | nil   the row armed now, for the list's button text
--
-- Fires LEFTOVERS_ARMED when the armed row changes.

local ADDON, ns = ...

local Q = ns.QuestDB
local readable = ns.Compat.Readable
local type, tonumber = type, tonumber

Q.LEFTOVER_ARM = 5 -- seconds the first press keeps a row armed

local armed -- { bag, slot, id, count, at }

local function client()
	local qol = ns.QoL
	return qol and qol.Client or nil
end

local function same(a, b)
	return a and b and a.bag == b.bag and a.slot == b.slot and a.id == b.id and a.count == b.count
end

function Q.LeftoverSlots()
	local c = client()
	local out = {}
	if not (c and c.NumBags and Q.IsRunning()) then return out end
	for bag = 0, c.NumBags() do
		for slot = 1, c.NumSlots(bag) do
			local info = c.SlotInfo(bag, slot)
			local id = info and readable(info.itemID)
			if type(id) == "number" and Q.IsObsoleteQuestItem(id) and not c.SlotStartsQuest(bag, slot) then
				out[#out + 1] = {
					bag = bag, slot = slot, id = id, count = readable(info.stackCount) or 1, link = readable(info.hyperlink),
					name = readable(info.itemName) or ("#" .. id), icon = readable(info.iconFileID), quality = readable(info.quality),
				}
			end
		end
	end
	table.sort(out, function(a, b)
		if a.name ~= b.name then return a.name < b.name end
		if a.bag ~= b.bag then return a.bag < b.bag end
		return a.slot < b.slot
	end)
	return out
end

-- The slot as it is now, in the shape of an entry, or nil when it holds no leftover.
local function nowAt(bag, slot)
	local c = client()
	local info = c and c.SlotInfo(bag, slot)
	local id = info and readable(info.itemID)
	if type(id) ~= "number" or not Q.IsObsoleteQuestItem(id) or c.SlotStartsQuest(bag, slot) then return nil end
	return { bag = bag, slot = slot, id = id, count = readable(info.stackCount) or 1 }
end

function Q.ArmedLeftover()
	if armed and GetTime() - armed.at > Q.LEFTOVER_ARM then armed = nil end
	return armed
end

function Q.PressLeftover(entry)
	if ns.Fork and not ns.Fork.On("questItemCleanup") then return "changed" end
	local now = type(entry) == "table" and nowAt(entry.bag, entry.slot) or nil
	if not (now and same(now, entry)) then
		armed = nil
		ns.Fire("LEFTOVERS_ARMED")
		return "changed"
	end
	local was = Q.ArmedLeftover()
	if same(was, now) then
		armed = nil
		local gone = client().DeleteSlot(now.bag, now.slot)
		ns.Fire("LEFTOVERS_ARMED")
		return gone and "deleted" or "changed"
	end
	armed = { bag = now.bag, slot = now.slot, id = now.id, count = now.count, at = GetTime() }
	ns.Fire("LEFTOVERS_ARMED")
	return "armed"
end
