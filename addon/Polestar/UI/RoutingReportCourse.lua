-- The routing report's Course section: the last decisions of the planners that move the arrow and the step on
-- screen (Core/Course/Course.lua), newest first: what each one weighed (the offers, their value, walk, chain and
-- score, and why each won or lost), what it wrote to the arrow and the step, and who holds the arrow now. Read only.
-- It writes ids, numbers and place words, never a name. "Clear routing report" forgets the decisions.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local format, sort, concat = string.format, table.sort, table.concat

-- 4.0 reads 4, 4.25 reads 4.2.
local function num(v)
	local s = format("%.1f", v)
	return (s:gsub("%.0$", ""))
end

-- The numbers of the choice as a whole, in a fixed order: "best 4.2, secs 6, later 5".
local function scoreLine(score)
	local keys = {}
	for k in pairs(score) do keys[#keys + 1] = k end
	sort(keys)
	local out = {}
	for i, k in ipairs(keys) do
		local v = score[k]
		out[i] = k .. " " .. (type(v) == "number" and num(v) or type(v) == "boolean" and (v and "yes" or "no") or tostring(v))
	end
	return concat(out, ", ")
end

local FIELDS = { { "xp", "xp" }, { "work", "work" }, { "walk", "walk" }, { "chain", "chain" }, { "score", "score" }, { "rank", "rank" } }

-- One offer: "won q:123 (aim): xp 3.2, walk 6s, chain 5, score 4.2, rank 1", and for a loser the best one's score.
local function offerLine(o, best)
	local parts = {}
	for _, f in ipairs(FIELDS) do
		local v = o[f[1]]
		if v then parts[#parts + 1] = f[2] .. " " .. num(v) .. ((f[1] == "work" or f[1] == "walk") and "s" or "") end
	end
	local line = ("      %s %s (%s)%s"):format(o.verdict or "listed", o.id or "?", o.source or "?", #parts > 0 and (": " .. concat(parts, ", ")) or "")
	if o ~= best and best and o.score and best.score and (o.verdict == "lost" or o.verdict == "held") then
		line = line .. (", the best scores %s"):format(num(best.score))
	end
	return line
end

local function wroteLine(w)
	if w.released then return "      wrote: the arrow and the step went back to the guide's live step" end
	local parts = {}
	if w.step then parts[#parts + 1] = "step " .. w.step end
	if w.quest then parts[#parts + 1] = "quest " .. w.quest end
	if w.kind then parts[#parts + 1] = "goal " .. tostring(w.kind) end
	if w.line then parts[#parts + 1] = "line " .. tostring(w.line) end
	if w.yards then parts[#parts + 1] = w.yards .. " yd away" end
	return "      wrote: " .. (#parts > 0 and concat(parts, ", ") or "nothing more")
end

RR.AddSection("Course", function(add)
	local C = ns.Course
	if not (C and C.Log) then return end
	add(("Course: log %s, claims %s (one planner at a time holds the arrow)"):format(F.onOff(C.On()), F.onOff(C.ClaimsOn())))
	local head = C.Head and C.Head()
	if head then
		local at = {}
		if head.step then at[#at + 1] = "step " .. head.step end
		if head.quest then at[#at + 1] = "quest " .. head.quest end
		if head.kind then at[#at + 1] = "goal " .. tostring(head.kind) end
		if head.line then at[#at + 1] = "line " .. tostring(head.line) end
		if head.yards then at[#at + 1] = head.yards .. " yd away" end
		add(("Course head: %s (%s), %s, %s%s"):format(head.who, head.what, F.ago(head.since), head.why or "no reason given", #at > 0 and (", " .. concat(at, ", ")) or ""))
	end
	for _, r in ipairs(C.Rests()) do
		add(("Course rest: %s, %s"):format(r.id, r.scope == "time" and ("%d s left"):format(r.secs) or r.scope == "step" and "until the live step changes" or "until the zone changes"))
	end
	local st = C.Standing and C.Standing.Now()
	if st then
		add(("Course standing: %s is %s at level %s (guide levels %s to %s), leads here: %s"):format(
			st.guide, st.state, tostring(st.level or "?"), tostring(st.lo or "?"), tostring(st.top or "?"), st.code))
	end
	local log = C.Log()
	if #log == 0 then
		add("Course decisions: none yet")
		return
	end
	add(("Course decisions: the last %d, newest first (the log keeps %d)"):format(#log, C.MAX))
	for i = #log, 1, -1 do
		local e = log[i]
		local what = e.what and (" " .. e.what) or ""
		local line = ("  %s %s%s %s%s: %s"):format(C.Clock(e) or "--:--:--", e.who, what, e.result, e.arg and (" " .. e.arg) or "", e.why or "no reason given")
		if e.heldBy then line = line .. (" (held by %s)"):format(e.heldBy) end
		if (e.n or 1) > 1 then line = line .. (" (%d polls in a row)"):format(e.n) end
		add(line)
		if e.score then add("      numbers: " .. scoreLine(e.score)) end
		if e.offers and #e.offers > 0 then
			local best
			for _, o in ipairs(e.offers) do
				if o.verdict == "won" or o.verdict == "first" then best = best or o end
			end
			for _, o in ipairs(e.offers) do add(offerLine(o, best)) end
		end
		if e.wrote then add(wroteLine(e.wrote)) end
	end
end, "before")

RR.AddClearer("Course decisions", function()
	if ns.Course then ns.Course.ClearLog() end
end)
