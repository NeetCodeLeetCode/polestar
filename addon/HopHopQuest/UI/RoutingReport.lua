-- The routing report: one button in the guide window's menu (and /hophopquest routing)
-- that gathers why the arrow and the window chose what they did, as text to copy and
-- hand to whoever looks into it. The game gives addons no clipboard and no files, so
-- the report opens in the copy window (UI/Copy.lua), selected: Ctrl+C copies it.
--
-- It is the bug report's details (UI/Report.lua, R.Details: the guide and the step, the
-- goals, the arrow and its distance, where the player stands, routes and travel, While
-- you're here, the quest log, the settings changed, the errors caught) and, before them,
-- what the routing choices weighed (Engine.RoutingState): the step reorder's window,
-- best order and saving, the arrow that takes nearby objectives with each line's value,
-- score and seconds, and the Recalibrate count. The routing settings follow with their
-- values, changed or not.
--
-- No identifying text goes out. The lines hold race, class, level, zone and the ids of
-- quests, never a name. As a second guard RR.Scrub swaps whatever still names the
-- player for a placeholder: the character's name, the realm, the guild, the party's and
-- the raid's names, the account's other characters, links to players, a Battle.net tag,
-- an e-mail address and the folders in a path (user, account). Built on use only.

local ADDON, ns = ...
local UI = ns.UI
local L = ns.L
local floor, ipairs, pairs, type, tostring, tonumber = math.floor, ipairs, pairs, type, tostring, tonumber

local RR = {}
UI.RoutingReport = RR

-- The most lines the copy window shows at once, and its width.
RR.VIEW, RR.WIDTH, RR.LINE_MAX = 16, 520, 100

-- The settings that steer the route, with their values whether or not they changed: a
-- setting a HopHopQuest does not have (no value) is left out.
RR.SETTINGS = {
	"behavior.whileHere", "behavior.whileHereRadius", "behavior.whileHereTurnins", "behavior.whileHereTurninSeconds",
	"behavior.whileHereAim", "behavior.whileHereAimSeconds", "behavior.whileHereDungeons", "behavior.whileHereFlights",
	"behavior.whileHereGather", "behavior.whileHereVendors", "behavior.stepReorder", "behavior.skipSlow", "behavior.skipGrey",
	"behavior.dungeons", "behavior.groupQuests", "behavior.rareDrops", "behavior.lostQuests", "behavior.routeChoice",
	"nav.routeStyle", "nav.navRouting", "nav.travel",
}

---------------------------------------------------------------------------
-- Sections
---------------------------------------------------------------------------

-- A part of the report written by its own file: RR.AddSection(name, fn, place) with `fn(add)` that calls
-- add(line) for each line, `place` "top" (right under the title: what the player did), "before" (above the step
-- reorder lines: the arrow and Next stop) or "after" (below the objective lines, above the settings). A section that fails is reported by name and the
-- rest still print. Sections run in the order they were added.
RR.sections = {}
function RR.AddSection(name, fn, place)
	RR.sections[#RR.sections + 1] = { name = name, fn = fn, place = (place == "top" or place == "before") and place or "after" }
end

local function runSections(place, add)
	for _, section in ipairs(RR.sections) do
		if section.place == place then
			local ok, err = pcall(section.fn, add)
			if not ok then add(("Section %s failed: %s"):format(section.name, tostring(err))) end
		end
	end
end

-- What "Clear routing report" forgets: RR.AddClearer(name, fn) with `fn()` that drops the history of one part. The
-- clearers of HopHopQuest's own parts are added below and in the section files; a section with a history of its own adds
-- one too. Settings, the held objective and the guide are never cleared: the report forgets, the arrow does not.
RR.clearers = {}
function RR.AddClearer(name, fn)
	RR.clearers[#RR.clearers + 1] = { name = name, fn = fn }
end

-- Runs every clearer (a failing one is named, the rest still run) and says what went. -> how many cleared
function RR.Clear()
	local done, failed = {}, {}
	for _, c in ipairs(RR.clearers) do
		local ok = pcall(c.fn)
		if ok then done[#done + 1] = c.name else failed[#failed + 1] = c.name end
	end
	ns.Print(L["Routing report cleared. The next report starts from now."])
	if #failed > 0 then ns.Print(("Not cleared: %s"):format(table.concat(failed, ", "))) end
	return #done
end

-- "Clear routing report" from the menu row or /hophopquest routing clear: the shared dialog asks first, and Clear acts.
-- Without the dialog (no Widgets) nothing is cleared, so nothing goes without an answer. -> the dialog or nil
function RR.AskClear()
	local W = ns.Widgets
	if not (W and W.Modal) then return nil end
	return W.Modal({ title = L["Clear the routing report?"], icon = "reset", danger = true, action = L["Clear"], cancel = L["Keep it"],
		text = L["The report forgets the arrow's recent changes, Next stop's looks, the Recalibrate count and the rest of its history. The arrow, the guide and your settings stay as they are. A session log keeps what it already saved."],
		onAccept = function() RR.Clear() end })
end

RR.AddClearer("arrow weighings", function()
	local E = ns.Engine
	if E and E.ClearRoutingHistory then E.ClearRoutingHistory() end
end)

---------------------------------------------------------------------------
-- Keeping names out
---------------------------------------------------------------------------

-- Every name that identifies the player or whoever is with them, longest first so a
-- "Name-Realm" goes before its parts: { text, placeholder }. Names of one character
-- are not words of the guides, so a name under two letters is left alone.
function RR.Names()
	local list, seen = {}, {}
	local function add(name, label)
		if type(name) ~= "string" or #name < 2 or seen[name:lower()] then return end
		seen[name:lower()] = true
		list[#list + 1] = { name, label }
	end
	local C = ns.Compat
	local realm = (C and C.RealmName and C.RealmName()) or (GetRealmName and GetRealmName())
	if type(realm) == "string" then
		add(realm, "<realm>")
		add((realm:gsub("[%s%-']", "")), "<realm>")
	end
	if GetNormalizedRealmName then add(GetNormalizedRealmName(), "<realm>") end
	-- A unit's whole name and its parts: Forever's characters carry a surname, UnitName's second return ("Ana",
	-- "Smith"; Compat.UnitFullName: "Ana Smith"); elsewhere that return is the realm, already counted above.
	local function unit(u, label)
		local name, second = UnitName(u)
		if C and C.UnitFullName then add((C.UnitFullName(u)), label) end
		add(name, label)
		add(second, label)
	end
	if UnitName then
		unit("player", "<character>")
		unit("pet", "<pet>")
		for i = 1, 4 do unit("party" .. i, "<party member>") end
		for i = 1, 40 do unit("raid" .. i, "<party member>") end
	end
	if GetGuildInfo then add((GetGuildInfo("player")), "<guild>") end
	-- The account's other characters (the Characters page): "Name-Realm" keys, names and realms.
	local db = ns.DB and ns.DB()
	local alts = type(db) == "table" and type(db.alts) == "table" and type(db.alts.chars) == "table" and db.alts.chars or {}
	for key, e in pairs(alts) do
		if type(key) == "string" then
			add(key, "<character>")
			for part in key:gmatch("[^%-]+") do add(part, "<character>") end
		end
		if type(e) == "table" then
			add(e.name, "<character>")
			add(e.realm, "<realm>")
		end
	end
	table.sort(list, function(a, b)
		if #a[1] ~= #b[1] then return #a[1] > #b[1] end
		return a[1] < b[1]
	end)
	return list
end

-- A byte that belongs to a word: a letter, a digit, an underscore or part of a UTF-8 letter.
local function wordByte(c)
	return c ~= "" and (c:find("^[%w_]") ~= nil or c:byte() >= 128)
end

-- `text` with each name of `names` (RR.Names) swapped for its placeholder wherever it
-- stands as a word, in any case; then the patterns that name a player or a person's
-- folders. Names go through a marker first, so a placeholder is never read as a name.
function RR.Scrub(text, names)
	text = tostring(text or "")
	text = text:gsub("|Hplayer:[^|]*|h[^|]*|h", "<player>")
	text = text:gsub("[%w_]+#%d%d%d%d+", "<battletag>")
	text = text:gsub("[%w%._%%%+%-]+@[%w%.%-]+%.%a%a+", "<email>")
	-- A path from the drive to the AddOns folder, a user's folder, the account's saved-variables folders.
	text = text:gsub("%a:[\\/][^\n]-Interface[\\/]AddOns", "Interface/AddOns")
	text = text:gsub("%a:[\\/][Uu]sers[\\/][^\\/%s]+", "<user folder>")
	text = text:gsub("/[Uu]sers/[^/%s]+", "<user folder>")
	text = text:gsub("/home/[^/%s]+", "<user folder>")
	text = text:gsub("Account[\\/][^%s]+", "Account/<account>")
	local labels = {}
	for i, e in ipairs(names or RR.Names()) do
		local name, low = e[1]:lower(), text:lower()
		local out, from = {}, 1
		while true do
			local a, b = low:find(name, from, true)
			if not a then break end
			if wordByte(text:sub(a - 1, a - 1)) or wordByte(text:sub(b + 1, b + 1)) then
				out[#out + 1] = text:sub(from, b)
			else
				labels[i] = e[2]
				out[#out + 1] = text:sub(from, a - 1) .. "\1" .. i .. "\2"
			end
			from = b + 1
		end
		out[#out + 1] = text:sub(from)
		text = table.concat(out)
	end
	return (text:gsub("\1(%d+)\2", function(i) return labels[tonumber(i)] end))
end

---------------------------------------------------------------------------
-- The report
---------------------------------------------------------------------------

local F = UI.ReportFormat
local fixed, onOff = F.fixed, F.onOff

-- "step 4 (guide step 7)": the step as the player counts it, then the guide's own index.
local function stepName(s)
	local E = ns.Engine
	local number = E and E.StepNumber and E.StepNumber(s)
	if number and number ~= s then return ("step %s (guide step %d)"):format(tostring(number), s) end
	return ("step %d"):format(s)
end

RR.StepName = stepName

local function stepList(steps)
	local out = {}
	for i, s in ipairs(steps or {}) do out[i] = tostring((ns.Engine.StepNumber and ns.Engine.StepNumber(s)) or s) end
	return table.concat(out, " ")
end


-- A setting as the report writes it: key=on, key=180, key=balanced. The route style reads as the router reads it
-- (a style it does not know is Balanced) and real paths are on unless turned off, as Report's Routes line has them.
local function settingValue(path)
	local v = ns.Get(path)
	if path == "nav.routeStyle" then return (v == "fastest" or v == "roads") and v or "balanced" end
	if path == "nav.navRouting" then return onOff(v ~= false) end
	if type(v) == "boolean" then return onOff(v) end
	if type(v) == "number" then return tostring(floor(v * 100 + 0.5) / 100) end
	if type(v) == "string" then return (v:gsub("[^%w%._%-%+/#:,]", "_")) end
	return nil
end

-- The step reorder's lines: whether it is on, what it chose and why, the walking it
-- measured and what it needs to move a step.
local function reorderLines(r, add)
	local head = (r.liveOrder and "Live order: " or "Step reorder: ") .. onOff(r.on)
	if r.on then
		head = head .. (" · live %s"):format(r.live and stepName(r.live) or "none")
		head = head .. (" · on screen %s"):format(r.shown and stepName(r.shown) or "the live step")
		if r.why then head = head .. " · " .. r.why end
		if (r.rest or 0) > 0 then head = head .. (" · rests %d s"):format(r.rest) end
	end
	add(head)
	if not r.on then return end
	local last = r.last
	if last and last.xp then
		-- The XP order (behavior.stepReorderXp): the seconds an XP point waits on average, not yards.
		local per = last.per or 1
		add(("Reorder XP: best order %s pays %s s sooner · an XP point waits %d s against the guide's %d s · measured %d s ago"):format(
			stepList(last.order), fixed(last.saved), floor((last.cost or 0) * per + 0.5), floor((last.base or 0) * per + 0.5), last.ago))
	elseif last then
		add(("Reorder walk: best order %s saves %s s · %d yd against the guide's %d yd · measured %d s ago"):format(
			stepList(last.order), fixed(last.saved), floor((last.cost or 0) + 0.5), floor((last.base or 0) + 0.5), last.ago))
	end
	add(("Reorder needs: a saving of %d s to show a step, %d s more to switch, under %d s to go back"):format(r.take, r.switch, r.release))
	if r.liveOrder then add(("Live order: %d goals in the window, in the order of their steps; the arrow leads to the best order's first goal"):format(#(r.window or {}))) end
	if r.plan then add("Reorder plan: " .. stepList(r.plan)) end
	local win = {}
	for i, w in ipairs(r.window or {}) do
		win[i] = ("%s%s, %d quest%s"):format(stepName(w.step), w.ready and "" or " (waits for a hand-in or a pick-up)", w.quests, w.quests == 1 and "" or "s")
	end
	if #win > 0 then add("Reorder window: " .. table.concat(win, "; ")) end
end

-- Why an objective line did or did not lead its path, from the numbers the poll measured: " · starts the best path",
-- or " · lost: ..." with the one reason that applies first.
function RR.WhyObjective(i, line, last, a)
	if last.first == i then return " · starts the best path" end
	local first = last.lines[last.first or 0]
	-- A pick-up has a budget of its own (the planner lifts the limit to it), so the limit it meets is the larger one.
	local limit = math.max(a.limit, line.allow or 0)
	-- One of the guide's own next stops, which the step reorder owns: the arrow never starts a path with it, whatever it is worth.
	if line.owned then return " · lost: the guide's own next stop, which the step reorder owns" end
	if not (line.score and line.secs) or line.score <= 0 then
		return (" · lost: no path through it fits the limit of %d s"):format(limit)
	end
	if line.secs > limit then return (" · lost: its path adds %s s, over the limit of %d s"):format(fixed(line.secs), limit) end
	if line.score < a.trigger and line.secs > a.free then
		return (" · lost: scores %s a minute, under the %s it takes at, and adds more than %d s"):format(fixed(line.score), fixed(a.trigger), a.free)
	end
	if first and first.score then
		return (" · lost: the best path through objective %d scores %s a minute against %s"):format(last.first, fixed(first.score), fixed(line.score))
	end
	return " · lost: another path scores more"
end

-- Whose goal the arrow leads to now. A point above the Engine's goal (a trip, a point set by hand, a hold) wins over
-- what the Engine says (`from`: "auto", "picked" or "guide"), as in Nav.apply; the arrow log words it.
local ABOVE = { held = true, trip = true, waypoint = true, point = true }
function RR.ArrowFollows(from)
	local N = ns.Nav
	local AL = N and N.ArrowLog
	local d = AL and N.GetTarget and AL.Describe(N.GetTarget())
	if d and ABOVE[d.source] then return d.text end
	return from == "auto" and "an objective it took by itself" or from == "picked" and "a goal picked by a row, a click or a waypoint key" or "the guide's own next goal"
end

-- The arrow that takes nearby objectives: its setting, what it weighed in its last poll
-- (each line's value in percent of a level, its score for each minute of extra walking,
-- the seconds it adds) and what it did.
local function aimLines(a, from, add)
	local head = "Take nearby objectives: " .. onOff(a.on)
	if a.on then
		head = head .. (" · up to %d s of extra walking"):format(a.limit)
		if a.held then head = head .. (" · holding the line of quest %s"):format(tostring(a.held.quest)) end
		if a.why then head = head .. " · " .. a.why .. (a.ago and (" (%d s ago)"):format(a.ago) or "") end
	end
	add(head)
	-- The On the way list's answer for each shown line (Engine Own.hereWay), with the setting on or off.
	local E = ns.Engine
	if E and E.WayCounts then
		local now, later, off = E.WayCounts()
		if now + later + off > 0 then
			-- Whether the panel is the list (fork.onTheWayList) and whether its first row names the arrow's line.
			local F = ns.Fork
			local list = F == nil or F.On("onTheWayList")
			local head = list and "On the way list" or "On the way list (switch off, the panel is While you're here)"
			local held = list and E.ListHoldsArrow and E.ListHoldsArrow() and " · its first row is the arrow's line" or ""
			add(("%s: %d now, %d later, %d off the route%s"):format(head, now, later, off, held))
		end
	end
	add("Arrow follows: " .. RR.ArrowFollows(from))
	local last = a.on and a.last
	if not last then return end
	-- The lines below are the last poll that scored any: say so when the latest poll scored none (its `why` is in the head).
	if a.weighed == false and #last.lines > 0 then
		add(("Objectives below: from the last poll that weighed lines%s, not the latest"):format(a.scoredAgo and (", %d s ago"):format(a.scoredAgo) or ""))
	end
	for i, line in ipairs(last.lines) do
		add(("Objective %d: quest %s · worth %s%% of a level · %s a minute, %s s extra%s%s"):format(i, tostring(line.quest), fixed(line.value),
			line.score and fixed(line.score) or "no score", line.secs and fixed(line.secs) or "?", last.held == i and " · held" or "",
			RR.WhyObjective(i, line, last, a)))
	end
	if last.first then
		add(("Best path: starts with objective %d · scores %s a minute, %s s extra%s · takes at %s, lets go under %s, a swap needs %s times as much"):format(
			last.first, fixed(last.score), fixed(last.secs), last.later and (" · %s after a later stop"):format(fixed(last.later)) or "",
			fixed(a.trigger), fixed(a.release), fixed(a.margin)))
	end
end

-- The report is built in stages, each one a function that adds its lines: RR.Lines runs them all at once, and
-- RR.LinesSpread runs one a frame (the session log's snapshot cost 24 ms in one frame in the report of 2026-12-06).
local function reportStages()
	local E = ns.Engine
	local st
	return {
		function(add)
			add(L["HopHopQuest routing report"])
			st = E and E.RoutingState and E.RoutingState()
			runSections("top", add)
			runSections("before", add)
		end,
		function(add)
			if st then
				reorderLines(st.reorder, add)
				aimLines(st.aim, st.arrowFrom, add)
				if st.recalibrated then
					add(("Recalibrate: pressed %d time%s this session · last %d s ago"):format(st.recalibrated.count, st.recalibrated.count == 1 and "" or "s", st.recalibrated.ago))
				end
			end
			runSections("after", add)
		end,
		function(add)
			local settings = {}
			for _, path in ipairs(RR.SETTINGS) do
				local v = settingValue(path)
				if v then settings[#settings + 1] = path .. "=" .. v end
			end
			-- A line of at most LINE_MAX characters each, the first headed.
			local line = "Routing settings:"
			for _, text in ipairs(settings) do
				if #line + 1 + #text > RR.LINE_MAX then
					add(line)
					line = "  " .. text
				else
					line = line .. " " .. text
				end
			end
			add(line)
		end,
		function(add)
			local d = UI.Report.Details({ full = true })
			-- The packed settings line is for the Discord bot; the list above it reads as it is.
			for i, line in ipairs(d.lines) do
				if d.kinds[i] ~= "settingcode" then add(line) end
			end
			if #(d.tail or {}) > 0 then
				add(L["Log:"] .. (" the last %d debug lines, oldest first, each with its clock time"):format(#d.tail))
				for _, line in ipairs(d.tail) do add("> " .. line) end
			end
		end,
	}
end

local function lineAdder(lines)
	return function(line) lines[#lines + 1] = tostring(line) end
end

-- Every line of the report, in order: what was weighed, then the bug report's details. No line is cut: the copy window
-- wraps a long one for the eye, and the text keeps it whole (the tools that read a report read one fact per line).
function RR.Lines()
	local lines = {}
	local add = lineAdder(lines)
	for _, stage in ipairs(reportStages()) do stage(add) end
	return lines
end

-- The same lines, one stage a frame: done(lines) runs after the last, or done(false, error) when a stage failed (the
-- report never breaks the frame it runs in). `around(fn)` runs each stage when given (the caller times it). The stages
-- read the game as it is when they run, a few frames apart.
function RR.LinesSpread(done, around)
	local lines, stages, i = {}, reportStages(), 0
	local add = lineAdder(lines)
	local function nextStage()
		i = i + 1
		local stage = stages[i]
		if not stage then return done(lines) end
		local ok, err
		if around then
			ok, err = pcall(around, function() stage(add) end)
		else
			ok, err = pcall(stage, add)
		end
		if not ok then return done(false, err) end
		ns.After(0, nextStage)
	end
	nextStage()
end

-- The report as text, with the names kept out.
function RR.Text()
	return RR.Scrub(table.concat(RR.Lines(), "\n"))
end

-- Opens the copy window on the report, selected for Ctrl+C. The game gives no clipboard and no file to addons.
function UI.ShowRoutingReport()
	UI.ShowCopy(L["Routing report"], RR.Text(), {
		icon = "bug", view = RR.VIEW, width = RR.WIDTH,
		hint = L["Press Ctrl+C (Cmd+C on a Mac) to copy the report, then paste it where you want to send it. It holds no character name, realm, guild, account, party names or chat."],
	})
end

ns.On("SHOW_ROUTING_REPORT", function() UI.ShowRoutingReport() end)
ns.On("CLEAR_ROUTING_REPORT", function() RR.AskClear() end)
