// More work on the points of a road: a stretch made straight, a road cut lengthwise into two halves,
// and an end that is laid onto the edge of another road. The rest of point editing is in roadops.js.
//
// Pieces of a road that was cut lengthwise share `fam` (the family, they move together as an object);
// two halves lying side by side share `lane`. Their ends stay on the whole road, between them they move apart.

import { SUB, ss, r4, idx, lerpA } from './roadgeo.js';
import { isBall, isFull, isWet } from './roadops.js';

const mod = (a, n) => ((a % n) + n) % n;
const hyp = Math.hypot;
const { PI } = Math;
const clone = (o) => JSON.parse(JSON.stringify(o));

export function createRoadExtra(C, OPS, JNT) {
  const { geo, dirty, has, grip, regrip, nid, FEAT } = C;
  const doc = () => C.doc(), road = (id) => C.byId(id), S = OPS.S;
  const endOf = (r, i) => (r.closed ? -1 : i === 0 ? 0 : i === r.pts.length - 1 ? 1 : -1);
  const ed = (i, k, p) => ({ i, k, x: p.x, y: p.y, z: p.z });

  /* ---- families ---- */
  const kin = (r) => (r.fam ? doc().roads.filter((q) => q.fam === r.fam) : [r]);
  /** Ends of the pieces of one cut road that hang together: "road/end" -> [[road, end]] on the other side of the seam. */
  function ties(ws) {
    const o = new Map();
    if (!doc().roads.some((r) => r.fam)) return o;
    for (const g of ws || OPS.welds()) {
      const e = [];
      for (const q of g) { const r = road(q.r), n = r?.fam ? endOf(r, q.i) : -1; if (n >= 0) e.push([r, n]); }
      for (const [a, x] of e) for (const [b, y] of e) {
        if (a === b || a.fam !== b.fam || a.lane === b.lane) continue;
        const k = `${a.id}/${x}`, l = o.get(k) || [];
        if (!l.some((q) => q[0] === b.id && q[1] === y)) l.push([b.id, y]);
        o.set(k, l);
      }
    }
    return o;
  }
  /** The end of a half belongs to the whole road. */
  const held = (r, e, tie) => !!r.lane && e >= 0 && (tie.get(`${r.id}/${e}`) || []).some(([id]) => !road(id).lane);
  /** The same for a place: such an end is not shown as a point of its own. */
  let TC = null;
  function tiesNow() {
    const g = doc().roads.map(geo);
    if (!TC || TC.g.length !== g.length || g.some((q, i) => q !== TC.g[i])) TC = { g, t: ties() };
    return TC.t;
  }
  const hidden = (r, i) => !!r.lane && endOf(r, i) >= 0 && held(r, endOf(r, i), tiesNow());

  /** How much every point goes along with q when the road is one of a family: softly through the seams. */
  function flow(q, R, ws) {
    const tie = ties(ws), r0 = road(q.r), lv = !!r0.lane, seen = new Set(), out = new Map();
    const go = (id, from, up, d0) => {
      if (d0 > R || seen.has(`${id}/${up}`)) return 1e18;
      seen.add(`${id}/${up}`);
      const r = road(id), g = geo(r), end = d0 + (up ? g.L - from : from), n = tie.get(`${id}/${up ? 1 : 0}`);
      let hold = 1e18;
      if (n) {
        if (lv && n.some(([o]) => !road(o).lane)) hold = end;
        else for (const [o, e] of n) hold = Math.min(hold, go(o, e ? geo(road(o)).L : 0, !e, end));
      }
      if (!out.has(id)) out.set(id, new Array(r.pts.length).fill(0));
      const a = out.get(id);
      for (let i = 0; i < a.length; i++) {
        const s = g.S[i * SUB];
        if (up ? s < from - 1e-6 : s > from + 1e-6) continue;
        const d = d0 + Math.abs(s - from), m = Math.min(R, hold);
        a[i] = Math.max(a[i], hold - d < 0.01 ? 0 : d < 1e-9 || R > 1e8 ? 1 : d >= m ? 0 : 0.5 + 0.5 * Math.cos((PI * d) / m));
      }
      return hold;
    };
    const s = geo(r0).S[q.i * SUB];
    go(q.r, s, true, 0); go(q.r, s, false, 0);
    if (held(r0, endOf(r0, q.i), tie)) out.get(q.r)[q.i] = 0;
    return out;
  }
  /** After every change: pieces that no longer hang together are roads of their own. */
  function refam() {
    const rs = doc().roads;
    if (!rs.some((r) => r.fam || r.lane)) return;
    const n = new Map();
    for (const r of rs) if (r.lane) n.set(r.lane, (n.get(r.lane) || 0) + 1);
    for (const r of rs) if (r.lane && n.get(r.lane) < 2) delete r.lane;
    const tie = ties(), done = new Set(), used = new Set();
    for (const r of rs) {
      if (!r.fam || done.has(r.id)) continue;
      const l = [r.id], f = r.fam;
      for (const id of l) {
        const me = road(id), next = [0, 1].flatMap((e) => (tie.get(`${id}/${e}`) || []).map((q) => q[0]));
        if (me.lane) next.push(...rs.filter((q) => q.lane === me.lane && q.fam === f).map((q) => q.id));
        for (const q of next) if (!l.includes(q)) l.push(q);
      }
      for (const id of l) done.add(id);
      const to = l.length < 2 ? 0 : used.has(f) ? nid() : f;
      used.add(f);
      for (const id of l) if (to) road(id).fam = to; else delete road(id).fam;
    }
  }

  /** Two roads became one: whoever belonged to the family of o belongs to that of r now. */
  function wed(r, o) {
    if (r.fam && o.fam && r.fam !== o.fam) { const f = o.fam; for (const q of doc().roads) if (q.fam === f) q.fam = r.fam; }
    if (!r.fam && o.fam) r.fam = o.fam;
    if (!r.lane && o.lane) r.lane = o.lane;
  }

  /* ---- a straight stretch ---- */
  /** The road between two of its middle points becomes straight; heights stay, the width goes evenly from one to the other. */
  function straighten(a, b) {
    if (a.r !== b.r || a.i === b.i) { C.tell('opSameRoad'); return false; }
    const r = road(a.r), n = r.pts.length;
    let i = Math.min(a.i, b.i), m = Math.abs(a.i - b.i);
    if (r.closed && m * 2 > n) { i = Math.max(a.i, b.i); m = n - m; }
    const l = Array.from({ length: m - 1 }, (_, k) => (i + 1 + k) % n), j = (i + m) % n;
    if (OPS.welds().flat().some((q) => q.r === r.id && q.k === 'c' && l.includes(q.i))) { C.tell('opStraightWeld'); return false; }
    const g = geo(r), p = OPS.ppos(r, i, 'c'), q = OPS.ppos(r, j, 'c');
    const wide = (x) => { const u = OPS.ppos(r, x, 'l'), v = OPS.ppos(r, x, 'r'); return hyp(u.x - v.x, u.y - v.y); };
    const w0 = wide(i), w1 = wide(j), far = (x) => (r.closed ? mod(g.S[x * SUB] - g.S[i * SUB], g.L) : g.S[x * SUB] - g.S[i * SUB]);
    const T = l.map((x) => far(x) / Math.max(far(j), 0.01)), k = grip(r);
    OPS.holdEdges(r, () => {
      l.forEach((x, y) => { const t = T[y]; r.pts[x] = [r4(p.x + (q.x - p.x) * t), r4(p.y + (q.y - p.y) * t), r.pts[x][2], r4(w0 + (w1 - w0) * t)]; });
      delete r.plz; delete r.ring; r.own = true;
    });
    dirty(r); regrip(r, k);
    OPS.refine(r);
    let best = 0, bd = 1e18;
    r.pts.forEach((v, x) => { const d = hyp(v[0] - q.x, v[1] - q.y); if (d < bd) { bd = d; best = x; } });
    S.psel = [{ r: r.id, i: best, k: 'c' }]; S.one = null;
    C.commit(); C.tell('opStraight');
    return true;
  }
  /** The two chosen middle points, when exactly two of one road are chosen. */
  const pair = () => { const l = S.psel.filter((q) => q.k === 'c'); return l.length === 2 && l[0].r === l[1].r ? l : null; };
  const straightSel = () => { const l = pair(); if (l) return straighten(l[0], l[1]); C.tell('opStraightPick'); return false; };

  /* ---- an end on the edge of another road ---- */
  /** Corners of the chosen ends go exactly onto the edge beside them. reach: how far they are looked for. */
  function cling(reach) {
    const ends = [], tie = ties();
    for (const q of S.psel) { const r = road(q.r), e = r ? endOf(r, q.i) : -1; if (e >= 0 && !isWet(r) && !isBall(r) && !tie.has(`${r.id}/${e}`) && !ends.some((x) => x[0] === r && x[1] === e)) ends.push([r, e]); }
    let n = 0;
    for (const [r, e] of ends) {
      const mine = new Set(kin(r).map((q) => q.id)), i = e ? r.pts.length - 1 : 0, ws = OPS.welds(), flat = ws.flat();
      const look = () => {
        const c = OPS.ppos(r, i, 'c');
        let best = null;
        for (const b of doc().roads) {
          if (isWet(b) || isBall(b) || b.kind === 'rail' || b.hide || mine.has(b.id) || !JNT.edgeAt(b, c.x, c.y, r.pts[i][3] * 0.6 + reach)) continue;
          let sum = 0, bad = false;
          const l = [];
          for (const k of ['l', 'r']) {
            const p = OPS.ppos(r, i, k), v = JNT.edgeAt(b, p.x, p.y, reach);
            if (!v) { sum += 100; continue; }
            const dz = Math.abs(v.p[2] - p.z);
            if (dz > 15) { bad = true; break; }
            sum += v.d + dz * 0.2;
            if (!flat.some((q) => q.r === r.id && q.i === i && q.k === k)) l.push({ i, k, x: v.p[0], y: v.p[1], z: v.p[2] });
          }
          // Both corners in one place would shut the road.
          if (bad || !l.length || (l.length === 2 && hyp(l[0].x - l[1].x, l[0].y - l[1].y) < r.pts[i][3] * 0.4)) continue;
          if (!best || sum < best.sum) best = { sum, l };
        }
        return best?.l || [];
      };
      let l = look();
      if (!l.length) continue;
      // Another height: the road climbs there softly, not in one step.
      const dz = l.reduce((s, q) => s + q.z - OPS.ppos(r, q.i, q.k).z, 0) / l.length;
      if (Math.abs(dz) > 0.3) {
        OPS.moveBy(OPS.grab([{ r: r.id, i, k: 'c' }], Math.max(C.O.zsoft, Math.abs(dz) * 8), 0, false).filter((m) => m.r === r.id), 0, 0, dz);
        const again = look(); if (again.length) l = again;
      }
      delete r['e' + e]; dirty(r);
      OPS.setEdges(r, l);
      OPS.recenter(r, [i], OPS.holdC(ws, r.id));
      r.own = true; delete r.plz; dirty(r);
      n++;
    }
    return n > 0;
  }
  /** M with one end alone: it goes onto the edge beside it. */
  function mergeEdge() {
    const q = S.psel[0];
    if (!q || !OPS.isEnd(q) || !S.psel.every((p) => p.r === q.r && p.i === q.i)) return false;
    if (!cling(7)) return false;
    C.commit(); C.tell('opOnEdge');
    return true;
  }

  /* ---- a road cut lengthwise ---- */
  /** A piece of an open road from point i to point j with what lies on it; pieces that need a new number get id 0. */
  function part(o, k, i, j) {
    const q = { ...clone({ ...o, pts: [], feats: [] }), pts: o.pts.slice(i, j + 1).map((p) => [...p]), own: true };
    if (i > 0) delete q.e0;
    if (j + 1 < o.pts.length) delete q.e1;
    delete q.plz; delete q.ring;
    const g = geo(q), og = geo(o), lo = i * SUB, hi = j * SUB;
    for (const [f, x, y] of k.F) {
      const u = Math.max(x, lo), v = Math.min(y, hi);
      if (v <= u) continue;
      const p = { ...f, a: lerpA(g.S, u - lo), b: lerpA(g.S, v - lo) };
      if (x < lo - 1e-6 || y > hi + 1e-6) {
        const K = FEAT[f.t];
        if (K.bell || p.b - p.a <= 4) continue;
        if (K.step) { const t = (w) => ss((lerpA(og.S, w) - f.a) / (f.b - f.a)); p.h = r4(f.h * (t(v) - t(u))); }
        if (x < lo - 1e-6) p.id = 0;
      }
      q.feats.push(p);
    }
    return q;
  }
  /** Between two chosen middle points the road becomes two halves side by side, each with middle points of its own. */
  function lineCut() {
    const mids = S.psel.filter((q) => q.k === 'c');
    if (new Set(mids.map((q) => q.r)).size > 1) { C.tell('opSameRoad'); return false; }
    if (mids.length < 2) { C.tell('opLinePick'); return false; }
    const r = road(mids[0].r);
    if (isWet(r) || isFull(r) || isBall(r) || r.kind === 'rail') { C.tell('opLineRoad'); return false; }
    const u = OPS.runOf(r, 'c', mids), n = r.pts.length, closed = r.closed;
    if (u.full) { C.tell('opLinePick'); return false; }
    if (u.n < 3) { C.tell('opLineNear'); return false; }
    const g0 = geo(r), i = u.i, j = (u.i + u.n - 1) % n, s = (x) => g0.S[x * SUB];
    for (const x of [i, j]) if ((closed || (x > 0 && x + 1 < n)) && r.feats.some((f) => ['gap', 'drop', 'wfall'].includes(f.t) && has(r, f, s(x)))) { C.tell('opCutStep'); return false; }
    const between = (v) => (closed ? mod(v - s(i), g0.L) <= mod(s(j) - s(i), g0.L) : v >= s(i) && v <= s(j));
    if (doc().items.some((q) => (q.t === 'start' || q.t === 'finish') && q.r === r.id && between(q.s))) { C.tell('opLineStart'); return false; }
    // The two edges at every point, before anything is changed.
    const o0 = closed ? i : 0, cs = Array.from({ length: n + (closed ? 1 : 0) }, (_, x) => { const y = (o0 + x) % n; return [OPS.ppos(r, y, 'l'), OPS.ppos(r, y, 'r')]; });
    const a = closed ? 0 : i, b = closed ? u.n - 1 : j;
    if (cs.slice(a, b + 1).some(([p, q]) => hyp(p.x - q.x, p.y - q.y) < 5.99)) { C.tell('opLineThin'); return false; }
    if (closed) OPS.openAt(r, i, false);
    const k = grip(r), last = r.pts.length - 1, fam = r.fam || nid(), lane = nid(), at = doc().roads.indexOf(r), o = r;
    const pin = (q, l) => { for (let x = 0; x < 3; x++) OPS.setEdges(q, l.flatMap(([y, p, v]) => [ed(y, 'l', p), ed(y, 'r', v)])); };
    const whole = [];
    for (const [x, y] of [[0, a], [b, last]]) {
      if (y <= x) continue;
      const q = part(o, k, x, y), l = [];
      if (x === b) l.push([0, ...cs[x]]);
      if (y === a || closed) l.push([y - x, ...cs[y]]);
      pin(q, l);
      if (whole.length) { q.id = 0; q.name = C.newName(o); }
      whole.push([x, y, q]);
    }
    const half = [];
    for (const left of [true, false]) {
      const m = part(o, k, a, b), mg = geo(m), q = part(o, k, a, b), l = [];
      q.pts = q.pts.map((p, x) => {
        const [e, f] = cs[a + x], c = { x: (e.x + f.x) / 2, y: (e.y + f.y) / 2, z: (e.z + f.z) / 2 }, [v, w] = left ? [e, c] : [c, f];
        l.push([x, v, w]);
        const t = [r4((v.x + w.x) / 2), r4((v.y + w.y) / 2), r4((v.z + w.z) / 2), r4(hyp(v.x - w.x, v.y - w.y))];
        return p[10] ? [...t, 0, 0, 0, 0, 0, 0, 1] : t;
      });
      q.feats = []; delete q.e0; delete q.e1; dirty(q);
      pin(q, l);
      const g = geo(q);
      for (const f of m.feats) {
        const K = FEAT[f.t], side = K.side || f.t === 'fence';
        // A lean is in the heights of the edges now.
        if (K.tilt || (side && f.sd && f.sd !== 'both' && (f.sd === 'left') !== left)) continue;
        const p = { ...f, a: lerpA(g.S, idx(mg, f.a)), b: lerpA(g.S, idx(mg, f.b)) };
        if (side) p.sd = left ? 'left' : 'right';
        if (!left) p.id = 0;
        q.feats.push(p);
      }
      if (!left || whole.length) q.id = 0;
      q.name = C.halfName(o.name, left); q.lane = lane;
      half.push(q);
    }
    const all = [...whole.map((w) => w[2]), ...half];
    for (const q of all) { q.fam = fam; if (!q.id) q.id = nid(); for (const f of q.feats) if (!f.id) f.id = nid(); }
    const og = geo(o);
    for (const [it, v] of k.I) {
      const lo = a * SUB, hi = b * SUB;
      if (v >= lo && v <= hi) {
        const sd = it.side || 0, h = half[sd >= 0 ? 0 : 1];
        it.r = h.id; it.s = lerpA(geo(h).S, v - lo); it.side = r4(sd + lerpA(og.W, v) * (sd >= 0 ? -0.25 : 0.25));
      } else { const w = whole.find((q) => v >= q[0] * SUB && v <= q[1] * SUB); if (w) { it.r = w[2].id; it.s = lerpA(geo(w[2]).S, v - w[0] * SUB); } }
    }
    doc().roads.splice(at, 1, ...all);
    for (const q of all) dirty(q);
    S.one = null; if (S.ed) S.ed = half[0].id;
    S.psel = [{ r: half[0].id, i: Math.floor(half[0].pts.length / 2), k: 'c' }];
    C.select(half[0]);
    C.commit(); C.tell('opLineDone');
    return true;
  }

  return { wed, kin, ties, hidden, flow, refam, straighten, straightSel, pair, cling, mergeEdge, lineCut };
}
