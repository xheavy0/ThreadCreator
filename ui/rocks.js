// Stones: six forms in five colours, in 3D and as seen from above.
import { ROCK_FORMS } from './docguard.js';

const TAU = Math.PI * 2;
export const ROCK_TONES_RGB = {
  grey: ['#58616b', '#6b747f', '#8a949f'], sand: ['#8f7650', '#a98d63', '#c7ad83'], dark: ['#2c2f36', '#3f444e', '#59606c'],
  red: ['#6e3a2b', '#8a4a36', '#a9654c'], moss: ['#4b5347', '#5f6a58', '#6f8a4e'],
};
const tones = (i) => ROCK_TONES_RGB[i.tone] || ROCK_TONES_RGB.grey;
const rnd = (i, k) => { const v = Math.sin(k * 78.2 + (i.id || 1) * 12.9) * 4375.5; return v - Math.floor(v); };
/** The single stones of a pile, a column group or scattered pebbles: place, size, height, all as parts of the radius. */
function parts(i) {
  const out = [], f = i.form;
  if (f === 'pile') { [[0, 0, 0.52], [0.5, 0.2, 0.42], [-0.45, 0.3, 0.44], [0.1, -0.55, 0.4], [-0.4, -0.4, 0.34], [0.55, -0.35, 0.3], [0.05, 0.55, 0.36]].forEach(([x, y, s], k) => out.push([x, y, s * (0.85 + rnd(i, k) * 0.3), 0, k % 3])); out.push([0.06, 0.02, 0.36, 0.55, 2]); }
  else if (f === 'pillars') [[0, 0], [0.42, 0], [-0.42, 0], [0.21, 0.36], [-0.21, 0.36], [0.21, -0.36], [-0.21, -0.36], [0.62, 0.36], [-0.62, -0.36]].forEach(([x, y], k) => out.push([x, y, 0.235, (k ? 0.35 : 0.9) + rnd(i, k) * (k ? 0.5 : 0.1), k % 3]));
  else for (let k = 0; k < 14; k++) { const a = rnd(i, k) * TAU, d = Math.sqrt(rnd(i, k + 20)) * 0.88; out.push([Math.cos(a) * d, Math.sin(a) * d, 0.07 + rnd(i, k + 40) * 0.12, 0, k % 3]); }
  return out;
}
export const isRockForm = (f) => ROCK_FORMS.includes(f);

export function rock3(i, F, rad, h, { cone3, quad, K }) {
  const [lo, mid, hi] = tones(i).map((c) => K(c)), col = [lo, mid, hi], f = i.form;
  const lump = (x, y, z, r, tall, k) => { cone3(F, x, y, z - r * 0.4, z + tall * 0.45, r * 0.86, r, 6, k); cone3(F, x, y, z + tall * 0.45, z + tall, r, r * 0.4, 6, k, r * 0.14, -r * 0.08); };
  if (f === 'slab') { cone3(F, 0, 0, 0, h * 0.34, rad, rad * 0.94, 7, lo); cone3(F, 0, 0, h * 0.34, h * 0.5, rad * 0.94, rad * 0.74, 7, mid, rad * 0.05, 0); cone3(F, rad * 0.12, rad * 0.05, h * 0.5, h * 0.72, rad * 0.58, rad * 0.46, 6, hi); return; }
  if (f === 'spire') { cone3(F, 0, 0, 0, h * 0.8, rad * 0.62, rad * 0.3, 6, mid, rad * 0.05, rad * 0.04); cone3(F, rad * 0.05, rad * 0.04, h * 0.8, h * 1.9, rad * 0.3, 0, 6, hi, rad * 0.06, -rad * 0.04); cone3(F, rad * 0.42, -rad * 0.2, 0, h * 0.95, rad * 0.36, 0, 5, lo); cone3(F, -rad * 0.4, rad * 0.3, 0, h * 0.62, rad * 0.38, 0, 5, lo); return; }
  if (f === 'pile') { for (const [x, y, s, z, k] of parts(i)) lump(x * rad, y * rad, z * h, s * rad, s * h * 1.25, col[k]); return; }
  if (f === 'pebbles') { for (const [x, y, s, , k] of parts(i)) lump(x * rad, y * rad, 0.9, s * rad, Math.max(0.5, s * rad * 1.1), col[k]); return; }
  if (f === 'pillars') { for (const [x, y, s, t, k] of parts(i)) { cone3(F, x * rad, y * rad, 0, h * t * 1.4, s * rad, s * rad, 6, col[k]); cone3(F, x * rad, y * rad, h * t * 1.4, h * t * 1.4 + 0.1, s * rad, s * rad * 0.9, 6, hi); } return; }
  if (f === 'arch') {
    // Square stones along half a circle.
    const n = 10, R = rad * 0.74, H = h * 1.15, w = rad * 0.26, at = (j) => { const a = (j / n) * Math.PI, u = 0.86 + rnd(i, j) * 0.3; return [Math.cos(a) * u, Math.sin(a) * u, w * (0.85 + rnd(i, j + 30) * 0.4)]; };
    const ring = (j) => { const [c, s, t] = at(j), z = Math.max(0, s); return [[c * (R - t), -t], [c * (R + t), -t], [c * (R + t), t], [c * (R - t), t]].map(([x, y], q) => F(x, y, z * (H + (q === 1 || q === 2 ? t : -t)))); };
    for (let j = 0; j < n; j++) { const a = ring(j), b = ring(j + 1); for (let q = 0; q < 4; q++) quad(a[q], a[(q + 1) % 4], b[(q + 1) % 4], b[q], col[(j + q) % 3]); }
    for (const s of [-1, 1]) lump(s * R, 0, 0, w * 1.6, h * 0.28, lo);
    return;
  }
  cone3(F, 0, 0, 0, h * 0.72, rad, rad * 0.55, 6, mid);
  cone3(F, 0, 0, h * 0.72, h, rad * 0.55, 0, 6, hi, rad * 0.12, -rad * 0.08);
  cone3(F, rad * 0.45, rad * 0.25, 0, h * 0.55, rad * 0.55, 0, 5, lo);
}

export function rock2(c, i, X, Y, r, on) {
  const [lo, mid, hi] = tones(i), a0 = ((i.rot || 0) * Math.PI) / 180, line = on ? '#d4ff3a' : '#1d2126';
  const poly = (x, y, s, n, fill, wob = 0) => { c.beginPath(); for (let k = 0; k < n; k++) { const a = (k / n) * TAU + a0, q = s * (1 - wob * (((k * 5) % 4) / 4)); c.lineTo(X + (x * Math.cos(a0) - y * Math.sin(a0)) * r + Math.cos(a) * q * r, Y - (x * Math.sin(a0) + y * Math.cos(a0)) * r - Math.sin(a) * q * r); } c.closePath(); c.fillStyle = fill; c.fill(); c.strokeStyle = line; c.lineWidth = on ? 1.6 : 1; c.stroke(); };
  if (['pile', 'pillars', 'pebbles'].includes(i.form)) { for (const [x, y, s, , k] of parts(i)) poly(x, y, s, 6, [lo, mid, hi][k], i.form === 'pillars' ? 0 : 0.2); return; }
  if (i.form === 'arch') { poly(0, 0, 0.36, 4, mid); for (const s of [-1, 1]) poly(s * 0.6, 0, 0.36, 6, lo, 0.2); poly(0.3, 0, 0.26, 4, hi); poly(-0.3, 0, 0.26, 4, hi); return; }
  poly(0, 0, 1, i.form === 'slab' ? 7 : 7, i.form === 'spire' ? lo : mid, 0.3);
  poly(0.08, 0.04, i.form === 'slab' ? 0.62 : i.form === 'spire' ? 0.42 : 0.45, 6, hi, 0.2);
}
