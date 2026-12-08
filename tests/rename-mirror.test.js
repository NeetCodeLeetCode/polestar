'use strict';
// After the rename, maintainer changes still merge cheaply: the mirror branch holds each maintainer tree with the rename applied,
// the link merge joins it once, and a later mirror commit merges as only the maintainer's new changes. A patch made before the
// rename is rewritten to apply after it. Everything runs in temp git repositories.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const command = require('../tools/commands/rename');
const rules = require('../tools/lib/rename/rules');
const { buildPlan, applyPlan } = require('../tools/lib/rename/plan');

const g = (cwd, ...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', '-c', 'core.autocrlf=false', ...args], { cwd, encoding: 'utf8' }).trim();
const put = (root, rel, text) => {
	fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
	fs.writeFileSync(path.join(root, rel), text);
};
const read = (root, rel) => fs.readFileSync(path.join(root, rel), 'utf8');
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
const CORE = ['-- core', 'Polestar = Polestar or {}', 'local a = 1', 'local b = 2', 'local c = 3', 'local d = 4', 'local e = 5', 'Polestar.Set("x")', 'return Polestar', ''].join('\n');

function upstreamRepo() {
	const repo = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-repo-'));
	g(repo, 'init', '-q', '-b', 'next');
	put(repo, 'addon/Polestar/Polestar.toc', '## Title: Polestar\nCore.lua\n');
	put(repo, 'addon/Polestar/Core.lua', CORE);
	put(repo, 'README.md', 'Polestar guides\n');
	g(repo, 'add', '-A');
	g(repo, 'commit', '-q', '-m', 'upstream 0');
	return repo;
}

test('the mirror branch makes a later maintainer change merge as only that change', () => {
	const repo = upstreamRepo();
	const U0 = g(repo, 'rev-parse', 'HEAD');
	// our own work on top, then the rename on our side
	put(repo, 'addon/Polestar/Core.lua', CORE.replace('local a = 1', 'local a = 100 -- ours'));
	g(repo, 'commit', '-q', '-am', 'ours');
	const loaded = rules.load();
	applyPlan(repo, buildPlan(repo, loaded));
	g(repo, 'add', '-A');
	g(repo, 'commit', '-q', '-m', 'rename');
	assert.ok(fs.existsSync(path.join(repo, 'addon/HopHopQuest/Core.lua')));
	// the mirror starts from the upstream commit our work is built on, then is linked once
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'upstream-renamed', '--ref', U0, '--init'])), 0);
	assert.equal(g(repo, 'show', 'upstream-renamed:addon/HopHopQuest/Core.lua'), CORE.replaceAll('Polestar', 'HopHopQuest').trim());
	assert.equal(quiet(() => command.run(['link', '--root', repo, '--branch', 'upstream-renamed'])), 0);
	assert.equal(read(repo, 'addon/HopHopQuest/Core.lua').includes('-- ours'), true, 'the link changes no file');
	// upstream moves on: an edit far from ours, a new file, a new line that holds the old name
	const upstream = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-up-'));
	g(repo, 'worktree', 'add', '-q', '--detach', upstream, U0);
	put(upstream, 'addon/Polestar/Core.lua', CORE.replace('local e = 5', 'local e = 55 -- theirs\nPolestar.Fire("y")'));
	put(upstream, 'addon/Polestar/New.lua', 'Polestar.Added = true\n');
	g(upstream, 'add', '-A');
	g(upstream, 'commit', '-q', '-m', 'upstream 1');
	const U1 = g(upstream, 'rev-parse', 'HEAD');
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'upstream-renamed', '--ref', U1])), 0);
	const merge = execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', 'merge', '--no-edit', 'upstream-renamed'], { cwd: repo, encoding: 'utf8' });
	assert.match(merge, /Merge made|Fast-forward/, merge);
	const core = read(repo, 'addon/HopHopQuest/Core.lua');
	assert.ok(core.includes('local a = 100 -- ours'), 'our change stays');
	assert.ok(core.includes('local e = 55 -- theirs') && core.includes('HopHopQuest.Fire("y")'), 'their change arrives, renamed');
	assert.equal(read(repo, 'addon/HopHopQuest/New.lua'), 'HopHopQuest.Added = true\n');
	assert.ok(!fs.existsSync(path.join(repo, 'addon/Polestar')), 'no old folder returns');
	assert.equal(g(repo, 'status', '--porcelain'), '');
});

test('mirror: refuses a missing branch without --init, an existing one with it, and a missing source', () => {
	const repo = upstreamRepo();
	const head = g(repo, 'rev-parse', 'HEAD');
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'm', '--ref', head])), 1);
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'm', '--ref', head, '--init'])), 0);
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'm', '--ref', head, '--init'])), 1);
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'm'])), 1);
	assert.equal(quiet(() => command.run(['link', '--root', repo])), 1);
	assert.equal(g(repo, 'status', '--porcelain'), '', 'the work tree is untouched');
});

test('mirror: a folder works as the source', () => {
	const repo = upstreamRepo();
	const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rename-dir-'));
	put(dir, 'addon/Polestar_Nav/Polestar_Nav.toc', 'x\n');
	assert.equal(quiet(() => command.run(['mirror', '--root', repo, '--branch', 'm', '--tree', dir, '--init', '--label', 'folder'])), 0);
	assert.equal(g(repo, 'show', 'm:addon/HopHopQuest_Nav/HopHopQuest_Nav.toc'), 'x');
	assert.match(g(repo, 'log', '-1', '--format=%s', 'm'), /Mirror upstream folder/);
});

test('patch: a patch made before the rename applies after it', () => {
	const repo = upstreamRepo();
	const base = g(repo, 'rev-parse', 'HEAD');
	g(repo, 'checkout', '-q', '-b', 'feature');
	put(repo, 'addon/Polestar/Core.lua', CORE.replace('local c = 3', 'local c = 33\nPolestar.Mine = 1'));
	put(repo, 'addon/Polestar/Mine.lua', 'Polestar.Mine2 = true\n');
	g(repo, 'add', '-A');
	g(repo, 'commit', '-q', '-m', 'feature');
	const patch = path.join(os.tmpdir(), `rename-${process.pid}.patch`);
	fs.writeFileSync(patch, execFileSync('git', ['diff', base, 'feature'], { cwd: repo, encoding: 'utf8' }));
	g(repo, 'checkout', '-q', 'next');
	applyPlan(repo, buildPlan(repo, rules.load()));
	g(repo, 'add', '-A');
	g(repo, 'commit', '-q', '-m', 'rename');
	const out = `${patch}.out`;
	assert.equal(quiet(() => command.run(['patch', patch, '--out', out])), 0);
	g(repo, 'apply', out);
	assert.ok(read(repo, 'addon/HopHopQuest/Core.lua').includes('HopHopQuest.Mine = 1'));
	assert.equal(read(repo, 'addon/HopHopQuest/Mine.lua'), 'HopHopQuest.Mine2 = true\n');
});

test('keep markers: a marked line and a marked block keep their names, and check agrees', () => {
	const loaded = rules.load();
	const text = ['Polestar a', 'Polestar b -- rename:keep', '-- rename:keep-start', 'Polestar c', 'Polestar d', '-- rename:keep-end', 'Polestar e'].join('\n');
	assert.equal(rules.transformText(loaded, text, 'a.sh').text, ['HopHopQuest a', 'Polestar b -- rename:keep', '-- rename:keep-start', 'Polestar c', 'Polestar d', '-- rename:keep-end', 'HopHopQuest e'].join('\n'));
	const left = rules.leftovers(loaded, 'Polestar a\nPolestar b # rename:keep\n');
	assert.equal(left.length, 1);
});
