'use strict';
// The local reference data (data/forever) that some tests read. A fresh clone
// (CI) has none, so those tests skip with the one message needs() gives.

const fs = require('node:fs');
const path = require('node:path');

const DATA = path.join(__dirname, '..', '..', 'data', 'forever');

// needs('quests.json', ...) -> false when data/forever holds every file, else
// the skip reason naming the missing ones.
function needs(...files) {
	const missing = files.filter((f) => !fs.existsSync(path.join(DATA, f)));
	return missing.length ? `reference data not built: data/forever has no ${missing.join(', ')} (forge data build)` : false;
}

// The parsed data/forever file, or {} when it is not built: a test file that reads
// it while it loads still loads, and its tests skip with needs().
function readData(file) {
	return needs(file) ? {} : JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf8'));
}

module.exports = { DATA, needs, readData };
