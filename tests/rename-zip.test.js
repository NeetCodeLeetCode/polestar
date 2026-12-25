'use strict';
// tools/fork/build-zip.sh adds the maintainer's two data packs to a play zip. The addon folders carry the new name, so the
// packs take the new name too, and the folder, its TOC and the names inside agree. A fake repository and a fake release zip stand in.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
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

// pin: 'good' pins the fake zip's real hash, 'none' leaves the pin file without a line, 'wrong' pins another hash.
// credit: a name the fixture's credits page lists beside "Ana" ("Ben" is on its exclude list).
function build(number, pin = 'good', credit = 'Cy') {
	const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-zip-'));
		const repo = path.join(tmp, 'repo');
	fs.mkdirSync(repo);
	g(repo, 'init', '-q', '-b', 'next');
	put(repo, 'addon/HopHopQuest/HopHopQuest.toc', '## Version: 1.2.3\n## X-Build: dev\n## X-Build-Number: dev\nCore.lua\n');
	put(repo, 'addon/HopHopQuest/Core.lua', 'x = 1\n');
	put(repo, 'addon/HopHopQuest/Core/Credits.lua', `supporters = { "Ana", "${credit}" }\n`);
	put(repo, 'data/credits.json', '{ "exclude": ["Ben"] }\n');
	put(repo, 'LICENSE', 'the licence\n');
	put(repo, 'LICENSE-EXCEPTION.md', 'the permissions\n');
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
	const hash = crypto.createHash('sha256').update(fs.readFileSync(zip)).digest('hex');
	const pins = path.join(tmp, 'pins.sha256');
	fs.writeFileSync(pins, pin === 'none' ? '' : `${pin === 'wrong' ? '0'.repeat(64) : hash}  Polestar-1.2.3.zip\n`);
	const out = path.join(tmp, 'out');
	execFileSync('bash', [SCRIPT, 'HEAD', out], { cwd: repo, env: { ...process.env, HHQ_RELEASE_ZIP: zip, HHQ_RELEASE_SHA256_FILE: pins, HHQ_BUILD_NUMBER: number || '' }, encoding: 'utf8', stdio: 'pipe' });
	const [file] = fs.readdirSync(out);
	const unpacked = path.join(tmp, 'unpacked');
	execFileSync('unzip', ['-q', path.join(out, file), '-d', unpacked]);
	return { unpacked, file };
}

test('build-zip: once the addon carries the new name, the packs are renamed with the same script', { skip }, () => {
	const { unpacked } = build();
	assert.deepEqual(fs.readdirSync(unpacked).sort(), ['HopHopQuest', 'HopHopQuest_Codex', 'HopHopQuest_QuestDB']);
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_Codex/HopHopQuest_Codex.toc'), 'utf8'), '## Title: HopHopQuest_Codex\n## Version: 1.2.3\n## Dependencies: HopHopQuest\nData.lua\n');
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest_QuestDB/Data.lua'), 'utf8'), 'HopHopQuest.QuestDB = {}\n');
	assert.ok(fs.existsSync(path.join(unpacked, 'HopHopQuest_Codex/LICENSE-DATA.txt')));
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest/LICENSE'), 'utf8'), 'the licence\n');
	assert.equal(fs.readFileSync(path.join(unpacked, 'HopHopQuest/LICENSE-EXCEPTION.md'), 'utf8'), 'the permissions\n');
	assert.match(fs.readFileSync(path.join(unpacked, 'HopHopQuest/HopHopQuest.toc'), 'utf8'), /X-Build: [0-9a-f]{7,}/);
});

test('build-zip: a build number goes into the TOC and the zip name, and none leaves "dev"', { skip }, () => {
	const numbered = build('24');
	assert.match(numbered.file, /^HopHopQuest-24-[0-9a-f]{7,}\.zip$/);
	assert.match(fs.readFileSync(path.join(numbered.unpacked, 'HopHopQuest/HopHopQuest.toc'), 'utf8'), /^## X-Build-Number: 24$/m);
	const plain = build();
	assert.match(plain.file, /^HopHopQuest-AddOns-next-[0-9a-f]{7,}\.zip$/);
	assert.match(fs.readFileSync(path.join(plain.unpacked, 'HopHopQuest/HopHopQuest.toc'), 'utf8'), /^## X-Build-Number: dev$/m);
	assert.throws(() => build('2x4'));
});

test('build-zip: a credits page that lists a name of the exclude list stops the build', { skip }, () => {
	assert.throws(() => build('', 'good', 'Ben'), /the credits page lists an excluded name/);
});

test('build-zip: a release zip without a pinned checksum or with another one stops the build', { skip }, () => {
	assert.throws(() => build('', 'none'), /no pinned checksum for Polestar-1\.2\.3\.zip/);
	assert.throws(() => build('', 'wrong'), /The release file changed/);
});

test('the pin file holds one sha256sum line per release zip, and one for the addon version', () => {
	const pins = fs.readFileSync(path.join(TOOLS, 'fork', 'release-packs.sha256'), 'utf8').trim().split('\n');
	for (const line of pins) assert.match(line, /^[0-9a-f]{64} {2}Polestar-\d+(\.\d+)+\.zip$/);
	const toc = fs.readFileSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', 'HopHopQuest.toc'), 'utf8');
	const version = /^## Version:\s*(\S+)/m.exec(toc)[1];
	assert.ok(pins.some((line) => line.endsWith(`  Polestar-${version}.zip`)), `no pin for release ${version}`);
});
