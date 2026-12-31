// Work on single points of roads: soft pulling, merging, opening, cutting, uniting.
// A place is { r: road id, i: point index, k: 'c' | 'l' | 'r' } (middle, left edge, right edge).
// The editor hands in its own document access through `C`, so this file stays free of the DOM.

import { SUB, ss, r4, area, idx, lerpA } from './roadgeo.js';

const mod = (a, n) => ((a % n) + n) % n;
const hyp = Math.hypot;
const { PI } = Math;
const TAU = PI * 2;

export const isWet = (r) => r.kind === 'river';
/** The way of the spiked ball: it lies on top of everything and joins nothing. */
export const isBall = (r) => r.kind === 'ball';
export const isSoft = (r) => r.kind === 'field' || r.kind === 'river' || isBall(r);
export const isFull = (r) => !!(r.closed && r.fill);
export const lastPt = (r, e) => r.pts[e ? r.pts.length - 1 : 0];
export const sameQ = (a, b) => a.r === b.r && a.i === b.i && a.k === b.k;
const hasQ = (l, q) => l.some((p) => sameQ(p, q));
const cutPt = (p, n) => { if (p.length > n) p.length = n; };
export const cleanTail = (p) => { if (p.length > 4 && p.slice(4).every((v) => !v)) p.length = 4; return p; };
const turnRing = (r) => { delete r.ring; delete r.plz; };

export function createRoadOps(C) {
  const { geo, dirty, at, near, inside, flen, has, grip, regrip, resample, attached, nid, FEAT, STEP } = C;
  const doc = () => C.doc();
  const road = (id) => C.byId(id);
  const nr = (r, x, y) => near(r, x, y, 1e9);
  const own = (r) => { r.own = true; delete r.plz; dirty(r); };

  /* ---- places ---- */
  const sides = (r) => (isBall(r) ? ['c'] : isFull(r) ? (area(r.pts) > 0 ? ['c', 'r'] : ['c', 'l']) : ['c', 'l', 'r']);
  function ppos(r, i, k) {
    const g = geo(r), j = i * SUB, z = r.pts[i][2];
    if (k === 'c') return { x: g.X[j], y: g.Y[j], z };
    const e = C.lean(r, g.S[j], g.W[j]);
    return k === 'l' ? { x: g.LX[j], y: g.LY[j], z: z + e[0] } : { x: g.RX[j], y: g.RY[j], z: z + e[1] };
  }
  const pp = (q) => { const r = road(q.r); return r && q.i < r.pts.length ? ppos(r, q.i, q.k) : { x: 0, y: 0, z: 0 }; };
  const isEnd = (q) => { const r = road(q.r); return !!r && !r.closed && (q.i === 0 || q.i === r.pts.length - 1); };
  const mean = (l) => { const n = l.length || 1, s = { x: 0, y: 0, z: 0 }; for (const p of l) { s.x += p.x / n; s.y += p.y / n; s.z += p.z / n; } return s; };
  const dist = (a, b) => hyp(a.x - b.x, a.y - b.y);
  const ed = (i, k, p) => ({ i, k, x: p.x, y: p.y, z: p.z });
  const byRoad = (l) => { const m = new Map(); for (const q of l) { if (!m.has(q.r)) m.set(q.r, []); m.get(q.r).push(q); } return [...m]; };

  /** Puts edge points exactly at the given places. */
  function setEdges(r, l) {
    if (!l.length) return;
    const wet = isWet(r);
    for (let n = r.e0 || r.e1 ? 6 : 1; n--;) {
      const g = geo(r);
      for (const q of l) {
        const j = q.i * SUB, left = q.k === 'l', o = left ? 4 : 7;
        const dx = q.x - (left ? g.LX[j] : g.RX[j]), dy = q.y - (left ? g.LY[j] : g.RY[j]);
        const dz = q.z == null || wet ? 0 : q.z - ppos(r, q.i, q.k).z;
        const p = r.pts[q.i];
        while (p.length < 10) p.push(0);
        p[o] = r4(p[o] + dx * g.TX[j] + dy * g.TY[j]);
        p[o + 1] = r4(p[o + 1] - dx * g.TY[j] + dy * g.TX[j]);
        p[o + 2] = r4(p[o + 2] + dz);
      }
      own(r);
    }
  }
  /** The whole point at metre s, with its edges. */
  function mid(r, s) {
    const g = geo(r), q = at(r, s), n = r.pts.length, u = idx(g, q.s) / SUB, i = Math.min(Math.floor(u), r.closed ? n - 1 : n - 1), t = u - i;
    const a = r.pts[i % n], b = r.pts[r.closed ? (i + 1) % n : Math.min(i + 1, n - 1)];
    const p = [r4(q.x), r4(q.y), r4(q.z), r4(q.w)];
    if (g.own) for (let k = 4; k < 10; k++) p.push(r4((a[k] || 0) * (1 - t) + (b[k] || 0) * t));
    return cleanTail(p);
  }
  const bare = (r, e) => { cutPt(lastPt(r, e), 4); dirty(r); };
  function straight(r, l) {
    for (const { i, k } of l) { const o = k === 'l' ? 4 : 7, p = r.pts[i]; if (p.length > 4) for (let n = 0; n < 3; n++) p[o + n] = 0; }
    r.pts.forEach(cleanTail);
    dirty(r);
  }

  /** Changes the points of a road while everything on it stays where it was. nw: [point, index of the old point or null]. */
  function keepPlaces(r, nw) {
    const g = geo(r), L = g.L, m = (s) => { const p = at(r, s); return [s, p.x, p.y]; };
    const F = r.feats.map((f) => [f, flen(r, f) > L - 1, m(f.a), m(f.b)]), I = attached(r).map((i) => [i, m(i.s)]);
    const old = g.own ? r.pts.map((_, i) => [ppos(r, i, 'l'), ppos(r, i, 'r')]) : null;
    r.pts = nw.map((q) => q[0]);
    dirty(r);
    if (old) {
      for (let n = 0; n < 3; n++) {
        const e = [];
        nw.forEach(([, o], i) => { if (o != null) ['l', 'r'].forEach((k, s) => { const q = old[o][s], v = ppos(r, i, k); if (dist(v, q) > 0.002) e.push(ed(i, k, q)); }); });
        setEdges(r, e);
      }
    }
    const M = geo(r).L;
    const to = ([s, x, y]) => { const v = (s * M) / L, w = nr(r, x, y).s; let d = Math.abs(w - v); if (r.closed) d = Math.min(d, M - d); return d > 60 ? v : w; };
    for (const [f, all, a, b] of F) { if (all) { f.a = 0; f.b = M; } else { f.a = to(a); f.b = to(b); } }
    for (const [i, s] of I) i.s = to(s);
  }
  /** Adds points where they stand too far apart; the road keeps its shape. */
  function refine(r) {
    const g = geo(r), n = r.pts.length, out = [], e = [];
    let more = false;
    for (let i = 0; i < n; i++) {
      out.push([r.pts[i], i]);
      if (!r.closed && i === n - 1) break;
      const a = g.S[i * SUB], l = g.S[(i + 1) * SUB] - a;
      const m = r.step === 5 ? (l > 8 ? Math.ceil(l / 6.5) : 1) : l > 17 ? Math.ceil(l / 13) : 1;
      for (let j = 1; j < m; j++) {
        const s = a + (l * j) / m, u = idx(g, s);
        if (g.own) { e.push({ i: out.length, k: 'l', x: lerpA(g.LX, u), y: lerpA(g.LY, u) }); e.push({ i: out.length, k: 'r', x: lerpA(g.RX, u), y: lerpA(g.RY, u) }); }
        out.push([mid(r, s), null]);
        more = true;
      }
    }
    if (!more) return;
    const plz = r.plz;
    keepPlaces(r, out);
    if (e.length) setEdges(r, e); else if (plz) r.plz = plz;
  }
  /** A ring starts at point i from now on. */
  function rotate(r, i) {
    if (!i) return;
    const g = geo(r), L = g.L, s = g.S[i * SUB], all = r.feats.map((f) => flen(r, f) >= L - 1);
    r.feats.forEach((f, n) => { if (!all[n]) { f.a = mod(f.a - s, L); f.b = mod(f.b - s, L); } });
    for (const k of attached(r)) k.s = mod(k.s - s, L);
    r.pts.push(...r.pts.splice(0, i));
    dirty(r);
  }
  /** After an edge moved, the middle point goes halfway between the edges and the edges stay. */
  function recenter(r, list, hold = new Set()) {
    if (isFull(r)) return;
    const l = [...new Set(list)].filter((i) => !hold.has(i));
    if (!l.length) return;
    const k = grip(r), all = [];
    r.pts.forEach((_, i) => all.push(ed(i, 'l', ppos(r, i, 'l')), ed(i, 'r', ppos(r, i, 'r'))));
    for (const i of l) {
      const a = all[i * 2], b = all[i * 2 + 1], p = r.pts[i];
      p[2] = r4(p[2] + ((p[6] || 0) + (p[9] || 0)) / 2);
      p[0] = r4((a.x + b.x) / 2); p[1] = r4((a.y + b.y) / 2); p[3] = r4(Math.max(1, dist(a, b)));
    }
    dirty(r);
    for (let n = 0; n < 3; n++) setEdges(r, all.filter((q) => { const v = ppos(r, q.i, q.k); return hyp(v.x - q.x, v.y - q.y, v.z - q.z) > 0.005; }));
    regrip(r, k);
  }

  /** Groups of points that lie on one another. */
  function welds() {
    const a = [];
    for (const r of doc().roads) {
      if (isBall(r)) continue;
      const g = geo(r), wet = isWet(r);
      for (let i = 0; i < r.pts.length; i++) for (const k of sides(r)) {
        const j = i * SUB, x = k === 'c' ? g.X[j] : k === 'l' ? g.LX[j] : g.RX[j], y = k === 'c' ? g.Y[j] : k === 'l' ? g.LY[j] : g.RY[j];
        a.push({ q: { r: r.id, i, k }, x, y, z: g.Z[j], wet, fam: r.fam, lane: r.lane, end: !r.closed && (i === 0 || i === r.pts.length - 1) });
      }
    }
    // Two halves of one road (see roadextra.js) are never sewn to each other, pieces of one family only at their ends.
    const free = (p, q) => p.q.r === q.q.r || (!p.lane && !q.lane) || (p.lane !== q.lane && (!p.fam || p.fam !== q.fam || (p.end && q.end)));
    a.sort((p, q) => p.x - q.x);
    const up = a.map((_, i) => i), root = (i) => { while (up[i] !== i) { up[i] = up[up[i]]; i = up[i]; } return i; };
    for (let i = 0; i < a.length; i++) {
      for (let j = i + 1; j < a.length && a[j].x - a[i].x < 0.3; j++) {
        const p = a[i], q = a[j];
        if (Math.abs(q.y - p.y) < 0.3 && free(p, q) && (Math.abs(q.z - p.z) < 2 || (p.wet !== q.wet && p.q.k !== 'c' && q.q.k !== 'c'))) { const s = root(i), t = root(j); if (s !== t) up[t] = s; }
      }
    }
    const m = new Map();
    a.forEach((p, i) => { const k = root(i); if (!m.has(k)) m.set(k, []); m.get(k).push(p.q); });
    return [...m.values()].filter((g) => g.length > 1);
  }
  const holdC = (w, id) => new Set(w.flat().filter((p) => p.r === id && p.k === 'c').map((p) => p.i));
  /** Merged edge points of a road stay where they are while `f` changes something else about it. */
  function holdEdges(r, f) {
    const l = welds().flat().filter((p) => p.r === r.id && p.k !== 'c').map((p) => ed(p.i, p.k, ppos(r, p.i, p.k)));
    f(r); dirty(r); setEdges(r, l);
  }

  /* ---- moving points: S.psel is what is chosen, S.ed the road being edited ---- */
  const S = { ed: 0, psel: [], one: null, weld: new Set() };
  const key = (q) => `${q.r}/${q.i}/${q.k}`;
  const picked = (q) => hasQ(S.psel, q);

  /** Takes hold of points: how much every other point goes along with them. */
  function grab(t0, soft, esoft, whole) {
    const ws = welds(), t = [...t0], m = new Map();
    for (const g of ws) if (g.some((p) => hasQ(t0, p))) for (const p of g) if (!hasQ(t, p)) t.push(p);
    const of = (id) => { if (!m.has(id)) { const n = road(id).pts.length; m.set(id, { c: new Array(n).fill(0), l: new Array(n).fill(0), r: new Array(n).fill(0), pin: new Set() }); } return m.get(id); };
    for (const q of t) {
      const r = road(q.r), g = geo(r), R = whole ? 1e9 : q.k !== 'c' ? esoft : isBall(r) ? Math.min(soft, g.L / 3) : soft;
      if (q.k === 'c' && r.fam && !r.closed) { for (const [id, w] of C.flow(q, R, ws)) { const c = of(id).c; w.forEach((v, i) => { c[i] = Math.max(c[i], v); }); } continue; }
      const a = of(q.r)[q.k];
      for (let i = 0; i < a.length; i++) {
        let d = Math.abs(g.S[i * SUB] - g.S[q.i * SUB]);
        if (r.closed) d = Math.min(d, g.L - d);
        a[i] = Math.max(a[i], i === q.i || R > 1e8 ? 1 : d >= R ? 0 : 0.5 + 0.5 * Math.cos((PI * d) / R));
      }
    }
    for (let n = 0; n < 2; n++) for (const g of ws) {
      let w = 0;
      for (const p of g) { const v = m.get(p.r); if (v) w = Math.max(w, v[p.k][p.i], v.c[p.i]); }
      if (w > 0) for (const p of g) { const v = of(p.r)[p.k]; v[p.i] = Math.max(v[p.i], w); }
    }
    const glued = new Set();
    for (const p of ws.flat()) { glued.add(p.r); if (p.k !== 'c') m.get(p.r)?.pin.add(p.k + p.i); }
    return [...m].map(([id, w]) => {
      const r = road(id), e = [];
      for (const k of ['l', 'r']) for (let i = 0; i < w[k].length; i++) if (w[k][i] > 0 || w.pin.has(k + i)) e.push([ed(i, k, ppos(r, i, k)), Math.max(w[k][i], w.c[i])]);
      return { r: id, c: w.c, e, p: r.pts.map((p) => [...p]), k: grip(r), glued: glued.has(id), hold: holdC(ws, id), plz: r.plz };
    });
  }
  function put(m, pts, e, reshaped) {
    const r = road(m.r);
    if (!r) return;
    r.pts = pts;
    dirty(r);
    if (e.length) setEdges(r, e);
    if (reshaped) delete r.plz; else if (m.plz) r.plz = m.plz;
    recenter(r, m.e.filter((q) => q[1] > m.c[q[0].i]).map((q) => q[0].i), m.hold);
    if (m.glued) r.own = true;
    dirty(r);
    regrip(r, m.k);
  }
  function moveBy(ms, dx, dy, dz) {
    for (const m of ms) {
      const p = m.p.map((q, i) => { const w = m.c[i], o = [...q]; if (w) { o[0] += dx * w; o[1] += dy * w; o[2] += dz * w; } return o; });
      put(m, p, m.e.map(([q, w]) => ({ ...q, x: q.x + dx * w, y: q.y + dy * w, z: q.z + dz * w })), !!(dx || dy));
    }
  }
  /** A whole road is moved or turned by f(x, y) and lifted by dz; what is merged with it follows softly. */
  function warp(ms, f, dz = 0) {
    const g = (x, y, w) => { const q = f(x, y); return [r4(x + (q[0] - x) * w), r4(y + (q[1] - y) * w)]; };
    for (const m of ms) {
      const p = m.p.map((q, i) => { const o = [...q]; if (m.c[i]) { const v = g(q[0], q[1], m.c[i]); o[0] = v[0]; o[1] = v[1]; if (dz) o[2] = r4(o[2] + dz * m.c[i]); } return o; });
      put(m, p, m.e.map(([q, w]) => { const v = g(q.x, q.y, w); return { ...q, x: v[0], y: v[1], z: q.z + dz * w }; }), true);
    }
  }
  /** Typed heights: s = [[place, height]]; the road around the chosen points follows softly. */
  function liftTo(ms, s) {
    if (!s.length) return;
    const dl = (x, y) => { let b = s[0]; for (const q of s) if (hyp(q[0].x - x, q[0].y - y) < hyp(b[0].x - x, b[0].y - y)) b = q; return b[1] - b[0].z; };
    for (const m of ms) {
      const p = m.p.map((q, i) => { const o = [...q]; if (m.c[i]) o[2] = r4(o[2] + dl(o[0], o[1]) * m.c[i]); return o; });
      put(m, p, m.e.map(([q, w]) => ({ ...q, z: q.z + dl(q.x, q.y) * w })), false);
      const r = road(m.r); if (r && isWet(r)) r.hz = true;
    }
  }
  function nudge(d, soft, esoft, whole) {
    const t = S.psel.filter((q) => q.k === 'c');
    if (!t.length) return false;
    moveBy(grab(t, soft, esoft, whole), 0, 0, d);
    for (const q of t) { const r = road(q.r); if (isWet(r)) r.hz = true; }
    return true;
  }
  /** Spreads the points again after a pull and finds the chosen ones among them. */
  function settle(ids) {
    const old = S.psel.map((q) => [q, pp(q)]);
    for (const id of ids) resample(road(id));
    const out = [];
    for (const [q, p] of old) {
      let n = q;
      if (ids.includes(q.r)) { const r = road(q.r); let b = 0, bd = 1e18; r.pts.forEach((_, i) => { const d = dist(ppos(r, i, q.k), p); if (d < bd) { bd = d; b = i; } }); n = { ...q, i: b }; }
      if (!hasQ(out, n)) out.push(n);
    }
    S.psel = out;
  }
  /** One middle point goes to t, its neighbours follow softly, merged points stay. */
  function softC(r, i, t, w) {
    const g = geo(r), L = g.L, k = grip(r), d = [t.x - r.pts[i][0], t.y - r.pts[i][1], t.z - r.pts[i][2]], R = Math.min(C.O.soft, r.closed ? L / 2 : L);
    const mine = w.flat().filter((q) => q.r === r.id && q.i !== i), pin = mine.filter((q) => q.k !== 'c').map((q) => ed(q.i, q.k, ppos(r, q.i, q.k)));
    r.pts.forEach((p, j) => {
      if (mine.some((q) => q.k === 'c' && q.i === j)) return;
      let s = Math.abs(g.S[j * SUB] - g.S[i * SUB]); if (r.closed) s = Math.min(s, L - s);
      const v = j === i ? 1 : s >= R ? 0 : 0.5 + 0.5 * Math.cos((PI * s) / R);
      for (let n = 0; n < 3; n++) p[n] += d[n] * v;
    });
    dirty(r); setEdges(r, pin); regrip(r, k); own(r);
  }
  const endIdx = (r, e) => (e ? r.pts.length - 1 : 0);

  /** Ends of several roads come together: middles in one point, each corner with the corner of the road beside it. */
  function junction(e, lastQ, w) {
    const c = e.map(([r, n]) => ({ r: r.id, i: endIdx(r, n), k: 'c' })), hard = c.filter((q) => !isSoft(road(q.r)));
    const z = lastQ && c.find((q) => q.r === lastQ.r), t = z ? pp(z) : mean((hard.length ? hard : c).map(pp)), l = [];
    e.forEach(([r, n], j) => {
      delete r['e' + n]; dirty(r);
      softC(r, c[j].i, t, w);
      bare(r, n);
      const m = r.pts.length, a = n ? r.pts[m - 1] : r.pts[0], b = n ? r.pts[m - 2] : r.pts[1];
      l.push({ r, e: n, a: Math.atan2(b[1] - a[1], b[0] - a[0]), h: a[3] / 2 });
    });
    l.sort((a, b) => a.a - b.a);
    const s = [];
    l.forEach((a, n) => {
      const b = l[(n + 1) % l.length], u = mod(b.a - a.a, TAU) || TAU, h = (a.h + b.h) / 2, d = Math.min(h / Math.max(Math.sin(u / 2), 0.01), h * 1.35), v = a.a + u / 2;
      const p = { x: t.x + Math.cos(v) * d, y: t.y + Math.sin(v) * d, z: t.z };
      s.push([a.r, ed(endIdx(a.r, a.e), a.e ? 'r' : 'l', p)], [b.r, ed(endIdx(b.r, b.e), b.e ? 'l' : 'r', p)]);
    });
    for (const q of l) setEdges(q.r, s.filter((x) => x[0] === q.r).map((x) => x[1]));
    S.psel = l.map((q) => ({ r: q.r.id, i: endIdx(q.r, q.e), k: 'c' }));
  }

  /* ---- runs of neighbouring points that are sewn to one another ---- */
  function runOf(r, k, l) {
    const n = r.pts.length, v = [...new Set(l.map((p) => p.i))].sort((a, b) => a - b);
    if (!r.closed) return { r, k, i: v[0], n: v.at(-1) - v[0] + 1, full: false };
    if (v.length >= n - 1) return { r, k, i: 0, n, full: true };
    let g = 0, a = 0;
    v.forEach((x, j) => { const b = (j + 1) % v.length, d = mod(v[b] - x, n) || n; if (d > g) { g = d; a = b; } });
    return { r, k, i: v[a], n: n - g + 1, full: false };
  }
  const runP = (u) => Array.from({ length: u.n }, (_, j) => ({ r: u.r.id, i: (u.i + j) % u.r.pts.length, k: u.k }));
  const nearIdx = (r, k, t) => { let b = 0, bd = 1e18; r.pts.forEach((_, i) => { const d = dist(ppos(r, i, k), t); if (d < bd) { bd = d; b = i; } }); return b; };
  function trim(u, o) {
    const p = runP(o).map(pp), n = u.r.pts.length, di = (a, b) => mod(b - a, n);
    let a = nearIdx(u.r, u.k, p[0]), b = nearIdx(u.r, u.k, p.at(-1));
    if (di(a, b) > di(b, a)) [a, b] = [b, a];
    if (a === b) b = (a + 1) % n;
    u.i = a; u.n = di(a, b) + 1; u.full = false;
  }
  /** Gives a run as many points as the run o has, in the order of o. */
  function matched(u, o) {
    const t = runP(o).map(pp), m = t.length, r = u.r, k = u.k;
    if (u.full && o.full) {
      const f0 = area(o.r.pts);
      rotate(r, nearIdx(r, k, t[0]));
      const L = geo(r).L, nw = t.map((_, j) => [mid(r, (L * j) / m), null]), f = area(r.pts) * f0 > 0;
      if (r.pts.length !== m) keepPlaces(r, nw);
      return t.map((_, j) => ({ r: r.id, i: f ? j : (m - j) % m, k }));
    }
    if (r.closed) { rotate(r, u.i); u.i = 0; }
    if (u.n !== m) {
      const g = geo(r), a = g.S[u.i * SUB], b = g.S[(u.i + u.n - 1) * SUB], e = u.i + u.n;
      const nw = r.pts.slice(0, u.i).map((p, i) => [p, i]);
      for (let j = 0; j < m; j++) nw.push(j === 0 ? [r.pts[u.i], u.i] : j === m - 1 ? [r.pts[e - 1], e - 1] : [mid(r, a + ((b - a) * j) / (m - 1)), null]);
      for (let i = e; i < r.pts.length; i++) nw.push([r.pts[i], i]);
      keepPlaces(r, nw);
      u.n = m;
    }
    const l = runP(u), p = pp(l[0]), q = pp(l.at(-1)), a = t[0], b = t[m - 1];
    if (dist(p, a) + dist(q, b) > dist(p, b) + dist(q, a)) l.reverse();
    return l;
  }

  function dropPts(r, del) {
    if (r.pts.length < del.size + (r.closed ? 4 : 2)) { C.tell('opTooFew'); return false; }
    keepPlaces(r, r.pts.map((p, i) => [p, i]).filter(([, i]) => !del.has(i)));
    own(r);
    return true;
  }

  /* ---- merge ---- */
  function merge(toLast) {
    if (!S.ed) return;
    if (S.psel.some((q) => isBall(road(q.r)))) { C.tell('opBallAlone'); return; }
    // One end with another just beside it, as after a cut.
    if (S.psel.length === 1 && S.psel[0].k === 'c' && isEnd(S.psel[0])) {
      const q = S.psel[0], p = pp(q), e = q.i > 0 ? 1 : 0;
      if (doc().roads.some((o) => !o.closed && [0, 1].some((f) => (o.id !== q.r || f !== e) && hyp(lastPt(o, f)[0] - p.x, lastPt(o, f)[1] - p.y) < 2)) && unite([[road(q.r), e]], [], true)) return;
    }
    if (C.toEdge?.()) return;
    if (S.psel.length < 2) { C.tell('opPickTwo'); return; }
    const z = S.psel.at(-1), g = welds(), p = [...S.psel];
    for (const w of g) if (w.some(picked)) for (const q of w) if (!hasQ(p, q)) p.push(q);
    const by = byRoad(p), last = toLast ? z : null, names = () => by.map(([id]) => road(id)?.name).filter(Boolean).join(', ');

    if (by.length === 1) {
      const r = road(p[0].r), c = p.filter((q) => q.k === 'c'), n = r.pts.length;
      if (!r.closed && p.length === 2 && c.length === 2 && Math.abs(c[0].i - c[1].i) === n - 1) {
        if (geo(r).L <= 60) { C.tell('opTooShort'); return; }
        S.psel = [];
        C.join({ r, end: 1 }, { r, end: 0 });
        return;
      }
      const t = last ? pp(z) : mean(p.map(pp));
      if (c.length) {
        const keep = z.k === 'c' ? z.i : c[0].i, del = new Set(c.map((q) => q.i).filter((i) => i !== keep));
        if (del.size && !dropPts(r, del)) return;
        const sh = (i) => i - [...del].filter((d) => d < i).length, j = sh(keep);
        const e = p.filter((q) => q.k !== 'c' && !del.has(q.i)).map((q) => ed(sh(q.i), q.k, t));
        r.pts[j][0] = t.x; r.pts[j][1] = t.y; r.pts[j][2] = t.z;
        own(r); setEdges(r, e);
        S.psel = [{ r: r.id, i: j, k: 'c' }];
      } else {
        const e = p.map((q) => ed(q.i, q.k, t));
        setEdges(r, e); recenter(r, e.map((q) => q.i), holdC(g, r.id));
        S.psel = p;
      }
      C.commit(); C.tell('opMerged');
      return;
    }

    const ends = by.map(([id, l]) => {
      const r = road(id), i = l[0].i;
      return !r.closed && l.every((q) => q.i === i) && (i === 0 || i === r.pts.length - 1) && (l.some((q) => q.k === 'c') || l.length > 1) ? [r, i > 0 ? 1 : 0] : null;
    });
    if (ends.every(Boolean)) {
      junction(ends, last, g);
      if (ends.length === 2 && unite(ends.slice(0, 1), [], true)) return;
      C.commit(); C.tell('opRoadsMerged', names());
      return;
    }

    // Of every road the side that lies nearest to the others.
    const u = by.map(([id, l]) => {
      const ks = [...new Set(l.map((q) => q.k))];
      let k = ks[0];
      if (ks.length > 1) {
        const o = p.filter((q) => q.r !== id).map(pp);
        let d = 1e18;
        for (const v of ks) { const q = l.filter((x) => x.k === v).map(pp), e = q.reduce((s, a) => s + Math.min(...o.map((b) => dist(a, b))), 0) / q.length; if (e < d) { d = e; k = v; } }
      }
      return { r: road(id), k, l: l.filter((q) => q.k === k) };
    });
    const hard = u.map((_, i) => i).filter((i) => !isSoft(u[i].r)), rf = last ? Math.max(0, u.findIndex((q) => q.r.id === z.r)) : hard[0] ?? 0, one = u.find((q) => q.l.length < 2);
    if (one) {
      const o = pp(one.l[0]);
      const q = u.map((v, i) => (last && i === rf && hasQ(v.l, z) ? z : v.l.reduce((a, b) => (dist(pp(b), o) < dist(pp(a), o) ? b : a))));
      const inn = q.filter((x) => x.k === 'c' && !isSoft(road(x.r)) && !isEnd(x)), h = q.filter((x) => !isSoft(road(x.r)));
      const t = last ? pp(q[rf]) : mean((inn.length && inn.length < q.length ? inn : h.length ? h : q).map(pp));
      for (const v of q) {
        if (v.k === 'c') softC(road(v.r), v.i, t, g);
        else { const x = pp(v); moveBy(grab([v], C.O.soft, C.O.soft, C.O.whole), t.x - x.x, t.y - x.y, t.z - x.z); }
      }
      S.psel = q;
    } else {
      const rs = u.map((v) => runOf(v.r, v.k, v.l));
      if (rs[rf].full) { const o = rs.find((q) => !q.full); if (o) trim(rs[rf], o); }
      const a = rs[rf];
      rs.forEach((v, i) => { if (i !== rf && v.full && !a.full) trim(v, a); });
      if (a.r.closed && !a.full) { rotate(a.r, a.i); a.i = 0; }
      const x = rs.map((v, i) => (i === rf ? runP(a) : matched(v, a)));
      const hs = last ? [rf] : hard.length ? hard : x.map((_, i) => i);
      const t = x[rf].map((_, j) => mean(hs.map((h) => pp(x[h][j]))));
      for (const l of x) {
        const r = road(l[0].r);
        if (l[0].k === 'c') {
          const k = grip(r);
          l.forEach((q, j) => { const v = r.pts[q.i]; v[0] = t[j].x; v[1] = t[j].y; v[2] = t[j].z; });
          own(r); regrip(r, k);
        } else {
          setEdges(r, l.map((q, j) => ed(q.i, q.k, t[j])));
          recenter(r, l.map((q) => q.i), holdC(welds(), r.id));
        }
      }
      S.psel = x.flat();
    }
    for (const [id] of by) own(road(id));
    C.commit(); C.tell('opMergedOf', names());
  }

  /* ---- cut ---- */
  /** The end of a cut road goes half a metre back. */
  function back(r, e) {
    const n = r.pts.length, p = r.pts[e ? n - 1 : 0], o = r.pts[e ? n - 2 : 1], l = Math.max(hyp(o[0] - p[0], o[1] - p[1]), 0.01), d = Math.min(0.5, l * 0.4) / l;
    for (let k = 0; k < 4; k++) p[k] = r4(p[k] + (o[k] - p[k]) * d);
    if (p[10]) p[10] = 0;
    dirty(r);
  }
  /** A ring becomes an open road that begins and ends at point i. */
  function openAt(r, i, apart = true) {
    rotate(r, i);
    const k = grip(r), L = geo(r).L, whole = r.feats.map((f) => flen(r, f) >= L - 1), end = r.pts.length * SUB;
    r.pts.push([...r.pts[0]]);
    r.closed = false; delete r.fill; delete r.e0; delete r.e1; turnRing(r); r.own = true;
    if (apart) { back(r, 0); back(r, 1); }
    const g = geo(r), out = [];
    k.F.forEach(([f, x, y], n) => {
      if (whole[n]) { x = 0; y = end; } else if (y < 1e-6) y = end;
      const K = FEAT[f.t];
      if (y > x) { out.push({ ...f, a: lerpA(g.S, x), b: lerpA(g.S, y) }); return; }
      if (K.bell) return;
      const p = { ...f, a: lerpA(g.S, x), b: g.L }, q = { ...f, id: nid(), a: 0, b: lerpA(g.S, y) };
      if (K.step) { const t = ss((p.b - p.a) / (p.b - p.a + q.b)); p.h = r4(f.h * t); q.h = r4(f.h - p.h); }
      if (p.b - p.a > 4) out.push(p);
      if (q.b > 4) out.push(q);
    });
    r.feats = out;
    for (const [o, u] of k.I) o.s = lerpA(g.S, u);
  }
  function cutOpen(r, i) {
    const k = grip(r), sAt = geo(r).S[i * SUB], copy = (pts) => ({ ...JSON.parse(JSON.stringify({ ...r, pts: [], feats: [] })), pts, own: true });
    const a = copy(r.pts.slice(0, i + 1).map((p) => [...p])), b = copy(r.pts.slice(i).map((p) => [...p]));
    delete a.e1; delete b.e0; delete a.plz; delete b.plz;
    b.id = nid(); b.name = C.newName(r);
    back(a, 1); back(b, 0);
    const ga = geo(a), gb = geo(b), m = i * SUB;
    for (const [f, x, y] of k.F) {
      if (y <= m) { a.feats.push({ ...f, a: lerpA(ga.S, x), b: lerpA(ga.S, y) }); continue; }
      if (x >= m) { b.feats.push({ ...f, a: lerpA(gb.S, x - m), b: lerpA(gb.S, y - m) }); continue; }
      const K = FEAT[f.t];
      // The ground keeps its shape, only the name of a half dip or hump goes.
      if (K.bell) continue;
      const p = { ...f, a: lerpA(ga.S, x), b: ga.L }, q = { ...f, a: 0, b: lerpA(gb.S, y - m) };
      if (K.step) { const t = ss((sAt - f.a) / (f.b - f.a)); p.h = r4(f.h * t); q.h = r4(f.h - p.h); }
      const two = p.b - p.a > 4;
      if (q.b - q.a > 4) { if (two) q.id = nid(); b.feats.push(q); }
      if (two) a.feats.push(p);
    }
    for (const [o, u] of k.I) { if (u <= m) o.s = lerpA(ga.S, u); else { o.r = b.id; o.s = lerpA(gb.S, u - m); } }
    const list = doc().roads;
    // Keep the same object for the first half: the selection points at it.
    for (const q of Object.keys(r)) delete r[q];
    Object.assign(r, a); dirty(r);
    list.splice(list.indexOf(r) + 1, 0, b);
    return b;
  }
  /** Cuts at the chosen middle points: an open road becomes two, a ring opens there. The two ends stand 1 m apart. */
  function cutRoad() {
    if (!S.ed) return;
    const mids = S.psel.filter((q) => q.k === 'c');
    if (!mids.length) { C.tell('opCutPickMid'); return; }
    let done = 0, first = null, why = 'opCutPickMid';
    for (const [id, ql] of byRoad(mids)) {
      const r = road(id);
      if (isBall(r)) { why = 'opBallAlone'; continue; }
      if (isFull(r)) { why = 'opCutFilled'; continue; }
      const n = r.pts.length, g = geo(r), ps = r.pts.map((_, i) => g.S[i * SUB]);
      let l = [...new Set(ql.map((q) => q.i))].sort((a, b) => a - b), k = l.length;
      if (!r.closed) { l = l.filter((i) => i > 0 && i + 1 < n); if (l.length < k) why = 'opCutEnd'; }
      k = l.length;
      l = l.filter((i) => !r.feats.some((f) => ['gap', 'drop', 'wfall'].includes(f.t) && has(r, f, ps[i])));
      if (l.length < k) why = 'opCutStep';
      if (!l.length) continue;
      done += l.length;
      const wet = isWet(r), parts = [r];
      if (r.closed) {
        const o = l[0];
        openAt(r, o);
        l = l.slice(1).map((i) => i - o);
        first ??= [r, 0];
      }
      for (const i of l.reverse()) { parts.push(cutOpen(r, i)); if (!first || first[0] === r) first = [r, i]; }
      if (wet) for (const q of parts) C.bridges(q);
    }
    if (!first) { C.tell(why); return; }
    S.one = null; S.ed = first[0].id;
    S.psel = [{ r: first[0].id, i: first[1], k: 'c' }];
    C.select(first[0]);
    C.commit();
    if (done > 1) C.tell('opCutMany', done); else C.tell('opCutOne');
  }

  /* ---- unite ---- */
  /**
   * Two roads of one kind and one width laid end to end become one road without a seam.
   * ends: the ends that were just moved; was: how the roads stood before (only an end that came nearer counts).
   */
  function unite(ends, was, drawn) {
    const last = (r, e) => { const g = geo(r), p = lastPt(r, e), b = at(r, e ? Math.max(g.L - 15, 0) : Math.min(15, g.L)), l = Math.max(hyp(p[0] - b.x, p[1] - b.y), 0.01); return [p, [(p[0] - b.x) / l, (p[1] - b.y) / l]]; };
    const old = (r, e) => { const m = was.find((q) => q.r === r.id); return m ? m.p[e ? m.p.length - 1 : 0] : lastPt(r, e); };
    let best = null;
    for (const [r, e] of ends) {
      if (!r || !doc().roads.includes(r) || r.closed || r.kind === 'field' || isBall(r)) continue;
      const [p, dp] = last(r, e);
      for (const o of doc().roads) {
        if (o.closed || o.kind !== r.kind || (o.cond || 'dry') !== (r.cond || 'dry')) continue;
        for (const f of [0, 1]) {
          if (o === r && (f === e || isWet(r) || geo(r).L <= 100)) continue;
          const [q, dq] = last(o, f);
          if (Math.abs(p[3] - q[3]) > 0.6 || dp[0] * dq[0] + dp[1] * dq[1] > -0.26) continue;
          const vx = p[0] - q[0], vy = p[1] - q[1], al = vx * dq[0] + vy * dq[1], ac = Math.abs(vx * dq[1] - vy * dq[0]), t = Math.min(Math.max(p[3] / 2, 6), 12), d = hyp(vx, vy);
          if (ac > t || al > t || al < (o === r ? -t : -25)) continue;
          if (!drawn) { const a = old(r, e), b = old(o, f); if (d > hyp(a[0] - b[0], a[1] - b[1]) - 0.01) continue; }
          // A third road there makes it a crossing.
          if (doc().roads.some((c) => c !== r && c !== o && !isSoft(c) && c.kind !== 'rail' && (() => { const n = near(c, q[0], q[1], 40); return n && n.d < n.w / 2 && Math.abs(at(c, n.s).z - q[2]) < 3; })())) continue;
          if (!best || d < best.d) best = { d, r, e, o, f, dz: q[2] - p[2] };
        }
      }
    }
    if (!best) return false;
    const { r, e, o, f, dz } = best;
    if (Math.abs(dz) > 3) { C.tell('opUniteZ'); return false; }
    const [q0, dq] = last(o, f), q = q0.slice(0, 4), n = r.pts.length, ix = (k) => (e ? n - 1 - k : k), gap = (r.step || STEP) * 0.5, del = new Set();
    // Points of the moved road past the other end, or right beside it, are not needed.
    for (let k = 1; k < n - 1; k++) { const p = r.pts[ix(k)]; if ((p[0] - q[0]) * dq[0] + (p[1] - q[1]) * dq[1] < gap) del.add(ix(k)); else break; }
    if (r !== o && del.size && !dropPts(r, del)) return false;
    const k = grip(r), g = geo(r), L = g.L, s = r.pts.map((_, i) => g.S[i * SUB]);
    r.pts.forEach((p, i) => { p[2] = r4(p[2] + dz * ss(1 - (e ? L - s[i] : s[i]) / 60)); });
    bare(r, e); delete r['e' + e];
    const p = lastPt(r, e); for (let i = 0; i < 4; i++) p[i] = q[i];
    dirty(r); regrip(r, k);
    S.psel = []; S.one = null;
    // When one has to be turned round it is the moved one.
    const a = { r, end: e }, b = { r: o, end: f };
    const res = e === 0 && f === 0 ? C.join(a, b) : C.join(b, a);
    if (res && isWet(res)) { if (!res.hz) C.riverZ(res); C.bridges(res); C.commit(); }
    if (S.ed && res) S.ed = res.id;
    if (res) C.tell('opUnited', res.name);
    return true;
  }

  /* ---- unmerge ---- */
  function ringOpen(r) {
    delete r.plz; r.feats = r.feats.filter((f) => f.b > f.a);
    r.pts.push([...r.pts[0]]);
    const n = r.pts.length, b = r.pts[n - 2];
    for (let k = 0; k < 2; k++) r.pts[n - 1][k] = (r.pts[n - 1][k] + b[k] * 2) / 3;
    r.closed = false; delete r.fill; turnRing(r); dirty(r);
    const L = geo(r).L;
    for (const i of attached(r)) i.s = Math.min(i.s, L);
    resample(r);
    C.commit();
  }
  /** Opens what was merged: the chosen points go 1 m back. A road that goes on (or is harder than a field) stays. */
  function unmerge() {
    if (!S.ed) return;
    if (!S.psel.length) { C.tell('opUnmergePick'); return; }
    const val = (q) => (isSoft(road(q.r)) ? 0 : q.k === 'c' && !isEnd(q) ? 2 : 1), ws = welds(), t = [...S.psel];
    for (const q of S.psel) if (q.k === 'c' && isEnd(q)) for (const k of ['l', 'r']) if (!hasQ(t, { ...q, k })) t.push({ ...q, k });
    const g = ws.filter((w) => w.some((p) => hasQ(t, p)));
    if (!g.length) {
      const q = S.psel[0], r = road(q.r);
      if (S.psel.length === 1 && q.k === 'c' && r.closed && !r.fill) { rotate(r, q.i); S.psel = []; ringOpen(r); C.tell('opRingOpen'); return; }
      C.tell('opNotMerged');
      return;
    }
    const m = [];
    for (const w of g) {
      const a = w.filter((p) => hasQ(t, p)), b = w.filter((p) => !hasQ(t, p)), top = (l) => Math.max(0, ...l.map(val));
      let out;
      if (!b.length) {
        const lo = Math.min(...a.map(val)), s = a.find((p) => val(p) === 2) || (top(a) > lo ? a.find((p) => val(p) === top(a)) : null);
        out = a.filter((p) => p !== s);
      } else out = top(a) > top(b) ? b : a;
      out.forEach((p, n) => { if (!m.some((x) => sameQ(x.q, p))) m.push({ q: p, d: 1 + n * 0.4 }); });
    }
    const names = [...new Set(g.flat().map((p) => road(p.r).name))].join(', ');
    for (const id of new Set(m.map((x) => x.q.r))) {
      const r = road(id), l = m.filter((x) => x.q.r === id), c = l.filter((x) => x.q.k === 'c').map((x) => ({ ...x, end: isEnd(x.q) })), gr = grip(r), n = r.pts.length, G = geo(r);
      const e = ws.flat().filter((p) => p.r === id && p.k !== 'c' && !l.some((x) => sameQ(x.q, p)) && !c.some((x) => x.q.i === p.i && x.end)).map((p) => ed(p.i, p.k, ppos(r, p.i, p.k)));
      const go = l.filter((x) => x.q.k !== 'c' && !c.some((y) => y.q.i === x.q.i)).map(({ q, d }) => { const p = ppos(r, q.i, q.k), j = q.i * SUB, s = q.k === 'l' ? 1 : -1, v = Math.min(d, r.pts[q.i][3] * 0.3); return { i: q.i, k: q.k, x: p.x + G.TY[j] * s * v, y: p.y - G.TX[j] * s * v }; });
      for (const { q, d, end } of c) {
        const p = r.pts[q.i];
        if (end) {
          const o = r.pts[q.i ? n - 2 : 1], D = hyp(o[0] - p[0], o[1] - p[1]) || 1, v = Math.min(d, D * 0.4);
          p[0] = r4(p[0] + ((o[0] - p[0]) / D) * v); p[1] = r4(p[1] + ((o[1] - p[1]) / D) * v);
          cutPt(p, 4);
        } else {
          const j = q.i * SUB, s = isFull(r) && !inside(r, p[0] - G.TY[j] * 0.5, p[1] + G.TX[j] * 0.5) ? -1 : 1;
          p[0] = r4(p[0] - G.TY[j] * s * d); p[1] = r4(p[1] + G.TX[j] * s * d);
        }
      }
      own(r);
      setEdges(r, [...e, ...go]);
      if (go.length) recenter(r, go.map((q) => q.i), holdC(welds(), id));
      regrip(r, gr);
    }
    const mine = S.psel.filter((q) => q.r === S.ed);
    if (mine.length) S.psel = mine;
    C.commit(); C.tell('opUnmerged', names);
  }

  /** Delete in point mode: middle points go, pulled edges go back. */
  function delPts() {
    if (!S.psel.length) { C.tell('opPickPoint'); return; }
    for (const [id, l] of byRoad(S.psel)) {
      const r = road(id);
      straight(r, l.filter((p) => p.k !== 'c'));
      const del = new Set(l.filter((p) => p.k === 'c').map((p) => p.i));
      if (del.size) dropPts(r, del);
    }
    S.psel = [];
    C.commit();
  }

  /** After undo or loading: forget places that no longer exist. */
  function sync() {
    if (S.ed && !road(S.ed)) { S.ed = 0; S.psel = []; }
    S.psel = S.psel.filter((q) => { const r = road(q.r); return r && q.i < r.pts.length; });
    if (S.one) { const r = road(S.one.id); if (!r || r.pts.length !== S.one.n) S.one = null; }
  }
  const refreshWelds = () => { S.weld = new Set(welds().flat().map(key)); };

  return {
    S, key, picked, sides, ppos, pp, isEnd, ed, byRoad, setEdges, mid, bare, straight, keepPlaces, refine, rotate, recenter, welds, holdC, holdEdges,
    isFull, grab, put, moveBy, warp, liftTo, nudge, settle, softC, dropPts, merge, runOf, openAt, cutRoad, unite, unmerge, ringOpen, delPts, sync, refreshWelds, mean, dist,
  };
}
