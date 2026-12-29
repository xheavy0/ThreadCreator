// Whole-road tools: exact turns, rounded corners, plazas, rivers and falls, tunnels, height steps.
// Like roadops.js it only knows the document through the context `C`.

import { SUB, idx, lerpA, r4, ss, wrapA } from './roadgeo.js';
import { cleanTail, isSoft, isWet } from './roadops.js';

const mod = (a, n) => ((a % n) + n) % n;
const hyp = Math.hypot;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const { PI } = Math;
const TAU = PI * 2, STEP = 10;
/** The water of a river lies this much under its line. */
export const WATER = 1.2;
const ang = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]);
export const wrapDeg = (d) => { d = mod(d, 360); return d > 180 ? d - 360 : d; };
const plain = (x, y, z, w) => [r4(x), r4(y), r4(z), r4(w)];
const corner = (x, y, z, w) => [...plain(x, y, z, w), 0, 0, 0, 0, 0, 0, 1];
const findPt = (r, p) => r.pts.findIndex((q) => q[0] === p[0] && q[1] === p[1]);

/** Points of a road of straight pieces through v; rad 0 makes sharp corners, more makes even arcs. */
export function turnPts(v, closed, rad, w) {
  const n = v.length, c = v.map((p, i) => {
    if (!closed && (i === 0 || i === n - 1)) return [plain(p[0], p[1], 0, w)];
    const a = v[(i + n - 1) % n], b = v[(i + 1) % n], d0 = ang(a, p), t = wrapA(ang(p, b) - d0), at = Math.abs(t);
    if (at < 0.01) return [plain(p[0], p[1], 0, w)];
    if (rad <= 0 || at > 3.1) return [corner(p[0], p[1], 0, w)];
    const tt = Math.min(rad * Math.tan(at / 2), 0.49 * Math.min(hyp(a[0] - p[0], a[1] - p[1]), hyp(b[0] - p[0], b[1] - p[1]))), r = tt / Math.tan(at / 2), s = Math.sign(t);
    const x = p[0] - Math.cos(d0) * tt, y = p[1] - Math.sin(d0) * tt, cx = x - Math.sin(d0) * r * s, cy = y + Math.cos(d0) * r * s, m = Math.max(2, Math.ceil(Math.max(at / 0.22, (at * r) / STEP)));
    return Array.from({ length: m + 1 }, (_, j) => { const q = d0 + (t * j) / m; return plain(cx + Math.sin(q) * r * s, cy - Math.cos(q) * r * s, 0, w); });
  });
  const out = [];
  for (let i = 0; i < n; i++) {
    out.push(...c[i]);
    if (!closed && i === n - 1) break;
    const a = c[i].at(-1), b = c[(i + 1) % n][0], m = Math.round(hyp(b[0] - a[0], b[1] - a[1]) / STEP);
    for (let j = 1; j < m; j++) out.push(plain(a[0] + ((b[0] - a[0]) * j) / m, a[1] + ((b[1] - a[1]) * j) / m, 0, w));
  }
  return out;
}
/** Outline of a plaza q = { t: 'r' | 'o', x, y, w, h, a }: exact square, rectangle, circle or ellipse. */
export function plazaPts(q) {
  const w = Math.min(8, q.w / 3, q.h / 3), a = (q.w - w) / 2, b = (q.h - w) / 2, si = Math.sin((q.a * PI) / 180), co = Math.cos((q.a * PI) / 180), out = [];
  const put = (x, y, s) => out.push((s ? corner : plain)(q.x + x * co - y * si, q.y + x * si + y * co, 0, w));
  if (q.t === 'o') { const n = Math.max(24, Math.round((PI * (a + b)) / STEP)); for (let i = 0; i < n; i++) put(a * Math.cos((i / n) * TAU), b * Math.sin((i / n) * TAU), false); }
  else { const v = [[-a, -b], [a, -b], [a, b], [-a, b]]; v.forEach((p, i) => { const o = v[(i + 1) % 4], n = Math.max(2, Math.round(hyp(o[0] - p[0], o[1] - p[1]) / STEP)); for (let j = 0; j < n; j++) put(p[0] + ((o[0] - p[0]) * j) / n, p[1] + ((o[1] - p[1]) * j) / n, j === 0); }); }
  return out;
}
/** The bend at point i in degrees, + is to the left. */
export const turnAt = (r, i) => (wrapA(ang(r.pts[i], r.pts[i + 1]) - ang(r.pts[i - 1], r.pts[i])) * 180) / PI;
export const isFall = (f) => f.t === 'wfall';
const isBridge = (f) => f.t.startsWith('br');

/** Where two lines cross: [metre on a, metre on b, sine of the angle, sample on a]. */
function crossGeo(a, b, near) {
  const out = [];
  if (a.box[0] > b.box[2] || b.box[0] > a.box[2] || a.box[1] > b.box[3] || b.box[1] > a.box[3]) return out;
  for (let j = 0; j < b.N - 1; j++) for (let i = 0; i < a.N - 1; i++) {
    const x = a.X[i], y = a.Y[i], X = b.X[j], Y = b.Y[j];
    if (Math.abs(x - X) > near || Math.abs(y - Y) > near) continue;
    const ax = a.X[i + 1] - x, ay = a.Y[i + 1] - y, bx = b.X[j + 1] - X, by = b.Y[j + 1] - Y, den = ax * by - ay * bx;
    if (Math.abs(den) < 1e-9) continue;
    const t = ((X - x) * by - (Y - y) * bx) / den, u = ((X - x) * ay - (Y - y) * ax) / den;
    if (t >= 0 && t < 1 && u >= 0 && u < 1) out.push([a.S[i] + t * (a.S[i + 1] - a.S[i]), b.S[j] + u * (b.S[j + 1] - b.S[j]), Math.abs(den) / (hyp(ax, ay) * hyp(bx, by) || 1), i]);
  }
  return out;
}

export function createRoadTools(C, OPS) {
  const { geo, dirty, at, near, has, flen, grip, regrip, attached, nid, FEAT, O } = C;
  const doc = () => C.doc(), road = (id) => C.byId(id), S = OPS.S;
  const nr = (r, x, y) => near(r, x, y, 1e9);
  const metres = (r) => { const g = geo(r); return r.pts.map((_, i) => g.S[i * SUB]); };
  const falls = (r) => r.feats.filter(isFall);
  const weldIdx = (id) => new Set(OPS.welds().flat().filter((q) => q.r === id).map((q) => q.i));

  function rebuildPlaza(r) {
    if (!r.plz) return;
    const z = r.pts.reduce((a, p) => a + p[2], 0) / r.pts.length, old = r.pts, k = grip(r);
    r.pts = plazaPts(r.plz);
    const same = old.length === r.pts.length;
    r.pts.forEach((p, i) => { p[2] = same ? old[i][2] : z; });
    dirty(r);
    if (same) regrip(r, k);
    else { const L = geo(r).L; for (const f of r.feats) { f.a = Math.min(f.a, L); f.b = Math.min(f.b, L); } for (const i of attached(r)) i.s = Math.min(i.s, L); }
  }

  /* ---- corners ---- */
  /** A sharp corner at the chosen middle points, or none again when they all have one. */
  function sharp() {
    const l = S.psel.filter((q) => q.k === 'c');
    if (!l.length) return;
    const on = !l.every((q) => road(q.r).pts[q.i][10]);
    for (const q of l) {
      const r = road(q.r), p = r.pts[q.i];
      if (on) { while (p.length < 11) p.push(0); p[10] = 1; } else { if (p.length > 10) p.length = 10; cleanTail(p); }
      r.own = true; delete r.plz; dirty(r);
    }
    C.commit();
  }
  /** An exact turn at a point: the rest of the road turns with it. */
  function setTurn(q, v) {
    const r = road(q.r), a = ((v - turnAt(r, q.i)) * PI) / 180, s = Math.sin(a), c = Math.cos(a), o = r.pts[q.i], k = grip(r);
    for (let i = q.i + 1; i < r.pts.length; i++) { const p = r.pts[i], x = p[0] - o[0], y = p[1] - o[1]; p[0] = r4(o[0] + x * c - y * s); p[1] = r4(o[1] + x * s + y * c); }
    while (o.length < 11) o.push(0);
    o[10] = 1; r.own = true; dirty(r); regrip(r, k);
  }
  /** The bend at a middle point becomes an even arc; gives back the point in the middle of the arc. */
  function roundCorner(r, p0, rad) {
    let i = findPt(r, p0);
    if (i < 0) return null;
    if (OPS.isEnd({ r: r.id, i, k: 'c' })) { C.tell('opRoundEnd'); return null; }
    if (r.closed) { OPS.rotate(r, mod(i - Math.floor(r.pts.length / 2), r.pts.length)); i = findPt(r, p0); }
    const g = geo(r), l = g.L, s = g.S[i * SUB], lim = Math.min(s, l - s) * 0.96;
    let d = Math.min(lim, Math.max(rad * 0.5, 2));
    for (let n = 0; n < 40; n++) { const t = Math.abs(wrapA(at(r, s + d).a - at(r, s - d).a)); d = Math.min(Math.max(d * 0.5 + 0.5 * rad * Math.tan(Math.min(t, 2.9) / 2), 0.5), lim); }
    const a = at(r, s - d), b = at(r, s + d), t = wrapA(b.a - a.a);
    if (Math.abs(t) < 0.04) { C.tell('opRoundStraight'); return null; }
    if (OPS.welds().flat().some((p) => p.r === r.id && g.S[p.i * SUB] > s - d - 0.5 && g.S[p.i * SUB] < s + d + 0.5)) { C.tell('opRoundWeld'); return null; }
    const sa = Math.sin(a.a), ca = Math.cos(a.a), sb = Math.sin(b.a), cb = Math.cos(b.a), den = ca * sb - sa * cb;
    let u = d, v = d;
    if (Math.abs(den) > 0.02) { const x = b.x - a.x, y = b.y - a.y, p = (x * sb - y * cb) / den, q = (y * ca - x * sa) / den; if (p > 0 && q > 0) { u = p; v = q; } }
    const m = clamp(Math.abs(t), 0.05, 2.9), f = ((4 / 3) * Math.tan(m / 4)) / Math.tan(m / 2);
    const p1 = [a.x + ca * u * f, a.y + sa * u * f], p2 = [b.x - cb * v * f, b.y - sb * v * f];
    let n = Math.max(4, Math.ceil(Math.max(m / 0.2, (2 * d) / STEP)));
    n += n % 2;
    const arc = Array.from({ length: n + 1 }, (_, j) => {
      const q = j / n, w = 1 - q, z = at(r, s - d + 2 * d * q), B = (e, h, k, o) => w * w * w * e + 3 * w * w * q * h + 3 * w * q * q * k + q * q * q * o;
      return plain(B(a.x, p1[0], p2[0], b.x), B(a.y, p1[1], p2[1], b.y), z.z, z.w);
    });
    const mid = [...arc[n / 2]], ps = metres(r), np = r.pts.length;
    const pre = [...ps.keys()].filter((j) => ps[j] < s - d - 1.5), post = [...ps.keys()].filter((j) => ps[j] > s + d + 1.5);
    if (!r.closed) { if (!pre.length) pre.push(0); if (!post.length) post.push(np - 1); }
    const all = r.feats.filter((q) => flen(r, q) > l - 1), old = r.pts;
    OPS.keepPlaces(r, [...pre.map((j) => [old[j], j]), ...arc.map((p) => [p, null]), ...post.map((j) => [old[j], j])]);
    delete r.plz; delete r.ring; r.own = true; dirty(r); OPS.refine(r);
    const L = geo(r).L;
    for (const q of all) { q.a = 0; q.b = L; }
    C.tell('opRounded', d / Math.tan(m / 2));
    return mid;
  }
  let again = null;
  /** redo: the radius was changed, so the last rounding is done anew. */
  function roundSel(redo) {
    if (redo) { if (!again || again.last !== C.last()) return; const l = again.list; C.undo(); S.psel = l.map((q) => ({ ...q })); }
    const c = S.psel.filter((q) => q.k === 'c');
    if (!c.length) return;
    const list = c.map((q) => ({ ...q })), ps = c.map((q) => [q.r, [...road(q.r).pts[q.i]]]), out = [];
    for (const [id, p] of ps) { const r = road(id), m = roundCorner(r, p, Math.max(O.rr, p[3] / 2 + 1)); if (m) out.push([r, m]); }
    if (!out.length) return;
    S.psel = out.map(([r, p]) => ({ r: r.id, i: findPt(r, p), k: 'c' })).filter((q) => q.i >= 0);
    C.commit();
    again = { list, last: C.last() };
  }

  /* ---- heights ---- */
  /** 5 m puts a point between every two; back to 10 m only takes away points that change nothing. */
  function setStep(r, five) {
    if ((r.step === 5) === five) return;
    const keep = S.psel.filter((q) => q.r === r.id).map((q) => [q, [...r.pts[q.i]]]), w = weldIdx(r.id);
    if (five) { r.step = 5; const own = r.own; OPS.refine(r); if (own) r.own = true; dirty(r); }
    else {
      delete r.step;
      const g = geo(r), ps = metres(r), n0 = r.pts.length, p = [...r.pts.keys()];
      const stay = (i) => w.has(i) || r.pts[i][10] || r.feats.some((f) => (FEAT[f.t].step || FEAT[f.t].bell) && (Math.abs(f.a - ps[i]) < 0.3 || Math.abs(f.b - ps[i]) < 0.3));
      for (let k = 1; k < p.length - (r.closed ? 0 : 1);) {
        const me = p[k], q = r.pts[me], a = r.pts[p[k - 1]], b = r.pts[p[(k + 1) % p.length]];
        k++;
        const at_ = k - 1;
        if (stay(me) || p.length < (r.closed ? 8 : 4) || hyp(a[0] - q[0], a[1] - q[1]) + hyp(b[0] - q[0], b[1] - q[1]) > 16) continue;
        const win = at_ > 5 && at_ + 6 < p.length, sub = win ? p.slice(at_ - 5, at_ + 6) : p;
        const G = C.geoOf({ kind: r.kind, own: r.own, closed: !win && r.closed, feats: [], pts: sub.filter((j) => j !== me).map((j) => r.pts[j]) });
        const u = ((win ? 5 : at_) - 0.5) * SUB, j = me * SUB;
        let ok = false;
        for (let h = 0; h <= 20 && !ok; h++) {
          const x = u + h * 0.1 - 1, z = (A) => lerpA(A, x);
          ok = hyp(z(G.X) - q[0], z(G.Y) - q[1]) < 0.12 && Math.abs(z(G.Z) - q[2]) < 0.06 && Math.abs(z(G.W) - q[3]) < 0.12 && (!g.own || (hyp(z(G.LX) - g.LX[j], z(G.LY) - g.LY[j]) < 0.15 && hyp(z(G.RX) - g.RX[j], z(G.RY) - g.RY[j]) < 0.15));
        }
        if (ok) p.splice(at_, 1);
      }
      if (p.length < n0) {
        const even = !g.own && p.length * 2 - (r.closed ? 0 : 1) === n0;
        OPS.keepPlaces(r, p.map((i) => [r.pts[i], i]));
        if (!even) r.own = true;
      }
      dirty(r);
    }
    S.psel = S.psel.filter((q) => q.r !== r.id);
    for (const [q, p] of keep) { const i = findPt(r, p); if (i >= 0) S.psel.push({ ...q, i }); }
    C.commit();
    C.tell(five ? 'opStep5' : 'opStep10', r.pts.length);
  }
  /** Softens the heights of the chosen points, or of all between s0 and s1; merged points, jumps and falls stay. */
  function softZ(r, s0, s1) {
    const l = geo(r).L, n = r.pts.length, s = metres(r), w = weldIdx(r.id);
    const ch = new Set(S.ed ? S.psel.filter((q) => q.r === r.id && q.k === 'c').map((q) => q.i) : []);
    const steps = r.feats.filter((f) => f.t === 'gap' || f.t === 'drop' || isFall(f));
    let c = 0;
    const out = r.pts.map((p, i) => {
      const z = p[2];
      if (ch.size > 1 ? !ch.has(i) : s[i] < s0 - 0.01 || s[i] > s1 + 0.01) return z;
      if (w.has(i) || (!r.closed && (i === 0 || i === n - 1)) || steps.some((f) => has(r, f, s[i]) || Math.abs(f.a - s[i]) < 1 || Math.abs(f.b - s[i]) < 1)) return z;
      let a = 0, b = 0;
      for (let j = 0; j < n; j++) {
        let d = Math.abs(s[j] - s[i]); if (r.closed) d = Math.min(d, l - d);
        if (d > 30) continue;
        const v = Math.exp((-d * d) / 200) * Math.min(mod(s[(j + 1) % n] - s[j], l) || 10, 20);
        a += v * r.pts[j][2]; b += v;
      }
      const q = r4(a / b);
      if (Math.abs(q - z) > 0.004) c++;
      return q;
    });
    if (!c) { C.tell('opSoftDone'); return; }
    OPS.holdEdges(r, () => { r.pts.forEach((p, i) => { p[2] = out[i]; }); if (isWet(r)) r.hz = true; });
    C.commit();
    C.tell('opSoft', c);
  }

  /* ---- rivers run downhill and stay 6 m under the roads they meet ---- */
  function riverZ(r) {
    const n = r.pts.length, lim = new Array(n).fill(1e9), z = new Array(n).fill(null);
    r.pts.forEach((p, i) => {
      let d = 160;
      for (const o of doc().roads) {
        if (o === r || isSoft(o)) continue;
        const q = near(o, p[0], p[1], 160);
        if (!q) continue;
        const y = at(o, q.s).z - 6;
        if (q.d < q.w / 2 + p[3] / 2 + 15) lim[i] = Math.min(lim[i], y);
        if (q.d < d) { d = q.d; z[i] = y; }
      }
    });
    const k = [...z.keys()].filter((i) => z[i] !== null);
    const zz = z.map((v, i) => {
      if (v !== null) return v;
      const a = k.findLast((j) => j < i), b = k.find((j) => j > i);
      if (a === undefined) return b === undefined ? 0 : z[b];
      return b === undefined ? z[a] : z[a] + ((z[b] - z[a]) * (i - a)) / (b - a);
    });
    if (r.closed) { const v = Math.min(...zz, ...lim); for (const p of r.pts) p[2] = r4(v); r.feats = r.feats.filter((f) => !isFall(f)); dirty(r); return; }
    let s = zz;
    for (let m = 0; m < 12; m++) s = s.map((v, i) => (s[Math.max(i - 1, 0)] + 2 * v + s[Math.min(i + 1, n - 1)]) / 4);
    s = s.map((v, i) => Math.min(v, lim[i]));
    if (s[n - 1] > s[0]) { C.reverse(r); s.reverse(); }
    for (let i = 1; i < n; i++) s[i] = Math.min(s[i], s[i - 1]);
    r.pts.forEach((p, i) => { p[2] = r4(s[i]); });
    dirty(r);
    for (const f of falls(r)) C.raise(r, f, 1);
  }
  /** Where a river goes under a road the road gets a bridge. */
  function bridges(w) {
    for (const o of doc().roads) o.feats = o.feats.filter((f) => f.by !== w.id);
    const a = geo(w);
    let c = 0;
    for (const o of doc().roads) {
      if (o === w || isSoft(o)) continue;
      const b = geo(o);
      if (w.closed && w.fill) {
        // A lake or a pool: one bridge from shore to shore.
        const runs = [], n = b.N - 1;
        for (let i = 0; i <= n; i++) if (C.inside(w, b.X[i], b.Y[i])) { if (runs.length && runs.at(-1)[1] === i - 1) runs.at(-1)[1] = i; else runs.push([i, i]); }
        if (o.closed && runs.length > 1 && runs[0][0] === 0 && runs.at(-1)[1] === n) { const q = runs.pop(); runs[0][0] = q[0]; }
        for (const [i, j] of runs) {
          if (i === 0 && j === n && o.closed) continue;
          const x = b.S[i] - 8, y = b.S[j] + 8, mid_ = o.closed && i > j ? 0 : (b.S[i] + b.S[j]) / 2;
          if (o.feats.some((f) => (isBridge(f) || f.t === 'tun' || f.t === 'gap') && has(o, f, mid_))) continue;
          o.feats.push({ id: nid(), t: o.kind === 'wood' ? 'brw' : 'brs', a: o.closed ? mod(x, b.L) : Math.max(x, 0), b: o.closed ? mod(y, b.L) : Math.min(y, b.L), h: 0, by: w.id });
          c++;
        }
        continue;
      }
      for (const [, s, sn, i] of crossGeo(a, b, 25)) {
        if (o.feats.some((f) => (isBridge(f) || f.t === 'tun' || f.t === 'gap') && has(o, f, s))) continue;
        const l = Math.min(a.W[i] / Math.max(sn, 0.35) + 16, b.L * 0.6), x = s - l / 2, y = s + l / 2;
        o.feats.push({ id: nid(), t: o.kind === 'wood' ? 'brw' : 'brs', a: o.closed ? mod(x, b.L) : Math.max(x, 0), b: o.closed ? mod(y, b.L) : Math.min(y, b.L), h: 0, by: w.id });
        c++;
      }
    }
    return c;
  }
  /** Rivers that brought bridges, or were made with automatic heights, look for crossings again. */
  const allBridges = () => { for (const w of doc().roads.filter((r) => isWet(r) && r.auto)) bridges(w); };

  /** A fall is a step in a river, 2 m long, with a point at its top and one at its foot. */
  function putFall(r, f, a) {
    const w = weldIdx(r.id), l = geo(r).L, n = r.pts.length, s = metres(r), hit = (q, v) => Math.abs(q.a - v) < 0.3 || Math.abs(q.b - v) < 0.3;
    a = clamp(a, Math.min(4, l / 3), Math.max(l - 6, l / 3));
    const other = falls(r).filter((o) => o !== f), pa = OPS.mid(r, a), pb = OPS.mid(r, a + 2), v = [], set = r.feats.includes(f);
    r.pts.forEach((p, i) => { if (i > 0 && i < n - 1 && !w.has(i) && !other.some((o) => hit(o, s[i])) && ((s[i] > a - 3 && s[i] < a + 5) || (set && hit(f, s[i])))) return; v.push([s[i], p, i]); });
    v.push([a, pa, null], [a + 2, pb, null]);
    v.sort((x, y) => x[0] - y[0]);
    OPS.keepPlaces(r, v.map((x) => [x[1], x[2]]));
    r.own = true; dirty(r); OPS.refine(r);
    const g = geo(r);
    f.a = g.S[Math.max(findPt(r, pa), 0) * SUB]; f.b = g.S[Math.max(findPt(r, pb), 0) * SUB];
  }
  /** The water above a fall goes up or down to z, the water below stays. */
  function fallTop(r, f, z) {
    const d = Math.max(z - at(r, f.a).z, 0.5 - f.h), s = metres(r);
    r.pts.forEach((p, i) => { if (s[i] <= f.a + 0.05) p[2] = r4(p[2] + d); });
    f.h = r4(f.h + d); r.hz = true; dirty(r);
  }
  /** Names of the roads whose bridge the river would flood. */
  const flooded = (r) => doc().roads.filter((o) => o !== r && o.feats.some((f) => { if (!isBridge(f)) return false; const p = at(o, f.a + flen(o, f) / 2), q = near(r, p.x, p.y, 60); return q && q.d < q.w / 2 + 5 && at(r, q.s).z - WATER > p.z - 1.5; })).map((o) => o.name);
  function addFall(m, px) {
    let b = null;
    for (const r of doc().roads) if (isWet(r)) { const q = near(r, m.x, m.y, 250); if (q && q.d < q.w / 2 + px && (!b || q.d < b.d)) b = q; }
    if (!b) { C.tell('opFallNeedRiver'); return null; }
    const r = b.r;
    if (r.closed) { C.tell('opFallLake'); return null; }
    if (geo(r).L < 20) { C.tell('opFallShort'); return null; }
    const o = falls(r).find((f) => Math.abs(f.a - b.s) < 8);
    if (o) return { r, f: o, old: true };
    const f = { id: nid(), t: 'wfall', a: b.s, b: b.s + 2, h: C.par('wfall').h };
    putFall(r, f, b.s - 1);
    r.feats.push(f); C.raise(r, f, 1);
    return { r, f };
  }

  /* ---- tunnels where the mountains are higher than the road ---- */
  function rockRuns(r, it) {
    const g = geo(r), n = g.N - 1, out = [];
    let a = null;
    for (let i = 0; i <= n; i++) { if (C.rockAbove(g.X[i], g.Y[i], g.Z[i], it) > 6) a ??= i; else if (a !== null) { out.push([a, i - 1]); a = null; } }
    if (a !== null) out.push([a, n]);
    if (r.closed && out.length > 1 && out[0][0] === 0 && out.at(-1)[1] === n) out[0][0] = out.pop()[0];
    return out.map(([i, j]) => [g.S[i], g.S[j]]).filter((q) => (r.closed ? mod(q[1] - q[0], g.L) : q[1] - q[0]) > 8);
  }
  /** The piece of a road under a mountain near metre s. */
  function tunFit(r, s) {
    const L = geo(r).L;
    let b = null;
    for (const q of rockRuns(r)) {
      const d = has(r, { t: 'tun', a: q[0], b: q[1] }, s) ? 0 : Math.min(...q.map((v) => { const e = Math.abs(v - s); return r.closed ? Math.min(e, L - e) : e; }));
      if (d < 40 && (!b || d < b.d)) b = { d, q };
    }
    return b && b.q;
  }
  /** Tunnels for every road that goes through this mountain. */
  function tunAll(it) {
    let c = 0;
    for (const r of doc().roads) {
      r.feats = r.feats.filter((f) => f.mt !== it.id);
      if (isSoft(r) || r.fill) continue;
      for (const q of rockRuns(r, it)) {
        const f = { id: 0, t: 'tun', a: q[0], b: q[1], h: 0, mt: it.id };
        if (r.feats.some((g) => g.t === 'tun' && (has(r, g, q[0]) || has(r, g, q[1]) || has(r, f, g.a)))) continue;
        f.id = nid(); r.feats.push(f); c++;
      }
    }
    C.commit();
    C.tell(c ? 'opTunnels' : 'opNoTunnels', c);
  }

  return { rebuildPlaza, sharp, setTurn, roundSel, setStep, softZ, riverZ, bridges, allBridges, putFall, fallTop, flooded, addFall, tunFit, tunAll, metres, falls };
}
