'use strict';
// One camp run of the camp sim. The arrow mirrors Core/Engine.lua: Spots.repick (nearest fresh camp by edge, hold
// while in it), the 7 s dwell that a fight within r+40 yd in the last 300 s blocks (Own.dwelt), FORGET 300 s, the
// two-goal tour, and with policy "dry" the camp release (Own.campRelease; options in tools/camp-sim/check.js).
const { MODEL } = require('./model');
function rng(seed) { let s = (seed * 2654435761) >>> 0 || 1; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296); }
const hyp = Math.hypot;
function run(cfg, policy, seed, prm = {}) {
  const rnd = rng(seed);
  const W = cfg.W, H = cfg.H;
  const yd = (x, y) => [x / 100 * W, y / 100 * H];
  const P = { speed: 9.1, path: 1.3, fight: 20, meet: 25, see: 60, dwell: 7, forget: 300, reach: 8, leave: 4, sw: 40,
    respawn: cfg.respawn ?? MODEL.respawn, contention: cfg.contention ?? MODEL.contention, others: cfg.others ?? 1 / 1800, aggro: cfg.aggro ?? 0 };
  const SIGHT = prm.sight ?? 0, DMIN = prm.min ?? 120, DUNITS = prm.units ?? 3, DY = prm.yards ?? 250, KILLS = prm.killSeconds ?? 40;
  const mobs = cfg.world.map((m) => ({ ...m, p: yd(m.x, m.y), deadUntil: rnd() < P.contention ? rnd() * P.respawn : 0 }));
  if (cfg.crowd) for (const m of mobs) { const c = yd(cfg.crowd.x, cfg.crowd.y); if (hyp(m.p[0] - c[0], m.p[1] - c[1]) <= cfg.crowd.r) { m.oth = cfg.crowd.rate; m.deadUntil = rnd() * P.respawn; } }
  const goals = cfg.goals.map((g) => ({ ...g, left: g.need, spots: g.spots.map((s) => ({ ...s, p: yd(s.x, s.y) })) }));
  let t = 0, pos = yd(...cfg.start), walked = 0, moves = 0;
  const exit = yd(...cfg.exit);
  const open = () => goals.filter((g) => g.left > 0);
  const dist = (a, b) => hyp(a[0] - b[0], a[1] - b[1]);
  const edge = (s, q) => Math.max(0, dist(s.p, q) - s.r);
  const gap = (a, b) => Math.max(0, dist(a.p, b.p) - a.r - b.r);
  const alive = (m) => m.deadUntil <= t;
  const needs = (m) => open().find((g) => (g.p_by.get(m.npc) || 0) > 0);
  const work = [];
  const leftAt = new Map(); // spot -> time left after a dwell
  const dryLeft = new Map(); // goal -> { at, spots:Set }
  const clock = new Map(); // goal -> { since, area:Set }
  const lastProg = new Map(); const progAt = [];
  const walk = (to) => { const d = dist(pos, to) * P.path; t += d / P.speed; walked += d; pos = to; };
  function others(dt) {
    for (const m of mobs) if (alive(m) && rnd() < (m.oth ?? P.others) * dt) m.deadUntil = t + P.respawn * (0.8 + 0.4 * rnd());
  }
  function kill(m) {
    const t0 = t;
    walk(m.p); t += P.fight;
    m.deadUntil = t + P.respawn * (0.8 + 0.4 * rnd());
    work.push([pos[0], pos[1], t]);
    for (const g of open()) { const p = g.p_by.get(m.npc) || 0; if (p > 0) { if (rnd() < p) { g.left--; lastProg.set(g, t); progAt.push([pos[0], pos[1], t, g]); dryLeft.delete(g); clock.delete(g); if (prm.anyProg) for (const o of goals) { lastProg.set(o, t); clock.delete(o); } } break; } }
    others(t - t0);
  }
  const workedNear = (s, since) => work.some(([x, y, wt]) => t - wt <= P.forget && (since == null || wt > since) && hyp(x - s.p[0], y - s.p[1]) <= s.r + (since == null ? P.reach + P.sw : P.reach));
  function isLeft(g, s) {
    const d = dryLeft.get(g);
    if (d && d.spots.has(s) && t - d.at <= (prm.keep || P.forget)) return true;
    const v = leftAt.get(s);
    if (v === undefined || t - v > P.forget) return false;
    return !workedNear(s, v);
  }
  function spotOpen(g, s) {
    if (!s.alt) return true;
    if (policy !== 'dry' || prm.noalt) return false;
    return open().some((o) => o !== g && o.spots.some((q) => !q.alt && gap(q, s) <= P.sw));
  }
  const cands = (g) => g.spots.filter((s) => spotOpen(g, s) && !(cfg.cap && s.lvl && s.lvl > cfg.cap));
  const cN = new Map();
  function clusterN(g, s) { if (!cN.has(s)) cN.set(s, g.spots.filter((q) => !q.alt && dist(q.p, s.p) <= s.r + (prm.cluster || MODEL.cluster)).reduce((a, q) => a + q.n, 0)); return cN.get(s); }
  // prm.worn: the game's worn rule (Spots.repick fresh): ground worked lately counts as visited unless the player is
  // within reach + SWITCH yards of the spot's edge. prm.wornNear: a worn current spot gives way at once only to a spot
  // within prm.wornNear yards; a farther one needs the plain nearer rule. prm.hold: Spots.holds (seconds; 120 yd).
  const fresh = (g, s) => !isLeft(g, s) && !(prm.worn && workedNear(s, null) && edge(s, pos) > P.reach + P.sw);
  let held = null, longJumps = 0, backs = 0, lastLong = null;
  function pick(g, cur, moveOn) {
    const r = pick0(g, cur, moveOn);
    if (!cur || r === cur || moveOn) return r;
    if (prm.hold && held && held.g === g && t - held.t < prm.hold && dist(pos, held.p) <= 120) return cur;
    if (prm.hold) held = { g, t, p: pos };
    if (edge(r, pos) > 400) { longJumps++; lastLong = { g, t, from: cur }; }
    else if (lastLong && lastLong.g === g && r === lastLong.from && t - lastLong.t <= 60) backs++;
    return r;
  }
  function pick0(g, cur, moveOn) {
    const cs = cands(g);
    if (!cs.length) return null;
    if (cur && !moveOn && cs.includes(cur) && !isLeft(g, cur) && edge(cur, pos) <= P.reach + P.leave) return cur;
    let best = null, bk = Infinity, old = null, ot = Infinity;
    const yieldOn = prm.rank && policy === 'dry';
    const pmax = Math.max(...g.p_by.values());
    // rank 'yield': seconds to walk there plus the goal's remaining units at that camp's pace (one mob per R/n s)
    const key = (s) => yieldOn ? edge(s, pos) * P.path / P.speed + g.left / pmax * Math.max(KILLS, (prm.rgR || MODEL.respawn) / Math.max(1, prm.cluster ? clusterN(g, s) : s.n)) * (prm.rgW ?? 1) : edge(s, pos);
    for (const s of cs) {
      if (moveOn && s === cur) continue;
      if (fresh(g, s)) { const k = key(s); if (k < bk) { bk = k; best = s; } }
      else { const v = Math.max(leftAt.get(s) ?? -1e9, dryLeft.get(g)?.at ?? -1e9); if (v < ot) { ot = v; old = s; } }
    }
    if (!best) return old || cs[0];
    const nearer = !cur || bk < key(cur) - (yieldOn ? P.sw * P.path / P.speed : P.sw);
    if (cur && !moveOn && cs.includes(cur) && fresh(g, cur) && !nearer) return cur;
    if (cur && !moveOn && cs.includes(cur) && prm.wornNear && !nearer && edge(best, pos) > prm.wornNear) return cur;
    return best;
  }
  function placeDist(g) { const cs = cands(g).filter((s) => !isLeft(g, s)); return cs.length ? Math.min(...cs.map((s) => edge(s, pos))) : null; }
  function pickGoal(cur) {
    const o = open();
    if (o.length === 1) return o[0];
    const m = o.map((g) => [g, placeDist(g)]).filter(([, d]) => d != null);
    if (!m.length) return cur && cur.left > 0 ? cur : o[0];
    if (cur && cur.left > 0 && m.some(([g]) => g === cur)) return cur;
    const camp = (g) => { const cs = cands(g).filter((s) => !isLeft(g, s)); return cs.reduce((a, b) => (edge(a, pos) <= edge(b, pos) ? a : b)); };
    let best = m[0][0], bc = Infinity;
    for (const [a] of m) for (const [b] of m) if (a !== b) { const A = camp(a), B = camp(b); const c = dist(pos, A.p) + dist(A.p, B.p) + dist(B.p, exit); if (c < bc) { bc = c; best = a; } }
    return best;
  }
  function drySeconds(g) { return Math.max(DMIN, DUNITS * KILLS / Math.max(...g.p_by.values())); }
  let goal = null, spot = null, guard = 0, stay = null;
  while (open().length && t < (cfg.limit ?? 5400) && guard++ < 200000) {
    const g0 = goal;
    goal = pickGoal(goal && goal.left > 0 ? goal : null);
    if (goal !== g0) spot = null;
    const ns = pick(goal, spot, false);
    if (!ns) break;
    if (ns !== spot) { moves++; if (prm.trace) console.log(Math.round(t), 'arrow', ns.x + ',' + ns.y, 'left', goal.left); spot = ns; stay = null; }
    const d = edge(spot, pos);
    if (d > P.reach) {
      const full = dist(pos, spot.p), step = Math.min(full - Math.min(spot.r, full) * 0.5, 120);
      const to = [pos[0] + (spot.p[0] - pos[0]) * step / full, pos[1] + (spot.p[1] - pos[1]) * step / full];
      const met = mobs.filter((m) => alive(m) && needs(m) && dist(m.p, to) <= P.meet).sort((a, b) => dist(a.p, pos) - dist(b.p, pos))[0];
      if (met) kill(met); else { const t0 = t; walk(to); others(t - t0); }
      continue;
    }
    // at the camp: the dry-area clock (policy dry)
    if (policy === 'dry') {
      let c = clock.get(goal);
      if (c && !c.area.has(spot) && prm.clock !== 'goal') { if (prm.mode === 'local' ? gap(c.first, spot) <= DY : [...c.area].some((a) => gap(a, spot) <= DY)) c.area.add(spot); else { c = null; clock.delete(goal); } }
      if (!c) { c = { since: t, first: spot, area: new Set([spot]) }; clock.set(goal, c); }
      const ownHere = prm.own == null ? 0 : (prm.prog ? progAt.filter((q) => q[3] === goal) : work).filter(([x, y, wt]) => t - wt <= P.forget && hyp(x - spot.p[0], y - spot.p[1]) <= spot.r + P.reach + P.sw).length;
      if (t - Math.max(c.since, lastProg.get(goal) ?? -1e9) >= drySeconds(goal) && (prm.own == null || ownHere <= prm.own)) {
        const spots = prm.mode === 'local' ? new Set(goal.spots.filter((s) => s === spot || gap(spot, s) <= DY))
          : new Set(goal.spots.filter((s) => c.area.has(s) || [...c.area].some((a) => gap(a, s) <= DY)));
        const prevLeft = dryLeft.get(goal);
        dryLeft.set(goal, { at: t, spots });
        const nx = pick(goal, spot, true);
        if (prm.guard != null && nx) {
          const last = Math.max(-1e9, ...work.filter(([x, y]) => hyp(x - spot.p[0], y - spot.p[1]) <= spot.r + P.reach + P.sw).map((w) => w[2]));
          const holdLeft = P.forget - (t - last), walkS = edge(nx, pos) * P.path / P.speed;
          if (walkS * prm.guard > holdLeft || (prm.hop && edge(nx, pos) > prm.hop)) { if (prevLeft) dryLeft.set(goal, prevLeft); else dryLeft.delete(goal); }
          else { if (prm.trace) console.log(Math.round(t), 'DRY leave', spot.x + ',' + spot.y, '->', nx.x + ',' + nx.y); clock.delete(goal); spot = nx; moves++; continue; }
        } else { clock.delete(goal); spot = nx; moves++; continue; }
      }
    }
    const t0 = t;
    if (P.aggro && rnd() < P.aggro * 25) { t += P.fight; work.push([pos[0], pos[1], t]); }
    const near = mobs.filter((m) => alive(m) && needs(m) && (dist(m.p, spot.p) <= spot.r + P.see || dist(m.p, pos) <= SIGHT)).sort((a, b) => dist(a.p, pos) - dist(b.p, pos))[0];
    if (near) { kill(near); stay = null; continue; }
    // the dwell (Own.dwelt): 7 s still with no work; ground fought on within FORGET holds the camp
    t += P.dwell;
    if (!workedNear(spot, null)) { leftAt.set(spot, t); const o = spot; spot = pick(goal, spot, true); moves++; if (prm.trace) console.log(Math.round(t), 'dwell leave', o.x + ',' + o.y, '->', spot.x + ',' + spot.y); }
    else t += 13; // looks around the held camp
    others(t - t0);
  }
  if (!open().length) walk(exit);
  return { t, walked, moves, longJumps, backs, done: open().length === 0 };
}
module.exports = { run };
