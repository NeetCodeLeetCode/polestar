'use strict';
// The guides the scenario simulator showed faster with the overlay (sim-verdicts.json). The tool writes only these.

const fs = require('node:fs');
const path = require('node:path');

const FILE = path.join(__dirname, 'sim-verdicts.json');

// `result` of analyse() without the guides the simulator did not show faster. Changes `result`.
function shipped(result) {
	const { keep } = JSON.parse(fs.readFileSync(FILE, 'utf8'));
	for (const id of Object.keys(result)) if (!keep[id]) delete result[id];
	return result;
}

module.exports = { shipped, FILE };
