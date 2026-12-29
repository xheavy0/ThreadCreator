// Liquids: what a river or a pool is filled with, pools drawn as an outline, pouring into a closed place, and how all of it looks.
// A pool is a road of kind 'river' that is closed and filled; its outline is the shore.
//   liq: what is inside (missing: water), lc: colour of a custom liquid, low: how far the surface is below the edge,
//   deep: depth, rim: stones along the shore, dmg: damage per second to whoever drives in.
import { LIQUIDS } from './docguard.js';
import { SUB, r4 } from './roadgeo.js';
import { isSoft, isWet } from './roadops.js';
import { WATER, plazaPts } from './roadtools.js';

const TAU = Math.PI * 2, hyp = Math.hypot;
const LOOK = {
  water: { c: '#1d8cd8', edge: '#0e4c73', hi: '#bae6fd', bank: '#6f7b72', dmg: 0 },
  lava: { c: '#ff5416', edge: '#6b1f0c', hi: '#ffd34d', bank: '#3a2a26', dmg: 40 },
  acid: { c: '#86d916', edge: '#2f5208', hi: '#ecffa0', bank: '#5a6142', dmg: 25 },
  poison: { c: '#9a4fd6', edge: '#3f1763', hi: '#e5c2ff', bank: '#544a5e', dmg: 15 },
  oil: { c: '#1f2029', edge: '#0b0b10', hi: '#7b6fb0', bank: '#45423d', dmg: 0 },
  mud: { c: '#6a4a2c', edge: '#38250f', hi: '#9a7550', bank: '#57432c', dmg: 0 },
  swamp: { c: '#4d6438', edge: '#232f17', hi: '#9db566', bank: '#4a4a30', dmg: 5 },
};
const STONE = ['#8d867b', '#7d766b', '#6a645b', '#99938a'];
export const isPool = (r) => r.kind === 'river' && !!r.closed && !!r.fill;
export const lowOf = (r) => r.low ?? WATER;

export function createLiquids(C) {
  const { geo, inside, near, dirty, O } = C, doc = () => C.doc();
  const { tri, quad, cone3, fr, ears, hx, pack, mix, tops } = C.gl;
  const hex = (c) => '#' + c.map((v) => v.toString(16).padStart(2, '0')).join('');
  const liqOf = (r) => {
    if (r.liq !== 'custom') return LOOK[r.liq] || LOOK.water;
    const c = hx(r.lc || '#35c4b5');
    return { c: r.lc || '#35c4b5', edge: hex(mix(c, [8, 10, 12], 0.62)), hi: hex(mix(c, [255, 255, 255], 0.62)), bank: '#5d625f', dmg: 0 };
  };
  const dmgOf = (r) => r.dmg ?? liqOf(r).dmg;
  const setLiq = (r, k, color) => { if (k === 'water') delete r.liq; else r.liq = k; if (k === 'custom') r.lc = color || r.lc || O.lqc; else delete r.lc; delete r.dmg; };

  /* ---- shape of a pool ---- */
  const inRing = (o, x, y) => { let c = false; for (let i = 0, j = o.length - 1; i < o.length; j = i++) if ((o[i][1] > y) !== (o[j][1] > y) && x < ((o[j][0] - o[i][0]) * (y - o[i][1])) / (o[j][1] - o[i][1]) + o[i][0]) c = !c; return c; };
  const ringDist = (o, x, y) => {
    let b = 1e18;
    for (let i = 0, j = o.length - 1; i < o.length; j = i++) {
      const vx = o[i][0] - o[j][0], vy = o[i][1] - o[j][1], u = Math.max(0, Math.min(1, ((x - o[j][0]) * vx + (y - o[j][1]) * vy) / (vx * vx + vy * vy || 1)));
      const dx = x - o[j][0] - vx * u, dy = y - o[j][1] - vy * u, d = dx * dx + dy * dy;
      if (d < b) b = d;
    }
    return Math.sqrt(b);
  };
  const RINGS = new WeakMap();
  /** The shore, counterclockwise: points, its box and area, height of the edge, and rays pointing outwards with fans at the corners. */
  function ring(r) {
    const g = geo(r);
    let q = RINGS.get(g);
    if (q) return q;
    let A = 0;
    const n = g.N - 1, st = n > 700 ? 4 : n > 220 ? 2 : 1;
    for (let i = 0; i < n; i++) A += g.X[i] * g.Y[i + 1] - g.X[i + 1] * g.Y[i];
    const X = A > 0 ? g.RX : g.LX, Y = A > 0 ? g.RY : g.LY, o = [];
    for (let i = 0; i < n; i += st) { const p = [X[i], Y[i], g.Z[i]], l = o.at(-1); if (!l || hyp(l[0] - p[0], l[1] - p[1]) > 0.05) o.push(p); }
    if (o.length > 3 && hyp(o[0][0] - o.at(-1)[0], o[0][1] - o.at(-1)[1]) < 0.05) o.pop();
    if (A < 0) o.reverse();
    const N = o.length, nrm = o.map((p, i) => { const e = o[(i + 1) % N], l = hyp(e[0] - p[0], e[1] - p[1]) || 1; return [(e[1] - p[1]) / l, -(e[0] - p[0]) / l]; }), rays = [];
    o.forEach((p, i) => {
      const a = nrm[(i + N - 1) % N], b = nrm[i], turn = Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]), k = turn > 0.3 ? Math.ceil(turn / 0.3) : 1;
      if (k === 1) { const x = a[0] + b[0], y = a[1] + b[1], l = hyp(x, y) || 1; rays.push([p, x / l, y / l]); return; }
      const s = Math.atan2(a[1], a[0]);
      for (let j = 0; j <= k; j++) rays.push([p, Math.cos(s + (turn * j) / k), Math.sin(s + (turn * j) / k)]);
    });
    const box = [1e9, 1e9, -1e9, -1e9];
    let z = 0, area = 0;
    o.forEach((p, i) => { const e = o[(i + 1) % N]; z += p[2] / N; area += (p[0] * e[1] - e[0] * p[1]) / 2; box[0] = Math.min(box[0], p[0]); box[1] = Math.min(box[1], p[1]); box[2] = Math.max(box[2], p[0]); box[3] = Math.max(box[3], p[1]); });
    q = { o, rays, z, box, area, faces: null, spots: null };
    RINGS.set(g, q);
    return q;
  }
  const faces = (q) => (q.faces ??= ears(q.o));
  /** The arena a pool lies on, if it is poured onto its floor and not dug into the ground. */
  function floorOf(r) {
    const q = ring(r), p = q.o;
    for (const a of doc().items) if (a.t === 'arena' && q.z - lowOf(r) > (a.h ?? 0) - 0.05 && [0, 1, 2].every((i) => C.inArena(a, ...p[Math.floor((p.length * i) / 3)]))) return a.h ?? 0;
    return null;
  }

  /** What floats on the liquid, or bubbles up from it. Always in the same places of the same pool. */
  function spots(r) {
    const q = ring(r), key = (r.liq || '') + r.id;
    if (q.spots?.key === key) return q.spots.l;
    const l = [], step = Math.max(5, Math.min(28, Math.sqrt(q.area) / 6.5)), rnd = (i) => { const v = Math.sin(i * 91.7 + r.id * 13.3) * 4375.5; return v - Math.floor(v); };
    let k = 0;
    for (let y = q.box[1] + step / 2; y < q.box[3]; y += step) for (let x = q.box[0] + step / 2; x < q.box[2]; x += step) {
      k += 5;
      if (rnd(k) < 0.22 || l.length > 170) continue;
      const X = x + (rnd(k + 1) - 0.5) * step * 0.8, Y = y + (rnd(k + 2) - 0.5) * step * 0.8, s = step * (0.12 + rnd(k + 3) * 0.2);
      if (inRing(q.o, X, Y) && ringDist(q.o, X, Y) > s + 1) l.push({ x: X, y: Y, s, a: rnd(k + 4) * TAU, u: rnd(k + 6) });
    }
    q.spots = { key, l };
    return l;
  }
  /** Stones along the shore. */
  function rimStones(r) {
    const q = ring(r), out = [], N = q.o.length, rnd = (i) => { const v = Math.sin(i * 57.3 + r.id * 7.9) * 3571.3; return v - Math.floor(v); };
    let go = 0, k = 0;
    for (let i = 0; i < N; i++) {
      const p = q.o[i], e = q.o[(i + 1) % N], L = hyp(e[0] - p[0], e[1] - p[1]), nx = (e[1] - p[1]) / (L || 1), ny = -(e[0] - p[0]) / (L || 1);
      for (; go < L; k += 4) {
        const s = 0.8 + rnd(k) * 1.7, d = 0.2 + rnd(k + 1) * 1.6;
        if (out.length < 420) out.push({ x: p[0] + ((e[0] - p[0]) * go) / L + nx * d, y: p[1] + ((e[1] - p[1]) * go) / L + ny * d, z: p[2], s, k: STONE[Math.floor(rnd(k + 2) * 4)], a: rnd(k + 3) * TAU });
        go += s * (1.5 + rnd(k + 3) * 1.6);
      }
      go -= L;
    }
    return out;
  }

  /* ---- 3D ---- */
  const flat = (x, y, z, a, u, v, n, k) => { const co = Math.cos(a), si = Math.sin(a), p = (i) => { const q = (i / n) * TAU, e = Math.cos(q) * u, f = Math.sin(q) * v; return [x + e * co - f * si, y + e * si + f * co, z]; }; for (let i = 1; i < n - 1; i++) tri(p(0), p(i), p(i + 1), k); };
  const stone = (s, z, k) => { const F = fr(s.x, s.y, z, s.a); cone3(F, 0, 0, -s.s * 0.6, s.s * 0.1, s.s * 0.8, s.s, 6, k); cone3(F, 0, 0, s.s * 0.1, s.s * 0.8, s.s, s.s * 0.42, 6, k, s.s * 0.1, 0); };
  function draw3(r) {
    const q = ring(r), L = liqOf(r), c = hx(L.c), live = r.id < 0, z = live ? q.z + 0.35 : q.z - lowOf(r), N = q.o.length, up = (p, h) => [p[0], p[1], h];
    const k = pack(c), hi = pack(hx(L.hi)), edge = pack(hx(L.edge)), bank = pack(hx(L.bank));
    for (const t of faces(q)) { const T = t.map((p) => up(p, z)); tri(...T, k); tops().push(T); }
    if (live) return;
    const fl = floorOf(r), rim = pack(mix(c, hx(r.liq === 'lava' ? L.edge : L.hi), r.liq === 'lava' ? 0.55 : 0.28));
    for (let i = 0; i < N; i++) {
      const a = q.o[i], b = q.o[(i + 1) % N], l = hyp(b[0] - a[0], b[1] - a[1]) || 1, nx = -(b[1] - a[1]) / l, ny = (b[0] - a[0]) / l;
      quad(a, b, up(b, z - 0.6), up(a, z - 0.6), bank);
      if (fl !== null) quad(up(b, b[2]), up(a, a[2]), up(a, fl), up(b, fl), bank);
      // A band of another shade along the shore, where the liquid is shallow (or the lava has cooled).
      const w = Math.min(1.6, Math.sqrt(q.area) * 0.06), A = [a[0] + nx * w, a[1] + ny * w, z + 0.07], B = [b[0] + nx * w, b[1] + ny * w, z + 0.07];
      quad(up(a, z + 0.07), up(b, z + 0.07), B, A, rim);
    }
    const dome = (s, h, col) => cone3(fr(s.x, s.y, z, s.a), 0, 0, 0, s.s * h, s.s, s.s * 0.45, 7, col);
    for (const s of spots(r)) {
      if (r.liq === 'lava') { flat(s.x, s.y, z + 0.12, s.a, s.s * 1.7, s.s * 1.15, 6, edge); if (s.u > 0.45) flat(s.x + s.s * 1.6, s.y, z + 0.16, -s.a, s.s * 0.9, s.s * 0.4, 6, hi); }
      else if (r.liq === 'oil') { flat(s.x, s.y, z + 0.1, s.a, s.s * 2, s.s * 0.8, 9, pack(mix(c, hx(L.hi), 0.4))); flat(s.x, s.y, z + 0.15, s.a, s.s * 1.1, s.s * 0.4, 8, pack(s.u > 0.5 ? [46, 98, 104] : [92, 66, 104])); }
      else if (r.liq === 'mud') dome(s, 0.22, pack(mix(c, hx(s.u > 0.5 ? L.hi : L.edge), 0.35)));
      else if (r.liq === 'swamp') { flat(s.x, s.y, z + 0.12, s.a, s.s * 0.8, s.s * 0.7, 9, pack(s.u > 0.5 ? [112, 154, 66] : [88, 128, 58])); if (s.u > 0.8) cone3(fr(s.x, s.y, z, 0), s.s * 0.2, 0, 0.1, 0.9, 0.25, 0.7, 5, pack([240, 196, 220])); }
      else if (!r.liq || r.liq === 'water') flat(s.x, s.y, z + 0.1, 0.5 + s.u * 0.4, s.s * 1.7, s.s * 0.16, 6, pack(mix(c, hx(L.hi), 0.6)));
      else if (s.u > 0.4) dome({ ...s, s: s.s * 0.6 }, 0.5, pack(mix(c, hx(L.hi), 0.55))); else flat(s.x, s.y, z + 0.1, s.a, s.s * 1.3, s.s * 0.9, 9, pack(mix(c, hx(L.edge), 0.3)));
    }
    if (r.liq === 'swamp') q.rays.forEach(([p, nx, ny], i) => { if (i % 3 === 0) for (const e of [0.8, 1.9]) { const x = p[0] - nx * e, y = p[1] - ny * e, h = 2.2 + ((i * 7) % 5) * 0.5; for (const [u, v] of [[0.1, 0], [0, 0.1]]) tri([x - u, y - v, z], [x + u, y + v, z], [x + nx * 0.4, y + ny * 0.4, z + h], pack([126, 148, 70])); } });
    if (r.rim) for (const s of rimStones(r)) stone(s, s.z + 0.1, pack(hx(s.k)));
  }

  /* ---- the ground around pools: a hole for the liquid, and an even slope from its edge to the land ---- */
  const visible = () => C.roads().filter(isPool);
  const state = () => visible().flatMap((r) => [geo(r), lowOf(r), r.deep ?? 2]);
  const groundOld = (l) => { const s = state(); return !l || !l.pools || s.length !== l.pools.key.length || s.some((v, i) => v !== l.pools.key[i]); };
  /** From the land without pools (l.H1) makes the land that is seen (l.H) and the mesh with holes (returned). */
  function dig(l) {
    const list = visible().filter((r) => floorOf(r) === null).map((r) => ({ r, q: ring(r), low: lowOf(r), deep: r.deep ?? 2, D: 0 }));
    l.pools = { key: state(), list };
    if (!list.length) { l.H = l.H1; return l.H1; }
    const H = (l.H = l.H1.slice()), M = l.H1.slice(), { x, y, c, n, m } = l;
    for (const p of list) {
      const { q } = p, mx = (q.box[0] + q.box[2]) / 2, my = (q.box[1] + q.box[3]) / 2;
      let off = 0; for (let i = 0; i < q.o.length; i += 4) off = Math.max(off, Math.abs(q.o[i][2] - C.land0(q.o[i][0], q.o[i][1])));
      p.D = Math.max(c * 3, off * 1.7 + c * 1.6); p.off = Math.max(off, Math.abs(q.z - C.land0(mx, my)));
      const i0 = Math.max(0, Math.floor((q.box[0] - p.D - x) / c)), i1 = Math.min(n - 1, Math.ceil((q.box[2] + p.D - x) / c)), j0 = Math.max(0, Math.floor((q.box[1] - p.D - y) / c)), j1 = Math.min(m - 1, Math.ceil((q.box[3] + p.D - y) / c));
      for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) {
        const X = x + i * c, Y = y + j * c, k = j * n + i, is = inRing(q.o, X, Y), d = is ? 0 : ringDist(q.o, X, Y);
        if (d >= p.D) continue;
        H[k] = is ? q.z : slope(p, d, l.H1[k], q.z);
        if (d < p.D - c * 1.5) M[k] = Math.min(M[k], q.z, H[k]) - p.low - p.deep - 0.5;
      }
    }
    return M;
  }
  const sm = (t) => { t = Math.max(0, Math.min(1, t)); return t * t * (3 - 2 * t); };
  const slope = (p, d, land, z) => z + (land - z) * sm(d / p.D);
  /** The slope itself; goes into the same buffer as the land. */
  function slopes(l, color, piece) {
    for (const p of l.pools.list) {
      const bank = pack(hx(liqOf(p.r).bank)), D = [0, Math.min(2.4, p.D * 0.2), p.D * 0.3, p.D * 0.48, p.D * 0.66, p.D * 0.83, p.D];
      const col = p.q.rays.map(([o, nx, ny]) => {
        // Where another pool, or another bay of this one, begins, the slope ends.
        let end = p.D;
        for (let k = 1; k <= 8; k++) { const e = (p.D * k) / 8; if (l.pools.list.some((v) => (v !== p || k > 0) && o[0] + nx * e > v.q.box[0] && o[0] + nx * e < v.q.box[2] && inRing(v.q.o, o[0] + nx * e, o[1] + ny * e))) { end = (p.D * (k - 1)) / 8; break; } }
        return D.map((d) => { d = Math.min(d, end); const X = o[0] + nx * d, Y = o[1] + ny * d; return [X, Y, slope(p, d, C.land0(X, Y), o[2])]; });
      });
      for (let i = 0; i < col.length; i++) {
        const a = col[i], b = col[(i + 1) % col.length];
        for (let j = 0; j < D.length - 1; j++) quad(a[j], b[j], b[j + 1], a[j + 1], j ? color((a[j][2] + b[j + 1][2]) / 2) : bank);
      }
      piece();
    }
  }
  /** Bottom of the pool under a place, or null. */
  const bed = (l, x, y) => { for (const p of l.pools?.list || []) { const b = p.q.box; if (x > b[0] && x < b[2] && y > b[1] && y < b[3] && inRing(p.q.o, x, y)) return p.q.z - p.low - p.deep; } return null; };

  /* ---- 2D ---- */
  function path(c, o) { c.beginPath(); for (const p of o) c.lineTo(C.sx(p[0]), C.sy(p[1])); c.closePath(); }
  const blot = (c, s, u, v, a) => { c.beginPath(); c.ellipse(C.sx(s.x), C.sy(s.y), Math.max(0.4, u * C.k()), Math.max(0.3, v * C.k()), -a, 0, TAU); c.fill(); };
  function draw2(c, r, on) {
    const q = ring(r), L = liqOf(r), k = C.k();
    c.save(); c.lineJoin = 'round';
    path(c, q.o); c.strokeStyle = on ? '#d4ff3a' : L.bank; c.lineWidth = on ? Math.max(4.5, 4.8 * k) : Math.max(3, 4.8 * k); c.stroke();
    if (on) { c.strokeStyle = L.bank; c.lineWidth = Math.max(0, 4.8 * k - 4); if (c.lineWidth && 4.8 * k > 4) c.stroke(); }
    c.fillStyle = L.c; c.fill(); c.clip();
    c.strokeStyle = r.liq === 'lava' ? L.edge + 'aa' : L.hi + '55'; c.lineWidth = Math.max(1.5, 3.2 * k); c.stroke();
    if (k > 0.25) for (const s of spots(r)) {
      if (r.liq === 'lava') { c.fillStyle = L.edge + 'b0'; blot(c, s, s.s * 1.7, s.s * 1.15, s.a); if (s.u > 0.45) { c.fillStyle = L.hi; blot(c, { x: s.x + s.s * 1.6, y: s.y }, s.s * 0.9, s.s * 0.4, -s.a); } }
      else if (r.liq === 'oil') { c.fillStyle = L.hi + '66'; blot(c, s, s.s * 2, s.s * 0.8, s.a); }
      else if (r.liq === 'mud') { c.fillStyle = (s.u > 0.5 ? L.hi : L.edge) + '66'; blot(c, s, s.s, s.s * 0.9, s.a); }
      else if (r.liq === 'swamp') { c.fillStyle = s.u > 0.5 ? '#709a42' : '#58803a'; blot(c, s, s.s * 0.8, s.s * 0.7, s.a); }
      else if (!r.liq || r.liq === 'water') { c.fillStyle = L.hi + '80'; blot(c, s, s.s * 1.7, s.s * 0.16, 0.5 + s.u * 0.4); }
      else { c.fillStyle = L.hi + (s.u > 0.4 ? '90' : '40'); blot(c, s, s.s * (s.u > 0.4 ? 0.6 : 1.3), s.s * (s.u > 0.4 ? 0.6 : 0.9), s.a); }
    }
    c.restore();
    if (r.rim && k > 0.2) { c.strokeStyle = '#1c1f22'; c.lineWidth = 0.8; for (const s of rimStones(r)) { c.beginPath(); for (let i = 0; i < 6; i++) c.lineTo(C.sx(s.x + Math.cos(s.a + i * 1.05) * s.s), C.sy(s.y + Math.sin(s.a + i * 1.05) * s.s)); c.closePath(); c.fillStyle = s.k; c.fill(); if (k > 0.7) c.stroke(); } }
  }
  /** Rings that open on the surface and vanish. */
  function ripple(c, r, now) {
    const z = ring(r).z - lowOf(r), L = liqOf(r), l = spots(r), slow = ['mud', 'oil', 'lava'].includes(r.liq) ? 0.22 : 0.42;
    c.save(); c.strokeStyle = L.hi;
    for (let i = 0; i < l.length; i += Math.ceil(l.length / 26)) {
      const s = l[i], u = (now * slow + s.u * 7) % 1, q = C.project(s.x, s.y, z);
      if (!q || u > 0.92) continue;
      const R = s.s * (0.3 + u * 1.5) * q[2]; if (R < 1.5) continue;
      c.globalAlpha = (1 - u) * 0.6; c.lineWidth = 1.3; c.beginPath(); c.ellipse(q[0], q[1], R, R * C.flat(), 0, 0, TAU); c.stroke();
    }
    c.restore();
  }

  /* ---- making pools ---- */
  const base = () => ({ id: -1, name: '', kind: 'river', closed: true, fill: true, auto: true, hz: true, deep: O.rdeep, ...(O.liq !== 'water' ? { liq: O.liq } : {}), ...(O.liq === 'custom' ? { lc: O.lqc } : {}), ...(O.low !== WATER ? { low: O.low } : {}), ...(O.rim ? { rim: true } : {}), pts: [], feats: [] });
  const sharp = (x, y, w) => [r4(x), r4(y), 0, w, 0, 0, 0, 0, 0, 0, 1];
  /** What is being drawn right now: a free outline, or a rectangle or oval from corner to corner. */
  function live(a, m, even) {
    if (O.psh !== 'free') {
      let w = m.x - a.c.x, h = m.y - a.c.y;
      if (even) { const s = Math.max(Math.abs(w), Math.abs(h)); w = w < 0 ? -s : s; h = h < 0 ? -s : s; }
      if (Math.abs(w) < 5 || Math.abs(h) < 5) return null;
      return round({ t: O.psh, x: r4(a.c.x + w / 2), y: r4(a.c.y + h / 2), w: Math.round(Math.abs(w)), h: Math.round(Math.abs(h)), a: 0 });
    }
    const raw = a.raw;
    let L = 0, box = [1e9, 1e9, -1e9, -1e9];
    raw.forEach((p, i) => { if (i) L += hyp(p[0] - raw[i - 1][0], p[1] - raw[i - 1][1]); box = [Math.min(box[0], p[0]), Math.min(box[1], p[1]), Math.max(box[2], p[0]), Math.max(box[3], p[1])]; });
    if (raw.length < 4 || L < 14 || Math.min(box[2] - box[0], box[3] - box[1]) < 4) return null;
    const r = base(), line = C.smooth([...raw, raw[0]], true);
    if (line.length < 4) return null;
    r.pts = line.map((p) => [p[0], p[1], 0, 4]);
    dirty(r); C.resample(r); r.pts.forEach((p) => { p[3] = 4; });
    dirty(r);
    return r;
  }
  function round(q) { const r = Object.assign(base(), { own: true, plz: q, pts: plazaPts(q) }); dirty(r); return r; }
  function polygon(poly, by) {
    const r = Object.assign(base(), { own: true }), cx = poly.reduce((a, p) => a + p[0], 0) / poly.length, cy = poly.reduce((a, p) => a + p[1], 0) / poly.length;
    const v = poly.map((p) => { const l = hyp(p[0] - cx, p[1] - cy) || 1, k = Math.max(0.2, 1 - (by + 2.6) / l); return [cx + (p[0] - cx) * k, cy + (p[1] - cy) * k]; });
    v.forEach((p, i) => { const e = v[(i + 1) % v.length], n = Math.max(1, Math.round(hyp(e[0] - p[0], e[1] - p[1]) / 10)); for (let j = 0; j < n; j++) r.pts.push(j ? [r4(p[0] + ((e[0] - p[0]) * j) / n), r4(p[1] + ((e[1] - p[1]) * j) / n), 0, 4] : sharp(p[0], p[1], 4)); });
    dirty(r);
    return r;
  }
  const setZ = (r, z) => { for (const p of r.pts) p[2] = r4(z); dirty(r); };
  /** Level with the ground; where a road goes across, as deep under it as a river would be. */
  function settle(r) {
    const cross = doc().roads.some((o) => { if (o === r || isSoft(o)) return false; const g = geo(o), b = ring(r).box; if (g.box[0] > b[2] || g.box[2] < b[0] || g.box[1] > b[3] || g.box[3] < b[1]) return false; for (let i = 0; i < g.N; i += 2) if (inRing(ring(r).o, g.X[i], g.Y[i])) return true; return false; });
    if (cross) { delete r.hz; C.riverZ(r); return; }
    C.freshGround();
    let z = 1e9; for (const p of ring(r).o) z = Math.min(z, C.ground(p[0], p[1]));
    setZ(r, z);
  }
  function add(r) {
    r.id = C.nid();
    r.name = `${C.t().liqs[r.liq || 'water']} ${doc().roads.length + 1}`;
    doc().roads.push(r);
    const n = C.bridges(r);
    C.select(r); C.commit();
    C.tell(n ? 'opBridges' : 'opPoured', n || C.t().liqs[r.liq || 'water']);
    return r;
  }
  const finish = (r) => { settle(r); return add(r); };
  /** A click: pours the chosen liquid into whatever is closed there. */
  function pour(m) {
    const rs = C.roads(), x = m.x, y = m.y;
    const wet = rs.find((r) => isWet(r) && (isPool(r) ? inRing(ring(r).o, x, y) : (() => { const q = near(r, x, y, 200); return q && q.d < q.w / 2; })()));
    if (wet) { setLiq(wet, O.liq, O.lqc); C.select(wet); C.commit(); C.tell('opPoured', C.t().liqs[O.liq]); return wet; }
    // A filled place turns into a pool of the same outline.
    const full = rs.find((r) => r.closed && r.fill && inside(r, x, y));
    if (full) {
      full.kind = 'river'; full.auto = true; full.hz = true; full.deep = O.rdeep; setLiq(full, O.liq, O.lqc);
      for (const k of ['cond', 'slow']) delete full[k];
      if (O.low !== WATER) full.low = O.low; if (O.rim) full.rim = true;
      full.feats = []; dirty(full); C.select(full); C.commit(); C.tell('opPoured', C.t().liqs[O.liq]);
      return full;
    }
    if (rs.some((r) => { const q = near(r, x, y, 200); return q && q.d < q.w / 2; })) { C.tell('opPourRoad'); return null; }
    // Inside a loop of road: up to its inner edge.
    let best = null;
    for (const r of rs) if (r.closed && !r.fill) {
      const g = geo(r), n = g.N - 1; let A = 0;
      for (let i = 0; i < n; i++) A += g.X[i] * g.Y[i + 1] - g.X[i + 1] * g.Y[i];
      const L = A > 0, X = L ? g.LX : g.RX, Y = L ? g.LY : g.RY, o = [];
      for (let i = 0; i < n; i += SUB) { const vx = X[i] - g.X[i], vy = Y[i] - g.Y[i], l = hyp(vx, vy) || 1, v = r.feats.reduce((e, f) => (f.t === 'verge' && f.sd !== (L ? 'right' : 'left') && C.has(r, f, g.S[i]) ? Math.max(e, f.w) : e), 0); o.push([X[i] + (vx / l) * (2.4 + v), Y[i] + (vy / l) * (2.4 + v), g.Z[i]]); }
      if (inRing(o, x, y) && (!best || Math.abs(A) < best.A)) best = { r, o, A: Math.abs(A) };
    }
    if (best) {
      const r = base();
      r.pts = best.o.map((p) => [r4(p[0]), r4(p[1]), 0, 4]); dirty(r); C.resample(r);
      setZ(r, Math.min(...best.o.map((p) => p[2])) - 0.4); r.par = best.r.id;
      return add(r);
    }
    const ar = doc().items.filter((a) => a.t === 'arena' && !a.hide && C.inArena(a, x, y)).sort((a, b) => (b.h ?? 0) - (a.h ?? 0))[0];
    if (ar) {
      const s = ar.size || 180, r = ar.shape === 'circle' ? round({ t: 'o', x: ar.x, y: ar.y, w: r4(s - 3), h: r4(s - 3), a: 0 }) : polygon(C.arenaPoly(ar), 1.2);
      r.low = 0.4; r.par = ar.id; delete r.rim;
      setZ(r, (ar.h ?? 0) + 1);
      return add(r);
    }
    const dip = doc().items.find((i) => i.t === 'gdip' && !i.hide && hyp(i.x - x, i.y - y) < i.size / 2);
    if (dip) { const d = r4(dip.size * 0.84), r = round({ t: 'o', x: dip.x, y: dip.y, w: d, h: d, a: 0 }); r.par = dip.id; return finish(r); }
    return finish(round({ t: 'o', x: r4(x), y: r4(y), w: 30, h: 30, a: 0 }));
  }

  return { LIST: LIQUIDS, liqOf, dmgOf, setLiq, ring, inRing: (r, x, y) => inRing(ring(r).o, x, y), draw3, draw2, ripple, dig, slopes, bed, groundOld, live, finish, pour, settle };
}
