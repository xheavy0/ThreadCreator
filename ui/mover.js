// Moves, turns and scales several objects as one: a whole road, a selection, or a parent-child hierarchy.
// Every step starts again from the state at the beginning, so nothing drifts while the mouse is held.

import { r4 } from './roadgeo.js';
import { isSoft, isWet } from './roadops.js';
import { wrapDeg } from './roadtools.js';

const clone = (o) => JSON.parse(JSON.stringify(o));
const r2 = (v) => Math.round(v * 100) / 100;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const restore = (o, was) => { for (const k of Object.keys(o)) delete o[k]; Object.assign(o, clone(was)); };
const isFloor = (it) => it.t === 'arena' || it.t === 'mount';

/** A target is { r: road } or { it: item }. */
export function createMover(C, OPS, RTL) {
  const { byId, geo, at, near, dirty, pos, itemZ, baseZ } = C;
  const inside = (a, x, y) => C.inArena(a, x, y);
  const ground = (x, y) => baseZ({ x, y });

  /** The point the handles stand on: exact pivot for a single item/parent, or bounding center for roads/sets. */
  function center(set) {
    if (!set || !set.length) return [0, 0, 0];
    if (set.length === 1 && set[0].it) {
      const p = pos(set[0].it);
      return [p.x, p.y, itemZ(set[0].it)];
    }
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity, z = 0;
    const box = (a, b, c, d) => { x0 = Math.min(x0, a); y0 = Math.min(y0, b); x1 = Math.max(x1, c); y1 = Math.max(y1, d); };
    for (const s of set) {
      if (s.r) { box(...geo(s.r).box); z += s.r.pts.reduce((a, p) => a + p[2], 0) / (s.r.pts.length || 1); }
      else { const p = pos(s.it), R = Math.max(s.it.w || 0, s.it.d || 0, s.it.w ? 0 : s.it.size || 0) / 2; box(p.x - R, p.y - R, p.x + R, p.y + R); z += itemZ(s.it); }
    }
    const plz = set.length === 1 && set[0].r && set[0].r.plz;
    return [plz ? plz.x : (x0 + x1) / 2, plz ? plz.y : (y0 + y1) / 2, z / set.length];
  }

  /** What is chosen, plus recursive descendants ONLY (never parents or siblings). under: an arena carrying its children. */
  function begin(set, c, { rigid = null, under = null } = {}) {
    C.freshGround();
    const ownC = center(set);
    const pivot = c || ownC;
    // Strip the +1.5m 3D gizmo visual lift when scaling around the selection's true Z pivot.
    const isGizmoLift = !!c && Math.hypot(c[0] - ownC[0], c[1] - ownC[1]) < 1e-6 && Math.abs(c[2] - (ownC[2] + 1.5)) < 1e-6;
    const cz = isGizmoLift ? ownC[2] : pivot[2];

    const raw = C.withKids(set);
    const seen = new Set(), all = [];
    for (const s of raw) {
      const o = s && (s.it || s.r);
      if (o && !seen.has(o)) { seen.add(o); all.push(s); }
    }
    const roads = all.filter((s) => s.r).map((s) => s.r), ids = new Set(roads.map((r) => r.id)), t = [];
    for (const r of roads) r.pts.forEach((_, i) => t.push({ r: r.id, i, k: 'c' }));
    // A road that ends on one of them comes along, softly.
    if (roads.length) {
      for (const o of C.doc().roads) {
        if (ids.has(o.id) || o.closed || isSoft(o)) continue;
        for (const i of [0, o.pts.length - 1]) {
          const p = o.pts[i];
          if (roads.some((r) => { const q = !isSoft(r) && near(r, p[0], p[1], 60); return q && q.d < q.w / 2 + 1 && Math.abs(at(r, q.s).z - p[2]) < 3; })) t.push({ r: o.id, i, k: 'c' });
        }
      }
    }
    const ms = t.length ? OPS.grab(t, C.O.soft, C.O.esoft, false) : [];
    for (const m of ms) if (ids.has(m.r) && !byId(m.r).own) m.e = [];
    const floors = all.filter((s) => s.it?.t === 'arena').map((s) => s.it);
    if (under) floors.push(under);
    const items = all.filter((s) => s.it && !ids.has(s.it.r)).map(({ it }) => {
      const p = pos(it);
      return { it, was: clone(it), x: p.x, y: p.y, rot: (p.a * 180) / Math.PI, z: itemZ(it), on: floors.some((a) => a !== it && inside(a, p.x, p.y)) };
    });
    items.sort((a, b) => isFloor(b.it) - isFloor(a.it));
    const firstObj = set.length ? (set[0].it || set[0].r) : null;
    const g = firstObj?.grp;
    const one = set.length === 1 || (!!g && set.every((s) => (s.it || s.r).grp === g));
    const hasKids = all.length > set.length;
    const hasMount = items.some((q) => q.it.t === 'mount');
    return {
      set, c: pivot, cz, ids, ms, items, g0: ground(pivot[0], pivot[1]),
      onC: floors.some((a) => inside(a, pivot[0], pivot[1])),
      // A parent with children, or one group, keeps rigid relative XY & Z offsets (unless a terrain mount is included).
      rigid: rigid ?? ((one || hasKids) && all.length > 1 && !hasMount),
      was: ms.map((m) => [byId(m.r), clone(byId(m.r))]),
      plz: roads.filter((r) => r.plz).map((r) => [r, { ...r.plz }]),
      lifted: false,
    };
  }

  function apply(h, { dx = 0, dy = 0, dz = 0, deg = 0, f = 1 }) {
    const a = (deg * Math.PI) / 180, co = Math.cos(a) * f, si = Math.sin(a) * f, [cx, cy] = h.c;
    const cz = h.cz ?? h.c[2];
    const to = (x, y) => [cx + (x - cx) * co - (y - cy) * si + dx, cy + (x - cx) * si + (y - cy) * co + dy];
    const still = !dx && !dy && !deg && f === 1;
    h.lifted = !!dz;
    if (h.ms.length) OPS.warp(h.ms, to, dz);
    for (const [r, p] of h.plz) { const q = to(p.x, p.y); r.plz = { ...p, x: r4(q[0]), y: r4(q[1]), a: wrapDeg((p.a || 0) + deg) }; }
    let up = null;
    for (const q of h.items) {
      const it = q.it, was = q.was;
      restore(it, was);
      if (still && !dz) continue;
      if (f !== 1) C.scale(it, was, f);
      if (!still) {
        const p = to(q.x, q.y);
        delete it.r; delete it.s; delete it.side;
        it.x = r2(p[0]); it.y = r2(p[1]);
        if (deg || was.r) it.rot = r2((((q.rot + deg) % 360) + 360) % 360);
      }
      if (it.t === 'arena') {
        const h0 = was.h ?? 0;
        const nh = h.rigid && f !== 1 ? cz + (h0 - cz) * f + dz : h0 + dz;
        if (dz || (h.rigid && f !== 1)) it.h = r2(clamp(nh, -30, 140));
        continue;
      }
      if (!isFloor(it) && up === null) up = ground(cx + dx, cy + dy);
      const z = h.rigid && !still
        ? cz + (up - h.g0 - (h.onC ? dz : 0)) + dz + (q.z - cz) * f - baseZ(it)
        : (was.zOff || 0) + (q.on ? 0 : dz);
      const nz = r2(clamp(z, -40, 220));
      if (Math.abs(nz) < 0.02) delete it.zOff; else it.zOff = nz;
    }
    C.moved(h.ms.length > 0 || h.items.some((q) => isFloor(q.it)));
  }

  function cancel(h) {
    for (const [r, was] of h.was) { restore(r, was); dirty(r); }
    for (const q of h.items) restore(q.it, q.was);
    C.moved(true);
  }

  /** Soft neighbours settle, bridges and river levels follow. */
  function settle(h) {
    OPS.settle(h.ms.map((m) => m.r).filter((id) => !h.ids.has(id)));
    const roads = [...h.ids].map(byId).filter(Boolean);
    for (const r of roads) if (isWet(r)) { if (h.lifted) r.hz = true; if (!r.hz) C.riverZ(r); C.bridges(r); }
    if (roads.some((r) => !isWet(r))) RTL.allBridges();
    return roads;
  }

  /** Lets go. Two road ends that met are joined. */
  function end(h) {
    const roads = settle(h);
    if (roads.length === 1 && !h.items.length && OPS.unite([[roads[0], 0], [roads[0], 1]], h.ms, false)) return;
    C.commit();
  }

  return { center, begin, apply, cancel, settle, end };
}
