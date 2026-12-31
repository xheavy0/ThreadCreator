// Joints: where merged roads would leave a gap, a strip closes it by itself.
// Fences: they stand on the edge of a road, a field or the grass beside a road, and leave junctions open.
// The editor hands in its document access through `C`; there is no DOM in here.

import { SUB, ss } from './roadgeo.js';
import { isBall, isFull, isSoft, isWet } from './roadops.js';

const mod = (a, n) => ((a % n) + n) % n;
const hyp = Math.hypot;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const mix3 = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
export const segDist = (x, y, a, b) => { const dx = b[0] - a[0], dy = b[1] - a[1], t = clamp(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy || 1), 0, 1); return hyp(x - a[0] - dx * t, y - a[1] - dy * t); };
const inTri = (x, y, a, b, c) => { const f = (p, q) => (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]), u = f(a, b), v = f(b, c), w = f(c, a); return (u >= 0 && v >= 0 && w >= 0) || (u <= 0 && v <= 0 && w <= 0); };
const farBox = (a, b, d) => a.box[0] > b.box[2] + d || b.box[0] > a.box[2] + d || a.box[1] > b.box[3] + d || b.box[1] > a.box[3] + d;
/** Which sides a fence stands on: 1 left, -1 right. */
export const onVergeEdge = (f) => f.on === 'verge';

export function createJoints(C) {
  const { geo, at, eg, near, inside, has, flen, nid } = C;
  const doc = () => C.doc(), road = (id) => C.byId(id);
  const nr = (r, x, y) => near(r, x, y, 1e9);
  const fSides = (r, f) => (isFull(r) ? [C.sides(r)[1] === 'l' ? 1 : -1] : f.sd === 'left' ? [1] : f.sd === 'right' ? [-1] : [1, -1]);
  const edgeP = (r, j, k) => { const g = geo(r), e = C.lean(r, g.S[j], g.W[j]); return k === 'l' ? [g.LX[j], g.LY[j], g.Z[j] + e[0]] : [g.RX[j], g.RY[j], g.Z[j] + e[1]]; };
  const jointHas = (j, x, y) => { for (let i = 1; i < j.rows.length; i++) { const a = j.rows[i - 1], b = j.rows[i]; if (inTri(x, y, a[0], a[1], b[1]) || inTri(x, y, a[0], b[1], b[0])) return true; } return false; };

  /** The nearest place on the outer edge of a road or a plaza, not further than max: { d, p, k: side, u: place along it }. */
  function edgeAt(b, x, y, max) {
    const g = geo(b), q = g.box;
    if (x < q[0] - max || y < q[1] - max || x > q[2] + max || y > q[3] + max) return null;
    let o = null;
    for (const k of C.sides(b)) {
      if (k === 'c') continue;
      const EX = k === 'l' ? g.LX : g.RX, EY = k === 'l' ? g.LY : g.RY;
      for (let n = 0; n < g.N - 1; n++) {
        const dx = EX[n + 1] - EX[n], dy = EY[n + 1] - EY[n], t = clamp(((x - EX[n]) * dx + (y - EY[n]) * dy) / (dx * dx + dy * dy || 1), 0, 1), d = hyp(x - EX[n] - dx * t, y - EY[n] - dy * t);
        if (d <= max && (!o || d < o.d)) o = { d, k, n, t };
      }
    }
    return o && { d: o.d, p: mix3(edgeP(b, o.n, o.k), edgeP(b, o.n + 1, o.k), o.t), k: o.k, u: o.n + o.t };
  }
  /** The edge from one place to another with every bend of it; round a ring the shorter way. */
  function edgeWay(b, k, u, v) {
    const top = geo(b).N - 1;
    let d = v - u;
    if (b.closed && Math.abs(d) > top / 2) d -= top * Math.sign(d);
    const at_ = (w) => { w = b.closed ? mod(w, top) : clamp(w, 0, top); const n = Math.min(Math.floor(w), top - 1); return mix3(edgeP(b, n, k), edgeP(b, n + 1, k), w - n); };
    const o = [at_(u)], s = d >= 0 ? 1 : -1;
    for (let w = s > 0 ? Math.floor(u) + 1 : Math.ceil(u) - 1; (w - u) * s < Math.abs(d) - 1e-6; w += s) o.push(at_(w));
    o.push(at_(u + d));
    return o;
  }
  /** How near both corners of an end have to be to the edge of the other road to hang on it. */
  const HOLD = 1.5;
  /** An end whose two corners stand on the edge of b takes the shape of that edge: what is open between them is paved. Null when it does not stand there. */
  function seal(a, e, b, c, body) {
    const j = e ? geo(a).N - 1 : 0, l = edgeP(a, j, 'l'), r = edgeP(a, j, 'r');
    const far = (p, max) => { const q = edgeAt(b, p[0], p[1], max); return q && Math.abs(q.p[2] - p[2]) < 2.5 ? q : null; };
    const el = far(l, HOLD), er = el && far(r, HOLD);
    if (!er) return null;
    const w = hyp(l[0] - r[0], l[1] - r[1]), m = mix3(l, r, 0.5);
    // The end as it is drawn: straight, or out to the middle point when that one stands further out.
    const out = (c[0] - m[0]) * body[0] + (c[1] - m[1]) * body[1] < -0.02, n = clamp(Math.ceil(w / 1.5), 8, 48);
    const way = el.k === er.k ? edgeWay(b, el.k, el.u, er.u) : [], cum = [0];
    for (let i = 1; i < way.length; i++) cum.push(cum[i - 1] + hyp(way[i][0] - way[i - 1][0], way[i][1] - way[i - 1][1]));
    const len = cum.at(-1), good = way.length > 1 && len > 0.5 && len < w * 3;
    let ts = Array.from({ length: n + 1 }, (_, i) => i / n);
    // Every bend of the edge has a row of its own.
    if (good) ts = [...ts, ...cum.map((v) => v / len)].sort((p, q) => p - q).filter((v, i, o) => !i || v - o[i - 1] > 1e-4);
    const along = (t) => { const v = t * len; let i = 0; while (i + 2 < cum.length && cum[i + 1] < v) i++; return mix3(way[i], way[i + 1], clamp((v - cum[i]) / Math.max(cum[i + 1] - cum[i], 1e-9), 0, 1)); };
    const rows = [], lid = [];
    let open = 0, over = 0;
    for (const t of ts) {
      const p = !out ? mix3(l, r, t) : t < 0.5 ? mix3(l, c, t * 2) : mix3(c, r, t * 2 - 1), on = near(b, p[0], p[1], 60);
      let q = p, v = far(p, Math.max(w * 0.6, HOLD));
      if (!(on && on.d < on.w / 2) && !inside(b, p[0], p[1])) {
        if (good) { q = along(t); open = Math.max(open, v ? v.d : w); } else { if (!v) return null; q = v.p; open = Math.max(open, v.d); }
        lid.push([q, q]);
      } else { lid.push([p, good ? along(t) : v ? v.p : p]); if (v) over = Math.max(over, v.d); }
      // A little under both, so that no line of light is left.
      const k = at(b, nr(b, q[0], q[1]).s), d = hyp(k.x - q[0], k.y - q[1]) || 1, s = q === p ? 0 : Math.min(0.3, d / 2);
      rows.push([[p[0] + body[0] * 0.3, p[1] + body[1] * 0.3, p[2]], [q[0] + ((k.x - q[0]) / d) * s, q[1] + ((k.y - q[1]) / d) * s, q[2]]]);
    }
    const o = [];
    if (open > 0.03) o.push({ a: a.id, b: b.id, rows, q: null, hid: [], sew: true, m: '', s: null });
    // Where the end runs over the edge, the other road covers it, so that the two do not lie in one plane.
    if (over > 0.05) o.push({ a: b.id, b: a.id, rows: lid, q: null, hid: [], sew: true, m: '', s: null });
    return o;
  }

  /** One end of road a beside road b: the strips that close the wedge on both sides. */
  function besideRoad(out, a, e, b, j, c, body) {
    const g = geo(a), gb = geo(b);
    for (const k of ['l', 'r']) {
      const kk = edgeP(a, j, k), kn = near(b, kk[0], kk[1], 60);
      if (!kn || kn.d < kn.w / 2 - 0.03 || inside(b, kk[0], kk[1]) || Math.abs(at(b, kn.s).z - kk[2]) > 2.5) continue;
      let x = null;
      for (const m of C.sides(b)) {
        if (m === 'c') continue;
        const EX = m === 'l' ? gb.LX : gb.RX, EY = m === 'l' ? gb.LY : gb.RY, ux = kk[0] - c[0], uy = kk[1] - c[1];
        for (let n = 0; n < gb.N - 1; n++) {
          const ax = EX[n], ay = EY[n], vx = EX[n + 1] - ax, vy = EY[n + 1] - ay, d = ux * vy - uy * vx;
          if (Math.abs(d) > 1e-9) {
            const s = ((ax - c[0]) * vy - (ay - c[1]) * vx) / d, t = ((ax - c[0]) * uy - (ay - c[1]) * ux) / d;
            if (s >= -0.001 && s <= 1 && t >= 0 && t <= 1 && (!x || x.near > 0 || s > x.s)) x = { near: 0, s, m, u: n + t };
          }
          if (!x || x.near > 0) {
            const t = clamp(((c[0] - ax) * vx + (c[1] - ay) * vy) / (vx * vx + vy * vy || 1), 0, 1), q = hyp(ax + vx * t - c[0], ay + vy * t - c[1]);
            if (q < 2 && (!x || q < x.near)) x = { near: q + 1e-6, s: 0, m, u: n + t };
          }
        }
      }
      if (!x) continue;
      const EX = x.m === 'l' ? gb.LX : gb.RX, EY = x.m === 'l' ? gb.LY : gb.RY, top = gb.N - 1;
      const pt = (u) => { u = b.closed ? mod(u, top) : clamp(u, 0, top); const n = Math.min(Math.floor(u), gb.N - 2); return mix3(edgeP(b, n, x.m), edgeP(b, n + 1, x.m), u - n); };
      const x0 = pt(x.u), h = hyp(kk[0] - x0[0], kk[1] - x0[1]);
      if (h < 0.05 || h > g.W[j] * 1.5) continue;
      const n0 = Math.min(Math.floor(x.u), gb.N - 2), tl = hyp(EX[n0 + 1] - EX[n0], EY[n0 + 1] - EY[n0]) || 1, tx = (EX[n0 + 1] - EX[n0]) / tl, ty = (EY[n0 + 1] - EY[n0]) / tl;
      let dt = -(tx * body[0] + ty * body[1]);
      if (Math.abs(dt) < 0.2) dt = tx * (kk[0] - x0[0]) + ty * (kk[1] - x0[1]);
      const fwd = dt >= 0, len = clamp(h * 1.6, 2, 30), edge = [x0];
      let u = x.u, run = 0;
      for (let n = 0; n < 400 && run < len; n++) {
        const v = fwd ? Math.floor(u + 1e-6) + 1 : Math.ceil(u - 1e-6) - 1;
        if (!b.closed && (v < 0 || v > top)) break;
        const q = edge.at(-1), p = pt(v), l = hyp(p[0] - q[0], p[1] - q[1]);
        if (run + l > len && l > 0) { const t = (len - run) / l; edge.push(mix3(q, p, t)); u += (v - u) * t; run = len; }
        else { if (l > 0.001) edge.push(p); run += l; u = v; }
      }
      if (edge.length < 2) continue;
      const e0 = edge.at(-1), e1 = edge.at(-2), kb = edgeP(a, e ? j - 1 : j + 1, k);
      const unit = (p, q) => { const l = hyp(p, q) || 1; return [p / l, q / l]; };
      const [ax, ay] = unit(kk[0] - kb[0], kk[1] - kb[1]), [bx, by] = unit(e1[0] - e0[0], e1[1] - e0[1]);
      const d = ax * by - ay * bx, wx = e0[0] - kk[0], wy = e0[1] - kk[1], s = (wx * by - wy * bx) / d, t = (wx * ay - wy * ax) / d, far = hyp(wx, wy) * 1.2;
      const cp = Math.abs(d) > 0.03 && s > 0 && t > 0 && s < far && t < far ? [kk[0] + ax * s, kk[1] + ay * s] : [(kk[0] + e0[0]) * 0.35 + x0[0] * 0.3, (kk[1] + e0[1]) * 0.35 + x0[1] * 0.3];
      const cum = [0];
      for (let n = 1; n < edge.length; n++) cum.push(cum[n - 1] + hyp(edge[n][0] - edge[n - 1][0], edge[n][1] - edge[n - 1][1]));
      const on = (v) => { v *= cum.at(-1); let n = 0; while (n < cum.length - 2 && cum[n + 1] < v) n++; return mix3(edge[n], edge[n + 1], clamp((v - cum[n]) / (cum[n + 1] - cum[n] || 1), 0, 1)); };
      const rows = [];
      for (let n = 0; n <= 10; n++) {
        const v = n / 10, w = 1 - v, p = on(v), m = at(b, nr(b, p[0], p[1]).s), D = hyp(m.x - p[0], m.y - p[1]) || 1, sh = Math.min(D / 2, 0.3);
        rows.push([[p[0] + ((m.x - p[0]) / D) * sh, p[1] + ((m.y - p[1]) / D) * sh, p[2]],
          [w * w * kk[0] + 2 * w * v * cp[0] + v * v * e0[0], w * w * kk[1] + 2 * w * v * cp[1] + v * v * e0[1], kk[2] + (e0[2] - kk[2]) * ss(v)]]);
      }
      const q = rows.map((r) => r[1]), f = (p) => [p[0] + body[0] * 0.3, p[1] + body[1] * 0.3, p[2]];
      rows.unshift([f(rows[0][0]), f(kk)]);
      out.push({ a: a.id, b: b.id, rows, q, hid: [], k: true, m: x.m, s: [nr(b, x0[0], x0[1]).s, nr(b, e0[0], e0[1]).s] });
    }
  }

  function find() {
    const out = [], ws = C.welds().filter((g) => g.some((p) => p.r !== g[0].r)), rs = doc().roads.filter((r) => !isWet(r) && !isBall(r) && r.kind !== 'rail');
    const skip = (id) => { const r = road(id); return !r || isWet(r) || isBall(r) || r.kind === 'rail'; };
    const isEnd = (q) => { const r = road(q.r); return !r.closed && (q.i === 0 || q.i === r.pts.length - 1); };
    for (const a of rs) {
      if (a.closed || isSoft(a)) continue;
      const g = geo(a);
      for (const e of [0, 1]) {
        const i = e ? a.pts.length - 1 : 0, j = e ? g.N - 1 : 0, c = [g.X[j], g.Y[j], g.Z[j]];
        const mine = ws.filter((w) => w.some((p) => p.r === a.id && p.i === i));
        const bi = e ? Math.max(0, j - 2) : Math.min(2, g.N - 1), bl = hyp(g.X[bi] - c[0], g.Y[bi] - c[1]) || 1, body = [(g.X[bi] - c[0]) / bl, (g.Y[bi] - c[1]) / bl];
        for (const b of rs) {
          if (b === a || (a.fam && a.fam === b.fam)) continue;
          const kiss = mine.some((w) => w.some((p) => p.r === a.id && p.k === 'c') && w.some((p) => p.r === b.id && p.k === 'c' && isEnd(p))), on = kiss ? null : seal(a, e, b, c, body);
          if (on) { out.push(...on); continue; }
          if (isSoft(b)) continue;
          const n = near(b, c[0], c[1], 40);
          if (!n) continue;
          const tied = mine.some((w) => w.some((p) => p.r === b.id));
          const cc = mine.find((w) => w.some((p) => p.r === a.id && p.k === 'c') && w.some((p) => p.r === b.id && p.k === 'c' && isEnd(p)));
          if ((!tied && !(n.d < n.w / 2 || inside(b, c[0], c[1]))) || Math.abs(at(b, n.s).z - c[2]) > 2) continue;
          if (cc) {
            if (a.id > b.id) continue;
            const f = cc.find((p) => p.r === b.id && p.k === 'c').i > 0 ? 1 : 0, jb = f ? geo(b).N - 1 : 0;
            for (const s of [0, 1]) {
              const p = edgeP(a, j, e ^ s ? 'r' : 'l'), q = edgeP(b, jb, f ^ s ? 'l' : 'r');
              if (hyp(p[0] - q[0], p[1] - q[1]) < 0.08) continue;
              const ib = nr(b, p[0], p[1]), ia = nr(a, q[0], q[1]);
              if (ib.d < ib.w / 2 - 0.05 && ia.d < ia.w / 2 - 0.05) continue;
              out.push({ a: a.id, b: b.id, rows: [[c, p], [c, q]], q: [p, q], hid: [], m: '', s: null });
            }
          } else besideRoad(out, a, e, b, j, c, body);
        }
      }
    }
    // Sewn edges: tiny slits between them are closed.
    const where = new Map(), key = (q, i = q.i) => `${q.r}/${i}/${q.k}`;
    ws.forEach((w, n) => { for (const p of w) if (p.k !== 'c') where.set(key(p), n); });
    for (const w of ws) for (const p of w) {
      if (p.k === 'c' || skip(p.r)) continue;
      const pr = road(p.r), n = pr.pts.length, o = where.get(key(p, pr.closed ? (p.i + 1) % n : p.i + 1));
      if (o === undefined) continue;
      for (const q of w) {
        if (q.r === p.r || q.k === 'c' || q.r < p.r || skip(q.r)) continue;
        const qr = road(q.r), m = qr.pts.length, v = ws[o].find((x) => x.r === q.r && x.k === q.k && (Math.abs(x.i - q.i) === 1 || (qr.closed && Math.abs(x.i - q.i) === m - 1)));
        if (!v) continue;
        const up = v.i === q.i + 1 || (qr.closed && v.i === 0 && q.i === m - 1 && m > 2), nn = geo(qr).N - 1, rows = [];
        let d = 0;
        for (let s = 0; s <= SUB; s++) {
          const A = edgeP(pr, p.i * SUB + s, p.k), t = q.i * SUB + (up ? s : -s), B = edgeP(qr, qr.closed ? mod(t, nn) : clamp(t, 0, nn), q.k);
          d = Math.max(d, hyp(A[0] - B[0], A[1] - B[1]));
          rows.push([A, B]);
        }
        if (d > 0.02) out.push({ a: isSoft(pr) ? q.r : p.r, b: isSoft(pr) ? p.r : q.r, rows, q: null, hid: [], sew: true, m: '', s: null });
      }
    }
    // A free side that runs over a third road is no edge.
    for (const j of out) {
      if (!j.q) continue;
      j.hid = j.q.map((a, i) => {
        if (i + 1 === j.q.length) return true;
        const b = j.q[i + 1], x = (a[0] + b[0]) / 2, y = (a[1] + b[1]) / 2;
        return rs.some((v) => { if (v.id === j.a || v.id === j.b) return false; const m = near(v, x, y, 60); return m && m.d < m.w / 2 - 0.05 && Math.abs(at(v, m.s).z - a[2]) < 2; });
      });
    }
    return out;
  }

  let JC = null, FC = new Map();
  const reset = () => { JC = null; FC = new Map(); };
  const geos = () => doc().roads.map(geo);
  const same = (a, b) => a.length === b.length && a.every((g, i) => g === b[i]);
  function joints() {
    const g = geos();
    if (!JC || !same(JC.g, g)) JC = { g, o: find() };
    return JC.o;
  }

  /** The pieces of a fence that really stand: [{ o: side, p: [{ x, y, z, s, u }] }] */
  function fenceRuns(r, f) {
    const at_ = r.feats.indexOf(f), me = f.id ? at_ : -1;
    const sameKind = me < 0 ? [] : r.feats.slice(0, me).filter((q) => q.t === 'fence' && onVergeEdge(q) === onVergeEdge(f));
    const before = me < 0 ? [] : doc().roads.slice(0, doc().roads.indexOf(r)).filter((q) => q.feats.some((k) => k.t === 'fence'));
    const sig = (q) => [q.t, q.a, q.b, q.w, q.sd, q.on, q.thru];
    const key = JSON.stringify([r.id, sig(f), r.feats.filter((q) => q.t === 'verge' || q.t === 'gap').map(sig), sameKind.map(sig), before.map((q) => [q.id, q.feats.filter((k) => k.t === 'fence').map(sig)])]);
    const id = `${r.id}/${f.id}`, G = geos(), old = FC.get(id);
    if (old && old.key === key && same(old.G, G)) return old.o;
    const g = geo(r), L = g.L, l = flen(r, f), us = [0, l];
    for (let i = 0; i < g.N; i++) { const u = r.closed ? mod(g.S[i] - f.a, L) : g.S[i] - f.a; if (u > 0.05 && u < l - 0.05) us.push(u); }
    us.sort((a, b) => a - b);
    const gaps = r.feats.filter((q) => q.t === 'gap'), others = f.thru ? [] : doc().roads.filter((q) => q !== r && !isSoft(q) && !farBox(g, geo(q), 90));
    const jj = onVergeEdge(f) ? [] : joints().filter((q) => q.q && (q.a === r.id || q.b === r.id)), sides = fSides(r, f), runs = [];
    for (const q of jj) {
      const o = q.m === 'l' ? 1 : -1;
      if (q.b === r.id && q.s && q.s.every((s) => has(r, f, s)) && sides.includes(o)) runs.push({ o, p: q.q.map((p) => ({ x: p[0], y: p[1], z: p[2], s: q.s[0], u: -1 })) });
    }
    const olds = before.filter((q) => !farBox(g, geo(q), 90)).flatMap((q) => q.feats.filter((k) => k.t === 'fence').map((k) => fenceRuns(q, k)));
    const twin = (x, y, z) => olds.some((q) => q.some((e) => { for (let i = 1; i < e.p.length; i++) { const a = e.p[i - 1], b = e.p[i]; if (Math.abs(a.x - x) <= 14 && Math.abs(a.y - y) <= 14 && Math.abs(a.z - z) < 3 && segDist(x, y, [a.x, a.y], [b.x, b.y]) < 1.6) return true; } return false; }));
    for (const o of sides) {
      let run = null, last = null;
      for (const u of us) {
        const s = r.closed ? mod(f.a + u, L) : Math.min(f.a + u, L - 0.001), p = at(r, s);
        let e = 0;
        if (onVergeEdge(f)) for (const q of r.feats) if (q.t === 'verge' && has(r, q, p.s) && fSides(r, q).includes(o)) {
          const n = flen(r, q), t = r.closed ? mod(p.s - q.a, L) : p.s - q.a;
          e = Math.max(e, q.w * (r.closed && n > L - 1 ? 1 : Math.min(1, 0.25 + Math.min(t, n - t) / q.w)));
        }
        const [x, y] = eg(r, p, o, e), z = C.surf(r, p.s, (o * p.w) / 2) - (e ? 0.6 : 0), here = { x, y, z, s: p.s, u };
        if (sameKind.some((q) => has(r, q, p.s) && fSides(r, q).includes(o))) { run = null; last = null; continue; }
        const open = gaps.some((q) => has(r, q, p.s)) || (!f.thru && jj.some((q) => q.b === r.id && jointHas(q, x, y))) || others.some((q) => {
          const b = geo(q).box;
          if (x < b[0] || y < b[1] || x > b[2] || y > b[3]) return false;
          const k = near(q, x, y, 70);
          return (k && k.d < k.w / 2 - 0.2 && Math.abs(at(q, k.s).z - z) < 3) || (inside(q, x, y) && Math.abs(q.pts[0][2] - z) < 3);
        });
        if (open) { run = null; last = null; continue; }
        if (olds.length && twin(x, y, z)) { if (run) run.p.push(here); run = null; last = here; continue; }
        if (!run) { run = { o, p: last ? [last] : [] }; runs.push(run); }
        last = null;
        const q = run.p.at(-1);
        if (!q || hyp(q.x - x, q.y - y) >= 0.05) run.p.push(here);
      }
    }
    const long = (q) => { let d = 0; for (let i = 1; i < q.p.length; i++) d += hyp(q.p[i].x - q.p[i - 1].x, q.p[i].y - q.p[i - 1].y); return d; };
    const o = runs.filter((q) => q.p.length > 1 && (q.p[0].u < 0 || l < 4 || long(q) > 2));
    if (f.id) FC.set(id, { key, G, o });
    return o;
  }

  /** The eraser takes away only the piece of a fence that is under it. */
  function eraseFence(r, f, x, y, rad) {
    const hit = fenceRuns(r, f).map((q) => [q.o, q.p.filter((p) => hyp(p.x - x, p.y - y) < rad).map((p) => p.u)]).filter((q) => q[1].length);
    if (!hit.length) return false;
    const L = geo(r).L, l = flen(r, f), add = [];
    for (const o of fSides(r, f)) {
      const sd = isFull(r) ? f.sd : o > 0 ? 'left' : 'right';
      const put = (u, v) => { if (v - u < 3) return; const a = r.closed ? mod(f.a + u, L) : f.a + u; add.push({ ...f, id: nid(), sd, a, b: r.closed && v - u < L - 1 ? mod(f.a + v, L) : a + (v - u) }); };
      const h = hit.filter((q) => q[0] === o).flatMap((q) => q[1]);
      if (!h.length) { put(0, l); continue; }
      put(0, Math.min(...h) - 1); put(Math.max(...h) + 1, l);
    }
    r.feats = r.feats.filter((q) => q !== f).concat(add);
    return true;
  }
  /** Two fences of one kind that overlap on the same side of a road become one. */
  function fenceJoin(r, f) {
    const L = geo(r).L;
    for (const g of [...r.feats]) {
      if (g === f || g.t !== 'fence' || g.sd !== f.sd || onVergeEdge(g) !== onVergeEdge(f) || g.h !== f.h || !!g.thru !== !!f.thru) continue;
      const a = has(r, g, f.a), b = has(r, g, f.b), c = has(r, f, g.a), d = has(r, f, g.b);
      if (!a && !b && !c && !d) continue;
      r.feats.splice(r.feats.indexOf(g), 1);
      if (r.closed && a && b && c && d) { f.a = 0; f.b = L; continue; }
      if (a) f.a = g.a;
      if (b) f.b = g.b;
    }
  }
  /** A fence that closes junctions stands between road q at s and somebody who comes from (x, y). */
  const shut = (q, s, from) => q.feats.some((f) => f.t === 'fence' && f.thru && has(q, f, s) && (!from || fSides(q, f).includes(nr(q, from[0], from[1]).side > 0 ? 1 : -1)));

  return { joints, fenceRuns, eraseFence, fenceJoin, fSides, shut, reset, edgeP, edgeAt };
}
