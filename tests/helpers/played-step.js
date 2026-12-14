'use strict';
// Where a written step is played: the HopHopQuest Plus guide (Core/GuideOrderData.lua) can move it inside its run.
const fs = require('node:fs');
const path = require('node:path');

const DATA_FILE = path.join(__dirname, '..', '..', 'addon', 'HopHopQuest', 'Core', 'GuideOrderData.lua');

function playedStep(file, raw, race = 'Human') {
	const data = fs.readFileSync(DATA_FILE, 'utf8');
	const block = data.split('\n\t["').find(b => b.startsWith(`${file.replace(/\.guide$/, '')}"]`)) || '';
	for (const run of block.split('{ from = ').slice(1)) {
		const from = Number(run.match(/^\d+/)[0]);
		const order = (run.match(/order = \{([^}]*)\}/) || [, ''])[1].split(',').map(Number);
		if (!new RegExp(`"${race}"`).test(run.split('order =')[0])) continue;
		const at = order.indexOf(raw);
		if (at >= 0) return from + at;
	}
	return raw;
}

module.exports = { playedStep };
