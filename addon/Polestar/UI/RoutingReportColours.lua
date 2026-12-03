-- The routing report's colour sections (fork): what colour each surface of the route drew and why (Course.Paint,
-- Core/Course/Colour.lua), and for each On the way row, whether the arrow took it and why not. They let a pasted report
-- answer "why is this area blue?" and "why did the arrow not take that line?" without a guess. Read only; quest ids and
-- numbers, never titles.
--
--   Colours: cues on · arrow on the guide's goal, class normal · On the way work is pink, the main route blue
--     map areas, On the way: quest 821, quest 825 pink · On the way work is always pink
--     dotted line, route line: walk blue · the arrow is on the guide's goal, not an On the way line
--   On the way rows: 2 shown
--     quest 821 (work) · 130 yd · on the way now, +12 s · the arrow is not on it: lost: scores 1.4 a minute, under the 3 it takes at ...

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat
local ipairs, tostring, concat = ipairs, tostring, table.concat

local SEP = " \194\183 "

-- What a Theme token reads as in the report. The colours are the user's words: blue is the main route, pink On the way.
local function word(token)
	if token == "detour" then return "pink" end
	if token == "arrow" then
		local N = ns.Nav
		return N and N.OwnArrowColour and N.OwnArrowColour() and "the player's own arrow colour" or "blue"
	end
	if token == "place" then return "the goals' colour, fainter" end
	if token == "own" then return "the player's own colour" end
	if token == "accent" then return "the accent" end
	return tostring(token)
end

-- One surface: the subjects that share a colour and a reason on one line.
local function surfaceLine(e)
	local order, groups = {}, {}
	for _, item in ipairs(e.list) do
		local key = tostring(item.token) .. "|" .. tostring(item.why)
		local g = groups[key]
		if not g then
			g = { token = item.token, why = item.why, subjects = {} }
			groups[key] = g
			order[#order + 1] = g
		end
		g.subjects[#g.subjects + 1] = item.subject
	end
	local parts = {}
	for i, g in ipairs(order) do
		parts[i] = ("%s %s%s%s"):format(concat(g.subjects, ", "), word(g.token), SEP, tostring(g.why))
	end
	return ("  %s (%s): %s"):format(e.surface, F.ago(e.at), concat(parts, "; "))
end

local function coloursSection(add)
	local C = ns.Course
	if not (C and C.Painted) then return end
	local owner = C.Owner and C.Owner() or "?"
	add(("Colours: On the way cues %s%sarrow on %s, class %s%sOn the way work is %s, the main route %s"):format(
		C.CueOn() and "on" or "off", SEP, owner, C.Colour(), SEP, word((C.Look(C.WAY))), word((C.Look(C.ROUTE)))))
	local painted = C.Painted()
	if #painted == 0 then
		add("  nothing drawn yet by a surface that reports its colour")
		return
	end
	for _, e in ipairs(painted) do add(surfaceLine(e)) end
end

-- The way words of a row: Own.hereWay's answer (docs/ON-THE-WAY.md).
local function wayWords(v)
	local secs = v.waySecs and math.floor(v.waySecs + 0.5) or nil
	if v.way == "now" then return "on the way now" .. (secs and (", +%d s"):format(secs) or "") end
	if v.way == "later" then return ("on a later leg (%d)"):format(v.wayLeg or 0) .. (secs and (", +%d s"):format(secs) or "") end
	if v.way == "off" then return "off the route" end
	return "not weighed"
end

-- Why the arrow is or is not on a row: the arrow's own weighing (RoutingState.aim) for the row's quest.
local function arrowWords(v, a)
	local C = ns.Course
	if v.wayLead then
		local owner = C and C.Owner and C.Owner()
		return owner == "picked" and "the player picked it" or "the arrow took it"
	end
	if not a then return "the arrow is not on it" end
	if not a.on then return "the arrow is not on it: Take nearby objectives is off" end
	local last = a.last
	for i, line in ipairs(last and last.lines or {}) do
		if v.quest and line.quest == v.quest then
			local why = RR.WhyObjective(i, line, last, a):gsub("^ \194\183 ", "")
			return "the arrow is not on it: " .. why
		end
	end
	return "the arrow is not on it: it did not weigh this line in its last poll (a kind it does not take, or a line it rests)"
end

local function rowsSection(add)
	local E = ns.Engine
	if not (E and E.GetWhileHereList and E.RoutingState) then return end
	local rows = E.GetWhileHereList(true)
	if type(rows) ~= "table" or #rows == 0 then return end
	local st = E.RoutingState()
	local a = st and st.aim
	add(("On the way rows: %d%sTake nearby objectives %s%sup to %d s of extra walking"):format(
		#rows, SEP, a and a.on and "on" or "off", SEP, a and a.limit or 0))
	for i, v in ipairs(rows) do
		if i > 12 then
			add(("  and %d more"):format(#rows - 12))
			break
		end
		add(("  %s (%s)%s%s%s%s%s"):format(
			v.quest and ("quest " .. tostring(v.quest)) or ("step " .. tostring(v.step) .. " goal " .. tostring(v.index)), tostring(v.here or "?"),
			v.yards and (SEP .. math.floor(v.yards + 0.5) .. " yd") or "", SEP, wayWords(v), SEP, arrowWords(v, a)))
	end
end

RR.AddSection("colours", function(add)
	coloursSection(add)
	rowsSection(add)
end, "after")

-- Clear routing report forgets what the surfaces last said, not what they draw (the next paint says it again).
RR.AddClearer("colours", function()
	local C = ns.Course
	if C and C.ClearPainted then C.ClearPainted() end
end)
