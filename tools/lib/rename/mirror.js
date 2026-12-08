'use strict';
// Keep merging the maintainer's changes after the rename.
//   mirror  write the renamed copy of an upstream tree as one commit on a mirror branch (no checkout is touched)
//   link    record the mirror's first commit as already merged, once, without changing a file
//   patch   rewrite a patch made before the rename so it applies after it
// One job: git plumbing around the rename plan. The rules and the plan come from the other modules.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const rules = require('./rules');
const { buildPlan, applyPlan } = require('./plan');

function git(cwd, args, opts = {}) {
	return execFileSync('git', args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28, ...opts }).trim();
}

function tempDir(tag) {
	return fs.mkdtempSync(path.join(os.tmpdir(), `rename-${tag}-`));
}

// Copy the tree of a git ref, or a folder, into a new temp folder.
function exportTree(repo, { ref, dir }) {
	const out = tempDir('tree');
	if (dir) fs.cpSync(dir, out, { recursive: true, filter: (src) => path.basename(src) !== '.git' });
	else execFileSync(`git archive ${JSON.stringify(ref)} | tar -x -C ${JSON.stringify(out)}`, { cwd: repo, shell: true, maxBuffer: 1 << 28 });
	return out;
}

// The author of the commits this tool makes when Git has no identity (a CI runner): a neutral one, never a person's.
function identity(repo) {
	const set = (key) => {
		try {
			return git(repo, ['config', '--get', key]) !== '';
		} catch {
			return false;
		}
	};
	if (set('user.name') && set('user.email')) return {};
	const who = { name: 'rename tool', email: 'noreply@example.invalid' };
	return { GIT_AUTHOR_NAME: who.name, GIT_AUTHOR_EMAIL: who.email, GIT_COMMITTER_NAME: who.name, GIT_COMMITTER_EMAIL: who.email };
}

// Commit a folder as a tree, with no checkout and no change to the real index. Returns the commit id.
function commitFolder(repo, folder, parent, message) {
	const gitDir = path.resolve(repo, git(repo, ['rev-parse', '--git-dir']));
	const index = path.join(tempDir('index'), 'index');
	const env = { ...process.env, ...identity(repo), GIT_DIR: gitDir, GIT_WORK_TREE: folder, GIT_INDEX_FILE: index };
	const run = (args) => execFileSync('git', ['-c', 'core.autocrlf=false', ...args], { cwd: folder, env, encoding: 'utf8', maxBuffer: 1 << 28 }).trim();
	run(['add', '-A', '-f', '.']);
	const tree = run(['write-tree']);
	return run(['commit-tree', tree, ...(parent ? ['-p', parent] : []), '-m', message]);
}

function branchTip(repo, branch) {
	try {
		return git(repo, ['rev-parse', '--verify', '--quiet', `refs/heads/${branch}`]);
	} catch {
		return null;
	}
}

// Rename an upstream tree and add it to the mirror branch. `init` starts the branch; without it the branch must exist.
function mirror(repo, { branch, ref, dir, init = false, label, map }) {
	if (!ref && !dir) throw new Error('mirror needs --ref <git ref> or --tree <folder>');
	const tip = branchTip(repo, branch);
	if (init && tip) throw new Error(`branch ${branch} exists; mirror without --init to add to it`);
	if (!init && !tip) throw new Error(`branch ${branch} does not exist; start it with --init`);
	const loaded = rules.load(map);
	const folder = exportTree(repo, { ref, dir });
	try {
		const plan = buildPlan(folder, loaded);
		if (plan.collisions.length) throw new Error(`path collisions in the upstream tree: ${plan.collisions.map((c) => c.path).join(', ')}`);
		applyPlan(folder, plan);
		const what = label || (ref ? git(repo, ['rev-parse', '--short', ref]) : path.basename(dir));
		const commit = commitFolder(repo, folder, tip, `Mirror upstream ${what} with the rename applied`);
		git(repo, ['update-ref', `refs/heads/${branch}`, commit, ...(tip ? [tip] : [])]);
		return { commit, branch, init };
	} finally {
		fs.rmSync(folder, { recursive: true, force: true });
	}
}

// Merge the mirror into the current branch with the ours strategy: history joins, no file changes.
function link(repo, { branch }) {
	if (!branchTip(repo, branch)) throw new Error(`branch ${branch} does not exist`);
	if (git(repo, ['status', '--porcelain'])) throw new Error('the work tree is not clean');
	git(repo, ['merge', '-s', 'ours', '--no-ff', '--allow-unrelated-histories', '-m', `Link the renamed upstream mirror ${branch}`, branch], { env: { ...process.env, ...identity(repo) } });
	return { head: git(repo, ['rev-parse', 'HEAD']) };
}

// Rewrite a unified diff made before the rename. A section for a skipped file stays as it is.
function rewritePatch(text, map) {
	const loaded = rules.load(map);
	const sections = text.split(/^(?=diff --git )/m);
	return sections
		.map((section) => {
			const head = /^diff --git a\/(\S+) b\/(\S+)/.exec(section);
			if (!head) return section;
			const file = head[2];
			if (loaded.skip(file) || /^GIT binary patch/m.test(section)) return section;
			const withoutIndex = section.replace(/^index [0-9a-f]+\.\.[0-9a-f]+.*\n/m, '');
			const pathsDone = withoutIndex
				.split('\n')
				.map((line) => (/^(diff --git |--- |\+\+\+ |rename from |rename to )/.test(line) ? rules.transformPath(loaded, line) : line))
				.join('\n');
			return rules.transformText(loaded, pathsDone, file).text;
		})
		.join('');
}

module.exports = { mirror, link, rewritePatch, exportTree, commitFolder };
