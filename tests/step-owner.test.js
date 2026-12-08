'use strict';
// The step on screen is one fact kept in two places: the view (the upvalue `pin` of Core/Engine.lua) and the reorder's record
// of the step it shows (Own.orderOf().pin, with its plan, walk and goal). A clear of one that forgot the other left the reorder
// believing it still showed a step, so it never took it again (the routing reports of 2026-12-05, Desolace, and the live step
// reaching the shown step). Every clear of the record goes through Own.orderForget; the view is cleared only where the record
// is settled with it (Own.view, Own.resetView, the evaluation's own clears and the guide changes, which have their own record).
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('../tools/lib/paths');

const src = fs.readFileSync(path.join(ROOT, 'addon', 'HopHopQuest', 'Core', 'Engine.lua'), 'utf8');
const lines = src.split('\n');
const where = (re) => lines.flatMap((l, i) => (re.test(l) && !/^\s*--/.test(l) ? [i + 1] : []));

test('the reorder record is cleared in one place', () => {
	// `<state>.pin, <state>.plan, ... = nil` is the shape of a record clear written out by hand.
	const hand = where(/\b\w+\.pin,\s*\w+\.plan\b.*=\s*nil/);
	assert.equal(hand.length, 1, `hand-written record clears at lines ${hand.join(', ')}: call Own.orderForget`);
	assert.match(lines[hand[0] - 2], /function Own\.orderForget/);
});

test('the view is cleared only where its record is settled', () => {
	// Own.view and Own.resetView clear it with the record; the other writers are a guide change (a fresh record per guide).
	const clears = where(/\bpin,\s*pinDone\s*=\s*nil,\s*nil\s*$/);
	assert.equal(clears.length, 2, `view clears at lines ${clears.join(', ')}: use Own.view(nil) or Own.resetView`);
	const nils = where(/^\s*pin = nil\b/);
	assert.equal(nils.length, 1, `bare pin = nil at lines ${nils.join(', ')}: forget the record with it`);
	assert.match(lines.slice(nils[0] - 6, nils[0]).join('\n'), /Own\.orderForget\(own\)/);
});
