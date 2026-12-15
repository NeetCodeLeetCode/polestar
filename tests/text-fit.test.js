'use strict';
// Text stays inside its window. Every scene of `node tools/hophopquest.js
// preview` that shows one of HopHopQuest's windows (the guide window, the hub on
// each section, Options on every page and tab, the welcome, What's new, the
// ground trail's introduction, the
// route choice, the rare alert, the alert banner's notice, the report window
// and the copy window) is laid out through the preview's frame dump, in Open
// Sans, the game font and Inter, and every visible string is checked against
// its window's edges and the frames that clip it. What's new is also laid
// out in every shipped language, each note's line on two lines at most.
//
// In game the client's font sets text about 13% wider than the preview's
// Inter metrics predict, so every glyph is measured 15% wider than the
// preview draws it, by the Lua (GetStringWidth: what the UI sizes and fits
// by at runtime) and by the check alike. A string bound in width (two
// anchors or SetWidth) is cut or wrapped by the client, so only its box has
// to fit; a wrapping one may grow in height, and outside a scroll area that
// growth has to fit too.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');
const { command, tool } = require('./helpers/commands');
const [P, skipPreviewCmd] = command('preview');
const [fitMod, skipFit] = tool('preview/fit.js');
const { audit, describe, fontsFor, PASSES, interfaceFile, localeCodepoints, localeLua } = fitMod || {};
const [renderMod, skipRender] = tool('preview/render.js');
const { resolve, wrap } = renderMod || {};
const skip = skipPreviewCmd || skipFit || skipRender;
const { LOCALES } = require('../tools/lib/i18n/locales');

const SLACK = 1.15;
const WINDOWS = new Set(['HopHopQuestGuideFrame', 'HopHopQuestOptions', 'HopHopQuestPicker', 'HopHopQuestWelcome', 'HopHopQuestWhatsNew', 'HopHopQuestTrailIntro', 'HopHopQuestRouteChoice', 'HopHopQuestMenu', 'HopHopQuestRareToast', 'HopHopQuestAlert', 'HopHopQuestReport', 'HopHopQuestCopy', 'HopHopQuestTetrisFrame']);

// The preview's fonts, every advance SLACK times wider.
const fonts = fitMod ? fontsFor(SLACK) : {};
const prelude = P ? P.metricsLua(fonts) : '';

function auditPanels(label, panels) {
	const found = [];
	try {
		panels.forEach((p, i) => {
			for (const [font, prefix] of PASSES) {
				const dump = P.dumpPanel({ ...p, script: prefix + p.script }, prelude);
				for (const f of audit(dump, p.roots, fonts, ['window'])) found.push(`${label} #${i + 1} (${font}): ${describe(f)}`);
			}
		});
	} finally {
		P.cleanupPacks();
	}
	return found;
}

const windowed = P ? P.SCENES.filter((s) => s.panels.every((p) => p.roots.every((r) => WINDOWS.has(r)))) : [];

test('the audit covers the hub, Options, the guide window, the welcome and Tetris', { skip: skip }, () => {
	const roots = new Set(windowed.flatMap((s) => s.panels.flatMap((p) => p.roots)));
	for (const r of ['HopHopQuestGuideFrame', 'HopHopQuestOptions', 'HopHopQuestPicker', 'HopHopQuestWelcome', 'HopHopQuestTetrisFrame']) assert.ok(roots.has(r), r);
	assert.equal(P.SCENES.find((s) => s.file === 'tetris.svg').panels.length, 3, 'active, paused and game over');
	const scripts = windowed.flatMap((s) => s.panels.map((p) => p.script)).join('\n');
	for (const section of ['HopHopQuest.Lookup.Show', 'HopHopQuest.Dungeons.Open', 'HopHopQuest.Rares.Show', 'HopHopQuest.UI.ShowPicker', '"guidepacks"']) {
		assert.ok(scripts.includes(section), section);
	}
});

test('the Tetris preview shows active, paused and game-over states', { skip: skip }, () => {
	const scene = P.SCENES.find((s) => s.file === 'tetris.svg');
	const labels = scene.panels.map((panel) => P.dumpPanel(panel, prelude).objects
		.filter((o) => o.kind === 'FontString' && o.shown)
		.map((o) => o.text));
	assert.ok(!labels[0].some((s) => s.includes('Paused') || s.includes('Game over')));
	assert.ok(labels[1].includes('Paused — press P or Start'));
	assert.ok(labels[2].includes('Game over — New game'));
});

for (const scene of windowed) {
	test(`text fits: ${scene.file}`, { skip }, () => {
		const found = auditPanels(scene.file, scene.panels);
		assert.deepEqual(found, [], `text outside its window:\n${found.join('\n')}`);
	});
}

// What's new (600 wide) in English and every shipped language, in each font:
// nothing cut, wider than its box or outside the window, and each note's line
// on two lines at most, so the newest notes read as short as they are meant to.
test("text fits: What's new in every language, each note's line on two lines at most", { skip: skip }, () => {
	const panel = P.SCENES.find((s) => s.file === 'whats-new.svg').panels[0];
	const codepoints = localeCodepoints(Object.keys(LOCALES).map(interfaceFile));
	const found = [];
	let notes = 0;
	try {
		for (const locale of ['enUS', ...Object.keys(LOCALES)]) {
			const before = `${P.metricsLua(fonts, codepoints)}\n${localeLua(locale)}`;
			for (const [font, prefix] of PASSES) {
				// A release with a tour (interactive) shows its notes on the last tab, What's new.
				const dump = P.dumpPanel({ ...panel, script: `${prefix}${panel.script}; HopHopQuest.UI.WhatsNew.SetTab("highlights")` }, before);
				for (const f of audit(dump, panel.roots, fonts)) found.push(`${locale} (${font}): ${describe(f)}`);
				const { rects, scaleOf } = resolve(dump.objects, fonts);
				const byId = new Map(dump.objects.map((o) => [o.id, o]));
				const root = dump.objects.find((o) => o.name === panel.roots[0]);
				const within = (o, id) => { for (let a = byId.get(o.parent); a; a = byId.get(a.parent)) if (a.id === id) return true; return false; };
				const seen = (o) => { for (let a = o; a; a = byId.get(a.parent)) if (!a.shown) return false; return true; };
				// The notes: the wrapped lines in view in the window's scroll (the other tabs' sections stay, hidden).
				const scroll = dump.objects.find((o) => o.kind === 'ScrollFrame' && o.shown && within(o, root.id));
				for (const o of dump.objects) {
					if (o.kind !== 'FontString' || !within(o, scroll.id) || !o.wrap || !seen(o) || !o.plain) continue;
					notes++;
					const lines = wrap(fonts, o.font, o.plain, rects.get(o.id).w / scaleOf(o)).length;
					if (lines > 2) found.push(`${locale} (${font}): "${o.plain.slice(0, 60)}..." takes ${lines} lines`);
				}
			}
		}
	} finally {
		P.cleanupPacks();
	}
	assert.equal(notes, 5 * 3 * (1 + Object.keys(LOCALES).length), 'five notes, in every language and font');
	assert.deepEqual(found, [], `What's new does not fit:\n${found.join('\n')}`);
});

// Options on every page and tab, with every module's pages and the Recorder.
test('text fits: every Options page and tab', { skip: skip }, () => {
	const recorder = P.SCENES.find((s) => s.file === 'options-more.svg').panels[0].before;
	const pages = runAddon({
		stubs: ['stub_ui.lua'],
		before: recorder,
		addons: [{ name: 'HopHopQuest', files: P.MODULE_FILES }],
		script: 'uistub.install()\nstub.login()\nHopHopQuest.UI.LoadOptions()\nemit(HopHopQuest.UI.Options.Pages())',
	}).emitted[0];
	assert.ok(pages.length >= 8, `${pages.length} pages`);
	const panels = [];
	for (const p of pages) {
		const tabs = Array.isArray(p.tabs) && p.tabs.length ? p.tabs : [null];
		for (const t of tabs) {
			const select = t ? `; HopHopQuest.UI.Options.Select(${JSON.stringify(p.key)}, ${JSON.stringify(t)})` : '';
			panels.push({ files: P.MODULE_FILES, before: recorder, roots: ['HopHopQuestOptions'], name: `${p.key}${t ? ' > ' + t : ''}`, script: `HopHopQuest.UI.ShowOptions(${JSON.stringify(p.key)})${select}` });
		}
	}
	const found = [];
	for (const panel of panels) found.push(...auditPanels(`Options ${panel.name}`, [panel]).map((l) => l.replace(/ #1 /, ' ')));
	assert.deepEqual(found, [], `text outside its window:\n${found.join('\n')}`);
});

// A word wider than its line is cut in the client, unless the string breaks
// between characters (SetNonSpaceWrap; a multi-line edit box's text, as the
// preview stub dumps it): the client breaks it there, as render.js draws it,
// so no word stands out of its line (the Share tab's profile string, one
// word of base64, scrolling in its well).
test('fit: a word wider than its line is found, unless the string breaks between characters', { skip: skip }, () => {
	const word = 'eAEBfgGBnsiZm9ybWF0IjoxLCJuYW1lIjoiRGVmYXVsdCIs'.repeat(8);
	const dump = (nonSpace) => ({
		objects: [
			{ id: 1, kind: 'Frame', name: 'HopHopQuestCopy', shown: true, points: [{ point: 'TOPLEFT', relPoint: 'TOPLEFT', x: 100, y: -100 }], w: 400, h: 300 },
			{
				id: 2, kind: 'FontString', parent: 1, shown: true, text: word, font: ['label', 12, ''], wrap: true, nonSpace, justifyH: 'LEFT', justifyV: 'TOP',
				points: [{ point: 'TOPLEFT', rel: 1, relPoint: 'TOPLEFT', x: 10, y: -8 }, { point: 'BOTTOMRIGHT', rel: 1, relPoint: 'BOTTOMRIGHT', x: -10, y: 8 }],
			},
		],
	});
	const words = (d) => audit(d, ['HopHopQuestCopy'], fonts, ['word']).map(describe);
	assert.deepEqual(words(dump(true)), [], 'broken between characters: no word wider than its line');
	assert.equal(words(dump(false)).length, 1, 'broken at spaces only: the word is wider than its line');
});
