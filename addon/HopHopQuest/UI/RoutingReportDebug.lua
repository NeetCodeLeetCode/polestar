-- The debug outputs of other commands as blocks of the routing report (place "debug", below the bug report's details),
-- so one copied report carries them all and nobody has to type each command:
--
--   [begin party]    /hophopquest party debug (Party.Debug): the prefix, what went out and came in, each member's guide
--   [begin perf]     /hophopquest perf report (Perf.ReportText), or one line that says the probe did not run
--   [begin login]    /hophopquest perf login (LoginTimes.Lines): what this login or /reload cost
--   [begin memory]   /hophopquest memory without its garbage collection: each loaded HopHopQuest folder's count.
--                    Only in the report the player opens: the client walks the heap to count.
--
-- Each reads the command's own lines: a change to a command shows here too. The whole report goes through RR.Scrub,
-- so a member's name in the party lines never leaves (rule of fork PR 327).

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport

-- Each line of `text` (lines joined by "\n") to `add`.
local function addText(add, text)
	for line in tostring(text):gmatch("[^\n]+") do add(line) end
end

RR.AddSection("party", function(add)
	local P = ns.Party
	if not (P and P.Debug) then return end
	for _, line in ipairs(P.Debug()) do add(line) end
end, "debug")

RR.AddSection("perf", function(add)
	local P = ns.Perf
	if not P then return end
	local text = P.ReportText()
	if not text then return add("Perf probe: not run this session (/hophopquest perf starts it)") end
	addText(add, text)
end, "debug")

RR.AddSection("login", function(add)
	local LT = ns.LoginTimes
	for _, line in ipairs(LT and LT.Lines() or {}) do add(line) end
end, "debug")

local function mb(kib) return ("%.2f MB"):format(kib / 1024) end

RR.AddSection("memory", function(add)
	local M = ns.Compat and ns.Compat.AddonMemory
	if not (M and M.Available() and M.Update()) then return end
	local names, counts = M.Own(), {}
	local total = M.Read(names, counts)
	add(("Memory: all of %s %s, garbage not collected (/hophopquest memory collects it first)"):format(ns.Brand.NAME, mb(total)))
	for i, name in ipairs(names) do
		if counts[i] > 0 then add(("  %s %s"):format(name, mb(counts[i]))) end
	end
end, "debug", { hand = true })
