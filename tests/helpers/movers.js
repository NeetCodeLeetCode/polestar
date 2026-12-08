'use strict';
// The list of hand actions of the plan, read from addon/HopHopQuest/Core/GuideLog.lua (GuideLog.MOVERS): one list for every test
// that has to know which Engine functions a player can reach by hand.
const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('../../tools/lib/paths');

function movers() {
	const src = fs.readFileSync(path.join(ROOT, 'addon', 'HopHopQuest', 'Core', 'GuideLog.lua'), 'utf8');
	const block = src.match(/GL\.MOVERS = \{([\s\S]*?)\n\}/);
	if (!block) throw new Error('GuideLog.MOVERS not found');
	return [...block[1].matchAll(/\{\s*name = "(\w+)",\s*kind = "(\w+)"/g)].map((m) => ({ name: m[1], kind: m[2] }));
}

const moverNames = () => movers().map((m) => m.name);

module.exports = { movers, moverNames };
