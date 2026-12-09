'use strict';
// Names the rename must leave alone because they belong to the game world or to files outside the addon:
// the founder's game character, the credits exclude list, path dependencies of every Cargo project, and the old
// title line of saved routing reports. This test keeps the old name on purpose.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const cp = require('node:child_process');
const { reportLines, parseReport } = require('../tools/lib/routing-report.js');

const ROOT = path.join(__dirname, '..');
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8');
const OLD = 'Pole' + 'star';

test('the founder alert looks for the character the game knows', () => {
	assert.match(read('addon/HopHopQuest/Rares/Rares.lua'), new RegExp(`^Rares\\.FOUNDER = "Fitz ${OLD}"$`, 'm'));
});

test('the credits exclude list names the same character as the game does', () => {
	const credits = JSON.parse(read('data/credits.json'));
	assert.ok(credits.exclude.includes(`Fitz | ${OLD}`), 'the excluded contributor name');
});

test('every path dependency of every Cargo project exists', () => {
	const manifests = cp.execSync('git ls-files "*Cargo.toml"', { cwd: ROOT }).toString().split('\n').filter(Boolean);
	assert.ok(manifests.length > 10, 'the manifests are listed');
	const missing = [];
	for (const m of manifests) {
		const dir = path.dirname(path.join(ROOT, m));
		for (const hit of read(m).matchAll(/path\s*=\s*"([^"]+)"/g)) {
			if (hit[1].endsWith('.rs')) continue; // a target's source file, not a dependency
			if (!fs.existsSync(path.join(dir, hit[1], 'Cargo.toml'))) missing.push(`${m}: ${hit[1]}`);
		}
	}
	assert.deepEqual(missing, []);
});

test('a report saved under the old name is cut out of a pasted message and parsed', () => {
	const body = [`${OLD} routing report`, `${OLD} 0.4.4.2 dev · client 1.60.1 (71139) · en`, 'Log:', '> nothing'];
	const lines = reportLines(['A player wrote this:', 'line two', ...body, '', 'thanks'].join('\n'));
	assert.equal(lines[0], body[0]);
	assert.equal(parseReport(body.join('\n')).build.version, '0.4.4.2 dev');
});
