#!/usr/bin/env node
// The credits page lists nobody of data/credits.json's `exclude` list (the maintainer, and anyone who asked not to be
// listed). `forge release credits` leaves them out, but an upstream merge brings the maintainer's generated
// Core/Credits.lua, which knows nothing of the fork's list. One check for the test and for the play zip:
//
//   node tools/fork/credits-exclude.js <Credits.lua> <credits.json>
//
// It prints each listed name of the exclude list and exits 1 when it finds one.
'use strict';
const fs = require('fs');

// The names of `exclude` that the text of Core/Credits.lua lists, as a quoted string, whatever the case.
function listed(lua, exclude) {
	const shown = new Set([...lua.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => m[1].toLowerCase()));
	return exclude.filter((name) => shown.has(String(name).toLowerCase()));
}

module.exports = { listed };

if (require.main === module) {
	const [luaFile, jsonFile] = process.argv.slice(2);
	if (!luaFile || !jsonFile) {
		console.error('usage: credits-exclude.js <Credits.lua> <credits.json>');
		process.exit(2);
	}
	const found = listed(fs.readFileSync(luaFile, 'utf8'), JSON.parse(fs.readFileSync(jsonFile, 'utf8')).exclude || []);
	for (const name of found) console.error(`credits-exclude: Core/Credits.lua lists ${name}, a name of the exclude list in data/credits.json`);
	process.exit(found.length ? 1 : 0);
}
