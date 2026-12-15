'use strict';
// The rename script (tools/commands/rename.js, tools/lib/rename/, tools/rename/map.json): what it changes, what it leaves,
// that a second run changes nothing, and that `check` finds a name that is left. The fixture trees are built in a temp folder.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const rules = require('../tools/lib/rename/rules');
const { buildPlan, applyPlan, checkTree } = require('../tools/lib/rename/plan');
const command = require('../tools/commands/rename');

const loaded = rules.load();

function tree(files) {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-'));
	for (const [rel, content] of Object.entries(files)) {
		const abs = path.join(root, rel);
		fs.mkdirSync(path.dirname(abs), { recursive: true });
		fs.writeFileSync(abs, content);
	}
	return root;
}

const read = (root, rel) => fs.readFileSync(path.join(root, rel), 'latin1');
const quiet = (fn) => {
	const log = console.log;
	const err = console.error;
	console.log = () => {};
	console.error = () => {};
	try {
		return fn();
	} finally {
		console.log = log;
		console.error = err;
	}
};

test('the map: no new name holds an old name, so a second run cannot change anything', () => {
	for (const c of loaded.cases) {
		for (const other of loaded.cases) assert.ok(!c.to.toLowerCase().includes(other.from.toLowerCase()), `${c.to} holds ${other.from}`);
	}
});

test('case map: each of the three casings maps to its own casing', () => {
	const r = rules.transformText(loaded, 'Polestar polestar POLESTAR', 'a.txt');
	assert.equal(r.text, 'HopHopQuest hophopquest HOPHOPQUEST');
	assert.equal(r.changed, 3);
});

test('protected names stay, and their neighbours change', () => {
	const text = [
		'see https://github.com/fitzforge/polestar/issues and Polestar',
		'https://data.polestar.guide/x and polestar',
		'join discord.gg/polestar',
		'runs-on: [self-hosted, polestar-gates]',
		'Polestar Client and Polestar Forge, Polestar-Client, the Polestar folder, on Polestar\'s Discord',
		'Polestar-0.2.0.zip and Polestar.Client_0.1.5_amd64.deb',
		'Polestar_Nav and the Polestar folder name PolestarDB',
		'Tracked as polestar#6 and Polestar #6',
		'Copyright (c) 2026 The Polestar authors, and Polestar',
	].join('\n');
	const out = rules.transformText(loaded, text, 'a.md').text.split('\n');
	assert.equal(out[0], 'see https://github.com/fitzforge/polestar/issues and HopHopQuest');
	assert.equal(out[1], 'https://data.polestar.guide/x and hophopquest');
	assert.equal(out[2], 'join discord.gg/polestar');
	assert.equal(out[3], 'runs-on: [self-hosted, polestar-gates]');
	assert.equal(out[4], 'Polestar Client and Polestar Forge, Polestar-Client, the HopHopQuest folder, on Polestar\'s Discord');
	assert.equal(out[5], 'Polestar-0.2.0.zip and Polestar.Client_0.1.5_amd64.deb');
	assert.equal(out[6], 'HopHopQuest_Nav and the HopHopQuest folder name HopHopQuestDB');
	assert.equal(out[7], 'Tracked as polestar#6 and HopHopQuest #6');
	assert.equal(out[8], 'Copyright (c) 2026 The Polestar authors, and HopHopQuest');
});

test('protected names also stay when a regular expression writes them with backslashes', () => {
	const text = String.raw`/https:\/\/raw\.githubusercontent\.com\/fitzforge\/polestar\/x/ and /discord\.gg\/polestar/ and /Polestar\.Client_0\.1\.5\.deb/ and /data\.polestar\.guide/ and Polestar`;
	assert.equal(rules.transformText(loaded, text, 'a.test.js').text, text.replace(/Polestar$/, 'HopHopQuest'));
});

test('a Lua field named guide or guides after the name is code, not the web site', () => {
	const text = '__polestar.guide, __polestar.step = __polestar.guides.g1 and data.polestar.guide and polestar.guide.';
	assert.equal(rules.transformText(loaded, text, 'a.lua').text, '__hophopquest.guide, __hophopquest.step = __hophopquest.guides.g1 and data.polestar.guide and polestar.guide.');
});

test('the maintainer products stay, the word folder does not', () => {
	assert.equal(rules.transformText(loaded, 'the Polestar folder and Polestar Client', 'a.md').text, 'the HopHopQuest folder and Polestar Client');
});

test('kinds: glued names, file names, code tables and prose', () => {
	const kind = (text, name = 'Polestar') => {
		const at = text.indexOf(name);
		return rules.kindOf(text, at, at + name.length);
	};
	assert.equal(kind('Polestar_Nav'), 'glued');
	assert.equal(kind('PolestarDB'), 'glued');
	assert.equal(kind('X-Polestar-Pack'), 'glued');
	assert.equal(kind('POLESTAR_NEXT', 'POLESTAR'), 'glued');
	assert.equal(kind('Polestar.toc'), 'glued');
	assert.equal(kind('tools/polestar.js', 'polestar'), 'glued');
	assert.equal(kind('Polestar.Set("x")'), 'namespace');
	assert.equal(kind('Polestar["x"]'), 'namespace');
	assert.equal(kind('the Polestar arrow'), 'prose');
	assert.equal(kind('Polestar. Next'), 'prose');
	assert.equal(kind('local P = Polestar\n'), 'prose');
});

test('scopes: a run changes only the chosen kinds', () => {
	const text = 'Polestar_Nav, Polestar.Set, and the Polestar arrow';
	assert.equal(rules.transformText(loaded, text, 'a.lua', ['outer']).text, 'HopHopQuest_Nav, Polestar.Set, and the Polestar arrow');
	assert.equal(rules.transformText(loaded, text, 'a.lua', ['namespace']).text, 'Polestar_Nav, HopHopQuest.Set, and the Polestar arrow');
	assert.equal(rules.transformText(loaded, text, 'a.lua', ['prose']).text, 'Polestar_Nav, Polestar.Set, and the HopHopQuest arrow');
	const all = rules.transformText(loaded, text, 'a.lua');
	assert.equal(all.text, 'HopHopQuest_Nav, HopHopQuest.Set, and the HopHopQuest arrow');
});

test('paths: every segment changes, protected names stay, and a scope list can leave paths alone', () => {
	assert.equal(rules.transformPath(loaded, 'addon/Polestar_Nav/Polestar_Nav.toc'), 'addon/HopHopQuest_Nav/HopHopQuest_Nav.toc');
	assert.equal(rules.transformPath(loaded, 'tools/polestar.js'), 'tools/hophopquest.js');
	assert.equal(rules.transformPath(loaded, 'docs/fitzforge/polestar/x.md'), 'docs/fitzforge/polestar/x.md');
	assert.equal(rules.transformPath(loaded, 'addon/Polestar/a.lua', ['outer']), 'addon/Polestar/a.lua');
	assert.equal(rules.transformPath(loaded, 'addon/Polestar/a.lua', ['paths']), 'addon/HopHopQuest/a.lua');
});

test('plan and apply: content, moves, skipped paths, binary files, and a second run that changes nothing', () => {
	const root = tree({
		'addon/Polestar/Polestar.toc': '## SavedVariables: PolestarDB\nCore.lua\n',
		'addon/Polestar/Core.lua': 'Polestar = Polestar or {}\nPolestar.Set("a")\n-- the Polestar arrow, https://github.com/fitzforge/polestar\n',
		'addon/Polestar/Media/logo.png': Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x00, 0x01]),
		'legacy/Polestar/Polestar.toc': '## SavedVariables: PolestarDB\n',
		'docs/RENAME.md': 'Polestar stays here\n',
		'tools/rename/map.json': '{"Polestar":1}',
		'high.lua': Buffer.from('-- Polestar \xe9\xff data\n', 'latin1'),
	});
	const plan = buildPlan(root, loaded);
	assert.equal(plan.collisions.length, 0);
	assert.equal(plan.pathMoves.length, 3, plan.pathMoves.map((m) => m.file).join(','));
	const done = applyPlan(root, plan, { phase: 'content' });
	assert.equal(done.moved, 0);
	assert.ok(fs.existsSync(path.join(root, 'addon/Polestar/Core.lua')), 'content phase moves nothing');
	assert.match(read(root, 'addon/Polestar/Core.lua'), /^HopHopQuest = HopHopQuest or \{\}\nHopHopQuest\.Set\("a"\)\n-- the HopHopQuest arrow, https:\/\/github\.com\/fitzforge\/polestar\n$/);
	applyPlan(root, buildPlan(root, loaded), { phase: 'moves' });
	assert.ok(fs.existsSync(path.join(root, 'addon/HopHopQuest/HopHopQuest.toc')));
	assert.ok(fs.existsSync(path.join(root, 'addon/HopHopQuest/Media/logo.png')), 'binary files move by path');
	assert.ok(!fs.existsSync(path.join(root, 'addon/Polestar')), 'the empty old folder is gone');
	assert.equal(read(root, 'addon/HopHopQuest/HopHopQuest.toc'), '## SavedVariables: HopHopQuestDB\nCore.lua\n');
	assert.equal(read(root, 'legacy/Polestar/Polestar.toc'), '## SavedVariables: PolestarDB\n', 'legacy is skipped');
	assert.equal(read(root, 'docs/RENAME.md'), 'Polestar stays here\n');
	assert.equal(read(root, 'tools/rename/map.json'), '{"Polestar":1}');
	assert.equal(read(root, 'high.lua'), '-- HopHopQuest \xe9\xff data\n', 'high bytes survive');
	// second run
	const again = buildPlan(root, loaded);
	assert.equal(again.pathMoves.length, 0);
	assert.equal(again.totals.filesChanged, 0);
	assert.deepEqual(applyPlan(root, again), { written: 0, moved: 0 });
	assert.deepEqual(checkTree(root, loaded), { files: [], paths: [] });
});

test('plan: two files on one path stop the run', () => {
	const root = tree({ 'a/Polestar.txt': 'x', 'a/HopHopQuest.txt': 'y' });
	const plan = buildPlan(root, loaded);
	assert.equal(plan.collisions.length, 1);
	assert.equal(quiet(() => command.run(['apply', '--root', root])), 1);
	assert.ok(fs.existsSync(path.join(root, 'a/Polestar.txt')), 'nothing moved');
});

test('plan: a binary file that holds the name is listed, and the skipped extensions are counted', () => {
	const root = tree({ 'data.bin2': Buffer.from('Polestar\0\0'), 'img.png': Buffer.from('Polestar') });
	const plan = buildPlan(root, loaded);
	assert.deepEqual(plan.binaryHits, ['data.bin2']);
	assert.deepEqual(plan.skippedBinaryExt, ['img.png']);
});

test('check: finds a name that is left, any casing, and ignores protected names and skipped paths', () => {
	const root = tree({
		'a.lua': 'local x = PoLeStAr\n',
		'b.md': 'https://polestar.guide/client and discord.gg/polestar\n',
		'legacy/Polestar/x.lua': 'Polestar\n',
		'Polestar_dir/file.txt': 'ok\n',
	});
	const check = checkTree(root, loaded);
	assert.deepEqual(check.files.map((f) => f.file), ['a.lua']);
	assert.deepEqual(check.paths, ['Polestar_dir/file.txt']);
	assert.equal(quiet(() => command.run(['check', '--root', root])), 1);
	assert.equal(quiet(() => command.run(['apply', '--root', root])), 0);
	// the odd casing PoLeStAr is not in the map, so apply leaves it and check still fails: the map needs a new case entry
	assert.equal(quiet(() => command.run(['check', '--root', root])), 1);
	fs.writeFileSync(path.join(root, 'a.lua'), 'local x = HopHopQuest\n');
	assert.equal(quiet(() => command.run(['check', '--root', root])), 0);
});

test('command: bad verbs and bad scopes exit 2, plan writes nothing', () => {
	const root = tree({ 'a.lua': 'Polestar\n' });
	assert.equal(quiet(() => command.run(['nope', '--root', root])), 2);
	assert.equal(quiet(() => command.run(['plan', '--root', root, '--scope', 'bogus'])), 2);
	assert.equal(quiet(() => command.run(['plan', '--root', root])), 0);
	assert.equal(read(root, 'a.lua'), 'Polestar\n');
});

test('gzip files are read unpacked and written packed again, and a second run leaves them alone', () => {
	const zlib = require('node:zlib');
	const root = tree({ 'data/a.json.gz': zlib.gzipSync(Buffer.from('{"name":"Polestar_Nav"}')), 'data/b.gz': zlib.gzipSync(Buffer.from('nothing here')) });
	const plan = buildPlan(root, loaded);
	assert.equal(plan.totals.filesChanged, 1);
	applyPlan(root, plan);
	assert.equal(zlib.gunzipSync(fs.readFileSync(path.join(root, 'data/a.json.gz'))).toString(), '{"name":"HopHopQuest_Nav"}');
	assert.equal(buildPlan(root, loaded).totals.filesChanged, 0);
	assert.deepEqual(checkTree(root, loaded), { files: [], paths: [] });
});
