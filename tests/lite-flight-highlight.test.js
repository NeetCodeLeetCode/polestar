'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(script) {
	return runAddon({
		stubs: ['stub_qol.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/Compat.lua', 'Theme/Theme.xml', 'QoL/QoL.xml'] }],
		login: true,
		script: `
			local q, F = stub.qol, HopHopQuest.QoL.Flight
			local nodes = { "Stormwind, Elwynn", "Lakeshire, Redridge", "Sentinel Hill, Westfall" }
			q.nav.route = { { kind = "fly", to = { name = nodes[3] } } }
			q.nav.ci = 1
			local function marked()
				for i = 1, #nodes do
					for _, child in ipairs(_G["TaxiButton" .. i].children) do
						if child.Label and child:IsShown() then return i end
					end
				end
				return false
			end
			local function calls(name)
				local n = 0
				for _, c in ipairs(q.calls) do if c[1] == name then n = n + 1 end end
				return n
			end
			${script}`,
	}).emitted[0];
}

test('Lite Mode highlights the route destination on the flight map', () => {
	const out = run(`
		HopHopQuest.SetLiteMode(true)
		q.openTaxi(nodes)
		F.Highlight()
		emit({ node = F.node, drawn = marked(), destination = F.destination, flights = calls("TakeTaxiNode") })`);
	assert.deepEqual(out, { node: 3, drawn: 3, destination: 'Sentinel Hill, Westfall', flights: 0 });
});

test('the Lite Mode flight marker updates when the route changes', () => {
	const out = run(`
		HopHopQuest.SetLiteMode(true)
		q.openTaxi(nodes)
		local before = marked()
		q.nav.route = { { kind = "fly", to = { name = nodes[2] } } }
		HopHopQuest.Fire("ROUTE_CHANGED")
		emit({ before = before, node = F.node, drawn = marked(), flights = calls("TakeTaxiNode") })`);
	assert.deepEqual(out, { before: 3, node: 2, drawn: 2, flights: 0 });
});

test('Lite Mode respects a disabled highlight setting and restores the marker when enabled', () => {
	const out = run(`
		HopHopQuest.SetLiteMode(true)
		HopHopQuest.Set("qol.flightHighlight", false)
		q.openTaxi(nodes)
		local off = { node = F.node or false, drawn = marked() }
		HopHopQuest.Set("qol.flightHighlight", true)
		F.Highlight()
		emit({ off = off, on = { node = F.node, drawn = marked() } })`);
	assert.deepEqual(out, { off: { node: false, drawn: false }, on: { node: 3, drawn: 3 } });
});

test('Lite Mode keeps flight automation and gossip skipping disabled even when their settings are on', () => {
	const out = run(`
		for _, key in ipairs({ "flightAutoOpen", "flightAutoTake", "skipGossip", "stepGossip" }) do
			HopHopQuest.Set("qol." .. key, true)
		end
		HopHopQuest.SetLiteMode(true)
		q.step({ { t = "fly", location = "Sentinel Hill" } })
		q.money = 100000
		q.calls = {}
		q.openGossip(3615, { options = { { gossipOptionID = 77, name = "Show me where I can fly.", icon = 132057 } } })
		q.openTaxi(nodes)
		local gates = {}
		for _, key in ipairs({ "flightAutoOpen", "flightAutoTake", "skipGossip", "stepGossip" }) do gates[key] = HopHopQuest.QoL.On(key) end
		emit({ gates = gates, gossip = calls("SelectOption"), flights = calls("TakeTaxiNode"), drawn = marked() })`);
	assert.deepEqual(out.gates, { flightAutoOpen: false, flightAutoTake: false, skipGossip: false, stepGossip: false });
	assert.equal(out.gossip, 0);
	assert.equal(out.flights, 0);
	assert.equal(out.drawn, 3);
});

test('mode changes preserve highlight and automation preferences', () => {
	const out = run(`
		HopHopQuest.Set("qol.flightAutoTake", true)
		HopHopQuest.Set("qol.flightHighlight", false)
		HopHopQuest.SetLiteMode(true)
		local lite = { highlight = HopHopQuest.QoL.On("flightHighlight"), auto = HopHopQuest.QoL.On("flightAutoTake") }
		HopHopQuest.SetLiteMode(false)
		emit({ lite = lite, full = { highlight = HopHopQuest.QoL.On("flightHighlight"), auto = HopHopQuest.QoL.On("flightAutoTake") } })`);
	assert.deepEqual(out, { lite: { highlight: false, auto: false }, full: { highlight: false, auto: true } });
});
