'use strict';
// The rename rules, loaded from tools/rename/map.json: the case map, the protected names, the skipped paths and the scopes.
// One job: answer "what does this text or path become" and "which scope does this occurrence belong to".
// No file reading here, so the same rules serve the tree, a branch and a downloaded pack.

const fs = require('node:fs');
const path = require('node:path');
const { matcher } = require('./glob');

const MAP_FILE = path.join(__dirname, '..', '..', 'rename', 'map.json');

// A line that holds this marker keeps its names; so does every line between a start and an end marker.
// For a few lines that must name the old thing on purpose, such as the name of a file in another project's release.
const KEEP = 'rename:keep';
const KEEP_START = 'rename:keep-start';
const KEEP_END = 'rename:keep-end';

// The [from, to) ranges of text the markers keep. Cheap when the text holds no marker.
function keptRanges(text) {
	if (!text.includes(KEEP)) return [];
	const ranges = [];
	let pos = 0;
	let blockFrom = -1;
	for (const line of text.split('\n')) {
		const end = pos + line.length + 1;
		if (blockFrom >= 0) {
			if (line.includes(KEEP_END)) {
				ranges.push([blockFrom, end]);
				blockFrom = -1;
			}
		} else if (line.includes(KEEP_START)) blockFrom = pos;
		else if (line.includes(KEEP)) ranges.push([pos, end]);
		pos = end;
	}
	if (blockFrom >= 0) ranges.push([blockFrom, pos]);
	return ranges;
}

const inRanges = (ranges, at) => ranges.some(([a, b]) => at >= a && at < b);

// A "word" is the run of letters, digits, underscore and hyphen that holds the old name. The scope of an occurrence
// comes from that word and what follows it, so the same rule runs in every file type.
const WORD = /[A-Za-z0-9_-]/;
const NAMESPACE_AFTER = /^(?:\.[A-Za-z_]|\[)/;
// The name followed by a file extension names a file (tools/<name>.js, <name>.toc), not a code table.
const FILE_AFTER = /^\.(?:js|mjs|cjs|lua|toc|md|json|rs|toml|yml|yaml|xml|zip|sh|ps1|txt|guide|lock|gz)(?![A-Za-z0-9_])/;

function wordAround(text, start, end) {
	let a = start;
	let b = end;
	while (a > 0 && WORD.test(text[a - 1])) a--;
	while (b < text.length && WORD.test(text[b])) b++;
	return { from: a, to: b };
}

// Scope kinds. An occurrence has exactly one kind.
//   glued      the name is joined to other word parts or to a file extension (module, saved variable, binding, TOC key, file name)
//   namespace  the bare name used as a code table (the name, a dot, a field; or the name and a bracket)
//   prose      the bare name anywhere else: comments, docs, text
function kindOf(text, start, end) {
	const w = wordAround(text, start, end);
	if (w.from !== start || w.to !== end) return 'glued';
	if (FILE_AFTER.test(text.slice(end, end + 8))) return 'glued';
	return NAMESPACE_AFTER.test(text.slice(end, end + 2)) ? 'namespace' : 'prose';
}

function load(file = MAP_FILE) {
	const map = JSON.parse(fs.readFileSync(file, 'utf8'));
	return compile(map);
}

function compile(map) {
	const cases = map.case.map((c) => ({ from: c.from, to: c.to }));
	const toByFrom = new Map(cases.map((c) => [c.from, c.to]));
	const protect = (map.protect || []).map((p) => ({ id: p.id, note: p.note || '', source: p.pattern }));
	// One regex, protected names first: at the same start the first alternative wins, and a protected name that starts
	// earlier than the old name inside it (a URL) wins by being leftmost.
	const protectedAlt = protect.map((p, i) => `(?<p${i}>${p.source})`);
	const caseAlt = cases.map((c) => c.from).join('|');
	const source = [...protectedAlt, `(?<name>${caseAlt})`].join('|');
	const re = new RegExp(source, 'g');
	const leftover = new RegExp(cases.map((c) => c.from).join('|'), 'gi');
	const scopes = (map.scopes || []).map((s) => ({ id: s.id, kinds: s.kinds || [], paths: matcher(s.paths || ['**']), exclude: matcher(s.exclude || []) }));
	return {
		map,
		cases,
		protect,
		re,
		leftover,
		toByFrom,
		scopes,
		skip: matcher(map.skip || []),
		binaryExt: new Set((map.binaryExt || []).map((e) => e.toLowerCase())),
		pathScope: map.pathScope || 'paths',
	};
}

// Is this occurrence changed under the chosen scope ids? `scopeIds` empty means every scope.
function inScope(rules, scopeIds, file, kind) {
	const chosen = scopeIds && scopeIds.length ? rules.scopes.filter((s) => scopeIds.includes(s.id)) : rules.scopes;
	return chosen.some((s) => s.kinds.includes(kind) && s.paths(file) && !s.exclude(file));
}

// Transform one text. Returns { text, changed, protectedHits: {id: n}, byKind: {kind: n}, skippedByScope: n }.
function transformText(rules, text, file, scopeIds) {
	const protectedHits = {};
	const byKind = {};
	let skippedByScope = 0;
	let changed = 0;
	const kept = keptRanges(text);
	rules.re.lastIndex = 0;
	const out = text.replace(rules.re, (match, ...args) => {
		const groups = args[args.length - 1];
		const offset = args[args.length - 3];
		if (kept.length && inRanges(kept, offset)) {
			protectedHits.keep = (protectedHits.keep || 0) + 1;
			return match;
		}
		for (let i = 0; i < rules.protect.length; i++) {
			if (groups[`p${i}`] !== undefined) {
				const id = rules.protect[i].id;
				protectedHits[id] = (protectedHits[id] || 0) + 1;
				return match;
			}
		}
		const kind = kindOf(text, offset, offset + match.length);
		if (!inScope(rules, scopeIds, file, kind)) {
			skippedByScope++;
			return match;
		}
		changed++;
		byKind[kind] = (byKind[kind] || 0) + 1;
		return rules.toByFrom.get(match);
	});
	return { text: out, changed, protectedHits, byKind, skippedByScope };
}

// Transform one repository path (forward slashes). Protected names apply to paths too.
function transformPath(rules, file, scopeIds) {
	const chosen = scopeIds && scopeIds.length ? scopeIds.includes(rules.pathScope) : true;
	if (!chosen) return file;
	return file.replace(rules.re, (match, ...args) => {
		const groups = args[args.length - 1];
		for (let i = 0; i < rules.protect.length; i++) if (groups[`p${i}`] !== undefined) return match;
		return rules.toByFrom.get(match);
	});
}

// Every old-name occurrence left that no protected rule covers, case-insensitive. Used by check.
function leftovers(rules, text) {
	const found = [];
	const covered = [];
	rules.protect.forEach((p) => {
		const re = new RegExp(p.source, 'gi');
		let m;
		while ((m = re.exec(text))) {
			covered.push([m.index, m.index + m[0].length]);
			if (m[0].length === 0) re.lastIndex++;
		}
	});
	const kept = keptRanges(text);
	rules.leftover.lastIndex = 0;
	let m;
	while ((m = rules.leftover.exec(text))) {
		const at = m.index;
		if (!covered.some(([a, b]) => at >= a && at < b) && !inRanges(kept, at)) found.push({ index: at, text: m[0] });
	}
	return found;
}

module.exports = { load, compile, transformText, transformPath, leftovers, kindOf, MAP_FILE };
