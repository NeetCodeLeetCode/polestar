'use strict';
// The routing report tells the player's clicks from the addon's own moves by the UI frame on the stack (Core/GuideLog.lua,
// Nav/ArrowLog.lua). A handler that ends in `return Engine.Mover(...)` makes a tail call, which drops the handler's frame, so
// the click read as "the addon on its own" (the report of 2026-12-05: a tab closed by a middle click). A handler in a UI file
// calls a mover and returns on its own line.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('../tools/lib/paths');

const { moverNames } = require('./helpers/movers');

// The hand actions of the plan (GuideLog.MOVERS) and the tab and guide movers the guide log reads as guide changes.
const TAB_MOVERS = ['CloseTab', 'SelectTab', 'SetGuide', 'OpenTab', 'MoveTab', 'ReopenClosedTab'];
const MOVERS = [...new Set([...moverNames(), ...TAB_MOVERS])].join('|');
const TAIL = new RegExp(`\\breturn\\s+(?:ns\\.)?(?:E|Engine)\\.(?:${MOVERS})\\(`);

// `return E.Skip() and true or nil` is no tail call: the handler's frame stays while the mover runs. A tail call is a return
// whose value is the call itself, so the line (without a trailing comment) ends at the call's closing parenthesis.
function isTailCall(line) {
	return /\)\s*;?\s*(end\s*)?(--.*)?$/.test(line);
}

function luaFiles(dir) {
	return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? luaFiles(path.join(dir, e.name)) : e.name.endsWith('.lua') ? [path.join(dir, e.name)] : []));
}

test('no UI handler tail-calls an Engine mover, so the report reads its click', () => {
	const found = [];
	for (const file of luaFiles(path.join(ROOT, 'addon', 'HopHopQuest', 'UI'))) {
		fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
			if (TAIL.test(line) && isTailCall(line) && !/^\s*--/.test(line)) found.push(`${path.relative(ROOT, file)}:${i + 1}`);
		});
	}
	assert.deepEqual(found, []);
});
