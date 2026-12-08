'use strict';
// tools/fork/build-zip.sh adds the maintainer's two data packs to a play zip. When the addon folders carry the new name, the
// packs take the new name too, so the folder, its TOC and the names inside agree. A fake repository and a fake release zip stand in.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync, spawnSync } = require('node:child_process');

const rules = require('../tools/lib/rename/rules');

const TOOLS = path.join(__dirname, '..', 'tools');
const SCRIPT = path.join(TOOLS, 'fork', 'build-zip.sh');
const have = (bin) => spawnSync('sh', ['-c', `command -v ${bin}`]).status === 0;
const skip = process.platform === 'win32' || !have('zip') || !have('unzip') ? 'needs sh, zip and unzip' : false;

const put = (root, rel, text) => {
	fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
	fs.writeFileSync(path.join(root, rel), text);
};
const g = (cwd, ...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', ...args], { cwd, encoding: 'utf8' }).trim();

// The script as the rename will leave it: the same rules run over it, and a stand-in for the renamed command.
function renamedScript(tmp) {
	const loaded = rules.load();
	const text = rules.transformText(loaded, fs.readFileSync(SCRIPT, 'latin1'), 'tools/fork/build-zip.sh').text;
	const dir = path.join(tmp, 'tools');
	fs.mkdirSync(path.join(dir, 'fork'), { recursive: true });
	fs.writeFileSync(path.join(dir, 'fork', 'build-zip.sh'), text, 'latin1');
	fs.writeFileSync(path.join(dir, rules.transformPath(loaded, 'polestar.js')), `process.exit(require('node:child_process').spawnSync(process.execPath, [${JSON.stringify(path.join(TOOLS, 'polestar.js'))}, ...process.argv.slice(2)], { stdio: 'inherit' }).status);\n`);
	return path.join(dir, 'fork', 'build-zip.sh');
}

function build({ main }) {
	const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-zip-'));
	const script = main === 'Polestar' ? SCRIPT : renamedScript(tmp);
	const repo = path.join(tmp, 'repo');
	fs.mkdirSync(repo);
	g(repo, 'init', '-q', '-b', 'next');
	put(repo, `addon/${main}/${main}.toc`, '## Version: 1.2.3\n## X-Build: dev\nCore.lua\n');
	put(repo, `addon/${main}/Core.lua`, 'x = 1\n');
	g(repo, 'add', '-A');
	g(repo, 'commit', '-q', '-m', 'one');
	const release = path.join(tmp, 'release');
	for (const pack of ['Polestar_Codex', 'Polestar_QuestDB']) {
		put(release, `${pack}/${pack}.toc`, `## Title: ${pack}\n## Version: 1.2.3\n## Dependencies: Polestar\nData.lua\n`);
		put(release, `${pack}/Data.lua`, `Polestar.${pack.split('_')[1]} = {}\n`);
		put(release, `${pack}/LICENSE-DATA.txt`, 'data licence\n');
	}
	const zip = path.join(tmp, 'release.zip');
	execFileSync('zip', ['-qr', zip, '.'], { cwd: release });
	const out = path.join(tmp, 'out');
	execFileSync('bash', [script, 'HEAD', out], { cwd: repo, env: { ...process.env, HHQ_RELEASE_ZIP: zip }, encoding: 'utf8' });
	const [file] = fs.readdirSync(out);
	const unpacked = path.join(tmp, 'unpacked');
	execFileSync('unzip', ['-q', path.join(out, file), '-d', unpacked]);
	return { unpacked, file };
}

test('build-zip: while the addon keeps the old name, the packs keep the maintainer names', { skip }, () => {
	const { unpacked } = build({ main: 'Polestar' });
	assert.deepEqual(fs.readdirSync(unpacked).sort(), ['Polestar', 'Polestar_Codex', 'Polestar_QuestDB']);
	assert.match(fs.readFileSync(path.join(unpacked, 'Polestar_Codex/Data.lua'), 'utf8'), /^Polestar\.Codex/);
});

test('build-zip: once the addon carries the new name, the packs are renamed with the same script', { skip }, () => {
	const { unpacked } = build({ main: 'HopHopQuest' });
	assert.deepEqual(fs.readdirSync(unpacked).sort(), ['HopHopQuest', 'HopHopQuest_Codex', 'HopHopQuest_QuestDB']);
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_Codex/HopHopQuest_Codex.toc'), 'utf8'), '## Title: HopHopQuest_Codex\n## Version: 1.2.3\n## Dependencies: HopHopQuest\nData.lua\n');
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_QuestDB/Data.lua'), 'utf8'), 'HopHopQuest.QuestDB = {}\n');
	assert.ok(fs.existsSync(path.join(unpacked, 'HopHopQuest_Codex/LICENSE-DATA.txt')));
	assert.match(fs.readFileSync(path.join(unpacked, 'HopHopQuest/HopHopQuest.toc'), 'utf8'), /X-Build: [0-9a-f]{7,}/);
});
