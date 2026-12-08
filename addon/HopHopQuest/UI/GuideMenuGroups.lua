-- The guide window's menu in two levels (fork). The rows UI/GuideFrameMenu.lua
-- tags with a `section` leave the first level for one "More" page; the rows the
-- player uses while questing stay in view. The page holds its groups apart:
-- quest log, window and reports, extras, and the resets last, in red. Off (My
-- features > "Short guide menu"), the menu is the flat list it was.

local ADDON, ns = ...
local L = ns.L
local W = ns.Widgets

-- The groups of the More page, in the order they stand. A row tagged with none
-- of them stays on the first level.
local ORDER = { "quests", "tools", "extras", "reset" }

local function isDanger(it) return it.color == "danger" end

-- `rows` with the destructive ones moved after the others, each kept in order.
local function dangerLast(rows)
	local safe, danger = {}, {}
	for _, it in ipairs(rows) do table.insert(isDanger(it) and danger or safe, it) end
	for _, it in ipairs(danger) do table.insert(safe, it) end
	return safe
end

-- The More page: Back, then each group that has rows, a separator between.
local function pageItems(held, button, reopen)
	local items = { { text = L["Back"], icon = "chevron-left", onClick = function() reopen(button) end }, { separator = true } }
	local first = true
	for _, key in ipairs(ORDER) do
		local rows = held[key]
		if rows and #rows > 0 then
			if not first then table.insert(items, { separator = true }) end
			first = false
			for _, it in ipairs(dangerLast(rows)) do table.insert(items, it) end
		end
	end
	return items
end

-- `items`: the menu as GuideFrameMenu built it. -> the first level: the rows in
-- use, no separator doubled or at an end, and a More row last that opens the
-- page. `reopen(button)` draws the first level again (the page's Back).
local function groupMenu(items, button, reopen)
	if not ns.Fork.On("menuGroups") then return items end
	local kept, held, count = {}, {}, 0
	for _, it in ipairs(items) do
		local key = it.section
		if it.idle then
			-- A greyed row that only says nothing is waiting (None to hand in): the short menu leaves it out.
		elseif key and not it.separator then
			held[key] = held[key] or {}
			table.insert(held[key], it)
			count = count + 1
		else
			table.insert(kept, it)
		end
	end
	local out = {}
	for _, it in ipairs(kept) do
		if it.separator then
			if #out > 0 and not out[#out].separator then table.insert(out, { separator = true }) end
		else
			table.insert(out, it)
		end
	end
	if count > 0 then
		if #out > 0 and not out[#out].separator then table.insert(out, { separator = true }) end
		table.insert(out, {
			text = L["More"], icon = "chevron-right",
			tip = L["Quest log tools, window size, reports and the resets."],
			onClick = function() W.ShowMenu(button, pageItems(held, button, reopen), { short = true }) end,
		})
	end
	while out[#out] and out[#out].separator do out[#out] = nil end
	return out
end

ns.UI.GuideFrame.Part(function(GF)
	GF.GroupMenu = groupMenu
end)
