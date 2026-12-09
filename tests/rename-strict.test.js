'use strict';
// The strict gate of the rename (docs/RENAME.md). No file content and no path in the tree names the old name unless the
// map protects it (tools/rename/map.json) or the file is skipped. A maintainer change that brings the old name in comes
// through the mirror branch, which the rename script already ran over. A hand-written line that names it fails here.
// To fix a failure: write the new name, or for a name that must stay add a protect pattern or a rename:keep marker.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { load } = require('../tools/lib/rename/rules');
const { checkTree } = require('../tools/lib/rename/plan');

test('no unprotected old name is left in any file or path of the tree', () => {
	const result = checkTree(path.join(__dirname, '..'), load());
	const files = result.files.slice(0, 20).map((f) => `${f.file}${f.line ? ':' + f.line : ''}`);
	assert.deepEqual({ files, paths: result.paths.slice(0, 20) }, { files: [], paths: [] },
		'run: node tools/rename/run.js check');
});
