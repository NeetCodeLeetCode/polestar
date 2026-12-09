'use strict';
// Which files the rename looks at, and how it reads and writes them.
// One job: file access. Rules decide what changes; this module only lists, reads and writes.
// Text is read as latin1 so any byte survives a round trip, including the high bytes in generated Lua data.

const fs = require('node:fs');
const zlib = require('node:zlib');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

function isGitRepo(root) {
	try {
		execFileSync('git', ['rev-parse', '--git-dir'], { cwd: root, stdio: ['ignore', 'pipe', 'ignore'] });
		return true;
	} catch {
		return false;
	}
}

function walk(root, dir = '', out = []) {
	for (const entry of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
		const rel = dir ? `${dir}/${entry.name}` : entry.name;
		if (entry.name === '.git' || entry.name === 'node_modules') continue;
		if (entry.isDirectory()) walk(root, rel, out);
		else if (entry.isFile()) out.push(rel);
	}
	return out;
}

// Every file the repository holds: tracked and new, never ignored. Outside a git checkout (a fixture, a downloaded pack) every file.
function listFiles(root) {
	if (!isGitRepo(root)) return walk(root).sort();
	const raw = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], { cwd: root, maxBuffer: 1 << 28 });
	return [...new Set(raw.toString('utf8').split('\0').filter(Boolean))].filter((f) => fs.existsSync(path.join(root, f))).sort();
}

function extensionOf(file) {
	const i = file.lastIndexOf('.');
	return i < 0 ? '' : file.slice(i + 1).toLowerCase();
}

// A gzip file holds text of its own: the rename reads it unpacked and writes it packed again (level 9, no stored time, so a run is repeatable).
const isGzip = (file) => extensionOf(file) === 'gz';

// A file with a NUL byte is binary: the rename never edits it and the report lists it when it holds the old name.
function readText(root, file) {
	let buf = fs.readFileSync(path.join(root, file));
	if (isGzip(file)) buf = zlib.gunzipSync(buf);
	if (buf.includes(0)) return null;
	return buf.toString('latin1');
}

function writeText(root, file, text) {
	const buf = Buffer.from(text, 'latin1');
	fs.writeFileSync(path.join(root, file), isGzip(file) ? zlib.gzipSync(buf, { level: 9 }) : buf);
}

function movePath(root, from, to) {
	const target = path.join(root, to);
	fs.mkdirSync(path.dirname(target), { recursive: true });
	fs.renameSync(path.join(root, from), target);
}

function pruneEmptyDirs(root, file) {
	let dir = path.dirname(path.join(root, file));
	const top = path.resolve(root);
	while (path.resolve(dir) !== top) {
		if (fs.readdirSync(dir).length) break;
		fs.rmdirSync(dir);
		dir = path.dirname(dir);
	}
}

module.exports = { listFiles, readText, writeText, movePath, pruneEmptyDirs, extensionOf, isGitRepo };
