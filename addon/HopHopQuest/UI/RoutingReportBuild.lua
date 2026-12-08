-- The routing report's "Build stamp" and "Finished quests" lines (fork). Both are for the offline tools that score a
-- pasted report (tools/score-report.js) or replay it in the simulator, so the report says which build it came from
-- and which quests the character has finished. Read only; ids and numbers, never a title.
--
--   Build stamp: 0628446bf
--   Finished quests: 312 · ids and ranges
--     1-5, 9, 12-14, 40
--
-- The stamp is the TOC field X-Build. The repository holds "dev"; the step that builds a test zip writes the
-- commit hash there. A game client without C_QuestLog.GetAllCompletedQuestIDs gets a line that says so.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport

-- Characters on one line of the id list.
local LINE_MAX = 90

local function stamp()
	local A = C_AddOns or {}
	local get = A.GetAddOnMetadata or GetAddOnMetadata
	local v = get and get(ADDON, "X-Build")
	if type(v) ~= "string" or v == "" then return "unknown" end
	return (v:gsub("[^%w%.%-_+]", ""))
end

-- {1,2,3,7} -> { "1-3", "7" }. Sorts a copy; a repeat or a non-number is dropped.
local function ranges(ids)
	local sorted = {}
	for _, id in ipairs(ids) do
		if type(id) == "number" then sorted[#sorted + 1] = id end
	end
	table.sort(sorted)
	local out, first, last, n = {}, nil, nil, 0
	local function flush()
		if first then out[#out + 1] = (first == last) and tostring(first) or (first .. "-" .. last) end
	end
	for _, id in ipairs(sorted) do
		if last and id == last then
			-- a repeat
		elseif last and id == last + 1 then
			last, n = id, n + 1
		else
			flush()
			first, last, n = id, id, n + 1
		end
	end
	flush()
	return out, n
end

RR.AddSection("build", function(add)
	add("Build stamp: " .. stamp())
	local QL = C_QuestLog
	if not (QL and QL.GetAllCompletedQuestIDs) then
		add("Finished quests: not available from the game")
		return
	end
	local ok, list = pcall(QL.GetAllCompletedQuestIDs)
	if not ok or type(list) ~= "table" then
		add("Finished quests: not available from the game")
		return
	end
	local parts, n = ranges(list)
	add(("Finished quests: %d · ids and ranges"):format(n))
	local line = ""
	for i, part in ipairs(parts) do
		local piece = part .. (i < #parts and "," or "")
		if line ~= "" and #line + 1 + #piece > LINE_MAX then
			add("  " .. line)
			line = piece
		else
			line = (line == "" and piece) or (line .. " " .. piece)
		end
	end
	if line ~= "" then add("  " .. line) end
end, "after")
