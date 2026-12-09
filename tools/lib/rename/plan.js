'use strict';
// Build the rename plan for a tree, report it, apply it, and check it.
// One job: join rules and files. A plan is data, so `plan` (dry run), `apply` and the tests share the same code.

const fs = require('node:fs');
const path = require('node:path');
const rules = require('./rules');
const files = require('./files');

// Plan every file: its new text, its new path, the counts. Nothing is written.
function buildPlan(root, loaded, opts = {}) {
	const scopeIds = opts.scopes || [];
	const entries = [];
	const binaryHits = [];
	const skippedBinaryExt = [];
	const totals = { files: 0, scanned: 0, filesChanged: 0, occurrences: 0, byKind: {}, protectedHits: {}, skippedByScope: 0 };
	const protectedFiles = {};
	for (const file of files.listFiles(root)) {
		totals.files++;
		if (loaded.skip(file)) continue;
		const newPath = rules.transformPath(loaded, file, scopeIds);
		const ext = files.extensionOf(file);
		let text = null;
		let result = null;
		if (loaded.binaryExt.has(ext)) {
			skippedBinaryExt.push(file);
		} else {
			text = files.readText(root, file);
			if (text === null) {
				// A binary file by content. It only matters when the old name is in it.
				const raw = fs.readFileSync(path.join(root, file)).toString('latin1');
				if (rules.leftovers(loaded, raw).length) binaryHits.push(file);
			} else {
				totals.scanned++;
				result = rules.transformText(loaded, text, file, scopeIds);
			}
		}
		if (result) {
			totals.occurrences += result.changed;
			totals.skippedByScope += result.skippedByScope;
			if (result.changed) totals.filesChanged++;
			for (const [k, n] of Object.entries(result.byKind)) totals.byKind[k] = (totals.byKind[k] || 0) + n;
			for (const [id, n] of Object.entries(result.protectedHits)) {
				totals.protectedHits[id] = (totals.protectedHits[id] || 0) + n;
				(protectedFiles[id] = protectedFiles[id] || new Set()).add(file);
			}
		}
		if ((result && result.changed) || newPath !== file) entries.push({ file, newPath, result, text });
	}
	const pathMoves = entries.filter((e) => e.newPath !== e.file);
	return { entries, pathMoves, binaryHits, skippedBinaryExt, totals, protectedFiles, collisions: findCollisions(root, entries) };
}

// Two files that land on one path, or a move onto a file that stays.
function findCollisions(root, entries) {
	const target = new Map();
	const clashes = [];
	for (const e of entries) {
		if (e.newPath === e.file) continue;
		if (target.has(e.newPath)) clashes.push({ path: e.newPath, from: [target.get(e.newPath), e.file] });
		else target.set(e.newPath, e.file);
	}
	const all = new Set(files.listFiles(root));
	const moving = new Set(entries.filter((e) => e.newPath !== e.file).map((e) => e.file));
	for (const [p, from] of target) if (all.has(p) && !moving.has(p)) clashes.push({ path: p, from: [from, p] });
	return clashes;
}

// Write the plan: content first at the old paths (one commit), then the moves (a second commit when `moves` is set).
function applyPlan(root, plan, opts = {}) {
	const phase = opts.phase || 'all'; // 'content', 'moves' or 'all'
	let written = 0;
	let moved = 0;
	if (phase !== 'moves') {
		for (const e of plan.entries) {
			if (e.result && e.result.changed) {
				files.writeText(root, e.file, e.result.text);
				written++;
			}
		}
	}
	if (phase !== 'content') {
		for (const e of plan.pathMoves) {
			files.movePath(root, e.file, e.newPath);
			files.pruneEmptyDirs(root, e.file);
			moved++;
		}
	}
	return { written, moved };
}

// Every old-name occurrence still in the tree that no protected rule covers. Zero means the rename is complete.
function checkTree(root, loaded) {
	const left = [];
	const pathLeft = [];
	for (const file of files.listFiles(root)) {
		if (loaded.skip(file)) continue;
		if (rules.leftovers(loaded, file).length) pathLeft.push(file);
		if (loaded.binaryExt.has(files.extensionOf(file))) continue;
		const text = files.readText(root, file);
		if (text === null) continue;
		const hits = rules.leftovers(loaded, text);
		if (hits.length) left.push({ file, count: hits.length, first: lineOf(text, hits[0].index) });
	}
	return { files: left, paths: pathLeft };
}

function lineOf(text, index) {
	let line = 1;
	for (let i = 0; i < index; i++) if (text.charCodeAt(i) === 10) line++;
	return line;
}

module.exports = { buildPlan, applyPlan, checkTree };
