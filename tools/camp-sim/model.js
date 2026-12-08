'use strict';
// The camp model's numbers, read from addon/HopHopQuest/Core/Course/CampModel.lua: the addon and the level sim price kills with the same file, so
// the two sims share one respawn time, one share of camps taken by others and one camp size (cluster yards).
const fs = require('node:fs');
const path = require('node:path');

const FILE = path.join(__dirname, '..', '..', 'addon', 'HopHopQuest', 'Core', 'Course', 'CampModel.lua');

function read(file = FILE) {
	const text = fs.readFileSync(file, 'utf8');
	const block = text.match(/local CampModel = \{([^}]*)\}/);
	if (!block) throw new Error(`${file}: no local CampModel = { ... } table`);
	const out = {};
	for (const m of block[1].matchAll(/^\s*(\w+)\s*=\s*([\d.]+)\s*,/gm)) out[m[1]] = Number(m[2]);
	for (const k of ['respawn', 'contention', 'cluster']) if (!(out[k] >= 0)) throw new Error(`${file}: CampModel.${k} is missing`);
	return out;
}

const MODEL = read();
// The respawn times the camp sim plays: the model's, and 40 percent shorter and longer.
const RESPAWNS = [0.6, 1, 1.4].map((f) => Math.round(MODEL.respawn * f));
module.exports = { MODEL, RESPAWNS, read };
