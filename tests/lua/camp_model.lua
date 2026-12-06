-- The camp model: how fast a camp of a given size gives kills. One model for both sims.
--   The level sim (tests/lua/arrow_player.lua) prices a goal's kills with CAMP_MODEL.seconds.
--   The camp sim (tools/camp-sim/model.js) reads the numbers of CAMP_MODEL as its defaults and plays each mob.
--   tools/camp-sim/model-check.js holds the two against each other and fits `spacing`.
-- The numbers stay plain `key = number,` lines: tools/camp-sim/model.js parses them.
CAMP_MODEL = {
	respawn = 300, -- seconds until a killed mob spawns again
	contention = 0.3, -- share of a camp's mobs that are dead (other players) when the player comes (camp sim)
	cluster = 150, -- yards from the player in which spawns count as one camp (the camp sim's sight)
	spacing = 660, -- yards walked for one kill in a camp of 1 spawn; the walk falls with the square root of the spawns
	typical = 12, -- spawns of the median camp: the level sim's own kill price holds there and in larger camps
}

-- The spawns of a camp: the sum of `n` of the goal's spots whose edge is within `cluster` yards of the player.
-- `spots` holds { wx, wy, r, n } in world yards. Alternative spots count too: their mobs are real.
function CAMP_MODEL.size(spots, x, y)
	local n = 0
	for _, s in ipairs(spots) do
		local d = ((s.wx - x) ^ 2 + (s.wy - y) ^ 2) ^ 0.5
		if d - (s.r or 0) <= CAMP_MODEL.cluster then n = n + (s.n or 1) end
	end
	return n
end

-- Yards walked for one kill in a camp of `n` spawns, above the walk of a typical camp (0 in a typical or larger camp).
function CAMP_MODEL.extraYards(n)
	local m = CAMP_MODEL
	return math.max(0, m.spacing * (1 / math.sqrt(math.max(1, n)) - 1 / math.sqrt(m.typical)))
end

-- Seconds for `k` kills at a camp of `n` spawns, of which `recent` died to the player in the last respawn time.
-- `each` is one kill with the walk of a typical camp; `perYard` the seconds of one yard on foot. The mobs killed
-- in the last respawn time are not back, so the camp counts that many spawns fewer. A camp of unknown size (n of 0)
-- costs `each` a kill.
function CAMP_MODEL.seconds(k, n, recent, each, perYard)
	if not n or n <= 0 then return k * each end
	return k * (each + CAMP_MODEL.extraYards(n - (recent or 0)) * perYard)
end
