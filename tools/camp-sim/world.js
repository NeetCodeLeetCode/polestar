'use strict';
// Shared data for the camp replay: forever-db spawns by npc, map bounds, drop chances, compiled guides.
const fs = require('node:fs');
const path = require('node:path');
const DB = path.join(__dirname, '..', '..', 'forever-db', 'data') + path.sep;
const lines = (f) => fs.readFileSync(DB + f, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
const maps = new Map(lines('ui_map.jsonl').map((m) => [m.ui_map, m]));
const spawnsByNpc = new Map();
for (const d of lines('spawn.jsonl')) {
  if (d.kind !== 'npc') continue;
  if (!spawnsByNpc.has(d.id)) spawnsByNpc.set(d.id, []);
  spawnsByNpc.get(d.id).push(d);
}
const chance = new Map(); // item -> npc -> chance
for (const d of lines('item_source.jsonl')) {
  if (d.kind !== 'npc' || d.chance == null) continue;
  if (!chance.has(d.item)) chance.set(d.item, new Map());
  chance.get(d.item).set(d.id, d.chance);
}
const npcLevel = new Map(lines('npc.jsonl').map((n) => [n.id, [n.level_min, n.level_max]]));
// yards per map percent and world -> map percent for a ui map
function frame(uiMap) {
  const m = maps.get(uiMap);
  if (!m) return null;
  const W = m.left - m.right, H = m.top - m.bottom;
  return { W: Math.abs(W), H: Math.abs(H), cont: m.map, toMap: (wx, wy) => [(m.left - wy) / W * 100, (m.top - wx) / H * 100] };
}
function mobsFor(uiMap, npcs) {
  const f = frame(uiMap);
  if (!f) return [];
  const out = [];
  for (const id of npcs) for (const d of spawnsByNpc.get(id) || []) {
    if (d.map !== f.cont) continue;
    const [x, y] = f.toMap(d.x, d.y);
    if (x >= -5 && x <= 105 && y >= -5 && y <= 105) out.push({ npc: id, x, y });
  }
  return out;
}
function unpack(goal) {
  if (goal.spotsPacked) return goal.spotsPacked.split(';').map((t) => { const [x, y, z, r, n, alt, lvl] = t.split(','); return { x: +x, y: +y, r: r === '' || r == null ? 0 : +r, n: +n || 1, alt: alt === '1', lvl: lvl ? +lvl : null }; });
  return (goal.spots || []).map((s) => ({ x: s.x, y: s.y, r: s.r || 0, n: s.n || 1, alt: !!s.alt, lvl: s.lvl || null }));
}
module.exports = { frame, mobsFor, unpack, chance, npcLevel };
