'use strict';
// Builds a simulator start from a pasted routing report (docs/BENCH.md, Replay). The start is the character as the
// report found it: its race, class and level, the quests it has finished, its quest log and where it stood. The
// bench plays it in the engine-bench.rs replay case (BENCH_REPLAY names the JSON this file makes).
//
//   const { replayStart } = require('./lib/replay');
//   const { start, problems, notes } = replayStart(parseReport(text), { levelXp, open: 'own' });
//
// A report that lacks a fact the replay needs gives `problems` and no start. A fact that the report only
// approximates (a quest log line holds one count, not one for each objective) goes in `notes`.

const path = require('node:path');
const fs = require('node:fs');

const LEVELS_LUA = path.join(__dirname, '..', '..', 'addon', 'HopHopQuest', 'Core', 'Levels.lua');
const CLASSES = ['WARRIOR', 'PALADIN', 'HUNTER', 'ROGUE', 'PRIEST', 'SHAMAN', 'MAGE', 'WARLOCK', 'DRUID'];
const RACES = ['Human', 'Dwarf', 'Gnome', 'NightElf', 'Orc', 'Undead', 'Tauren', 'Troll'];

// XP from level L to L + 1 (index L - 1), read from the addon's own table so the replay and the addon agree.
function levelXp(text = fs.readFileSync(LEVELS_LUA, 'utf8')) {
	const m = /local LEVEL_XP = \{([^}]*)\}/.exec(text);
	if (!m) throw new Error('Levels.lua has no LEVEL_XP table');
	return m[1].split(',').map((n) => n.trim()).filter(Boolean).map(Number);
}

// "Night Elf" -> "NightElf"; null when the race is not one the simulator plays.
const raceOf = (text) => RACES.find((r) => r === String(text || '').replace(/\s+/g, '')) || null;

function replayStart(report, opts = {}) {
	const problems = [];
	const notes = [];
	const who = report.who;
	if (!who) problems.push('the report has no line with the race, class and level');
	const race = who && raceOf(who.race);
	const cls = who && String(who.class || '').toUpperCase().replace(/\s+/g, '');
	if (who && !race) problems.push(`the simulator does not play the race "${who.race}"`);
	if (who && !CLASSES.includes(cls)) problems.push(`the simulator does not play the class "${who.class}"`);
	if (!report.guide) problems.push('the report has no guide line');
	if (!report.where) problems.push('the report has no "Where" line');
	const finished = report.finishedQuests;
	if (!finished || !finished.ids.length) problems.push('the report lists no finished quests (a build from before the "Finished quests" line, or a client without the call): ask for a newer report');
	if (problems.length) return { start: null, problems, notes };

	const table = opts.levelXp || levelXp();
	const xpMax = table[who.level - 1] || table[table.length - 1];
	const log = (report.questLog ? report.questLog.entries : []).map((e) => {
		const lines = e.done ? [[1, 1, 'event']] : e.need ? [[e.have || 0, e.need, 'event']] : [];
		return { q: e.id, title: `Quest ${e.id}`, lines, pre: [] };
	});
	if (report.questLog && report.questLog.cut) notes.push('the quest log line was cut: the replay has only the quests the report shows');
	if (log.some((e) => e.lines.length)) notes.push('a quest log line holds one count for a quest, so the replay gives each quest one objective');
	if (!report.build || !report.build.stamp) notes.push('the report names no build');
	if (finished.count != null && finished.count !== finished.ids.length) notes.push(`the report says ${finished.count} finished quests and lists ${finished.ids.length}`);
	notes.push('no hearthstone inn, flight masters or items are in a report: the replay starts without them');

	const name = `replay-${race.toLowerCase()}-${cls.toLowerCase()}-${who.level}`;
	return {
		start: {
			name, race, class: cls, level: who.level, open: opts.open === 'login' ? 'login' : 'own',
			snap: {
				level: who.level, xp: Math.round((who.levelPct / 100) * xpMax), xpMax,
				map: report.where.map, x: report.where.x, y: report.where.y,
				done: finished.ids, log, items: [], known: [], recent: [], guide: report.guide.key,
			},
		},
		problems,
		notes,
	};
}

module.exports = { replayStart, levelXp, raceOf };
