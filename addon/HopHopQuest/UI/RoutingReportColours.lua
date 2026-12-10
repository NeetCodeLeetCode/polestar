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

-- The name of a colour, from what is drawn (never from what the design hopes for): the hue's name, or white, grey or black
-- for a colour with no hue. The routing report says "pink" only when the colour is pink and "blue" only when it is blue.
local function hueName(r, g, b)
	local hi, lo = math.max(r, g, b), math.min(r, g, b)
	local d = hi - lo
	if d < 0.12 then return hi > 0.8 and "white" or hi < 0.25 and "black" or "grey" end
	local h
	if hi == r then h = ((g - b) / d) % 6 elseif hi == g then h = (b - r) / d + 2 else h = (r - g) / d + 4 end
	h = h * 60
	if h < 15 or h >= 345 then return "red" end
	if h < 30 then return "orange" end
	if h < 65 then return "gold" end
	if h < 160 then return "green" end
	if h < 180 then return "teal" end
	if h < 195 then return "cyan" end
	if h < 255 then return "blue" end
	if h < 290 then return "violet" end
	return "pink"
end

-- What a Theme token reads as in the report: the colour it is drawn in now. `rgb`: a colour the surface took from the
-- player's own setting, which the token does not hold.
local function word(token, rgb)
	local N, T = ns.Nav, ns.Theme
	if token == "own" and rgb then return "the player's own colour, " .. hueName(rgb[1], rgb[2], rgb[3]) end
	if token == "place" then return "the goals' colour, fainter" end
	if token == "arrow" and N and N.RGB then
		local own = N.OwnArrowColour and N.OwnArrowColour()
		return (own and "the player's own arrow colour, " or "") .. hueName(N.RGB("arrow"))
	end
	if token == "detour" and T and T.Color then return hueName(T.Color("detour")) end
	if token == "accent" and N and N.RGB then return "the accent, " .. hueName(N.RGB("accent")) end
	return tostring(token)
end

-- One surface: the subjects that share a colour and a reason on one line.
local function surfaceLine(e)
	local order, groups = {}, {}
	for _, item in ipairs(e.list) do
		local key = tostring(item.token) .. "|" .. tostring(item.why)
		local g = groups[key]
		if not g then
			g = { token = item.token, why = item.why, rgb = item.rgb, subjects = {} }
			groups[key] = g
			order[#order + 1] = g
		end
		g.subjects[#g.subjects + 1] = item.subject
	end
	local parts = {}
	for i, g in ipairs(order) do
		parts[i] = ("%s %s%s%s"):format(concat(g.subjects, ", "), word(g.token, g.rgb), SEP, tostring(g.why))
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
	-- A poll that scored no line (the player picked another, a trip holds the arrow, a guide that keeps its own way) says why
	-- itself: the lines it kept are an earlier poll's, so they say nothing of this row now.
	if a.weighed == false and a.why then return "the arrow is not on it: " .. a.why end
	local last = a.last
	for i, line in ipairs(last and last.lines or {}) do
		if v.quest and line.quest == v.quest then
			local why = RR.WhyObjective(i, line, last, a):gsub("^ \194\183 ", "")
			return "the arrow is not on it: " .. why
		end
	end
	-- A line the Course rests (you walked past it, or let it go) is not weighed until its rest ends.
	local E = ns.Engine
	if E and E.RowRests and E.RowRests(v) then return "the arrow is not on it: it rests, and comes back on a later leg that passes near it" end
	return "the arrow is not on it: its last poll did not weigh this line (a kind it does not take, a line of the step on screen, or past the nearest lines it weighs)"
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
		-- What the row tells the player to do (UI.WayVerdict, Core/WayVerdict.lua): the word on screen, or none.
		local word = UI.WayVerdict and UI.WayVerdict(v)
		add(("  %s (%s)%s%s%s%s%s%s"):format(
			v.quest and ("quest " .. tostring(v.quest)) or ("step " .. tostring(v.step) .. " goal " .. tostring(v.index)), tostring(v.here or "?"),
			v.yards and (SEP .. math.floor(v.yards + 0.5) .. " yd") or "", SEP, wayWords(v), word and (SEP .. 'the row says "' .. word .. '"') or "", SEP, arrowWords(v, a)))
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
