-- The return-visit service: when the guide leaves an area and comes back to it later, would doing the later
-- work now save time? Two jobs, both pure (no game calls, no writes), so any planner can ask:
--   Find    the guide's own next steps, read for one leave and one return: which steps come back, from where
--           the guide goes away, and where it goes on afterwards (ctx, the caller's reader of the guide).
--   Saving  the seconds of the return trip against the seconds the same work costs on the spot, priced by
--           the caller's travel estimate (the addon's own route planner), so the hearth, flights and boats
--           count the same way for every caller.
-- The walking inside the returned steps is the same in both ways, so it leaves the sum.
local ADDON, ns = ...
local RV = {}
ns.ReturnVisit = RV

RV.RADIUS = 350 -- yards from here that still count as this area
RV.AHEAD = 60 -- steps of the guide read ahead
RV.MAX_RUN = 8 -- steps the returned run may hold
RV.SAVE_MIN = 90 -- seconds the return must cost more than the work now, for a candidate

local function yards(a, bc, bx, by)
	if not (a and a.c and bc) or a.c ~= bc then return math.huge end
	return ((a.wx - bx) ^ 2 + (a.wy - by) ^ 2) ^ 0.5
end

local function point(c, x, y)
	if not c then return nil end
	return { c = c, wx = x, wy = y }
end

-- The guide's next steps from `live` (included), read for the first leave of `here` ({ c, wx, wy }) and the
-- first return to it. ctx:
--   ctx.n            the number of steps
--   ctx.applies(i)   step i is on the route (it applies to the character and is not skipped)
--   ctx.entry(i), ctx.exit(i)   -> c, x, y: where step i is entered and left (nil: no place)
--   ctx.doable(i, taken)   every open goal of step i can be done from here now; `taken[quest]` holds the
--                          quests the returned steps before it take (and the caller's own quests). When not:
--                          false and why
-- -> nil and why (a line of words: the guide never leaves, never comes back, or a step of the run cannot be
-- done now), or {
--   from      where the guide's last step in this area is left (here, when it has none)
--   leave     where the guide's first step away is entered
--   away      where the guide's last step away is left
--   first, last   the returned run's first entry and last exit
--   after     where the guide goes on after the run
--   steps     the returned run's step numbers, in the guide's order
--   leaveStep the step that leaves }
function RV.Find(ctx, here, live, radius, ahead)
	radius, ahead = radius or RV.RADIUS, ahead or RV.AHEAD
	local from, leave, away, run, after = here, nil, nil, nil, nil
	local leaveStep, seen = nil, 0
	for i = live, ctx.n do
		if ctx.applies(i) then
			local ec, ex, ey = ctx.entry(i)
			if ec then
				seen = seen + 1
				if seen > ahead then break end
				local near = yards(here, ec, ex, ey) <= radius
				if not leave then
					if near then
						from = point(ctx.exit(i)) or from
					else
						leave, leaveStep = point(ec, ex, ey), i
						away = point(ctx.exit(i)) or leave
					end
				elseif not run then
					if near then
						run = { first = point(ec, ex, ey), steps = { i } }
						run.last = point(ctx.exit(i)) or run.first
					else
						away = point(ctx.exit(i)) or point(ec, ex, ey)
					end
				elseif near and #run.steps < RV.MAX_RUN then
					run.steps[#run.steps + 1] = i
					run.last = point(ctx.exit(i)) or run.last
				else
					after = point(ec, ex, ey)
					break
				end
			end
		end
	end
	if not leave then return nil, "the guide stays in this area" end
	if not run then return nil, "the guide does not come back to this area" end
	if not after then return nil, "the guide ends with the run" end
	-- A run the player cannot do from here now brings nothing: the trip back stays.
	local taken = {}
	for _, i in ipairs(run.steps) do
		local ok, why = ctx.doable(i, taken)
		if not ok then return nil, ("step %d: %s"):format(i, why or "cannot be done now") end
	end
	return {
		from = from, leave = leave, away = away, first = run.first, last = run.last,
		after = after, steps = run.steps, leaveStep = leaveStep,
	}
end

-- The seconds a candidate saves when its run is done now: the trip back (to the run and on from it, less
-- the way the guide takes from where it was away to where it goes on) against the detour now (from where
-- the guide's last step here is left, through the run, to where the guide leaves). `seconds(from, to)` is the
-- caller's travel estimate, nil when it cannot tell. -> saving, later, now | nil
function RV.Saving(cand, seconds)
	local back = seconds(cand.away, cand.first)
	local out = seconds(cand.last, cand.after)
	local direct = seconds(cand.away, cand.after)
	local into = seconds(cand.from, cand.first)
	local onward = seconds(cand.last, cand.leave)
	local plain = seconds(cand.from, cand.leave)
	if not (back and out and direct and into and onward and plain) then return nil end
	local later = back + out - direct
	local now = into + onward - plain
	return later - now, later, now
end
