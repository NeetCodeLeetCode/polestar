'use strict';
// The Course's solver (addon/HopHopQuest/Core/Course/Solve.lua): the order of the next units of work for the live order.
// Real Core manifest, stub world. A random world is built in Lua with a fixed generator, so a failure is a repro.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { schema = 1, settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `local S = HopHopQuest.Course.Solve
stub.login()
-- A tiny deterministic generator (the same on every Lua).
local seed = 12345
local function rnd(a, b)
	seed = (seed * 1103515245 + 12345) % 2147483648
	return a + floor((seed / 2147483648) * (b - a + 1))
end
function floor(x) return x - x % 1 end
-- Fill the solver with n units: places on a 2000 yard square, XP on some, work on some, and quests: each unit may
-- need an earlier one (a chain).
local function fill(n, chain)
	for i = 1, S.MAX do S.need[i] = nil end
	for i = 1, n do
		local x, y = rnd(0, 2000), rnd(0, 2000)
		S.ex[i], S.ey[i], S.ox[i], S.oy[i] = x, y, x, y
		S.xp[i] = rnd(0, 3) == 0 and 0 or rnd(1, 9)
		S.work[i] = rnd(0, 40)
		S.delta[i] = 0
		if chain and i > 1 and rnd(0, 2) == 0 then
			S.need[i] = { [rnd(1, i - 1)] = true }
		end
	end
	S.per, S.room, S.held = 1 / 7, nil, nil
end
-- Every valid order of 1..n (a permutation that keeps each unit after the ones it needs).
local function perms(n)
	local out, cur, used = {}, {}, {}
	local function go(k)
		if k > n then
			local copy = {}
			for i = 1, n do copy[i] = cur[i] end
			out[#out + 1] = copy
			return
		end
		for i = 1, n do
			if not used[i] then
				local ok = true
				for j, need in pairs(S.need[i] or {}) do
					if need and not used[j] then ok = false end
				end
				if ok then
					used[i], cur[k] = true, i
					go(k + 1)
					used[i] = false
				end
			end
		end
	end
	go(1)
	return out
end
${script}`,
	}).emitted;
}

test('with at most 7 units the search finds an order within 2 percent of the best of all orders', () => {
	const [out] = run(`
		local trials, within, never = 40, 0, 0
		local gap = 0
		for t = 1, trials do
			local n = rnd(4, 7)
			fill(n, true)
			S.Best(n, 0, 0)
			local mine = S.Score(S.order, n, 0, 0)
			local ident = {}
			for i = 1, n do ident[i] = i end
			local own = S.Score(ident, n, 0, 0)
			local best = math.huge
			for _, p in ipairs(perms(n)) do
				local s = S.Score(p, n, 0, 0)
				if s and s < best then best = s end
			end
			if mine <= own + 1e-9 then never = never + 1 end
			if mine <= best * 1.02 + 1e-9 then within = within + 1 end
			if mine > best then gap = gap + (mine - best) / best end
		end
		emit({ trials = trials, never = never, within = within, gap = gap / trials })`);
	assert.equal(out.never, out.trials, 'never worse than the guide order');
	assert.ok(out.within >= out.trials * 0.8, `within 2 percent in ${out.within} of ${out.trials}`);
	assert.ok(out.gap < 0.02, `mean gap ${out.gap}`);
});

test('it takes no longer in all than the guide order and keeps the log under its room', () => {
	const [out] = run(`
		local longer, over, trials = 0, 0, 40
		for t = 1, trials do
			local n = rnd(6, 12)
			fill(n, true)
			-- accepts and hand-ins: unit i with a need is an accept (+1) of the unit it needs, which is a hand-in (-1)
			for i = 1, n do S.delta[i] = (rnd(0, 1) == 0) and 1 or -1 end
			S.room = 3
			S.Best(n, 100, 100)
			local ident, total = {}, function(list)
				local t, last = 0, nil
				for k = 1, n do
					local i = list[k]
					t = t + (last and math.sqrt((S.ox[last] - S.ex[i]) ^ 2 + (S.oy[last] - S.ey[i]) ^ 2) or math.sqrt((100 - S.ex[i]) ^ 2 + (100 - S.ey[i]) ^ 2)) * S.per + S.work[i]
					last = i
				end
				return t
			end
			for i = 1, n do ident[i] = i end
			if total(S.order) > total(ident) + 1e-6 then longer = longer + 1 end
			-- When the guide's own order already breaks the room, the solver leaves it as it is.
			local function fits(list)
				local log = 0
				for k = 1, n do
					log = log + S.delta[list[k]]
					if log > S.room then return false end
				end
				return true
			end
			if fits(ident) and not fits(S.order) then over = over + 1 end
		end
		emit({ longer = longer, over = over })`);
	assert.equal(out.longer, 0);
	assert.equal(out.over, 0);
});

test('with no XP the score is the time of the order, and held says the best order that starts with a unit', () => {
	const [out] = run(`
		fill(6, false)
		for i = 1, 6 do S.xp[i] = 0 end
		S.Best(6, 0, 0)
		local walk = S.mode
		fill(6, false)
		S.held = 4
		S.Best(6, 0, 0)
		emit({ walk = walk, mode = S.mode, first = S.first[4], cost = S.cost, base = S.base })`);
	assert.equal(out.walk, 'walk');
	assert.ok(out.first == null || out.first >= out.cost - 1e-9, 'an order that starts with unit 4 scores no better than the best');
});

test('twelve units solve fast enough to run in a poll', () => {
	const [out] = run(`
		fill(S.MAX, true)
		local t0 = os.clock()
		for i = 1, 5 do S.Best(S.MAX, 0, 0) end
		emit({ ms = (os.clock() - t0) / 5 * 1000, evals = S.evals })`);
	assert.ok(out.ms < 60, `${out.ms} ms for ${out.evals} orders`);
});

test('a cached answer keeps the score of the order that starts with the held unit', () => {
	const [out] = run(`
		fill(8, false)
		S.held, S.stamp, S.now = 3, 'a', 100
		S.Best(8, 0, 0)
		local first = S.first[3]
		S.now = 101
		S.Best(8, 5, 5)
		emit({ first = first, again = S.first[3], evals = S.evals })`);
	assert.ok(out.first != null, 'the first solve scores an order that starts with unit 3');
	assert.equal(out.evals, 0, 'the second call answered from the last solve');
	assert.equal(out.again, out.first, 'and left the held unit\'s score as it was');
});
