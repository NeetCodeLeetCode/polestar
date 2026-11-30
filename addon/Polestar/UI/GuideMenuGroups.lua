-- The guide window's menu in folds (fork). The rows UI/GuideFrameMenu.lua tags
-- with a `section` go under a header that opens and closes in place; the rows
-- the player uses most stay in view. Off (My features > "Fold the guide menu"),
-- the menu is the flat list it was.

local ADDON, ns = ...
local L = ns.L

-- The folds, in the order they stand. `open[key]` holds while one is open, for
-- the session: a fold the player opened stays open the next time the menu does.
local SECTIONS = {
	{ key = "route", label = L["Route and quests"], tip = L["Place the guide from your quests, point the arrow again, pin quests and clean up the quest log."] },
	{ key = "tools", label = L["Tools"], tip = L["Window size, a problem report, the routing report and the games."] },
	{ key = "reset", label = L["Reset progress"], danger = true, tip = L["Clear the check-offs and skipped steps of this guide."] },
}
local open = {}

-- `items`: the menu as GuideFrameMenu built it. -> the list with each section's
-- rows under its header, and no separator doubled or at an end. `reopen(button)`
-- draws the menu again after a header is clicked.
local function groupMenu(items, button, reopen)
	if not ns.Fork.On("menuGroups") then return items end
	local kept, held = {}, {}
	for _, it in ipairs(items) do
		local key = it.section
		if key and not it.separator then
			held[key] = held[key] or {}
			table.insert(held[key], it)
		else
			table.insert(kept, it)
		end
	end
	local out = {}
	local function sep()
		if #out > 0 and not out[#out].separator then table.insert(out, { separator = true }) end
	end
	for _, it in ipairs(kept) do
		if it.separator then sep() else table.insert(out, it) end
	end
	local first = true
	for _, def in ipairs(SECTIONS) do
		local rows = held[def.key]
		if rows and #rows > 0 then
			if first then sep() first = false end
			local on = open[def.key]
			table.insert(out, {
				text = def.label, icon = on and "chevron-down" or "chevron-right", color = def.danger and "danger" or nil,
				right = (not on) and tostring(#rows) or nil, tip = def.tip,
				onClick = function() open[def.key] = (not on) or nil reopen(button) end,
			})
			if on then for _, it in ipairs(rows) do table.insert(out, it) end end
		end
	end
	while out[#out] and out[#out].separator do out[#out] = nil end
	return out
end

ns.UI.GuideFrame.Part(function(GF)
	GF.GroupMenu = groupMenu
end)
