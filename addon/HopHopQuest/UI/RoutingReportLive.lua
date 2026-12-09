-- The routing report's Live order section (fork switch fork.liveOrder, My features > Routing and arrow): whether it is on,
-- what the last solve chose and why. The older "Step reorder" lines come after it; with Live order off those are the
-- ones that matter. What the solver cost is in "Planner cost" (UI/RoutingReportCost.lua). Read only; quest ids and step
-- numbers, never a name.
--
--   Live order switch: off (My features, Routing and arrow) · the older Step reorder is on
--   Live order switch: on · why: the guide's own order walks least · 8 goals in the window · the arrow leads to accept of quest 356 (step 1)
--   Live order best: 1 accept q356 (step 1) · 2 kill q356 (step 1) · 3 turnin q356 (step 1) · saves 4.2 s over the guide's order · 41 orders measured · 2 s ago

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local SEP = " \194\183 "
local SHOWN = 8 -- goals listed

local function goalText(kind, quest, step)
	return ("%s%s (%s)"):format(tostring(kind or "goal"), quest and (" q" .. quest) or "", step and RR.StepName(step) or "no step")
end

RR.AddSection("liveOrder", function(add)
	local E = ns.Engine
	local st = E and E.RoutingState and E.RoutingState()
	local r = st and st.reorder
	if not r then return end
	if not r.liveOrder then
		add("Live order switch: off (My features, Routing and arrow)" .. SEP .. "the older Step reorder is " .. F.onOff(r.olderOn))
		return
	end
	local head = { "Live order switch: on" }
	if r.why then head[#head + 1] = "why: " .. r.why end
	head[#head + 1] = ("%d goal%s in the window"):format(#(r.window or {}), #(r.window or {}) == 1 and "" or "s")
	head[#head + 1] = r.ledGoal and ("the arrow leads to " .. goalText(r.ledGoal.kind, r.ledGoal.quest, r.ledGoal.step)) or "the arrow follows the guide's own goal"
	add(table.concat(head, SEP))
	local last, win = r.last, r.window or {}
	if not last then
		add("Live order best: not solved yet")
		return
	end
	local list = {}
	for k = 1, math.min(last.n or 0, SHOWN) do
		local w = win[last.unit and last.unit[k] or 0]
		list[k] = ("%d %s"):format(k, w and goalText(w.kind, w.quest, w.step) or RR.StepName(last.order[k]))
	end
	local parts = { "Live order best: " .. table.concat(list, SEP) }
	if (last.n or 0) > SHOWN then parts[#parts + 1] = ("and %d more"):format(last.n - SHOWN) end
	parts[#parts + 1] = last.xp
		and ("an XP point waits %d s against the guide's %d s"):format(math.floor((last.cost or 0) * (last.per or 1) + 0.5), math.floor((last.base or 0) * (last.per or 1) + 0.5))
		or ("saves %s s over the guide's order"):format(F.fixed(last.saved))
	if last.evals then parts[#parts + 1] = ("%d orders measured"):format(last.evals) end
	parts[#parts + 1] = ("measured %d s ago"):format(last.ago)
	add(table.concat(parts, SEP))
end, "before")
