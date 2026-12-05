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

const MOVERS = 'CloseTab|SelectTab|SetGuide|OpenTab|MoveTab|Goto|Skip|Unskip|Recalibrate|SyncPlacement|UndoPlacement|RedoPlacement|ReopenClosedTab|ChooseRoute';
// Only a line that ends with the call is a tail call: `return E.Skip() and true or nil` is an expression, which keeps the frame.
const TAIL = new RegExp(`\\breturn\\s+(?:ns\\.)?(?:E|Engine)\\.(?:${MOVERS})\\(.*\\)\\s*(?:--.*)?$`);

function luaFiles(dir) {
	return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? luaFiles(path.join(dir, e.name)) : e.name.endsWith('.lua') ? [path.join(dir, e.name)] : []));
}

test('no UI handler tail-calls an Engine mover, so the report reads its click', () => {
	const found = [];
	for (const file of luaFiles(path.join(ROOT, 'addon', 'Polestar', 'UI'))) {
		fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
			if (TAIL.test(line) && !/^\s*--/.test(line)) found.push(`${path.relative(ROOT, file)}:${i + 1}`);
		});
	}
	assert.deepEqual(found, []);
});
