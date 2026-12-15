'use strict';
// Reads a pasted routing report (the text that /hophopquest routing or the guide menu's "Copy routing report" gives,
// written by addon/HopHopQuest/UI/RoutingReport*.lua) into plain data. Tools that score or replay a report use this
// one reader, so none of them parses the text again.
//
//   const { parseReport } = require('./lib/routing-report');
//   const r = parseReport(text);   // r.who, r.guide, r.step, r.arrow, r.changes.arrow, r.nextStop, r.course ...
//
// The reader never throws on a missing line: a field the report lacks is null, false or an empty list. A report
// from an older or newer build reads as far as its lines match. `r.lines` holds every line, so a caller can look
// for a line this reader does not know.

const CLASSES = ['Death Knight', 'Demon Hunter', 'Warrior', 'Paladin', 'Hunter', 'Rogue', 'Priest', 'Shaman', 'Mage', 'Warlock', 'Monk', 'Druid', 'Evoker'];

// "7:41" or "1:02:03" or "12" -> seconds.
function clockSeconds(text) {
	if (text == null) return null;
	const parts = String(text).trim().split(':');
	if (!parts.length || parts.length > 3 || parts.some((p) => !/^\d+$/.test(p))) return null;
	return parts.reduce((sum, p) => sum * 60 + Number(p), 0);
}

// "92 s ago", "5:12 ago", "just now" -> seconds (null when the text is none of these).
function agoSeconds(text) {
	if (/^just now$/i.test(text)) return 0;
	let m = /^(\d+) s ago$/.exec(text);
	if (m) return Number(m[1]);
	m = /^(\d+(?::\d+){1,2}) ago$/.exec(text);
	return m ? clockSeconds(m[1]) : null;
}

// A tag line of the report (addon/HopHopQuest/UI/RoutingReport.lua, RR.Block): "[begin arrow]" or "[end arrow]".
const TAG = /^\[(begin|end) ([a-z0-9-]+)\]$/;

function tagOf(line) {
	const m = TAG.exec(line);
	return m ? { word: m[1], tag: m[2] } : null;
}

// Cuts the report out of a pasted message: from the title line to the end of the Log block, or in a tagged report to
// the first line outside every block after a block. Words around it are dropped.
function reportLines(text) {
	const all = String(text).replace(/\r/g, '').split('\n');
	// rename:keep-start
	// Reports saved before the rename open with the old name (the player's saved reports and the project's scorecard log).
	let first = all.findIndex((l) => /^\s*(?:Polestar|HopHopQuest) routing report\s*$/.test(l));
	// rename:keep-end
	if (first < 0) first = 0;
	const out = [];
	let inLog = false;
	let inBlock = false;
	let tagged = false;
	for (let i = first; i < all.length; i++) {
		const line = all[i].replace(/\s+$/, '');
		const tag = tagOf(line);
		if (tag) {
			tagged = true;
			inBlock = tag.word === 'begin';
			if (!inBlock) inLog = false;
			out.push(line);
			continue;
		}
		if (tagged && !inBlock) break;
		if (inLog && !line.startsWith('>')) break;
		if (/^Log:$/.test(line) && !tagged) inLog = true;
		out.push(line);
	}
	return out;
}

// The tagged blocks of a report's lines: { tag: [lines without the tag lines] }. A report from before the tags (or a
// block cut off by the paste) gives what it has; a tag that comes twice keeps its lines together.
function reportBlocks(lines) {
	const blocks = {};
	let open = null;
	for (const line of lines) {
		const tag = tagOf(line);
		if (tag) {
			open = tag.word === 'begin' ? tag.tag : null;
			if (open && !blocks[open]) blocks[open] = [];
		} else if (open) {
			blocks[open].push(line);
		}
	}
	return blocks;
}

// The lines under a header line that are indented (the report indents a block by two spaces).
function blockAfter(lines, index) {
	const out = [];
	for (let i = index + 1; i < lines.length && /^\s{2,}\S/.test(lines[i]); i++) out.push(lines[i]);
	return out;
}

function findIndex(lines, prefix) {
	return lines.findIndex((l) => l.startsWith(prefix));
}

function field(lines, prefix) {
	const i = findIndex(lines, prefix);
	return i < 0 ? null : lines[i].slice(prefix.length).trim();
}

function num(text) {
	const n = Number(text);
	return Number.isFinite(n) ? n : null;
}

// What kind of arrow target a change line names.
function classifyKind(text) {
	const t = String(text || '').toLowerCase();
	if (t.startsWith('no arrow')) return 'none';
	if (t.startsWith("the guide's own")) return 'guide';
	if (t.startsWith('your own waypoint')) return 'waypoint';
	if (t.startsWith('a point set')) return 'point';
	// Builds before 2026-12-03 wrote "an objective the arrow took"; the window calls it On the way.
	if (t.startsWith('an objective') || t.startsWith('an on the way')) return 'objective';
	if (t.startsWith('a trip')) return 'trip';
	if (t.includes('corpse') || t.includes('held on a point')) return 'held';
	if (t.includes('row') || t.includes('click') || t.includes('waypoint') || t.includes('picked')) return 'picked';
	return 'other';
}

// Who made a change: "set by you (a click)" or "the addon on its own". -> 'you' | 'addon' | 'other'
function classifyWho(text) {
	const t = String(text || '').toLowerCase();
	if (/\bby you\b|\byou \(/.test(t)) return 'you';
	if (/the addon on its own|\bby the addon\b/.test(t)) return 'addon';
	return 'other';
}

// One line of "Arrow changes", "Guide changes" or "Step changes":
//   03:35:53 (92 s ago) · <what> · ...
function parseChange(line, kind) {
	const m = /^\s*(\d\d):(\d\d):(\d\d) \(([^)]*)\) · (.*)$/.exec(line);
	if (!m) return null;
	const clock = Number(m[1]) * 3600 + Number(m[2]) * 60 + Number(m[3]);
	const parts = m[5].split(' · ');
	const change = { time: `${m[1]}:${m[2]}:${m[3]}`, clock, ago: agoSeconds(m[4]), text: m[5] };
	const set = /set by (.*?)(?: via |$)/.exec(m[5]);
	if (kind === 'arrow') {
		change.what = parts[0];
		change.kind = classifyKind(parts[0]);
		const stepAt = parts.findIndex((p, i) => i > 0 && /^step -?\d+/.test(p));
		change.target = parts.slice(1, stepAt < 0 ? parts.length : stepAt).filter((p) => !/^(because|set by)\b/.test(p)).join(' · ');
		const step = stepAt < 0 ? null : /^step (-?\d+)(?: \(guide step (-?\d+)\))?/.exec(parts[stepAt]);
		change.step = step ? Number(step[1]) : null;
		change.guideStep = step && step[2] != null ? Number(step[2]) : null;
		const because = parts.find((p) => p.startsWith('because '));
		change.because = because ? because.slice(8) : null;
		change.who = classifyWho(set ? set[1] : '');
	} else {
		// The part that names who (a reason, "because ...", can follow it, and a repeat count).
		const by = parts.find((p) => /^(you \(|the addon on its own)/.test(p));
		change.who = classifyWho(set ? set[1] : by || parts[parts.length - 1]);
	}
	return change;
}

// Moves the clock of a list of changes past midnight, so each time is later than the one before.
function unwrap(changes) {
	let day = 0;
	let last = -1;
	for (const c of changes) {
		if (last >= 0 && c.clock + day * 86400 < last - 43200) day++;
		c.at = c.clock + day * 86400;
		last = c.at;
	}
}

function parseChanges(lines, header, kind) {
	const i = findIndex(lines, header);
	if (i < 0) return [];
	const out = blockAfter(lines, i).map((l) => parseChange(l, kind)).filter(Boolean);
	unwrap(out);
	return out;
}

// "Who moved things: guide changes: 1 by you (a click) · step changes: 1 by the addon on its own"
function parseMoved(text) {
	const out = { guide: { you: 0, addon: 0, other: 0 }, step: { you: 0, addon: 0, other: 0 } };
	if (!text) return out;
	for (const part of text.split(' · ')) {
		const m = /^(guide|step) changes: (.*)$/.exec(part.trim());
		if (!m) continue;
		for (const piece of m[2].split(/,\s*/)) {
			const n = /^(\d+) by (.*)$/.exec(piece.trim());
			if (n) out[m[1]][classifyWho(`by ${n[2]}`)] += Number(n[1]);
		}
	}
	return out;
}

function parseWeighed(lines) {
	const i = lines.findIndex((l) => l.startsWith('Next stop weighed'));
	if (i < 0) return null;
	const head = lines[i];
	const agoM = /\((\d+ s ago|\d+(?::\d+){1,2} ago|just now)\)/.exec(head);
	const level = /level (\d+)/.exec(head);
	const built = /(\d+) places built, (\d+) ranked/.exec(head);
	const places = [];
	for (const l of blockAfter(lines, i)) {
		const m = /^\s*(\d+)\. (.+?) \((zone|hub|dungeon|the guide for your level [^)]*)(?:, in ([^)]+))?\) · trip (\d+) s \+ work (\d+) s = ([\d.]+) min · (\d+) quests?(?: · quests [^·]+)? · ([\d.]+)% of a level · ([\d.]+)% a minute · (chosen|lost|stay): (.*)$/.exec(l);
		if (m) {
			// The guide for the level (Places.LevelGuide) is a row of type "guide".
			places.push({ rank: Number(m[1]), name: m[2], type: m[3].startsWith('the guide') ? 'guide' : m[3], zone: m[4] || null, tripSeconds: Number(m[5]), workSeconds: Number(m[6]), minutes: Number(m[7]), quests: Number(m[8]), levelPct: Number(m[9]), rate: Number(m[10]), outcome: m[11], note: m[12], questIds: questIdsOf(l) });
		}
	}
	return { ago: agoM ? agoSeconds(agoM[1]) : null, level: level ? Number(level[1]) : null, built: built ? Number(built[1]) : null, ranked: built ? Number(built[2]) : null, places };
}

// The quest ids a Next stop row names ("· quests 5725, 5726 and 3 more"; a build before the ids has none): [] when absent.
function questIdsOf(line) {
	const m = / · quests ([\d, ]+?)(?: and \d+ more)? · /.exec(line);
	return m ? m[1].split(',').map((x) => Number(x.trim())).filter(Boolean) : [];
}

function parseDecisions(lines) {
	const i = findIndex(lines, 'Course decisions:');
	if (i < 0) return [];
	const out = [];
	for (const l of blockAfter(lines, i)) {
		const m = /^ {2}(\d\d:\d\d:\d\d) (.*)$/.exec(l);
		if (m) {
			const kept = /^(\w+) kept: (.*?)(?: \((\d+) polls? in a row\))?$/.exec(m[2]);
			out.push({ time: m[1], text: m[2], who: m[2].split(' ')[0], kept: Boolean(kept), reason: kept ? kept[2] : null, polls: kept ? Number(kept[3] || 1) : null, detail: [] });
		} else if (out.length) {
			out[out.length - 1].detail.push(l.trim());
		}
	}
	return out;
}

function parseStep(lines) {
	const i = lines.findIndex((l) => /^Step \d+ of \d+/.test(l));
	if (i < 0) return null;
	const m = /^Step (\d+) of (\d+)(?: \(guide step (-?\d+)\))?: (.*)$/.exec(lines[i]);
	if (!m) return null;
	const goals = [];
	for (let j = i + 1; j < lines.length && !/^Arrow:/.test(lines[j]); j++) {
		const g = /^\[(x|>| )\] (.*)$/.exec(lines[j]);
		if (g) goals.push({ state: g[1] === 'x' ? 'done' : g[1] === '>' ? 'now' : 'todo', text: g[2] });
	}
	return { n: Number(m[1]), of: Number(m[2]), guideStep: m[3] != null ? Number(m[3]) : null, title: m[4], goals };
}

function parseQuestLog(lines) {
	const text = field(lines, 'Quest log ');
	if (!text) return null;
	const m = /^(\d+)\/(\d+): (.*)$/.exec(text);
	if (!m) return null;
	const entries = [];
	for (const piece of m[3].split(/,\s*/)) {
		const q = /^(\d+) (done|(\d+)\/(\d+))$/.exec(piece.trim());
		if (q) entries.push({ id: Number(q[1]), done: q[2] === 'done' || (q[3] === q[4] && Number(q[4]) > 0), have: q[3] == null ? null : Number(q[3]), need: q[4] == null ? null : Number(q[4]) });
	}
	return { used: Number(m[1]), cap: Number(m[2]), entries, cut: /\.\.\.\s*$/.test(m[3]) };
}

// "Finished quests: 9 · ids and ranges" and the indented lines under it: "1-3, 9, 12-14".
function parseFinished(lines) {
	const i = lines.findIndex((l) => l.startsWith('Finished quests: '));
	if (i < 0) return null;
	const m = /^Finished quests: (\d+)/.exec(lines[i]);
	if (!m) return { count: null, ids: [] };
	const ids = [];
	for (const l of blockAfter(lines, i)) {
		for (const piece of l.split(',')) {
			const r = /^\s*(\d+)(?:-(\d+))?\s*$/.exec(piece);
			if (!r) continue;
			const [a, b] = [Number(r[1]), Number(r[2] || r[1])];
			for (let q = a; q <= b && q - a < 100000; q++) ids.push(q);
		}
	}
	return { count: Number(m[1]), ids };
}

function parseIdentity(lines) {
	const i = lines.findIndex((l) => /^.+ · level \d+ \(\d+%\)/.test(l));
	if (i < 0) return null;
	const m = /^(.+?) · level (\d+) \((\d+)%\)(?: · (.*))?$/.exec(lines[i]);
	const words = m[1];
	const cls = CLASSES.find((c) => words.endsWith(c)) || words.split(' ').slice(-1)[0];
	return { race: words.slice(0, words.length - cls.length).trim() || null, class: cls, level: Number(m[2]), levelPct: Number(m[3]), faction: m[4] || null };
}

function parseSession(lines) {
	const m = /^(\d+(?::\d+){1,2}) long · (\d+) XP · (\d+) quests? · (\d+) kills?/.exec(field(lines, 'Session: ') || '');
	return m ? { seconds: clockSeconds(m[1]), xp: Number(m[2]), quests: Number(m[3]), kills: Number(m[4]) } : null;
}

function parseErrors(lines) {
	const i = findIndex(lines, 'Errors:');
	if (i < 0) return null;
	if (/^Errors: none/.test(lines[i])) return { count: 0, lines: [] };
	const list = blockAfter(lines, i).map((l) => l.trim());
	const count = list.reduce((sum, l) => sum + (Number((/^(\d+)x /.exec(l) || [])[1]) || 1), 0);
	return { count: count || 1, lines: list };
}

function parseLog(lines) {
	// The tagged report's header reads "Log: the last 40 debug lines, ..."; older reports "Log:".
	const i = lines.findIndex((l) => l === 'Log:' || l.startsWith('Log: the last '));
	if (i < 0) return [];
	const out = [];
	for (let j = i + 1; j < lines.length && lines[j].startsWith('>'); j++) {
		const m = /^> (\d\d:\d\d:\d\d) (.*)$/.exec(lines[j]);
		if (m) out.push({ time: m[1], text: m[2] });
	}
	return out;
}

function parseSeconds(text) {
	const m = /(\d+) s \(\d+:\d\d\)/.exec(text || '');
	return m ? Number(m[1]) : null;
}

// The map id of the first "(map 1440 @71.10,68.10" in a text.
function parseMap(text) {
	const m = /\(map (\d+) @/.exec(text || '');
	return m ? Number(m[1]) : null;
}

function parseYards(text) {
	const m = /(\d+) yd/.exec(text || '');
	return m ? Number(m[1]) : null;
}

function parseReport(text) {
	const lines = reportLines(text);
	const get = (prefix) => field(lines, prefix);

	const arrowTarget = get('Arrow target: ');
	const guideGoalText = get('Guide goal: ');
	const farther = /the arrow's target is (\d+) s (farther|closer)/.exec(lines.join('\n'));
	const stamp = get('Build stamp: ');
	const trip = get('Trip: ');
	const tripTarget = get('Trip target: ');
	const standing = get('Course standing: ');
	const guideCheck = get('Next stop guide check: ');
	const look = get('Next stop latest look: ');
	// rename:keep-start
	const version = /^(?:Polestar|HopHopQuest) (\S+(?: \w+)?) · client (\S+(?: \(\d+\))?) · (\S+)$/.exec(lines.find((l) => /^(?:Polestar|HopHopQuest) \S+.* · client /.test(l)) || '');
	// rename:keep-end
	const guideLine = /^(.*) \(([\w/.-]+)\)(?: · pack (.*))?$/.exec(get('Guide: ') || '');
	const where = /^(.*?) · map (\d+) @([\d.]+),([\d.]+)/.exec(get('Where: ') || '');

	const arrowChanges = parseChanges(lines, 'Arrow changes, oldest first', 'arrow');
	const guideChanges = parseChanges(lines, 'Guide changes, oldest first', 'guide');
	const stepChanges = parseChanges(lines, 'Step changes, oldest first', 'step');

	// The moment the report was made, as a time of day. Each change says how long ago it was. The newest change
	// has the least rounding, so its time plus its age is the best guess.
	const dated = [...arrowChanges, ...guideChanges, ...stepChanges].filter((c) => c.ago != null).sort((a, b) => a.ago - b.ago || b.at - a.at);
	const reportAt = dated.length ? dated[0].at + dated[0].ago : null;

	const guideCheckM = /is (\d+) s away; the card stays quiet when it is under (\d+) s/.exec(guideCheck || '');

	return {
		lines,
		blocks: reportBlocks(lines),
		title: lines[0] || null,
		build: version ? { version: version[1], client: version[2], locale: version[3], stamp: stamp && stamp !== 'unknown' && stamp !== 'dev' ? stamp : null } : null,
		finishedQuests: parseFinished(lines),
		who: parseIdentity(lines),
		guide: guideLine ? { title: guideLine[1], key: guideLine[2], pack: guideLine[3] || null } : null,
		step: parseStep(lines),
		where: where ? { place: where[1], map: Number(where[2]), x: Number(where[3]), y: Number(where[4]) } : null,
		arrow: {
			source: get('Arrow source: '),
			none: !arrowTarget || /^none\b/.test(arrowTarget),
			target: arrowTarget,
			state: get('Arrow state: '),
			seconds: parseSeconds(arrowTarget),
			yards: parseYards(arrowTarget),
			offGuide: lines.some((l) => l.startsWith("The arrow is NOT on the guide's goal")),
			farther: farther ? (farther[2] === 'farther' ? 1 : -1) * Number(farther[1]) : null,
		},
		guideGoal: { none: !guideGoalText || /^none\b/.test(guideGoalText), text: guideGoalText, seconds: parseSeconds(guideGoalText), yards: parseYards(guideGoalText), map: parseMap(guideGoalText) },
		trip: trip ? { text: trip, target: tripTarget, seconds: parseSeconds(tripTarget), map: parseMap(tripTarget), startedAgo: agoSeconds(get('Trip started: ') || '') } : null,
		changes: { arrow: arrowChanges, guide: guideChanges, step: stepChanges },
		// A report the session log built from a whole session (tools/lib/session-log.js): its change blocks hold every
		// change, not the last 16.
		wholeSession: lines.some((l) => /^Arrow changes, oldest first \(the whole session/.test(l)),
		moved: parseMoved(get('Who moved things: ')),
		reportAt,
		nextStop: {
			on: /^on\b/.test(get('Next stop: ') || ''),
			fastestXp: /(?:Fastest XP|Autopilot) on/.test(get('Next stop: ') || ''),
			look,
			cardShown: /\bcard shown\b/.test(look || ''),
			lookAgo: look ? agoSeconds(look.split(' · ')[0]) : null,
			guideCheck: guideCheckM ? { seconds: Number(guideCheckM[1]), quiet: Number(guideCheckM[2]) } : null,
			trip: get('Next stop trip: '),
			weighed: parseWeighed(lines),
		},
		course: {
			standing,
			past: /\bis past at level\b/.test(standing || ''),
			// Above the guide's top level (a guide "past" at its own top level is still in range): { level, lo, top } | null.
			above: (() => {
				const m = /is (?:past|outgrown) at level (\d+) \(guide levels (\d+) to (\d+)\)/.exec(standing || '');
				return m && Number(m[1]) > Number(m[3]) ? { level: Number(m[1]), lo: Number(m[2]), top: Number(m[3]) } : null;
			})(),
			leads: ((/leads here: (.*)$/.exec(standing || '') || [])[1]) || null,
			head: get('Course head: '),
			decisions: parseDecisions(lines),
		},
		session: parseSession(lines),
		xpEvents: (() => { const m = /^(\d+) XP events? heard/.exec(get('XP counters: ') || ''); return m ? Number(m[1]) : null; })(),
		levelPace: get('Level pace: '),
		guidePace: get('Guide pace: '),
		advice: get('Advice: '),
		questLog: parseQuestLog(lines),
		errors: parseErrors(lines),
		log: parseLog(lines),
	};
}

module.exports = { parseReport, reportLines, reportBlocks, tagOf, clockSeconds, agoSeconds, classifyKind, classifyWho, CLASSES };
