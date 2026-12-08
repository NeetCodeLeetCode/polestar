'use strict';
// tools/fork/build-zip.sh adds the maintainer's two data packs to a play zip. The addon folders carry the new name, so the
// packs take the new name too, and the folder, its TOC and the names inside agree. A fake repository and a fake release zip stand in.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync, spawnSync } = require('node:child_process');

const TOOLS = path.join(__dirname, '..', 'tools');
const SCRIPT = path.join(TOOLS, 'fork', 'build-zip.sh');
const have = (bin) => spawnSync('sh', ['-c', `command -v ${bin}`]).status === 0;
const skip = process.platform === 'win32' || !have('zip') || !have('unzip') ? 'needs sh, zip and unzip' : false;

const put = (root, rel, text) => {
	fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
	fs.writeFileSync(path.join(root, rel), text);
};
const g = (cwd, ...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', ...args], { cwd, encoding: 'utf8' }).trim();

function build() {
	const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-zip-'));
		const repo = path.join(tmp, 'repo');
	fs.mkdirSync(repo);
	g(repo, 'init', '-q', '-b', 'next');
	put(repo, 'addon/HopHopQuest/HopHopQuest.toc', '## Version: 1.2.3\n## X-Build: dev\nCore.lua\n');
	put(repo, 'addon/HopHopQuest/Core.lua', 'x = 1\n');
	put(repo, 'legacy/addons/Polestar/Polestar.toc', '## SavedVariables: PolestarDB\n');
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
	execFileSync('bash', [SCRIPT, 'HEAD', out], { cwd: repo, env: { ...process.env, HHQ_RELEASE_ZIP: zip }, encoding: 'utf8' });
	const [file] = fs.readdirSync(out);
	const unpacked = path.join(tmp, 'unpacked');
	execFileSync('unzip', ['-q', path.join(out, file), '-d', unpacked]);
	return { unpacked, file };
}

test('build-zip: once the addon carries the new name, the packs are renamed with the same script', { skip }, () => {
	const { unpacked } = build();
	assert.deepEqual(fs.readdirSync(unpacked).sort(), ['HopHopQuest', 'HopHopQuest_Codex', 'HopHopQuest_QuestDB', 'Polestar']);
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_Codex/HopHopQuest_Codex.toc'), 'utf8'), '## Title: HopHopQuest_Codex\n## Version: 1.2.3\n## Dependencies: HopHopQuest\nData.lua\n');
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_QuestDB/Data.lua'), 'utf8'), 'HopHopQuest.QuestDB = {}\n');
	assert.ok(fs.existsSync(path.join(unpacked, 'HopHopQuest_Codex/LICENSE-DATA.txt')));
	assert.equal(fs.readFileSync(path.join(unpacked, 'Polestar/Polestar.toc'), 'utf8'), '## SavedVariables: PolestarDB\n', 'the stub keeps the old name');
	assert.match(fs.readFileSync(path.join(unpacked, 'HopHopQuest/HopHopQuest.toc'), 'utf8'), /X-Build: [0-9a-f]{7,}/);
});
