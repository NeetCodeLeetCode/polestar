'use strict';
// Reads the session log's saved file (WTF/Account/<account>/SavedVariables/HopHopQuest_SessionLog.lua, written by
// addon/HopHopQuest_SessionLog) into plain data, and turns a session into text the routing report's reader reads
// (tools/lib/routing-report.js), so the scorecard scores a whole session and not the last 16 arrow changes.
//
//   const { readSessions, sessionReport, timelineText, parseSavedVariables } = require('./session-log');
//   const sessions = readSessions(fileText);   // oldest first
//   sessions[0] = { started, ended, build, version, who, level, dropped: { events, snapshots },
//                   events: [{ wall, time, kind, text }], snapshots: [{ at, time, why, ms, text }] }
//   sessionReport(session) -> text   the last snapshot, with its change blocks and its "Who moved things" line
//                                    rebuilt from the whole timeline
//   timelineText(session) -> text    one line for each event, for a person to read
//   isSessionLog(text) -> bool       the text is that saved file
//   reportsIn(text, opts) -> [...]   the reports a file holds: a pasted report, or one for each session
//
// The reader never runs the file: parseSavedVariables reads the Lua table syntax the game writes (tables, strings,
// numbers, booleans, nil, comments) and nothing else.

const { classifyWho, tagOf } = require('./routing-report');

// ---------------------------------------------------------------- the Lua table syntax

// Lua strings are bytes. The text is read as bytes (one character for each byte), and each string is turned back
// from UTF-8 when it is complete, so a "\226\128\162" escape and a raw "•" read the same.
function toBytes(text) {
	if (Buffer.isBuffer(text)) return text.toString('latin1');
	return Buffer.from(String(text), 'utf8').toString('latin1');
}

const ESCAPES = { n: '\n', t: '\t', r: '\r', a: '\x07', b: '\b', f: '\f', v: '\v', '\\': '\\', '"': '"', "'": "'", '\n': '\n' };

function parseSavedVariables(input) {
	const src = toBytes(input);
	let i = 0;
	const fail = (what) => {
		throw new Error(`saved variables: ${what} at byte ${i}`);
	};

	function skip() {
		for (;;) {
			const c = src[i];
			if (c === ' ' || c === '\t' || c === '\r' || c === '\n') i++;
			else if (c === '-' && src[i + 1] === '-') {
				if (src[i + 2] === '[' && src[i + 3] === '[') {
					const end = src.indexOf(']]', i + 4);
					i = end < 0 ? src.length : end + 2;
				} else {
					const end = src.indexOf('\n', i);
					i = end < 0 ? src.length : end + 1;
				}
			} else if (c === '\uFEFF' || (c === '\xEF' && src[i + 1] === '\xBB' && src[i + 2] === '\xBF')) {
				i += c === '\uFEFF' ? 1 : 3;
			} else return;
		}
	}

	function string() {
		const quote = src[i++];
		let out = '';
		while (i < src.length && src[i] !== quote) {
			let c = src[i++];
			if (c === '\\') {
				c = src[i++];
				if (c >= '0' && c <= '9') {
					let digits = c;
					while (digits.length < 3 && src[i] >= '0' && src[i] <= '9') digits += src[i++];
					out += String.fromCharCode(Number(digits) & 255);
				} else if (c === '\r') {
					if (src[i] === '\n') i++;
					out += '\n';
				} else if (c in ESCAPES) out += ESCAPES[c];
				else out += c;
			} else {
				out += c;
			}
		}
		if (src[i] !== quote) fail('an unclosed string');
		i++;
		return Buffer.from(out, 'latin1').toString('utf8');
	}

	function number() {
		const m = /^-?(?:0[xX][0-9a-fA-F]+|(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?|inf|nan)/.exec(src.slice(i, i + 64));
		if (!m) fail('a value');
		i += m[0].length;
		const t = m[0].replace(/^-/, '');
		const n = t === 'inf' ? Infinity : t === 'nan' ? NaN : Number(t);
		return m[0].startsWith('-') ? -n : n;
	}

	function word() {
		const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(src.slice(i, i + 256));
		return m ? m[0] : null;
	}

	function value() {
		skip();
		const c = src[i];
		if (c === '{') return table();
		if (c === '"' || c === "'") return string();
		const w = word();
		if (w === 'true' || w === 'false' || w === 'nil') {
			i += w.length;
			return w === 'true' ? true : w === 'false' ? false : null;
		}
		return number();
	}

	// A table with only the keys 1..n reads as an array; any other key makes it an object (array keys as "1", "2").
	function table() {
		i++;
		const list = [];
		const keyed = new Map();
		for (;;) {
			skip();
			if (src[i] === '}') {
				i++;
				break;
			}
			let key = null;
			if (src[i] === '[') {
				i++;
				key = value();
				skip();
				if (src[i] !== ']') fail('"]"');
				i++;
				skip();
				if (src[i] !== '=') fail('"="');
				i++;
			} else {
				const w = word();
				const save = i;
				if (w && w !== 'true' && w !== 'false' && w !== 'nil') {
					i += w.length;
					skip();
					if (src[i] === '=') {
						i++;
						key = w;
					} else i = save;
				}
			}
			const v = value();
			if (key === null) list.push(v);
			else keyed.set(key, v);
			skip();
			if (src[i] === ',' || src[i] === ';') i++;
			else if (src[i] !== '}') fail('"," or "}"');
		}
		for (const [k, v] of keyed) {
			if (typeof k === 'number' && Number.isInteger(k) && k === list.length + 1) list.push(v);
			else if (typeof k === 'number' && Number.isInteger(k) && k >= 1 && k <= list.length) list[k - 1] = v;
		}
		const rest = [...keyed].filter(([k]) => !(typeof k === 'number' && Number.isInteger(k) && k >= 1 && k <= list.length));
		if (!rest.length) return list;
		const obj = {};
		list.forEach((v, n) => (obj[n + 1] = v));
		for (const [k, v] of rest) obj[k] = v;
		return obj;
	}

	const out = {};
	for (;;) {
		skip();
		if (i >= src.length) break;
		const name = word();
		if (!name) fail('a variable name');
		i += name.length;
		skip();
		if (src[i] !== '=') fail('"="');
		i++;
		out[name] = value();
	}
	return out;
}

// ---------------------------------------------------------------- sessions

function isSessionLog(text) {
	return /(^|\n)\s*HopHopQuestSessionLogDB\s*=/.test(String(text).slice(0, 4096));
}

const asList = (v) => (Array.isArray(v) ? v : v && typeof v === 'object' ? Object.keys(v).filter((k) => /^\d+$/.test(k)).sort((a, b) => a - b).map((k) => v[k]) : []);

function readEvent(line) {
	const m = /^(\d+)\t(\d\d:\d\d:\d\d)\t(\w+)\t(.*)$/s.exec(String(line));
	return m ? { wall: Number(m[1]), time: m[2], kind: m[3], text: m[4] } : null;
}

function readSessions(text) {
	const db = parseSavedVariables(text).HopHopQuestSessionLogDB;
	if (!db || typeof db !== 'object') return [];
	return asList(db.sessions).map((s) => ({
		started: s.started || null,
		ended: s.ended || null,
		build: s.build || 'unknown',
		version: s.version || null,
		who: s.who || null,
		level: s.level || null,
		dropped: { events: (s.dropped && s.dropped.events) || 0, snapshots: (s.dropped && s.dropped.snapshots) || 0 },
		events: asList(s.events).map(readEvent).filter(Boolean),
		snapshots: asList(s.snapshots).map((p) => ({ at: p.at || null, time: p.clock || null, why: p.why || null, ms: p.ms == null ? null : p.ms, text: String(p.text || '') })),
	}));
}

// ---------------------------------------------------------------- one report for a whole session

const BLOCKS = [
	{ kind: 'arrow', header: 'Arrow changes', none: 'Arrow changes: none since the game loaded' },
	{ kind: 'guide', header: 'Guide changes', none: 'Guide changes: none since the game loaded' },
	{ kind: 'step', header: 'Step changes', none: 'Step changes: none since the game loaded' },
];

// The lines of a block: its header line and the indented lines under it.
function blockRange(lines, header) {
	const start = lines.findIndex((l) => l.startsWith(`${header}, oldest first`) || l.startsWith(`${header}: none`));
	if (start < 0) return null;
	let end = start + 1;
	while (end < lines.length && /^\s{2,}\S/.test(lines[end])) end++;
	return { start, end };
}

function changeLines(events, end) {
	return events.map((e) => {
		const ago = Math.max(0, end - e.wall);
		return `  ${e.time} (${ago < 2 ? 'just now' : `${ago} s ago`}) · ${e.text}`;
	});
}

// "guide changes: 3 by you, 2 by the addon on its own" from the timeline's own words.
function tally(events) {
	const n = { you: 0, addon: 0 };
	for (const e of events) n[classifyWho(e.text) === 'you' ? 'you' : 'addon']++;
	const parts = [];
	if (n.you) parts.push(`${n.you} by you`);
	if (n.addon) parts.push(`${n.addon} by the addon on its own`);
	return parts.join(', ') || 'none';
}

function sessionReport(session) {
	const last = session.snapshots[session.snapshots.length - 1];
	if (!last) return '';
	const lines = last.text.replace(/\r/g, '').split('\n');
	const end = Math.max(last.at || 0, ...session.events.map((e) => e.wall));
	// A tagged report (2026-12-10 on) is read to its last block: a block added here gets tags of its own.
	const tagged = lines.some((l) => tagOf(l));
	const dropped = session.dropped.events ? `, the oldest ${session.dropped.events} timeline lines dropped` : '';
	for (const b of BLOCKS) {
		const events = session.events.filter((e) => e.kind === b.kind);
		const range = blockRange(lines, b.header);
		const block = events.length ? [`${b.header}, oldest first (the whole session${dropped}):`, ...changeLines(events, end)] : [b.none];
		if (range) lines.splice(range.start, range.end - range.start, ...block);
		else if (tagged) lines.push(`[begin ${b.kind}-changes]`, ...block, `[end ${b.kind}-changes]`);
		else lines.push(...block);
	}
	const moved = lines.findIndex((l) => l.startsWith('Who moved things: '));
	const movedLine = `Who moved things: guide changes: ${tally(session.events.filter((e) => e.kind === 'guide'))} · step changes: ${tally(session.events.filter((e) => e.kind === 'step'))}`;
	if (moved >= 0) lines[moved] = movedLine;
	return lines.join('\n');
}

function timelineText(session) {
	const head = [
		`Session ${session.started ? new Date(session.started * 1000).toISOString().replace('T', ' ').slice(0, 16) + ' UTC' : '(no start time)'} · build ${session.build} · HopHopQuest ${session.version || '?'} · ${session.who || '?'} · level ${session.level || '?'}`,
		`${session.events.length} timeline lines, ${session.snapshots.length} routing reports${session.dropped.events || session.dropped.snapshots ? ` (dropped for size: ${session.dropped.events} lines, ${session.dropped.snapshots} reports)` : ''}`,
		'',
	];
	return [...head, ...session.events.map((e) => `${e.time} ${e.kind.padEnd(8)} ${e.text}`)].join('\n');
}

// The routing reports a file holds, for the tools that read reports (score-report.js, check-report.js): a pasted
// report as it is, or one report for each session of the session log's saved file (sessionReport). opts.session (from
// 1) takes one session; opts.build and opts.label pass through, and a session's own build stamp fills a missing build.
// -> [{ text, build, label, head }] where head names the session (null for a pasted report) and text is null for a
// session that kept no routing report.
function reportsIn(input, opts = {}) {
	const text = Buffer.isBuffer(input) ? input.toString('utf8') : String(input);
	if (!isSessionLog(text)) return [{ text, build: opts.build, label: opts.label, head: null }];
	const sessions = readSessions(input);
	const out = [];
	sessions.forEach((s, i) => {
		if (opts.session != null && Number(opts.session) !== i + 1) return;
		const started = s.started ? new Date(s.started * 1000).toISOString().slice(0, 16).replace('T', ' ') : 'unknown';
		const head = `Session ${i + 1} of ${sessions.length} · started ${started} UTC · ${s.events.length} timeline lines · ${s.snapshots.length} routing reports`;
		if (!s.snapshots.length) {
			out.push({ text: null, head: `${head} · no routing report to score` });
			return;
		}
		const stamp = s.build && s.build !== 'dev' && s.build !== 'unknown' ? s.build : undefined;
		out.push({ text: sessionReport(s), build: opts.build || stamp, label: opts.label || `session ${started}`, head });
	});
	if (!out.length) throw new Error(opts.session != null ? `no session ${opts.session} in the file (it holds ${sessions.length})` : 'the session log holds no session');
	return out;
}

module.exports = { parseSavedVariables, readSessions, sessionReport, timelineText, isSessionLog, reportsIn };
