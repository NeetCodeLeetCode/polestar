'use strict';
// Camp cases from the compiled guides: one per kill or collect goal with 2+ camps, and one per step with 2+ such goals.
const { loadCompiled } = require('../lib/guide-audit/compiled');
const { frame, mobsFor, unpack, chance } = require('./world');
function npcsOf(goal) {
  const p = new Map();
  if (goal.t === 'kill' && goal.npc) p.set(goal.npc, 1);
  else if (goal.t === 'collect' && goal.item && goal.fromNpcs) {
    const ch = chance.get(goal.item);
    for (const f of goal.fromNpcs) { const c = ch && ch.get(f.npc); if (c) p.set(f.npc, Math.min(1, c / 100)); }
  }
  return p;
}
function buildCases(guides = loadCompiled()) {
const cases = [];
let skipped = { noFrame: 0, fewSpots: 0, noNpcs: 0, fewMobs: 0, noStart: 0 };
for (const g of guides.values()) {
  const seq = [];
  g.steps.forEach((s, si) => (s.goals || []).forEach((goal, gi) => seq.push({ si, gi, goal })));
  const located = (k, dir) => { for (let j = k + dir; j >= 0 && j < seq.length; j += dir) { const x = seq[j].goal; if (x.map && x.x != null && x.y != null) return x; } return null; };
  const byStep = new Map();
  seq.forEach((e, k) => {
    const goal = e.goal;
    if (!(goal.t === 'kill' || goal.t === 'collect') || !goal.map) return;
    const f = frame(goal.map); if (!f) { skipped.noFrame++; return; }
    const spots = unpack(goal);
    if (spots.filter((s) => !s.alt).length < 2) { skipped.fewSpots++; return; }
    const p_by = npcsOf(goal); if (!p_by.size) { skipped.noNpcs++; return; }
    const world = mobsFor(goal.map, [...p_by.keys()]); if (world.length < 3) { skipped.fewMobs++; return; }
    const prev = located(k, -1), next = located(k, 1);
    if (!prev || prev.map !== goal.map) { skipped.noStart++; return; }
    const ex = next && next.map === goal.map ? next : prev;
    const item = { name: `${g.id}#${e.si + 1}.${e.gi + 1} ${goal.title || ''} ${goal.t} ${goal.target || goal.itemName || ''}`, guide: g.id, step: e.si + 1, map: goal.map, W: f.W, H: f.H,
      start: [prev.x, prev.y], exit: [ex.x, ex.y], goal: { name: goal.target || goal.itemName, t: goal.t, quest: goal.quest, oi: goal.oi || 1, p_by, need: Math.min(goal.count || 1, 20), spots }, world };
    cases.push({ kind: 'goal', ...item, goals: [item.goal] });
    const key = g.id + '#' + e.si;
    if (!byStep.has(key)) byStep.set(key, []);
    byStep.get(key).push(item);
  });
  for (const [key, items] of byStep) if (items.length >= 2) {
    const a = items[0];
    cases.push({ kind: 'step', name: key + ' (' + items.length + ' goals)', guide: a.guide, step: a.step, map: a.map, W: a.W, H: a.H, start: a.start, exit: items[items.length - 1].exit,
      goals: items.slice(0, 4).map((x) => x.goal), world: items.slice(0, 4).flatMap((x) => x.world) });
  }
}
return cases;
}
module.exports = { buildCases };
