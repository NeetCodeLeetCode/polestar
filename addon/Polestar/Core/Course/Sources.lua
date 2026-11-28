-- The Course's sources of offers: a module that knows of work the route could take lists it here instead of
-- writing the arrow. Nothing reads the offers yet (the head is built in a later step); this is the registry and the
-- shape, so a feature can be written against it now.
--
--   Course.AddSource{ id, switch, collect } -> source
--       id       a short name, for the routing report
--       switch   optional: a Fork switch id; the source runs only while it reads on
--       collect  function(snapshot, index, out): appends offers to `out`
--   Course.Sources() -> { source, ... }
--   Course.Collect(snapshot, index) -> { offer, ... }   every offer of every source that is on
--
-- An offer is a plain table:
--   id        a guide offer: "g:<step key>:<goal index>"; work the guide does not hold: "q:<quest>:<role>"
--             (role: accept, work or turnin)
--   source    the id of the source that listed it
--   kind      "guide" | "log" | "passed" | "corridor" | "followup" | "service" | "standing"
--   goals     { { step = n, goal = g } ... } for guide goals, or { { quest = q, role = r } ... }
--   map, x, y, f   the place the arrow leads to
--   value     what the work pays, in percent of a level (nil: the scorer finds it)
--   work      seconds of work at the place (the Own.orderWork model); 0 for guide work the route does anyway
--   needs     { offer id, ... } offers that must be done before this one
--   wall      why the order cannot move it (Index.Wall), or nil
-- A source that errors is skipped and named in the log of the error, never in the report.

local ADDON, ns = ...
local Course = ns.Course
local ipairs, pcall, type = ipairs, pcall, type

local sources = {}

function Course.AddSource(spec)
	if type(spec) ~= "table" or type(spec.id) ~= "string" or type(spec.collect) ~= "function" then return nil end
	for i, s in ipairs(sources) do
		if s.id == spec.id then
			sources[i] = spec
			return spec
		end
	end
	sources[#sources + 1] = spec
	return spec
end

function Course.Sources()
	local out = {}
	for i, s in ipairs(sources) do out[i] = s end
	return out
end

function Course.Collect(snapshot, index)
	local out = {}
	for _, s in ipairs(sources) do
		if not s.switch or not ns.Fork or ns.Fork.On(s.switch) then
			local ok = pcall(s.collect, snapshot, index, out)
			if ok then
				for _, offer in ipairs(out) do offer.source = offer.source or s.id end
			end
		end
	end
	-- The routing report shows what each source listed.
	if #out > 0 then
		local seen = {}
		for i, offer in ipairs(out) do
			seen[i] = { source = offer.source, id = offer.id, xp = offer.value, work = offer.work, verdict = "offered" }
		end
		Course.Note("course", ("%d offers from %d sources"):format(#out, #sources), { offers = seen }, "offered")
	end
	return out
end
