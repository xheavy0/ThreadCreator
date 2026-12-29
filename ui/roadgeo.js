// Road geometry without any DOM or document access.
// A point is [x, y, z, width] and may go on with six edge offsets
// [left along, left across, left up, right along, right across, right up] and a sharp-corner flag.

export const SUB = 4;
const mod = (a, n) => ((a % n) + n) % n;
const hyp = Math.hypot;
export const ss = (t) => { t = Math.min(1, Math.max(0, t)); return t * t * (3 - 2 * t); };
export const r4 = (v) => Math.round(v * 1e4) / 1e4;
export const wrapA = (a) => mod(a + Math.PI, Math.PI * 2) - Math.PI;
export const isSharp = (p) => !!p[10];
export const area = (p) => { let s = 0; for (let i = 0; i < p.length; i++) { const o = p[(i + 1) % p.length]; s += p[i][0] * o[1] - o[0] * p[i][1]; } return s; };

export function idx(g, s) {
  let a = 0, b = g.N - 1;
  while (b - a > 1) {
    const m = (a + b) >> 1;
    if (g.S[m] <= s) a = m; else b = m;
  }
  return a + Math.min(1, Math.max(0, (s - g.S[a]) / (g.S[b] - g.S[a] || 1)));
}
export const lerpA = (A, u) => { const i = Math.max(0, Math.min(Math.floor(u), A.length - 2)); return A[i] + (A[i + 1] - A[i]) * (u - i); };
export const endDir = (g, e) => { const n = g.N; return e ? Math.atan2(g.Y[n - 1] - g.Y[n - 2], g.X[n - 1] - g.X[n - 2]) : Math.atan2(g.Y[1] - g.Y[0], g.X[1] - g.X[0]); };

/** Curve, heights and both edges of a road, SUB samples per point. */
export function buildGeo(r) {
  const p = r.pts, n = p.length, c = r.closed;
  const N = (c ? n : n - 1) * SUB + 1;
  const F = () => new Float64Array(N);
  const X = F(), Y = F(), Z = F(), W = F(), S = F(), D = F();
  const box = [1e9, 1e9, -1e9, -1e9];
  const grow = (x, y) => { if (x < box[0]) box[0] = x; if (y < box[1]) box[1] = y; if (x > box[2]) box[2] = x; if (y > box[3]) box[3] = y; };
  const fl = (u, v) => [2 * u[0] - v[0], 2 * u[1] - v[1]];
  const pc = (i) => p[c ? mod(i, n) : Math.min(i, n - 1)];
  const q = (i) => (c ? p[mod(i, n)] : i < 0 ? fl(p[0], p[1]) : i >= n ? fl(p[n - 1], p[n - 2]) : p[i]);

  for (let j = 0; j < N; j++) {
    const i = Math.floor(j / SUB), u = j / SUB - i, b = pc(i);
    if (u === 0) { X[j] = b[0]; Y[j] = b[1]; Z[j] = b[2]; W[j] = b[3]; }
    else {
      const d = pc(i + 1);
      const a = b[10] ? fl(b, d) : q(i - 1), e = d[10] ? fl(d, b) : q(i + 2);
      const t2 = u * u, t3 = t2 * u;
      const f = (k) => 0.5 * (2 * b[k] + (d[k] - a[k]) * u + (2 * a[k] - 5 * b[k] + 4 * d[k] - e[k]) * t2 + (3 * b[k] - a[k] - 3 * d[k] + e[k]) * t3);
      X[j] = f(0); Y[j] = f(1); Z[j] = b[2] + (d[2] - b[2]) * u; W[j] = b[3] + (d[3] - b[3]) * u;
    }
    if (j) S[j] = S[j - 1] + hyp(X[j] - X[j - 1], Y[j] - Y[j - 1]);
    const h = W[j] / 2;
    grow(X[j] - h, Y[j] - h); grow(X[j] + h, Y[j] + h);
  }

  // Heights follow a monotone cubic, so the road never swings past a height that was set on a point.
  const m = c ? n : n - 1;
  const len = [], slope = [];
  for (let i = 0; i < m; i++) { len.push(Math.max(S[(i + 1) * SUB] - S[i * SUB], 1e-6)); slope.push((pc(i + 1)[2] - pc(i)[2]) / len[i]); }
  const tan = (i) => {
    if (!c && (i === 0 || i === m)) return slope[i ? m - 1 : 0];
    const a = mod(i - 1, m), b = i % m;
    if (slope[a] * slope[b] <= 0) return 0;
    const u = 2 * len[b] + len[a], v = len[b] + 2 * len[a];
    return (u + v) / (u / slope[a] + v / slope[b]);
  };
  for (let i = 0; i < m; i++) {
    const a = tan(i), b = tan(i + 1);
    if (a === slope[i] && b === slope[i]) continue;
    for (let k = 1; k < SUB; k++) {
      const j = i * SUB + k, t = (S[j] - S[i * SUB]) / len[i], t2 = t * t, t3 = t2 * t;
      Z[j] = (2 * t3 - 3 * t2 + 1) * pc(i)[2] + (t3 - 2 * t2 + t) * len[i] * a + (3 * t2 - 2 * t3) * pc(i + 1)[2] + (t3 - t2) * len[i] * b;
    }
  }
  for (let j = 1; j < N; j++) D[j] = D[j - 1] + hyp(S[j] - S[j - 1], Z[j] - Z[j - 1]);

  const LX = F(), LY = F(), RX = F(), RY = F(), TX = F(), TY = F();
  const own = !!r.own || p.some((v) => v.length > 4);
  const g = { X, Y, Z, W, S, D, N, L: S[N - 1], L3: D[N - 1], box, own, LX, LY, RX, RY, TX, TY };
  for (let i = 0; i < N; i++) {
    const a = c && (i === 0 || i === N - 1) ? N - 2 : Math.max(i - 1, 0), b = c && (i === 0 || i === N - 1) ? 1 : Math.min(i + 1, N - 1);
    const dx = X[b] - X[a], dy = Y[b] - Y[a], l = hyp(dx, dy) || 1, h = W[i] / 2;
    TX[i] = dx / l; TY[i] = dy / l;
    LX[i] = X[i] - TY[i] * h; LY[i] = Y[i] + TX[i] * h;
    RX[i] = X[i] + TY[i] * h; RY[i] = Y[i] - TX[i] * h;
  }
  if (own) ownEdges(r, g, pc, m, grow, fl);
  if (!c) shapeEnds(r, g);
  return g;
}

function ownEdges(r, g, pc, m, grow, fl) {
  const { X, Y, W, S, N, LX, LY, RX, RY, TX, TY } = g;
  const p = r.pts, n = p.length, c = r.closed;
  // Sharp corners: mitred outside, folded to one point inside.
  const mm = c ? N - 1 : N, o = (i) => (c ? mod(i, mm) : i);
  const set = (A, i, x) => { A[i] = x; if (c && i === 0) A[N - 1] = x; };
  p.forEach((pp, k0) => {
    if (!pp[10] || (!c && (k0 === 0 || k0 === n - 1))) return;
    const v = k0 * SUB, a = o(v - 1), b = o(v + 1);
    const aa = Math.atan2(Y[v] - Y[a], X[v] - X[a]), bb = Math.atan2(Y[b] - Y[v], X[b] - X[v]);
    const t = wrapA(bb - aa), w = aa + t / 2, co = Math.max(Math.cos(t / 2), 0.35), h = W[v] / 2 / co;
    const x = Math.cos(w), y = Math.sin(w);
    set(TX, v, x); set(TY, v, y);
    set(LX, v, X[v] - y * h); set(LY, v, Y[v] + x * h);
    set(RX, v, X[v] + y * h); set(RY, v, Y[v] - x * h);
    const left = t > 0, mx = left ? LX[v] : RX[v], my = left ? LY[v] : RY[v];
    const re = (W[v] / 2) * Math.tan(Math.min(Math.abs(t) / 2, 1.2));
    for (const d of [-1, 1]) {
      for (let k = 1; k < mm / 2; k++) {
        const j = v + d * k;
        if (!c && (j < 0 || j >= N)) break;
        const i = o(j);
        let s = Math.abs(S[i] - S[v]); if (c) s = Math.min(s, g.L - s);
        if (s >= re || (i % SUB === 0 && p[i / SUB]?.[10])) break;
        if (left) { set(LX, i, mx); set(LY, i, my); } else { set(RX, i, mx); set(RY, i, my); }
      }
    }
  });
  for (let i = 0; i < N; i++) {
    const k = Math.floor(i / SUB), t = i / SUB - k, u = p[k % n], v = pc(k + 1);
    const e = (j) => (u[j] || 0) * (1 - t) + (v[j] || 0) * t, x = TX[i], y = TY[i];
    LX[i] += x * e(4) - y * e(5); LY[i] += y * e(4) + x * e(5);
    RX[i] += x * e(7) - y * e(8); RY[i] += y * e(7) + x * e(8);
    grow(LX[i], LY[i]); grow(RX[i], RY[i]);
  }
  // Pulled edges run softly from point to point.
  for (const [A, B, of] of [[LX, LY, 4], [RX, RY, 7]]) {
    const hs = (i) => { const q = pc(i); return !!(q[of] || q[of + 1]); };
    const v = (i) => { const j = (c ? mod(i, n) : Math.max(i, 0)) * SUB; return [A[j], B[j]]; };
    const out = [];
    for (let i = 0; i < m; i++) {
      if (!hs(i) && !hs(i + 1)) continue;
      const b = v(i), d = v(i + 1);
      const a = p[i][10] || (!c && i === 0) ? fl(b, d) : v(i - 1), e = p[(i + 1) % n][10] || (!c && i + 2 === n) ? fl(d, b) : v(i + 2);
      const cap = (u, w) => { const x = w[0] - u[0], y = w[1] - u[1], l = hyp(x, y), q = 2 * hyp(d[0] - b[0], d[1] - b[1]), k = l > q ? q / l : 1; return [(x * k) / 2, (y * k) / 2]; };
      const s = cap(a, d), q = cap(b, e);
      for (let j = 1; j < SUB; j++) {
        const t = j / SUB, t2 = t * t, t3 = t2 * t;
        const f = (k) => (2 * t3 - 3 * t2 + 1) * b[k] + (t3 - 2 * t2 + t) * s[k] + (3 * t2 - 2 * t3) * d[k] + (t3 - t2) * q[k];
        out.push([i * SUB + j, f(0), f(1)]);
      }
    }
    for (const [j, x, y] of out) { A[j] = x; B[j] = y; grow(x, y); }
  }
}

function shapeEnds(r, g) {
  const { S, W, N, LX, LY, RX, RY } = g;
  for (const e of [0, 1]) {
    const qe = r['e' + e];
    if (!qe) continue;
    const i0 = e ? N - 1 : 0, w = W[i0], T = Math.min(qe.round ? w / 2 : w * 0.75, g.L * 0.45);
    const a = endDir(g, e), ca = Math.cos(a), sa = Math.sin(a), J = [];
    for (let j = i0; j >= 0 && j < N && Math.abs(S[j] - S[i0]) < T; j += e ? -1 : 1) J.push(j);
    for (const [A, B, d] of [[LX, LY, qe.l], [RX, RY, qe.r]]) {
      const A0 = A.slice(), B0 = B.slice(), wx = ca * d[0] - sa * d[1], wy = sa * d[0] + ca * d[1];
      J.forEach((j, k) => {
        const t = 1 - k / J.length, f = qe.round ? 1 - Math.cos((t * Math.PI) / 2) : t, kk = qe.round ? Math.sin((t * Math.PI) / 2) : t;
        const u = idx(g, e ? g.L - T + T * kk : T - T * kk);
        A[j] = lerpA(A0, u) + wx * f; B[j] = lerpA(B0, u) + wy * f;
      });
    }
  }
}
