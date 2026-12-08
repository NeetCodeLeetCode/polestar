'use strict';
// The Course is the one door for the fork's planned moves of the arrow and of the step on screen (docs/COURSE.md,
// addon/HopHopQuest/Core/Course/Course.lua). This test lists every place of the addon that writes the Engine's `aim` or
// `pin` or a copy of it (`st.pin`, `pins[..]`), calls Own.view, or sets the arrow's target with Nav.SetTarget, Nav.Hold or Nav.HoldNothing, by file and
// function, and compares the list with tests/fixtures/course/writers.json. A write in a new place, or one more write
// in a place, fails the test. If your change plans a move (a module that picks where the arrow or the step goes),
// call Own.move or Course.Move instead of writing. If the write is the player's own word, or the maintainer's code,
// run the test with COURSE_WRITERS_UPDATE=1 and commit the new list.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..');
const ADDON = path.join(ROOT, 'addon');
const FIXTURE = path.join(__dirname, 'fixtures', 'course', 'writers.json');
// The addons that hold the arrow's and the guide's code. The data packs, the maps and the arcade hold none.
const FOLDERS = ['HopHopQuest', 'HopHopQuest_Nav', 'HopHopQuest_FreeMode', 'HopHopQuest_Options'];

function luaFiles(dir) {
	const out = [];
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) {
			if (e.name === 'Media' || e.name === 'Nav' && dir.endsWith('HopHopQuest_Nav')) continue;
			out.push(...luaFiles(p));
		} else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// A line without its comment and its strings.
function code(line) {
	return line.replace(/"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g, '""').replace(/--.*$/, '');
}

const ASSIGN = (name) => new RegExp(`(^|[\\s;(])${name}(\\s*,\\s*[\\w.\\[\\]]+)*\\s*=(?!=)`);
const WRITES = [
	{ kind: 'aim', only: 'Engine.lua', re: ASSIGN('aim') },
	{ kind: 'pin', only: 'Engine.lua', re: ASSIGN('pin') },
	// The copies of the step on screen that are not the Engine's `pin` upvalue: the reorder's record and a tab's saved copy
	// (`st.pin = `, `t.pin = `, `pins[guide] = `). The Desolace flip-flop (2026-12-05) was two of them drifting apart.
	{ kind: 'pinCopy', only: 'Engine.lua', re: /(?:\b(?:st|t)\.pin|\bs\.pins\[[^\]]*\]|\bpins\[guide\.id\])(?:\s*,\s*[\w.\[\]]+)*\s*=(?!=)/ },
	{ kind: 'view', re: /\bOwn\.view\(/ },
	{ kind: 'override', re: /\bNav\.(SetTarget|Hold|HoldNothing)\(/ },
];

function scan() {
	const found = {};
	for (const folder of FOLDERS) {
		const dir = path.join(ADDON, folder);
		if (!fs.existsSync(dir)) continue;
		for (const file of luaFiles(dir)) {
			const rel = path.relative(ADDON, file).replace(/\\/g, '/');
			let fn = '(file)';
			for (const raw of fs.readFileSync(file, 'utf8').split('\n')) {
				const m = /^(?:local\s+)?function\s+([\w.:]+)/.exec(raw) || /^(?:local\s+)?([\w.]+)\s*=\s*function/.exec(raw);
				if (m) {
					fn = m[1];
					if (/^function\s/.test(raw) && /\b(Nav\.(SetTarget|Hold|HoldNothing)|Own\.view)\b/.test(m[1])) continue;
				}
				const line = code(raw);
				for (const w of WRITES) {
					if (w.only && !rel.endsWith(w.only)) continue;
					if (/^\s*local\s/.test(line) && w.kind !== 'view' && w.kind !== 'override' && w.kind !== 'pinCopy') continue;
					if (w.re.test(line)) {
						const key = `${rel}::${fn}::${w.kind}`;
						found[key] = (found[key] || 0) + 1;
					}
				}
			}
		}
	}
	return Object.fromEntries(Object.keys(found).sort().map((k) => [k, found[k]]));
}

test('no planned write of the arrow or the step outside the places the Course knows', () => {
	const now = scan();
	if (process.env.COURSE_WRITERS_UPDATE) {
		fs.writeFileSync(FIXTURE, JSON.stringify(now, null, '\t') + '\n');
		return;
	}
	const known = JSON.parse(fs.readFileSync(FIXTURE, 'utf8'));
	const added = Object.keys(now).filter((k) => (now[k] || 0) > (known[k] || 0));
	assert.deepEqual(
		added.map((k) => `${k} (${known[k] || 0} -> ${now[k]})`),
		[],
		'a new write of the arrow or the step. A planned move goes through Own.move or Course.Move (docs/COURSE.md). ' +
			'If the write is the player\'s word or the maintainer\'s code, run the test with COURSE_WRITERS_UPDATE=1 and commit tests/fixtures/course/writers.json.'
	);
});

test('the list of writers holds no place that is gone', () => {
	const now = scan();
	const known = JSON.parse(fs.readFileSync(FIXTURE, 'utf8'));
	const gone = Object.keys(known).filter((k) => !(k in now) || now[k] < known[k]);
	assert.deepEqual(gone, [], 'a writer was removed or moved: run the test with COURSE_WRITERS_UPDATE=1 and commit the shorter list');
});

// A second `function Own.<name>` in Engine.lua silently replaces the first one: the later definition wins for every
// caller, the older callers included. A new helper must have a name of its own.
test('Engine.lua defines each Own function once', () => {
	const src = fs.readFileSync(path.join(ADDON, 'HopHopQuest', 'Core', 'Engine.lua'), 'utf8');
	const seen = new Map();
	const twice = [];
	for (const m of src.matchAll(/^function (Own[.:][A-Za-z0-9_.:]+)\s*\(/gm)) {
		if (seen.has(m[1])) twice.push(m[1]);
		seen.set(m[1], true);
	}
	assert.deepEqual(twice, []);
});
