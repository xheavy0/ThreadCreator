// The height strip under the map: side view of one road, with single & multi-point selection
// (click, Shift/Ctrl+click, Shift+drag brush sweep, marquee box drag), simultaneous 2D Z/sideways
// transform arrows, softening, and Alt+drag straight-line levelling.
// It knows the document only through the context `C`, like the other road modules.

import { SUB, r4 } from './roadgeo.js';
import { isWet } from './roadops.js';
import { isFall } from './roadtools.js';

const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const TAU = Math.PI * 2;
/** Free space around the picture: left, right, top, bottom. */
const PL = 48, PR = 14, PT = 40, PB = 20;
const FONT = '"Noto Sans Local","Noto Sans Georgian Local","Segoe UI",sans-serif';

const ARM = 32;
const GAP = 9;
const HEAD = 9;
const HW = 5.2;

const COL_Z = '#4da6ff';
const COL_Z_HOV = '#99d1ff';
const COL_H = '#ff5a6b';
const COL_H_HOV = '#ff94a0';
const COL_SEL = '#ffb703';
const COL_SEL_HOV = '#ffd166';

function distSeg(px, py, x1, y1, x2, y2) {
  const dx = x2 - x1, dy = y2 - y1, l2 = dx * dx + dy * dy;
  if (l2 < 1e-6) return Math.hypot(px - x1, py - y1);
  const t = clamp(((px - x1) * dx + (py - y1) * dy) / l2, 0, 1);
  return Math.hypot(px - (x1 + dx * t), py - (y1 + dy * t));
}

function rrect(c, x, y, w, h, r) {
  const rr = Math.min(r, w / 2, h / 2);
  c.beginPath();
  c.moveTo(x + rr, y);
  c.arcTo(x + w, y, x + w, y + h, rr);
  c.arcTo(x + w, y + h, x, y + h, rr);
  c.arcTo(x, y + h, x, y, rr);
  c.arcTo(x, y, x + w, y, rr);
  c.closePath();
}

export function createStrip(C, OPS, RTL) {
  const { geo, at, has, attached, byId, FEAT, O } = C, S = OPS.S;
  /** z: how many times enlarged, a: the metre at the left edge. */
  const zoom = { id: 0, z: 1, a: 0, k: '' };
  let hov = null, hovPart = null, hovIdx = -1, act = null, pan = null, V = null, oneOn = false, lastTarget = null;

  const metres = (r) => { const g = geo(r); return r.pts.map((_, i) => g.S[i * SUB]); };
  const setZoom = (L, z, a) => { zoom.z = clamp(z, 1, Math.max(L / 30, 1)); zoom.a = clamp(a, 0, L - L / zoom.z); };

  /** Active road whenever a valid S.one exists (not gated on oneOn). */
  const one = () => {
    const o = S.one, r = o && byId(o.id);
    return r && o.i >= 0 && o.i < r.pts.length && r.pts.length === o.n ? r : null;
  };
  const chosen = (r) => (S.ed ? S.psel.filter((q) => q.r === r.id && q.k === 'c') : []);

  /** All selected center control points on road `r` (deduplicated, sorted by index). */
  function selPts(r = V && V.r) {
    if (!r) return [];
    const seen = new Set(), out = [];
    for (const q of S.psel) {
      if (q.r === r.id && q.k === 'c' && q.i >= 0 && q.i < r.pts.length && !seen.has(q.i)) {
        seen.add(q.i);
        out.push({ r: r.id, i: q.i, k: 'c' });
      }
    }
    if (out.length) { out.sort((a, b) => a.i - b.i); return out; }
    const o = one();
    if (o && o.id === r.id) return [{ r: o.id, i: S.one.i, k: 'c' }];
    return [];
  }

  /** Exported multi-point query: returns selected `{ r, i, k: 'c' }[]` on active strip road (or fallback road). */
  function selectedPoints() {
    if (V && V.r) return selPts(V.r);
    const seen = new Set(), out = [];
    for (const q of S.psel) {
      if (q.k !== 'c') continue;
      const r = byId(q.r);
      if (r && q.i >= 0 && q.i < r.pts.length) {
        const k = OPS.key(q);
        if (!seen.has(k)) { seen.add(k); out.push({ r: r.id, i: q.i, k: 'c' }); }
      }
    }
    if (out.length) return out;
    const o = one();
    return o ? [{ r: o.id, i: S.one.i, k: 'c' }] : [];
  }

  /** Exported single-point query across any road (null when 0 or 2+ points are selected). */
  function selected() {
    const pts = selectedPoints();
    if (pts.length !== 1) return null;
    const r = byId(pts[0].r);
    return r ? { r, i: pts[0].i } : null;
  }

  function setCursor(cur, target = lastTarget) {
    C.cursor?.(cur);
    if (target && target.style) target.style.cursor = cur;
  }

  /** Syncs S.psel and S.one cleanly for a list of point indices on road `r`. */
  function applySelection(r, indices, notify = true) {
    const uniq = [...new Set(indices.filter((i) => Number.isInteger(i) && i >= 0 && i < r.pts.length))].sort((a, b) => a - b);
    S.psel = uniq.map((i) => ({ r: r.id, i, k: 'c' }));
    if (!uniq.length) {
      S.one = null;
      zoom.k = '';
    } else if (uniq.length === 1) {
      const i = uniq[0];
      const keepZ0 = S.one && S.one.id === r.id && S.one.i === i && S.one.n === r.pts.length && !S.one.multi;
      S.one = { id: r.id, i, n: r.pts.length, z0: keepZ0 ? S.one.z0 : r.pts[i][2] };
      zoom.k = OPS.key(S.psel[0]);
    } else {
      const avgZ = r4(uniq.reduce((a, i) => a + r.pts[i][2], 0) / uniq.length);
      const sig = uniq.join(',');
      const keepZ0 = S.one && S.one.id === r.id && S.one.n === r.pts.length && S.one.sig === sig;
      S.one = { id: r.id, i: uniq[0], n: r.pts.length, z0: keepZ0 ? S.one.z0 : avgZ, multi: uniq.length, sig };
      zoom.k = `${r.id}:${sig}`;
    }
    if (notify) C.oneChanged();
    return S.psel;
  }

  /* ---- one point alone, or batch, with height typed ---- */
  function pick(r, i, notify = true) {
    S.one = { id: r.id, i, n: r.pts.length, z0: r.pts[i][2] };
    hov = null;
    if (notify) C.oneChanged();
  }

  function selectPoint(rOrId, i) {
    const r = typeof rOrId === 'object' && rOrId ? rOrId : byId(rOrId);
    if (!r || !Number.isInteger(i) || i < 0 || i >= r.pts.length) return null;
    const g = geo(r);
    if (zoom.id !== r.id) { zoom.id = r.id; zoom.z = 1; zoom.a = 0; }
    setZoom(g.L, zoom.z, zoom.a);
    const s = g.S[i * SUB], l = g.L / zoom.z;
    if (s < zoom.a || s > zoom.a + l) setZoom(g.L, zoom.z, s - l / 2);
    applySelection(r, [i], true);
    hov = null;
    hovPart = null;
    hovIdx = -1;
    return { r, i };
  }

  function clearPoint() {
    S.one = null;
    S.psel = [];
    zoom.k = '';
    hovPart = null;
    hovIdx = -1;
    C.oneChanged();
  }

  /** Water levels follow moved points: river falls adopt the new heights. */
  function syncWater(pts) {
    const list = pts && pts.length ? pts : (S.one ? [{ r: S.one.id, i: S.one.i, k: 'c' }] : []);
    if (!list.length) return;
    const keys = new Set(list.map((q) => OPS.key(q)));
    const ids = new Set(list.map((q) => q.r));
    for (const g of OPS.welds()) {
      if (g.some((q) => keys.has(OPS.key(q)))) for (const q of g) ids.add(q.r);
    }
    for (const id of ids) {
      const r = byId(id);
      if (!r || !isWet(r)) continue;
      r.hz = true;
      for (const f of r.feats) if (isFall(f)) f.h = Math.max(0.5, r4(at(r, f.a).z - at(r, f.b).z));
    }
  }

  function oneTo(z) {
    if (!Number.isFinite(z)) return;
    const pts = selectedPoints();
    if (!pts.length) return;
    const r = byId(pts[0].r);
    if (!r) return;
    const targetZ = clamp(z, -500, 1000);
    if (pts.length === 1) {
      OPS.moveBy(OPS.grab(pts, 0, 0, false), 0, 0, targetZ - r.pts[pts[0].i][2]);
    } else {
      const avgZ = pts.reduce((a, q) => a + r.pts[q.i][2], 0) / pts.length;
      const z0s = pts.map((q) => r.pts[q.i][2]);
      const dz = clamp(targetZ - avgZ, -500 - Math.min(...z0s), 1000 - Math.max(...z0s));
      OPS.moveBy(OPS.grab(pts, 0, 0, false), 0, 0, dz);
    }
    syncWater(pts);
  }

  /** Anchor point for 2D transform arrows: exact point for 1 pt, or centroid of selected points for 2+. */
  function arrowAnchor(v, r, g, pts) {
    if (!pts.length) return null;
    if (pts.length === 1) {
      const px = v.X(g.S[pts[0].i * SUB]), py = v.Y(r.pts[pts[0].i][2]);
      return px >= PL - 4 && px <= v.w - PR + 4 ? { x: px, y: py, multi: false } : null;
    }
    let sx = 0, sy = 0, vx = 0, vy = 0, vn = 0;
    for (const q of pts) {
      const px = v.X(g.S[q.i * SUB]), py = v.Y(r.pts[q.i][2]);
      sx += px; sy += py;
      if (px >= PL - 4 && px <= v.w - PR + 4) { vx += px; vy += py; vn++; }
    }
    const ax = sx / pts.length, ay = sy / pts.length;
    if (ax >= PL - 4 && ax <= v.w - PR + 4) return { x: ax, y: ay, multi: true };
    if (vn > 0) return { x: vx / vn, y: vy / vn, multi: true };
    return null;
  }

  /** Clamped 2D arrow geometry around (px, py) inside the strip bounds. */
  function arrowGeom(v, px, py) {
    const minY = Math.min(PT - 6, 34), maxY = v.h - 15;
    const minX = 16, maxX = v.w - 4;
    const upTip = Math.max(minY, py - ARM);
    const dnTip = Math.min(maxY, py + ARM);
    const ltTip = Math.max(minX, px - ARM);
    const rtTip = Math.min(maxX, px + ARM);
    const minLen = GAP + 4;
    return {
      up: py - upTip >= minLen ? { y0: py - GAP, y1: upTip } : null,
      dn: dnTip - py >= minLen ? { y0: py + GAP, y1: dnTip } : null,
      lt: px - ltTip >= minLen ? { x0: px - GAP, x1: ltTip } : null,
      rt: rtTip - px >= minLen ? { x0: px + GAP, x1: rtTip } : null,
    };
  }

  /** Hit-tests transform arrows first, then centroid/dot, then any road control point. */
  function hitTest(x, y) {
    if (!V) return null;
    const r = V.r, g = geo(r), pts = selPts(r);
    const anc = arrowAnchor(V, r, g, pts);
    if (anc) {
      const { x: px, y: py, multi } = anc;
      const ag = arrowGeom(V, px, py);
      const dc = Math.hypot(x - px, y - py);
      const dz = Math.min(
        ag.up ? distSeg(x, y, px, ag.up.y0, px, ag.up.y1) : 1e9,
        ag.dn ? distSeg(x, y, px, ag.dn.y0, px, ag.dn.y1) : 1e9
      );
      const dh = Math.min(
        ag.lt ? distSeg(x, y, ag.lt.x0, py, ag.lt.x1, py) : 1e9,
        ag.rt ? distSeg(x, y, ag.rt.x0, py, ag.rt.x1, py) : 1e9
      );
      if (dc > 6 && (dz <= 10 || dh <= 10)) {
        return dz <= dh ? { kind: 'z', i: pts[0].i } : { kind: 'slide', i: pts[0].i };
      }
      if (!multi && dc <= 10) return { kind: 'pt', i: pts[0].i };
      if (multi && dc <= 10) return { kind: 'pivot', i: pts[0].i };
    }
    let bestI = -1, bestD = 15;
    for (let i = 0; i < r.pts.length; i++) {
      const sx = g.S[i * SUB];
      if (sx < V.s0 - V.sl * 0.05 || sx > V.s0 + V.sl * 1.05) continue;
      const px = V.X(sx), py = V.Y(r.pts[i][2]);
      const d = Math.hypot(x - px, y - py);
      if (d < bestD) { bestD = d; bestI = i; }
    }
    return bestI >= 0 ? { kind: 'pt', i: bestI } : null;
  }

  /** Safe tangential slide bounds [minDs, maxDs] for 1 or N selected points so none cross unselected neighbors. */
  function slideBoundsMulti(r, g, pts) {
    const n = r.pts.length, selSet = new Set(pts.map((q) => q.i));
    let minDs = -Infinity, maxDs = Infinity;
    let maxSpanPrev = 0, maxSpanNext = 0;
    for (const q of pts) {
      const i = q.i, p0 = r.pts[i], s0 = g.S[i * SUB];
      const hasPrev = r.closed ? n > 2 : i > 0;
      const hasNext = r.closed ? n > 2 : i < n - 1;
      if (hasPrev) {
        const ip = i > 0 ? i - 1 : n - 1;
        const sPrev = i > 0 ? s0 - g.S[ip * SUB] : g.L - g.S[ip * SUB];
        const cPrev = Math.hypot(p0[0] - r.pts[ip][0], p0[1] - r.pts[ip][1]);
        const dPrev = Math.min(sPrev, cPrev);
        maxSpanPrev = Math.max(maxSpanPrev, dPrev);
        if (!selSet.has(ip)) {
          const mPrev = Math.min(1.5, dPrev * 0.25);
          minDs = Math.max(minDs, -Math.max(0, dPrev - mPrev));
        }
      }
      if (hasNext) {
        const inx = (i + 1) % n;
        const sNext = i < n - 1 ? g.S[inx * SUB] - s0 : g.L - s0;
        const cNext = Math.hypot(r.pts[inx][0] - p0[0], r.pts[inx][1] - p0[1]);
        const dNext = Math.min(sNext, cNext);
        maxSpanNext = Math.max(maxSpanNext, dNext);
        if (!selSet.has(inx)) {
          const mNext = Math.min(1.5, dNext * 0.25);
          maxDs = Math.min(maxDs, Math.max(0, dNext - mNext));
        }
      }
    }
    if (!Number.isFinite(minDs)) minDs = -Math.max(maxSpanNext * 2, g.L * 0.25, 40);
    if (!Number.isFinite(maxDs)) maxDs = Math.max(maxSpanPrev * 2, g.L * 0.25, 40);
    return [minDs, maxDs];
  }

  /** What the strip shows now. While something is pulled the scale of the heights stays. */
  function look(w, h) {
    const r = C.road();
    if (!r || w < 80 || h < 60) { V = null; return null; }
    const g = geo(r);
    if (zoom.id !== r.id) { zoom.id = r.id; zoom.z = 1; zoom.a = 0; if (S.one && S.one.id !== r.id) S.one = null; }
    if (!act) setZoom(g.L, zoom.z, zoom.a);
    // Single or multi-point selection chosen on the map comes into sight here too.
    const pts = selPts(r);
    const k = pts.length === 1 ? OPS.key(pts[0]) : pts.length > 1 ? `${r.id}:${pts.map((q) => q.i).join(',')}` : '';
    if (k !== zoom.k) {
      zoom.k = k;
      if (pts.length && !act) {
        const sAvg = pts.reduce((a, q) => a + g.S[q.i * SUB], 0) / pts.length;
        const l = g.L / zoom.z;
        if (sAvg < zoom.a || sAvg > zoom.a + l) setZoom(g.L, zoom.z, sAvg - l / 2);
        if (pts.length === 1 && (!S.one || S.one.id !== r.id || S.one.i !== pts[0].i || S.one.n !== r.pts.length)) {
          pick(r, pts[0].i, true);
        }
      }
    }
    const s0 = zoom.a, sl = g.L / zoom.z;
    let a = Infinity, b = -Infinity;
    for (let i = 0; i < g.N; i++) if (g.S[Math.min(i + 1, g.N - 1)] >= s0 && g.S[Math.max(i - 1, 0)] <= s0 + sl) { a = Math.min(a, g.Z[i]); b = Math.max(b, g.Z[i]); }
    const least = Math.max(12 / Math.sqrt(zoom.z), 4);
    if (b - a < least) { const m = (a + b) / 2; a = m - least / 2; b = m + least / 2; }
    else { const pad = (b - a) * 0.14; a -= pad; b += pad; }
    if (act) { a = act.a; b = act.b; }
    const ww = w - PL - PR, hh = h - PT - PB;
    V = { r, L: g.L, s0, sl, a, b, w, h, ww, hh, X: (s) => PL + ((s - s0) / sl) * ww, Y: (z) => PT + (hh * (b - z)) / (b - a), s: (x) => clamp(s0 + ((x - PL) / ww) * sl, 0, g.L), k: (b - a) / hh };
    return V;
  }

  /** Draws one arrow arm with obsidian halo for razor-sharp contrast over any curve/grid. */
  function drawArrowArm(c, x0, y0, x1, y1, col, active) {
    const dx = x1 - x0, dy = y1 - y0, len = Math.hypot(dx, dy);
    if (len < 3) return;
    const ux = dx / len, uy = dy / len;
    const head = Math.min(active ? HEAD + 1 : HEAD, Math.max(5, len * 0.72));
    const hw = active ? HW + 0.7 : HW;
    const bx = x1 - ux * head, by = y1 - uy * head;
    const nx = -uy * hw, ny = ux * hw;

    c.save();
    c.lineCap = 'round';
    c.lineJoin = 'round';

    // Dark obsidian halo under shaft + head
    if (len > head + 1) {
      c.strokeStyle = 'rgba(13,14,16,0.92)';
      c.lineWidth = active ? 6 : 5;
      c.beginPath(); c.moveTo(x0, y0); c.lineTo(bx, by); c.stroke();
    }
    c.beginPath();
    c.moveTo(x1, y1);
    c.lineTo(bx + nx, by + ny);
    c.lineTo(bx - nx, by - ny);
    c.closePath();
    c.strokeStyle = 'rgba(13,14,16,0.92)';
    c.lineWidth = 3;
    c.stroke();

    // Bright shaft + arrowhead with subtle glow when hovered/dragged
    if (active) { c.shadowColor = col; c.shadowBlur = 8; }
    if (len > head + 1) {
      c.strokeStyle = col;
      c.lineWidth = active ? 2.8 : 2.2;
      c.beginPath(); c.moveTo(x0, y0); c.lineTo(bx, by); c.stroke();
    }
    c.fillStyle = col;
    c.beginPath();
    c.moveTo(x1, y1);
    c.lineTo(bx + nx, by + ny);
    c.lineTo(bx - nx, by - ny);
    c.closePath();
    c.fill();
    c.restore();
  }

  function drawReadoutPill(c, v, px, py, text, accent) {
    c.save();
    c.font = `600 11.5px ${FONT}`;
    const tw = c.measureText(text).width;
    const pw = Math.ceil(tw + 16), ph = 22;
    let rx = px + 38, ry = py - ph / 2;
    if (act && act.way === 'slide') {
      rx = px - pw / 2;
      ry = py - ARM - ph - 6;
      if (ry < 34) ry = py + ARM + 6;
    } else if (rx + pw > v.w - PR - 4) {
      rx = px - 38 - pw;
    }
    rx = clamp(rx, PL + 4, v.w - PR - pw - 4);
    ry = clamp(ry, 34, v.h - PB - ph - 4);

    c.shadowColor = 'rgba(0,0,0,0.55)';
    c.shadowBlur = 10;
    c.shadowOffsetY = 3;
    rrect(c, rx, ry, pw, ph, 6);
    c.fillStyle = 'rgba(17,18,20,0.95)';
    c.fill();
    c.shadowBlur = 0;
    c.shadowOffsetY = 0;
    c.strokeStyle = accent;
    c.lineWidth = 1.2;
    c.stroke();

    c.fillStyle = '#f1f2f4';
    c.textAlign = 'center';
    c.textBaseline = 'middle';
    c.fillText(text, rx + pw / 2, ry + ph / 2 + 0.5);
    c.restore();
  }

  /** Draws a crisp amber-gold diamond + crosshair pivot marker for 2+ selected points. */
  function drawMultiPivot(c, px, py, active) {
    const r = active ? 7.2 : 6.4;
    c.save();
    if (active) { c.shadowColor = 'rgba(255,183,3,0.65)'; c.shadowBlur = 8; }
    // Obsidian outer diamond halo
    c.beginPath();
    c.moveTo(px, py - r - 2.2); c.lineTo(px + r + 2.2, py); c.lineTo(px, py + r + 2.2); c.lineTo(px - r - 2.2, py);
    c.closePath();
    c.fillStyle = 'rgba(13,14,16,0.95)';
    c.fill();
    // Vivid amber-gold diamond with crisp white ring
    c.beginPath();
    c.moveTo(px, py - r); c.lineTo(px + r, py); c.lineTo(px, py + r); c.lineTo(px - r, py);
    c.closePath();
    c.fillStyle = active ? COL_SEL_HOV : COL_SEL;
    c.fill();
    c.strokeStyle = '#ffffff';
    c.lineWidth = 1.6;
    c.stroke();
    // Fine obsidian crosshair inside diamond
    c.shadowBlur = 0;
    c.strokeStyle = '#0d0e10';
    c.lineWidth = 1.3;
    c.beginPath();
    c.moveTo(px - 2.8, py); c.lineTo(px + 2.8, py);
    c.moveTo(px, py - 2.8); c.lineTo(px, py + 2.8);
    c.stroke();
    c.restore();
  }

  function paint(c, w, h) {
    const t = C.t(), v = look(w, h);
    c.fillStyle = '#111214'; c.fillRect(0, 0, w, h);
    if (!v) {
      if (C.road()) return;
      c.fillStyle = '#868994'; c.font = `12.5px ${FONT}`; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillText(t.profileEmpty, w / 2, h / 2);
      return;
    }
    const { r, X, Y, ww, hh, s0, sl } = v, g = geo(r), fl = h - PB, end = s0 + sl, big = zoom.z > 1.001;
    const pts = selPts(r), selSet = new Set(pts.map((q) => q.i));
    c.font = `11px ${FONT}`; c.textBaseline = 'middle';
    const zs = [0.5, 1, 2, 5, 10, 20, 50].find((q) => (q / (v.b - v.a)) * hh >= 20) || 100;
    for (let z = Math.ceil(v.a / zs) * zs; z <= v.b; z += zs) {
      c.strokeStyle = '#1f2126'; c.lineWidth = 1; c.beginPath(); c.moveTo(PL, Y(z)); c.lineTo(w - PR, Y(z)); c.stroke();
      c.fillStyle = '#868994'; c.textAlign = 'right'; c.fillText(`${r4(z) || 0} ${t.unitM}`, PL - 6, Y(z));
    }
    const ds = [5, 10, 20, 50, 100, 200, 500, 1000].find((q) => (q / sl) * ww >= 60) || 2000;
    c.textAlign = 'center'; c.fillStyle = '#868994';
    for (let s = Math.ceil(s0 / ds) * ds; s <= end + 0.01; s += ds) c.fillText(C.m0(s), X(s), h - 9);

    c.save(); c.beginPath(); c.rect(PL - (s0 > 0 ? 0 : 8), 0, ww + (s0 > 0 ? 0 : 8) + (end < g.L - 0.01 ? 0 : 8), h); c.clip();
    // Only the samples that are in the picture.
    let i0 = 0, i1 = g.N - 1;
    while (i0 < g.N - 1 && g.S[i0 + 1] < s0) i0++;
    while (i1 > 0 && g.S[i1 - 1] > end) i1--;
    c.beginPath(); c.moveTo(X(g.S[i0]), fl);
    for (let i = i0; i <= i1; i++) c.lineTo(X(g.S[i]), Y(g.Z[i]));
    c.lineTo(X(g.S[i1]), fl); c.fillStyle = C.roadColor(r) + '70'; c.fill();
    const sel = C.sel();
    for (const f of r.feats) {
      if (f.t === 'verge' || f.t === 'fence') continue;
      const col = FEAT[f.t].c;
      for (const [A, B] of f.b < f.a ? [[f.a, g.L], [0, f.b]] : [[f.a, f.b]]) {
        c.beginPath(); c.moveTo(X(A), fl);
        for (let i = 0; i <= 20; i++) { const s = A + ((B - A) * i) / 20; c.lineTo(X(s), Y(at(r, Math.min(s, g.L - 0.001)).z)); }
        c.lineTo(X(B), fl);
        c.fillStyle = f.t === 'gap' ? '#0d0e10' : col + (sel && sel.f === f ? 'dd' : '88'); c.fill();
        if (f.t === 'gap') { c.strokeStyle = col; c.lineWidth = 1; c.stroke(); }
      }
    }
    // Highlight contiguous spans under the profile curve for multi-point selection (no vertical bar lines)
    if (pts.length >= 2) {
      const runs = [];
      for (const q of pts) {
        const last = runs[runs.length - 1];
        if (last && q.i === last[1] + 1) last[1] = q.i;
        else runs.push([q.i, q.i]);
      }
      for (const [aIdx, bIdx] of runs) {
        if (bIdx <= aIdx) continue;
        const jA = aIdx * SUB, jB = bIdx * SUB;
        c.beginPath();
        c.moveTo(X(g.S[jA]), fl);
        for (let j = jA; j <= jB; j++) c.lineTo(X(g.S[j]), Y(g.Z[j]));
        c.lineTo(X(g.S[jB]), fl);
        c.closePath();
        c.fillStyle = 'rgba(255,183,3,0.14)';
        c.fill();
      }
    }
    // Show soft-falloff band when Shift-soft Z drag is active, or multi-point edit mode with zsoft > 0.
    if (act && act.softActive && O.zsoft > 0 && act.pts) {
      c.fillStyle = 'rgba(77,166,255,0.12)';
      for (const q of act.pts) {
        const s = g.S[q.i * SUB];
        c.fillRect(X(s - O.zsoft), PT - 4, ((O.zsoft * 2) / sl) * ww, fl - PT + 4);
      }
    } else if (S.ed && O.zsoft > 0 && !oneOn && !pts.length) {
      c.fillStyle = 'rgba(255,255,255,0.12)';
      for (const q of chosen(r)) { const s = g.S[q.i * SUB]; c.fillRect(X(s - O.zsoft), PT - 4, ((O.zsoft * 2) / sl) * ww, fl - PT + 4); }
    }
    c.beginPath(); for (let i = i0; i <= i1; i++) c.lineTo(X(g.S[i]), Y(g.Z[i]));
    c.strokeStyle = '#f1f2f4'; c.lineWidth = 1.6; c.stroke();

    // Vivid amber-gold curve highlight along contiguous selected runs
    if (pts.length >= 2) {
      c.save();
      c.strokeStyle = COL_SEL;
      c.lineWidth = 2.8;
      c.shadowColor = 'rgba(255,183,3,0.5)';
      c.shadowBlur = 6;
      for (let idx = 0; idx < pts.length - 1; idx++) {
        if (pts[idx + 1].i !== pts[idx].i + 1) continue;
        const jA = pts[idx].i * SUB, jB = pts[idx + 1].i * SUB;
        c.beginPath();
        for (let j = jA; j <= jB; j++) {
          const cx = X(g.S[j]), cy = Y(g.Z[j]);
          if (j === jA) c.moveTo(cx, cy); else c.lineTo(cx, cy);
        }
        c.stroke();
      }
      c.restore();
    }

    for (const i of attached(r)) {
      const y = Y(at(r, i.s).z), x = X(i.s);
      if (x < -20 || x > w + 20) continue;
      if (i.t === 'kick') {
        const a = Math.max((i.size / sl) * ww, 6), b = Math.max(i.h / v.k, 6);
        c.fillStyle = '#ffd34d'; c.beginPath(); c.moveTo(x - a / 2, y); c.lineTo(x + a / 2, y); c.lineTo(x + a / 2, y - b); c.fill();
      } else { c.save(); c.translate(x, y - 9); c.scale(11, 11); C.glyph(c, i.t, i); c.restore(); }
    }
    const n = Math.max(1, Math.ceil(8 / ((ww * zoom.z) / r.pts.length)));
    r.pts.forEach((p, i) => {
      if (i % n && i !== hovIdx && !selSet.has(i)) return;
      const x = X(g.S[i * SUB]);
      if (x < 0 || x > w) return;
      const y = Y(p[2]);
      if (hovPart === 'pt' && hovIdx === i && !selSet.has(i)) {
        c.beginPath(); c.arc(x, y, 5.2, 0, TAU); c.fillStyle = 'rgba(13,14,16,0.9)'; c.fill();
        c.beginPath(); c.arc(x, y, 4.2, 0, TAU); c.fillStyle = COL_SEL_HOV; c.fill();
        c.strokeStyle = '#ffffff'; c.lineWidth = 1.4; c.stroke();
      } else if (!selSet.has(i)) {
        c.fillStyle = '#f1f2f4';
        c.beginPath(); c.arc(x, y, 2.7, 0, TAU); c.fill();
      }
    });

    if (act && act.line) {
      const [a, za, b, zb] = act.line;
      c.strokeStyle = '#ffd34d'; c.lineWidth = 2.5; c.beginPath(); c.moveTo(X(a), Y(za)); c.lineTo(X(b), Y(zb)); c.stroke();
      for (const [s, z] of [[a, za], [b, zb]]) { c.beginPath(); c.arc(X(s), Y(z), 5, 0, TAU); c.fillStyle = '#ffd34d'; c.fill(); }
    }

    // Selected multi-point dots in vivid amber-gold with crisp white ring & dark halo (no vertical stems/crosshair)
    if (pts.length >= 2) {
      c.save();
      for (const q of pts) {
        const px = X(g.S[q.i * SUB]), py = Y(r.pts[q.i][2]);
        if (px < -10 || px > w + 10) continue;
        const isHov = hovPart === 'pt' && hovIdx === q.i;
        c.shadowColor = 'rgba(255,183,3,0.55)'; c.shadowBlur = 6;
        c.beginPath(); c.arc(px, py, 7.0, 0, TAU); c.fillStyle = 'rgba(13,14,16,0.94)'; c.fill();
        c.beginPath(); c.arc(px, py, 5.2, 0, TAU); c.fillStyle = isHov ? COL_SEL_HOV : COL_SEL; c.fill();
        c.shadowBlur = 0;
        c.strokeStyle = '#ffffff'; c.lineWidth = 1.8; c.stroke();
      }
      c.restore();
    }
    c.restore();

    // Draw crisp white dashed marquee box during drag selection
    if (act && act.way === 'marquee' && act.mv) {
      const bx = Math.min(act.x0, act.x1), by = Math.min(act.y0, act.y1);
      const bw = Math.abs(act.x1 - act.x0), bh = Math.abs(act.y1 - act.y0);
      c.save();
      c.fillStyle = 'rgba(255,255,255,0.12)';
      c.fillRect(bx, by, bw, bh);
      c.strokeStyle = '#ffffff';
      c.lineWidth = 1.3;
      c.setLineDash([5, 4]);
      c.strokeRect(bx + 0.5, by + 0.5, Math.max(0, bw - 1), Math.max(0, bh - 1));
      c.setLineDash([]);
      c.restore();
    }

    // Draw crisp interactive 2D transform arrows + anchor marker outside tight clip so edge arrowheads never clip
    const anc = arrowAnchor(v, r, g, pts);
    if (anc && !(act && (act.way === 'marquee' || act.way === 'sweep'))) {
      const { x: px, y: py, multi } = anc;
      const ag = arrowGeom(v, px, py);
      const zAct = (act && act.way === 'z') || (!act && hovPart === 'z');
      const hAct = (act && act.way === 'slide') || (!act && hovPart === 'slide');
      const colZ = zAct ? COL_Z_HOV : COL_Z;
      const colH = hAct ? COL_H_HOV : COL_H;

      // Horizontal Sideways Arrows (Red/Coral)
      if (ag.lt) drawArrowArm(c, ag.lt.x0, py, ag.lt.x1, py, colH, hAct);
      if (ag.rt) drawArrowArm(c, ag.rt.x0, py, ag.rt.x1, py, colH, hAct);
      // Vertical Z Arrows (Blue)
      if (ag.up) drawArrowArm(c, px, ag.up.y0, px, ag.up.y1, colZ, zAct);
      if (ag.dn) drawArrowArm(c, px, ag.dn.y0, px, ag.dn.y1, colZ, zAct);

      // Anchor handle on top of arrow stems
      if (multi) {
        drawMultiPivot(c, px, py, zAct || hAct || hovPart === 'pivot');
      } else {
        const ptHov = !act && hovPart === 'pt' && hovIdx === pts[0].i;
        c.save();
        c.shadowColor = 'rgba(255,183,3,0.6)'; c.shadowBlur = 7;
        c.beginPath(); c.arc(px, py, 8.0, 0, TAU); c.fillStyle = 'rgba(13,14,16,0.95)'; c.fill();
        c.beginPath(); c.arc(px, py, 5.8, 0, TAU); c.fillStyle = ptHov ? COL_SEL_HOV : COL_SEL; c.fill();
        c.shadowBlur = 0;
        c.strokeStyle = '#ffffff'; c.lineWidth = 2; c.stroke();
        c.restore();
      }

      // Floating obsidian delta readout pill during drag
      if (act && act.mv && (act.way === 'z' || act.way === 'slide')) {
        const u = t.unitM || 'm';
        const cnt = act.pts.length;
        const cntLbl = t.stripPtsCount ? t.stripPtsCount(cnt) : `${cnt} pts`;
        if (act.way === 'z') {
          const dVal = Math.round((act.dz || 0) * 10) / 10;
          const dTxt = (dVal >= 0 ? '+' : '') + dVal.toFixed(1);
          const softTag = act.softActive ? ` · ~${O.zsoft}${u}` : '';
          if (cnt === 1) {
            const curZ = r.pts[act.pts[0].i][2];
            const zTxt = (Math.round(curZ * 10) / 10).toFixed(1);
            drawReadoutPill(c, v, px, py, `Z ${zTxt} ${u} (Δ ${dTxt})${softTag}`, COL_Z);
          } else {
            drawReadoutPill(c, v, px, py, `${cntLbl} · ΔZ ${dTxt} ${u}${softTag}`, COL_Z);
          }
        } else {
          const dVal = Math.round((act.ds || 0) * 10) / 10;
          const dTxt = (dVal >= 0 ? '+' : '') + dVal.toFixed(1);
          const txt = cnt === 1 ? `↔ ${dTxt} ${u}` : `${cntLbl} · ↔ ${dTxt} ${u}`;
          drawReadoutPill(c, v, px, py, txt, COL_H);
        }
      }
    }

    if (big) { c.fillStyle = '#1f2126'; c.fillRect(PL, h - 3, ww, 3); c.fillStyle = '#ffffff'; c.fillRect(PL + (ww * s0) / g.L, h - 3, Math.max(ww / zoom.z, 12), 3); }

    let hi = -Infinity, lo = Infinity;
    for (const z of g.Z) { hi = Math.max(hi, z); lo = Math.min(lo, z); }
    const hideHeader = !!(one() || pts.length);
    c.textAlign = 'left'; c.fillStyle = '#f1f2f4'; c.font = `600 12px ${FONT}`;
    if (!hideHeader) c.fillText(big ? t.profileZoomed(r.name, C.m0(s0), C.m0(end)) : t.profileHeader(r.name, C.m1(hi), C.m1(lo)), PL, 13);
    if (hov != null) {
      const q = at(r, Math.min(hov, g.L - 0.001)), A = at(r, Math.max(0, hov - 5)), B = at(r, Math.min(g.L - 0.001, hov + 5));
      c.fillStyle = '#ffffff'; c.font = `11.5px ${FONT}`;
      if (!hideHeader) c.fillText(t.profileHover(C.m0(hov), C.m1(q.z), Math.round(((B.z - A.z) / Math.max(B.s - A.s, 1)) * 100)), PL, 30);
    }
  }

  /* ---- mouse ---- */
  /** Alt+drag: every point passed comes onto one straight line. Jumps and falls stop it. */
  function lineUp(x, y, flat) {
    const a = act, r = V.r, L = geo(r).L, s = a.S, s0 = s[a.i], dir = V.s(x) >= s0 ? 1 : -1;
    let s1 = V.s(x), stop = false;
    const reach = s1;
    for (const f of r.feats) {
      if (f.t !== 'gap' && f.t !== 'drop' && !isFall(f)) continue;
      for (const [p, q] of f.b < f.a ? [[f.a, L], [0, f.b]] : [[f.a, f.b]]) {
        const [w, o] = dir > 0 ? [p, q] : [q, p];
        if ((o - s0) * dir > 0.3 && (s1 - w) * dir > -0.3) { s1 = (w - s0) * dir > 0 ? w - dir * 0.31 : s0; stop = true; }
      }
    }
    const dy = y - a.y, z1 = flat || Math.abs(dy) < 7 ? a.z : a.z - dy * V.k;
    if (a.lm) { OPS.moveBy(a.lm, 0, 0, 0); a.lm = null; }
    const len = reach - s0 || 1, zAt = (v) => a.z + ((z1 - a.z) * (v - s0)) / len;
    const t = s.map((v, i) => i).filter((i) => i !== a.i && (s[i] - s0) * dir > 0 && (s1 - s[i]) * dir >= -0.01).map((i) => ({ r: r.id, i, k: 'c' }));
    a.line = [s0, a.z, s1, zAt(s1)];
    if (t.length) { const p = t.map((q) => [OPS.pp(q), r4(zAt(s[q.i]))]); a.lm = OPS.grab(t, 0, 0, false); OPS.liftTo(a.lm, p); }
    const slope = Math.round(((z1 - a.z) / Math.abs(len)) * 1000) / 10;
    C.tell(t.length ? 'opLined' : 'opLineUp', t.length, slope, stop);
  }

  function makeTransformAct(r, pts, e, way) {
    const g = geo(r);
    const z0s = pts.map((q) => r.pts[q.i][2]);
    const tangents = pts.map((q) => {
      const j0 = q.i * SUB;
      const tl = Math.hypot(g.TX[j0], g.TY[j0]) || 1;
      const p = r.pts[q.i];
      return { x: p[0], y: p[1], tx: g.TX[j0] / tl, ty: g.TY[j0] / tl };
    });
    const [minDs, maxDs] = slideBoundsMulti(r, g, pts);
    const msOne = OPS.grab(pts, 0, 0, false);
    const msSoft = O.zsoft > 0 ? OPS.grab(pts, O.zsoft, O.esoft, false) : null;
    return {
      x: e.offsetX, y: e.offsetY, pts, z0s, tangents,
      minDz: -500 - Math.min(...z0s), maxDz: 1000 - Math.max(...z0s), dz: 0,
      sl: V.sl, minDs, maxDs, ds: 0,
      msOne, msSoft, usedSoft: false, softActive: false,
      way, mv: false, line: null, lm: null, a: V.a, b: V.b,
    };
  }

  /** Computes all control point indices captured by the marquee box [x0,y0]..[x1,y1]. */
  function marqueeIndices(r, bx0, by0, bx1, by1) {
    const g = geo(r), hit = [], inX = [];
    let minY = Infinity, maxY = -Infinity;
    for (let i = 0; i < r.pts.length; i++) {
      const px = V.X(g.S[i * SUB]), py = V.Y(r.pts[i][2]);
      if (px >= bx0 && px <= bx1) {
        inX.push(i);
        if (py < minY) minY = py;
        if (py > maxY) maxY = py;
        if (py >= by0 && py <= by1) hit.push(i);
      }
    }
    // Effortless horizontal sweep across the curve: if the box overlaps the curve's Y span (within 18px), capture all in X range.
    if (inX.length && bx1 - bx0 >= 8 && by1 >= minY - 18 && by0 <= maxY + 18) return inX;
    return hit;
  }

  function down(e) {
    lastTarget = e.target || lastTarget;
    if (!V || act || byId(V.r.id) !== V.r) return false;
    if (e.button !== 0 || C.space()) {
      pan = { x: e.offsetX, a: zoom.a };
      setCursor('grabbing', e.target);
      return true;
    }
    const r = V.r;
    // Alt+drag keeps straight-line leveling available without interfering with normal point clicks/drags.
    if (e.altKey) {
      const s = metres(r), m = V.s(e.offsetX);
      let b = 0;
      s.forEach((v, i) => { if (Math.abs(v - m) < Math.abs(s[b] - m)) b = i; });
      act = { x: e.offsetX, y: e.offsetY, i: b, z: r.pts[b][2], S: s, way: 'line', mv: false, line: null, lm: null, a: V.a, b: V.b };
      hov = null;
      setCursor('crosshair', e.target);
      return true;
    }

    const hit = hitTest(e.offsetX, e.offsetY);
    const curPts = selPts(r);
    const curIdx = curPts.map((q) => q.i);

    // 1. Clicking existing Z or Horizontal arrow handles transforms ALL selected points simultaneously
    if (hit && (hit.kind === 'z' || hit.kind === 'slide') && curPts.length) {
      hov = null;
      hovPart = hit.kind;
      act = makeTransformAct(r, curPts, e, hit.kind);
      setCursor(hit.kind === 'z' ? 'ns-resize' : 'ew-resize', e.target);
      return true;
    }

    // 2. Clicking multi-point centroid pivot handle keeps multi-selection and allows direct drag
    if (hit && hit.kind === 'pivot' && curPts.length >= 2) {
      hov = null;
      hovPart = 'pivot';
      act = makeTransformAct(r, curPts, e, '');
      setCursor('move', e.target);
      return true;
    }

    // 3. Ctrl/Cmd+Click on a control point toggles it in/out of selection
    if (hit && hit.kind === 'pt' && (e.ctrlKey || e.metaKey)) {
      const hasI = curIdx.includes(hit.i);
      const next = hasI ? curIdx.filter((j) => j !== hit.i) : [...curIdx, hit.i];
      applySelection(r, next, true);
      C.panel?.();
      hov = null;
      act = { way: 'toggle', x: e.offsetX, y: e.offsetY, mv: false, a: V.a, b: V.b };
      setCursor('pointer', e.target);
      return true;
    }

    // 4. Shift+Click / Shift+Drag starting on a control point: click toggles, drag sweeps brush along curve!
    if (hit && hit.kind === 'pt' && e.shiftKey) {
      const g = geo(r);
      const wasIn = curIdx.includes(hit.i);
      const base = [...curIdx];
      if (!wasIn) applySelection(r, [...base, hit.i], true);
      hov = null;
      act = {
        way: 'sweep', x: e.offsetX, y: e.offsetY, startI: hit.i, wasIn,
        lastS: g.S[hit.i * SUB], picked: new Set(wasIn ? base : [...base, hit.i]),
        mv: false, a: V.a, b: V.b,
      };
      setCursor('crosshair', e.target);
      return true;
    }

    // 5. Empty space: left drag draws marquee box (Shift/Ctrl = additive); short plain click clears selection
    if (!hit) {
      const additive = !!(e.shiftKey || e.ctrlKey || e.metaKey);
      hov = null;
      act = {
        way: 'marquee', x0: e.offsetX, y0: e.offsetY, x1: e.offsetX, y1: e.offsetY,
        mv: false, additive, base: curIdx, a: V.a, b: V.b,
      };
      setCursor('crosshair', e.target);
      return true;
    }

    // 6. Plain click on a control point: keep multi-selection if already inside it, else select this single point
    const i = hit.i;
    const inMulti = curPts.length >= 2 && curIdx.includes(i);
    const sameSingle = curPts.length === 1 && curPts[0].i === i;
    const activePts = inMulti ? curPts : applySelection(r, [i], true);
    hov = null;
    hovPart = 'pt';
    hovIdx = i;
    act = makeTransformAct(r, activePts, e, '');
    setCursor('pointer', e.target);
    if (!inMulti && !sameSingle) C.panel?.();
    return true;
  }

  function move(e) {
    lastTarget = e.target || lastTarget;
    if (!V) return;
    const x = e.offsetX, y = e.offsetY, a = act;
    if (pan) {
      setZoom(V.L, zoom.z, pan.a - ((x - pan.x) / V.ww) * V.sl);
      hov = null;
      setCursor('grabbing', e.target);
      return;
    }
    if (!a) {
      const hit = hitTest(x, y);
      hovPart = hit ? hit.kind : null;
      hovIdx = hit ? hit.i : -1;
      hov = hit && (hit.kind === 'z' || hit.kind === 'slide' || hit.kind === 'pivot') ? null : V.s(x);
      setCursor(
        hit?.kind === 'z' ? 'ns-resize'
          : hit?.kind === 'slide' ? 'ew-resize'
          : hit?.kind === 'pivot' ? 'move'
          : hit?.kind === 'pt' ? 'pointer'
          : 'default',
        e.target
      );
      return;
    }

    hov = null;
    if (a.way === 'toggle') return;

    if (a.way === 'marquee') {
      a.x1 = x; a.y1 = y;
      if (!a.mv && Math.hypot(x - a.x0, y - a.y0) < 4) return;
      a.mv = true;
      setCursor('crosshair', e.target);
      const bx0 = Math.min(a.x0, a.x1), bx1 = Math.max(a.x0, a.x1);
      const by0 = Math.min(a.y0, a.y1), by1 = Math.max(a.y0, a.y1);
      const hit = marqueeIndices(V.r, bx0, by0, bx1, by1);
      applySelection(V.r, a.additive ? [...a.base, ...hit] : hit, true);
      return;
    }

    if (a.way === 'sweep') {
      if (!a.mv && Math.hypot(x - a.x, y - a.y) < 4) return;
      a.mv = true;
      setCursor('crosshair', e.target);
      const r = V.r, g = geo(r), curS = V.s(x);
      const sLo = Math.min(a.lastS, curS), sHi = Math.max(a.lastS, curS);
      a.picked.add(a.startI);
      for (let i = 0; i < r.pts.length; i++) {
        const si = g.S[i * SUB];
        if ((si >= sLo - 0.01 && si <= sHi + 0.01) || Math.hypot(x - V.X(si), y - V.Y(r.pts[i][2])) <= 16) {
          a.picked.add(i);
        }
      }
      a.lastS = curS;
      applySelection(r, [...a.picked], true);
      return;
    }

    if (!a.way) {
      const dx = Math.abs(x - a.x), dy = Math.abs(y - a.y);
      if (dx < 6 && dy < 4) return;
      a.way = dx > dy ? 'slide' : 'z';
    }
    a.mv = true;

    if (a.way === 'line') {
      setCursor('crosshair', e.target);
      lineUp(x, y, e.shiftKey);
      return;
    }
    if (a.way === 'z') {
      setCursor('ns-resize', e.target);
      const rawDz = -(y - a.y) * V.k;
      const dz = clamp(Math.round(rawDz * 10) / 10, a.minDz, a.maxDz);
      a.dz = dz;
      const wantSoft = !!(e.shiftKey && a.msSoft);
      if (wantSoft !== a.usedSoft) {
        if (a.msSoft) OPS.moveBy(a.msSoft, 0, 0, 0);
        a.usedSoft = wantSoft;
      }
      a.softActive = wantSoft;
      OPS.moveBy(wantSoft ? a.msSoft : a.msOne, 0, 0, dz);
      syncWater(a.pts);
      C.oneChanged();
      return;
    }
    if (a.way === 'slide') {
      setCursor('ew-resize', e.target);
      const rawDs = ((x - a.x) / V.ww) * a.sl;
      const ds = clamp(Math.round(rawDs * 10) / 10, a.minDs, a.maxDs);
      a.ds = ds;
      const ts = a.tangents;
      if (ts.length === 1) {
        OPS.moveBy(a.msOne, r4(ts[0].tx * ds), r4(ts[0].ty * ds), 0);
      } else {
        // Slide every selected point simultaneously along its own local spline tangent
        const warpFn = (px, py) => {
          let best = ts[0], bd = Infinity;
          for (const t of ts) {
            const d = (px - t.x) * (px - t.x) + (py - t.y) * (py - t.y);
            if (d < bd) { bd = d; best = t; }
          }
          return [px + best.tx * ds, py + best.ty * ds];
        };
        OPS.warp(a.msOne, warpFn, 0);
      }
      syncWater(a.pts);
      C.oneChanged();
    }
  }

  function up() {
    const a = act;
    pan = null; act = null;
    if (!a) { setCursor('default'); return; }
    if (a.way === 'marquee') {
      if (!a.mv && !a.additive) clearPoint();
      else C.oneChanged();
      C.panel?.();
    } else if (a.way === 'sweep') {
      if (!a.mv && a.wasIn && V) {
        const cur = selPts(V.r).map((q) => q.i).filter((i) => i !== a.startI);
        applySelection(V.r, cur, true);
      } else {
        C.oneChanged();
      }
      C.panel?.();
    } else if (a.way === 'toggle') {
      // Already toggled & synced in down()
    } else if (a.mv) {
      const r = V && V.r;
      if (r && isWet(r)) r.hz = true;
      C.commit();
      C.panel?.();
    } else {
      C.panel?.();
    }
    setCursor(
      hovPart === 'z' ? 'ns-resize'
        : hovPart === 'slide' ? 'ew-resize'
        : hovPart === 'pivot' ? 'move'
        : hovPart === 'pt' ? 'pointer'
        : 'default'
    );
  }

  function wheel(e) {
    if (!V || act) return;
    const lines = e.deltaMode === 1 ? 33 : 1, dx = e.deltaX * lines, dy = clamp(e.deltaY * lines, -240, 240);
    if (e.shiftKey || Math.abs(dx) > Math.abs(dy)) setZoom(V.L, zoom.z, zoom.a + ((dx || dy) / V.ww) * V.sl);
    else { const u = clamp(e.offsetX - PL, 0, V.ww) / V.ww, s = zoom.a + (u * V.L) / zoom.z; setZoom(V.L, zoom.z * Math.exp(-dy * 0.0022), 0); setZoom(V.L, zoom.z, s - (u * V.L) / zoom.z); }
    hov = null;
  }

  return {
    paint, down, move, up, wheel, oneTo, one, selected, selectedPoints, selectPoint, clearPoint,
    leave: () => { if (!act) { hov = null; hovPart = null; hovIdx = -1; setCursor('default'); } },
    get hover() { return hov; }, get hoverPart() { return hovPart; },
    get busy() { return !!act; },
    get pulling() { return !!(act && act.mv && (act.way === 'z' || act.way === 'slide' || act.way === 'line')); },
    get view() { return V; }, get zoom() { return zoom; },
    get oneOn() { return oneOn; },
    setOne(on) {
      oneOn = !!on;
      if (!oneOn) { S.one = null; zoom.k = ''; }
      else if (!one() && V && S.psel.length === 1 && S.psel[0].r === V.r.id && S.psel[0].k === 'c') {
        pick(V.r, S.psel[0].i, false);
      }
      C.oneChanged();
    },
    drop() { S.one = null; S.psel = []; zoom.k = ''; hovPart = null; hovIdx = -1; C.oneChanged(); },
    /** Softens the chosen points, or all that the strip shows. */
    soften() { if (V) RTL.softZ(V.r, V.s0, V.s0 + V.sl); },
    step(five) { if (V) RTL.setStep(V.r, five); },
  };
}
