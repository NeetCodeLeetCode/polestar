-- The routing report's "Advice" lines (fork): every notice that left the guide's way, from the advisor's log
-- (Core/Advice.lua, the last Advice.LOG). A count line, then one line for each, newest first: its size and source,
-- the reason code and its numbers, what it suggested (quest, step, place), the guide's own stop, the XP and the
-- seconds, how many stops the better way named, whether the advisor's words were on it, and how it ended. Read only;
-- codes, ids and numbers, never titles.
--
--   Advice: on · 3 in the log: 1 taken, 1 skipped, 0 timed out, 1 let go, 0 replaced, 0 open
--   Advice 3, 12 s ago: choice from later, reason later, quest 7 step 5, the guide's stop step 1 goal 1, about 20 XP
--     for 0 s, 2 stops, words shown · take after 3 s
--   Advice 2, 2 min ago: course from nextstop, reason pays (ratio 1.84), place 9002, the guide's stop step 1 goal 1,
--     1560 s away, 3 stops, words shown · skip after 10 s

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat
local floor, tostring, pairs, ipairs, table, type = math.floor, tostring, pairs, ipairs, table, type

local SEP = " \194\183 "
local ENDS = { "take", "skip", "timeout", "let go", "replaced" }
local ENDS_SAID = { take = "taken", skip = "skipped", timeout = "timed out", ["let go"] = "let go", replaced = "replaced" }

local function num(v)
	if type(v) ~= "number" then return tostring(v) end
	if v == floor(v) then return tostring(v) end
	return ("%.2f"):format(v)
end

-- The reason's numbers, by name: "ratio 1.84, saves 240".
local function args(a)
	if not a then return nil end
	local keys = {}
	for k in pairs(a) do keys[#keys + 1] = k end
	table.sort(keys)
	for i, k in ipairs(keys) do keys[i] = k .. " " .. num(a[k]) end
	return table.concat(keys, ", ")
end

local function entryLine(i, d)
	local parts = { ("%s from %s"):format(tostring(d.size), tostring(d.source)) }
	local reason = "reason " .. tostring(d.code)
	local a = args(d.args)
	parts[#parts + 1] = a and (reason .. " (" .. a .. ")") or reason
	if d.quest then parts[#parts + 1] = "quest " .. tostring(d.quest) .. (d.step and (" step " .. tostring(d.step)) or "") end
	if d.place then parts[#parts + 1] = "place " .. tostring(d.place) end
	if d.guideStep then
		parts[#parts + 1] = ("the guide's stop step %s goal %s"):format(tostring(d.guideStep), tostring(d.guideGoal))
	else
		parts[#parts + 1] = "no guide stop"
	end
	if d.xp then parts[#parts + 1] = ("about %d XP for %d s"):format(floor(d.xp + 0.5), floor((d.secs or 0) + 0.5))
	elseif d.secs then parts[#parts + 1] = ("%d s away"):format(floor(d.secs + 0.5)) end
	parts[#parts + 1] = ("%d stops"):format(d.stops or 0)
	parts[#parts + 1] = d.said and "words shown" or "no words (switch off or none to say)"
	local ended = "open"
	if d.answer then
		ended = ("%s after %d s"):format(d.answer, floor((d.answeredAt or d.at) - d.at + 0.5))
		if d.why then ended = ended .. ": " .. tostring(d.why) end
	end
	return ("Advice %d, %s: %s%s%s"):format(i, F.ago(d.at), table.concat(parts, ", "), SEP, ended)
end

RR.AddSection("advice", function(add)
	local A = ns.Advice
	if not A then return end
	local log = A.Log()
	local head = "Advice: " .. (A.On() and "on" or "off")
	if #log == 0 then return add(head .. SEP .. "nothing in the log yet") end
	local count, open = {}, 0
	for _, d in ipairs(log) do
		if d.answer then count[d.answer] = (count[d.answer] or 0) + 1 else open = open + 1 end
	end
	local said = {}
	for _, k in ipairs(ENDS) do said[#said + 1] = ("%d %s"):format(count[k] or 0, ENDS_SAID[k]) end
	add(("%s%s%d in the log: %s, %d open"):format(head, SEP, #log, table.concat(said, ", "), open))
	for i = #log, 1, -1 do add(entryLine(i, log[i])) end
end, "after")

-- Clear routing report forgets the advisor's log.
RR.AddClearer("advice", function()
	local A = ns.Advice
	if A and A.ClearLast then A.ClearLast() end
end)
