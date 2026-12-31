import { buffersToObj, generateBlueprintMd } from './blueprint.js';
import { LIQUIDS, MAP_MAX, MAP_MIN, ROCK_FORMS, ROCK_TONES, applyItemSpec, applyLiquid, cleanFeats, cleanPoints, cleanSize, normalizeDoc, toNum } from './docguard.js';
import { currentLang, setLang, t } from './i18n.js';
import { CLIENT_ICONS, toolIconHtml } from './icons.js';
import { buildPreset, localizeBuiltInDoc } from './presets.js';
import { SUB, buildGeo, idx, isSharp, lerpA, r4, wrapA, endDir } from './roadgeo.js';
import { isBall, createRoadOps, isFull, isSoft, isWet, lastPt, sameQ } from './roadops.js';
import { createJoints, segDist } from './joints.js';
import { WATER, createRoadTools, isFall, plazaPts, turnAt, turnPts, wrapDeg } from './roadtools.js';
import { createRoadExtra } from './roadextra.js';
import { createStrip } from './strip.js';
import { createMover } from './mover.js';
import { createLiquids, isPool, lowOf } from './liquids.js';
import { rock2, rock3 } from './rocks.js';
import { comboOf, createKeys } from './keys.js';
import { createSettings } from './settings.js';
import { createTabs } from './tabs.js';
import { hideTip, installTooltips } from './tooltips.js';

const $ = (id) => document.getElementById(id);
const TAU = Math.PI * 2;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const mod = (a, n) => ((a % n) + n) % n;
const ss = (x) => { x = clamp(x, 0, 1); return x * x * (3 - 2 * x); };
const hyp = Math.hypot;
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => '&#' + c.charCodeAt(0) + ';');

const m0 = (v) => Math.round(v).toLocaleString('en').replace(/,/g, ' ') + ' ' + t().unitM;
const m1 = (v) => (Math.round(v * 10) / 10) + ' ' + t().unitM;
const STEP = 10;

/* ---- Tauri bridge ---- */
const TAURI = window.__TAURI__ || null;
const invoke = (cmd, args = {}) => (TAURI ? TAURI.core.invoke(cmd, args) : Promise.reject(new Error('No Tauri runtime')));
const listen = (ev, cb) => (TAURI?.event?.listen ? TAURI.event.listen(ev, cb) : Promise.resolve(() => {}));
const currentWin = () => (TAURI?.window?.getCurrentWindow ? TAURI.window.getCurrentWindow() : null);

/* ---- catalogs ---- */
const KIND_COLOR = {
  earth: '#94795a',
  wood: '#b27a43',
  stone: '#8c9399',
  asphalt: '#424852',
  metal: '#667584',
  sand: '#c9a66b',
  field: '#5d8a45',
  river: '#1d8cd8',
  rail: '#59534c',
  ball: '#6b5440',
};
const ARENA_MAT_COLOR = {
  concrete: '#5c626b',
  asphalt: '#373c44',
  metal: '#536270',
  sand: '#b5945d',
  earth: '#866c50',
};
const HAZARD_COLOR = {
  lava: ['#ff4d1a', '#ffaa2b', '#4d1b10'],
  acid: ['#76e619', '#d4ff3a', '#1d3614'],
  electric: ['#22b8ff', '#a8f0ff', '#13283d'],
};
const WEAPON_COLOR = {
  missile: '#ff5238',
  homing: '#ffd34d',
  napalm: '#ff8c24',
  mg: '#74e864',
  freeze: '#58d6ff',
  ricochet: '#c084fc',
  lightning: '#fff066',
};
const PORTAL_COLOR = { A: '#38bdf8', B: '#e879f9', C: '#d4ff3a', D: '#fb923c' };
const FLOW_COLOR = { route: '#38bdf8', flank: '#d4ff3a', sightline: '#ff5c6c', ambush: '#f5c451' };
const WORLD_MOOD = {
  day:    { sky: [0.22, 0.27, 0.31], amb: 0.46, sun: 0.62, rim: 0.14, fogStart: 0.32, sunDir: [-0.45, -0.35, 0.82] },
  sunset: { sky: [0.34, 0.19, 0.16], amb: 0.42, sun: 0.66, rim: 0.24, fogStart: 0.26, sunDir: [-0.82, -0.32, 0.42] },
  night:  { sky: [0.06, 0.08, 0.13], amb: 0.26, sun: 0.28, rim: 0.26, fogStart: 0.24, sunDir: [0.35, -0.45, 0.82] },
  neon:   { sky: [0.09, 0.07, 0.16], amb: 0.30, sun: 0.34, rim: 0.36, fogStart: 0.22, sunDir: [0.55, 0.40, 0.72] },
  fog:    { sky: [0.27, 0.31, 0.34], amb: 0.50, sun: 0.36, rim: 0.10, fogStart: 0.12, sunDir: [-0.30, -0.25, 0.90] },
};
const BIOME_PALETTE = {
  temperate: [[48, 66, 54], [86, 82, 66], [120, 118, 124]],
  desert:    [[118, 94, 62], [148, 110, 72], [156, 134, 108]],
  arctic:    [[116, 136, 152], [176, 198, 214], [224, 238, 248]],
  urban:     [[42, 46, 52], [58, 63, 72], [86, 92, 102]],
  volcanic:  [[34, 32, 36], [62, 44, 42], [108, 64, 52]],
};

const kindName = (k) => t().kinds[k] || k;
const kindShort = (k) => t().kindsShort[k] || k;
const sideName = (s) => t().sides[s] || s;

const FEAT = {
  up: { c: '#ff9a4d', step: 1, h: 8, d: 60 },
  down: { c: '#58b7ff', step: -1, h: 8, d: 60 },
  gap: { c: '#ff5470', step: -1, h: 3, d: 14, hole: 1 },
  drop: { c: '#d774ff', step: -1, h: 5, d: 10 },
  dip: { c: '#4fd0c4', bell: -1, h: 2, d: 40 },
  hump: { c: '#e6c14d', bell: 1, h: 2, d: 40 },
  tl: { c: '#ffd9f0', tilt: 1, h: 15, d: 50 },
  tr: { c: '#c9e4ff', tilt: -1, h: 15, d: 50 },
  verge: { c: '#8fcf6a', side: 1, h: 40, w: 12, d: 80 },
  brw: { c: '#d59a5b', d: 40 },
  brl: { c: '#c98a4a', d: 90 },
  brs: { c: '#b9c2c6', d: 50 },
  tun: { c: '#8d86c9', d: 60 },
  block: { c: '#ff4b3a', d: 40 },
  wet: { c: '#38bdf8', d: 60 },
  ice: { c: '#a5f3fc', d: 60 },
  fence: { c: '#f2c46b', h: 2, d: 60, fence: 1 },
  wfall: { c: '#bfe9ff', step: -1, h: 10, d: 2 },
};

const IT = {
  // Racing & jumps
  kick: { g: 'jump', size: 10, m: 20, f: ['w', 'h'], w: 7, h: 2.5 },
  jpad: { g: 'jump', size: 10, m: 18, f: ['h'], h: 18 },
  start: { g: 'race', m: 26, one: 1 },
  finish: { g: 'race', m: 26, one: 1 },
  // Combat & spawns (Twisted Metal)
  spawn: { g: 'combat', size: 10, m: 18 },
  sprace: { g: 'combat', size: 8, m: 18 },
  sparena: { g: 'combat', size: 8, m: 18 },
  spworld: { g: 'combat', size: 8, m: 18 },
  spchal: { g: 'combat', size: 8, m: 18 },
  boss: { g: 'combat', size: 16, m: 22 },
  weapon: { g: 'combat', size: 6, m: 16, weapon: 'missile' },
  heal: { g: 'combat', size: 9, m: 18 },
  shield: { g: 'combat', size: 8, m: 18 },
  portal: { g: 'combat', size: 10, m: 18, pair: 'A' },
  // Traps & random traps
  rtrap: { g: 'trap', size: 12, m: 18 },
  saw: { g: 'trap', size: 6, m: 20 },
  laser: { g: 'trap', size: 14, m: 20 },
  thorns: { g: 'trap', size: 8, m: 18 },
  cata: { g: 'trap', size: 7, m: 20 },
  mine: { g: 'trap', size: 6, m: 14, gap: 16 },
  flame: { g: 'trap', size: 9, m: 16 },
  crusher: { g: 'trap', size: 20, m: 20, f: ['h'], h: 15 },
  hazard: { g: 'hazard', size: 32, m: 20, f: ['h'], h: 1, mat: 'lava' },
  // World, mountains, buildings & arena slabs
  arena: { g: 'arena', size: 180, w: 180, d: 140, h: 0, wallH: 10, shape: 'oct', mat: 'concrete', m: 24, f: ['h', 'wallH'] },
  mount: { g: 'world', size: 120, h: 80, m: 18, f: ['h'] },
  rock: { g: 'world', size: 22, h: 14, m: 14, f: ['h'], form: 'boulder', tone: 'grey' },
  bldg: { g: 'world', size: 32, w: 32, d: 28, h: 46, m: 18, f: ['w', 'd', 'h'], destructible: true },
  bunker: { g: 'world', size: 20, w: 20, d: 12, h: 8, m: 16, f: ['w', 'd', 'h'], destructible: true },
  wall: { g: 'world', size: 28, w: 28, d: 3.5, h: 10, m: 16, f: ['w', 'h'], destructible: false },
  pine: { g: 'world', size: 12, m: 10, gap: 16, R: 1 },
  waterfall: { g: 'world', size: 22, w: 22, h: 24, m: 18, f: ['w', 'h'] },
  cave: { g: 'world', size: 28, w: 28, d: 24, h: 18, m: 18, f: ['w', 'd', 'h'] },
  mineshaft: { g: 'world', size: 18, w: 18, d: 18, h: 12, m: 18, f: ['w', 'd', 'h'] },
  train: { g: 'world', size: 14, cars: 3, speed: 16, m: 18 },
  // Live VFX & weather zones
  vfx_rain: { g: 'vfx', size: 70, m: 18 },
  vfx_snow: { g: 'vfx', size: 70, m: 18 },
  vfx_lightning: { g: 'vfx', size: 55, m: 18 },
  vfx_storm: { g: 'vfx', size: 85, m: 18 },
  vfx_tornado: { g: 'vfx', size: 32, h: 46, m: 18, f: ['h'] },
  // AI Blueprint & reference annotations
  group: { g: 'blueprint', size: 28, m: 20 },
  zone: { g: 'blueprint', size: 150, shape: 'circle', color: '#c084fc', m: 22 },
  prompt_pin: { g: 'blueprint', size: 10, priority: 'hero', m: 20 },
  cam_pin: { g: 'blueprint', size: 12, h: 18, pitch: 28, m: 20, f: ['h'] },
  scale_ref: { g: 'blueprint', size: 6, refKind: 'car', m: 16 },
  flow_arrow: { g: 'blueprint', size: 42, w: 42, flowKind: 'route', m: 18, f: ['w'] },
  // Greybox / Blockout arena landmarks & tactical volumes
  grandstand: { g: 'world', size: 60, w: 60, d: 22, h: 20, m: 20, f: ['w', 'd', 'h'], destructible: true },
  gate: { g: 'world', size: 28, w: 28, d: 6, h: 18, m: 18, f: ['w', 'h'], destructible: true },
  lighttower: { g: 'world', size: 10, h: 34, m: 16, f: ['h'], destructible: true },
  fueltank: { g: 'world', size: 18, w: 18, d: 10, h: 10, m: 16, f: ['w', 'h'], destructible: true },
  container: { g: 'world', size: 14, w: 14, d: 6, h: 6, color: '#fb923c', m: 14, f: ['w', 'd', 'h'], destructible: true },
  crane: { g: 'world', size: 46, w: 46, h: 48, m: 18, f: ['w', 'h'] },
  helipad: { g: 'world', size: 30, h: 1.5, m: 18, f: ['h'] },
  garage: { g: 'world', size: 26, w: 26, d: 20, h: 12, m: 18, f: ['w', 'd', 'h'], destructible: false },
  safezone: { g: 'blueprint', size: 210, m: 22 },
  deathzone: { g: 'blueprint', size: 50, w: 50, d: 50, m: 20, f: ['w', 'd'] },
  blockout: { g: 'world', size: 24, w: 24, d: 24, h: 24, shape: 'box', color: '#8fb6ff', m: 18, f: ['w', 'd', 'h'], destructible: false },
  // Easter eggs & secrets
  easter: { g: 'secret', size: 6, m: 18, hidden: true },
  secretwall: { g: 'secret', size: 22, w: 22, d: 4, h: 12, m: 18, f: ['w', 'h'], destructible: true },
  switch: { g: 'secret', size: 7, m: 16 },
  // Racing prizes & ground
  blue: { g: 'prize', size: 2, m: 10, gap: 10, f: ['h'], h: 0 },
  orange: { g: 'prize', size: 2, m: 10, gap: 10, f: ['h'], h: 0 },
  box: { g: 'prize', size: 2.5, m: 11, gap: 0, row: 4, sp: 5 },
  turbo: { g: 'prize', size: 7, m: 16 },
  ghump: { g: 'ground', size: 60, m: 4, f: ['h'], h: 5 },
  gdip: { g: 'ground', size: 60, m: 4, f: ['h'], h: 5 },
  // Turn signs stand behind the edge of a road and look at the driver
  turnl: { g: 'sign', size: 3.7, m: 16, gap: 5.7 },
  turnr: { g: 'sign', size: 3.7, m: 16, gap: 5.7 },
  note: { g: 'race', size: 0, m: 14 },
};
for (const k in IT) IT[k].size ??= 8;
/** Where a player starts, by what is played there; each kind has a colour of its own. */
const SPAWN_TINT = { sprace: '#2fae62', sparena: '#e0402f', spworld: '#2f8fe0', spchal: '#e0a21c' };
const BLOCK_SHAPES = ['box', 'cyl', 'ramp', 'cone', 'dome', 'cap'];

const RANDOM_TRAP_POOL = ['rtrap', 'mine', 'flame', 'saw', 'thorns', 'laser', 'crusher', 'hazard', 'cata'];

const TOOL_KEYS = { sel: '1', pen: '2', arena: '3', mount: '4', bldg: '5', rtrap: '6', easter: '7' };
const tname = (id) => t().tools[id] || id;
function thint(id) {
  const L = t().hints;
  if (L[id]) return withKeys(L[id]);
  if (FEAT[id]) return (id === 'dip' || id === 'hump') ? L.roadOrGround : L.roadFeature;
  const o = IT[id];
  if (o) return o.R ? L.brushScatter : o.gap ? L.brushRow : L.placeSingle;
  return '';
}

/* ---- editor state ---- */
let doc = null;
let defaultTrackJson = '';
let currentFilePath = null;
let recentFiles = [];
let savedSnapshot = '';
let sel = null;
let tool = 'sel';
let toolSearchQuery = '';
let mcpState = null;

let view = { x: 0, y: 0, k: 0.5 };
let hist = [];
let fut = [];
let last = '';
let hover = null;
let act = null;
let route = null;
let mouse = null;
let space = false;

let prefsState = {
  lang: 'ka',
  view_3d: true,
  sidebar_hidden: false,
  inspector_hidden: false,
  profile_hidden: false,
  profile_height: 156,
  overlays_collapsed: false,
  show_pts: true,
  show_names: true,
  show_slope: true,
  show_vfx: true,
  last_file: null,
  recent_files: [],
};

const O = {
  soft: 60,
  // Point editing and the tools for exact shapes: pull of the edges and of the height strip, turn step, corner radii, plaza kind.
  zsoft: 30,
  ptSoft: false,
  ptSweep: false,
  esoft: 0,
  ast: 15,
  arad: 0,
  rr: 30,
  pk: 'stone',
  rdeep: 4,
  // Pools: what is poured, its own colour, how far it is below the edge, stones along the shore, how the outline is drawn. Stones by brush.
  liq: 'water', lqc: '#35c4b5', low: 1.2, rim: false, psh: 'free',
  rockR: 26, rockGap: 13, rockForm: 'mix',
  whole: false,
  smooth: 14,
  kind: 'asphalt',
  cond: 'dry',
  width: 30,
  fwid: 60,
  rwid: 28,
  railWid: 11,
  bevery: 3,
  bspeed: 50,
  fslow: 40,
  wid: 20,
  er: 15,
  erRoad: false,
  names: true,
  slope: true,
  pts: true,
  links: true,
  secrets: true,
  vfx: true,
  grid: true,
  sym: 'off',
  overlaysCollapsed: false,
  profH: 156,
  scatterCount: 12,
  scatterRadius: 45,
};

const P = {};
for (const k in IT) {
  const o = IT[k];
  P[k] = {
    size: o.size,
    gap: o.gap ?? 0,
    w: o.w,
    d: o.d,
    h: o.h,
    wallH: o.wallH,
    shape: o.shape,
    mat: o.mat,
    weapon: o.weapon,
    pair: o.pair,
    cars: o.cars,
    speed: o.speed,
    color: o.color,
    priority: o.priority,
    refKind: o.refKind,
    flowKind: o.flowKind,
    pitch: o.pitch,
    form: o.form,
    tone: o.tone,
    destructible: o.destructible ?? false,
    hidden: o.hidden ?? false,
    row: o.row || 1,
    sp: o.sp || 5,
    R: o.R ? 26 : 0,
  };
}
for (const k in FEAT) {
  P[k] = { h: FEAT[k].h, w: FEAT[k].w, sd: 'both' };
}
P.fence.sd = 'near';

const blank = (mode = 'racing') => ({ name: t().defaultTrackName, mode, laps: mode === 'arena' ? 1 : 3, next: 1, roads: [], items: [] });
const nid = () => doc.next++;
const byId = (id) => doc.roads.find((r) => r.id === id);
/** Only what the eye buttons of the scene list leave visible. */
const seen_ = (o) => !o.hide && !(picking && o.lock);
const vRoads = () => (doc.roads.every(seen_) ? doc.roads : doc.roads.filter(seen_));
const vItems = () => (doc.items.every(seen_) ? doc.items : doc.items.filter(seen_));
/** While something is looked for under the mouse, locked objects are left out. */
let picking = false;
const picks = (f) => (...a) => { const was = picking; picking = true; try { return f(...a); } finally { picking = was; } };

/* ---- toast ---- */
function toast(kind, msg, ms = 3200) {
  const host = $('toasts');
  const el = document.createElement('div');
  el.className = 'toast ' + kind;
  const dot = document.createElement('span');
  dot.className = 'tdot';
  const txt = document.createElement('span');
  txt.textContent = withKeys(msg);
  el.append(dot, txt);
  host.append(el);
  window.setTimeout(() => {
    el.style.opacity = '0';
    el.style.transition = 'opacity 200ms ease';
    window.setTimeout(() => el.remove(), 220);
  }, ms);
}

/* ---- prefs sync ---- */
let prefTimer = 0;
function persistPrefs() {
  prefsState = {
    lang: currentLang,
    view_3d: D3,
    sidebar_hidden: $('workspace').classList.contains('left-hidden'),
    inspector_hidden: $('workspace').classList.contains('right-hidden'),
    profile_hidden: $('workspace').classList.contains('prof-hidden'),
    profile_height: Math.round(O.profH),
    overlays_collapsed: !!O.overlaysCollapsed,
    show_pts: O.pts,
    show_names: O.names,
    show_slope: O.slope,
    show_vfx: O.vfx,
    last_file: currentFilePath,
    recent_files: recentFiles,
  };
  try { localStorage.setItem('threadtrack-prefs', JSON.stringify(prefsState)); } catch {}
  clearTimeout(prefTimer);
  prefTimer = window.setTimeout(() => {
    invoke('save_prefs', { prefs: prefsState }).catch(() => {});
  }, 150);
}

function updateDirtyIndicator() {
  $('dirty-dot').classList.toggle('on', last !== savedSnapshot);
}

/* ---- arena polygon & elevation helpers ---- */
function arenaPoly(it) {
  const shape = it.shape || 'oct';
  const a = ((it.rot || 0) * Math.PI) / 180;
  const ca = Math.cos(a);
  const sa = Math.sin(a);
  const rotPt = (u, v) => [it.x + u * ca - v * sa, it.y + u * sa + v * ca];
  if (shape === 'rect') {
    const hw = (it.w || it.size || 160) / 2;
    const hd = (it.d || it.size * 0.78 || 120) / 2;
    return [rotPt(-hw, -hd), rotPt(hw, -hd), rotPt(hw, hd), rotPt(-hw, hd)];
  }
  const n = shape === 'circle' ? 28 : 8;
  const r = (it.size || 180) / 2;
  const off = shape === 'oct' ? Math.PI / 8 : 0;
  return Array.from({ length: n }, (_, i) => {
    const th = (i / n) * TAU + off + a;
    return [it.x + Math.cos(th) * r, it.y + Math.sin(th) * r];
  });
}

function ptInPoly(poly, x, y) {
  let c = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    if ((poly[i][1] > y) !== (poly[j][1] > y) && x < ((poly[j][0] - poly[i][0]) * (y - poly[i][1])) / (poly[j][1] - poly[i][1]) + poly[i][0]) c = !c;
  }
  return c;
}

function arenaZAt(x, y, skipItem = null) {
  let top = null;
  for (const it of doc.items) {
    if (it.t !== 'arena' || it === skipItem) continue;
    const poly = arenaPoly(it);
    if (ptInPoly(poly, x, y)) {
      const z = it.h ?? 0;
      if (top === null || z > top) top = z;
    }
  }
  return top;
}

/* ---- geometry of a road ---- */
let GC = new WeakMap();

function geo(r) {
  let g = GC.get(r);
  if (!g) GC.set(r, (g = buildGeo(r)));
  return g;
}

function corner(r, e, side) {
  const g = geo(r);
  const i = e ? g.N - 1 : 0;
  return side === 'l' ? [g.LX[i], g.LY[i]] : [g.RX[i], g.RY[i]];
}
const flat = () => ({ l: [0, 0], r: [0, 0] });
function hitCorner(m) {
  let b = null;
  for (const r of vRoads()) {
    if (!r.closed && !isBall(r)) {
      for (const e of [0, 1]) {
        if (r.pts.at(e ? -1 : 0)[3] * view.k < 16) continue;
        for (const c of ['l', 'r']) {
          const p = corner(r, e, c);
          const d = sdist(p[0], p[1], () => r.pts.at(e ? -1 : 0)[2] + 0.5, m);
          if (d < 9 && (!b || d < b.d)) b = { r, e, c, d };
        }
      }
    }
  }
  return b;
}
function pullCorner(a, m) {
  const r = a.r;
  const k = 'e' + a.e;
  const g = geo(r);
  const N = g.N;
  const an = a.e ? Math.atan2(g.Y[N - 1] - g.Y[N - 2], g.X[N - 1] - g.X[N - 2]) : Math.atan2(g.Y[1] - g.Y[0], g.X[1] - g.X[0]);
  const i = a.e ? N - 1 : 0;
  const w = g.W[i] / 2;
  const dx = m.x - g.X[i];
  const dy = m.y - g.Y[i];
  const u = dx * Math.cos(an) + dy * Math.sin(an);
  const v = -dx * Math.sin(an) + dy * Math.cos(an);
  const q = (r[k] ??= flat());
  // Half of the width always stays between the corners: an end is never pulled to a point.
  if (a.c === 'l') q.l = [u, Math.max(v, q.r[1]) - w]; else q.r = [u, Math.min(v, q.l[1]) + w];
  dirty(r);
}

const dirty = (r) => GC.delete(r);
function at(r, s) {
  const g = geo(r);
  s = r.closed ? mod(s, g.L) : clamp(s, 0, g.L);
  const u = idx(g, s);
  const i = Math.min(Math.floor(u), g.N - 2);
  return { x: lerpA(g.X, u), y: lerpA(g.Y, u), z: lerpA(g.Z, u), w: lerpA(g.W, u), d: lerpA(g.D, u), a: Math.atan2(g.Y[i + 1] - g.Y[i], g.X[i + 1] - g.X[i]), s, u };
}
/** A place across the road: o = 1 the left edge, 0 the middle, -1 the right edge; out: metres further out. */
function eg(r, p, o, out = 0) {
  const g = geo(r), nx = -Math.sin(p.a), ny = Math.cos(p.a), k = Math.abs(o), d = out * Math.sign(o);
  if (!g.own) return [p.x + nx * ((o * p.w) / 2 + d), p.y + ny * ((o * p.w) / 2 + d)];
  const x = lerpA(o > 0 ? g.LX : g.RX, p.u), y = lerpA(o > 0 ? g.LY : g.RY, p.u);
  return [p.x + (x - p.x) * k + nx * d, p.y + (y - p.y) * k + ny * d];
}
/** win: [metre, reach] looks only at that stretch, so a road that passes by twice is not mixed up. */
function near(r, x, y, max = 1e9, win = null) {
  const g = geo(r);
  const b = g.box;
  if (x < b[0] - max || y < b[1] - max || x > b[2] + max || y > b[3] + max) return null;
  let B_ = null;
  for (let i = 0; i < g.N - 1; i++) {
    if (win) { let q = Math.abs(g.S[i] - win[0]); if (r.closed) q = Math.min(q, g.L - q); if (q > win[1]) continue; }
    const ax = g.X[i], ay = g.Y[i], vx = g.X[i + 1] - ax, vy = g.Y[i + 1] - ay;
    const l = vx * vx + vy * vy || 1;
    const tt = clamp(((x - ax) * vx + (y - ay) * vy) / l, 0, 1);
    const dx = x - ax - vx * tt, dy = y - ay - vy * tt, d = dx * dx + dy * dy;
    if (!B_ || d < B_.d) B_ = { d, i, t: tt, side: Math.sign(vx * dy - vy * dx) };
  }
  if (!B_) return near(r, x, y, max);
  B_.d = Math.sqrt(B_.d);
  if (B_.d > max) return null;
  const i = B_.i, w = !g.own ? g.W[i] : 2 * (B_.side > 0 ? hyp(g.LX[i] - g.X[i], g.LY[i] - g.Y[i]) : hyp(g.RX[i] - g.X[i], g.RY[i] - g.Y[i]));
  return { r, d: B_.d, side: B_.d * B_.side, s: g.S[i] + (g.S[i + 1] - g.S[i]) * B_.t, w };
}
/** balls: the ways of the ball count too, and come first. Only choosing with the mouse wants that; nothing rides on them. */
function nearest(x, y, extra, skip, balls = false) {
  let b = null;
  for (const r of vRoads()) {
    if (r === skip || (isBall(r) && !balls)) continue;
    const q = near(r, x, y, 250 + extra);
    if (!q || q.d >= q.w / 2 + extra) continue;
    q.v = q.d + (r.kind === 'field' ? 1e3 : isBall(r) ? -1e3 : 0);
    if (!b || q.v < b.v) b = q;
  }
  return b;
}
function inside(r, x, y) {
  if (!r.closed || !r.fill) return false;
  let c = false;
  const p = r.pts;
  for (let i = 0, j = p.length - 1; i < p.length; j = i++) {
    if ((p[i][1] > y) !== (p[j][1] > y) && x < ((p[j][0] - p[i][0]) * (y - p[i][1])) / (p[j][1] - p[i][1]) + p[i][0]) c = !c;
  }
  return c;
}
function over(r, x, y, extra) {
  const q = near(r, x, y, 60 + extra + 100);
  if (q && q.d < q.w / 2 + extra) return q;
  return inside(r, x, y) ? { ...near(r, x, y), in: 1 } : null;
}
const pos = (it) => {
  const r = it.r && byId(it.r);
  if (!r) return { x: it.x, y: it.y, a: ((it.rot || 0) * Math.PI) / 180 };
  const p = at(r, it.s);
  return { x: p.x - Math.sin(p.a) * it.side, y: p.y + Math.cos(p.a) * it.side, a: p.a + ((it.rot || 0) * Math.PI) / 180 };
};
const attached = (r) => doc.items.filter((i) => i.r === r.id);

function grip(r) {
  const g = geo(r);
  return { F: r.feats.map((f) => [f, idx(g, f.a), idx(g, f.b)]), I: attached(r).map((i) => [i, idx(g, i.s)]) };
}
function regrip(r, k) {
  const g = geo(r);
  for (const [f, a, b] of k.F) { f.a = lerpA(g.S, a); f.b = lerpA(g.S, b); }
  for (const [i, s] of k.I) i.s = lerpA(g.S, s);
}
function resample(r) {
  if (geo(r).own) { r.own = true; OPS.refine(r); return; }
  const g = geo(r), L = g.L, n = Math.max(r.closed ? 6 : 1, Math.round(L / (r.step || STEP))), p = [];
  for (let i = 0; i < n + (r.closed ? 0 : 1); i++) {
    const q = at(r, r.closed ? (L * i) / n : Math.min((L * i) / n, L));
    p.push([q.x, q.y, q.z, q.w].map((v) => Math.round(v * 100) / 100));
  }
  if (!r.closed) { p[0] = [...r.pts[0]]; p[n] = [...r.pts.at(-1)]; }
  r.pts = p; dirty(r);
  const k = geo(r).L / L;
  for (const f of r.feats) { f.a *= k; f.b *= k; }
  for (const i of attached(r)) i.s *= k;
}

const flen = (r, f) => { const L = geo(r).L; return r.closed ? mod(f.b - f.a, L) || L : f.b - f.a; };
function lift(r, f, s) {
  const k = FEAT[f.t], L = geo(r).L, len = flen(r, f), u = r.closed ? mod(s - f.a + 1e-6, L) : s - f.a;
  if (k.bell) { const tt = u / len; return tt <= 0 || tt >= 1 ? 0 : k.bell * f.h * ss(Math.min(tt, 1 - tt) / 0.35); }
  if (k.step) {
    if (u <= 0) return 0;
    if (u < len) return k.step * f.h * ss(u / len);
    return k.step * f.h * (r.closed ? 1 - (u - len) / Math.max(L - len, 1) : 1);
  }
  return 0;
}
function raise(r, f, sign) {
  const g = geo(r), S = r.pts.map((_, i) => g.S[i * SUB]);
  r.pts.forEach((p, i) => (p[2] += sign * lift(r, f, S[i])));
  dirty(r);
}
function snapF(r, f) {
  if (!FEAT[f.t].bell) return;
  const L = geo(r).L, n = r.closed ? r.pts.length : r.pts.length - 1, d = L / n;
  f.a = Math.round(f.a / d) * d; f.b = Math.round(f.b / d) * d;
  if (flen(r, f) < 2 * d) f.b = f.a + 2 * d;
  if (r.closed) { f.a = mod(f.a, L); f.b = mod(f.b, L); }
  else if (f.b > L) { f.b = L; f.a = Math.min(f.a, L - 2 * d); }
}
function has(r, f, s) {
  const L = geo(r).L;
  return r.closed ? mod(s - f.a, L) <= flen(r, f) : s >= f.a && s <= f.b;
}

/* ---- point operations, corners, rivers, fences: they live in their own modules and see the map only through this ---- */
let statHold = 0;
const REFUSED = new Set(['opTooFew', 'opPickTwo', 'opTooShort', 'opCutPickMid', 'opCutFilled', 'opCutEnd', 'opCutStep', 'opUniteZ', 'opUnmergePick', 'opNotMerged', 'opPickPoint', 'opSameRoad', 'opStraightWeld', 'opStraightPick', 'opLinePick', 'opLineRoad', 'opLineNear', 'opLineStart', 'opLineThin', 'opLocked', 'opNoEdge', 'opOneParent', 'opNothingToSort', 'opRoundEnd', 'opRoundStraight', 'opRoundWeld', 'opFallNeedRiver', 'opFallLake', 'opFallShort', 'opNoTunnels', 'opEditPick', 'opSoftDone']);
/** Says in the status bar what happened, and keeps it there for a moment; a refusal also shows as a message. */
function tell(key, ...a) {
  const v = t()[key], s = typeof v === 'function' ? v(...a.map((x) => (key === 'opRounded' ? m1(x) : x))) : v;
  statHold = performance.now() + 4000;
  $('stat').textContent = s;
  if (REFUSED.has(key)) toast('info', s, 3200);
}
const nameLike = (r) => { if (r.kind === 'river' && r.liq) return t().liqs[r.liq] + ' ' + (doc.roads.length + 1); const pref = r.kind === 'river' ? t().newRiverPrefix : t().newRoadPrefix; return pref + (doc.roads.length + 1); };
const CTX = {
  doc: () => doc, byId, geo, geoOf: buildGeo, dirty, at, eg, near, inside, has, flen, grip, regrip, resample, attached, nid, FEAT, STEP, O, lean, surf, raise, reverse, tell, join,
  commit, undo: () => undo(), last: () => last, par: (k) => P[k], newName: nameLike, select: (r) => { sel = { r }; },
  // Rivers from before keep the heights and bridges they were given by hand.
  bridges: (r) => (r.auto ? RTL.bridges(r) : 0), riverZ: (r) => { if (r.auto) RTL.riverZ(r); }, welds: () => OPS.welds(), sides: (r) => OPS.sides(r), rockAbove,
  flow: (q, R, ws) => XTR.flow(q, R, ws), toEdge: () => XTR.mergeEdge(), halfName: (n, left) => t().roadHalf(n, left),
};
const OPS = createRoadOps(CTX);
const RTL = createRoadTools(CTX, OPS);
const JNT = createJoints(CTX);
const XTR = createRoadExtra(CTX, OPS, JNT);
/** The objects of the list, then everything that hangs on them, level by level. */
function withKids(set) {
  const kids = new Map();
  for (const r of doc.roads) if (r.par) kids.set(r.par, [...(kids.get(r.par) || []), { r }]);
  for (const it of doc.items) if (it.par) { const l = kids.get(it.par); if (l) l.push({ it }); else kids.set(it.par, [{ it }]); }
  const cut_ = doc.roads.some((r) => r.fam);
  if (!kids.size && !cut_) return set;
  const out = [...set], seen = new Set(out.map(objOf));
  for (const s of out) {
    for (const k of kids.get(objOf(s).id) || []) if (!seen.has(objOf(k))) { seen.add(objOf(k)); out.push(k); }
    // The pieces of a road that was cut lengthwise are one object.
    if (cut_ && s.r?.fam) for (const r of XTR.kin(s.r)) if (!seen.has(r)) { seen.add(r); out.push({ r }); }
  }
  return out;
}
const MOV = createMover({ ...CTX, withKids, freshGround: () => { if (!LAND || landOld) makeLand(); }, inArena: (a, x, y) => ptInPoly(arenaPoly(a), x, y), pos, itemZ: (i) => itemZ(i), baseZ: (i) => baseItemZ(i), scale: (it, was, f) => applyGizmoScale(it, was, 'u', f), moved: (land) => { if (land) landOld = true; } }, OPS, RTL);

/* ---- several objects at once, and groups ----
   `sel` stays the object that was chosen last. SEL.set holds the keys of all chosen ones when there are several,
   and counts only as long as `sel` is one of them, so any other choice ends it by itself. */
const SEL = { set: [], open: 0, memo: null };
const keyOf = (s) => (s?.it ? 'i' + s.it.id : s?.r && !s.f ? 'r' + s.r.id : '');
const objOf = (s) => s && (s.it || s.r);
const members = (g) => [...doc.roads.filter((r) => r.grp === g).map((r) => ({ r })), ...doc.items.filter((it) => it.grp === g).map((it) => ({ it }))];
const groupOf = (o) => (o?.grp ? doc.groups?.find((g) => g.id === o.grp) : null);
/** The chosen objects when there are two or more, otherwise null. The list stays the same object until something changes. */
function multi() {
  if (SEL.set.length < 2) return null;
  const m = SEL.memo, k = keyOf(sel);
  if (!k || !SEL.set.includes(k)) { SEL.set = []; SEL.memo = null; return null; }
  if (m && m.set === SEL.set && m.items === doc.items && m.n === doc.items.length && m.roads === doc.roads && m.rn === doc.roads.length) return m.list;
  const want = new Set(SEL.set), list = allObjs().filter((s) => want.has(keyOf(s)));
  if (list.length < 2) { SEL.set = []; SEL.memo = null; return null; }
  SEL.memo = { set: SEL.set, items: doc.items, n: doc.items.length, roads: doc.roads, rn: doc.roads.length, list, has: new Set(list.map(objOf)) };
  return list;
}
const isSel = (o) => !!sel && (sel.it === o || sel.r === o || (!!multi() && SEL.memo.has.has(o)));
const litItems = () => multi()?.filter((s) => s.it).map((s) => s.it) || (sel?.it ? [sel.it] : []);
const litRoads = () => multi()?.filter((s) => s.r).map((s) => s.r) || (sel?.r && !sel.f ? [sel.r] : []);
/** What a command works on: all chosen objects, or the single one. */
const chosen = () => multi() || (keyOf(sel) ? [sel] : []);
/** The group whose parts are being picked one by one. */
const openGroup = () => (SEL.open && objOf(sel)?.grp === SEL.open ? SEL.open : 0);
/** The group that is chosen as a whole, or null. */
function wholeGroup() {
  const l = multi(), g = l && objOf(l[0]).grp;
  return g && l.every((s) => objOf(s).grp === g) && members(g).length === l.length ? groupOf(objOf(l[0])) : null;
}
/** All currently selected road control points (1 or more, via viewport click/sweep/marquee, elevation strip, or edit mode). */
function activePointSels() {
  const S = OPS.S, out = [], seen = new Set();
  const push = (r, i, k = 'c') => {
    if (!r || !r.pts[i]) return;
    const key = `${r.id}/${i}/${k}`;
    if (seen.has(key)) return;
    seen.add(key);
    out.push({ r, i, k });
  };
  if (S.psel.length) {
    for (const q of S.psel) {
      const r = byId(q.r);
      if (r && r.pts[q.i]) push(r, q.i, q.k || 'c');
    }
  }
  if (!out.length && S.one) {
    const r = byId(S.one.id);
    if (r && r.pts[S.one.i] && r.pts.length === S.one.n) push(r, S.one.i, 'c');
    else S.one = null;
  }
  return out;
}
/** Single selected road control point, or null when 0 or 2+ points are selected. */
function activePointSel() {
  const pts = activePointSels();
  return pts.length === 1 ? pts[0] : null;
}
let stripSyncGuard = false;
let multiPtBase = { key: '', z0: 0 };
function syncMultiPtBase(pts) {
  if (!pts.length) { multiPtBase = { key: '', z0: 0 }; return; }
  const key = pts.map((q) => `${q.r.id}.${q.i}.${q.k}`).join(',');
  if (key !== multiPtBase.key) {
    const avgZ = pts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / pts.length;
    multiPtBase = { key, z0: avgZ };
  }
}
function clearPointSel(notifyStrip = true) {
  const had = !!(OPS.S.one || OPS.S.psel.length);
  if (!had) return;
  OPS.S.one = null;
  OPS.S.psel = [];
  multiPtBase = { key: '', z0: 0 };
  if (notifyStrip && !stripSyncGuard && typeof STR !== 'undefined') {
    stripSyncGuard = true;
    try {
      if (STR.clearPoint) STR.clearPoint();
      else syncStripBar();
    } finally { stripSyncGuard = false; }
  }
}
function setRoadPoints(list, fromStrip = false) {
  const clean = [], seen = new Set();
  for (const item of list || []) {
    const r = item?.r && typeof item.r === 'object' ? item.r : byId(item?.r);
    if (!r || !r.pts[item.i]) continue;
    const k = item.k || 'c', key = `${r.id}/${item.i}/${k}`;
    if (seen.has(key)) continue;
    seen.add(key);
    clean.push({ r, i: item.i, k });
  }
  if (!clean.length) { clearPointSel(!fromStrip); return; }
  SEL.set = []; SEL.memo = null; SEL.open = 0;
  sel = { r: clean[0].r };
  OPS.S.psel = clean.map((q) => ({ r: q.r.id, i: q.i, k: q.k }));
  if (clean.length === 1) {
    const q = clean[0];
    OPS.S.one = { id: q.r.id, i: q.i, n: q.r.pts.length, z0: q.r.pts[q.i][2] };
    syncMultiPtBase(clean);
    if (!fromStrip && !stripSyncGuard && typeof STR !== 'undefined') {
      stripSyncGuard = true;
      try {
        if (STR.selectPoint) STR.selectPoint(q.r, q.i);
        else syncStripBar();
      } finally { stripSyncGuard = false; }
    } else {
      syncStripBar();
    }
  } else {
    OPS.S.one = null;
    syncMultiPtBase(clean);
    syncStripBar();
  }
}
function selectRoadPoint(r, i, k = 'c', fromStrip = false) {
  if (!r || !r.pts[i]) return;
  setRoadPoints([{ r, i, k }], fromStrip);
}
function toggleRoadPoint(r, i, k = 'c') {
  if (!r || !r.pts[i]) return;
  const cur = activePointSels();
  const idx_ = cur.findIndex((q) => q.r.id === r.id && q.i === i && q.k === k);
  if (idx_ >= 0) {
    cur.splice(idx_, 1);
    setRoadPoints(cur);
  } else {
    cur.push({ r, i, k });
    setRoadPoints(cur);
  }
}
function addRoadPoint(r, i, k = 'c') {
  if (!r || !r.pts[i]) return false;
  const cur = activePointSels();
  if (cur.some((q) => q.r.id === r.id && q.i === i && q.k === k)) return false;
  cur.push({ r, i, k });
  setRoadPoints(cur);
  return true;
}
function setPointSweepMode(on) {
  O.ptSweep = !!on;
  if (O.ptSweep && tool !== 'sel') { tool = 'sel'; refreshTools(); }
  syncStripBar();
  panel();
  draw(1);
}
function sweepPtsAt(X, Y, roadId = null, radius = 22) {
  let added = 0, lockedRoad = roadId;
  for (const r of vRoads()) {
    if ((lockedRoad && r.id !== lockedRoad) || r.lock) continue;
    if (isPool(r) && OPS.S.ed !== r.id) continue;
    for (let i = 0; i < r.pts.length; i++) {
      const p = r.pts[i];
      const sp = D3 ? proj(p[0], p[1], p[2] + 0.5) : [sx(p[0]), sy(p[1])];
      if (!sp) continue;
      if (hyp(sp[0] - X, sp[1] - Y) <= radius) {
        if (!lockedRoad) lockedRoad = r.id;
        if (addRoadPoint(r, i, 'c')) added++;
      }
    }
  }
  return { added, roadId: lockedRoad };
}
function objPivot(s) {
  if (!s) return null;
  if (s.it) {
    const p = pos(s.it);
    return { x: p.x, y: p.y, z: itemZ(s.it) + (s.it.t === 'group' ? 1.5 : 1.0) };
  }
  if (s.r) {
    const g = geo(s.r), p = at(s.r, g.L * 0.5);
    return { x: p.x, y: p.y, z: p.z + 1.0 };
  }
  return null;
}
function groupBounds(it) {
  const p = pos(it), z = itemZ(it), half = Math.max(it.size || 28, 12) / 2;
  const kids = withKids([{ it }]).slice(1);
  if (!kids.length) {
    return { x0: p.x - half, y0: p.y - half, z0: z, x1: p.x + half, y1: p.y + half, z1: z + Math.max(half * 0.7, 10), empty: true, count: 0 };
  }
  let x0 = p.x - 6, y0 = p.y - 6, z0 = z, x1 = p.x + 6, y1 = p.y + 6, z1 = z + 6;
  for (const s of kids) {
    const pts = s.it ? itemPoints(s.it) : roadPoints(s.r);
    for (const q of pts) {
      x0 = Math.min(x0, q[0]); y0 = Math.min(y0, q[1]); z0 = Math.min(z0, q[2]);
      x1 = Math.max(x1, q[0]); y1 = Math.max(y1, q[1]); z1 = Math.max(z1, q[2]);
    }
  }
  const pad = 4;
  return { x0: x0 - pad, y0: y0 - pad, z0: z0 - 1, x1: x1 + pad, y1: y1 + pad, z1: z1 + 3, empty: false, count: kids.length };
}
/** Wraps selected objects (or spawns an empty Parent Group at viewport center) into a selectable Parent Group. */
function wrapInParent(list = chosen()) {
  const valid = (list || []).filter((s) => s && objOf(s));
  let cx_ = view.x, cy_ = view.y, cz_ = 0;
  if (valid.length) {
    const c = MOV.center(valid);
    cx_ = c[0]; cy_ = c[1]; cz_ = c[2];
  }
  const grp = mk('group', cx_, cy_);
  const cnt = doc.items.filter((x) => x.t === 'group').length + 1;
  grp.title = t().groupDefaultName(cnt);
  if (valid.length) {
    const bz = baseItemZ(grp);
    const off = Math.round((cz_ - bz) * 10) / 10;
    if (Math.abs(off) >= 0.2) grp.zOff = clamp(off, -40, 220);
  }
  add(grp, false);
  for (const s of valid) {
    const o = objOf(s);
    if (o === grp) continue;
    delete o.grp;
    o.par = grp.id;
  }
  outlinerShut.delete(grp.id);
  clearPointSel();
  SEL.set = []; SEL.memo = null; SEL.open = 0;
  sel = { it: grp };
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  commit();
  toast('ok', valid.length ? t().attrWrappedParent(grp.title, valid.length) : t().grpDone(grp.title), 2400);
  return grp;
}

function setSelection(keys, last_) {
  clearPointSel();
  SEL.set = keys.length > 1 ? keys : [];
  sel = last_;
}
/** Chooses one object. whole: with everything in its group, as when the group itself is picked. add: into the selection or out of it. */
function choose(s, { add = false, whole = false } = {}) {
  clearPointSel();
  const g = objOf(s).grp, alone = !whole || !g, keys = alone ? [keyOf(s)] : members(g).map(keyOf);
  if (!add) { setSelection(keys, s); SEL.open = g && alone ? g : 0; return; }
  const cur = chosen().map(keyOf), out = keys.every((k) => cur.includes(k)), next = out ? cur.filter((k) => !keys.includes(k)) : [...new Set([...cur, ...keys])];
  const l = allObjs();
  setSelection(next, out ? l.find((q) => keyOf(q) === next.at(-1)) || null : s);
  SEL.open = 0;
}
function selectAll() {
  const l = allObjs().filter((s) => !objOf(s).hide && !objOf(s).lock);
  if (!l.length) return;
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  setSelection(l.map(keyOf), l.at(-1)); panel(); draw();
}
const anyObj = (id) => { const r = byId(id), it = r ? null : doc.items.find((i) => i.id === id); return r ? { r } : it ? { it } : null; };
const roadColor = (r) => (isWet(r) ? LIQ.liqOf(r).c : KIND_COLOR[r.kind]);
const nameOf = (o) => o.name ?? itemLabel(o);

/* What hangs on a single object follows it, whatever moves it: the mouse, the arrow keys or a typed number.
   KID keeps where the object and its children were when it was chosen or last changed. */
let KID = null;
function holdKids() {
  const o = !multi() && sel?.it, l = o ? withKids([{ it: o }]).slice(1) : [];
  if (!l.length) { KID = null; return; }
  const p = pos(o);
  KID = { o, x: p.x, y: p.y, a: p.a, z: kidZ(o), on: false, h: MOV.begin(l, [p.x, p.y, itemZ(o)], { rigid: o.t !== 'mount', under: o.t === 'arena' ? o : null }) };
}
const kidZ = (o) => (o.t === 'arena' ? o.h ?? 0 : o.zOff || 0);
function followKids() {
  if (!KID || KID.o !== sel?.it || multi()) return;
  const p = pos(KID.o), m = { dx: p.x - KID.x, dy: p.y - KID.y, dz: kidZ(KID.o) - KID.z, deg: wrapDeg(((p.a - KID.a) * 180) / Math.PI) };
  for (const k of Object.keys(m)) if (Math.abs(m[k]) < 1e-6) m[k] = 0;
  if (!KID.on && !m.dx && !m.dy && !m.dz && !m.deg) return;
  KID.on = true;
  MOV.apply(KID.h, m);
}
/** Hangs objects on another one. An object cannot hang on something that hangs on it. */
function setParent(list, p) {
  const o = objOf(p);
  let n = 0, loop = false;
  for (const s of list) {
    const c = objOf(s);
    if (c === o || c.par === o.id) continue;
    if (withKids([s]).some((q) => objOf(q) === o)) { loop = true; continue; }
    c.par = o.id; n++;
  }
  outlinerShut.delete(o.id);
  if (n) { commit(); toast('ok', t().parDone(n, nameOf(o)), 2400); }
  else if (loop) toast('info', t().parLoop, 3600);
}
function clearParent(list) {
  for (const s of list) delete objOf(s).par;
  commit();
}
/** The next click, on the map or in the list, says which object becomes the parent. */
let parPick = null;
function pickParent(list = chosen()) {
  if (!list.length) { toast('info', t().gizmoNeedSel, 2200); return; }
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  parPick = list;
  $('stat').textContent = t().parPick; statHold = performance.now() + 60000;
  toast('info', t().parPick, 3600);
  cv.style.cursor = 'crosshair';
}
function parentPicked(s) {
  const l = parPick;
  parPick = null; statHold = 0; $('stat').textContent = ''; cv.style.cursor = 'default';
  if (s && l) setParent(l.filter((q) => objOf(q)), s);
  panel(); draw();
}
/** Ctrl+P: all chosen objects hang on the one that was chosen last; a single object asks for its parent. */
function parentChosen() {
  const l = multi();
  if (l && !wholeGroup()) setParent(l.filter((s) => objOf(s) !== objOf(sel)), sel); else pickParent();
}

/* the eye buttons */
function showObjs(list, on) {
  for (const s of list) if (on) delete objOf(s).hide; else objOf(s).hide = true;
  commit();
}
const toggleShown = (list) => { if (list.length) showObjs(list, !list.some((s) => !objOf(s).hide)); };
/* locked objects stay where they are and the mouse goes through them; the list still chooses them */
function lockObjs(list, on) {
  for (const s of list) if (on) objOf(s).lock = true; else delete objOf(s).lock;
  if (on && OPS.S.ed && byId(OPS.S.ed)?.lock) editMode(false);
  commit(); panel(); draw();
}
const toggleLock = () => { const l = chosen(); if (l.length) lockObjs(l, !l.every((s) => objOf(s).lock)); };
/** True, and says so, when something that is chosen is locked. */
const stuck = () => { if (!chosen().some((s) => objOf(s).lock)) return false; tell('opLocked'); return true; };

/** Puts objects right before or after another one in the list, under the same parent and in the same group. */
function placeBeside(list, p, behind) {
  const o = objOf(p), go = [];
  for (const s of list) {
    if (objOf(s) === o) continue;
    if (o.par && withKids([s]).some((q) => objOf(q).id === o.par)) { toast('info', t().parLoop, 3600); return; }
    go.push(s);
  }
  if (!go.length) return;
  for (const s of go) for (const k of ['par', 'grp']) if (o[k]) objOf(s)[k] = o[k]; else delete objOf(s)[k];
  // Roads and objects are kept in two lists, so among each other only those of one kind have an order.
  const arr = p.r ? doc.roads : doc.items, mine = go.map(objOf).filter((q) => arr.includes(q)), rest = arr.filter((q) => !mine.includes(q));
  rest.splice(rest.indexOf(o) + (behind ? 1 : 0), 0, ...mine);
  if (p.r) doc.roads = rest; else doc.items = rest;
  SEL.memo = null;
  commit(); panel(); draw();
}
/** The chosen objects become the first or the last in the list. */
function placeAtEnd(first) {
  const mine = new Set(chosen().map(objOf));
  if (!mine.size) return;
  for (const k of ['roads', 'items']) { const a = doc[k].filter((o) => mine.has(o)), b = doc[k].filter((o) => !mine.has(o)); doc[k] = first ? [...a, ...b] : [...b, ...a]; }
  SEL.memo = null;
  commit(); panel(); draw();
}
/** An empty parent group under the chosen object. */
function emptyChild() {
  const s = !multi() && keyOf(sel) ? sel : null;
  if (!s) { tell('opOneParent'); return; }
  const o = objOf(s), c = MOV.center([s]), grp = add(mk('group', c[0], c[1]));
  grp.par = o.id;
  outlinerShut.delete(o.id);
  clearPointSel(); setSelection([keyOf({ it: grp })], { it: grp });
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  commit(); panel(); draw();
}
/** New objects hang on this one until it is switched off again. */
function defaultParent() {
  const s = !multi() && keyOf(sel) ? sel : null;
  if (s && doc.dpar !== objOf(s).id) { doc.dpar = objOf(s).id; toast('ok', t().dparOn(nameOf(objOf(s))), 3200); }
  else if (doc.dpar) { delete doc.dpar; toast('info', t().dparOff, 2400); }
  else { tell('opOneParent'); return; }
  commit(); panel();
}
/** Everything that lies free in the list goes under parent groups by what it is: roads, plazas, buildings, … */
function sortIntoGroups() {
  const by = new Map(), kind = (s) => {
    if (s.r) return isBall(s.r) ? 'traps' : isWet(s.r) ? 'water' : s.r.kind === 'field' ? 'fields' : s.r.closed && s.r.fill ? 'plazas' : 'roads';
    const g = IT[s.it.t].g;
    if (s.it.t === 'spawn' || SPAWN_TINT[s.it.t]) return 'spawns';
    if (g === 'trap' || g === 'hazard') return 'traps';
    if (g === 'prize') return 'prizes';
    if (g === 'ground' || ['mount', 'rock', 'cave'].includes(s.it.t)) return 'land';
    return g === 'world' || g === 'arena' ? 'buildings' : null;
  };
  const names = t().sortNames;
  for (const s of allObjs()) { const o = objOf(s), k = !o.par && !o.grp && !(o.t === 'group') && kind(s); if (k) by.set(k, [...(by.get(k) || []), s]); }
  if (!by.size) { tell('opNothingToSort'); return; }
  for (const k of Object.keys(names)) {
    const l = by.get(k); if (!l) continue;
    let p = doc.items.find((i) => i.t === 'group' && !i.par && i.title === names[k]);
    if (!p) { const c = MOV.center(l); p = add(mk('group', c[0], c[1])); p.title = names[k]; outlinerShut.add(p.id); }
    for (const s of l) objOf(s).par = p.id;
  }
  commit(); panel(); draw();
  toast('ok', t().sortDone([...by.values()].reduce((n, l) => n + l.length, 0), by.size), 3200);
}
/** The name of what is chosen, ready to be typed over. */
function renameChosen() {
  if (!keyOf(sel) && !sel?.f) return;
  if (sel.f) sel = { r: sel.r };
  if (!panelShown('right')) togglePanel('right');
  panel(); showRightTab('props');
  const n = $(multi() ? 'sname' : sel.it ? 'am-name' : 'rn');
  if (!n) return;
  const was = n.value;
  n.focus(); n.select();
  n.addEventListener('keydown', (e) => {
    if (!['Enter', 'NumpadEnter', 'Escape'].includes(e.code)) return;
    e.preventDefault(); e.stopPropagation();
    if (e.code === 'Escape') n.value = was;
    n.blur(); cv.focus();
  });
}
/** Lifted things: does the ground come up with them, or do they hang in the air? */
const groundStays = (o) => (o.pts ? !!o.air : !o.gnd);
const canGround = (s) => (s.r ? !isPool(s.r) : !s.it.r && !['arena', 'mount', 'cam_pin', 'group'].includes(s.it.t));
function toggleGround() {
  const l = chosen().filter(canGround);
  if (!l.length) return;
  const on = l.some((s) => groundStays(objOf(s)));
  for (const s of l) { const o = objOf(s); if (s.r) { if (on) delete o.air; else o.air = true; } else if (on) o.gnd = true; else delete o.gnd; }
  commit(); panel(); draw();
  toast('ok', on ? t().gndOn : t().gndOff, 2800);
}
/** The stretch between two chosen points becomes straight, or the road is cut lengthwise there. */
function roadWork(what) {
  if (act) return;
  if (what === 'line') XTR.lineCut(); else if (what === 'straight') XTR.straightSel(); else if (what === 'edge') { if (!XTR.mergeEdge()) tell('opNoEdge'); }
  panel(); draw();
}
const allObjs = () => [...doc.roads.map((r) => ({ r })), ...doc.items.map((it) => ({ it }))];

/** A group needs at least two parts; what is left of a smaller one is an object like any other. */
function tidyGroups() {
  if (doc.dpar && !anyObj(doc.dpar)) delete doc.dpar;
  if (doc.roads.some((r) => r.par) || doc.items.some((i) => i.par)) {
    const ids = new Set([...doc.roads, ...doc.items].map((o) => o.id));
    for (const o of [...doc.roads, ...doc.items]) if (o.par && !ids.has(o.par)) delete o.par;
  }
  if (!doc.groups) return;
  const n = new Map();
  for (const o of [...doc.roads, ...doc.items]) if (o.grp) n.set(o.grp, (n.get(o.grp) || 0) + 1);
  doc.groups = doc.groups.filter((g) => n.get(g.id) > 1);
  const ok = new Set(doc.groups.map((g) => g.id));
  for (const o of [...doc.roads, ...doc.items]) if (o.grp && !ok.has(o.grp)) delete o.grp;
  if (!doc.groups.length) delete doc.groups;
}
function newGroup(name) {
  const id = Math.max(0, ...(doc.groups || []).map((g) => g.id)) + 1;
  (doc.groups ??= []).push({ id, name: name || t().grpNew(id) });
  return id;
}
function groupChosen() {
  const l = multi();
  if (!l) { toast('info', t().grpNeedTwo, 3200); return; }
  if (wholeGroup()) return;
  const id = newGroup();
  for (const s of l) objOf(s).grp = id;
  SEL.open = 0;
  commit();
  toast('ok', t().grpDone(groupOf(objOf(sel)).name), 2200);
}
function ungroupChosen() {
  const gs = new Set(chosen().map((s) => objOf(s).grp).filter(Boolean));
  if (!gs.size) return;
  const l = [...gs].flatMap(members);
  for (const s of l) delete objOf(s).grp;
  setSelection(l.map(keyOf), sel);
  commit();
}

/* ---- undo, save, autosave ---- */
const STORE_KEY = 'cyberlands-track';
/** The number the next new object gets, as it was after the last change: what is not below it is new. */
let fresh = 1;
/** With a default parent chosen, whatever a tool draws or places hangs on it at once. */
function hangNew() {
  if (!doc.dpar || tool === 'sel' || tool === 'erase' || !anyObj(doc.dpar)) return;
  for (const s of allObjs()) { const o = objOf(s); if (o.id >= fresh && !o.par && !o.grp && o.id !== doc.dpar) o.par = doc.dpar; }
}
function commit() {
  followKids();
  if (KID?.on) MOV.settle(KID.h);
  XTR.refam();
  layBalls();
  hangNew();
  tidyGroups();
  fresh = doc.next;
  const s = JSON.stringify(doc);
  if (s === last) return;
  hist.push(last);
  if (hist.length > 60) hist.shift();
  fut = [];
  last = s;
  after();
}

let st = 0;
function after() {
  landOld = true;
  JNT.reset();
  if (OPS.S.ed) { OPS.sync(); OPS.refreshWelds(); }
  route = null;
  RT = null;
  PC.clear();
  syncModeSeg();
  updateDirtyIndicator();
  $('workspace').classList.toggle('no-roads', !doc.roads.length);
  clearTimeout(st);
  st = window.setTimeout(() => {
    if (TAURI) {
      invoke('autosave_track', { docJson: last }).catch(() => { $('stat').textContent = t().statAutosaveErr; });
    } else {
      try { localStorage.setItem(STORE_KEY, last); } catch { $('stat').textContent = t().statAutosaveErr; }
    }
  }, 350);
  panel();
  draw();
  ensureVfxLoop();
}

function load(d, keep, markClean = false) {
  doc = normalizeDoc(typeof d === 'string' ? JSON.parse(d) : d, { kinds: KIND_COLOR, feats: FEAT, items: IT }).doc;
  doc.mode = ['racing', 'arena', 'hybrid'].includes(doc.mode) ? doc.mode : 'racing';
  doc.weather = ['clear', 'rain', 'snow', 'lightning', 'storm'].includes(doc.weather) ? doc.weather : 'clear';
  doc.mood = WORLD_MOOD[doc.mood] ? doc.mood : 'day';
  doc.biome = BIOME_PALETTE[doc.biome] ? doc.biome : 'temperate';
  localizeBuiltInDoc(doc, currentLang);
  GC = new WeakMap();
  sel = null; KID = null; parPick = null;
  PL = null; BST = null;
  if (keep && OPS.S.ed && byId(OPS.S.ed)) sel = { r: byId(OPS.S.ed) }; else { OPS.S.ed = 0; OPS.S.psel = []; OPS.S.one = null; }
  if (typeof activeCamId !== 'undefined') { if (!keep || !getActiveCamera()) { activeCamId = null; pilotCam = false; } }
  act = null;
  jA = null;
  fresh = doc.next;
  last = JSON.stringify(doc);
  if (markClean) savedSnapshot = last;
  if (!keep) { hist = []; fut = []; }
  $('name').value = doc.name || '';
  $('stat').textContent = '';
  after();
}

const undo = () => { if (hist.length) { fut.push(last); load(hist.pop(), 1); } };
const redo = () => { if (fut.length) { hist.push(last); load(fut.pop(), 1); } };

function syncModeSeg() {
  if (!doc) return;
  for (const b of $('mode-seg').querySelectorAll('button')) {
    b.classList.toggle('on', b.dataset.mode === (doc.mode || 'racing'));
  }
}

/* ---- route solver ---- */
let RT = null;
const isDriveRoad = (r) => !['field', 'river', 'rail', 'ball'].includes(r.kind);

function crossings() {
  const out = [];
  const R = doc.roads;
  for (let a = 0; a < R.length; a++) {
    for (let b = a + 1; b < R.length; b++) {
      if (!isDriveRoad(R[a]) || !isDriveRoad(R[b])) continue;
      const A = geo(R[a]), B_ = geo(R[b]);
      if (A.box[0] > B_.box[2] || B_.box[0] > A.box[2] || A.box[1] > B_.box[3] || B_.box[1] > A.box[3]) continue;
      for (let i = 0; i < A.N - 1; i++) {
        for (let j = 0; j < B_.N - 1; j++) {
          const x = A.X[i], y = A.Y[i], X = B_.X[j], Y = B_.Y[j];
          if (Math.abs(x - X) > 12 || Math.abs(y - Y) > 12) continue;
          const ax = A.X[i + 1] - x, ay = A.Y[i + 1] - y, bx = B_.X[j + 1] - X, by = B_.Y[j + 1] - Y;
          const den = ax * by - ay * bx;
          if (Math.abs(den) < 1e-9) continue;
          const tt = ((X - x) * by - (Y - y) * bx) / den;
          const uu = ((X - x) * ay - (Y - y) * ax) / den;
          if (tt < 0 || tt >= 1 || uu < 0 || uu >= 1 || Math.abs(A.Z[i] - B_.Z[j]) > 3) continue;
          const sa = A.S[i] + tt * (A.S[i + 1] - A.S[i]);
          const sb = B_.S[j] + uu * (B_.S[j + 1] - B_.S[j]);
          if (R[a].feats.some((f) => /^(br|tun)/.test(f.t) && has(R[a], f, sa)) || R[b].feats.some((f) => /^(br|tun)/.test(f.t) && has(R[b], f, sb))) continue;
          out.push([R[a], sa, R[b], sb]);
        }
      }
    }
  }
  return out;
}

function routes() {
  if (RT) return RT;
  const driveRoads = doc.roads.filter(isDriveRoad);
  if (!driveRoads.length) return (RT = {});
  const N = [], per = new Map(driveRoads.map((r) => [r, []])), E = [];
  const node = (r, s) => {
    if (!per.has(r)) return null;
    for (const n of per.get(r)) if (Math.abs(N[n].s - s) < 0.05) return n;
    N.push({ r, s }); E.push([]); per.get(r).push(N.length - 1); return N.length - 1;
  };
  const link = (a, b) => { if (a != null && b != null && a !== b) E[a].push({ to: b, d: 0 }); };
  const mark = (tp) => {
    const i = doc.items.find((x) => x.t === tp);
    if (!i) return null;
    if (i.r && byId(i.r) && per.has(byId(i.r))) return node(byId(i.r), i.s);
    const p = pos(i), q = nearest(p.x, p.y, 40);
    return q && per.has(q.r) ? node(q.r, q.s) : null;
  };
  const S0 = mark('start'), F0 = mark('finish'), loose = [], shuts = new Set();
  let start = S0;

  for (const r of driveRoads) {
    if (!r.closed) {
      const g = geo(r);
      for (const e of [0, 1]) {
        const s = e ? g.L : 0, n = node(r, s), p = at(r, s);
        let b = null;
        for (const q of driveRoads) {
          if (q === r) continue;
          const k = over(q, p.x, p.y, p.w / 2 + 4);
          if (k && Math.abs(at(q, k.s).z - p.z) < 9 && (!b || k.d < b.d)) b = k;
        }
        if (b) {
          N[n].joined = 1;
          const o = at(r, clamp(e ? g.L - b.w / 2 - p.w / 2 - 3 : b.w / 2 + p.w / 2 + 3, 0, g.L));
          if (JNT.shut(b.r, b.s, [o.x, o.y])) shuts.add(b.r.name);
          else { const m = node(b.r, b.s); if (e) link(n, m); else link(m, n); }
        }
        else loose.push([r, e]);
      }
    }
  }
  for (const [a, sa, b, sb] of crossings()) {
    if (JNT.shut(a, sa) || JNT.shut(b, sb)) { shuts.add((JNT.shut(a, sa) ? a : b).name); continue; }
    const x = node(a, sa), y = node(b, sb);
    if (x != null && y != null && !N[x].joined && !N[y].joined) { link(x, y); link(y, x); }
  }
  if (start == null) start = node(driveRoads[0], 0);

  for (const r of driveRoads) {
    const l = per.get(r).sort((a, b) => N[a].s - N[b].s), g = geo(r), blk = r.feats.filter((f) => f.t === 'block');
    const go = (a, b) => {
      const A = N[a].s, B_ = N[b].s, len = r.closed ? mod(B_ - A, g.L) || g.L : B_ - A;
      if (blk.some((f) => has(r, f, A + 0.1) || (r.closed ? mod(f.a - A, g.L) < len : f.a >= A && f.a < B_))) return;
      let d = at(r, B_).d - at(r, A).d;
      if (r.closed && B_ <= A) d += g.L3;
      E[a].push({ to: b, d, r, a: A, b: B_, len });
    };
    for (let i = 0; i < l.length - 1; i++) go(l[i], l[i + 1]);
    if (r.closed && l.length) go(l.at(-1), l[0]);
  }
  for (const r of driveRoads) {
    if (r.closed && r.fill) {
      const l = per.get(r);
      for (const a of l) for (const b of l) if (a !== b) {
        const p = at(r, N[a].s), q = at(r, N[b].s);
        let ok = true;
        for (let i = 1; i < 10 && ok; i++) ok = inside(r, p.x + ((q.x - p.x) * i) / 10, p.y + ((q.y - p.y) * i) / 10);
        if (ok) E[a].push({ to: b, d: hyp(p.x - q.x, p.y - q.y, p.z - q.z), ch: [p, q] });
      }
    }
  }
  const near0 = F0 != null && N[F0].r === N[start].r && N[F0].r.closed && Math.min(mod(N[F0].s - N[start].s, geo(N[F0].r).L), mod(N[start].s - N[F0].s, geo(N[F0].r).L)) < 20;
  let lap = F0 == null || near0, mn = null, mx = null, cnt = 0, steps = 0;
  const path = [], seen = new Uint8Array(N.length);
  const hit = (d) => { cnt++; if (!mn || d < mn.d) mn = { d, p: [...path] }; if (!mx || d > mx.d) mx = { d, p: [...path] }; };
  let goal = lap ? (n) => n === start : (n) => n === F0;
  const dfs = (n, d) => {
    if (steps++ > 300000) return;
    for (const e of E[n]) {
      path.push(e);
      if (goal(e.to)) hit(d + e.d);
      else if (!seen[e.to]) { seen[e.to] = 1; dfs(e.to, d + e.d); seen[e.to] = 0; }
      path.pop();
    }
  };
  seen[start] = 1; dfs(start, 0);
  if (!mn && F0 == null) { lap = false; goal = (n) => !E[n].length; dfs(start, 0); }
  return (RT = { mn, mx, cnt, lap, cut: steps > 300000, noStart: S0 == null, noFinish: F0 == null, start: N[start], loose, shuts: [...shuts] });
}

/* ---- 2D canvas item glyph renderer (clean vector shapes for map markers) ---- */
function drawItemGlyph(c, tp, it = {}) {
  const F = (k) => { c.fillStyle = k; c.fill(); };
  const L = (k, w = 0.07) => { c.strokeStyle = k; c.lineWidth = w; c.stroke(); };
  const P_ = (...a) => { c.beginPath(); for (let i = 0; i < a.length; i += 2) i ? c.lineTo(a[i], a[i + 1]) : c.moveTo(a[i], a[i + 1]); c.closePath(); };
  const C = (x, y, r) => { c.beginPath(); c.arc(x, y, r, 0, TAU); };
  const B_ = (x, y, w, h, k) => { c.fillStyle = k; c.fillRect(x, y, w, h); };

  switch (tp) {
    case 'kick':
      P_(-0.5, -0.36, 0.42, -0.36, 0.42, 0.36, -0.5, 0.36); F('#ffd34d');
      P_(-0.42, 0, 0.05, -0.26, -0.08, 0, 0.05, 0.26); F('#1d1a10');
      P_(-0.08, 0, 0.34, -0.26, 0.2, 0, 0.34, 0.26); F('#1d1a10');
      B_(0.42, -0.36, 0.08, 0.72, '#c2401f');
      break;
    case 'jpad':
      B_(-0.48, -0.42, 0.96, 0.84, '#0f3632');
      c.strokeStyle = '#39f0d8'; c.lineWidth = 0.08; c.strokeRect(-0.48, -0.42, 0.96, 0.84);
      for (const x of [-0.26, 0.08]) { P_(x, -0.28, x + 0.14, -0.28, x + 0.32, 0, x + 0.14, 0.28, x, 0.28, x + 0.18, 0); F('#d4ff3a'); }
      break;
    case 'turnl': case 'turnr': {
      const s = tp === 'turnl' ? 1 : -1;
      B_(-0.5, -0.28, 1, 0.56, '#2f2a3d'); B_(-0.5, -0.28, 0.08, 0.56, '#e0b92c'); B_(0.42, -0.28, 0.08, 0.56, '#e0b92c');
      for (let i = -1; i < 2; i++) { const x = i * 0.25; for (const y of [-0.2, 0.2]) { P_(x - s * 0.13, 0, x + s * 0.01, 0, x + s * 0.13, y, x - s * 0.01, y); F('#ffe23a'); } }
      B_(-0.5, 0.28, 1, 0.07, '#ffffff');
      break;
    }
    case 'start': case 'finish':
      for (let i = 0; i < 8; i++) for (let j = 0; j < 2; j++) B_(-0.12 + j * 0.12, -0.5 + i * 0.125, 0.12, 0.125, (i + j) % 2 ? '#fff' : tp === 'start' ? '#1f9d57' : '#111');
      break;
    case 'spawn': case 'sprace': case 'sparena': case 'spworld': case 'spchal':
      C(0, 0, 0.48); F('#162112'); L(SPAWN_TINT[tp] || '#d4ff3a', 0.1);
      P_(0.32, 0, -0.22, -0.26, -0.08, 0, -0.22, 0.26); F(SPAWN_TINT[tp] || '#d4ff3a');
      break;
    case 'boss':
      C(0, 0, 0.5); F('rgba(255,60,95,0.28)'); L('#ff4d6d', 0.1);
      P_(0, -0.32, 0.3, 0.22, -0.3, 0.22); F('#ff4d6d');
      C(0, 0.02, 0.12); F('#0d0e10');
      break;
    case 'weapon': {
      const col = WEAPON_COLOR[it.weapon] || '#ff6b35';
      C(0, 0, 0.46); F('#191b20'); L(col, 0.11);
      C(0, 0, 0.18); F(col);
      break;
    }
    case 'heal':
      B_(-0.44, -0.44, 0.88, 0.88, '#174730');
      c.strokeStyle = '#47d98c'; c.lineWidth = 0.09; c.strokeRect(-0.44, -0.44, 0.88, 0.88);
      B_(-0.12, -0.3, 0.24, 0.6, '#ffffff');
      B_(-0.3, -0.12, 0.6, 0.24, '#ffffff');
      break;
    case 'shield':
      P_(0, -0.46, 0.4, -0.2, 0.34, 0.24, 0, 0.48, -0.34, 0.24, -0.4, -0.2);
      F('#12364a'); L('#38bdf8', 0.1);
      break;
    case 'portal': {
      const col = PORTAL_COLOR[it.pair] || '#c084fc';
      C(0, 0, 0.48); F('#181326'); L(col, 0.12);
      C(0, 0, 0.24); L('#ffffff', 0.07);
      break;
    }
    case 'rtrap':
      P_(0, -0.46, 0.46, 0.4, -0.46, 0.4); F('#2c2210'); L('#f5c451', 0.1);
      c.fillStyle = '#f5c451'; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.save(); c.scale(0.08, 0.08); c.font = '800 7px sans-serif'; c.fillText('?', 0, 1.5); c.restore();
      break;
    case 'saw':
      c.beginPath(); for (let i = 0; i < 20; i++) { const r = i % 2 ? 0.36 : 0.5; const a = (i / 20) * TAU; c.lineTo(Math.cos(a) * r, Math.sin(a) * r); }
      F('#d9dee2'); C(0, 0, 0.28); F('#8d969d'); C(0, 0, 0.1); F('#e53935');
      break;
    case 'laser':
      B_(-0.14, -0.5, 0.28, 0.18, '#555f66'); B_(-0.14, 0.32, 0.28, 0.18, '#555f66');
      for (const x of [-0.08, 0, 0.08]) B_(x - 0.02, -0.32, 0.04, 0.64, '#ff3030');
      break;
    case 'thorns':
      for (let i = 0; i < 5; i++) { const y = -0.42 + i * 0.21; P_(-0.2, y - 0.07, 0.28, y, -0.2, y + 0.07); F(i % 2 ? '#cfa873' : '#e4c491'); }
      break;
    case 'cata':
      B_(-0.36, -0.3, 0.5, 0.1, '#8a5a2c'); B_(-0.36, 0.2, 0.5, 0.1, '#8a5a2c'); B_(-0.2, -0.05, 0.42, 0.1, '#b27a43');
      C(0.28, 0, 0.22); F('#4a4f55');
      break;
    case 'mine':
      C(0, 0, 0.36); F('#2c3038'); L('#94a3b8', 0.08);
      C(0, 0, 0.15); F('#ff3b3b');
      break;
    case 'flame':
      C(0, 0, 0.46); F('#3b180c'); L('#ff7a29', 0.1);
      C(0, 0, 0.24); F('#ffd34d');
      break;
    case 'crusher':
      B_(-0.46, -0.46, 0.92, 0.92, '#2d3138');
      c.strokeStyle = '#f5c451'; c.lineWidth = 0.09; c.strokeRect(-0.46, -0.46, 0.92, 0.92);
      P_(-0.36, -0.36, 0.36, 0.36); L('#ff6b6b', 0.09);
      P_(0.36, -0.36, -0.36, 0.36); L('#ff6b6b', 0.09);
      break;
    case 'easter':
      C(0, 0, 0.48); F('rgba(255,216,77,0.22)'); L('#ffd84d', 0.1);
      P_(0, -0.36, 0.26, 0, 0, 0.36, -0.26, 0); F('#ffd84d');
      break;
    case 'switch':
      B_(-0.4, -0.4, 0.8, 0.8, '#1e293b');
      c.strokeStyle = '#d4ff3a'; c.lineWidth = 0.09; c.strokeRect(-0.4, -0.4, 0.8, 0.8);
      C(0, 0, 0.18); F('#d4ff3a');
      break;
    case 'pine':
      C(0, 0, 0.48); F('#2c6b43'); C(0, 0, 0.3); F('#47d98c'); C(0, 0, 0.1); F('#b27a43');
      break;
    case 'blue': case 'orange':
      C(0, 0, 0.48); F(tp === 'blue' ? '#1c5fa8' : '#a8521c');
      C(0, 0, 0.34); F(tp === 'blue' ? '#58c4ff' : '#ffa23d');
      C(-0.1, -0.1, 0.1); F('#fff');
      break;
    case 'box':
      B_(-0.45, -0.45, 0.9, 0.9, '#7a35c9'); B_(-0.36, -0.36, 0.72, 0.72, '#a45cf0');
      c.fillStyle = '#fff'; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.save(); c.scale(0.1, 0.1); c.font = '700 7px sans-serif'; c.fillText('?', 0, 0.4); c.restore();
      break;
    case 'turbo':
      B_(-0.5, -0.36, 1, 0.72, '#10383d');
      for (let i = 0; i < 3; i++) { const x = -0.38 + i * 0.27; P_(x, -0.28, x + 0.12, -0.28, x + 0.32, 0, x + 0.12, 0.28, x, 0.28, x + 0.2, 0); F('#39f0d8'); }
      break;
    case 'group':
      c.strokeStyle = '#38bdf8'; c.lineWidth = 0.08; c.setLineDash([0.16, 0.1]);
      c.strokeRect(-0.44, -0.44, 0.88, 0.88); c.setLineDash([]);
      P_(0, -0.26, 0.26, 0, 0, 0.26, -0.26, 0); F('#ffffff');
      break;
  }
}

/* ---- 2D drawing ---- */
const cv = $('map');
const cx = cv.getContext('2d');
const pv = $('profc');
const px = pv.getContext('2d');
// VW, VH: the view that is being worked in. FW, FH: the whole picture; OX, OY: where the view starts in it.
let VW = 0, VH = 0, PW = 0, PH = 0, req = 0, FW = 0, FH = 0, OX = 0, OY = 0, passive = false;
const PC = new Map();
const RP = new WeakMap();

const sx = (x, v = view) => VW / 2 + (x - v.x) * v.k;
const sy = (y, v = view) => VH / 2 - (y - v.y) * v.k;
const wx = (X) => view.x + (X - VW / 2) / view.k;
const wy = (Y) => view.y - (Y - VH / 2) / view.k;

function draw(keep) {
  if (!doc) return;
  followKids();
  if (!keep) meshOld = true;
  if (!req) {
    req = requestAnimationFrame(() => {
      req = 0;
      paintAll();
      profile();
      statusInfo();
    });
  }
}

function strip(c, r, a, b) {
  const g = geo(r), L = g.L;
  const seg = (A, B_) => {
    const l = [];
    for (let i = Math.floor(idx(g, A)); i < g.N && g.S[i] < B_; i++) if (g.S[i] > A) l.push(g.S[i]);
    l.unshift(A); l.push(B_);
    const e = [];
    for (const s of l) {
      const p = at(r, s === L ? L - 0.001 : s);
      e.push([...eg(r, p, 1), ...eg(r, p, -1)]);
    }
    e.forEach((q, i) => (i ? c.lineTo(sx(q[0]), sy(q[1])) : c.moveTo(sx(q[0]), sy(q[1]))));
    e.reverse().forEach((q) => c.lineTo(sx(q[2]), sy(q[3])));
    c.closePath();
  };
  c.beginPath();
  if (r.closed) {
    a = mod(a, L); b = mod(b, L);
    if (b <= a) { seg(a, L); if (b > 0.01) seg(0, b); return; }
  }
  seg(a, b);
}

function line(c, r, a, b, off = 0) {
  const g = geo(r), L = g.L;
  const seg = (A, B_) => {
    const n = Math.max(1, Math.ceil((B_ - A) / 3));
    for (let i = 0; i <= n; i++) {
      const p = at(r, Math.min(A + ((B_ - A) * i) / n, L - 0.001)), q = eg(r, p, (2 * off) / p.w);
      const X = sx(q[0]), Y = sy(q[1]);
      i ? c.lineTo(X, Y) : c.moveTo(X, Y);
    }
  };
  c.beginPath();
  if (r.closed) {
    a = mod(a, L); b = mod(b, L);
    if (b <= a) { seg(a, L); seg(0, b); return; }
  }
  seg(a, b);
}

function band(c, r, f) {
  const g = geo(r), L = g.L, l = flen(r, f), n = Math.max(1, Math.ceil(l / 3));
  c.beginPath();
  for (const o of [1, -1]) {
    if ((f.sd === 'left' && o < 0) || (f.sd === 'right' && o > 0)) continue;
    const A = [], B_ = [];
    for (let i = 0; i <= n; i++) {
      const p = at(r, r.closed ? f.a + (l * i) / n : Math.min(f.a + (l * i) / n, L - 0.001));
      const h = f.w * Math.min(1, r.closed && l > L - 1 ? 1 : 0.25 + (Math.min(i, n - i) * 3) / f.w);
      const a = eg(r, p, o, -1), b = eg(r, p, o, h);
      A.push([sx(a[0]), sy(a[1])]);
      B_.push([sx(b[0]), sy(b[1])]);
    }
    for (let i = 0; i < n; i++) {
      const q = o > 0 ? [A[i], A[i + 1], B_[i + 1], B_[i]] : [B_[i], B_[i + 1], A[i + 1], A[i]];
      q.forEach((v, j) => (j ? c.lineTo(...v) : c.moveTo(...v)));
      c.closePath();
    }
  }
}

function verge(c, r, f, on) {
  band(c, r, f);
  c.fillStyle = '#5d8a45'; c.strokeStyle = on ? '#ffffff' : '#5d8a45'; c.lineWidth = on ? 3 : 1;
  c.stroke(); c.fill();
  const l = flen(r, f), d = Math.max(7, 16 / view.k);
  if (view.k > 0.25) {
    c.strokeStyle = '#a7d177'; c.lineWidth = 1.3; c.beginPath();
    for (let s = d / 2, i = 0; s < l; s += d, i++) {
      for (const o of [1, -1]) {
        if ((f.sd === 'left' && o < 0) || (f.sd === 'right' && o > 0)) continue;
        const q = eg(r, at(r, f.a + s), o, f.w * (i % 2 ? 0.35 : 0.65)), X = sx(q[0]), Y = sy(q[1]);
        for (const tt of [-3, 0, 3]) { c.moveTo(X + tt * 0.5, Y + 3); c.lineTo(X + tt, Y - 3); }
      }
    }
    c.stroke();
  }
}

function onVerge(m) {
  for (const r of vRoads()) {
    for (const f of r.feats) {
      if (f.t === 'verge') {
        const q = near(r, m.x, m.y, 120);
        if (q && q.d < q.w / 2 + f.w && has(r, f, q.s) && (f.sd === 'both' || (f.sd === 'left') === q.side > 0)) return { r, f };
      }
    }
  }
  return null;
}

function roadPath(r) {
  const k = r.id + '|' + view.x + '|' + view.y + '|' + view.k + '|' + VW + '|' + VH;
  let c = RP.get(r);
  if (c && c.k === k && c.g === geo(r)) return c;
  const g = geo(r), b = new Path2D(), U = new Path2D(), D = new Path2D();
  const q = (p, i, j) => {
    p.moveTo(sx(g.LX[i]), sy(g.LY[i])); p.lineTo(sx(g.LX[j]), sy(g.LY[j]));
    p.lineTo(sx(g.RX[j]), sy(g.RY[j])); p.lineTo(sx(g.RX[i]), sy(g.RY[i])); p.closePath();
  };
  // Only the stretches that are in the picture.
  const e = 30 / view.k, x0 = wx(0) - e, x1 = wx(VW) + e, y0 = wy(VH) - e, y1 = wy(0) + e, on = (i) => { const w = g.W[i] + STEP; return g.X[i] > x0 - w && g.X[i] < x1 + w && g.Y[i] > y0 - w && g.Y[i] < y1 + w; };
  for (let i = 0; i < g.N - 1; i++) if (r.id < 0 || on(i)) q(b, i, i + 1);
  for (let i = 0; i < g.N - 1; i += SUB) {
    if (!on(i) && !on(i + SUB)) continue;
    const j = i + SUB, sl = (g.Z[j] - g.Z[i]) / (g.S[j] - g.S[i] || 1);
    if (Math.abs(sl) > 0.035) for (let m = i; m < j; m++) q(sl > 0 ? U : D, m, m + 1);
  }
  let z = 0; for (const v of g.Z) z += v;
  c = { k, g: geo(r), b, U, D, z: z / g.N };
  RP.set(r, c);
  return c;
}

function text(c, s, x, y, o = {}) {
  if (x < -320 || x > VW + 320 || y < -40 || y > VH + 40) return;
  c.font = `${o.b ? 650 : 500} ${o.z || 11.5}px "Noto Sans Local","Noto Sans Georgian Local","Segoe UI",sans-serif`;
  const w = c.measureText(s).width + 11, h = (o.z || 11.5) + 7;
  x = clamp(x, w / 2 + 2, VW - w / 2 - 2);
  if (o.boxes) {
    for (const b of o.boxes) if (Math.abs(b[0] - x) < (b[2] + w) / 2 && Math.abs(b[1] - y) < (b[3] + h) / 2) return false;
    o.boxes.push([x, y, w, h]);
  }
  c.fillStyle = o.bg || 'rgba(13, 14, 16, 0.88)';
  c.beginPath(); c.roundRect(x - w / 2, y - h / 2, w, h, 5); c.fill();
  c.fillStyle = o.c || '#f1f2f4';
  c.textAlign = 'center'; c.textBaseline = 'middle';
  c.fillText(s, x, y + 0.5);
  return true;
}

const flabel = (r, f) => {
  const k = FEAT[f.t], l = Math.round(flen(r, f)), L = t();
  if (k.side) return L.labelFieldVerge(m0(f.w), Math.round(f.h));
  if (k.tilt) return `${tname(f.t)} ${Math.round(f.h)}°`;
  if (k.fence) return `${tname(f.t)} ${m1(f.h)}`;
  if (f.t === 'wfall') return `${tname(f.t)} ${m1(f.h)}`;
  return tname(f.t) + (f.t === 'gap' ? ` ${l} ${L.unitM}` + (f.h > 0 ? L.labelGapDown(m1(f.h)) : f.h < 0 ? L.labelGapUp(m1(-f.h)) : '') : k.step || k.bell ? ` ${(k.step || k.bell) > 0 ? '+' : '−'}${m1(Math.abs(f.h))}` : ` ${l} ${L.unitM}`);
};

/** 2D: whether an object can be in the picture at all. */
function inPicture(it, p) {
  const m = 70 + Math.max(it.size || 0, it.w || 0, it.d || 0, it.t === 'train' ? 90 : 0) * 0.8 * view.k, X = sx(p.x), Y = sy(p.y);
  return X > -m && X < VW + m && Y > -m && Y < VH + m;
}
function paintItem(c, it) {
  if (!inPicture(it, pos(it))) return;
  if (it.t === 'easter' && it.hidden && !O.secrets) return;
  const o = IT[it.t];
  const p = pos(it);
  const X = sx(p.x);
  const Y = sy(p.y);
  let S = it.size;
  if (o.one) S = it.r && byId(it.r) ? at(byId(it.r), it.s).w : 30;
  const m = S * view.k;
  if (X < -m - 80 || Y < -m - 80 || X > VW + m + 80 || Y > VH + m + 80) return;

  if (it.t === 'note') { text(c, it.text || '…', X, Y, { z: 12, bg: '#ffe9a8', c: '#231b06' }); return; }

  if (it.t === 'group') {
    const b = groupBounds(it), hi = isSel(it);
    const x0 = sx(b.x0), y0 = sy(b.y1), bw = sx(b.x1) - x0, bh = sy(b.y0) - y0;
    c.save();
    // Dashed obsidian/cyan bounding frame around children (or size box if empty)
    c.fillStyle = hi ? 'rgba(255,255,255,0.08)' : 'rgba(56,189,248,0.06)';
    c.fillRect(x0, y0, bw, bh);
    c.strokeStyle = hi ? '#ffffff' : 'rgba(56,189,248,0.82)';
    c.lineWidth = hi ? 2.2 : 1.6;
    c.setLineDash([7, 5]);
    c.strokeRect(x0, y0, bw, bh);
    c.setLineDash([]);
    // Crisp corner brackets
    const cr = Math.min(10, Math.abs(bw) * 0.25, Math.abs(bh) * 0.25);
    c.strokeStyle = hi ? '#ffffff' : '#38bdf8'; c.lineWidth = 2.2;
    c.beginPath();
    for (const [cx_, dx_] of [[x0, cr], [x0 + bw, -cr]]) for (const [cy_, dy_] of [[y0, cr], [y0 + bh, -cr]]) {
      c.moveTo(cx_ + dx_, cy_); c.lineTo(cx_, cy_); c.lineTo(cx_, cy_ + dy_);
    }
    c.stroke();
    // Selectable glowing center pivot diamond + mini axes
    const pr = hi ? 11 : 9.5;
    c.beginPath();
    c.moveTo(X, Y - pr); c.lineTo(X + pr, Y); c.lineTo(X, Y + pr); c.lineTo(X - pr, Y); c.closePath();
    c.fillStyle = 'rgba(13,14,17,0.94)'; c.fill();
    c.strokeStyle = hi ? '#ffffff' : '#38bdf8'; c.lineWidth = hi ? 2.4 : 2; c.stroke();
    // Mini X/Y pivot axes inside marker
    c.strokeStyle = '#ff4d5e'; c.lineWidth = 1.6;
    c.beginPath(); c.moveTo(X, Y); c.lineTo(X + pr * 0.65, Y); c.stroke();
    c.strokeStyle = '#f1f2f4'; c.lineWidth = 1.6;
    c.beginPath(); c.moveTo(X, Y); c.lineTo(X, Y - pr * 0.65); c.stroke();
    c.beginPath(); c.arc(X, Y, 2.5, 0, TAU); c.fillStyle = '#ffffff'; c.fill();
    c.restore();
    return;
  }

  if (it.t === 'arena') {
    const poly = arenaPoly(it);
    c.beginPath();
    poly.forEach((pt, idx_) => (idx_ ? c.lineTo(sx(pt[0]), sy(pt[1])) : c.moveTo(sx(pt[0]), sy(pt[1]))));
    c.closePath();
    c.fillStyle = ARENA_MAT_COLOR[it.mat] || '#5c626b';
    c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : (it.wallH > 0 ? '#cbd5e1' : '#2e333c');
    c.lineWidth = it.wallH > 0 ? Math.max(2.5, Math.min(6, it.wallH * view.k * 0.3)) : 2;
    c.stroke();
    // Subtle inner battle markings
    c.save();
    c.strokeStyle = 'rgba(255,255,255,0.18)';
    c.setLineDash([6, 6]);
    c.lineWidth = 1.2;
    c.beginPath(); c.arc(X, Y, Math.max(12, m * 0.25), 0, TAU); c.stroke();
    c.setLineDash([]);
    c.restore();
    return;
  }

  if (it.t === 'mount') {
    const r = Math.max(m / 2, 10);
    for (let ring = 3; ring >= 1; ring--) {
      const rr = (r * ring) / 3;
      c.beginPath();
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * TAU + (it.id % 5) * 0.4;
        const wob = 0.84 + ((i * 7 + it.id) % 5) * 0.07;
        const px_ = X + Math.cos(a) * rr * wob;
        const py_ = Y + Math.sin(a) * rr * wob;
        i ? c.lineTo(px_, py_) : c.moveTo(px_, py_);
      }
      c.closePath();
      c.fillStyle = ring === 1 ? '#e2e8f0' : ring === 2 ? '#64748b' : '#3d474d';
      c.fill();
      c.strokeStyle = isSel(it) ? '#ffffff' : 'rgba(15,23,42,0.5)';
      c.lineWidth = 1.2;
      c.stroke();
    }
    return;
  }

  if (it.t === 'rock') {
    rock2(c, it, X, Y, Math.max(m / 2, 6), isSel(it));
    return;
  }

  if (it.t === 'bldg' || it.t === 'bunker' || it.t === 'wall' || it.t === 'secretwall') {
    const wPx = Math.max((it.w || it.size) * view.k, 10);
    const dPx = Math.max((it.d || (it.t === 'wall' || it.t === 'secretwall' ? 4 : it.size * 0.85)) * view.k, it.t === 'wall' || it.t === 'secretwall' ? 5 : 10);
    c.save();
    c.translate(X, Y);
    c.rotate(-p.a);
    // Drop shadow
    c.fillStyle = 'rgba(0,0,0,0.35)';
    c.fillRect(-wPx / 2 + 3, -dPx / 2 + 3, wPx, dPx);
    if (it.t === 'bldg') {
      c.fillStyle = '#334155';
      c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.fillStyle = '#475569';
      c.fillRect(-wPx * 0.36, -dPx * 0.36, wPx * 0.72, dPx * 0.72);
      c.strokeStyle = isSel(it) ? '#ffffff' : it.destructible ? '#f5c451' : '#94a3b8';
      c.lineWidth = isSel(it) ? 2.4 : 1.6;
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    } else if (it.t === 'bunker') {
      c.fillStyle = '#525b66';
      c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.fillStyle = '#1e2228';
      c.fillRect(-wPx * 0.3, -dPx * 0.14, wPx * 0.6, dPx * 0.28);
      c.strokeStyle = isSel(it) ? '#ffffff' : '#cbd5e1';
      c.lineWidth = 1.6;
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    } else if (it.t === 'wall') {
      c.fillStyle = '#788494';
      c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = isSel(it) ? '#ffffff' : it.destructible ? '#f5c451' : '#cbd5e1';
      c.lineWidth = 1.5;
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    } else {
      // secretwall
      c.fillStyle = '#5d5568';
      c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = '#ffd84d';
      c.lineWidth = 2;
      c.setLineDash([4, 3]);
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.setLineDash([]);
    }
    c.restore();
    return;
  }

  if (it.t === 'zone' || it.t === 'safezone' || it.t === 'deathzone') {
    const col = it.t === 'safezone' ? '#38bdf8' : it.t === 'deathzone' ? '#ff4d6d' : (it.color || '#c084fc');
    c.save();
    c.translate(X, Y);
    c.rotate(-p.a);
    if (it.t === 'deathzone' || (it.t === 'zone' && it.shape === 'rect')) {
      const wPx = Math.max((it.w || it.size) * view.k, 24);
      const dPx = Math.max((it.d || it.size) * view.k, 24);
      c.fillStyle = col + '22'; c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = isSel(it) ? '#ffffff' : col; c.lineWidth = 2; c.setLineDash([8, 5]);
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx); c.setLineDash([]);
    } else {
      const r = Math.max(m / 2, 18);
      c.beginPath(); c.arc(0, 0, r, 0, TAU);
      c.fillStyle = col + '1e'; c.fill();
      c.strokeStyle = isSel(it) ? '#ffffff' : col; c.lineWidth = it.t === 'safezone' ? 2.6 : 2;
      c.setLineDash([9, 5]); c.stroke(); c.setLineDash([]);
    }
    c.restore();
    return;
  }

  if (it.t === 'prompt_pin') {
    const col = it.priority === 'hero' ? '#f4f5f7' : it.priority === 'gameplay' ? '#38bdf8' : '#c084fc';
    c.save(); c.translate(X, Y);
    c.beginPath(); c.arc(0, 0, 11, 0, TAU);
    c.fillStyle = 'rgba(13,14,16,0.92)'; c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : col; c.lineWidth = 2.2; c.stroke();
    c.fillStyle = col; c.beginPath();
    c.moveTo(0, -6); c.lineTo(2, -2); c.lineTo(6, 0); c.lineTo(2, 2); c.lineTo(0, 6); c.lineTo(-2, 2); c.lineTo(-6, 0); c.lineTo(-2, -2);
    c.closePath(); c.fill();
    c.restore();
    return;
  }

  if (it.t === 'cam_pin') {
    c.save(); c.translate(X, Y); c.rotate(-p.a);
    // FOV cone wedge facing +X
    c.fillStyle = 'rgba(56,189,248,0.18)';
    c.beginPath(); c.moveTo(6, 0); c.lineTo(36, -18); c.lineTo(36, 18); c.closePath(); c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : '#38bdf8'; c.lineWidth = 1.6;
    c.beginPath(); c.moveTo(6, 0); c.lineTo(34, -17); c.moveTo(6, 0); c.lineTo(34, 17); c.stroke();
    c.fillStyle = '#0f172a'; c.fillRect(-9, -6.5, 16, 13); c.strokeRect(-9, -6.5, 16, 13);
    c.fillStyle = '#38bdf8'; c.beginPath(); c.arc(-1, 0, 3, 0, TAU); c.fill();
    c.restore();
    return;
  }

  if (it.t === 'scale_ref') {
    const dims = { car: [4.8, 2.1], truck: [9.5, 2.6], human: [1.2, 1.2] }[it.refKind || 'car'] || [4.8, 2.1];
    const wPx = Math.max(dims[0] * view.k, 10), dPx = Math.max(dims[1] * view.k, 6);
    c.save(); c.translate(X, Y); c.rotate(-p.a);
    c.fillStyle = '#f5c451'; c.strokeStyle = isSel(it) ? '#ffffff' : '#1e1b10'; c.lineWidth = 1.5;
    c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx); c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    c.fillStyle = '#0ea5e9'; c.fillRect(wPx * 0.1, -dPx * 0.36, wPx * 0.26, dPx * 0.72);
    c.restore();
    return;
  }

  if (it.t === 'flow_arrow') {
    const lenPx = Math.max((it.w || it.size || 42) * view.k, 22);
    const col = FLOW_COLOR[it.flowKind || 'route'] || '#38bdf8';
    c.save(); c.translate(X, Y); c.rotate(-p.a);
    c.strokeStyle = isSel(it) ? '#ffffff' : col; c.lineWidth = 3;
    if (it.flowKind === 'sightline' || it.flowKind === 'flank') c.setLineDash([7, 4]);
    c.beginPath(); c.moveTo(-lenPx / 2, 0); c.lineTo(lenPx / 2 - 8, 0); c.stroke(); c.setLineDash([]);
    c.fillStyle = col;
    c.beginPath(); c.moveTo(lenPx / 2, 0); c.lineTo(lenPx / 2 - 12, -6.5); c.lineTo(lenPx / 2 - 9, 0); c.lineTo(lenPx / 2 - 12, 6.5); c.closePath(); c.fill();
    c.restore();
    return;
  }

  if (['grandstand', 'gate', 'lighttower', 'fueltank', 'container', 'crane', 'helipad', 'garage', 'blockout'].includes(it.t)) {
    const wPx = Math.max((it.w || it.size) * view.k, 12);
    const dPx = Math.max((it.d || (it.t === 'gate' || it.t === 'crane' ? 8 : it.size)) * view.k, 8);
    c.save(); c.translate(X, Y); c.rotate(-p.a);
    const hi = isSel(it);
    if (it.t === 'helipad') {
      const r = Math.max(m / 2, 12);
      c.beginPath(); c.arc(0, 0, r, 0, TAU); c.fillStyle = '#334155'; c.fill();
      c.strokeStyle = hi ? '#ffffff' : '#f5c451'; c.lineWidth = 2; c.stroke();
      c.fillStyle = '#ffd84d'; c.font = `800 ${Math.max(10, Math.round(r * 0.9))}px sans-serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillText('H', 0, 1);
    } else if (it.t === 'lighttower') {
      c.beginPath(); c.arc(0, 0, Math.max(6, m * 0.45), 0, TAU);
      c.fillStyle = 'rgba(253,224,71,0.32)'; c.fill();
      c.strokeStyle = hi ? '#ffffff' : '#fde047'; c.lineWidth = 2; c.stroke();
      c.fillStyle = '#fff9c4'; c.beginPath(); c.arc(0, 0, 3.2, 0, TAU); c.fill();
    } else if (it.t === 'fueltank') {
      c.fillStyle = '#c93d32'; c.beginPath(); c.roundRect(-wPx / 2, -dPx / 2, wPx, dPx, dPx / 2); c.fill();
      c.strokeStyle = hi ? '#ffffff' : '#ffd84d'; c.lineWidth = 1.8; c.stroke();
      c.strokeStyle = 'rgba(255,107,74,0.28)'; c.setLineDash([4, 4]);
      c.beginPath(); c.arc(0, 0, Math.max(wPx * 0.9, 18), 0, TAU); c.stroke(); c.setLineDash([]);
    } else if (it.t === 'crane') {
      c.fillStyle = '#f5c451'; c.fillRect(-5, -5, 10, 10);
      c.strokeStyle = hi ? '#ffffff' : '#f5c451'; c.lineWidth = 3;
      c.beginPath(); c.moveTo(-wPx * 0.28, 0); c.lineTo(wPx * 0.72, 0); c.stroke();
      c.fillStyle = '#cbd5e1'; c.beginPath(); c.arc(wPx * 0.65, 0, 3.5, 0, TAU); c.fill();
    } else if (it.t === 'garage') {
      c.fillStyle = '#24352c'; c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = hi ? '#ffffff' : '#47d98c'; c.lineWidth = 2; c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.fillStyle = '#47d98c'; c.fillRect(wPx * 0.32, -dPx * 0.32, wPx * 0.18, dPx * 0.64);
    } else if (it.t === 'gate') {
      c.fillStyle = '#64748b'; c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = hi ? '#ffffff' : '#f5c451'; c.lineWidth = 2; c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    } else if (it.t === 'grandstand') {
      c.fillStyle = '#475569'; c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = '#94a3b8'; c.lineWidth = 1;
      for (let k = -0.3; k <= 0.31; k += 0.3) { c.beginPath(); c.moveTo(-wPx / 2, dPx * k); c.lineTo(wPx / 2, dPx * k); c.stroke(); }
      c.strokeStyle = hi ? '#ffffff' : '#cbd5e1'; c.lineWidth = 1.8; c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
    } else {
      // container / blockout
      const col = it.color || (it.t === 'container' ? '#fb923c' : '#8fb6ff'), round = it.t === 'blockout' && ['cyl', 'cone', 'dome', 'cap'].includes(it.shape);
      c.beginPath();
      if (round) c.arc(0, 0, Math.max(wPx, dPx) / 2, 0, TAU); else c.rect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.fillStyle = col + '55'; c.fill();
      c.strokeStyle = hi ? '#ffffff' : col; c.lineWidth = 1.8; c.stroke();
      if (round && it.shape !== 'cyl') { c.beginPath(); c.arc(0, 0, it.shape === 'cone' ? 1.8 : Math.max(wPx, dPx) * 0.28, 0, TAU); c.lineWidth = 1.2; c.stroke(); }
    }
    c.restore();
    return;
  }

  if (it.t === 'waterfall') {
    const wPx = Math.max((it.w || it.size) * view.k, 14);
    const hPx = Math.max((it.h || 24) * view.k * 0.45, 10);
    c.save();
    c.translate(X, Y);
    c.rotate(-p.a);
    // Cliff lip + falling water cascade + frothy splash pool
    c.fillStyle = '#475569';
    c.fillRect(-wPx / 2 - 2, -hPx * 0.65, wPx + 4, hPx * 0.4);
    c.fillStyle = '#22b8ff';
    c.fillRect(-wPx / 2, -hPx * 0.45, wPx, hPx * 0.9);
    c.strokeStyle = '#e0f2fe'; c.lineWidth = 1.4;
    for (let k = -0.32; k <= 0.33; k += 0.32) {
      c.beginPath(); c.moveTo(wPx * k, -hPx * 0.4); c.lineTo(wPx * k, hPx * 0.42); c.stroke();
    }
    c.beginPath(); c.ellipse(0, hPx * 0.55, wPx * 0.62, Math.max(5, hPx * 0.38), 0, 0, TAU);
    c.fillStyle = 'rgba(56,189,248,0.42)'; c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : '#bae6fd'; c.lineWidth = 1.7; c.stroke();
    c.restore();
    return;
  }

  if (it.t === 'cave' || it.t === 'mineshaft') {
    const wPx = Math.max((it.w || it.size) * view.k, 16);
    const dPx = Math.max((it.d || it.size * 0.85) * view.k, 14);
    c.save();
    c.translate(X, Y);
    c.rotate(-p.a);
    if (it.t === 'cave') {
      c.fillStyle = '#4e5964';
      c.beginPath();
      c.roundRect(-wPx / 2, -dPx / 2, wPx, dPx, Math.min(wPx, dPx) * 0.35);
      c.fill();
      c.strokeStyle = isSel(it) ? '#ffffff' : '#94a3b8'; c.lineWidth = 1.8; c.stroke();
      // Dark cavern entrance arch facing +X
      c.fillStyle = '#090b0e';
      c.beginPath();
      c.ellipse(wPx * 0.24, 0, wPx * 0.24, dPx * 0.32, 0, 0, TAU);
      c.fill();
    } else {
      // Mine shaft: rocky back + oak timber frame + glowing lantern + rail stub
      c.fillStyle = '#5a534c';
      c.fillRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.fillStyle = '#0b0c0e';
      c.fillRect(0, -dPx * 0.32, wPx * 0.5, dPx * 0.64);
      c.strokeStyle = isSel(it) ? '#ffffff' : '#d99654'; c.lineWidth = 2.6;
      c.strokeRect(-wPx / 2, -dPx / 2, wPx, dPx);
      c.strokeStyle = '#cbd5e1'; c.lineWidth = 1.2;
      c.beginPath();
      c.moveTo(wPx * 0.1, -dPx * 0.14); c.lineTo(wPx * 0.68, -dPx * 0.14);
      c.moveTo(wPx * 0.1, dPx * 0.14); c.lineTo(wPx * 0.68, dPx * 0.14);
      c.stroke();
      c.beginPath(); c.arc(wPx * 0.36, 0, 3.2, 0, TAU); c.fillStyle = '#ffd84d'; c.fill();
    }
    c.restore();
    return;
  }

  if (it.t === 'train') {
    const cars = clamp(Math.round(it.cars || 3), 1, 6);
    const carL = Math.max(12 * view.k, 10);
    const carW = Math.max(5.8 * view.k, 6);
    const gap = Math.max(1.8 * view.k, 2);
    c.save();
    c.translate(X, Y);
    c.rotate(-p.a);
    // Yellow headlight cone in front
    c.fillStyle = 'rgba(255, 224, 102, 0.22)';
    c.beginPath(); c.moveTo(carL * 0.5, -carW * 0.35); c.lineTo(carL * 1.8, -carW * 1.2); c.lineTo(carL * 1.8, carW * 1.2); c.lineTo(carL * 0.5, carW * 0.35); c.closePath(); c.fill();
    for (let ci = 0; ci < cars; ci++) {
      const cx_ = -ci * (carL + gap);
      c.fillStyle = ci === 0 ? '#d9483b' : ci % 2 ? '#475569' : '#64748b';
      c.fillRect(cx_ - carL / 2, -carW / 2, carL, carW);
      c.strokeStyle = isSel(it) ? '#ffffff' : ci === 0 ? '#fca5a5' : '#cbd5e1';
      c.lineWidth = 1.4;
      c.strokeRect(cx_ - carL / 2, -carW / 2, carL, carW);
      if (ci === 0) {
        c.fillStyle = '#38bdf8'; c.fillRect(cx_ + carL * 0.1, -carW * 0.34, carL * 0.24, carW * 0.68);
        c.fillStyle = '#ffd84d'; c.fillRect(cx_ + carL * 0.42, -carW * 0.28, 2.2, carW * 0.56);
      }
    }
    c.restore();
    return;
  }

  if (o.g === 'vfx') {
    const r = Math.max(m / 2, 16);
    const vfxCol = {
      vfx_rain: ['#38bdf8', 'rgba(56,189,248,0.12)'],
      vfx_snow: ['#bae6fd', 'rgba(186,230,253,0.12)'],
      vfx_lightning: ['#fde047', 'rgba(253,224,71,0.13)'],
      vfx_storm: ['#60a5fa', 'rgba(96,165,250,0.14)'],
      vfx_tornado: ['#cbd5e1', 'rgba(148,163,184,0.18)'],
    }[it.t] || ['#93c5fd', 'rgba(147,197,253,0.12)'];
    c.save();
    c.beginPath(); c.arc(X, Y, r, 0, TAU);
    c.fillStyle = vfxCol[1]; c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : vfxCol[0];
    c.lineWidth = isSel(it) ? 2.2 : 1.5;
    c.setLineDash([6, 4]); c.stroke(); c.setLineDash([]);
    // Center emblem
    c.beginPath(); c.arc(X, Y, 10, 0, TAU);
    c.fillStyle = 'rgba(13,14,16,0.85)'; c.fill();
    c.strokeStyle = vfxCol[0]; c.lineWidth = 1.4; c.stroke();
    c.fillStyle = vfxCol[0]; c.font = '700 11px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
    const sym = { vfx_rain: '☂', vfx_snow: '❄', vfx_lightning: '⚡', vfx_storm: '≋', vfx_tornado: '◎' }[it.t] || '✦';
    c.fillText(sym, X, Y + 0.5);
    c.restore();
    return;
  }

  if (it.t === 'hazard') {
    const pal = HAZARD_COLOR[it.mat] || HAZARD_COLOR.lava;
    const r = Math.max(m / 2, 10);
    c.beginPath(); c.arc(X, Y, r, 0, TAU);
    c.fillStyle = pal[0] + '55'; c.fill();
    c.strokeStyle = isSel(it) ? '#ffffff' : pal[1]; c.lineWidth = 2.2; c.stroke();
    c.beginPath(); c.arc(X, Y, r * 0.55, 0, TAU);
    c.fillStyle = pal[1] + '44'; c.fill();
    return;
  }

  if (o.g === 'ground') {
    const up = it.t === 'ghump';
    const col = up ? '230,193,77' : '79,208,196';
    for (let i = 3; i > 0; i--) {
      c.beginPath(); c.arc(X, Y, (m / 2) * (i / 3), 0, TAU);
      c.fillStyle = `rgba(${col},.13)`; c.fill();
      c.strokeStyle = `rgba(${col},.55)`; c.lineWidth = 1; c.stroke();
    }
    return;
  }

  const d = Math.max(m, o.m);
  c.save();
  c.translate(X, Y);
  if (!['box', 'blue', 'orange', 'heal', 'shield', 'easter', 'rtrap', 'flame', 'mine', 'weapon', 'portal', 'pine', 'boss'].includes(it.t)) c.rotate(-p.a);
  if (o.g === 'sign') c.rotate(Math.PI / 2);
  if (it.t === 'kick') {
    const a = Math.max(m, 14), b = Math.max((it.w || 6) * view.k, 11);
    c.scale(a, b / 0.72);
  } else {
    c.scale(d, d);
  }
  drawItemGlyph(c, it.t, it);
  c.restore();

  if (it.t === 'portal' && it.pair) {
    text(c, it.pair, X, Y - d * 0.55 - 8, { z: 10.5, b: 1, bg: '#181326ee', c: PORTAL_COLOR[it.pair] || '#c084fc' });
  }
}

function paintParentLinks2D(c) {
  const list = chosen();
  if (!list.length) return;
  const drawn = new Set();
  const link = (a, b, strong) => {
    const k = `${a.x},${a.y}|${b.x},${b.y}`;
    if (drawn.has(k)) return;
    drawn.add(k);
    c.save();
    c.strokeStyle = strong ? 'rgba(56,189,248,0.82)' : 'rgba(56,189,248,0.52)';
    c.lineWidth = strong ? 1.8 : 1.3;
    c.setLineDash([5, 4]);
    c.beginPath(); c.moveTo(sx(a.x), sy(a.y)); c.lineTo(sx(b.x), sy(b.y)); c.stroke();
    c.setLineDash([]);
    for (const [pt, col] of [[a, '#38bdf8'], [b, '#ffffff']]) {
      c.beginPath(); c.arc(sx(pt.x), sy(pt.y), 3.4, 0, TAU);
      c.fillStyle = col; c.fill();
      c.strokeStyle = '#0d0e10'; c.lineWidth = 1.1; c.stroke();
    }
    c.restore();
  };
  for (const s of list) {
    const o = objOf(s), p = objPivot(s);
    if (!o || !p) continue;
    if (o.par) {
      const parObj = anyObj(o.par), pp_ = objPivot(parObj);
      if (pp_) link(pp_, p, true);
    }
    for (const ch of withKids([s]).slice(1)) {
      const co = objOf(ch), parObj = co.par && anyObj(co.par);
      const a = objPivot(parObj), b = objPivot(ch);
      if (a && b) link(a, b, co.par === o.id);
    }
  }
}

function paintLinks2D(c) {
  if (!O.links) return;
  // Portal pairs
  const byPair = {};
  for (const it of vItems()) if (it.t === 'portal' && it.pair) (byPair[it.pair] ??= []).push(it);
  for (const [pair, arr] of Object.entries(byPair)) {
    const col = PORTAL_COLOR[pair] || '#c084fc';
    for (let i = 0; i < arr.length - 1; i++) {
      const a = pos(arr[i]), b = pos(arr[i + 1]);
      c.save();
      c.strokeStyle = col; c.lineWidth = 1.8; c.setLineDash([6, 5]);
      c.beginPath(); c.moveTo(sx(a.x), sy(a.y)); c.lineTo(sx(b.x), sy(b.y)); c.stroke();
      c.restore();
    }
  }
  // Switch -> tagged targets
  for (const sw of vItems()) {
    if (sw.t !== 'switch' || !sw.targetTag) continue;
    const a = pos(sw);
    for (const tgt of vItems()) {
      if (tgt === sw || tgt.tag !== sw.targetTag) continue;
      const b = pos(tgt);
      c.save();
      c.strokeStyle = '#f4f5f7'; c.lineWidth = 1.6; c.setLineDash([4, 4]);
      c.beginPath(); c.moveTo(sx(a.x), sy(a.y)); c.lineTo(sx(b.x), sy(b.y)); c.stroke();
      c.restore();
    }
  }
}

function paint(c, clean) {
  if (D3) return paint3(c, clean);
  const w = VW, h = VH, k = view.k;
  c.fillStyle = '#101316';
  c.fillRect(0, 0, w, h);

  const gs = [10, 20, 50, 100, 200, 500, 1000].find((g) => g * k >= 46) || 2000;
  c.lineWidth = 1;
  for (let i = Math.floor(wx(0) / gs); i <= wx(w) / gs; i++) {
    c.strokeStyle = i % 5 ? '#1b2126' : '#2b333a';
    c.beginPath(); c.moveTo(sx(i * gs), 0); c.lineTo(sx(i * gs), h); c.stroke();
  }
  for (let i = Math.floor(wy(h) / gs); i <= wy(0) / gs; i++) {
    c.strokeStyle = i % 5 ? '#1b2126' : '#2b333a';
    c.beginPath(); c.moveTo(0, sy(i * gs)); c.lineTo(w, sy(i * gs)); c.stroke();
  }

  paintMapEdge(c);
  const G = (g) => vItems().filter((i) => IT[i.t].g === g);
  for (const i of G('ground')) paintItem(c, i);
  for (const i of G('blueprint')) if (['zone', 'safezone', 'deathzone'].includes(i.t)) paintItem(c, i);
  for (const i of G('arena')) paintItem(c, i);

  const boxes = [];
  const rs = vRoads().filter(inView).map((r) => [r, roadPath(r)]).sort((a, b) => (b[0].kind === 'field') - (a[0].kind === 'field') || a[1].z - b[1].z);

  for (const [r] of rs) for (const f of r.feats) if (f.t === 'verge') verge(c, r, f, sel && sel.f === f);
  const shown = new Set(rs.map((q) => q[0].id));
  for (const [r] of rs) {
    if (r.closed && r.fill && !isPool(r)) {
      const g = geo(r);
      c.beginPath();
      for (let i = 0; i < g.N; i++) c.lineTo(sx(g.X[i]), sy(g.Y[i]));
      c.closePath(); c.fillStyle = roadColor(r); c.fill();
    }
  }
  for (const [r, q] of rs) {
    const s = isSel(r);
    if (isPool(r)) { LIQ.draw2(c, r, s); continue; }
    const lq = isWet(r) && LIQ.liqOf(r), isRiv = r.kind === 'river', isRail = r.kind === 'rail';
    c.lineJoin = 'round'; c.strokeStyle = s ? '#ffffff' : isRiv ? lq.edge : '#090a0c'; c.lineWidth = s ? 4.5 : isRiv ? 5 : 4;
    c.stroke(q.b); c.fillStyle = roadColor(r); c.fill(q.b);
    if (isRiv) {
      // River shimmer & whitewater center lines
      c.save(); c.clip(q.b);
      c.strokeStyle = lq.hi + '6b'; c.lineWidth = Math.max(1.5, view.k * 2.2); c.setLineDash([12, 10]);
      line(c, r, 0, geo(r).L - (r.closed ? 0.01 : 0)); c.stroke();
      c.setLineDash([]); c.restore();
    } else if (isRail) {
      // Railway sleepers (crossties) + twin metallic steel rails
      const g = geo(r), tieStep = Math.max(3.6, 5 / Math.max(view.k, 0.3));
      c.save();
      c.strokeStyle = '#8b5e34'; c.lineWidth = Math.max(1.5, 2 * view.k);
      c.beginPath();
      for (let ss_ = 0; ss_ < g.L; ss_ += tieStep) {
        const p = at(r, ss_), h = p.w * 0.44, ox = -Math.sin(p.a) * h, oy = Math.cos(p.a) * h;
        c.moveTo(sx(p.x + ox), sy(p.y + oy)); c.lineTo(sx(p.x - ox), sy(p.y - oy));
      }
      c.stroke();
      c.strokeStyle = '#e2e8f0'; c.lineWidth = Math.max(1.4, 1.4 * view.k);
      const railOff = (r.pts[0]?.[3] || 11) * 0.25;
      for (const side of [-railOff, railOff]) { line(c, r, 0, g.L - (r.closed ? 0.01 : 0), side); c.stroke(); }
      c.restore();
    } else {
      if (r.cond === 'wet') {
        c.save(); c.fillStyle = 'rgba(18, 42, 68, 0.42)'; c.fill(q.b);
        c.clip(q.b); c.strokeStyle = 'rgba(125, 211, 252, 0.35)'; c.lineWidth = 2; c.setLineDash([8, 12]);
        line(c, r, 0, geo(r).L - (r.closed ? 0.01 : 0)); c.stroke(); c.setLineDash([]); c.restore();
      } else if (r.cond === 'ice') {
        c.save(); c.fillStyle = 'rgba(165, 243, 252, 0.46)'; c.fill(q.b);
        c.clip(q.b); c.strokeStyle = 'rgba(240, 249, 255, 0.65)'; c.lineWidth = 2; c.setLineDash([5, 9]);
        line(c, r, 0, geo(r).L - (r.closed ? 0.01 : 0)); c.stroke(); c.setLineDash([]); c.restore();
      }
      if (O.slope && !isBall(r)) { c.fillStyle = '#ff9a4d70'; c.fill(q.U); c.fillStyle = '#4aa8f570'; c.fill(q.D); }
    }
    const cl = r.e0 || r.e1;
    for (const f of r.feats) {
      const on = sel && sel.f === f;
      if (cl && !on && f.t !== 'verge') { c.save(); c.clip(q.b); feature(c, r, f, on); c.restore(); }
      else feature(c, r, f, on);
    }
  }

  paintJoints(c, shown);

  if (route) {
    for (const e of route.p) {
      if (e.r || e.ch) {
        if (e.r) line(c, e.r, e.a, e.b);
        else { c.beginPath(); c.moveTo(sx(e.ch[0].x), sy(e.ch[0].y)); c.lineTo(sx(e.ch[1].x), sy(e.ch[1].y)); }
        c.strokeStyle = '#000a'; c.lineWidth = 8; c.stroke();
        c.strokeStyle = '#ffffff'; c.lineWidth = 4; c.stroke();
      }
    }
  }

  for (const [r] of rs) if (isDriveRoad(r)) arrows(c, r);
  for (const [r] of rs) for (const f of r.feats) if (f.t === 'fence') fence2(c, r, f, sel && sel.f === f);
  for (const [r] of rs) if (isBall(r)) ballEnds2(c, r);
  for (const grp of ['world', 'hazard', 'jump', 'prize', 'trap', 'sign', 'combat', 'secret', 'race', 'vfx']) {
    for (const i of G(grp)) paintItem(c, i);
  }
  for (const i of G('blueprint')) if (!['zone', 'safezone', 'deathzone'].includes(i.t)) paintItem(c, i);
  paintLinks2D(c);
  if (!clean) paintParentLinks2D(c);
  if (!clean && O.sym !== 'off') {
    c.save(); c.strokeStyle = 'rgba(255,255,255,0.45)'; c.lineWidth = 1.3; c.setLineDash([7, 5]);
    if (O.sym === 'x' || O.sym === 'r4') { c.beginPath(); c.moveTo(sx(0), 0); c.lineTo(sx(0), h); c.stroke(); }
    if (O.sym === 'y' || O.sym === 'r4') { c.beginPath(); c.moveTo(0, sy(0)); c.lineTo(w, sy(0)); c.stroke(); }
    c.setLineDash([]); c.restore();
  }
  if (O.vfx) paintLiveVfx(c, clean);

  if (!clean && O.pts && tool === 'sel' && !OPS.S.ed) {
    for (const [r] of rs) {
      const n = ptStep(r);
      r.pts.forEach((p, i) => {
        if (i % n && i !== r.pts.length - 1) return;
        const X = sx(p[0]), Y = sy(p[1]);
        if (X < -9 || Y < -9 || X > w + 9 || Y > h + 9) return;
        c.beginPath(); c.arc(X, Y, isSel(r) ? 4.5 : 3.2, 0, TAU);
        c.fillStyle = hover && hover.r === r && hover.i === i ? '#ffd166' : '#f1f2f4';
        c.fill(); c.strokeStyle = '#0d0e10cc'; c.lineWidth = 1.2; c.stroke();
      });
    }
  }

  if (O.names) {
    const L = t();
    let spawnIdx = 0;
    for (const i of vItems()) {
      if (i.t === 'easter' && i.hidden && !O.secrets) continue;
      if (i.t === 'spawn') {
        spawnIdx++;
        const p = pos(i);
        text(c, `#${spawnIdx}`, sx(p.x), sy(p.y) - 16, { boxes, b: 1, z: 10.5, c: '#f4f5f7' });
      } else if (i.t === 'easter') {
        const p = pos(i);
        text(c, i.title || tname('easter'), sx(p.x), sy(p.y) - 18, { boxes, b: 1, c: '#ffd84d' });
      } else if (i.t === 'boss') {
        const p = pos(i);
        text(c, i.title || tname('boss'), sx(p.x), sy(p.y) - 20, { boxes, b: 1, c: '#ff6b8b' });
      } else if (i.t === 'zone' || i.t === 'prompt_pin' || i.t === 'cam_pin' || i.t === 'group' || (i.t === 'blockout' && i.title)) {
        if (i.t === 'cam_pin' && activeCamId === i.id) continue;
        const p = pos(i);
        const col = i.t === 'group' ? (isSel(i) ? '#ffffff' : '#38bdf8') : i.t === 'cam_pin' ? '#38bdf8' : i.t === 'prompt_pin' ? '#f4f5f7' : (i.color || '#e9d5ff');
        const pref = i.t === 'group' ? '⬡ ' : i.t === 'cam_pin' ? '📷 ' : i.t === 'prompt_pin' ? '✦ ' : '';
        const kcnt = i.t === 'group' ? withKids([{ it: i }]).length - 1 : 0;
        text(c, pref + (i.title || tname(i.t)) + (kcnt ? ` (${kcnt})` : ''), sx(p.x), sy(p.y) - 18, { boxes, b: 1, c: col });
      } else if (['kick', 'start', 'finish'].includes(i.t) || IT[i.t].g === 'ground') {
        const p = pos(i);
        const lbl = i.t === 'kick' ? L.labelRamp(m1(i.h)) : IT[i.t].g === 'ground' ? `${i.t === 'ghump' ? '+' : '−'}${m1(i.h)}` : tname(i.t);
        text(c, lbl, sx(p.x), sy(p.y) - 20, { boxes, b: 1, c: i.t === 'kick' ? '#ffd34d' : '#f1f2f4' });
      }
    }
    for (const [r] of rs) {
      for (const f of r.feats) {
        const p = at(r, f.a + flen(r, f) / 2), o = (p.w / 2) * k + 14;
        text(c, flabel(r, f), sx(p.x) - Math.sin(p.a) * o, sy(p.y) - Math.cos(p.a) * o, { boxes, c: FEAT[f.t].c });
      }
    }
    if (k > 0.35) {
      for (const [r] of rs) {
        const p = at(r, geo(r).L * 0.5);
        if (isPool(r)) { const b = LIQ.ring(r).box; text(c, r.name, sx((b[0] + b[2]) / 2), sy((b[1] + b[3]) / 2), { boxes, b: 1 }); } else text(c, `${r.name}, ${m0(geo(r).L3)}`, sx(p.x), sy(p.y), { boxes, b: 1 });
      }
    }
  }

  if (!clean) overlay(c);

  const bar = [5, 10, 20, 50, 100, 200, 500, 1000].find((b) => b * k > 70) || 2000;
  c.fillStyle = '#f1f2f4';
  c.fillRect(14, h - 16, bar * k, 2.5);
  c.fillRect(14, h - 22, 2, 8);
  c.fillRect(12 + bar * k, h - 22, 2, 8);
  c.font = '500 11.5px "Noto Sans Local","Noto Sans Georgian Local","Segoe UI",sans-serif';
  c.textAlign = 'left'; c.textBaseline = 'alphabetic';
  c.fillText(bar + ' ' + t().unitM, 18, h - 23);
}

/** Roads outside the frame are not drawn at all. The margin covers grass, fences and labels beside the road. */
function inView(r) {
  const b = geo(r).box, m = 60 + 40 * view.k;
  return sx(b[2]) > -m && sx(b[0]) < VW + m && sy(b[1]) > -m && sy(b[3]) < VH + m;
}
/** The strips that close the wedges between merged roads. */
function paintJoints(c, shown) {
  const js = JNT.joints().filter((j) => jointSeen(j) && (shown.has(j.a) || shown.has(j.b))), S_ = (p) => [sx(p[0]), sy(p[1])];
  for (const j of js) {
    if (!j.q) continue;
    const on = sel && sel.r && sel.r.id === j.a;
    c.strokeStyle = on ? '#ffffff' : '#090a0c'; c.lineWidth = on ? 4.5 : 4; c.beginPath();
    for (let i = 0; i < j.q.length - 1; i++) if (!j.hid[i]) { c.moveTo(...S_(j.q[i])); c.lineTo(...S_(j.q[i + 1])); }
    c.stroke();
  }
  for (const j of js) {
    const col = KIND_COLOR[byId(j.a).kind];
    c.beginPath();
    for (let i = 1; i < j.rows.length; i++) { const a = j.rows[i - 1], b = j.rows[i]; [a[0], a[1], b[1], b[0]].forEach((p, n) => (n ? c.lineTo(...S_(p)) : c.moveTo(...S_(p)))); c.closePath(); }
    c.fillStyle = c.strokeStyle = col; c.lineWidth = 1.5; c.fill(); c.stroke();
    c.beginPath(); j.rows.forEach((r, n) => (n ? c.lineTo(...S_(r[0])) : c.moveTo(...S_(r[0]))));
    if (!j.sew) for (const r of j.k ? [j.rows[0]] : j.rows) { c.moveTo(...S_(r[0])); c.lineTo(...S_(r[1])); }
    c.lineWidth = 2.5; c.stroke();
  }
}
/** A fence from above: dark rail, bright core, posts when seen from near. */
function fence2(c, r, f, on) {
  for (const q of JNT.fenceRuns(r, f)) {
    c.beginPath(); q.p.forEach((p, i) => (i ? c.lineTo(sx(p.x), sy(p.y)) : c.moveTo(sx(p.x), sy(p.y))));
    c.lineJoin = 'round'; c.strokeStyle = on ? '#ffffff' : '#1a1208'; c.lineWidth = on ? 7 : 5; c.stroke();
    c.strokeStyle = '#f2c46b'; c.lineWidth = 2.6; c.stroke();
    if (view.k <= 0.5) continue;
    c.fillStyle = '#7a4a1e';
    let d = 1e9;
    q.p.forEach((p, i) => { if (i) d += hyp(p.x - q.p[i - 1].x, p.y - q.p[i - 1].y) * view.k; if (d < 14) return; d = 0; c.fillRect(sx(p.x) - 2.5, sy(p.y) - 2.5, 5, 5); });
  }
}
const knob = (c, r, s, col) => { const p = at(r, s); c.fillStyle = col; c.strokeStyle = '#ffffff'; c.lineWidth = 2; c.fillRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12); c.strokeRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12); };
/** A waterfall from above: white sheet from the edge down to a row of foam. */
function fall2(c, r, f, on) {
  const L = geo(r).L, b = Math.min(L, f.a + Math.max(3, f.h * 0.4, 9 / view.k)), q = (s, o) => { const e = eg(r, at(r, s), o); return [sx(e[0]), sy(e[1])]; };
  strip(c, r, f.a, b); c.fillStyle = '#eef9ff'; c.fill();
  if (on) { c.strokeStyle = '#ffffff'; c.lineWidth = 2.5; c.stroke(); }
  c.beginPath(); for (let i = -4; i <= 4; i++) { c.moveTo(...q(f.a, i / 5)); c.lineTo(...q(b, i / 5)); }
  c.strokeStyle = '#7fc0ea'; c.lineWidth = 1.3; c.stroke();
  c.beginPath(); c.moveTo(...q(f.a, 1)); c.lineTo(...q(f.a, -1)); c.strokeStyle = '#1d4f73'; c.lineWidth = 3; c.stroke();
  c.fillStyle = '#ffffffdd';
  for (let i = -3; i <= 3; i++) { const p = q(b, i / 3.6); c.beginPath(); c.arc(p[0], p[1], Math.max(2.5, at(r, b).w * view.k * 0.09), 0, TAU); c.fill(); }
  if (on) knob(c, r, f.a, FEAT.wfall.c);
}

const ptStep = (r) => Math.max(1, Math.ceil(9 / (STEP * viewK())));

function arrows(c, r) {
  const g = geo(r), d = Math.max(40, 90 / view.k);
  c.fillStyle = '#ffffffb0';
  for (let s = d / 2; s < g.L; s += d) {
    const p = at(r, s), X = sx(p.x), Y = sy(p.y);
    if (X < 0 || Y < 0 || X > VW || Y > VH) continue;
    const z = clamp(p.w * view.k * 0.3, 4, 11);
    c.save(); c.translate(X, Y); c.rotate(-p.a);
    c.beginPath(); c.moveTo(z * 0.7, 0); c.lineTo(-z * 0.5, -z * 0.6); c.lineTo(-z * 0.2, 0); c.lineTo(-z * 0.5, z * 0.6); c.fill();
    c.restore();
  }
}

function feature(c, r, f, on) {
  const k = FEAT[f.t];
  if (k.fence) { if (act && act.feat === f) fence2(c, r, f, true); else if (on) for (const s of [f.a, f.b]) knob(c, r, s, k.c); return; }
  if (f.t === 'wfall') { fall2(c, r, f, on); return; }
  if (k.side) {
    if (act && act.feat === f) verge(c, r, f, true);
    if (on) for (const s of [f.a, f.b]) {
      const p = at(r, s);
      c.fillStyle = k.c; c.strokeStyle = '#ffffff'; c.lineWidth = 2;
      c.fillRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12); c.strokeRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12);
    }
    return;
  }
  strip(c, r, f.a, f.b);
  if (f.t === 'gap') { c.fillStyle = '#0d0e10'; c.fill(); c.strokeStyle = k.c; c.lineWidth = 2; c.setLineDash([5, 4]); c.stroke(); c.setLineDash([]); }
  else if (f.t === 'block') { c.fillStyle = '#ff4b3a66'; c.fill(); c.strokeStyle = '#ff4b3a'; c.lineWidth = 2; c.stroke(); }
  else if (f.t.startsWith('br')) {
    c.fillStyle = k.c + 'aa'; c.fill(); c.strokeStyle = '#fff9'; c.lineWidth = 2; c.stroke();
    const l = flen(r, f);
    if (view.k > 0.6) {
      c.strokeStyle = '#0006'; c.lineWidth = 1;
      for (let s = 2; s < l; s += f.t === 'brs' ? 6 : 2.5) {
        const p = at(r, f.a + s), a = eg(r, p, 1), b = eg(r, p, -1);
        c.beginPath(); c.moveTo(sx(a[0]), sy(a[1])); c.lineTo(sx(b[0]), sy(b[1])); c.stroke();
      }
    }
  } else if (k.tilt) {
    c.fillStyle = k.c + '40'; c.fill();
    const l = flen(r, f), d = Math.max(9, 17 / view.k), n = Math.max(1, Math.floor(l / d));
    const q = (s, o) => { const e = eg(r, at(r, f.a + s), o * k.tilt); return [sx(e[0]), sy(e[1])]; };
    for (let i = 0; i < n; i++) {
      const m = (l * (i + 0.5)) / n, hh = Math.min(l / n, d) * 0.4;
      c.beginPath(); c.moveTo(...q(m - hh, -0.94)); c.lineTo(...q(m + hh, -0.94)); c.lineTo(...q(m, 0.9)); c.closePath();
      c.fillStyle = k.c; c.fill(); c.strokeStyle = '#0009'; c.lineWidth = 1; c.stroke();
    }
    const w = at(r, f.a + l / 2).w / 2;
    line(c, r, f.a, f.b, -k.tilt * w); c.strokeStyle = '#fff'; c.lineWidth = 4; c.stroke();
  } else if (f.t === 'tun') {
    c.fillStyle = '#2a2640cc'; c.fill(); c.strokeStyle = k.c; c.lineWidth = 2; c.setLineDash([8, 5]); c.stroke(); c.setLineDash([]);
  } else if (f.t === 'wet') {
    c.fillStyle = 'rgba(18, 58, 96, 0.55)'; c.fill(); c.strokeStyle = '#38bdf8'; c.lineWidth = 1.6; c.stroke();
  } else if (f.t === 'ice') {
    c.fillStyle = 'rgba(165, 243, 252, 0.58)'; c.fill(); c.strokeStyle = '#e0f2fe'; c.lineWidth = 1.8; c.stroke();
  } else {
    c.fillStyle = k.c + '66'; c.fill(); c.strokeStyle = k.c; c.lineWidth = 1.5; c.stroke();
    if (k.step && f.t !== 'drop') {
      const l = flen(r, f), d = Math.max(6, 14 / view.k);
      c.fillStyle = '#fff';
      for (let s = d / 2; s < l; s += d) {
        const p = at(r, f.a + s), z = clamp(p.w * view.k * 0.25, 3, 8);
        c.save(); c.translate(sx(p.x), sy(p.y)); c.rotate(-p.a + (f.t === 'down' ? Math.PI : 0));
        c.beginPath(); c.moveTo(z, 0); c.lineTo(-z * 0.6, -z); c.lineTo(-z * 0.6, z); c.fill(); c.restore();
      }
    }
  }
  if (on) {
    strip(c, r, f.a, f.b); c.strokeStyle = '#ffffff'; c.lineWidth = 2.5; c.stroke();
    for (const s of [f.a, f.b]) {
      const p = at(r, s);
      c.fillStyle = k.c; c.strokeStyle = '#ffffff';
      c.fillRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12); c.strokeRect(sx(p.x) - 6, sy(p.y) - 6, 12, 12);
    }
  }
}

function overlay(c) {
  const k = view.k;
  paintEdit(c);
  if (tool === 'sel') {
    for (const r of vRoads()) if (cornersOn(r) && inView(r)) for (const e of [0, 1]) if (r.pts.at(e ? -1 : 0)[3] * k >= 16) for (const o of ['l', 'r']) {
      const p = corner(r, e, o), X = sx(p[0]), Y = sy(p[1]);
      c.fillStyle = '#ffd34d'; c.strokeStyle = '#1d1a10'; c.lineWidth = 1.5;
      c.fillRect(X - 4.5, Y - 4.5, 9, 9); c.strokeRect(X - 4.5, Y - 4.5, 9, 9);
    }
  }
  for (const it of litItems()) {
    if (it.t === 'arena') continue;
    const p = pos(it), o = IT[it.t], R = Math.max((it.w || it.size) * k, o.m) / 2 + 6;
    c.strokeStyle = '#ffffff'; c.lineWidth = 2; c.setLineDash([5, 3]);
    c.beginPath(); c.arc(sx(p.x), sy(p.y), R, 0, TAU); c.stroke(); c.setLineDash([]);
  }
  if (O.grid) {
    c.save();
    c.strokeStyle = 'rgba(255,77,94,0.42)'; c.lineWidth = 1.4;
    const ax = doc.size ? Math.min(140, Math.min(doc.size.w, doc.size.h) * 0.36) : 140;
    c.beginPath(); c.moveTo(sx(0), sy(0)); c.lineTo(sx(ax), sy(0)); c.stroke();
    c.strokeStyle = 'rgba(255,255,255,0.44)';
    c.beginPath(); c.moveTo(sx(0), sy(0)); c.lineTo(sx(0), sy(ax)); c.stroke();
    c.fillStyle = '#ff5566'; c.font = '700 10px "Noto Sans", sans-serif'; c.fillText('+X', sx(ax) + 4, sy(0) + 3);
    c.fillStyle = '#f1f2f4'; c.fillText('+Y', sx(0) + 5, sy(ax) - 3);
    c.restore();
  }
  paintGizmo(c);
  paintBox(c);
  paintPlan(c);
  if (liveRoad()) {
    const q = liveRoad(); geo(q); const g = roadPath(q);
    if (isPool(q)) LIQ.draw2(c, q, false);
    c.fillStyle = roadColor(q); c.fill(g.b); c.strokeStyle = '#ffffff'; c.lineWidth = 1.5;
    line(c, q, 0, geo(q).L - (q.closed ? 0.01 : 0)); c.stroke();
    if (!isPool(q)) q.pts.forEach((p) => { c.beginPath(); c.arc(sx(p[0]), sy(p[1]), 3, 0, TAU); c.fillStyle = '#fff'; c.fill(); });
    if (isBall(q)) ballEnds2(c, q);
    if (mouse) text(c, liveTag(q), sx(mouse.x) + 10, sy(mouse.y) - 24, { b: 1 });
  }
  if (act && act.feat) {
    for (const [r, f] of act.done || []) fence2(c, r, f, true);
    feature(c, act.r, act.feat, true);
    if (mouse) text(c, m0(flen(act.r, act.feat)), sx(mouse.x), sy(mouse.y) - 24, { b: 1 });
  }
  if (act && act.spot) paintItem(c, act.spot);
  if (act && act.rule) {
    const [a, b] = act.rule;
    c.strokeStyle = '#ffffff'; c.lineWidth = 2;
    c.beginPath(); c.moveTo(sx(a.x), sy(a.y)); c.lineTo(sx(b.x), sy(b.y)); c.stroke();
    text(c, m1(hyp(a.x - b.x, a.y - b.y)), (sx(a.x) + sx(b.x)) / 2, (sy(a.y) + sy(b.y)) / 2 - 14, { b: 1, c: '#ffffff' });
  }
  if (tool === 'join') {
    const A = (act && act.join) || jA, q = mouse && joinPt(mouse);
    const dot = (j, col) => { const p = jpos(j); c.beginPath(); c.arc(sx(p.x), sy(p.y), 9, 0, TAU); c.fillStyle = col; c.fill(); c.strokeStyle = '#fff'; c.lineWidth = 2; c.stroke(); };
    if (!A) for (const r of vRoads()) if (!r.closed) for (const e of [0, 1]) dot({ r, end: e }, 'rgba(255,255,255,0.35)');
    if (A && mouse) {
      const p = jpos(A);
      c.beginPath(); c.moveTo(sx(p.x), sy(p.y));
      if (joinOk(A, q)) { for (const b of bend(A, q)) c.lineTo(sx(b[0]), sy(b[1])); const e = jpos(q); c.lineTo(sx(e.x), sy(e.y)); }
      else c.lineTo(sx(mouse.x), sy(mouse.y));
      c.strokeStyle = '#ffffff'; c.lineWidth = 5; c.stroke();
    }
    if (A) dot(A, '#ffffff');
    if (q && (!A || joinOk(A, q))) dot(q, '#ff7d5c');
  }
  if ((mouse && !act) || (act && act.brush)) {
    const X = sx(mouse.x), Y = sy(mouse.y);
    let R = 0;
    if (tool === 'erase') R = O.er * k;
    else if (tool === 'rtrap_brush') R = O.scatterRadius * k;
    else if (tool === 'rock_brush') R = O.rockR * k;
    else if (IT[tool] && P[tool].R) R = P[tool].R * k;
    else if (tool === 'pen' || isSplineTool()) R = (PWd() * k) / 2;
    if (R) {
      c.strokeStyle = tool === 'rtrap_brush' ? '#ff7d5c' : '#ffffff'; c.lineWidth = 1.4;
      c.beginPath(); c.arc(X, Y, R, 0, TAU); c.stroke();
    } else if (IT[tool] && !act && tool !== 'note') {
      c.globalAlpha = 0.6;
      for (const g of ghosts(mouse)) paintItem(c, g);
      c.globalAlpha = 1;
    }
  }
  if (STR.hover != null) {
    const r = proad();
    if (r) { const p = at(r, STR.hover); c.strokeStyle = '#ffffff'; c.lineWidth = 2.2; c.beginPath(); c.arc(sx(p.x), sy(p.y), 9, 0, TAU); c.stroke(); }
  }
}

/* ---- elevation side view ---- */
const proad = () => {
  const pts = activePointSels();
  if (pts.length) return pts[0].r;
  const q = OPS.S.ed && OPS.S.psel.at(-1);
  return (q && byId(q.r)) || (sel && sel.r) || (sel && sel.it && byId(sel.it.r)) || doc.roads.filter((r) => !isPool(r)).reduce((a, b) => (!a || geo(b).L > geo(a).L ? b : a), null);
};
const STR = createStrip({
  ...CTX,
  road: proad,
  t: () => t(),
  m0,
  m1,
  KIND_COLOR,
  roadColor: (r) => roadColor(r),
  glyph: (...a) => drawItemGlyph(...a),
  sel: () => sel,
  space: () => space,
  cursor: (cur) => { pv.style.cursor = cur || 'default'; },
  panel: () => { panel(); draw(); },
  oneChanged: () => {
    syncStripBar();
    if (stripSyncGuard) return;
    stripSyncGuard = true;
    try {
      const pts = activePointSels();
      if (pts.length) {
        if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
        if (!sel || sel.r !== pts[0].r || sel.it || sel.f) {
          SEL.set = []; SEL.memo = null; SEL.open = 0;
          sel = { r: pts[0].r };
        }
        syncMultiPtBase(pts);
        if (STR.busy) { if (STR.pulling) syncPointInspectorLive(); }
        else panel();
      } else if (!STR.busy && String(lastPanelSel || '').startsWith('pt')) {
        panel();
      }
    } finally { stripSyncGuard = false; }
    draw(!STR.pulling);
  },
}, OPS, RTL);
const profile = () => { STR.paint(px, PW, PH); syncStripBar(); };

/** The small bar over the strip: point spacing, pull width, sweep select, one-point mode, softening. */
function buildStripBar() {
  const L = t(), el = $('prof-bar');
  el.innerHTML = `<span class="pb-lbl">${esc(L.stripEvery)}</span><div class="seg" role="group" aria-label="${esc(L.stripEveryTip)}"><button type="button" data-step="10" data-tip-title="10 ${esc(L.unitM)}" data-tip-desc="${esc(L.stripEveryTip)}">10 ${esc(L.unitM)}</button><button type="button" data-step="5" data-tip-title="5 ${esc(L.unitM)}" data-tip-desc="${esc(L.stripEveryTip)}">5 ${esc(L.unitM)}</button></div>` +
    `<label class="pb-lbl" for="pb-soft">${esc(L.stripFollow)}</label><input type="number" id="pb-soft" min="0" max="300" step="5" data-tip-title="${esc(L.stripFollow)}" data-tip-desc="${esc(L.stripFollowTip)}">` +
    `<button type="button" class="btn small" id="pb-sweep" aria-pressed="${O.ptSweep}" data-tip-title="${esc(L.ptSweepMode)}" data-tip-desc="${esc(L.ptSweepModeTip)}">${esc(L.ptSweepMode)}</button>` +
    `<button type="button" class="btn small" id="pb-one" aria-pressed="false" data-tip-title="${esc(L.stripOne)}" data-tip-desc="${esc(L.stripOneTip)}">${esc(L.stripOne)}</button><button type="button" class="btn small" id="pb-smooth" data-tip-title="${esc(L.stripSmooth)}" data-tip-desc="${esc(L.stripSmoothTip)}">${esc(L.stripSmooth)}</button>`;
  for (const b of el.querySelectorAll('[data-step]')) b.onclick = () => { STR.step(b.dataset.step === '5'); draw(); };
  const n = $('pb-soft'); n.value = O.zsoft; n.oninput = () => { if (n.value !== '') O.zsoft = clamp(+n.value || 0, 0, 300); draw(1); }; n.onchange = () => { n.value = O.zsoft; };
  $('pb-sweep').onclick = () => setPointSweepMode(!O.ptSweep);
  $('pb-one').onclick = () => { STR.setOne(!STR.oneOn); if (STR.oneOn) tell('stripOneHint'); draw(); };
  $('pb-smooth').onclick = () => { STR.soften(); draw(); };
  $('prof-one').innerHTML = `<b id="po-at"></b><label for="po-z">${esc(L.stripZ)}</label><input type="number" id="po-z" step="0.1"><label for="po-d">${esc(L.stripUp)}</label><input type="number" id="po-d" step="0.1" data-tip-title="${esc(L.stripUp)}" data-tip-desc="${esc(L.stripUpTip)}"><button type="button" class="icon-btn" id="po-x" aria-label="${esc(L.stripClose)}">✕</button>`;
  let stripBatch = null;
  const applyStripZ = (targetAvgZ) => {
    const pts = activePointSels();
    if (!pts.length || !Number.isFinite(targetAvgZ)) return;
    if (pts.length === 1 && STR.one()) {
      STR.oneTo(targetAvgZ);
    } else {
      const refs = pts.map((q) => ({ r: q.r.id, i: q.i, k: q.k || 'c' }));
      if (!stripBatch) {
        const curAvg = pts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / pts.length;
        stripBatch = { ms: OPS.grab(refs, O.ptSoft ? O.zsoft : 0, 0, false), avg0: curAvg };
      }
      OPS.moveBy(stripBatch.ms, 0, 0, clamp(targetAvgZ - stripBatch.avg0, -500, 1000));
      for (const q of pts) if (isWet(q.r)) { q.r.hz = true; for (const f_ of q.r.feats) if (isFall(f_)) f_.h = Math.max(0.5, r4(at(q.r, f_.a).z - at(q.r, f_.b).z)); }
    }
    landOld = true;
    syncPointInspectorLive();
    draw();
  };
  const type = (id, f) => {
    const i = $(id);
    i.oninput = () => {
      const pts = activePointSels();
      if (i.value === '' || !pts.length) return;
      applyStripZ(f(+i.value, pts));
    };
    i.onchange = () => { stripBatch = null; commit(); };
  };
  type('po-z', (v) => v);
  type('po-d', (v, pts) => (pts.length === 1 && OPS.S.one ? OPS.S.one.z0 : multiPtBase.z0) + v);
  $('po-x').onclick = () => { clearPointSel(true); panel(); draw(); };
  syncStripBar();
}
let stripState = '';
function syncStripBar() {
  if (!$('pb-one')) return;
  const r = STR.view && STR.view.r, pts = activePointSels();
  syncMultiPtBase(pts);
  const single = pts.length === 1 ? pts[0] : null;
  const avgZ = pts.length ? pts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / pts.length : 0;
  const baseZ0 = single && OPS.S.one && OPS.S.one.id === single.r.id && OPS.S.one.i === single.i ? OPS.S.one.z0 : multiPtBase.z0;
  const sCur = single ? Math.round((geo(single.r).S[single.i * SUB] || 0) * 10) : 0;
  const key = [r && r.id, r && r.step, STR.oneOn, O.ptSweep, pts.length, single && `${single.r.id}.${single.i}.${sCur}`, Math.round(avgZ * 100), Math.round(baseZ0 * 100)].join('|');
  if (key === stripState) return;
  stripState = key;
  $('prof-bar').hidden = !r;
  for (const b of $('prof-bar').querySelectorAll('[data-step]')) b.classList.toggle('on', !!r && (r.step === 5) === (b.dataset.step === '5'));
  if ($('pb-sweep')) { $('pb-sweep').classList.toggle('on', O.ptSweep); $('pb-sweep').setAttribute('aria-pressed', String(O.ptSweep)); }
  $('pb-one').classList.toggle('on', STR.oneOn); $('pb-one').setAttribute('aria-pressed', String(STR.oneOn));
  $('prof-one').hidden = !pts.length;
  if (!pts.length) return;
  $('po-at').textContent = single ? t().stripAt(m0(geo(single.r).S[single.i * SUB])) : t().ptMultiBadge(pts.length);
  for (const [id, v] of [['po-z', avgZ], ['po-d', avgZ - baseZ0]]) if (document.activeElement !== $(id)) $(id).value = Math.round(v * 100) / 100;
}

const mk = (tp, x, y, q) => {
  const p = P[tp], o = IT[tp];
  const it = { id: 0, t: tp, x: Math.round(x * 10) / 10, y: Math.round(y * 10) / 10, size: p.size, rot: 0 };
  for (const k of o.f || []) it[k] = p[k];
  if (o.shape) it.shape = p.shape;
  if (o.mat) it.mat = p.mat;
  if (o.weapon) it.weapon = p.weapon;
  if (o.pair) it.pair = p.pair;
  if (o.cars) it.cars = p.cars;
  if (o.speed !== undefined) it.speed = p.speed;
  if (o.color) it.color = p.color;
  if (o.form) { it.form = p.form; it.tone = p.tone; }
  if (o.priority) it.priority = p.priority;
  if (o.refKind) it.refKind = p.refKind;
  if (o.flowKind) it.flowKind = p.flowKind;
  if (o.pitch !== undefined) it.pitch = p.pitch;
  if ('destructible' in o) it.destructible = !!p.destructible;
  if ('hidden' in o) it.hidden = !!p.hidden;
  if (tp === 'start' || tp === 'finish') it.size = 8;
  if (tp === 'group') {
    const cnt = doc ? doc.items.filter((x) => x.t === 'group').length + 1 : 1;
    it.title = t().groupDefaultName(cnt);
  }
  const attachable = ['trap', 'prize', 'race', 'jump', 'combat', 'sign'].includes(o.g) && !['note', 'boss', 'spawn', 'portal', 'crusher', ...Object.keys(SPAWN_TINT)].includes(tp);
  if (q && attachable) {
    it.r = q.r.id; it.s = q.s; it.side = o.one ? 0 : q.side;
    if (o.g === 'sign') { it.rot = signRot(q.side); it.side = signSide(q.r, q.s, q.side); }
  }
  return it;
};

function ghosts(m) {
  const tp = tool;
  if (!IT[tp]) return [];
  const p = P[tp], o = IT[tp], q = o.g === 'sign' ? signHold(m.x, m.y) : nearest(m.x, m.y, 6), n = p.row || 1, out = [];
  if (q && n > 1 && !o.R) {
    for (let i = 0; i < n; i++) { const g = mk(tp, m.x, m.y, q); g.side = q.side + (i - (n - 1) / 2) * p.sp; out.push(g); }
    return out;
  }
  return [mk(tp, m.x, m.y, q)];
}

function add(it, allowSym = false) {
  if (IT[it.t].one) doc.items = doc.items.filter((i) => i.t !== it.t);
  it.id = nid();
  doc.items.push(it);
  if (allowSym && O.sym !== 'off' && !IT[it.t].one && !it.r && !['group', 'zone', 'cam_pin', 'prompt_pin', 'safezone', 'note'].includes(it.t)) {
    const copies = [];
    if (O.sym === 'x' && Math.abs(it.x) > 4) copies.push({ x: -it.x, y: it.y, rot: mod(180 - (it.rot || 0), 360) });
    else if (O.sym === 'y' && Math.abs(it.y) > 4) copies.push({ x: it.x, y: -it.y, rot: mod(-(it.rot || 0), 360) });
    else if (O.sym === 'r4' && hyp(it.x, it.y) > 4) {
      copies.push(
        { x: -it.y, y: it.x, rot: mod((it.rot || 0) + 90, 360) },
        { x: -it.x, y: -it.y, rot: mod((it.rot || 0) + 180, 360) },
        { x: it.y, y: -it.x, rot: mod((it.rot || 0) + 270, 360) }
      );
    }
    for (const m of copies) {
      const cp = JSON.parse(JSON.stringify(it));
      cp.id = nid(); cp.x = Math.round(m.x * 10) / 10; cp.y = Math.round(m.y * 10) / 10; cp.rot = Math.round(m.rot);
      doc.items.push(cp);
    }
  }
  return it;
}

function scatterRandomTraps({ count = O.scatterCount, pool = RANDOM_TRAP_POOL, cx_ = null, cy_ = null, radius = null, minSpacing = 18 } = {}) {
  const validPool = pool.filter((k) => IT[k]);
  if (!validPool.length) return 0;
  const existing = doc.items.filter((i) => ['trap', 'hazard'].includes(IT[i.t].g)).map((i) => pos(i));
  const arenas = doc.items.filter((i) => i.t === 'arena');
  let placed = 0;
  const maxTries = count * 18;

  for (let attempt = 0; attempt < maxTries && placed < count; attempt++) {
    let x, y;
    if (cx_ != null && cy_ != null && radius != null) {
      const a = Math.random() * TAU;
      const d = Math.sqrt(Math.random()) * radius;
      x = cx_ + Math.cos(a) * d;
      y = cy_ + Math.sin(a) * d;
    } else if (arenas.length && (Math.random() < 0.6 || !doc.roads.length)) {
      const ar = arenas[Math.floor(Math.random() * arenas.length)];
      const r = (ar.size || 160) * 0.42;
      const a = Math.random() * TAU;
      const d = Math.sqrt(Math.random()) * r;
      x = ar.x + Math.cos(a) * d;
      y = ar.y + Math.sin(a) * d;
    } else if (doc.roads.length) {
      const rd = doc.roads[Math.floor(Math.random() * doc.roads.length)];
      const g = geo(rd);
      const p = at(rd, Math.random() * g.L);
      const side = (Math.random() - 0.5) * p.w * 0.65;
      x = p.x - Math.sin(p.a) * side;
      y = p.y + Math.cos(p.a) * side;
    } else {
      const a = Math.random() * TAU;
      const d = Math.sqrt(Math.random()) * 110;
      x = view.x + Math.cos(a) * d;
      y = view.y + Math.sin(a) * d;
    }

    if (existing.some((e) => hyp(e.x - x, e.y - y) < minSpacing)) continue;
    const tp = validPool[Math.floor(Math.random() * validPool.length)];
    const q = nearest(x, y, 4);
    const it = mk(tp, x, y, q);
    if (tp === 'hazard') {
      const hm = ['lava', 'acid', 'electric'];
      it.mat = hm[Math.floor(Math.random() * hm.length)];
      it.size = 18 + Math.floor(Math.random() * 14);
    }
    it.rot = Math.floor(Math.random() * 360);
    add(it);
    existing.push({ x, y });
    placed++;
  }
  return placed;
}

function smooth(raw, closed) {
  const l = [0];
  for (let i = 1; i < raw.length; i++) l.push(l[i - 1] + hyp(raw[i][0] - raw[i - 1][0], raw[i][1] - raw[i - 1][1]));
  const L = l.at(-1), n = Math.max(2, Math.min(4000, Math.round(L / 3))), q = [];
  let j = 0;
  for (let i = 0; i <= n; i++) {
    const s = (L * i) / n;
    while (j < l.length - 2 && l[j + 1] < s) j++;
    const tt = (s - l[j]) / (l[j + 1] - l[j] || 1);
    q.push([raw[j][0] + (raw[j + 1][0] - raw[j][0]) * tt, raw[j][1] + (raw[j + 1][1] - raw[j][1]) * tt]);
  }
  if (closed) q.pop();
  const d = L / n, sg = Math.max(O.smooth, O.smooth ? 5 / view.k : 0) / d, k = Math.min(Math.ceil(sg * 2.5), Math.floor(q.length / 2) - 1);
  if (sg < 0.3 || k < 1) return q;
  const wt = [];
  for (let i = -k; i <= k; i++) wt.push(Math.exp((-i * i) / 2 / sg / sg));
  const N = q.length;
  return q.map((_, i) => {
    const m = closed ? k : Math.min(k, i, N - 1 - i);
    let x = 0, y = 0, w = 0;
    for (let e = -m; e <= m; e++) { const p = q[mod(i + e, N)], v = wt[e + k]; x += p[0] * v; y += p[1] * v; w += v; }
    return [x / w, y / w];
  });
}

const isF = () => tool === 'field';
const isSplineTool = () => ['pen', 'field', 'river', 'rail'].includes(tool);
const splineKind = () => (tool === 'field' ? 'field' : tool === 'river' ? 'river' : tool === 'rail' ? 'rail' : O.kind);
const PWd = () => (tool === 'field' ? O.fwid : tool === 'river' ? O.rwid : tool === 'rail' ? O.railWid : O.width);

function live(a) {
  const raw = a.raw, f = raw[0], e = raw.at(-1);
  if (raw.length < 2) return null;
  let L = 0;
  for (let i = 1; i < raw.length; i++) L += hyp(raw[i][0] - raw[i - 1][0], raw[i][1] - raw[i - 1][1]);
  const kind = splineKind();
  const closed = !a.ext && L > 100 && hyp(f[0] - e[0], f[1] - e[1]) < Math.max(15, 16 / view.k);
  const q = smooth(raw, closed);
  if (q.length < 2 || L < 6) return null;
  const r = {
    id: -1, name: '', kind,
    ...(kind === 'field' ? { slow: O.fslow } : {}),
    ...(kind === 'river' ? { deep: O.rdeep, auto: true, ...(O.liq !== 'water' ? { liq: O.liq } : {}), ...(O.liq === 'custom' ? { lc: O.lqc } : {}) } : {}),
    ...(isDriveRoad({ kind }) && O.cond !== 'dry' ? { cond: O.cond } : {}),
    closed, ...((kind === 'field' || kind === 'river') && closed ? { fill: true } : {}),
    pts: q.map((p) => [p[0], p[1], 0, PWd()]), feats: [],
  };
  resample(r); r.pts.forEach((p) => { p[3] = PWd(); }); dirty(r);
  return r;
}

function finishPen(a) {
  const r = live(a), ends = [];
  if (!r) return;
  if (a.ext) {
    const R = a.ext.r;
    ends.push([R, a.ext.end]);
    delete R['e' + (a.ext.end ? 1 : 0)]; delete R.plz;
    OPS.bare(R, a.ext.end);
    const k = grip(R);
    if (a.ext.end) {
      const n = R.pts.length;
      R.pts.push(...r.pts.slice(1).map((p) => [p[0], p[1], R.pts[n - 1][2], p[3]]));
      dirty(R); regrip(R, k);
    } else {
      const add_ = r.pts.slice(1).reverse().map((p) => [p[0], p[1], R.pts[0][2], p[3]]), m = add_.length * SUB;
      R.pts.unshift(...add_); dirty(R);
      regrip(R, { F: k.F.map(([f, x, y]) => [f, x + m, y + m]), I: k.I.map(([i, x]) => [i, x + m]) });
    }
    const f = R.pts[0], l = R.pts.at(-1);
    if (geo(R).L > 100 && hyp(f[0] - l[0], f[1] - l[1]) < Math.max(15, 16 / view.k)) {
      R.pts.pop(); const dz = l[2] - f[2], n = R.pts.length;
      R.pts.forEach((p, i) => (p[2] -= (dz * i) / n));
      delete R.e0; delete R.e1; R.closed = true; if (isSoft(R)) R.fill = true; dirty(R);
    } else if (!R.auto) endSnap(R, !!a.ext.end);
    resample(R); sel = { r: R };
    if (R.auto) { if (!R.hz) RTL.riverZ(R); RTL.bridges(R); }
  } else {
    const L = t();
    r.id = nid();
    const pref = r.kind === 'field' ? L.newFieldPrefix : r.kind === 'river' ? (r.liq ? L.liqs[r.liq] + ' ' : r.closed ? L.newLakePrefix : L.newRiverPrefix) : r.kind === 'rail' ? L.newRailPrefix : r.closed ? L.newLoopPrefix : L.newRoadPrefix;
    r.name = pref + (doc.roads.length + 1);
    doc.roads.push(r);
    ends.push([r, 0], [r, 1]);
    if (r.auto) { RTL.riverZ(r); const n = RTL.bridges(r); if (n) tell('opBridges', n); }
    else if (!r.closed) {
      endSnap(r, false); endSnap(r, true);
      const z0 = r.pts[0][2], z1 = r.pts.at(-1)[2], A = r.j0, B_ = r.j1;
      delete r.j0; delete r.j1;
      const n = r.pts.length - 1;
      r.pts.forEach((p, i) => (p[2] = A && B_ ? z0 + ((z1 - z0) * i) / n : A ? z0 : B_ ? z1 : 0));
      dirty(r);
    }
    sel = { r };
  }
  if (!OPS.unite(ends, [], true)) commit();
}

function endSnap(r, end) {
  const p = r.pts.at(end ? -1 : 0);
  let q = nearest(p[0], p[1], 8, r);
  if (!q) for (const o of doc.roads) if (!q && o !== r && inside(o, p[0], p[1])) q = over(o, p[0], p[1], 0);
  if (!q) {
    const az = arenaZAt(p[0], p[1]);
    if (az !== null) { p[2] = az; if (end) r.j1 = 1; else r.j0 = 1; dirty(r); }
    return;
  }
  const c = at(q.r, q.s);
  if (q.in || (q.r.kind === 'field' && q.d > 10)) { p[2] = c.z; if (end) r.j1 = 1; else r.j0 = 1; dirty(r); return; }
  p[0] = c.x; p[1] = c.y; p[2] = c.z;
  if (end) r.j1 = 1; else r.j0 = 1;
  dirty(r);
  if (r.pts.length > 3) {
    const k = end ? r.pts.length - 2 : 1, a = r.pts[end ? k - 1 : k + 1];
    r.pts[k][0] = (p[0] + a[0]) / 2; r.pts[k][1] = (p[1] + a[1]) / 2;
  }
}

function penStart(m) {
  let b = null;
  const k = splineKind();
  const wantSpecial = ['field', 'river', 'rail'].includes(k);
  for (const r of doc.roads) if (!r.closed && (wantSpecial ? r.kind === k : isDriveRoad(r))) for (const e of [0, 1]) {
    const p = r.pts.at(e ? -1 : 0), d = hyp(p[0] - m.x, p[1] - m.y);
    if (d < Math.max(8, 14 / view.k) && (!b || d < b.d)) b = { r, end: e, d, p };
  }
  return b;
}

/* ---- points of one road, opened with Tab ---- */
let PL = null, ehov = null, ctrlDown = false;
const liveRoad = () => (act && act.live) || (PL && PL.live) || (BST && BST.live) || null;
const liveTag = (q) => q.tag || (isPool(q) && (() => { const b = LIQ.ring(q).box; return `${m0(b[2] - b[0])} × ${m0(b[3] - b[1])}`; })()) || (q.closed ? t().liveLoopPrefix : '') + m0(geo(q).L);
/** Ends whose corners can be pulled: a road with edges of its own has points for that instead. */
const cornersOn = (r) => !r.closed && !isBall(r) && !r.own && (!OPS.S.ed || OPS.S.ed === r.id);

function editMode(on) {
  const S = OPS.S;
  if (on) {
    const r = sel && sel.r;
    if (!r) { tell('opEditPick'); return; }
    if (r.lock) { tell('opLocked'); return; }
    if (tool !== 'sel') setTool('sel');
    S.ed = r.id; sel = { r }; S.weld = new Set(); OPS.refreshWelds();
  } else S.ed = 0;
  S.psel = []; ehov = null; hover = null; act = null;
  options(); panel(); draw();
}
/** Selecting something else, by any way, ends point editing and clears stale road-point selections. */
function guardEdit() {
  const S = OPS.S;
  if (S.one) {
    const r = byId(S.one.id);
    if (!r || !r.pts[S.one.i] || r.pts.length !== S.one.n || multi() || !sel || sel.it || sel.f || sel.r !== r) {
      S.one = null;
    }
  }
  if (S.psel.length) {
    if (multi() || !sel || sel.it || sel.f) {
      S.psel = [];
    } else {
      S.psel = S.psel.filter((q) => { const r = byId(q.r); return r && r.pts[q.i]; });
      if (!S.ed && sel.r && S.psel.length && !S.psel.some((q) => q.r === sel.r.id)) S.psel = [];
    }
  }
  if (!S.ed || (sel && sel.r && !sel.it && !sel.f && sel.r === byId(S.ed))) return;
  S.ed = 0; S.psel = []; ehov = null; options();
}
/** Every place that can be taken hold of: of the road being edited, or of all roads. */
function eachPt(all) {
  const out = [], n = ptStep(), me = byId(OPS.S.ed), fam = me ? XTR.kin(me) : [];
  for (const r of vRoads()) {
    if (r.id !== OPS.S.ed && !fam.includes(r) && (!all || r.lock)) continue;
    r.pts.forEach((p, i) => {
      if (XTR.hidden(r, i)) return;
      if (i % n && i !== r.pts.length - 1 && !p[10]) return;
      for (const k of OPS.sides(r)) if (k === 'c' || p[3] * viewK() >= 14) out.push({ r: r.id, i, k });
    });
  }
  return out;
}
function hitE(m, all) {
  let b = null;
  for (const q of [...eachPt(all), ...OPS.S.psel]) {
    const p = OPS.pp(q), d = sdist(p.x, p.y, () => p.z + 0.5, m) - (q.r === OPS.S.ed ? 0.5 : 0);
    if (d < 9 && (!b || d < b.d)) b = { q, d };
  }
  return b && b.q;
}
const spotOf = (q) => { const p = OPS.pp(q); return D3 ? proj(p.x, p.y, p.z + 0.5) : [sx(p.x), sy(p.y)]; };
function editDown(e, m) {
  const S = OPS.S, q = hitE(m, e.ctrlKey || e.metaKey);
  if (e.ctrlKey || e.metaKey) {
    if (q) {
      const i = S.psel.findIndex((p) => sameQ(p, q));
      if (i >= 0) S.psel.splice(i, 1); else S.psel.push(q);
      if (S.psel.length === 1 && S.psel[0].k === 'c') { const rr = byId(S.psel[0].r); if (rr) selectRoadPoint(rr, S.psel[0].i, 'c'); }
      else S.one = null;
      panel();
    } else act = { box: [e.offsetX, e.offsetY, e.offsetX, e.offsetY] };
    draw(1); return;
  }
  if (!q) { if (S.psel.length || S.one) { S.psel = []; S.one = null; panel(); } navStart(softNav(e) || 'orbit', e.offsetX, e.offsetY); draw(1); return; }
  const prior = S.psel.length === 1 && S.psel[0].k === 'c' ? S.psel[0] : null;
  // The other pieces of a road that was cut lengthwise are open for editing too.
  if (q.r !== S.ed && XTR.kin(byId(S.ed)).some((o) => o.id === q.r)) { S.ed = q.r; sel = { r: byId(q.r) }; }
  const r = byId(q.r), z = D3 ? OPS.pp(q).z : null;
  if (OPS.isEnd(q) && !r.own && q.k !== 'c' && !(OPS.picked(q) && S.psel.length > 1) && !S.weld.has(OPS.key(q))) { S.psel = []; S.one = null; act = { cor: 1, r, e: q.i > 0 ? 1 : 0, c: q.k, z, mv: 0 }; draw(1); return; }
  if (!OPS.picked(q)) {
    S.psel = [q];
    if (q.k === 'c') selectRoadPoint(r, q.i, 'c'); else S.one = null;
    panel();
  }
  grabPts(q, e, m, z);
  if (e.shiftKey && prior && q.k === 'c' && prior.r === q.r && prior.i !== q.i) act.line = prior;
}
function grabPts(q, e, m, z, free_) {
  const w = D3 ? pick3(m.X, m.Y, z) : m;
  act = { mp: q, z, lift: D3 && e.shiftKey, x0: w.x, y0: w.y, z0: z, X: e.offsetX, Y: e.offsetY, mv: 0, ms: null, free: free_ };
  draw(1);
}
function editMove(e, m) {
  const a = act;
  if (!a.mv) {
    if (hyp(e.offsetX - a.X, e.offsetY - a.Y) < 4) return;
    a.mv = 1; a.ms = OPS.grab(OPS.S.psel, O.soft, O.esoft, O.whole);
    const p = OPS.pp(a.mp), q = D3 && proj(p.x, p.y, p.z); a.k = q ? q[2] : view.k;
  }
  if (a.lift) OPS.moveBy(a.ms, 0, 0, (a.Y - e.offsetY) / a.k / Math.max(Math.cos(pit), 0.3));
  else OPS.moveBy(a.ms, m.x - a.x0, m.y - a.y0, 0);
}
function editUp(a) {
  const S = OPS.S, q = a.mp;
  if (!a.mv && a.line) { XTR.straighten(a.line, q); panel(); return; }
  if (!a.mv) {
    const r0 = byId(q.r);
    if (a.free) { if (r0) selectRoadPoint(r0, q.i, q.k || 'c'); panel(); }
    else { S.psel = [q]; if (r0 && q.k === 'c') selectRoadPoint(r0, q.i, 'c'); else S.one = null; panel(); }
    return;
  }
  const r = byId(q.r);
  const snap = S.psel.length === 1 && q.k === 'c' && OPS.isEnd(q) && !r.own && !a.lift;
  if (snap) endSnapKeepZ(r, q.i > 0);
  if (a.lift) for (const p of S.psel) { const o = byId(p.r); if (isWet(o)) o.hz = true; }
  OPS.settle(a.ms.map((x) => x.r));
  const ends = a.lift ? [] : S.psel.filter((p) => p.k === 'c' && OPS.isEnd(p)).map((p) => [byId(p.r), p.i > 0 ? 1 : 0]);
  const settledOne = S.psel.length === 1 && S.psel[0].k === 'c' ? S.psel[0] : null;
  if (!OPS.unite(ends, a.ms, false)) {
    const hung = !snap && ends.length && XTR.cling(clamp(12 / viewK(), 2, 5));
    RTL.allBridges();
    if (settledOne && byId(settledOne.r)?.pts[settledOne.i]) {
      const rr = byId(settledOne.r);
      selectRoadPoint(rr, settledOne.i, 'c');
    } else if (a.free) {
      S.psel = []; S.one = null;
    }
    commit();
    if (hung) tell('opOnEdge');
  }
}
function boxUp([x0, y0, x1, y1]) {
  const [x, X, y, Y] = [Math.min(x0, x1), Math.max(x0, x1), Math.min(y0, y1), Math.max(y0, y1)], S = OPS.S;
  if (X - x <= 3 && Y - y <= 3) return;
  for (const r of vRoads()) for (const k of OPS.sides(r)) for (let i = 0; i < r.pts.length; i++) {
    const q = { r: r.id, i, k }, p = spotOf(q);
    if (p && !r.lock && !XTR.hidden(r, i) && p[0] >= x && p[0] <= X && p[1] >= y && p[1] <= Y && !OPS.picked(q)) S.psel.push(q);
  }
  if (S.psel.length === 1 && S.psel[0].k === 'c') { const rr = byId(S.psel[0].r); if (rr) selectRoadPoint(rr, S.psel[0].i, 'c'); }
  else S.one = null;
  panel();
}
function paintEdit(c) {
  const S = OPS.S, put = (q, R, col, w, ln) => {
    const p = spotOf(q); if (!p || p[0] < -9 || p[1] < -9 || p[0] > VW + 9 || p[1] > VH + 9) return;
    c.beginPath(); c.arc(p[0], p[1], R, 0, TAU); c.fillStyle = col; c.fill(); c.strokeStyle = ln; c.lineWidth = w; c.stroke();
    if (byId(q.r)?.pts[q.i]?.[10] && q.k === 'c') { c.strokeStyle = '#ffd34d'; c.lineWidth = 1.6; c.strokeRect(p[0] - R - 2.5, p[1] - R - 2.5, R * 2 + 5, R * 2 + 5); }
  };
  if (S.ed) {
    const box = act && act.box;
    for (const q of eachPt(ctrlDown || !!box)) {
      const me = q.r === S.ed;
      if (me && q.k !== 'c' && OPS.isEnd(q) && !byId(q.r).own) continue;
      put(q, me ? 4.5 : 3.6, S.weld.has(OPS.key(q)) ? '#ffffff' : q.k === 'c' ? '#f1f2f4' : '#6fd8ff', 1.2, '#0d0e10cc');
    }
    if (ehov && !act) put(ehov, 6, '#ffd166', 1.4, '#0d0e10cc');
    if (box) { const [x0, y0, x1, y1] = box; c.save(); c.fillStyle = 'rgba(255,255,255,0.12)'; c.strokeStyle = '#ffffff'; c.lineWidth = 1.4; c.setLineDash([5, 4]); c.fillRect(x0, y0, x1 - x0, y1 - y0); c.strokeRect(x0, y0, x1 - x0, y1 - y0); c.restore(); }
  }
  // Highlight ALL selected road control points (single & multi) in vivid Amber-Gold (#ffb703) with crisp white outer ring
  const pts = activePointSels();
  if (pts.length > 1) {
    // Connect consecutive selected control points on the same road with a subtle amber-gold highlight span
    const byR = new Map();
    for (const pt of pts) { if (!byR.has(pt.r)) byR.set(pt.r, []); byR.get(pt.r).push(pt); }
    for (const [r, arr] of byR) {
      arr.sort((a, b) => a.i - b.i);
      c.save();
      c.strokeStyle = 'rgba(255,183,3,0.72)'; c.lineWidth = 2.6; c.setLineDash([6, 4]);
      for (let k = 0; k < arr.length - 1; k++) {
        if (arr[k + 1].i - arr[k].i !== 1) continue;
        const a = spotOf({ r: r.id, i: arr[k].i, k: arr[k].k }), b = spotOf({ r: r.id, i: arr[k + 1].i, k: arr[k + 1].k });
        if (a && b) { c.beginPath(); c.moveTo(a[0], a[1]); c.lineTo(b[0], b[1]); c.stroke(); }
      }
      c.restore();
    }
  }
  for (const pt of pts) {
    const q = { r: pt.r.id, i: pt.i, k: pt.k || 'c' };
    const sp = spotOf(q);
    if (sp && sp[0] > -20 && sp[1] > -20 && sp[0] < VW + 20 && sp[1] < VH + 20) {
      c.save();
      c.beginPath(); c.arc(sp[0], sp[1], 12, 0, TAU);
      c.fillStyle = 'rgba(255,183,3,0.22)'; c.fill();
      c.strokeStyle = '#ffb703'; c.lineWidth = 1.8; c.stroke();
      c.restore();
    }
    put(q, 6.5, '#ffb703', 2.2, '#ffffff');
  }
  // Sweep-select brush ring & point marquee rectangle
  if (O.ptSweep && tool === 'sel' && mouse && !(act && (act.gz || act.nav || act.ptBox))) {
    c.save();
    c.beginPath(); c.arc(lastPtr.X, lastPtr.Y, 22, 0, TAU);
    c.fillStyle = 'rgba(255,183,3,0.08)'; c.fill();
    c.strokeStyle = 'rgba(255,183,3,0.85)'; c.lineWidth = 1.5; c.setLineDash([4, 3]); c.stroke();
    c.restore();
  }
  if (act?.ptBox) {
    const [x0, y0, x1, y1] = act.ptBox;
    c.save();
    c.fillStyle = 'rgba(255,255,255,0.12)'; c.strokeStyle = '#ffffff'; c.lineWidth = 1.4; c.setLineDash([5, 4]);
    c.fillRect(x0, y0, x1 - x0, y1 - y0); c.strokeRect(x0, y0, x1 - x0, y1 - y0);
    c.restore();
  }
}
/** Actions of point editing, by name: keys and the properties panel both come here. */
function editDo(what, arg) {
  if (!OPS.S.ed || act) return;
  const S = OPS.S, r = byId(S.ed);
  if (what === 'merge') OPS.merge(!!arg);
  else if (what === 'unmerge') OPS.unmerge();
  else if (what === 'cut') OPS.cutRoad();
  else if (what === 'del') OPS.delPts();
  else if (what === 'line' || what === 'straight' || what === 'edge') { roadWork(what); return; }
  else if (what === 'sharp') RTL.sharp();
  else if (what === 'round') RTL.roundSel(false);
  else if (what === 'done') { editMode(false); return; }
  else if (what === 'edges') {
    const l = S.psel.filter((q) => q.k !== 'c');
    if (!l.length) OPS.holdEdges(r, () => OPS.straight(r, r.pts.flatMap((_, i) => [{ i, k: 'l' }, { i, k: 'r' }])));
    for (const [id, q] of OPS.byRoad(l)) OPS.straight(byId(id), q);
    commit();
  }
  panel(); draw();
}
let nudgedPts = false;
function nudgePts(d) {
  if (!OPS.nudge(d, O.zsoft, O.esoft, O.whole)) return false;
  nudgedPts = true; syncEditNumbers(); draw(); return true;
}
/** While a point is being pulled its height in the panel follows. */
function syncEditNumbers() {
  const q = OPS.S.psel[0], n = $('pth');
  if (q && n && document.activeElement !== n) n.value = Math.round(OPS.pp(q).z * 100) / 100;
}

/* ---- roads of straight pieces with exact turns ('ang'), or with round corners ('arc') ---- */
const angR = () => (tool === 'arc' ? Math.max(O.rr, O.width / 2 + 1) : O.arad);
const dirOf = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]);
function nextV(m, free_) {
  const v = PL.v, l = v.at(-1), b = v.length > 1 ? dirOf(v.at(-2), l) : PL.a0;
  if (!PL.ext && v.length > 2 && hyp(v[0][0] - m.x, v[0][1] - m.y) < Math.max(10, 14 / view.k)) return { p: v[0], close: true, l: 1e9, t: null };
  const st_ = (O.ast * Math.PI) / 180;
  let a = Math.atan2(m.y - l[1], m.x - l[0]), d = hyp(m.x - l[0], m.y - l[1]);
  if (!free_) { const o = b ?? 0, e = o + Math.round(wrapA(a - o) / st_) * st_; d *= Math.max(Math.cos(a - e), 0.2); a = e; }
  d = Math.max(1, Math.round(d));
  return { p: [l[0] + Math.cos(a) * d, l[1] + Math.sin(a) * d], close: false, l: d, t: b == null ? null : wrapA(a - b) };
}
/** Height of the nearest road by a line of points, or 0. */
function heightNear(l) {
  let z = 0, d = 20;
  for (const p of l) for (const r of doc.roads) { if (isWet(r) || isBall(r)) continue; const q = near(r, p[0], p[1], d); if (q && q.d < d) { d = q.d; z = at(r, q.s).z; } }
  return z;
}
const setZ = (r, z) => { const v = z ?? heightNear(r.pts.filter((_, i) => i % 4 === 0)); for (const p of r.pts) p[2] = v; dirty(r); };
function angMove(m, free_) {
  const q = nextV(m, free_), v = [...PL.v];
  if (!q.close) v.push(q.p);
  if (v.length < 2 || q.l < 2) { PL.live = null; return; }
  const deg = q.t == null ? null : Math.round((Math.abs(q.t) * 1800) / Math.PI) / 10;
  const r = { id: -1, name: '', kind: O.kind, ...(O.cond !== 'dry' ? { cond: O.cond } : {}), closed: q.close, own: true, pts: turnPts(v, q.close, angR(), O.width), feats: [], tag: q.close ? t().angClose : (deg == null ? '' : t().angTurn(deg, deg < 0.6 ? 0 : Math.sign(q.t))) + m0(q.l) };
  setZ(r, PL.ext ? PL.ext.p[2] : undefined);
  PL.live = r;
}
function angDown(m, free_) {
  if (!PL) {
    const x = penStart(m);
    if (x) { const g = geo(x.r), a = endDir(g, x.end); PL = { v: [[x.p[0], x.p[1]]], ext: x, a0: x.end ? a : wrapA(a + Math.PI), live: null }; }
    else PL = { v: [[r4(m.x), r4(m.y)]], ext: null, a0: null, live: null };
    return;
  }
  const l = PL.v.at(-1);
  if (hyp(l[0] - m.x, l[1] - m.y) * view.k < 8) { angEnd(false); return; }
  const q = nextV(m, free_);
  if (q.close) { angEnd(true); return; }
  PL.v.push(q.p.map(r4));
  angMove(m, free_);
}
function angEnd(close) {
  const a = PL; PL = null;
  if (!a || a.v.length < 2) { draw(); return; }
  const p = turnPts(a.v, close, angR(), a.ext ? a.ext.p[3] : O.width);
  let r;
  if (a.ext) {
    r = a.ext.r;
    const turn = Math.abs(wrapA(dirOf(a.v[0], a.v[1]) - (a.a0 ?? 0))), more = p.slice(1), n = more.length;
    for (const q of more) q[2] = a.ext.p[2];
    extend(r, a.ext.end, more);
    if (turn > 0.01) { const q = r.pts[a.ext.end ? r.pts.length - 1 - n : n]; while (q.length < 11) q.push(0); q[10] = 1; }
    r.own = true; delete r.plz; dirty(r);
  } else {
    const hz = (q) => { const o = nearest(q[0], q[1], 8); return o && !isWet(o.r) ? at(o.r, o.s).z : null; }, z0 = close ? null : hz(p[0]), z1 = close ? null : hz(p.at(-1));
    p.forEach((q, i) => { q[2] = z0 != null && z1 != null ? z0 + ((z1 - z0) * i) / (p.length - 1) : z0 ?? z1 ?? 0; });
    r = { id: nid(), name: (close ? t().newLoopPrefix : t().newRoadPrefix) + (doc.roads.length + 1), kind: O.kind, ...(O.cond !== 'dry' ? { cond: O.cond } : {}), closed: close, own: true, pts: p, feats: [] };
    doc.roads.push(r);
  }
  sel = { r }; commit(); draw();
}
function planKey(code) {
  if (!PL) return false;
  if (code === 'Escape') PL = null;
  else if (code === 'Backspace') { PL.v.pop(); PL.live = null; if (!PL.v.length) PL = null; else if (mouse) angMove(mouse, false); }
  else if (code === 'Enter' || code === 'NumpadEnter') { angEnd(false); return true; }
  else return false;
  draw(); return true;
}
function paintPlan(c) {
  if (!PL) return;
  for (const v of PL.v) {
    const p = D3 ? proj(v[0], v[1], (PL.ext ? PL.ext.p[2] : PL.live ? PL.live.pts[0][2] : 0) + 0.5) : [sx(v[0]), sy(v[1])];
    if (!p) continue;
    c.beginPath(); c.arc(p[0], p[1], 6, 0, TAU); c.fillStyle = '#ff7d5c'; c.fill(); c.strokeStyle = '#fff'; c.lineWidth = 1.5; c.stroke();
  }
}
/** A plaza pulled from corner to corner; Shift makes it an exact square or circle. */
function plaza(c, m, even) {
  let w = m.x - c.x, h = m.y - c.y;
  if (even) { const s = Math.max(Math.abs(w), Math.abs(h)); w = w < 0 ? -s : s; h = h < 0 ? -s : s; }
  w = Math.round(w); h = Math.round(h);
  if (Math.abs(w) < 6 || Math.abs(h) < 6) return null;
  const q = { t: tool === 'plo' ? 'o' : 'r', x: r4(c.x + w / 2), y: r4(c.y + h / 2), w: Math.abs(w), h: Math.abs(h), a: 0 };
  const r = { id: -1, name: '', kind: O.pk, ...(O.pk === 'field' ? { slow: O.fslow } : {}), closed: true, fill: true, own: true, pts: plazaPts(q), feats: [], plz: q, tag: t().plazaTag(q.w, q.h, q.w === q.h ? q.t : '') };
  setZ(r);
  return r;
}

/* ---- fences ---- */
/** Follows the mouse along a road without jumping to another part of it that passes by. */
function follow(a, m) {
  const go = a.mx ? hyp(m.x - a.mx[0], m.y - a.mx[1]) : 0, L = geo(a.r).L;
  a.mx = [m.x, m.y];
  return near(a.r, m.x, m.y, 1e9, [a.r.closed ? mod(a.s0 + a.cur, L) : a.s0 + a.cur, 45 + go * 2]);
}
/** The edge nearest to the mouse: of a road, of a field, or the outer edge of the grass beside a road. */
function edgeAt(m, skip) {
  let b = null;
  for (const r of vRoads()) {
    if (isWet(r) || isBall(r) || r.kind === 'rail' || r === skip) continue;
    const k = near(r, m.x, m.y, 250);
    if (!k) continue;
    const put = (e, on) => { if (e < k.w / 2 + 14 / view.k && (!b || e < b.e)) b = { k, e, on }; };
    put(Math.abs(k.d - k.w / 2), false);
    for (const f of r.feats) if (f.t === 'verge' && has(r, f, k.s) && JNT.fSides(r, f).includes(k.side > 0 ? 1 : -1)) put(Math.abs(k.d - k.w / 2 - f.w), true);
  }
  return b;
}
const fenceNew = (k, verge_) => ({ id: 0, t: 'fence', a: k.s, b: k.s + 0.1, h: P.fence.h, sd: P.fence.sd !== 'near' ? P.fence.sd : k.side > 0 ? 'left' : 'right', on: verge_ ? 'verge' : 'road' });
/** While a fence is drawn it goes over to the next road or field when the mouse does. */
function fenceMove(a, m) {
  const mx = a.mx, k = follow(a, m); a.mx = mx;
  const r = a.r, v = a.feat.on === 'verge' ? Math.max(0, ...r.feats.filter((q) => q.t === 'verge' && has(r, q, k.s)).map((q) => q.w)) : 0;
  const e = Math.abs(k.d - k.w / 2 - v), b = edgeAt(m, r);
  if (!b || e < 5 || b.e > e - 4) return;
  const q = b.k;
  if (Math.abs(a.cur) >= 3) {
    a.done.push([r, a.feat]);
    const L = geo(r).L, s = Math.min(a.cur > 0 ? a.feat.b : a.feat.a, L - 0.001), c = eg(r, at(r, s), k.side > 0 ? 1 : -1), n = near(q.r, c[0], c[1], 25);
    if (n) { let d = Math.abs(n.s - q.s); if (q.r.closed) d = Math.min(d, geo(q.r).L - d); if (d < 30) q.s = n.s; }
  }
  a.r = q.r; a.s0 = q.s; a.cur = 0; a.feat = fenceNew(q, b.on); a.mx = null;
}
function onFence(m) {
  let b = null;
  for (const r of vRoads()) for (const f of r.feats) if (f.t === 'fence') for (const q of JNT.fenceRuns(r, f)) {
    let l = null;
    for (const p of q.p) {
      const s = D3 ? proj(p.x, p.y, p.z + f.h / 2) : [sx(p.x), sy(p.y)];
      if (s && l) { const d = segDist(m.X, m.Y, l, s); if (d < 7 && (!b || d < b.d)) b = { d, r, f }; }
      l = s;
    }
  }
  return b && { r: b.r, f: b.f };
}

/* ---- joining roads ---- */
let jA = null;
const jpos = (j) => { const g = geo(j.r); return at(j.r, j.end == null ? j.s : j.end ? g.L : 0); };
function joinPt(m) {
  let b = null;
  for (const r of vRoads()) if (!r.closed && !isBall(r)) for (const e of [0, 1]) {
    const p = r.pts.at(e ? -1 : 0), d = hyp(p[0] - m.x, p[1] - m.y);
    if (d < Math.max(p[3] / 2, 16 / view.k) && (!b || d < b.d)) b = { r, end: e, d };
  }
  if (b) return b;
  let q = nearest(m.x, m.y, 10 / view.k);
  if (!q) for (const r of vRoads()) if (!q && inside(r, m.x, m.y)) q = over(r, m.x, m.y, 0);
  return q && { r: q.r, s: q.s };
}
const joinOk = (a, b) => a && b && isWet(a.r) === isWet(b.r) && (a.r !== b.r ? true : a.end != null && b.end != null && a.end !== b.end && geo(a.r).L > 60);

function bend(a, b) {
  const p = jpos(a), q = jpos(b), D = hyp(q.x - p.x, q.y - p.y) || 1, cx_ = (q.x - p.x) / D, cy_ = (q.y - p.y) / D;
  const tan = (j, o, first) => {
    let x = Math.cos(o.a), y = Math.sin(o.a);
    if (j.end != null) { const k = (j.end ? 1 : -1) * (first ? 1 : -1); return [x * k, y * k]; }
    const other = first ? b : a, k = other.end === (first ? 1 : 0) ? -1 : 1;
    x = x * k + cx_; y = y * k + cy_; const l = hyp(x, y);
    return l < 0.3 ? [cx_, cy_] : [x / l, y / l];
  };
  const A = tan(a, p, true), B_ = tan(b, q, false), n = Math.max(1, Math.round((D * 1.15) / STEP)), out = [];
  for (let i = 1; i < n; i++) {
    const tt = i / n, t2 = tt * tt, t3 = t2 * tt;
    const h0 = 2 * t3 - 3 * t2 + 1, h1 = t3 - 2 * t2 + tt, h2 = 3 * t2 - 2 * t3, h3 = t3 - t2, e = ss(tt);
    out.push([h0 * p.x + h1 * A[0] * D + h2 * q.x + h3 * B_[0] * D, h0 * p.y + h1 * A[1] * D + h2 * q.y + h3 * B_[1] * D, p.z + (q.z - p.z) * e, p.w + (q.w - p.w) * e]);
  }
  return out;
}

function extend(r, end, add_) {
  delete r['e' + (end ? 1 : 0)]; delete r.plz;
  OPS.bare(r, end);
  const k = grip(r);
  if (end) { r.pts.push(...add_); dirty(r); regrip(r, k); }
  else { const m = add_.length * SUB; r.pts.unshift(...add_.reverse()); dirty(r); regrip(r, { F: k.F.map(([f, x, y]) => [f, x + m, y + m]), I: k.I.map(([i, x]) => [i, x + m]) }); }
}

function join(a, b) {
  const gap = hyp(jpos(a).x - jpos(b).x, jpos(a).y - jpos(b).y);
  let r;
  if (a.end == null && b.end != null) [a, b] = [b, a];
  if (a.r === b.r) {
    r = a.r; if (!a.end) [a, b] = [b, a];
    const m = bend(a, b); delete r.e0; delete r.e1; OPS.bare(r, 0); OPS.bare(r, 1); if (gap < 4) r.pts.pop();
    dirty(r);
    const k = grip(r); r.pts.push(...m); r.closed = true; if (isSoft(r)) r.fill = true; dirty(r); regrip(r, k);
  } else if (a.end != null && b.end != null) {
    if (a.end === b.end) { const x = a.end ? b : a; reverse(x.r); x.end = 1 - x.end; }
    if (!a.end) [a, b] = [b, a];
    if (a.r.kind !== b.r.kind) {
      const m = bend(a, b), P_ = jpos(a), Q = jpos(b);
      if (a.r.kind === 'field') {
        r = b.r; if (gap < 6) { const p = r.pts[0]; p[0] = P_.x; p[1] = P_.y; p[2] = P_.z; dirty(r); }
        else extend(r, 0, [...m.reverse().map((p) => [p[0], p[1], p[2], Q.w]), [P_.x, P_.y, P_.z, Q.w]]);
      } else {
        r = a.r; if (gap < 6) { const p = r.pts.at(-1); p[0] = Q.x; p[1] = Q.y; p[2] = Q.z; dirty(r); }
        else extend(r, 1, [...m.map((p) => [p[0], p[1], p[2], P_.w]), [Q.x, Q.y, Q.z, P_.w]]);
      }
      resample(r); sel = { r }; jA = null; commit(); $('stat').textContent = t().statJoinedTwo(a.r.name, b.r.name); return r;
    }
    r = a.r; const o = b.r, m = bend(a, b), k = grip(o), ka = grip(r);
    delete r.e1; if (o.e1) r.e1 = o.e1; delete r.plz; OPS.bare(r, 1); OPS.bare(o, 0); if (gap < 4) r.pts.pop();
    if (o.own) r.own = true;
    const sh = (r.pts.length + m.length) * SUB; r.pts.push(...m, ...o.pts); dirty(r); regrip(r, ka);
    const g = geo(r);
    for (const [f, x, y] of k.F) { f.a = lerpA(g.S, x + sh); f.b = lerpA(g.S, y + sh); r.feats.push(f); }
    for (const [i, x] of k.I) { i.r = r.id; i.s = lerpA(g.S, x + sh); }
    doc.roads = doc.roads.filter((q) => q !== o); XTR.wed(r, o);
  } else if (a.end != null) {
    r = a.r; const q = jpos(b), w = jpos(a).w, fw = r.kind === 'field' && b.r.kind !== 'field';
    if (gap < 6) { const p = r.pts.at(a.end ? -1 : 0); p[0] = q.x; p[1] = q.y; p[2] = q.z; dirty(r); }
    else extend(r, a.end, [...bend(a, b).map((p) => [p[0], p[1], p[2], fw ? p[3] : w]), [q.x, q.y, q.z, fw ? q.w : w]]);
  } else {
    const p = jpos(a), q = jpos(b), w = Math.min(p.w, q.w);
    r = { id: nid(), name: t().newConnectorPrefix + (doc.roads.length + 1), kind: a.r.kind === 'field' ? b.r.kind : a.r.kind, closed: false, pts: [[p.x, p.y, p.z, w], ...bend(a, b).map((e) => [e[0], e[1], e[2], w]), [q.x, q.y, q.z, w]], feats: [] };
    doc.roads.push(r);
  }
  resample(r); sel = { r }; jA = null; commit(); $('stat').textContent = t().statJoinedOne(r.name);
  return r;
}

function drag(a, m) {
  const dx = m.x - a.x0, dy = m.y - a.y0, r = a.r, g = a.S, L = a.L, s0 = g[a.i], R = O.whole ? 1e9 : isBall(r) ? Math.min(O.soft, L / 3) : O.soft;
  r.pts.forEach((p, i) => {
    let d = Math.abs(g[i] - s0); if (r.closed) d = Math.min(d, L - d);
    const w = i === a.i ? 1 : d >= R ? 0 : 0.5 + 0.5 * Math.cos(((Math.PI * d) / R) * (R > 1e8 ? 0 : 1));
    p[0] = a.P[i][0] + dx * w; p[1] = a.P[i][1] + dy * w;
  });
  dirty(r); regrip(r, a.k);
}

const eraseAt = picks((m) => {
  const R = O.er;
  doc.items = doc.items.filter((i) => {
    if (i.hide || i.lock) return true;
    const p = pos(i);
    if (i.t === 'arena') return hyp(p.x - m.x, p.y - m.y) > R;
    return hyp(p.x - m.x, p.y - m.y) > R + Math.min(i.w || i.size, 18) / 2;
  });
  for (const r of [...vRoads()]) {
    for (const f of [...r.feats]) {
      if (f.t === 'fence') { JNT.eraseFence(r, f, m.x, m.y, R); continue; }
      const p = at(r, f.a + flen(r, f) / 2);
      if (hyp(p.x - m.x, p.y - m.y) < R) { raise(r, f, -1); r.feats.splice(r.feats.indexOf(f), 1); }
    }
    if (O.erRoad && isPool(r)) { if (LIQ.inRing(r, m.x, m.y)) doc.roads.splice(doc.roads.indexOf(r), 1); continue; }
    if (O.erRoad && isBall(r)) { if ([r.pts[0], r.pts.at(-1)].some((p) => hyp(p[0] - m.x, p[1] - m.y) < R)) doc.roads.splice(doc.roads.indexOf(r), 1); continue; }
    if (O.erRoad) cut(r, m, R);
  }
  if (sel && !alive()) sel = null;
});

const alive = () => (sel.it ? doc.items.includes(sel.it) : doc.roads.includes(sel.r) && (!sel.f || sel.r.feats.includes(sel.f)));
function free(i) { const p = pos(i); i.x = p.x; i.y = p.y; i.rot = Math.round((p.a * 180) / Math.PI); delete i.r; delete i.s; delete i.side; }

function cut(r, m, R) {
  const n = r.pts.length, bad = r.pts.map((p) => hyp(p[0] - m.x, p[1] - m.y) < Math.max(R, 6));
  if (!bad.includes(true)) return;
  const runs = [], o = r.closed ? bad.indexOf(true) : 0; let c = [];
  for (let k = 0; k < n; k++) { const i = (o + k) % n; if (bad[i]) { if (c.length > 1) runs.push(c); c = []; } else c.push(i); }
  if (c.length > 1) runs.push(c);
  const g = geo(r), I = attached(r).map((i) => [i, idx(g, i.s) / SUB]), F = r.feats.map((f) => [f, idx(g, f.a) / SUB, idx(g, f.b) / SUB]);
  doc.roads.splice(doc.roads.indexOf(r), 1);
  const used = new Set();
  runs.forEach((q, j) => {
    const nr = { id: nid(), name: r.name + (runs.length > 1 ? ` (${j + 1})` : ''), kind: r.kind, closed: false, ...Object.fromEntries(['slow', 'cond', 'own', 'deep', 'step', 'auto', 'hz', 'liq', 'lc', 'low', 'dmg', 'fam', 'lane', 'air'].filter((k) => r[k] !== undefined).map((k) => [k, r[k]])), pts: q.map((i) => [...r.pts[i]]), feats: [] };
    doc.roads.push(nr);
    const G = geo(nr), u = (v) => { const w = r.closed ? mod(v - q[0], n) : v - q[0]; return w >= 0 && w <= q.length - 1 ? lerpA(G.S, w * SUB) : null; };
    for (const [f, a, b] of F) { const A = u(a), B_ = u(b); if (A != null && B_ != null && B_ > A) nr.feats.push({ ...f, a: A, b: B_ }); }
    for (const [i, s] of I) { const v = u(s); if (v != null && !used.has(i)) { used.add(i); i.r = nr.id; i.s = v; } }
  });
  doc.items = doc.items.filter((i) => i.r !== r.id);
}

// Tiered hit testing: 'small' (pickups/spawns/traps/secrets/notes) -> 'struct' (buildings/mountains/walls/hazards) -> 'floor' (arenas/ground)
const hitItem = picks((m, tier) => {
  let b = null;
  for (const i of vItems()) {
    if (i.t === 'easter' && i.hidden && !O.secrets) continue;
    const o = IT[i.t];
    const iTier = o.g === 'arena' || o.g === 'ground' || ['zone', 'safezone', 'deathzone'].includes(i.t) ? 'floor' : o.g === 'world' || o.g === 'hazard' || o.g === 'vfx' || i.t === 'secretwall' ? 'struct' : 'small';
    if (iTier !== tier) continue;
    if (i.t === 'arena') {
      if (ptInPoly(arenaPoly(i), m.x, m.y)) {
        const d = hyp(i.x - m.x, i.y - m.y);
        if (!b || d < b.d) b = { it: i, d };
      }
      continue;
    }
    if (i.t === 'group') {
      const p = pos(i);
      const d = sdist(p.x, p.y, () => itemZ(i) + (D3 ? 1.5 : 0), m);
      const R = 18;
      if (d < R && (!b || d / R < b.d)) b = { it: i, d: d / R };
      continue;
    }
    const p = pos(i);
    const zFn = () => itemZ(i) + (o.g === 'prize' || o.g === 'combat' ? 1.5 * imul : i.t === 'bldg' ? (i.h || 30) * 0.4 : i.t === 'mount' ? (i.h || 50) * 0.35 : 0);
    const d = D3 && i.t === 'cam_pin' ? Math.min(sdist(p.x, p.y, zFn, m), sdist(p.x, p.y, () => lensZ(i), m)) : sdist(p.x, p.y, zFn, m);
    const R = Math.max((o.one ? 6 : Math.max(i.w || 0, i.size)) * view.k, o.m, 14) / 2 + 3;
    if (d < R && (!b || d / R < b.d)) b = { it: i, d: d / R };
  }
  return b;
});

const hitPt = picks((m) => {
  let b = null;
  for (const r of vRoads()) {
    const n = ptStep(r);
    r.pts.forEach((p, i) => {
      if (i % n && i !== r.pts.length - 1) return;
      const d = sdist(p[0], p[1], () => p[2] + 0.5, m);
      if (d < 8 && (!b || d < b.d) && !XTR.hidden(r, i)) b = { r, i, d };
    });
  }
  return b;
});

/* ---- custom Note modal ---- */
let pendingNotePos = null;
function openNoteModal(m) {
  pendingNotePos = { x: m.x, y: m.y };
  const inp = $('note-input');
  inp.value = '';
  $('note-modal').hidden = false;
  window.setTimeout(() => inp.focus(), 20);
}
function closeNoteModal(confirm) {
  const modal = $('note-modal');
  if (modal.hidden) return;
  const textVal = $('note-input').value.trim();
  modal.hidden = true;
  if (confirm && textVal && pendingNotePos) {
    const it = mk('note', pendingNotePos.x, pendingNotePos.y);
    it.text = textVal;
    add(it);
    sel = { it };
    commit();
  }
  pendingNotePos = null;
  mouse = null;
  cv.focus();
}

const down = (e) => (tool === 'sel' ? picks(press)(e) : press(e));
function press(e) {
  closeMenus();
  closeBasicFlyout();
  cv.focus();
  if (act && act.gz && act.gz.modal) {
    if (e.button === 2) cancelModalGrab();
    else if (e.button === 0) confirmModalGrab();
    return;
  }
  cv.setPointerCapture(e.pointerId);
  if (copyDrag(e)) return;
  const nav = navMode(e);
  if (nav) { navStart(nav, e.offsetX, e.offsetY, e.button); return; }
  if (e.button) return;
  const tri = hitTriad(e.offsetX, e.offsetY);
  if (tri) { navStart('orbit', e.offsetX, e.offsetY, 0, tri); return; }
  const m = (mouse = ms(e));

  if (tool === 'sel' && OPS.S.ed) {
    const gh = hitGizmo(e.offsetX, e.offsetY);
    if (gh) { startGizmoDrag(gh, e); draw(1); return; }
    editDown(e, m); return;
  }
  if (tool === 'sel') {
    if (parPick) { parentPicked(hitObj(m)); return; }
    const gh = hitGizmo(e.offsetX, e.offsetY);
    if (gh) { startGizmoDrag(gh, e); draw(1); return; }
    const soft = softNav(e);
    const whole = (r) => (!!multi() && isSel(r)) || (isPool(r) && OPS.S.ed !== r.id);
    const ptNow = hitPt(m);
    const activeRoadId = activePointSels()[0]?.r?.id || (sel?.r && !sel?.f ? sel.r.id : null);

    // Sweep Select Points brush mode: dragging sweeps continuously across control points; Shift/Ctrl drags marquee
    if (O.ptSweep) {
      if (e.ctrlKey || e.metaKey) {
        act = { ptBox: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], add: true, roadId: activeRoadId, ptHit: ptNow };
        return;
      }
      if (!e.shiftKey && !ptNow && !hitRoad(m)) {
        // Dragging on empty space in sweep mode also draws a crisp marquee box, or short click clears
        act = { ptBox: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], add: false, roadId: activeRoadId, sweepFallback: 1, X: e.offsetX, Y: e.offsetY };
        return;
      }
      const res = sweepPtsAt(e.offsetX, e.offsetY, activeRoadId);
      act = { sweep: 1, roadId: res.roadId || activeRoadId, X: e.offsetX, Y: e.offsetY, mv: 0 };
      if (res.added) panel();
      draw(1); return;
    }

    // Shift+Click / Shift+Drag on a road control point -> toggle point on click, or sweep-select along the road on drag!
    if (e.shiftKey && ptNow && !whole(ptNow.r)) {
      act = { sweep: 1, togglePt: { r: ptNow.r, i: ptNow.i, k: 'c' }, roadId: ptNow.r.id, X: e.offsetX, Y: e.offsetY, mv: 0 };
      return;
    }
    // Shift+Drag or Ctrl+Drag when a road or road control point is active -> marquee box selects road control points!
    if ((e.ctrlKey || e.metaKey) && !soft) {
      if (ptNow && !whole(ptNow.r)) {
        act = { ptBox: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], pick: hitObj(m), ptHit: ptNow, add: true, roadId: ptNow.r.id };
        return;
      }
      if (activeRoadId) {
        act = { ptBox: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], pick: hitObj(m), ptHit: null, add: true, roadId: activeRoadId };
        return;
      }
      act = { box: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], pick: hitObj(m), choose: 1 };
      return;
    }
    if (e.shiftKey && activeRoadId && !soft) {
      act = { ptBox: [e.offsetX, e.offsetY, e.offsetX, e.offsetY], add: true, roadId: activeRoadId };
      return;
    }
    if (soft) {
      // If a road/point is active and Shift+Left (even if bound to soft pan) starts on empty space, allow box-select on Shift+Ctrl; otherwise soft nav
      const p = ptNow;
      if (!p || whole(p.r) || !isSel(p.r)) { act = { soft, pick: hitObj(m), X: e.offsetX, Y: e.offsetY }; return; }
    }
    if (sel && sel.f) {
      for (const w of ['a', 'b']) {
        const p = at(sel.r, sel.f[w]);
        if (sdist(p.x, p.y, () => surf(sel.r, p.s, 0), m) < 10) { raise(sel.r, sel.f, -1); act = { edge: w, r: sel.r, f: sel.f, a0: sel.f.a, b0: sel.f.b }; return; }
      }
    }
    const hc = hitCorner(m);
    if (hc && !whole(hc.r)) { clearPointSel(); act = { cor: 1, ...hc, z: D3 ? hc.r.pts.at(hc.e ? -1 : 0)[2] : null, mv: 0 }; sel = { r: hc.r }; panel(); draw(); return; }

    const iSmall = hitItem(m, 'small');
    let pt = ptNow;
    if (pt && whole(pt.r)) pt = null;
    if (iSmall && !(pt && pt.d < 4 && iSmall.d > 0.5)) {
      pressObj({ it: iSmall.it }, e, m); return;
    }
    const curPts = activePointSels();
    const alreadyMulti = pt && curPts.length > 1 && curPts.some((q) => q.r.id === pt.r.id && q.i === pt.i);
    if (pt && pt.r.own) {
      if (!alreadyMulti) selectRoadPoint(pt.r, pt.i, 'c');
      const q = { r: pt.r.id, i: pt.i, k: 'c' };
      grabPts(q, e, m, D3 ? pt.r.pts[pt.i][2] : null, true);
      panel(); draw(); return;
    }
    if (pt) {
      if (!alreadyMulti) selectRoadPoint(pt.r, pt.i, 'c');
      const g = geo(pt.r), z = D3 ? pt.r.pts[pt.i][2] : null, w = D3 ? pick3(m.X, m.Y, z) : m;
      act = { pt: 1, keepMulti: alreadyMulti, z, lift: D3 && e.shiftKey, H: pt.r.pts.map((q) => q[2]), r: pt.r, i: pt.i, x0: w.x, y0: w.y, P: pt.r.pts.map((q) => [q[0], q[1]]), S: pt.r.pts.map((_, ii) => g.S[ii * SUB]), L: g.L, k: grip(pt.r), mv: 0, X: e.offsetX, Y: e.offsetY };
      panel(); draw(); return;
    }
    const iStruct = hitItem(m, 'struct');
    if (iStruct) {
      pressObj({ it: iStruct.it }, e, m); return;
    }
    const wr = hitRoad(m);
    if (wr && whole(wr)) { pressObj({ r: wr }, e, m); return; }
    const fn = onFence(m);
    if (fn) { clearPointSel(); sel = fn; panel(); draw(); return; }
    const q = nearest(m.x, m.y, 4 / view.k, null, true);
    if (q && q.d <= q.w / 2 && q.r.kind !== 'field') { clearPointSel(); pick(q); return; }
    const vg = onVerge(m);
    if (vg) { clearPointSel(); sel = vg; panel(); draw(); return; }
    if (q) { clearPointSel(); pick(q); return; }
    const fr_ = vRoads().find((r) => inside(r, m.x, m.y));
    if (fr_) { clearPointSel(); sel = { r: fr_ }; panel(); draw(); return; }

    const iFloor = hitItem(m, 'floor');
    if (iFloor) {
      pressObj({ it: iFloor.it }, e, m); return;
    } else {
      clearPointSel();
      sel = null;
      navStart('orbit', e.offsetX, e.offsetY);
    }
    panel(); draw(); return;
  }

  // Tools that draw straight or even shapes with Shift keep it.
  const softly = softNav(e);
  if (softly && !(e.shiftKey && (isSplineTool() || ['ang', 'arc', 'plr', 'plo'].includes(tool) || (tool === 'pool' && O.psh !== 'free')))) { act = { soft: softly, X: e.offsetX, Y: e.offsetY }; return; }
  if (isSplineTool()) {
    const x = penStart(m);
    act = { pen: 1, raw: [x ? [x.p[0], x.p[1]] : [m.x, m.y]], ext: x };
    return;
  }
  if (tool === 'ball') { const c = BST?.c || m; BST = null; act = { ball: 1, c, live: ballWay(c, m) }; draw(); return; }
  if (tool === 'join') {
    const p = joinPt(m);
    if (!p) { jA = null; $('stat').textContent = t().statClickRoad; draw(); return; }
    if (joinOk(jA, p)) { join(jA, p); return; }
    act = { join: p, X: e.offsetX, Y: e.offsetY }; jA = null; draw(); return;
  }
  if (tool === 'ring') { act = { ring: 1, c: m }; return; }
  if (tool === 'ang' || tool === 'arc') { angDown(m, e.shiftKey); draw(); return; }
  if (tool === 'plr' || tool === 'plo') { act = { plz: 1, c: m }; return; }
  if (tool === 'pool') { act = { pool: 1, c: m, raw: [[m.x, m.y]], X: e.offsetX, Y: e.offsetY }; return; }
  if (tool === 'rock_brush') { act = { brush: 1, rocks: 1, lx: m.x, ly: m.y }; scatterRocks(m); draw(); return; }
  if (tool === 'wfall') {
    const q = RTL.addFall(m, 14 / view.k);
    if (q) { sel = { r: q.r, f: q.f }; if (!q.old) commit(); else panel(); }
    draw(); return;
  }
  if (tool === 'rule') { act = { rule: [m, m] }; draw(); return; }
  if (tool === 'erase') { act = { brush: 1, erase: 1 }; eraseAt(m); draw(); return; }
  if (tool === 'note') { openNoteModal(m); return; }
  if (tool === 'rtrap_brush') {
    act = { brush: 1, rtrapBrush: 1, lx: m.x, ly: m.y };
    scatterRandomTraps({ count: 3, cx_: m.x, cy_: m.y, radius: O.scatterRadius, minSpacing: 16 });
    draw();
    return;
  }
  if (FEAT[tool] || tool === 'wid') {
    const ea = tool === 'fence' && edgeAt(m), q = tool === 'fence' ? ea && ea.k : nearest(m.x, m.y, 14 / view.k);
    if (ea) act = { rs: 1, r: q.r, s0: q.s, cur: 0, mx: null, done: [], feat: fenceNew(q, ea.on) };
    else if (q) {
      act = { rs: 1, done: [], r: q.r, s0: q.s, cur: 0, feat: { id: 0, t: tool === 'wid' ? 'hump' : tool, a: q.s, b: q.s + 0.1, h: tool === 'wid' ? 0 : P[tool].h, ...(tool === 'verge' ? { w: P.verge.w, sd: P.verge.sd } : {}) } };
    } else if (tool === 'dip' || tool === 'hump') {
      const tp = tool === 'dip' ? 'gdip' : 'ghump';
      act = { spot: { id: 0, t: tp, x: m.x, y: m.y, size: 4, h: P[tool].h, rot: 0 }, c: m };
    } else {
      $('stat').textContent = t().statBrushRoad;
    }
    draw(); return;
  }
  if (IT[tool]) {
    const p = P[tool];
    act = { brush: 1, put: 1, lx: m.x, ly: m.y };
    if (p.R) scatter(m);
    else for (const g of ghosts(m)) act.last = add(g, true);
    draw();
  }
}

/** An object is pressed: it alone is chosen and follows the mouse; a parent moves its children LIVE, and a child moves independently. */
function pressObj(s, e, m) {
  clearPointSel();
  const was = !!multi() && isSel(objOf(s));
  if (was) sel = s; else choose(s);
  if (GIZMO.lock) { startAxisLockedDrag(GIZMO.lock, e, false); panel(); draw(); return; }
  const hasKids = withKids(chosen()).length > 1;
  if (multi() || s.r || hasKids) {
    const z = D3 ? (s.it ? itemZ(s.it) : m.z ?? 0) : null, w = D3 ? pick3(m.X, m.Y, z) : m;
    act = { objs: chosen().filter((q) => !objOf(q).lock), pick: was ? s : null, x0: w.x, y0: w.y, z, X: m.X, Y: m.Y, h: null };
  } else {
    const q = pos(s.it), z = D3 ? itemZ(s.it) : null, w = D3 ? pick3(m.X, m.Y, z) : m;
    act = { it: s.it, ox: q.x - w.x, oy: q.y - w.y, mv: 0, z };
  }
  panel(); draw();
}
const hitRoad = picks((m) => {
  const q = nearest(m.x, m.y, 4 / view.k, null, true);
  if (q && q.d <= q.w / 2 && q.r.kind !== 'field') return q.r;
  return onFence(m)?.r || onVerge(m)?.r || q?.r || vRoads().find((r) => inside(r, m.x, m.y)) || null;
});
/** The object under the mouse, in the order a click takes them. */
function hitObj(m) {
  const i = hitItem(m, 'small') || hitItem(m, 'struct');
  if (i) return { it: i.it };
  const r = hitRoad(m);
  if (r) return { r };
  const f = hitItem(m, 'floor');
  return f ? { it: f.it } : null;
}
/** Ctrl and the left button: a click adds one object, a drag adds all inside the frame. */
const chooseUp = picks(({ box: [x0, y0, x1, y1], pick: hit }) => {
  const [x, X, y, Y] = [Math.min(x0, x1), Math.max(x0, x1), Math.min(y0, y1), Math.max(y0, y1)];
  if (X - x <= 3 && Y - y <= 3) { if (hit) choose(hit, { add: true }); }
  else {
    const inBox = (p) => p && p[0] >= x && p[0] <= X && p[1] >= y && p[1] <= Y, keys = new Set(chosen().map(keyOf));
    let last_ = null;
    const take = (s) => { keys.add(keyOf(s)); last_ = s; };
    for (const r of vRoads()) if (r.pts.every((p) => inBox(toScr(p)))) take({ r });
    for (const it of vItems()) { const p = pos(it); if (!(it.t === 'easter' && it.hidden && !O.secrets) && inBox(toScr([p.x, p.y, D3 ? itemZ(it) : 0]))) take({ it }); }
    if (last_) setSelection([...keys], last_);
  }
  panel(); draw();
});
function paintBox(c) {
  if (!act?.choose) return;
  const [x0, y0, x1, y1] = act.box;
  c.save(); c.fillStyle = 'rgba(255,255,255,0.12)'; c.strokeStyle = '#ffffff'; c.lineWidth = 1; c.setLineDash([4, 3]);
  c.fillRect(x0, y0, x1 - x0, y1 - y0); c.strokeRect(x0, y0, x1 - x0, y1 - y0); c.restore();
}

function pick(q) {
  const f = q.r.feats.filter((x) => x.t !== 'verge' && x.t !== 'fence' && (has(q.r, x, q.s) || (isFall(x) && q.s > x.a - Math.max(3, 8 / view.k) && q.s < x.b + Math.max(5, x.h * 0.4, 12 / view.k)))).sort((a, b) => flen(q.r, a) - flen(q.r, b))[0];
  sel = f && !(sel && sel.f === f) ? { r: q.r, f } : { r: q.r };
  panel(); draw();
}

function scatter(m) {
  const p = P[tool], gap = Math.max(p.gap, 1), n = clamp(Math.round((p.R * p.R * 3) / gap / gap), 1, 40);
  const old = doc.items.filter((i) => i.t === tool && hyp(i.x - m.x, i.y - m.y) < p.R + gap);
  for (let i = 0; i < n; i++) {
    const a = Math.random() * TAU, d = Math.sqrt(Math.random()) * p.R, x = m.x + Math.cos(a) * d, y = m.y + Math.sin(a) * d;
    if (old.some((o) => hyp(o.x - x, o.y - y) < gap) || nearest(x, y, Math.min(p.size, 20) / 2)) continue;
    const it = mk(tool, x, y);
    it.rot = Math.floor(Math.random() * 360);
    it.size = Math.round(p.size * (0.8 + Math.random() * 0.4) * 10) / 10;
    old.push(add(it));
  }
}

/** Stones of every size around the mouse, not on roads and not in pools. */
function scatterRocks(m) {
  const R = O.rockR, gap = O.rockGap, old = vItems().filter((i) => i.t === 'rock' && hyp(i.x - m.x, i.y - m.y) < R + gap), n = clamp(Math.round((R * R * 2) / gap / gap), 2, 30);
  for (let i = 0; i < n; i++) {
    const a = Math.random() * TAU, d = Math.sqrt(Math.random()) * R, x = m.x + Math.cos(a) * d, y = m.y + Math.sin(a) * d, size = Math.max(1.5, P.rock.size * (0.35 + Math.random() ** 2 * 0.9));
    if (old.some((o) => hyp(o.x - x, o.y - y) < Math.max(gap * 0.7, (o.size + size) * 0.45)) || nearest(x, y, size / 2) || vRoads().some((r) => isPool(r) && LIQ.inRing(r, x, y))) continue;
    const it = mk('rock', x, y), mixed = ['boulder', 'boulder', 'boulder', 'slab', 'pile', 'spire', 'pebbles'];
    it.form = O.rockForm === 'mix' ? mixed[Math.floor(Math.random() * mixed.length)] : O.rockForm;
    it.size = Math.round(size * 10) / 10; it.h = Math.round(size * (P.rock.h / P.rock.size) * (0.75 + Math.random() * 0.5) * 10) / 10; it.rot = Math.floor(Math.random() * 360);
    old.push(add(it));
  }
}

function ringRoad(c, R) {
  const n = Math.max(6, Math.round((TAU * R) / STEP));
  let z = 0, D = 1e9;
  for (let i = 0; i < n; i++) for (const r of doc.roads) {
    if (isBall(r)) continue;
    const q = near(r, c.x + R * Math.cos((TAU * i) / n), c.y + R * Math.sin((TAU * i) / n), 12);
    if (q && q.d < D) { D = q.d; z = at(r, q.s).z; }
  }
  return { id: -1, name: t().newLoopPrefix.trim(), kind: O.kind, ...(O.cond !== 'dry' ? { cond: O.cond } : {}), closed: true, ring: 1, pts: Array.from({ length: n }, (_, i) => [c.x + R * Math.cos((TAU * i) / n), c.y + R * Math.sin((TAU * i) / n), z, O.width]), feats: [] };
}

/* ---- turn signs: they stand 1 m behind the edge of a road (or of the grass beside it) ---- */
const signRot = (side) => (side < 0 ? -68 : 68);
function signSide(r, s, side) {
  const o = side < 0 ? -1 : 1, p = at(r, s), q = eg(r, p, o), w = hyp(q[0] - p.x, q[1] - p.y), d = Math.abs(Math.abs(side) - 1 - w);
  let e = w;
  for (const f of r.feats) if (f.t === 'verge' && has(r, f, s) && JNT.fSides(r, f).includes(o) && Math.abs(Math.abs(side) - 1 - w - f.w) < d) e = w + f.w;
  return r4(o * (e + 1));
}
/** The road that would hold a sign put here: the one whose edge is the nearest. */
function signHold(x, y) {
  let b = null;
  for (const r of vRoads()) {
    if (isWet(r) || isBall(r) || r.kind === 'rail' || OPS.isFull(r)) continue;
    const q = near(r, x, y, 250);
    if (!q) continue;
    const e = Math.abs(q.d - (Math.abs(signSide(r, q.s, q.side)) - 1));
    if ((q.d <= q.w / 2 || e < 10) && (!b || e < b.e)) b = { ...q, e };
  }
  return b;
}
/** After the driving direction of a road was turned round its signs show the way of the new driver. */
function turnSigns(r) {
  for (const i of attached(r)) if (IT[i.t].g === 'sign') { i.rot = -wrapDeg((i.rot || 0) + 180); i.t = i.t === 'turnl' ? 'turnr' : 'turnl'; }
}

/* ---- the way of the spiked ball: it comes out of the Spawner (first point) and goes into the Ender (last point) ---- */
let BST = null;
/** How high the ball rolls there: on a road, else on a field, an arena or the ground. */
function topZ(x, y) {
  let b = null;
  for (const f of [false, true]) {
    for (const r of doc.roads) {
      if (isWet(r) || isBall(r) || (r.kind === 'field') !== f) continue;
      const q = near(r, x, y, 120);
      if (q && q.d <= q.w / 2) { const z = surf(r, q.s, q.side); if (b === null || z > b) b = z; }
      else if (!q || q.d > q.w / 2) { const i = inside(r, x, y) && over(r, x, y, 0); if (i) { const z = at(r, i.s).z; if (b === null || z > b) b = z; } }
    }
    if (b !== null) break;
  }
  const d = arenaZAt(x, y);
  if (b !== null || d !== null) return Math.max(b ?? -1e9, d ?? -1e9);
  if (!LAND || landOld) makeLand();
  return groundAt(x, y);
}
/** The ways of the ball lie on whatever is under them. */
function layBalls() {
  for (const r of doc.roads) if (isBall(r)) { r.pts.forEach((p) => { p[2] = r4(topZ(p[0], p[1])); }); dirty(r); }
}
function ballWay(a, b) {
  const l = hyp(b.x - a.x, b.y - a.y), h = (v) => Math.round(v * 2) / 2;
  if (l < 8) return null;
  const r = { id: -1, name: '', kind: 'ball', closed: false, step: 5, every: O.bevery, speed: O.bspeed, tag: `Spawner → Ender, ${m0(l)}`, pts: [a, b].map((p) => [h(p.x), h(p.y), r4(topZ(p.x, p.y)), 3]), feats: [] };
  resample(r);
  return r;
}
const ballSpeed = (r) => r.speed ?? 50, ballEvery = (r) => r.every ?? 3;
const BALL_ENDS = [['Spawner', '#8c2f22', '#e0a21c'], ['Ender', '#4a3560', '#b07ae0']];
/** Both ends from above. */
function ballEnds2(c, r) {
  const L = geo(r).L, z = Math.max(4.4 * view.k, 17);
  BALL_ENDS.forEach(([n, col, rim], e) => {
    const p = at(r, e ? L : 0), x = sx(p.x), y = sy(p.y);
    c.beginPath(); c.arc(x, y, z / 2, 0, TAU); c.fillStyle = col; c.fill(); c.strokeStyle = rim; c.lineWidth = 2; c.stroke();
    c.save(); c.translate(x, y); c.rotate(-p.a); c.beginPath();
    if (e) { const q = z * 0.2; c.moveTo(-q, -q); c.lineTo(q, q); c.moveTo(-q, q); c.lineTo(q, -q); c.strokeStyle = '#ffffff'; c.stroke(); }
    else { c.moveTo(z * 0.32, 0); c.lineTo(-z * 0.2, z * 0.26); c.lineTo(-z * 0.2, -z * 0.26); c.closePath(); c.fillStyle = '#ffffff'; c.fill(); }
    c.restore();
    if (O.names) text(c, n, x, y - z / 2 - 11, { b: 1, c: rim });
  });
}

/** Puts an item at a point; the kinds that ride on roads catch onto one that passes there. */
function moveItemTo(i, x, y) {
  const o = IT[i.t];
  if (o.g === 'sign') {
    const q = signHold(x, y), was = i.r ? i.side : 0;
    if (q) {
      // Freshly caught it turns to the driver, on the other side of the road it is mirrored.
      if (!i.r) i.rot = signRot(q.side); else if (was * q.side < 0) i.rot = -i.rot;
      i.r = q.r.id; i.s = q.s; i.side = signSide(q.r, q.s, q.side);
    } else { if (i.r) free(i); i.x = x; i.y = y; }
    return;
  }
  const on = ['trap', 'prize', 'race', 'jump', 'combat'].includes(o.g) && !['note', 'boss', 'spawn', 'portal', 'crusher', ...Object.keys(SPAWN_TINT)].includes(i.t);
  const q = on && nearest(x, y, 4);
  if (q) { if (!i.r) i.rot = 0; i.r = q.r.id; i.s = q.s; i.side = o.one ? 0 : q.side; }
  else { if (i.r) free(i); i.x = x; i.y = y; }
  if (i.t === 'mount' || i.t === 'arena') landOld = true;
}

function move(e) {
  lastPtr.X = e.offsetX;
  lastPtr.Y = e.offsetY;
  if (act && act.soft) {
    if (hyp(e.offsetX - act.X, e.offsetY - act.Y) < 4) return;
    navStart(act.soft, act.X, act.Y);
  }
  if (act && act.nav) { navDrag(e.offsetX, e.offsetY); return; }
  if (act && act.gz) {
    if (!act.gz.typed) dragGizmo(e);
    draw(); return;
  }
  const m = (mouse = ms(e));
  stat(m);
  if (!act) {
    if (D3) {
      const th = hitTriad(e.offsetX, e.offsetY);
      if (th !== GIZMO.triadHover) { GIZMO.triadHover = th; draw(1); }
      if (th) { cv.style.cursor = 'pointer'; return; }
    }
    if (tool === 'sel' && OPS.S.ed) {
      const gh = hitGizmo(e.offsetX, e.offsetY);
      const gId = gh ? gh.id : null;
      if (gId !== GIZMO.hover) { GIZMO.hover = gId; draw(1); }
      if (gh) { cv.style.cursor = 'move'; return; }
      ctrlDown = e.ctrlKey || e.metaKey;
      const h = hitE(m, ctrlDown), same = h && ehov ? sameQ(h, ehov) : h === ehov;
      ehov = h; cv.style.cursor = h ? 'grab' : 'default';
      if (!same || ctrlDown) draw(1);
      return;
    }
    if (PL) { angMove(m, e.shiftKey); draw(); return; }
    if (BST) { BST.live = ballWay(BST.c, m); draw(); return; }
    if (tool === 'sel') {
      const gh = hitGizmo(e.offsetX, e.offsetY);
      const gId = gh ? gh.id : null;
      if (gId !== GIZMO.hover) { GIZMO.hover = gId; draw(1); }
      if (gh) { cv.style.cursor = gh.kind === 'rot' ? 'grab' : gh.kind === 'scale' ? 'nwse-resize' : 'move'; return; }
      const h = hitPt(m);
      const s = h && h.r.id + '.' + h.i, o = hover && hover.r.id + '.' + hover.i;
      hover = h;
      cv.style.cursor = parPick ? 'crosshair' : h || hitItem(m, 'small') || hitItem(m, 'struct') ? 'grab' : 'default';
      if (s === o) return;
    }
    draw(1); return;
  }
  if (act.pen) {
    const R = act.raw;
    if (e.shiftKey) { act.anchor ??= R.length; R.length = act.anchor; R.push([m.x, m.y]); }
    else {
      delete act.anchor;
      const all = e.getCoalescedEvents?.();
      for (const c of all?.length ? all : [e]) { const { x, y } = ms(c), q = R.at(-1); if (hyp(x - q[0], y - q[1]) * view.k > 1.5) R.push([x, y]); }
    }
    act.live = live(act);
  } else if (act.ring) { const R = hyp(m.x - act.c.x, m.y - act.c.y); act.live = R > 12 ? ringRoad(act.c, R) : null; }
  else if (act.ball) act.live = ballWay(act.c, m);
  else if (act.plz) act.live = plaza(act.c, m, e.shiftKey);
  else if (act.pool) {
    if (!act.mv && hyp(e.offsetX - act.X, e.offsetY - act.Y) < 5) return;
    act.mv = 1;
    const R = act.raw, all = e.getCoalescedEvents?.();
    for (const c of all?.length ? all : [e]) { const { x, y } = ms(c), q = R.at(-1); if (hyp(x - q[0], y - q[1]) * viewK() > 1.5) R.push([x, y]); }
    act.live = LIQ.live(act, m, e.shiftKey);
  } else if (act.rocks) { if (hyp(m.x - act.lx, m.y - act.ly) >= O.rockR * 0.6) { act.lx = m.x; act.ly = m.y; scatterRocks(m); } }
  else if (act.sweep) {
    if (!act.mv && hyp(e.offsetX - act.X, e.offsetY - act.Y) >= 4) {
      act.mv = 1;
      if (act.togglePt) addRoadPoint(act.togglePt.r, act.togglePt.i, act.togglePt.k);
    }
    if (act.mv || O.ptSweep) {
      const res = sweepPtsAt(e.offsetX, e.offsetY, act.roadId);
      if (res.roadId) act.roadId = res.roadId;
      if (res.added) panel();
    }
    draw(1); return;
  } else if (act.ptBox) {
    act.ptBox[2] = e.offsetX; act.ptBox[3] = e.offsetY;
    draw(1); return;
  } else if (act.mp) { editMove(e, m); syncEditNumbers(); }
  else if (act.box) { act.box[2] = e.offsetX; act.box[3] = e.offsetY; draw(1); return; }
  else if (act.objs) {
    if (!act.h && hyp(e.offsetX - act.X, e.offsetY - act.Y) < 4) return;
    if (!act.h) { KID = null; act.h = MOV.begin(act.objs); }
    MOV.apply(act.h, { dx: m.x - act.x0, dy: m.y - act.y0 });
    if (act.objs.length === 1 && act.objs[0].it) syncInspectorLiveNumbers(act.objs[0].it);
  } else if (act.rule) act.rule[1] = m;
  else if (act.erase) eraseAt(m);
  else if (act.rtrapBrush) {
    if (hyp(m.x - act.lx, m.y - act.ly) >= O.scatterRadius * 0.65) {
      act.lx = m.x; act.ly = m.y;
      scatterRandomTraps({ count: 2, cx_: m.x, cy_: m.y, radius: O.scatterRadius, minSpacing: 16 });
    }
  } else if (act.spot) act.spot.size = Math.max(4, 2 * hyp(m.x - act.c.x, m.y - act.c.y));
  else if (act.pt) {
    if (!act.mv && hyp(e.offsetX - act.X, e.offsetY - act.Y) < 4) return;
    act.mv = 1; sel = { r: act.r };
    if (act.lift) {
      const q0 = proj(act.x0, act.y0, act.H[act.i]);
      const dz = (act.Y - e.offsetY) / (q0 ? q0[2] : view.k) / Math.max(Math.cos(pit), 0.3), r = act.r;
      r.pts.forEach((p, i) => {
        let d = Math.abs(act.S[i] - act.S[act.i]); if (r.closed) d = Math.min(d, act.L - d);
        p[2] = act.H[i] + (O.whole ? dz : d < O.soft ? dz * (0.5 + 0.5 * Math.cos((Math.PI * d) / O.soft)) : 0);
      });
      dirty(r);
    } else drag(act, m);
  } else if (act.it) {
    act.mv = 1;
    moveItemTo(act.it, m.x + act.ox, m.y + act.oy);
  } else if (act.cor) { act.mv = 1; pullCorner(act, m); }
  else if (act.edge) {
    const q = near(act.r, m.x, m.y), f = act.f, o = f[act.edge];
    if (isFall(f)) { act.to = clamp(q.s - 1, 4, geo(act.r).L - 6); f.a = act.to; f.b = act.to + 2; draw(); return; }
    f[act.edge] = q.s;
    if ((!act.r.closed && f.b - f.a < 4) || (act.r.closed && flen(act.r, f) < 4)) f[act.edge] = o;
  } else if (act.rs) {
    if (act.feat.t === 'fence') fenceMove(act, m);
    const q = follow(act, m), L = geo(act.r).L;
    let d = q.s - act.s0 - act.cur; if (act.r.closed) d = mod(d + L / 2, L) - L / 2;
    act.cur = act.r.closed ? clamp(act.cur + d, -L * 0.95, L * 0.95) : act.cur + d;
    const a = act.s0 + Math.min(0, act.cur), b = act.s0 + Math.max(0, act.cur);
    act.feat.a = act.r.closed ? mod(a, L) : a; act.feat.b = act.r.closed ? mod(b, L) : Math.max(b, a + 0.1);
  } else if (act.put && SPAWN_TINT[act.last?.t]) {
    // Pressed and pulled: that is where the car looks at the start.
    if (hyp(m.x - act.last.x, m.y - act.last.y) > 2) act.last.rot = Math.round(mod((Math.atan2(m.y - act.last.y, m.x - act.last.x) * 180) / Math.PI, 360));
  } else if (act.put) {
    const p = P[tool], D = p.R ? p.R * 0.5 : p.gap;
    if (D && hyp(m.x - act.lx, m.y - act.ly) >= D) {
      act.lx = m.x; act.ly = m.y;
      if (p.R) scatter(m); else for (const g of ghosts(m)) add(g);
    } else if (!D && !IT[tool].R && (P[tool].row || 1) === 1 && act.last) {
      const g = ghosts(m)[0], i = act.last;
      for (const k of ['r', 's', 'side', 'x', 'y']) { if (g[k] === undefined) delete i[k]; else i[k] = g[k]; }
    }
  }
  draw();
}

function up() {
  if (act && act.gz && act.gz.modal) return;
  const a = act; act = null;
  if (!a) return;
  cv.style.cursor = tool === 'sel' ? 'default' : 'crosshair';
  if (a.nav) { navEnd(); return; }
  if (a.copy) { if (a.mv || a.h || a.gz?.mv) toast('ok', t().copyDone, 1600); else { dropCopies(...a.copy); return; } }
  if (a.soft) { if (a.pick) choose(a.pick, { add: true }); panel(); draw(); return; }
  if (a.choose) { chooseUp(a); return; }
  if (a.objs) {
    if (a.h) { KID = null; MOV.end(a.h); }
    else if (a.pick) choose(a.pick);
    panel(); draw(); return;
  }
  if (a.sweep) {
    if (!a.mv && a.togglePt) toggleRoadPoint(a.togglePt.r, a.togglePt.i, a.togglePt.k);
    panel(); draw(); return;
  }
  if (a.ptBox) {
    const [x0, y0, x1, y1] = a.ptBox;
    const x = Math.min(x0, x1), X = Math.max(x0, x1), y = Math.min(y0, y1), Y = Math.max(y0, y1);
    if (X - x <= 4 && Y - y <= 4) {
      if (a.ptHit) toggleRoadPoint(a.ptHit.r, a.ptHit.i, 'c');
      else if (a.pick && a.add) choose(a.pick, { add: true });
      else if (!a.add) clearPointSel(true);
      panel(); draw(); return;
    }
    const found = a.add ? [...activePointSels()] : [];
    const targetRoads = a.roadId && byId(a.roadId) ? [byId(a.roadId)] : vRoads().filter((r) => !isPool(r) && !r.lock);
    for (const r of targetRoads) {
      for (let i = 0; i < r.pts.length; i++) {
        const sp = spotOf({ r: r.id, i, k: 'c' });
        if (sp && sp[0] >= x && sp[0] <= X && sp[1] >= y && sp[1] <= Y) found.push({ r, i, k: 'c' });
      }
    }
    if (found.length) {
      setRoadPoints(found);
      panel(); draw(); return;
    }
    if (a.add && a.pick !== undefined) { chooseUp({ box: a.ptBox, pick: a.pick }); return; }
    if (!a.add) clearPointSel(true);
    panel(); draw(); return;
  }
  if (a.gz && a.gz.pts) {
    if (a.gz.mv) {
      const roadIds = new Set(a.gz.pts.map((p) => p.r.id));
      for (const id of roadIds) { const pr = byId(id); if (pr && isWet(pr)) pr.hz = true; }
      if (a.gz.kind !== 'move' || a.gz.axisKey !== 'z') {
        OPS.S.psel = a.gz.ptRefs.map((q) => ({ ...q }));
        OPS.settle(a.gz.ptMs.map((x) => x.r));
        setRoadPoints(OPS.S.psel.map((q) => ({ r: byId(q.r), i: q.i, k: q.k || 'c' })));
        RTL.allBridges();
      }
      landOld = true;
      commit();
    }
    panel(); draw(); return;
  }
  if (a.gz && a.gz.h) { if (a.gz.mv) { KID = null; MOV.end(a.gz.h); } panel(); draw(); return; }
  if (a.gz) {
    if (a.gz.mv) {
      if (a.gz.it.t === 'mount' || a.gz.it.t === 'arena') landOld = true;
      commit();
    }
    panel(); draw(); return;
  }
  if (a.join) { const q = mouse && joinPt(mouse); if (joinOk(a.join, q)) join(a.join, q); else jA = a.join; draw(); return; }
  if (a.pen) finishPen(a);
  else if (a.ball) {
    // Two clicks or one drag: the first place is the Spawner, the second the Ender.
    if (a.live) { const r = a.live; delete r.tag; r.id = nid(); r.name = t().newBallPrefix + (doc.roads.filter(isBall).length + 1); doc.roads.push(r); sel = { r }; commit(); }
    else { BST = { c: a.c, live: null }; tell('opBallEnd'); }
  }
  else if (a.pool) { if (a.live) LIQ.finish(a.live); else if (!a.mv) LIQ.pour(a.c); landOld = true; panel(); }
  else if (a.mp) editUp(a);
  else if (a.box) boxUp(a.box);
  else if (a.plz) { if (a.live) { const r = a.live; delete r.tag; r.id = nid(); r.name = t().newPlazaPrefix + (doc.roads.length + 1); doc.roads.push(r); sel = { r }; commit(); } }
  else if (a.ring && a.live) { const r = a.live; r.id = nid(); r.name = t().newLoopPrefix + (doc.roads.length + 1); doc.roads.push(r); sel = { r }; commit(); }
  else if (a.pt) {
    if (a.mv) {
      const p = a.r.pts, e = !a.r.closed && (a.i === 0 || a.i === p.length - 1);
      const targetPos = [...p[a.i]];
      if (e && !a.lift) endSnapKeepZ(a.r, a.i > 0);
      resample(a.r);
      let bi = 0, bd = 1e18;
      a.r.pts.forEach((pt_, idx_) => { const dd = hyp(pt_[0] - targetPos[0], pt_[1] - targetPos[1]); if (dd < bd) { bd = dd; bi = idx_; } });
      selectRoadPoint(a.r, bi, 'c');
      commit();
    } else {
      if (!a.keepMulti) selectRoadPoint(a.r, a.i, 'c');
      panel();
    }
  } else if (a.cor) { if (a.mv) commit(); panel(); }
  else if (a.it) { if (a.mv) commit(); panel(); }
  else if (a.edge) {
    if (isFall(a.f)) { a.f.a = a.a0; a.f.b = a.b0; if (a.to != null) RTL.putFall(a.r, a.f, a.to); }
    snapF(a.r, a.f); raise(a.r, a.f, 1); commit();
  }
  else if (a.spot) { if (a.spot.size < 8) a.spot.size = 60; add(a.spot); sel = { it: a.spot }; commit(); }
  else if (a.rs) {
    const r = a.r, L = geo(r).L, f = a.feat, short = Math.abs(a.cur) < 6;
    const tn = tool === 'tun' && short ? RTL.tunFit(r, a.s0) : null;
    if (tn) { [f.a, f.b] = tn; tell('opTunFit', m0(flen(r, f))); }
    else if (short) {
      const d = tool === 'wid' ? 30 : FEAT[tool].d; let x = a.s0 - d / 2;
      if (!r.closed) x = clamp(x, 0, Math.max(0, L - d));
      f.a = r.closed ? mod(x, L) : x; f.b = r.closed ? mod(x + Math.min(d, L * 0.8), L) : Math.min(x + d, L);
    }
    if (tool === 'wid') {
      const g = geo(r), len = flen(r, f), wider = () => r.pts.forEach((p, i) => {
        const s = g.S[i * SUB], u = r.closed ? mod(s - f.a + 15, L) : s - f.a + 15;
        const tt = u < 0 || u > len + 30 ? 0 : ss(Math.min(u, len + 30 - u) / 15);
        p[3] = Math.round((p[3] + (O.wid - p[3]) * tt) * 10) / 10;
      });
      delete r.plz;
      if (r.own) OPS.holdEdges(r, wider); else wider();
      dirty(r); sel = { r };
    } else if (tool === 'fence') {
      for (const [q, x] of a.done) { x.id = nid(); q.feats.push(x); JNT.fenceJoin(q, x); sel = { r: q, f: x }; }
      if (!short || !a.done.length) { f.id = nid(); r.feats.push(f); JNT.fenceJoin(r, f); sel = { r, f }; }
    } else { f.id = nid(); snapF(r, f); r.feats.push(f); raise(r, f, 1); sel = { r, f }; }
    commit();
  } else if (a.put || a.erase || a.rtrapBrush || a.rocks) {
    if (a.last && doc.items.includes(a.last) && !IT[tool]?.R) sel = { it: a.last };
    commit();
  }
  draw();
}

function endSnapKeepZ(r, end) {
  const p = r.pts.at(end ? -1 : 0), z = p[2];
  endSnap(r, end); delete r.j0; delete r.j1; p[2] = z; dirty(r);
}

for (const n of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'dblclick', 'wheel']) cv.addEventListener(n, toView, { capture: true, passive: true });
cv.addEventListener('pointerdown', down);
cv.addEventListener('pointermove', move);
cv.addEventListener('pointerup', up);
cv.addEventListener('pointercancel', up);
cv.addEventListener('mousedown', (e) => { if (e.button === 1) e.preventDefault(); });
cv.addEventListener('auxclick', (e) => e.preventDefault());
cv.addEventListener('contextmenu', (e) => e.preventDefault());
cv.addEventListener('pointerleave', () => { if (!act) { mouse = null; enterView(QV.sel); draw(1); } });
cv.addEventListener('dblclick', (e) => {
  const m = ms(e);
  const h = hitItem(m, 'small');
  if (h && h.it && h.it.t === 'cam_pin') { flyToCamera(h.it); return; }
  // The second click goes one step up: to the parent, or to the whole group.
  const o = tool === 'sel' && !OPS.S.ed && !PL && hitObj(m), p = o && objOf(o).par && anyObj(objOf(o).par);
  if (p) { choose(p); panel(); draw(); }
  else if (o && objOf(o).grp) { choose(o, { whole: true }); panel(); draw(); }
});

cv.addEventListener('wheel', onWheel, { passive: false });

function bounds() {
  let b = [1e9, 1e9, -1e9, -1e9];
  const u = (a, c, d, e) => { b = [Math.min(b[0], a), Math.min(b[1], c), Math.max(b[2], d), Math.max(b[3], e)]; };
  if (doc.size) u(...mapBox());
  for (const r of doc.roads) u(...geo(r).box);
  for (const i of doc.items) {
    const p = pos(i);
    const pad = i.t === 'arena' || i.t === 'mount' ? (i.size || 100) / 2 : (i.w || i.size || 10) / 2;
    u(p.x - pad, p.y - pad, p.x + pad, p.y + pad);
  }
  return b[0] > b[2] ? [-260, -200, 260, 200] : b;
}

/** Shows the whole map at once from the usual angle; the animated version for buttons and keys is fitView(). */
function fit() {
  stopNav();
  if (QV.on) { resetViews(); draw(); return; }
  QV.v = null;
  activeCamId = null; pilotCam = false;
  ortho = 0; orthoAuto = false;
  setPose(framePose(scenePoints(), { y: -Math.PI / 2, p: 0.82, o: 0 }));
  syncViewButtons();
  draw();
}

/** Right end of the status bar: what is on the map and how close the view is. */
function statusInfo() {
  const s = t().sbInfo(doc.roads.length, doc.items.length, doc.size ? sizeText(doc.size) : '', D3 && CAM && !ortho ? t().sbEye(Math.round(CAM.e[2])) : Math.round(view.k * 100) + '%');
  if ($('sb-info').textContent !== s) $('sb-info').textContent = s;
}

function stat(m) {
  if (performance.now() < statHold) return;
  const L = t();
  const q = nearest(m.x, m.y, 0, null, true);
  if (q) { $('stat').textContent = L.statRoadHover(q.r.name, m0(q.s), m1(at(q.r, q.s).z), m0(q.w)); return; }
  const zVal = D3 ? (m.z ?? 0) : groundAt(m.x, m.y);
  $('stat').textContent = L.statCoords(Math.round(m.x * 10) / 10, Math.round(m.y * 10) / 10, Math.round((Number.isFinite(zVal) ? zVal : 0) * 10) / 10);
}

pv.addEventListener('pointermove', (e) => { STR.move(e); if (STR.pulling) { landOld = true; syncPointInspectorLive(); } draw(!STR.pulling); });
pv.addEventListener('pointerdown', (e) => { if (e.button === 0 && !space && proad()?.lock) { tell('opLocked'); return; } if (!STR.down(e)) return; pv.setPointerCapture(e.pointerId); panel(); draw(1); });
const stripUp = () => { STR.up(); panel(); draw(); };
pv.addEventListener('pointerup', stripUp);
pv.addEventListener('pointercancel', stripUp);
pv.addEventListener('pointerleave', () => { STR.leave(); draw(1); });
pv.addEventListener('contextmenu', (e) => e.preventDefault());
pv.addEventListener('wheel', (e) => { e.preventDefault(); STR.wheel(e); draw(1); }, { passive: false });

/* ==== WebGL2 3D Viewport ==== */
const cg = $('gl');
const PERSP = Math.tan(Math.PI / 8);
// `ortho` runs from 0 (perspective) to 1 (orthographic); T3 is the lens that goes with it.
let T3 = PERSP, ortho = 0, orthoAuto = false, BOX = null;
let D3 = false, yaw = -Math.PI / 2, pit = 0.82, tz = 0, gl = null, GLP = null;
let meshOld = true, landOld = true, SE = new Map(), TOPS = [], LAND = null, imul = 1, CAM = null;

const hx = (h, f = 1) => { const n = parseInt(h.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255].map((v) => clamp(Math.round(v * f), 0, 255)); };
const pack = (c) => c[0] + c[1] * 256 + c[2] * 65536;
const mix = (a, b, tt) => a.map((v, i) => Math.round(v + (b[i] - v) * tt));
const K = (h, f) => pack(hx(h, f));
let B = new Float32Array(1 << 20);
let bn = 0;

function tri(a, b, c, k) {
  if (bn + 12 > B.length) { const n = new Float32Array(B.length * 2); n.set(B); B = n; }
  for (const p of [a, b, c]) { B[bn++] = p[0]; B[bn++] = p[1]; B[bn++] = p[2]; B[bn++] = k; }
}
const quad = (a, b, c, d, k) => { tri(a, b, c, k); tri(a, c, d, k); };

/* Only what is on the screen is drawn. While a mesh is built it is divided into pieces, each with the box around it;
   before drawing, the pieces whose box is outside the picture are left out. */
let CH = [], ch0 = 0;
const DRAWN = { all: 0, seen: 0, calls: 0 };
/** Everything put into the buffer since the last call becomes one piece. */
function piece(cam_ = 0) {
  if (bn === ch0) return;
  let x0 = 1e9, y0 = 1e9, z0 = 1e9, x1 = -1e9, y1 = -1e9, z1 = -1e9;
  for (let i = ch0; i < bn; i += 4) { const x = B[i], y = B[i + 1], z = B[i + 2]; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; if (z < z0) z0 = z; if (z > z1) z1 = z; }
  CH.push([ch0 / 4, (bn - ch0) / 4, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (y1 - y0) / 2, (z1 - z0) / 2, cam_]);
  ch0 = bn;
}
const startPieces = () => { CH = []; ch0 = bn = 0; };
/** Runs of vertices to draw: [first, count] for the pieces this camera can see. */
function seenRuns(list, c) {
  const P_ = [[1, 1, 0], [1, -1, 0], [1, 0, 1], [1, 0, -1]].map(([, x, y]) => [0, 1, 2].map((i) => c.f[i] * T3 * (x ? c.a : 1) + c.r[i] * x + c.u[i] * y)), e = c.e, out = [];
  let gap = false;
  for (const q of list) {
    // The camera this view looks through would only be in the way.
    if (q[8] && q[8] === activeCamId) { gap = true; continue; }
    const dx = q[2] - e[0], dy = q[3] - e[1], dz = q[4] - e[2];
    if (DRAWN.off) { out.push([q[0], q[1]]); continue; }
    let on = true;
    for (const p of P_) if (dx * p[0] + dy * p[1] + dz * p[2] + q[5] * Math.abs(p[0]) + q[6] * Math.abs(p[1]) + q[7] * Math.abs(p[2]) < 0) { on = false; break; }
    if (on) { const w = dx * c.f[0] + dy * c.f[1] + dz * c.f[2], h = q[5] * Math.abs(c.f[0]) + q[6] * Math.abs(c.f[1]) + q[7] * Math.abs(c.f[2]); on = w + h > c.n && w - h < c.F; }
    if (!on) continue;
    const l = out.at(-1);
    // Pieces that lie close together in the buffer go in one call.
    if (l && !gap && q[0] - l[0] - l[1] < 240) l[1] = q[0] + q[1] - l[0]; else out.push([q[0], q[1]]);
    gap = false;
  }
  return out;
}

const camBasis = (y, p) => {
  const cp = Math.cos(p), sp = Math.sin(p), cy_ = Math.cos(y), sy_ = Math.sin(y);
  return { r: [-sy_, cy_, 0], u: [-sp * cy_, -sp * sy_, cp], f: [-cp * cy_, -cp * sy_, -sp] };
};
/**
 * The camera for this frame. An orthographic view is a very long lens from very far away,
 * so picking, gizmos and labels need no second code path.
 */
function cam() {
  const flat = Math.min(1 / 30, VH / 2 / view.k / 50000);
  T3 = ortho ? Math.exp(Math.log(PERSP) + (Math.log(flat) - Math.log(PERSP)) * ortho) : PERSP;
  const d = VH / 2 / T3 / view.k, { r, u, f } = camBasis(yaw, pit);
  const e = [view.x - f[0] * d, view.y - f[1] * d, tz - f[2] * d];
  // D: how far the scene is from the eye. Detail, fog and clipping follow it, so they stay calm while the focus jumps.
  let D = VH / 2 / PERSP / view.k, n, F, fog;
  if (ortho) { n = Math.max(d * 0.02, d - 9000, 0.3); F = d + 9000; fog = (D * 10 + 7000) * (d / D); }
  else {
    const b = sceneBox(), out = hyp(...[0, 1, 2].map((a) => Math.max(b.lo[a] - e[a], 0, e[a] - b.hi[a])));
    D = Math.max(1.37 * (e[2] - (LAND ? LAND.base : 0)), out, 15);
    n = Math.max(0.25, Math.min(D, 1.4 * Math.max(e[2] - groundAt(e[0], e[1]), 0) + 2) * 0.01);
    F = fog = D * 10 + 7000;
  }
  return (CAM = { d, r, f, u, e, n, F, fog, D, k: VH / 2 / PERSP / D, a: VW / VH });
}
/** Pixels per meter that level of detail goes by. */
const viewK = () => (D3 && CAM ? CAM.k : view.k);

const dot3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
function proj(x, y, z) {
  const c = CAM, q = [x - c.e[0], y - c.e[1], z - c.e[2]], w = dot3(q, c.f);
  if (w < c.n) return null;
  return [VW / 2 + ((dot3(q, c.r) / w / T3) * VH) / 2, VH / 2 - ((dot3(q, c.u) / w / T3) * VH) / 2, VH / 2 / T3 / w];
}
const ray = (X, Y) => {
  const c = CAM, a = ((X - VW / 2) / (VH / 2)) * T3, b = -((Y - VH / 2) / (VH / 2)) * T3;
  return c.f.map((v, i) => v + c.r[i] * a + c.u[i] * b);
};
function hitTri(o, d, a, b, c) {
  const e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], f = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
  const p = [d[1] * f[2] - d[2] * f[1], d[2] * f[0] - d[0] * f[2], d[0] * f[1] - d[1] * f[0]], D = dot3(e, p);
  if (Math.abs(D) < 1e-9) return 1e9;
  const tt = [o[0] - a[0], o[1] - a[1], o[2] - a[2]], u = dot3(tt, p) / D;
  if (u < 0 || u > 1) return 1e9;
  const q = [tt[1] * e[2] - tt[2] * e[1], tt[2] * e[0] - tt[0] * e[2], tt[0] * e[1] - tt[1] * e[0]], v = dot3(d, q) / D;
  if (v < 0 || u + v > 1) return 1e9;
  const s = dot3(f, q) / D;
  return s > 0 ? s : 1e9;
}
function groundAt(x, y) {
  const l = LAND; if (!l) return -2;
  const z = l.pools?.list.length ? LIQ.bed(l, x, y) : null;
  return z ?? bilinear(l, l.H, x, y);
}
function bilinear(l, H, x, y) {
  const a = clamp((x - l.x) / l.c, 0, l.n - 1.001), b = clamp((y - l.y) / l.c, 0, l.m - 1.001);
  const i = Math.floor(a), j = Math.floor(b), u = a - i, v = b - j, q = j * l.n + i;
  return (H[q] * (1 - u) + H[q + 1] * u) * (1 - v) + (H[q + l.n] * (1 - u) + H[q + l.n + 1] * u) * v;
}
function pick3(X, Y, plane) {
  const c = cam(), o = c.e, d = ray(X, Y);
  const P_ = (tt) => ({ x: o[0] + d[0] * tt, y: o[1] + d[1] * tt, z: o[2] + d[2] * tt, X, Y });
  if (plane != null) { const tt = (plane - o[2]) / d[2]; return tt > 0 && tt < c.F ? P_(tt) : { ...P_(c.d), z: plane }; }
  let T = 1e9;
  for (const q of SE.values()) for (let i = 0; i < q.n - 1; i++) {
    if (q.off[i]) continue;
    T = Math.min(T, hitTri(o, d, q.L[i], q.R[i], q.R[i + 1]), hitTri(o, d, q.L[i], q.R[i + 1], q.L[i + 1]));
  }
  for (const tt of TOPS) T = Math.min(T, hitTri(o, d, ...tt));
  const R_ = ortho ? sceneBox().R + 700 : 0, end = Math.min(T, ortho ? c.d + R_ * 2 : c.F);
  let a = ortho ? Math.max(0, c.d - R_ * 2) : 0;
  for (let tt = a + 1; tt < end; tt += ortho ? Math.max(R_ / 160, 2) : 1.5 + tt * 0.015) {
    const p = P_(tt);
    if (p.z < groundAt(p.x, p.y)) {
      let l = a, h = tt;
      for (let i = 0; i < 14; i++) { const m = (l + h) / 2, q = P_(m); if (q.z < groundAt(q.x, q.y)) h = m; else l = m; }
      T = Math.min(T, h); break;
    }
    a = tt;
  }
  let hit = T < 1e8;
  if (!hit) { const tt = ((LAND ? LAND.base : 0) - o[2]) / d[2]; hit = tt > 0 && tt < c.F; T = hit ? tt : c.d; }
  return { ...P_(T), hit };
}

const ms = (e) => (D3 ? pick3(e.offsetX, e.offsetY, act && act.z) : { x: wx(e.offsetX), y: wy(e.offsetY), X: e.offsetX, Y: e.offsetY });
const sdist = (x, y, z, m) => { if (!D3) return hyp(x - m.x, y - m.y) * view.k; const p = proj(x, y, z()); return p ? hyp(p[0] - m.X, p[1] - m.Y) : 1e9; };

/** How much the two edges are lifted by leaning pieces and pulled corners. */
function lean(r, s, w) {
  let l = 0, q = 0;
  const g = geo(r);
  if (g.own) {
    const u = idx(g, s) / SUB, i = Math.floor(u), n = r.pts.length, k = u - i, a = r.pts[i % n], b = r.pts[r.closed ? (i + 1) % n : Math.min(i + 1, n - 1)];
    l = (a[6] || 0) * (1 - k) + (b[6] || 0) * k; q = (a[9] || 0) * (1 - k) + (b[9] || 0) * k;
  }
  for (const f of r.feats) {
    const k = FEAT[f.t].tilt; if (!k || !has(r, f, s)) continue;
    const n = flen(r, f), u = r.closed ? mod(s - f.a, geo(r).L) : s - f.a;
    const e = ss(Math.min(u, n - u) / Math.min(15, n / 3)) * w * Math.sin((f.h * Math.PI) / 180);
    if (k > 0) q += e; else l += e;
  }
  return [l, q];
}
function surf(r, s, side) { const p = at(r, s), [l, q] = lean(r, p.s, p.w), tt = clamp(side / p.w + 0.5, 0, 1); return p.z + l * tt + q * (1 - tt); }
function baseItemZ(i) {
  if (i.t === 'arena') return i.h ?? 0;
  if (i.r && byId(i.r)) return surf(byId(i.r), i.s, i.side);
  const az = arenaZAt(i.x, i.y, i);
  if (az !== null && i.t !== 'mount') return az + 0.15;
  return groundAt(i.x, i.y) - (i.gnd && LAND?.up ? bilinear(LAND, LAND.up, i.x, i.y) : 0);
}
function itemZ(i) {
  if (i.t === 'arena') return i.h ?? 0;
  return baseItemZ(i) + (i.zOff || 0);
}

function sect(r) {
  const g = geo(r), n = g.N, L = [], R = [], off = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const [p, q] = r.feats.length || g.own ? lean(r, g.S[i], g.W[i]) : [0, 0];
    L.push([g.LX[i], g.LY[i], g.Z[i] + p]);
    R.push([g.RX[i], g.RY[i], g.Z[i] + q]);
    if (i < n - 1 && r.feats.some((f) => f.t === 'gap' && has(r, f, (g.S[i] + g.S[i + 1]) / 2))) off[i] = 1;
  }
  return { L, R, off, n };
}

function makeLand() {
  if (LAND && (act?.pt || act?.it || act?.gz || act?.mp || act?.objs || STR.pulling)) { landOld = true; return; }
  const b = bounds();
  const x = b[0] - 180, y = b[1] - 180, w = b[2] - b[0] + 360, h = b[3] - b[1] + 360;
  const c = Math.max(8, Math.max(w, h) / 92), n = Math.ceil(w / c) + 1, m = Math.ceil(h / c) + 1;
  const H = new Float32Array(n * m);
  let base = 1e9;
  const src = [];
  for (const r of doc.roads) {
    if (isPool(r) || r.air || isBall(r)) continue; // a pool lies in the ground, and under what hangs in the air the ground stays as it is
    const g = geo(r), st_ = Math.max(1, Math.ceil(r.pts.length / 90));
    r.pts.forEach((p, i) => {
      base = Math.min(base, p[2]);
      if (i % st_ || r.kind === 'wood' || r.kind === 'metal') return;
      const s = g.S[i * SUB];
      if (r.feats.some((f) => /^(br|gap|tun)/.test(f.t) && has(r, f, s))) return;
      src.push(p);
    });
  }
  for (const it of doc.items) if (it.t === 'arena' && (it.h || 0) <= 4) base = Math.min(base, (it.h || 0) - 1);
  base = base > 1e8 ? -1.5 : base - 2;

  for (let j = 0; j < m; j++) {
    const Y = y + j * c;
    for (let i = 0; i < n; i++) {
      const X = x + i * c;
      let a = 0, q = 0, d = 1e12;
      for (let si = 0; si < src.length; si++) {
        const p = src[si], dx = p[0] - X, dy = p[1] - Y, e = dx * dx + dy * dy;
        const v = 1 / ((e + 60) * (e + 60));
        a += v * p[2]; q += v; if (e < d) d = e;
      }
      let z = base;
      if (q) z = a / q - 1.2 + (base - a / q + 1.2) * ss((Math.sqrt(d) - 35) / 280);
      H[j * n + i] = z;
    }
  }
  const near_ = (X, Y, R, f) => {
    const R2 = R * R;
    const j0 = Math.max(0, Math.floor((Y - R - y) / c)), j1 = Math.min(m - 1, Math.ceil((Y + R - y) / c));
    const i0 = Math.max(0, Math.floor((X - R - x) / c)), i1 = Math.min(n - 1, Math.ceil((X + R - x) / c));
    for (let j = j0; j <= j1; j++) {
      const dy = y + j * c - Y, dy2 = dy * dy;
      for (let i = i0; i <= i1; i++) {
        const dx = x + i * c - X, d2 = dx * dx + dy2;
        if (d2 <= R2) f(j * n + i, Math.sqrt(d2));
      }
    }
  };

  for (const o of doc.items) {
    if (IT[o.t].g === 'ground') {
      near_(o.x, o.y, o.size / 2, (q, d) => { H[q] += (o.t === 'ghump' ? 1 : -1) * o.h * ss((1 - d / (o.size / 2)) / 0.8); });
    } else if (o.t === 'mount') {
      near_(o.x, o.y, (o.size || 120) * 0.72, (q, d) => {
        const tt = 1 - d / ((o.size || 120) * 0.72);
        H[q] += (o.h || 80) * 0.28 * ss(tt);
      });
    }
  }

  // Around a waterfall the ground follows the step: high above it, low at its foot.
  const steps = doc.roads.filter(isWet).flatMap((r) => r.feats.filter(isFall).map((f) => ({ r, f, p: at(r, f.a), q: at(r, f.b) })));
  for (const { p, q } of steps) {
    const rad = clamp(p.w * 2.2, 35, 90), ca = Math.cos(p.a), sa = Math.sin(p.a);
    near_(p.x, p.y, rad, (k, d) => {
      const e = (x + (k % n) * c - p.x) * ca + (y + Math.floor(k / n) * c - p.y) * sa, z = p.z + (q.z - p.z) * clamp(e / c + 0.4, 0, 1) - 0.8;
      H[k] += (z - H[k]) * ss(clamp((1 - d / rad) * 1.8, 0, 1));
    });
  }
  // What the mountains stand on, before roads are cut into it.
  LAND = { x, y, c, n, m, H, base };
  MB = new Map(doc.items.filter((i) => i.t === 'mount').map((i) => [i.id, { x: i.x, y: i.y, z: groundAt(i.x, i.y) - 6 }]));

  // Lifted objects that take the ground along: it comes up under them and slopes away around them.
  const up = doc.items.some((i) => i.gnd && i.zOff && !i.r) ? new Float32Array(n * m) : null, H0 = up && H.slice();
  if (up) {
    for (const i of doc.items) {
      if (!i.gnd || !i.zOff || i.r) continue;
      const rad = (i.w ? hyp(i.w, i.d || i.w) : i.size || 10) / 2 + c, out = Math.max(Math.abs(i.zOff) * 1.6, 2 * c);
      near_(i.x, i.y, rad + out, (q, d) => { const v = i.zOff * ss(1 - (d - rad) / out); if (Math.abs(v) > Math.abs(up[q])) up[q] = v; });
    }
    for (let q = 0; q < up.length; q++) H[q] += up[q];
  }

  for (const r of doc.roads) {
    if (isPool(r) || isBall(r)) continue;
    const g = geo(r), falls_ = steps.filter((q) => q.r === r);
    for (let i = 0; i < g.N; i += 2) {
      let e = 0, lo = r.kind === 'river' ? lowOf(r) + (r.deep ?? 2) : 1.2;
      for (const f of r.feats) if (has(r, f, g.S[i])) { if (f.t === 'verge') e = Math.max(e, f.w); if (/^(br|gap)/.test(f.t)) lo = 5; if (f.t === 'tun') lo = -99; }
      if (r.kind === 'wood' || r.kind === 'metal') lo = Math.max(lo, 5);
      near_(g.X[i], g.Y[i], g.W[i] / 2 + e + c * 1.35, (q) => {
        // The low water below a fall does not eat into the bank above it.
        // In the bed itself it does, one cell deep: otherwise the slope of the ground would stand in front of the falling water.
        if (falls_.some(({ f, p }) => {
          if (g.S[i] < f.b - 1 || g.S[i] >= f.b + 40) return false;
          const dx = x + (q % n) * c - p.x, dy = y + Math.floor(q / n) * c - p.y, ca = Math.cos(p.a), sa = Math.sin(p.a);
          return dx * ca + dy * sa < (Math.abs(dy * ca - dx * sa) < p.w / 2 + c * 0.75 ? -c * 1.1 : 0);
        })) return;
        H[q] = Math.min(H[q], g.Z[i] - lo);
      });
    }
    if (r.fill) {
      const z = Math.min(...r.pts.map((p) => p[2])) - 1.2;
      for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) if (inside(r, x + i * c, y + j * c)) H[j * n + i] = Math.min(H[j * n + i], z);
    }
  }
  for (const ar of doc.items) {
    if (ar.t !== 'arena') continue;
    const poly = arenaPoly(ar);
    const zLim = (ar.h || 0) - 0.8;
    const rad = (ar.size || 180) * 0.65;
    near_(ar.x, ar.y, rad, (q) => {
      const j = Math.floor(q / n), i = q % n;
      if (ptInPoly(poly, x + i * c, y + j * c)) H[q] = Math.min(H[q], zLim);
    });
  }

  // How much of the height came from those objects: they themselves are measured from the ground without it.
  if (up) for (let q = 0; q < up.length; q++) up[q] = H[q] - Math.min(H0[q], H[q] - Math.min(up[q], 0));
  LAND = { x, y, c, n, m, H, H1: H, base, up };
  landOld = false;
  landMesh();
}
/** The mesh of the ground, with holes for the pools. */
function landMesh() {
  const { x, y, c, n, m, base } = LAND, H = LIQ.dig(LAND);
  let top = base + 1; for (const v of LAND.H1) top = Math.max(top, v);
  startPieces();
  const [lowC, midC, hiC] = BIOME_PALETTE[doc.biome || 'temperate'] || BIOME_PALETTE.temperate;
  const col = (z) => { const tt = clamp((z - base) / Math.max(top - base, 25), 0, 1); return pack(tt < 0.5 ? mix(lowC, midC, tt * 2) : mix(midC, hiC, tt * 2 - 1)); };
  for (let J = 0; J < m - 1; J += 8) for (let I = 0; I < n - 1; I += 8, piece()) for (let j = J; j < Math.min(J + 8, m - 1); j++) {
    for (let i = I; i < Math.min(I + 8, n - 1); i++) {
      const P_ = (a, d) => [x + (i + a) * c, y + (j + d) * c, H[(j + d) * n + i + a]];
      const a = P_(0, 0), d = P_(1, 0), e = P_(1, 1), f = P_(0, 1);
      quad(a, d, e, f, col((a[2] + e[2]) / 2));
    }
  }
  if (LAND.pools.list.length) LIQ.slopes(LAND, col, piece);
  LAND.pieces = CH;
  LAST_LAND_BUF = B.slice(0, bn);
  LAST_LAND_COUNT = bn / 4;
  if (gl && GLP) {
    gl.bindBuffer(gl.ARRAY_BUFFER, GLP.land);
    gl.bufferData(gl.ARRAY_BUFFER, B.subarray(0, bn), gl.STATIC_DRAW);
    GLP.ln = bn / 4;
  }
}

/** Where the foot of a mountain stands. */
let MB = new Map();
const mountBase = (i) => { const q = MB.get(i.id); return q && q.x === i.x && q.y === i.y ? q.z : groundAt(i.x, i.y) - 6; };
/** The faces of a mountain, the same for drawing and for finding tunnels: [corner, corner, corner, which], 0–1 rock, 2 top. */
const mountSeed = (i) => i.seed ?? i.id * 17 + Math.round(i.x);
function mountFaces(i) {
  const rad = (i.size || 120) / 2, h = i.h || 80, seed = mountSeed(i), n = 9, z = mountBase(i), A = [], C_ = [], out = [];
  for (let j = 0; j < n; j++) {
    const a = (j / n) * TAU, u = 0.8 + (((seed + j * 13) % 7) / 7) * 0.35, v = 0.34 + (((seed + j * 19) % 5) / 5) * 0.16;
    A.push([i.x + Math.cos(a) * rad * u, i.y + Math.sin(a) * rad * u, z]);
    C_.push([i.x + Math.cos(a + 0.18) * rad * v, i.y + Math.sin(a + 0.18) * rad * v, z + h * 0.64]);
  }
  const peak = [i.x + ((seed % 5) - 2) * 2.5, i.y + (((seed * 3) % 5) - 2) * 2.5, z + h];
  for (let j = 0; j < n; j++) {
    const k = (j + 1) % n;
    out.push([A[j], A[k], C_[k], j % 2 ? 0 : 1], [A[j], C_[k], C_[j], j % 2 ? 0 : 1], [C_[j], C_[k], peak, 2]);
  }
  return out;
}
let ROCK = null;
const rockKey = () => doc.items.filter((i) => i.t === 'mount').map((i) => [i.id, i.x, i.y, i.size, i.h].join()).join(';');
/** How far the rock of the mountains (or of one of them) stands above height z at a place; far below zero where there is none. */
function rockAbove(x, y, z, it) {
  if (!LAND || landOld) makeLand();
  const key = rockKey();
  if (!ROCK || ROCK.land !== LAND || ROCK.key !== key) ROCK = { land: LAND, key, l: doc.items.filter((i) => i.t === 'mount').map((i) => ({ i, f: mountFaces(i) })) };
  let top = -1e9;
  for (const { i, f } of ROCK.l) {
    if ((it && i !== it) || hyp(x - i.x, y - i.y) > (i.size || 120) * 0.6 + 4) continue;
    for (const [a, b, c] of f) {
      const D = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
      if (Math.abs(D) < 1e-9) continue;
      const u = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / D, v = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / D;
      if (u >= -1e-6 && v >= -1e-6 && u + v <= 1 + 1e-6) top = Math.max(top, u * a[2] + v * b[2] + (1 - u - v) * c[2]);
    }
  }
  return top - z;
}
/** Roads that run through a mountain in a tunnel; there the mountain gets a hole. */
function tunnelTest(i) {
  const l = [];
  for (const r of doc.roads) for (const f of r.feats) if (f.t === 'tun') {
    const b = geo(r).box, R = (i.size || 120) * 0.6;
    if (b[0] < i.x + R && b[2] > i.x - R && b[1] < i.y + R && b[3] > i.y - R) l.push([r, f]);
  }
  if (!l.length) return null;
  return (x, y, z) => l.some(([r, f]) => { const q = near(r, x, y, 40); return q && q.d < q.w / 2 + 2.6 && has(r, f, q.s) && (() => { const g = z - at(r, q.s).z; return g > -4 && g < (q.w / 2 + 2.4) * 0.8 * Math.sqrt(Math.max(0, 1 - (q.d / (q.w / 2 + 2.6)) ** 2)) + 0.4; })(); });
}
function tunnelNear(i) {
  const l = doc.roads.filter((r) => r.feats.some((f) => f.t === 'tun'));
  return (x, y, z, e) => l.some((r) => { const q = near(r, x, y, 60 + e); return q && q.d < q.w / 2 + 4 + e && Math.abs(at(r, q.s).z - z) < q.w * 0.5 + 6 + e; });
}
/** A face with holes: cut into small ones, and those inside a tunnel are left out. */
function holed(a, b, c, k, inside_, deep = 0) {
  const e = Math.max(hyp(a[0] - b[0], a[1] - b[1], a[2] - b[2]), hyp(b[0] - c[0], b[1] - c[1], b[2] - c[2]), hyp(c[0] - a[0], c[1] - a[1], c[2] - a[2]));
  const m = [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, (a[2] + b[2] + c[2]) / 3];
  if (e < 3.2 || deep > 6) { if (!inside_(...m)) tri(a, b, c, k); return; }
  const h = (p, q) => [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2], x = h(a, b), y = h(b, c), z = h(c, a);
  // Far from every tunnel the face stays whole.
  if (![a, b, c, m, x, y, z].some((p) => inside_.near(p[0], p[1], p[2], e))) { tri(a, b, c, k); return; }
  for (const q of [[a, x, z], [x, b, y], [z, y, c], [x, y, z]]) holed(...q, k, inside_, deep + 1);
}

let LAST_LAND_BUF = null, LAST_LAND_COUNT = 0, LAST_BODY_BUF = null, LAST_BODY_COUNT = 0;

const fr = (x, y, z, a, s = 1) => {
  const c = Math.cos(a) * s, n = Math.sin(a) * s;
  return (u, v, w) => [x + u * c - v * n, y + u * n + v * c, z + w * s];
};
function box3(F, a, b, c, d, e, f, k, k2) {
  const p = [F(a, c, e), F(b, c, e), F(b, d, e), F(a, d, e), F(a, c, f), F(b, c, f), F(b, d, f), F(a, d, f)];
  quad(p[4], p[5], p[6], p[7], k2 ?? k);
  quad(p[0], p[1], p[2], p[3], k);
  for (let i = 0; i < 4; i++) { const j = (i + 1) % 4; quad(p[i], p[j], p[j + 4], p[i + 4], k); }
}
function cone3(F, x, y, z0, z1, r0, r1, n, k, dx = 0, dy = 0) {
  for (let i = 0; i < n; i++) {
    const a = (i / n) * TAU, b = ((i + 1) / n) * TAU;
    const p = (q, r, z, o) => F(x + Math.cos(q) * r + o * dx, y + Math.sin(q) * r + o * dy, z);
    const A = p(a, r0, z0, 0), C = p(b, r0, z0, 0), D = p(b, r1, z1, 1), E = p(a, r1, z1, 1);
    if (r1) { quad(A, C, D, E, k); tri(E, D, F(x + dx, y + dy, z1), k); }
    else tri(A, C, E, k);
  }
}
function ball3(F, x, y, z, r, k, spike) {
  const n = 8, m = 5;
  const p = (i, j) => { const a = (i / n) * TAU, b = (j / m) * Math.PI; return F(x + Math.cos(a) * Math.sin(b) * r, y + Math.sin(a) * Math.sin(b) * r, z + Math.cos(b) * r); };
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) quad(p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1), k);
  if (spike) {
    for (let i = 0; i < n; i++) for (let j = 1; j < m; j++) {
      const a = ((i + 0.5) / n) * TAU, b = (j / m) * Math.PI;
      const u = [Math.cos(a) * Math.sin(b), Math.sin(a) * Math.sin(b), Math.cos(b)];
      const q = (d, s, tt) => F(x + u[0] * r * d - Math.sin(a) * s, y + u[1] * r * d + Math.cos(a) * s, z + u[2] * r * d + tt);
      tri(q(0.9, -r * 0.14, 0), q(0.9, r * 0.14, 0), q(1.45, 0, 0), spike);
      tri(q(0.9, 0, -r * 0.14), q(0.9, 0, r * 0.14), q(1.45, 0, 0), spike);
    }
  }
}
function disc3(F, z, r, tt, teeth, k, k2) {
  const pt = (i, x) => { const a = (i / (teeth * 2)) * TAU, q = i % 2 ? r * 0.8 : r; return F(x, Math.cos(a) * q, z + Math.sin(a) * q); };
  for (let i = 0; i < teeth * 2; i++) {
    for (const x of [-tt, tt]) tri(F(x, 0, z), pt(i, x), pt(i + 1, x), k);
    quad(pt(i, -tt), pt(i + 1, -tt), pt(i + 1, tt), pt(i, tt), k2);
  }
  const c = (i, x) => { const a = (i / 12) * TAU; return F(x, Math.cos(a) * r * 0.25, z + Math.sin(a) * r * 0.25); };
  for (let i = 0; i < 12; i++) for (const x of [-tt * 1.6, tt * 1.6]) {
    tri(F(x, 0, z), c(i, x), c(i + 1, x), K('#d5382b'));
    quad(c(i, x), c(i + 1, x), c(i + 1, 0), c(i, 0), K('#8a2119'));
  }
}

function thing(i) {
  const o = IT[i.t];
  if (i.t === 'note' || o.g === 'ground') return;
  if (i.t === 'easter' && i.hidden && !O.secrets) return;

  const p = pos(i);
  const r = i.r && byId(i.r);
  const z = itemZ(i);
  const s = ['prize', 'trap', 'combat', 'secret', 'sign'].includes(o.g) && !['crusher', 'secretwall'].includes(i.t) ? imul : 1;
  const S = i.size;

  // ── ARENA SLAB + PERIMETER WALLS ──
  if (i.t === 'arena') {
    const poly = arenaPoly(i);
    const zTop = i.h ?? 0;
    const zBot = Math.min(zTop - 6, groundAt(i.x, i.y) - 3);
    const deckC = hx(ARENA_MAT_COLOR[i.mat] || '#5c626b');
    const deckK = pack(deckC);
    const wallK = pack(deckC.map((v) => Math.round(v * 0.72)));
    const rimK = K('#cbd5e1');
    const trimK = K('#d4ff3a');
    const topPts = poly.map((pt) => [pt[0], pt[1], zTop]);
    for (const tr of ears(topPts)) { tri(...tr, deckK); TOPS.push(tr); }

    const wallH = i.wallH || 0;
    for (let idx_ = 0; idx_ < poly.length; idx_++) {
      const a = poly[idx_], b = poly[(idx_ + 1) % poly.length];
      quad([a[0], a[1], zTop], [b[0], b[1], zTop], [b[0], b[1], zBot], [a[0], a[1], zBot], wallK);
      if (wallH > 0.5) {
        const dx = b[0] - a[0], dy = b[1] - a[1], len = hyp(dx, dy) || 1;
        const nx = (dy / len) * 2.2, ny = (-dx / len) * 2.2;
        const zW = zTop + wallH;
        const p0 = [a[0], a[1], zTop], p1 = [b[0], b[1], zTop];
        const q0 = [a[0] + nx, a[1] + ny, zTop], q1 = [b[0] + nx, b[1] + ny, zTop];
        const p0u = [a[0], a[1], zW], p1u = [b[0], b[1], zW];
        const q0u = [a[0] + nx, a[1] + ny, zW], q1u = [b[0] + nx, b[1] + ny, zW];
        quad(p0, p1, p1u, p0u, wallK);
        quad(q1, q0, q0u, q1u, wallK);
        quad(p0u, p1u, q1u, q0u, idx_ % 2 === 0 ? rimK : K('#8a94a0'));
        // Acid-lime top rail strip along inner crest
        quad([a[0], a[1], zW + 0.15], [b[0], b[1], zW + 0.15], [b[0] + nx * 0.28, b[1] + ny * 0.28, zW + 0.15], [a[0] + nx * 0.28, a[1] + ny * 0.28, zW + 0.15], trimK);
      }
    }
    return;
  }

  // ── 3D FACETED MOUNTAIN PEAK ──
  if (i.t === 'mount') {
    const rad = (S || 120) / 2, h = i.h || 80, seed = mountSeed(i), baseZ = mountBase(i);
    const rockLo = K('#5b646d'), cols = [rockLo, K('#78838e'), h >= 42 ? K('#e6eef5') : K('#78838e')], hole = tunnelTest(i);
    if (hole) hole.near = tunnelNear(i);
    for (const [a, b, c, w] of mountFaces(i)) { if (hole) holed(a, b, c, cols[w], hole); else tri(a, b, c, cols[w]); }
    // Secondary shoulder peak for silhouette richness
    const shA = (seed % 6) * 1.05;
    const sx_ = i.x + Math.cos(shA) * rad * 0.42;
    const sy_ = i.y + Math.sin(shA) * rad * 0.42;
    cone3(fr(sx_, sy_, baseZ, 0), 0, 0, 0, h * 0.62, rad * 0.48, 0, 6, rockLo);
    return;
  }

  // ── ROCK / BOULDER ──
  if (i.t === 'rock') {
    const rad = (S || 22) / 2;
    rock3(i, fr(p.x, p.y, z - Math.min(1.5, (i.h || rad) * 0.12), p.a), rad, i.h || rad * 1.1, { cone3, quad, K });
    return;
  }

  // ── MULTI-STORY BUILDING / SKYSCRAPER ──
  if (i.t === 'bldg') {
    const F = fr(p.x, p.y, z - 2, p.a);
    const hw = (i.w || S) / 2, hd = (i.d || S * 0.88) / 2, h = i.h || 46;
    box3(F, -hw, hw, -hd, hd, 0, h, K('#35404f'), K('#4b5768'));
    // Rooftop parapet & mechanical penthouse
    box3(F, -hw * 0.92, hw * 0.92, -hd * 0.92, hd * 0.92, h, h + 1.8, K('#586578'), K('#2b3340'));
    box3(F, -hw * 0.35, hw * 0.35, -hd * 0.35, hd * 0.35, h + 1.8, h + 5.5, K('#667488'), K('#8392a6'));
    // Lit horizontal window bands
    const floors = Math.max(2, Math.min(10, Math.floor(h / 7)));
    const winK = i.destructible ? K('#ffd84d') : K('#7dd3fc');
    for (let fl = 1; fl < floors; fl++) {
      const zw = fl * (h / floors);
      box3(F, -hw * 1.01, hw * 1.01, -hd * 0.84, hd * 0.84, zw - 0.8, zw + 0.9, winK);
      box3(F, -hw * 0.84, hw * 0.84, -hd * 1.01, hd * 1.01, zw - 0.8, zw + 0.9, winK);
    }
    if (i.destructible) {
      box3(F, -hw * 1.03, hw * 1.03, -hd * 1.03, hd * 1.03, 0, 2.2, K('#f5c451'));
    }
    return;
  }

  // ── BUNKER / FORTIFICATION ──
  if (i.t === 'bunker') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || S) / 2, hd = (i.d || S * 0.6) / 2, h = i.h || 8;
    box3(F, -hw, hw, -hd, hd, 0, h * 0.72, K('#5c646e'), K('#747e8a'));
    box3(F, -hw * 0.82, hw * 0.82, -hd * 0.78, hd * 0.78, h * 0.72, h, K('#6f7985'), K('#8c96a3'));
    box3(F, -hw * 0.55, hw * 0.55, -hd * 1.02, hd * 1.02, h * 0.42, h * 0.6, K('#15181c'));
    return;
  }

  // ── PERIMETER WALL / CRACKED SECRET WALL ──
  if (i.t === 'wall' || i.t === 'secretwall') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || S) / 2, hd = (i.d || 3.5) / 2, h = i.h || 10;
    const isSec = i.t === 'secretwall';
    box3(F, -hw, hw, -hd, hd, 0, h, K(isSec ? '#685f74' : '#737f8e'), K(isSec ? '#887c99' : '#9aa6b5'));
    if (isSec) {
      // Glowing golden fissure seams
      box3(F, -hw * 0.14, hw * 0.14, -hd * 1.06, hd * 1.06, h * 0.15, h * 0.92, K('#ffd84d'));
      box3(F, -hw * 0.45, hw * 0.4, -hd * 1.06, hd * 1.06, h * 0.48, h * 0.6, K('#ffd84d'));
    } else if (i.destructible) {
      box3(F, -hw, hw, -hd * 1.04, hd * 1.04, h - 1.4, h, K('#f5c451'));
    }
    return;
  }

  // ── PINE TREE ──
  if (i.t === 'pine') {
    const F = fr(p.x, p.y, z - 0.5, p.a);
    const rad = S * 0.46;
    cone3(F, 0, 0, 0, S * 0.45, rad * 0.22, rad * 0.16, 6, K('#6e4826'));
    cone3(F, 0, 0, S * 0.35, S * 1.1, rad, 0, 7, K('#2d6b43'));
    cone3(F, 0, 0, S * 0.75, S * 1.55, rad * 0.78, 0, 7, K('#3a8a56'));
    cone3(F, 0, 0, S * 1.12, S * 1.9, rad * 0.52, 0, 7, K('#47b36b'));
    return;
  }

  // ── 3D WATERFALL (CLIFF + CASCADING SHEET + FOAM PLUNGE POOL) ──
  if (i.t === 'waterfall') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || S || 22) / 2, h = i.h || 24;
    // Rocky cliff backing
    box3(F, -hw * 1.28, hw * 1.28, -9, -1.5, 0, h + 2.5, K('#4e5964'), K('#64748b'));
    // Upper river lip
    box3(F, -hw * 0.92, hw * 0.92, -9.2, 0.8, h - 0.8, h + 1.2, K('#1d8cd8'), K('#38bdf8'));
    // Vertical cascading water curtain + bright foam ribbons
    box3(F, -hw * 0.88, hw * 0.88, -0.8, 1.4, 0.4, h + 0.6, K('#22b8ff'), K('#7dd3fc'));
    for (let k = -0.6; k <= 0.61; k += 0.4) {
      box3(F, hw * k - 0.8, hw * k + 0.8, 1.2, 1.9, 0.8, h + 0.2, K('#e0f2fe'));
    }
    // Plunge pool & foam ring at base
    cone3(F, 0, hw * 0.45 + 4, 0, 0.7, hw * 1.15, hw * 1.05, 16, K('#0ea5e9'));
    cone3(F, 0, 3.2, 0.7, 1.6, hw * 0.85, hw * 0.6, 12, K('#e0f2fe'));
    return;
  }

  // ── 3D ROCKY CAVE (VAULTED CAVERN + DARK MOUTH + STALACTITES) ──
  if (i.t === 'cave') {
    const F = fr(p.x, p.y, z - 1.5, p.a);
    const hw = (i.w || S || 28) / 2, hd = (i.d || 24) / 2, h = i.h || 18;
    // Sculpted jagged rocky mound
    cone3(F, -hw * 0.12, 0, 0, h * 0.92, Math.max(hw, hd) * 1.05, Math.max(hw, hd) * 0.52, 8, K('#525c68'));
    cone3(F, -hw * 0.15, 0, h * 0.92, h * 1.2, Math.max(hw, hd) * 0.52, 0, 8, K('#6c7886'));
    // Side rock buttresses framing cavern entrance (+X)
    box3(F, 0, hw * 0.82, -hd * 0.82, -hd * 0.36, 0, h * 0.78, K('#47515c'), K('#64707d'));
    box3(F, 0, hw * 0.82, hd * 0.36, hd * 0.82, 0, h * 0.78, K('#47515c'), K('#64707d'));
    // Rock brow arch overhang
    box3(F, -hw * 0.1, hw * 0.88, -hd * 0.72, hd * 0.72, h * 0.62, h * 0.92, K('#5b6673'), K('#758392'));
    // Deep pitch-black cavern recess
    box3(F, -hw * 0.2, hw * 0.68, -hd * 0.38, hd * 0.38, 0.2, h * 0.64, K('#090b0f'));
    // Hanging stalactites along mouth lip
    for (let j = -1; j <= 1; j++) {
      cone3(F, hw * 0.72, j * hd * 0.22, h * 0.64, h * 0.42, 1.3, 0, 5, K('#8a96a3'));
    }
    return;
  }

  // ── 3D MINE SHAFT (TIMBER BEAMS + LANTERN + RAIL STUB + ORE) ──
  if (i.t === 'mineshaft') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || S || 18) / 2, hd = (i.d || 18) / 2, h = i.h || 12;
    // Rocky hill backing
    cone3(F, -hw * 0.45, 0, 0, h * 1.15, Math.max(hw, hd) * 0.95, hw * 0.35, 7, K('#585552'));
    // Dark tunnel interior
    box3(F, -hw * 0.4, hw * 0.55, -hd * 0.42, hd * 0.42, 0.2, h * 0.82, K('#08090c'));
    // Heavy oak timber portal posts & top lintel beam
    box3(F, hw * 0.45, hw * 0.75, -hd * 0.54, -hd * 0.36, 0, h * 0.95, K('#8f5a2b'), K('#b27a43'));
    box3(F, hw * 0.45, hw * 0.75, hd * 0.36, hd * 0.54, 0, h * 0.95, K('#8f5a2b'), K('#b27a43'));
    box3(F, hw * 0.4, hw * 0.82, -hd * 0.64, hd * 0.64, h * 0.84, h * 1.04, K('#9e6632'), K('#c4894d'));
    // Glowing yellow hanging lantern under lintel
    box3(F, hw * 0.66, hw * 0.76, -0.7, 0.7, h * 0.62, h * 0.84, K('#ffd84d'), K('#fff7b8'));
    // Mini railway tracks leading out
    for (const ry of [-hd * 0.2, hd * 0.2]) {
      box3(F, hw * 0.1, hw * 1.45, ry - 0.35, ry + 0.35, 0.1, 0.6, K('#cbd5e1'));
    }
    // Ore boulder pile beside shaft
    cone3(F, hw * 0.8, hd * 0.72, 0, 3.2, 3.4, 0, 6, K('#3f444d'));
    return;
  }

  // ── 3D MULTI-CAR TRAIN (ARMORED LOCOMOTIVE + WAGONS) ──
  if (i.t === 'train') {
    const F = fr(p.x, p.y, z, p.a);
    const cars = clamp(Math.round(i.cars || 3), 1, 6);
    const carL = 16, carW = 6.2, carH = 6.4, gap = 2.6;
    for (let ci = 0; ci < cars; ci++) {
      const cx_ = -ci * (carL + gap);
      const isLoco = ci === 0;
      // Chassis bogie
      box3(F, cx_ - carL / 2, cx_ + carL / 2, -carW * 0.46, carW * 0.46, 0.5, 1.8, K('#1e2228'), K('#333942'));
      if (isLoco) {
        // Armored locomotive body + raised rear cab + smokestack + yellow headlight + cowcatcher
        box3(F, cx_ - carL * 0.48, cx_ + carL * 0.48, -carW * 0.44, carW * 0.44, 1.8, carH * 0.85, K('#c93d32'), K('#e05246'));
        box3(F, cx_ - carL * 0.46, cx_ - carL * 0.04, -carW * 0.48, carW * 0.48, carH * 0.72, carH * 1.18, K('#a83028'), K('#d9483b'));
        box3(F, cx_ - carL * 0.03, cx_ + carL * 0.02, -carW * 0.36, carW * 0.36, carH * 0.84, carH * 1.08, K('#38bdf8'));
        cone3(F, cx_ + carL * 0.24, 0, carH * 0.85, carH * 1.32, 0.9, 1.2, 8, K('#2d3138'));
        box3(F, cx_ + carL * 0.48, cx_ + carL * 0.54, -1.2, 1.2, carH * 0.5, carH * 0.74, K('#ffd84d'), K('#fff7b8'));
        // Sloped front steel cowcatcher
        quad(F(cx_ + carL * 0.48, -carW * 0.44, 2.2), F(cx_ + carL * 0.48, carW * 0.44, 2.2), F(cx_ + carL * 0.66, carW * 0.36, 0.5), F(cx_ + carL * 0.66, -carW * 0.36, 0.5), K('#64748b'));
      } else {
        // Cargo / armored freight wagon
        const c1 = ci % 2 ? '#475569' : '#64748b';
        const c2 = ci % 2 ? '#64748b' : '#7c8b9e';
        box3(F, cx_ - carL * 0.46, cx_ + carL * 0.46, -carW * 0.46, carW * 0.46, 1.8, carH * 0.92, K(c1), K(c2));
        // Coupler bar
        box3(F, cx_ + carL * 0.46, cx_ + carL * 0.5 + gap, -0.7, 0.7, 1.1, 1.7, K('#94a3b8'));
      }
    }
    return;
  }

  // ── 3D VFX TORNADO FUNNEL & WEATHER MARKERS ──
  if (i.t === 'vfx_tornado') {
    const F = fr(p.x, p.y, z, 0);
    const rad = (S || 32) / 2, h = i.h || 46;
    const tiers = 6;
    for (let k = 0; k < tiers; k++) {
      const t0 = k / tiers, t1 = (k + 1) / tiers;
      const r0 = rad * (0.14 + t0 * t0 * 0.86);
      const r1 = rad * (0.14 + t1 * t1 * 0.86);
      const ox0 = Math.sin(t0 * 4.5) * rad * 0.14, oy0 = Math.cos(t0 * 4.5) * rad * 0.14;
      const ox1 = Math.sin(t1 * 4.5) * rad * 0.14, oy1 = Math.cos(t1 * 4.5) * rad * 0.14;
      cone3(F, ox0, oy0, t0 * h, t1 * h, r0, r1, 12, k % 2 ? K('#7d8998') : K('#9aa6b5'), ox1 - ox0, oy1 - oy0);
    }
    return;
  }
  if (o.g === 'vfx') {
    const F = fr(p.x, p.y, z + 0.6, 0);
    const col = i.t === 'vfx_lightning' ? '#fde047' : i.t === 'vfx_snow' ? '#bae6fd' : '#38bdf8';
    cone3(F, 0, 0, 0, 1.2, 4.5, 2.2, 8, K(col));
    return;
  }

  // ── AI BLUEPRINT & GREYBOX LANDMARK 3D MESHES ──
  if (i.t === 'zone' || i.t === 'safezone' || i.t === 'deathzone') return;

  if (i.t === 'group') {
    const F = fr(p.x, p.y, z + 1.5, 0);
    cone3(F, 0, 0, 0, 2.6, 2.2, 0, 4, K('#38bdf8'));
    cone3(F, 0, 0, 0, -2.6, 2.2, 0, 4, K('#0284c7'));
    return;
  }

  if (i.t === 'prompt_pin') {
    const F = fr(p.x, p.y, z, 0);
    const col = i.priority === 'hero' ? '#f4f5f7' : i.priority === 'gameplay' ? '#38bdf8' : '#c084fc';
    cone3(F, 0, 0, 0, 10, 0.7, 0.7, 6, K('#64748b'));
    cone3(F, 0, 0, 10, 15.5, 3.6, 0, 6, K(col));
    cone3(F, 0, 0, 10, 6.2, 3.6, 0, 6, K(col));
    return;
  }

  if (i.t === 'cam_pin') {
    const F = fr(p.x, p.y, z + (i.h || 18), p.a);
    box3(F, -3.2, 3.2, -2.4, 2.4, -2, 2, K('#1e293b'), K('#38bdf8'));
    cone3(F, 3.2, 0, 0, 0, 1.5, 3.6, 4, K('#7dd3fc'), 5.5, 0);
    // Tripod mast down to terrain
    cone3(fr(p.x, p.y, z, 0), 0, 0, 0, Math.max(1, (i.h || 18) - 2), 0.5, 0.35, 5, K('#475569'));
    return;
  }

  if (i.t === 'scale_ref') {
    const F = fr(p.x, p.y, z, p.a);
    if (i.refKind === 'human') {
      cone3(F, 0, 0, 0, 1.35, 0.35, 0.3, 6, K('#f5c451'));
      ball3(F, 0, 0, 1.6, 0.25, K('#fde68a'));
    } else if (i.refKind === 'truck') {
      box3(F, -4.75, 1.8, -1.3, 1.3, 0.6, 3.4, K('#d97706'), K('#f5c451'));
      box3(F, 1.8, 4.75, -1.25, 1.25, 0.6, 2.9, K('#b45309'), K('#fbbf24'));
      box3(F, 4.5, 4.82, -1.0, 1.0, 1.7, 2.5, K('#38bdf8'));
    } else {
      // Standard 4.8m x 2.1m x 1.5m combat car silhouette
      box3(F, -2.4, 2.4, -1.05, 1.05, 0.35, 1.0, K('#eab308'), K('#fde047'));
      box3(F, -1.1, 1.0, -0.9, 0.9, 1.0, 1.55, K('#ca8a04'), K('#fef08a'));
      box3(F, 0.85, 1.08, -0.82, 0.82, 1.02, 1.48, K('#38bdf8'));
    }
    return;
  }

  if (i.t === 'flow_arrow') {
    const F = fr(p.x, p.y, z + 1.2, p.a);
    const L = i.w || S || 42;
    const col = K(FLOW_COLOR[i.flowKind || 'route'] || '#38bdf8');
    box3(F, -L / 2, L / 2 - 7, -1.4, 1.4, 0, 0.8, col);
    tri(F(L / 2, 0, 0.6), F(L / 2 - 9, -4.6, 0.6), F(L / 2 - 9, 4.6, 0.6), col);
    return;
  }

  if (i.t === 'grandstand') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || 60) / 2, hd = (i.d || 22) / 2, h = i.h || 20;
    const tiers = 5;
    for (let t_ = 0; t_ < tiers; t_++) {
      const y0 = -hd + (t_ / tiers) * hd * 2;
      const y1 = -hd + ((t_ + 1) / tiers) * hd * 2;
      const zh = ((t_ + 1) / tiers) * h * 0.78;
      box3(F, -hw, hw, y0, y1, 0, zh, K('#4b5563'), t_ % 2 ? K('#94a3b8') : K('#64748b'));
    }
    // Back wall + cantilevered stadium roof canopy
    box3(F, -hw, hw, hd - 2, hd + 1, 0, h, K('#334155'), K('#475569'));
    box3(F, -hw * 1.02, hw * 1.02, -hd * 0.55, hd + 1.5, h - 1.2, h + 0.6, K('#64748b'), K('#cbd5e1'));
    return;
  }

  if (i.t === 'gate') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || 28) / 2, hd = (i.d || 6) / 2, h = i.h || 18;
    box3(F, -hw, -hw + 4.5, -hd, hd, 0, h, K('#475569'), K('#64748b'));
    box3(F, hw - 4.5, hw, -hd, hd, 0, h, K('#475569'), K('#64748b'));
    box3(F, -hw - 1, hw + 1, -hd * 1.15, hd * 1.15, h - 4.2, h + 1, K('#64748b'), K('#f5c451'));
    return;
  }

  if (i.t === 'lighttower') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const h = i.h || 34;
    box3(F, -2.2, 2.2, -2.2, 2.2, 0, 2.2, K('#475569'), K('#64748b'));
    cone3(F, 0, 0, 2, h - 3, 1.4, 0.7, 4, K('#64748b'));
    box3(F, -5.5, 5.5, -1.6, 1.6, h - 3, h + 1.5, K('#334155'), K('#475569'));
    box3(F, -4.8, 4.8, 1.4, 2.1, h - 2.4, h + 0.9, K('#fef08a'), K('#ffffff'));
    return;
  }

  if (i.t === 'fueltank') {
    const F = fr(p.x, p.y, z, p.a);
    const hw = (i.w || 18) / 2, r_ = (i.h || 10) * 0.42;
    // Support saddles
    box3(F, -hw * 0.65, -hw * 0.45, -r_, r_, 0, r_ * 0.85, K('#475569'));
    box3(F, hw * 0.45, hw * 0.65, -r_, r_, 0, r_ * 0.85, K('#475569'));
    // Horizontal cylindrical tank body + warning hazard bands
    box3(F, -hw, hw, -r_, r_, r_ * 0.65, r_ * 2.1, K('#c93d32'), K('#e05246'));
    box3(F, -hw * 0.25, hw * 0.25, -r_ * 1.04, r_ * 1.04, r_ * 0.62, r_ * 2.14, K('#f5c451'), K('#fde047'));
    return;
  }

  if (i.t === 'container') {
    const F = fr(p.x, p.y, z, p.a);
    const hw = (i.w || 14) / 2, hd = (i.d || 6) / 2, h = i.h || 6;
    const baseC = hx(i.color || '#fb923c');
    box3(F, -hw, hw, -hd, hd, 0, h, pack(baseC.map((v) => Math.round(v * 0.82))), pack(baseC));
    return;
  }

  if (i.t === 'crane') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const h = i.h || 48, jib = i.w || 46;
    box3(F, -3.5, 3.5, -3.5, 3.5, 0, 2.5, K('#475569'));
    box3(F, -1.8, 1.8, -1.8, 1.8, 2.5, h, K('#d97706'), K('#f5c451'));
    box3(F, -jib * 0.3, jib * 0.72, -1.4, 1.4, h - 2.6, h, K('#eab308'), K('#fde047'));
    // Counterweight + hanging hook cable
    box3(F, -jib * 0.32, -jib * 0.16, -2.4, 2.4, h - 4.5, h - 1.2, K('#475569'), K('#64748b'));
    cone3(F, jib * 0.62, 0, h - 16, h - 2.6, 0.3, 0.3, 4, K('#cbd5e1'));
    box3(F, jib * 0.62 - 1.2, jib * 0.62 + 1.2, -1.2, 1.2, h - 18, h - 15.5, K('#f5c451'));
    return;
  }

  if (i.t === 'helipad') {
    const F = fr(p.x, p.y, z, p.a);
    const rad = (S || 30) / 2, h = i.h || 1.5;
    cone3(F, 0, 0, -0.5, h, rad + 1.2, rad, 16, K('#334155'));
    cone3(F, 0, 0, h, h + 0.18, rad * 0.86, rad * 0.86, 16, K('#475569'));
    // Bold yellow H marking
    box3(F, -rad * 0.38, -rad * 0.22, -rad * 0.44, rad * 0.44, h + 0.15, h + 0.35, K('#ffd84d'));
    box3(F, rad * 0.22, rad * 0.38, -rad * 0.44, rad * 0.44, h + 0.15, h + 0.35, K('#ffd84d'));
    box3(F, -rad * 0.32, rad * 0.32, -rad * 0.1, rad * 0.1, h + 0.15, h + 0.35, K('#ffd84d'));
    return;
  }

  if (i.t === 'garage') {
    const F = fr(p.x, p.y, z - 1, p.a);
    const hw = (i.w || 26) / 2, hd = (i.d || 20) / 2, h = i.h || 12;
    box3(F, -hw, hw, -hd, hd, 0, h, K('#334155'), K('#475569'));
    box3(F, -hw * 0.9, hw * 0.9, -hd * 1.02, hd * 1.02, h - 1.5, h + 0.8, K('#47d98c'), K('#86efac'));
    // Open bay recess facing +X
    box3(F, hw * 0.15, hw * 1.02, -hd * 0.62, hd * 0.62, 0.2, h * 0.72, K('#0d1210'));
    return;
  }

  if (i.t === 'blockout') {
    const F = fr(p.x, p.y, z, p.a);
    const hw = (i.w || 24) / 2, hd = (i.d || 24) / 2, h = i.h || 24;
    const baseC = hx(i.color || '#8fb6ff');
    const c1 = pack(baseC.map((v) => Math.round(v * 0.78))), c2 = pack(baseC);
    if (i.shape === 'cyl') {
      cone3(F, 0, 0, 0, h, Math.max(hw, hd), Math.max(hw, hd), 16, c2);
    } else if (i.shape === 'cone') {
      cone3(F, 0, 0, 0, h, Math.max(hw, hd), 0, 28, c2);
    } else if (i.shape === 'dome' || i.shape === 'cap') {
      const R = Math.max(hw, hd), up = i.shape === 'cap' ? Math.min(R, h) : h, b = h - up;
      if (b > 0) cone3(F, 0, 0, 0, b, R, R, 28, c1);
      for (let j = 0; j < 8; j++) { const p = (j / 16) * Math.PI, q = ((j + 1) / 16) * Math.PI; cone3(F, 0, 0, b + up * Math.sin(p), b + up * Math.sin(q), R * Math.cos(p), j === 7 ? 0 : R * Math.cos(q), 28, c2); }
    } else if (i.shape === 'ramp') {
      quad(F(-hw, -hd, 0.1), F(hw, -hd, h), F(hw, hd, h), F(-hw, hd, 0.1), c2);
      quad(F(hw, -hd, 0), F(hw, hd, 0), F(hw, hd, h), F(hw, -hd, h), c1);
      for (const yy of [-hd, hd]) tri(F(-hw, yy, 0), F(hw, yy, h), F(hw, yy, 0), c1);
    } else {
      box3(F, -hw, hw, -hd, hd, 0, h, c1, c2);
    }
    return;
  }

  // ── HAZARD POOL (LAVA / ACID / ELECTRIC) ──
  if (i.t === 'hazard') {
    const pal = HAZARD_COLOR[i.mat] || HAZARD_COLOR.lava;
    const rad = (S || 32) / 2;
    const F = fr(p.x, p.y, z, 0);
    cone3(F, 0, 0, -0.5, 0.9, rad + 1.8, rad + 1.3, 18, K('#2c3038'));
    cone3(F, 0, 0, 0.4, 0.95, rad, rad, 18, K(pal[0]));
    cone3(F, 0, 0, 0.96, 1.08, rad * 0.65, rad * 0.65, 14, K(pal[1]));
    return;
  }

  // ── START / FINISH ARCH ──
  if (o.one) {
    const q = r ? at(r, i.s) : { w: 30 }, h = q.w / 2, F = fr(p.x, p.y, r ? q.z : z, p.a);
    const g = i.t === 'start' ? ['#1f9d57', '#ffffff'] : ['#151515', '#ffffff'];
    const H = Math.max(9, h * 0.55), n = Math.max(6, Math.round(h / 1.6)), bz = (v) => (r ? surf(r, i.s, v) - q.z : 0);
    for (const y of [-h - 1, h + 1]) box3(F, -1, 1, y - 1, y + 1, Math.min(bz(y), 0) - 3, H + 3.4, K('#7d7589'), K('#a39bb0'));
    for (let j = 0; j < n; j++) {
      const a = -h + (j * 2 * h) / n, b = a + (2 * h) / n;
      for (const e of [0, 1]) box3(F, -0.7, 0.7, a, b, H + e * 1.6, H + 1.6 + e * 1.6, K(g[(j + e) % 2]));
      for (const e of [0, 1]) { const u = bz(a) + 0.3, v = bz(b) + 0.3; quad(F(e * 2 - 2, a, u), F(e * 2, a, u), F(e * 2, b, v), F(e * 2 - 2, b, v), K(g[(j + e) % 2])); }
    }
    return;
  }

  if (i.t === 'kick') {
    const F = fr(p.x, p.y, z, p.a), a = S / 2, b = (i.w || 6) / 2, h = i.h || 2.5;
    quad(F(-a, -b, 0.1), F(a, -b, h), F(a, b, h), F(-a, b, 0.1), K('#ffd34d'));
    quad(F(a, -b, -1), F(a, b, -1), F(a, b, h), F(a, -b, h), K('#c2401f'));
    for (const q of [-b, b]) { tri(F(-a, q, 0.1), F(a, q, h), F(a, q, -1), K('#b8860b')); tri(F(-a, q, 0.1), F(a, q, -1), F(-a, q, -1), K('#b8860b')); }
    for (let j = 0; j < 3; j++) {
      const u = -a + S * (0.12 + j * 0.28), w = S * 0.13, l = S * 0.14, Z = (q) => 0.1 + ((q + a) / S) * (h - 0.1) + 0.12;
      for (const e of [-1, 1]) quad(F(u, e * b * 0.75, Z(u)), F(u + w, e * b * 0.75, Z(u + w)), F(u + w + l, 0, Z(u + w + l)), F(u + l, 0, Z(u + l)), K('#1d1a10'));
    }
    return;
  }

  if (i.t === 'jpad') {
    const F = fr(p.x, p.y, z, p.a), h = S * 0.45;
    box3(F, -S / 2, S / 2, -h, h, -0.3, 0.9, K('#10383d'), K('#1d5e57'));
    quad(F(-S * 0.36, -h * 0.72, 1.0), F(S * 0.36, -h * 0.72, 1.6), F(S * 0.36, h * 0.72, 1.6), F(-S * 0.36, h * 0.72, 1.0), K('#d4ff3a'));
    return;
  }

  if (i.t === 'crusher') {
    const F = fr(p.x, p.y, z, p.a), h = S / 2, topH = i.h || 15;
    for (const e of [-1, 1]) box3(F, -1.6, 1.6, e * h - 1.6, e * h + 1.6, -1, topH, K('#4b5563'), K('#6b7280'));
    box3(F, -2.2, 2.2, -h - 1.6, h + 1.6, topH - 2.4, topH + 0.6, K('#64748b'), K('#94a3b8'));
    // Suspended spiked hazard crushing block
    box3(F, -S * 0.3, S * 0.3, -h * 0.72, h * 0.72, topH * 0.42, topH * 0.78, K('#f5c451'), K('#d97706'));
    for (let j = -1; j <= 1; j++) cone3(F, 0, j * h * 0.4, topH * 0.42, topH * 0.2, 1.4, 0, 4, K('#ef4444'));
    return;
  }

  const F = fr(p.x, p.y, z, p.a, s);
  switch (i.t) {
    case 'spawn': case 'sprace': case 'sparena': case 'spworld': case 'spchal':
      cone3(F, 0, 0, 0, 0.5, S * 0.52, S * 0.46, 8, K('#1e2918'));
      quad(F(S * 0.38, 0, 0.65), F(-S * 0.26, -S * 0.28, 0.65), F(-S * 0.1, 0, 0.65), F(-S * 0.26, S * 0.28, 0.65), K(SPAWN_TINT[i.t] || '#d4ff3a'));
      break;
    case 'boss':
      cone3(F, 0, 0, 0, 0.6, S * 0.52, S * 0.45, 10, K('#45121d'));
      cone3(F, 0, 0, 1.0, S * 0.9, S * 0.22, 0, 6, K('#ff4d6d'));
      break;
    case 'weapon': {
      const col = WEAPON_COLOR[i.weapon] || '#ff6b35';
      cone3(F, 0, 0, 0, 0.4, S * 0.5, S * 0.42, 8, K('#22262e'));
      box3(F, -S * 0.3, S * 0.3, -S * 0.3, S * 0.3, 1.1, 1.1 + S * 0.55, K(col), K('#ffffff'));
      break;
    }
    case 'heal':
      box3(F, -S * 0.45, S * 0.45, -S * 0.45, S * 0.45, 0, 0.6, K('#194d34'), K('#47d98c'));
      box3(F, -S * 0.12, S * 0.12, -S * 0.34, S * 0.34, 0.6, 1.8, K('#ffffff'));
      box3(F, -S * 0.34, S * 0.34, -S * 0.12, S * 0.12, 0.6, 1.8, K('#ffffff'));
      break;
    case 'shield':
      cone3(F, 0, 0, 0, 0.5, S * 0.48, S * 0.42, 6, K('#133a4f'));
      box3(F, -S * 0.12, S * 0.12, -S * 0.36, S * 0.36, 1.0, 1.0 + S * 0.72, K('#38bdf8'), K('#bae6fd'));
      break;
    case 'portal': {
      const col = PORTAL_COLOR[i.pair] || '#c084fc';
      const h = S * 0.5;
      box3(F, -0.7, 0.7, -h, -h + 1.2, 0, S * 1.15, K(col));
      box3(F, -0.7, 0.7, h - 1.2, h, 0, S * 1.15, K(col));
      box3(F, -0.7, 0.7, -h, h, S * 1.05, S * 1.22, K(col));
      box3(F, -0.15, 0.15, -h + 1.2, h - 1.2, 0.3, S * 1.05, K('#e9d5ff'));
      break;
    }
    case 'rtrap':
      cone3(F, 0, 0, 0, 0.7, S * 0.52, S * 0.44, 8, K('#3b2f14'));
      box3(F, -S * 0.24, S * 0.24, -S * 0.24, S * 0.24, 0.8, 0.8 + S * 0.52, K('#f5c451'), K('#fef08a'));
      break;
    case 'mine':
      cone3(F, 0, 0, 0, 0.8, S * 0.46, S * 0.36, 8, K('#374151'));
      cone3(F, 0, 0, 0.8, 1.45, S * 0.18, 0.05, 8, K('#ff3b3b'));
      break;
    case 'flame':
      cone3(F, 0, 0, 0, 0.7, S * 0.48, S * 0.42, 8, K('#2e201a'));
      cone3(F, 0, 0, 0.7, S * 0.95, S * 0.3, 0, 7, K('#ff6a1a'));
      cone3(F, 0, 0, 0.7, S * 0.65, S * 0.18, 0, 6, K('#ffd34d'));
      break;
    case 'easter':
      cone3(F, 0, 0, 0, 0.9, S * 0.52, S * 0.4, 8, K('#24262e'));
      cone3(F, 0, 0, 0.9, 0.9 + S * 0.65, S * 0.34, S * 0.26, 8, K('#eab308'));
      cone3(F, 0, 0, 0.9 + S * 0.65, 0.9 + S * 1.15, S * 0.26, 0, 8, K('#fef08a'));
      break;
    case 'switch':
      box3(F, -S * 0.36, S * 0.36, -S * 0.36, S * 0.36, 0, S * 0.55, K('#334155'), K('#475569'));
      box3(F, -S * 0.18, S * 0.18, -S * 0.18, S * 0.18, S * 0.55, S * 0.85, K('#d4ff3a'));
      break;
    case 'saw':
      disc3(F, S * 0.3, S / 2, 0.22, 16, K('#cfd5da'), K('#8d969d'));
      box3(F, -0.7, 0.7, -S * 0.62, S * 0.62, -0.2, 0.35, K('#3b4046'), K('#555c64'));
      break;
    case 'turnl': case 'turnr': {
      // Two striped posts and a dark board; its face looks back along the road, at the driver.
      const h = S / 2, u = S / 3.7, e = i.t === 'turnl' ? 1 : -1;
      for (const y of [-h * 0.62, h * 0.62]) for (let j = 0; j < 4; j++) { const z0 = (-0.6 + j * 0.5) * u; box3(F, -0.09 * u, 0.09 * u, y - 0.12 * u, y + 0.12 * u, z0, z0 + 0.5 * u, K(j % 2 ? '#2a2733' : '#c9a21a')); }
      box3(F, -0.1 * u, 0.1 * u, -h, h, 1.4 * u, 2.8 * u, K('#2f2a3d'), K('#5b5470'));
      for (const y of [-h, h - 0.35 * u]) box3(F, -0.14 * u, 0.14 * u, y, y + 0.35 * u, 1.35 * u, 2.85 * u, K('#c9a21a'), K('#e0b92c'));
      for (let j = -1; j < 2; j++) for (const q of [-1, 1]) { const g = (a, b) => F(-0.13 * u, (j * 0.95 + e * a) * u, (2.1 + q * b) * u); quad(g(0.42, 0), g(-0.02, 0), g(-0.42, 0.55), g(0.02, 0.55), K('#ffe23a')); }
      break;
    }
    case 'laser': {
      const h = S / 2;
      for (const e of [-1, 1]) {
        box3(F, -0.8, 0.8, e * h - 0.8, e * h + 0.8, -1, 5.4, K('#4b545c'), K('#7b8790'));
        for (const q of [1.3, 2.8, 4.3]) box3(F, -0.35, 0.35, e * (h - 0.9) - 0.25, e * (h - 0.9) + 0.25, q - 0.3, q + 0.3, K('#ffb0a0'));
      }
      for (const q of [1.3, 2.8, 4.3]) box3(F, -0.12, 0.12, -h + 0.8, h - 0.8, q - 0.12, q + 0.12, K('#ff2a2a'));
      break;
    }
    case 'thorns': {
      const n = Math.max(5, Math.round(S / 0.9));
      for (let j = 0; j < n; j++) {
        const y = -S / 2 + (S * (j + 0.5)) / n, h = 1 + ((j * 7) % 5) * 0.16;
        cone3(F, ((j % 3) - 1) * 0.35, y, -0.2, h, 0.24, 0, 6, K(j % 2 ? '#d9b885' : '#c39a63'), 0.35 * (j % 2 ? 1 : -1), 0.15);
      }
      box3(F, -0.9, 0.9, -S / 2, S / 2, -0.3, 0.12, K('#5d4229'));
      break;
    }
    case 'cata': {
      const w = K('#8a5a2c'), l = K('#b27a43');
      for (const e of [-1, 1]) {
        box3(F, -S * 0.45, S * 0.35, e * S * 0.25 - 0.25, e * S * 0.25 + 0.25, 0, 0.6, w, l);
        box3(F, -0.3, 0.3, e * S * 0.25 - 0.25, e * S * 0.25 + 0.25, 0, S * 0.5, w, l);
      }
      box3(F, -0.25, 0.25, -S * 0.3, S * 0.3, S * 0.45, S * 0.45 + 0.5, l);
      const A = F(-S * 0.45, -0.25, 0.8), C = F(-S * 0.45, 0.25, 0.8), D = F(S * 0.3, 0.25, S * 0.75), E = F(S * 0.3, -0.25, S * 0.75);
      const up_ = (q, v) => [q[0], q[1], q[2] + v * s];
      quad(A, C, D, E, l); quad(up_(A, 0.5), up_(C, 0.5), up_(D, 0.5), up_(E, 0.5), l);
      quad(A, E, up_(E, 0.5), up_(A, 0.5), w); quad(C, D, up_(D, 0.5), up_(C, 0.5), w);
      ball3(F, S * 0.33, 0, S * 0.75 + 1.1, S * 0.16, K('#4a4f55'), K('#9aa1a8'));
      break;
    }
    case 'blue': case 'orange': {
      const c = i.t === 'blue' ? ['#39aef5', '#bfe8ff', '#1c5fa8'] : ['#ff9430', '#ffe0b8', '#a8521c'];
      const b = (i.h || 0) / s + 0.7, q = S / 2;
      cone3(F, 0, 0, b, b + q * 1.7, q * 0.62, q * 0.62, 10, K(c[0]));
      cone3(F, 0, 0, b + q * 1.7, b + q * 2.2, q * 0.62, q * 0.28, 10, K(c[1]));
      cone3(F, 0, 0, b + q * 2.2, b + q * 2.6, q * 0.34, q * 0.34, 8, K(c[2]));
      cone3(F, 0, 0, b - q * 0.15, b, q * 0.7, q * 0.7, 10, K(c[2]));
      break;
    }
    case 'box': {
      const q = S / 2, b = (i.h || 0) / s + 0.5, w = K('#ffffff');
      box3(F, -q, q, -q, q, b, b + S, K('#7a35c9'), K('#a45cf0'));
      for (const e of [-1, 1]) {
        const x = e * q * 1.03;
        const g = (y0, y1, z0, z1) => quad(F(x, e * y0 * q, b + q + z0 * q), F(x, e * y1 * q, b + q + z0 * q), F(x, e * y1 * q, b + q + z1 * q), F(x, e * y0 * q, b + q + z1 * q), w);
        g(-0.4, 0.4, 0.45, 0.65); g(0.2, 0.4, 0.05, 0.5); g(-0.1, 0.4, 0.0, 0.18); g(-0.1, 0.1, -0.3, 0.1); g(-0.1, 0.1, -0.65, -0.45);
      }
      break;
    }
    case 'turbo': {
      const h = S * 0.36;
      box3(F, -S / 2, S / 2, -h, h, -0.3, 0.35, K('#0b2a2e'), K('#10383d'));
      for (let j = 0; j < 3; j++) {
        const x = -S * 0.4 + j * S * 0.27;
        for (const e of [-1, 1]) quad(F(x, e * h * 0.85, 0.5), F(x + S * 0.12, e * h * 0.85, 0.5), F(x + S * 0.3, 0, 0.5), F(x + S * 0.18, 0, 0.5), K('#39f0d8'));
      }
      break;
    }
  }
}

function tuft(x, y, z, h) {
  const a = (x * 7 + y * 3) % TAU;
  for (let i = 0; i < 3; i++) {
    const q = a + i * 2.1, c = Math.cos(q) * h * 0.22, s = Math.sin(q) * h * 0.22;
    tri([x - s, y + c, z], [x + s, y - c, z], [x + c * 2, y + s * 2, z + h], i % 2 ? K('#a7d177') : K('#7fb354'));
  }
}

/* Rivers and pools of water, lava, acid and the like. */
const LIQ = createLiquids({ ...CTX, gl: { tri: (...a) => tri(...a), quad: (...a) => quad(...a), cone3, fr, ears, hx, pack, mix, tops: () => TOPS },
  t: () => t(), roads: () => vRoads(), inArena: (a, x, y) => ptInPoly(arenaPoly(a), x, y), arenaPoly, smooth, project: (x, y, z) => projectPt(x, y, z), sx, sy, k: () => view.k, flat: () => (D3 ? Math.max(0.12, Math.abs(Math.sin(pit))) : 1),
  freshGround: () => { if (!LAND || landOld) makeLand(); else if (LIQ.groundOld(LAND)) landMesh(); }, ground: (x, y) => groundAt(x, y), land0: (x, y) => bilinear(LAND, LAND.H1, x, y) });

function ears(P_) {
  const n = P_.length, id = [...Array(n).keys()], out = [];
  let A = 0;
  for (let i = 0; i < n; i++) { const a = P_[i], b = P_[(i + 1) % n]; A += a[0] * b[1] - b[0] * a[1]; }
  if (A < 0) id.reverse();
  const cr = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  let guard = 0;
  while (id.length > 3 && guard++ < n * 3) {
    let ok = false;
    for (let i = 0; i < id.length; i++) {
      const a = P_[id[(i + id.length - 1) % id.length]], b = P_[id[i]], c = P_[id[(i + 1) % id.length]];
      if (cr(a, b, c) <= 0) continue;
      if (id.some((j) => { const p = P_[j]; return p !== a && p !== b && p !== c && cr(a, b, p) >= 0 && cr(b, c, p) >= 0 && cr(c, a, p) >= 0; })) continue;
      out.push([a, b, c]); id.splice(i, 1); ok = true; break;
    }
    if (!ok) break;
  }
  if (id.length === 3) out.push(id.map((i) => P_[i]));
  return out;
}

/** The way of the ball: a dark groove, the launcher at its start, the swallower at its end and two balls for scale. */
function ballWay3(r) {
  const g = geo(r), cols = ['#6b5440', '#3a2d22', '#6b5440'].map((c) => K(c));
  const row = (i) => [0, 0.14, 0.86, 1].map((k) => { const x = g.LX[i] + (g.RX[i] - g.LX[i]) * k, y = g.LY[i] + (g.RY[i] - g.LY[i]) * k; return [x, y, topZ(x, y) + 0.25]; });
  let a = row(0);
  for (let i = 1; i < g.N; i++) { const b = row(i); for (let j = 0; j < 3; j++) quad(a[j], a[j + 1], b[j + 1], b[j], cols[j]); a = b; }
  const s = Math.min(imul, 2.5);
  /** An eight-sided pipe along the way, open at the front. */
  const pipe = (F, x0, x1, ro, ri, k) => {
    const p = (i, x, q) => { const w = ((i + 0.5) / 8) * TAU; return F(x, Math.cos(w) * q, 2 + Math.sin(w) * q); };
    for (let i = 0; i < 8; i++) {
      quad(p(i, x0, ro), p(i + 1, x0, ro), p(i + 1, x1, ro), p(i, x1, ro), k);
      quad(p(i, x0, ri), p(i + 1, x0, ri), p(i + 1, x1, ri), p(i, x1, ri), K('#1c1614'));
      for (const x of [x0, x1]) quad(p(i, x, ri), p(i + 1, x, ri), p(i + 1, x, ro), p(i, x, ro), k);
    }
  };
  BALL_ENDS.forEach(([, col, rim], e) => {
    const p = at(r, e ? g.L : 0), F = fr(p.x, p.y, topZ(p.x, p.y), e ? p.a + Math.PI : p.a, s);
    pipe(F, -3.2, -0.4, 2.05, 1.45, K(col)); pipe(F, -0.4, 0, 2.2, 1.45, K(rim));
    box3(F, -3.6, -3.2, -1.6, 1.6, 0.4, 3.6, K('#3b4046'), K('#555c64'));
    for (const v of [-1.7, 1.7]) box3(F, -3, -0.6, v - 0.3, v + 0.3, -0.6, 0.9, K('#3b4046'), K('#555c64'));
  });
  for (const q of [0.04, 0.5]) { const p = at(r, Math.max(g.L * q, 0.5)); ball3(fr(p.x, p.y, topZ(p.x, p.y) + 0.2, p.a, s), 0, 0, 1.25, 1, K('#6d747c'), K('#d9dee2')); }
}

function road3(r) {
  const g = geo(r), q = sect(r), { L, R, off, n } = q;
  SE.set(r, q);
  if (isBall(r)) { ballWay3(r); return; }
  if (isPool(r)) { LIQ.draw3(r); return; }
  const lq = isWet(r) && LIQ.liqOf(r), low3 = lowOf(r);
  const wood = r.kind === 'wood', metal = r.kind === 'metal', field = r.kind === 'field', river = r.kind === 'river', rail = r.kind === 'rail';
  const base = hx(roadColor(r) || '#94795a');
  const low = (p, b) => (b || r.air ? p[2] - (wood ? 1.3 : 2.2) : Math.min(p[2] - 2.5, groundAt(p[0], p[1]) - 0.6));
  const dn = (p, z) => [p[0], p[1], z];

  for (let i = 0; i < n - 1; i++) {
    if (i % 24 === 0) piece();
    const s = (g.S[i] + g.S[i + 1]) / 2;
    let c = base, br = wood || metal, tp = null, patchCond = r.cond || 'dry';
    for (const f of r.feats) if (has(r, f, s)) {
      const k = FEAT[f.t];
      if (f.t.startsWith('br')) { br = true; tp = f.t; c = hx(k.c); }
      else if (f.t === 'tun') tp = 'tun';
      else if (f.t === 'wet') patchCond = 'wet';
      else if (f.t === 'ice') patchCond = 'ice';
      else if (f.t === 'block') c = mix(c, [255, 75, 58], 0.55);
      else if (k.step || k.bell) c = mix(c, hx(k.c), 0.5);
      else if (k.tilt) c = mix(c, hx(k.c), 0.35);
    }
    if (!river && !rail && !field) {
      if (patchCond === 'wet') c = mix(c.map((v) => Math.round(v * 0.62)), [46, 118, 176], i % 3 === 0 ? 0.34 : 0.16);
      else if (patchCond === 'ice') c = mix(c, [186, 240, 255], i % 2 === 0 ? 0.68 : 0.56);
    }
    const sl = (g.Z[i + 1] - g.Z[i]) / (g.S[i + 1] - g.S[i] || 1);
    if (!river && !rail && O.slope && Math.abs(sl) > 0.035) c = mix(c, sl > 0 ? [255, 154, 77] : [74, 168, 245], 0.4);
    const wv = river ? (i % 2 ? 1.08 : 0.92) : wood || tp === 'brw' || tp === 'brl' ? (i % 2 ? 1.07 : 0.88) : 1 + (((i * 37) % 7) - 3) * 0.012;
    c = c.map((v) => clamp(Math.round(v * wv), 0, 255));
    if (off[i]) continue;

    const a = L[i], b = R[i], d = R[i + 1], e = L[i + 1], k = pack(c), k2 = pack(c.map((v) => Math.round(v * 0.62)));
    if (river) {
      if (r.feats.some((f) => isFall(f) && s > f.a && s < f.b)) {
        // The falling water: a bright striped sheet.
        const W_ = (p, q, u) => [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u, p[2] + (q[2] - p[2]) * u - low3], cs = r.liq ? [0.9, 0.35, 0.6, 0.15].map((v) => pack(mix(hx(lq.c), hx(lq.hi), v))) : ['#f1faff', '#b5dff5', '#dcf2fd', '#8fcaec'].map((v) => K(v));
        for (let j = 0; j < 12; j++) quad(W_(a, b, j / 12), W_(a, b, (j + 1) / 12), W_(e, d, (j + 1) / 12), W_(e, d, j / 12), cs[(j * 7) % 4]);
        continue;
      }
      // Recessed water surface + raised stone/sand shoreline banks
      const [wA, wB, wD, wE] = [a, b, d, e].map((p) => [p[0], p[1], p[2] - low3]);
      quad(wA, wB, wD, wE, k);
      const bk = K(lq.bank);
      quad(a, e, wE, wA, bk); quad(b, d, wD, wB, bk);
      // Whitewater center foam streaks
      if (i % 3 === 0) {
        const m1 = [(wA[0] + wB[0]) / 2, (wA[1] + wB[1]) / 2, wA[2] + 0.12];
        const m2 = [(wE[0] + wD[0]) / 2, (wE[1] + wD[1]) / 2, wE[2] + 0.12];
        const dx = wB[0] - wA[0], dy = wB[1] - wA[1], len = hyp(dx, dy) || 1;
        const fx = (dx / len) * 1.1, fy = (dy / len) * 1.1;
        quad([m1[0] - fx, m1[1] - fy, m1[2]], [m1[0] + fx, m1[1] + fy, m1[2]], [m2[0] + fx, m2[1] + fy, m2[2]], [m2[0] - fx, m2[1] - fy, m2[2]], K(lq.hi));
      }
      continue;
    }
    quad(a, b, d, e, k);
    const za = low(a, br), zb = low(b, br), zd = low(d, br), ze = low(e, br);
    quad(a, e, dn(e, ze), dn(a, za), k2); quad(b, d, dn(d, zd), dn(b, zb), k2);
    if (br) quad(dn(a, za), dn(b, zb), dn(d, zd), dn(e, ze), k2);
    const pv_ = i ? i - 1 : r.closed ? n - 2 : -1, nx = i < n - 2 ? i + 1 : r.closed ? 0 : -1;
    if (pv_ < 0 || off[pv_]) quad(a, b, dn(b, zb), dn(a, za), k2);
    if (nx < 0 || off[nx]) quad(e, d, dn(d, zd), dn(e, ze), k2);

    if (rail) {
      // Twin elevated metallic steel rails along gravel ballast
      const railK = K('#d8e2eb');
      for (const fOff of [0.26, 0.74]) {
        const ptL = (p, o, t_) => [p[0] + (o[0] - p[0]) * t_, p[1] + (o[1] - p[1]) * t_, p[2] + (o[2] - p[2]) * t_ + 0.55];
        const r0 = ptL(a, b, fOff - 0.03), r1 = ptL(a, b, fOff + 0.03), r2 = ptL(e, d, fOff + 0.03), r3 = ptL(e, d, fOff - 0.03);
        quad(r0, r1, r2, r3, railK);
      }
    }

    if (br) {
      const kr = K(tp === 'brs' || metal ? '#d5dce0' : '#d9a05f'), ks = K(tp === 'brs' || metal ? '#838f99' : '#8a5a2c');
      for (const [p, o, p2, o2] of [[a, b, e, d], [b, a, d, e]]) {
        const w = g.W[i];
        const u = (v) => [p[0] + ((o[0] - p[0]) * v) / w, p[1] + ((o[1] - p[1]) * v) / w, p[2] + ((o[2] - p[2]) * v) / w];
        const u2 = (v) => [p2[0] + ((o2[0] - p2[0]) * v) / w, p2[1] + ((o2[1] - p2[1]) * v) / w, p2[2] + ((o2[2] - p2[2]) * v) / w];
        const h = tp === 'brs' ? 1.5 : 1.1, U = (x) => [x[0], x[1], x[2] + h];
        quad(p, p2, U(p2), U(p), ks); quad(u(0.6), u2(0.6), U(u2(0.6)), U(u(0.6)), ks); quad(U(p), U(p2), U(u2(0.6)), U(u(0.6)), kr);
      }
      if (i % (tp === 'brs' ? 8 : 5) === 2) {
        for (const [p, o] of [[a, b], [b, a]]) {
          const w = g.W[i], x = p[0] + ((o[0] - p[0]) * 1.6) / w, y = p[1] + ((o[1] - p[1]) * 1.6) / w;
          const z = groundAt(x, y) - 1, topZ = p[2] - 1;
          if (topZ - z < 2 || doc.roads.some((v) => { if (v === r) return false; const m = near(v, x, y, 40); return m && m.d < m.w / 2 + 2 && at(v, m.s).z < p[2] - 2; })) continue;
          const F = fr(x, y, 0, Math.atan2(o[1] - p[1], o[0] - p[0])), h = tp === 'brs' ? 1.8 : 0.6;
          box3(F, -h, h, -h, h, z, topZ, ks);
        }
      }
    }
    const inRock = tp === 'tun' && rockAbove((a[0] + d[0]) / 2, (a[1] + d[1]) / 2, (a[2] + d[2]) / 2) > 6;
    if (inRock) {
      // An unbroken vault, and a stone ring where it comes out of the mountain.
      const vault = (p, o, w, rr, j) => { const v = (j / 10) * Math.PI, h = ((w / 2 + rr) * Math.cos(v)) / (w / 2), mx = (p[0] + o[0]) / 2, my = (p[1] + o[1]) / 2; return [mx + (p[0] - mx) * h, my + (p[1] - my) * h, (p[2] + o[2]) / 2 + Math.sin(v) * (w / 2 + rr) * 0.8]; };
      const w = g.W[i], w2 = g.W[i + 1], tn = (v) => v >= 0 && r.feats.some((f) => f.t === 'tun' && has(r, f, (g.S[v] + g.S[v + 1]) / 2));
      for (let j = 0; j < 10; j++) for (const [rr, col] of [[0.8, i % 8 < 4 ? '#4a4568' : '#433e5f'], [2.4, '#7a7368']]) quad(vault(a, b, w, rr, j), vault(a, b, w, rr, j + 1), vault(e, d, w2, rr, j + 1), vault(e, d, w2, rr, j), K(col));
      const vx = d[0] - b[0] + e[0] - a[0], vy = d[1] - b[1] + e[1] - a[1], l = hyp(vx, vy) || 1;
      for (const [p, o, ww, s_, on] of [[a, b, w, -1, !tn(pv_)], [e, d, w2, 1, !tn(nx)]]) {
        if (!on) continue;
        const u = (q, t_) => [q[0] + (vx / l) * s_ * t_, q[1] + (vy / l) * s_ * t_, q[2]], st_ = [K('#8f8798'), K('#6b6475')];
        for (let j = 0; j < 10; j++) {
          const A = vault(p, o, ww, 0.7, j), B2 = vault(p, o, ww, 0.7, j + 1), C2 = vault(p, o, ww, 4.6, j + 1), D2 = vault(p, o, ww, 4.6, j);
          quad(u(A, 1.6), u(B2, 1.6), u(C2, 1.6), u(D2, 1.6), st_[j % 2]); quad(u(D2, 1.6), u(C2, 1.6), u(C2, -3), u(D2, -3), st_[1]); quad(u(A, 1.6), u(B2, 1.6), u(B2, -1), u(A, -1), st_[1]);
        }
        for (const j of [0, 10]) { const A = vault(p, o, ww, 0.7, j), D2 = vault(p, o, ww, 4.6, j), q = (v, t_) => { const z = u(v, t_); return [z[0], z[1], z[2] - 6]; }; quad(u(A, 1.6), u(D2, 1.6), q(D2, 1.6), q(A, 1.6), st_[0]); quad(u(D2, 1.6), u(D2, -3), q(D2, -3), q(D2, 1.6), st_[1]); }
      }
    } else if (tp === 'tun' && i % 4 < 2) {
      const m = 8;
      const arc = (p, o, w, rr, j) => {
        const v = (j / m) * Math.PI, cx_ = (p[0] + o[0]) / 2, cy_ = (p[1] + o[1]) / 2, z = (p[2] + o[2]) / 2, h = (rr * Math.cos(v)) / (w / 2);
        return [cx_ + (p[0] - cx_) * h, cy_ + (p[1] - cy_) * h, z + Math.sin(v) * rr * 0.8];
      };
      const w = g.W[i], w2 = g.W[i + 1];
      for (let j = 0; j < m; j++) {
        for (const rr of [0.8, 2.4]) quad(arc(a, b, w, w / 2 + rr, j), arc(a, b, w, w / 2 + rr, j + 1), arc(e, d, w2, w2 / 2 + rr, j + 1), arc(e, d, w2, w2 / 2 + rr, j), K(rr < 1 ? '#4a4568' : '#8d86c9'));
        for (const [p, o, ww] of [[a, b, w], [e, d, w2]]) quad(arc(p, o, ww, ww / 2 + 0.8, j), arc(p, o, ww, ww / 2 + 0.8, j + 1), arc(p, o, ww, ww / 2 + 2.4, j + 1), arc(p, o, ww, ww / 2 + 2.4, j), K('#6b659c'));
      }
    }
  }

  if (r.closed && r.fill) {
    const k = pack(base.map((v) => Math.round(v * 0.95))), low_ = river ? low3 + 0.05 : 0.12;
    for (const tr of ears(r.pts.map((p) => [p[0], p[1], p[2] - low_]))) { tri(...tr, k); TOPS.push(tr); }
    if (field) {
      const b = g.box, d = Math.max(9, hyp(b[2] - b[0], b[3] - b[1]) / 26);
      for (let x = b[0]; x < b[2]; x += d) for (let y = b[1]; y < b[3]; y += d) {
        const X = x + ((y * 13) % d) * 0.5, Y = y + ((x * 7) % d) * 0.5;
        if (inside(r, X, Y)) tuft(X, Y, at(r, near(r, X, Y).s).z - 0.1, 1.5 * Math.max(1, imul * 0.6));
      }
    }
  }
  if (field) {
    for (let s = 3; s < g.L; s += 7) for (const o of [-0.4, -0.15, 0.12, 0.38]) {
      const p = at(r, s), e = o + Math.sin(s * 3 + o * 9) * 0.07, q = eg(r, p, e * 2);
      tuft(q[0], q[1], surf(r, s, e * p.w), 1.4 * Math.max(1, imul * 0.6));
    }
  }

  // Ends that were pulled out by their points: from the middle point to both edges.
  if (g.own && !r.closed && !river) for (const i of [0, n - 1]) { const tr = [L[i], [g.X[i], g.Y[i], g.Z[i]], R[i]]; tri(...tr, pack(base)); TOPS.push(tr); }

  for (const f of r.feats) {
    if (f.t === 'fence') fence3(r, f);
    if (isFall(f) && river) fall3(r, f);
    if (f.t === 'verge') {
      const l = flen(r, f), m = Math.max(1, Math.ceil(l / 4));
      for (const o of [1, -1]) {
        if ((f.sd === 'left' && o < 0) || (f.sd === 'right' && o > 0)) continue;
        const row = [];
        for (let i = 0; i <= m; i++) {
          const s = r.closed ? f.a + (l * i) / m : Math.min(f.a + (l * i) / m, g.L - 0.001), p = at(r, s);
          const z = surf(r, p.s, (o * p.w) / 2) - 0.25, h = f.w * (r.closed && l > g.L - 1 ? 1 : Math.min(1, 0.25 + (Math.min(i, m - i) * 4) / f.w));
          const P_ = (e, zz) => [...eg(r, p, o, e), zz], e = P_(h, z - 0.4);
          row.push([P_(-0.5, z), e, dn(e, Math.min(z - 2, groundAt(e[0], e[1]) - 0.6))]);
          if (i % 2 === 0 && h > 3) tuft(...P_(h * (i % 4 ? 0.35 : 0.7), z - 0.2), 1.3 * Math.max(1, imul * 0.6));
        }
        for (let i = 0; i < m; i++) {
          const a = row[i], b = row[i + 1];
          quad(a[0], a[1], b[1], b[0], K(i % 2 ? '#5d8a45' : '#588440'));
          quad(a[1], a[2], b[2], b[1], K('#3b5a2c'));
          for (const x of i === 0 ? [a] : i === m - 1 ? [b] : []) tri(x[0], x[1], x[2], K('#3b5a2c'));
        }
      }
    }
    if (f.t === 'block') {
      for (const s of [f.a + 1.5, f.b - 1.5]) {
        const p = at(r, s), F = fr(p.x, p.y, p.z, p.a), h = p.w / 2 - 1, m = Math.max(4, Math.round(h / 1.5));
        for (let j = 0; j < m; j++) {
          const a = -h + (j * 2 * h) / m, b = a + (2 * h) / m;
          box3(F, -0.35, 0.35, a, b, 1.5, 2.9, K(j % 2 ? '#ff4b3a' : '#ffffff'));
          if (j % 2) box3(F, -0.7, 0.7, a, a + 0.4, 0, 1.5, K('#b8b8b8'));
        }
      }
    }
  }

  if (rail) {
    // 3D wooden crossties along railway spline
    for (let s = 2; s < g.L; s += 4.2) {
      if (off[Math.min(Math.floor(idx(g, s)), n - 2)]) continue;
      const p = at(r, s), F = fr(p.x, p.y, p.z, p.a), hw = p.w * 0.44;
      box3(F, -0.55, 0.55, -hw, hw, 0.02, 0.42, K('#6e4826'), K('#8a5a2c'));
    }
    return;
  }
  if (river) return;

  const d = Math.max(40, 90 / viewK());
  for (let s = d / 2; s < g.L; s += d) {
    if (off[Math.min(Math.floor(idx(g, s)), n - 2)]) continue;
    const p = at(r, s), z = clamp(p.w * 0.15, 1.8, 4.5);
    const P_ = (u, v) => { const e = clamp(s + u, 0, g.L - 0.01), q_ = at(r, e); return [q_.x - Math.sin(q_.a) * v, q_.y + Math.cos(q_.a) * v, surf(r, e, v) + 0.35]; };
    const w = K('#f4efe6');
    tri(P_(z, 0), P_(-z * 0.8, z * 0.8), P_(-z * 0.3, 0), w);
    tri(P_(z, 0), P_(-z * 0.8, -z * 0.8), P_(-z * 0.3, 0), w);
  }
}

/** A wooden fence: three rails between posts, a post every 2.4 m. */
function fence3(r, f) {
  const h = f.h > 0 ? f.h : 2, w1 = K('#c08a4c'), w2 = K('#a87439'), d = K('#6d4524'), u = 0.16 * Math.max(1, imul * 0.6);
  for (const q of JNT.fenceRuns(r, f)) {
    let gone = 1e9;
    q.p.forEach((p, i) => {
      if (i) {
        const l = q.p[i - 1]; gone += hyp(p.x - l.x, p.y - l.y);
        const G = (v, k) => [v.x, v.y, v.z + h * k];
        for (const [a, b, c] of [[0.12, 0.36, w2], [0.42, 0.66, w1], [0.72, 0.96, w2]]) quad(G(l, a), G(p, a), G(p, b), G(l, b), c);
      }
      if (gone < 2.4 && i < q.p.length - 1) return;
      gone = 0;
      const n = q.p[Math.min(i + 1, q.p.length - 1)], m = q.p[Math.max(i - 1, 0)];
      box3(fr(p.x, p.y, p.z, Math.atan2(n.y - m.y, n.x - m.x)), -u, u, -u, u, -0.8, h * 1.06, d);
    });
  }
}
/** Foam at the foot of a fall and rocks beside it. */
function fall3(r, f) {
  const p = at(r, f.a), q = at(r, f.b), F = fr(p.x, p.y, 0, p.a), w = q.w / 2, zt = p.z, zb = q.z - lowOf(r), h = zt - zb, lc = LAND ? LAND.c : 6;
  const rnd = (i) => { const v = Math.sin(i * 91.7 + f.id * 13.3) * 4375.5; return v - Math.floor(v); };
  const blob = (x, y, z, R, k) => { cone3(F, x, y, z - R * 0.7, z, R * 0.72, R, 6, k); cone3(F, x, y, z, z + R * 0.75, R, R * 0.35, 6, k); };
  const n = Math.max(7, Math.round(w * 1.1)), rock = ['#7d766b', '#8d867b', '#6a645b'];
  for (let i = 0; i < n; i++) blob(2.6 + rnd(i + 50) * 2.2, -w * 0.92 + (w * 1.84 * (i + 0.5)) / n, zb, clamp(h * 0.09, 0.7, 2) * (0.7 + rnd(i) * 0.7), r.liq ? pack(mix(hx(LIQ.liqOf(r).c), hx(LIQ.liqOf(r).hi), i % 3 ? 0.85 : 0.5)) : K(i % 3 ? '#f4fbff' : '#cfeaf8'));
  for (const s of [-1, 1]) {
    const o = s * (w + lc * 1.6 + 6), e = F(0, o, 0), top = Math.max(zt - 0.3, groundAt(e[0], e[1]));
    quad(F(1.2, s * w, zb - 4), F(1.2, o, zb - 4), F(1.2, o, top), F(1.2, s * w, zt - 0.4), K('#746d62'));
    const m = Math.max(4, Math.round(h / 2.2));
    for (let i = 0; i < m; i++) { const R = clamp(h * 0.13, 1.1, 3.6) * (0.75 + rnd(i * 3 + s) * 0.6), t_ = (i + 0.3) / m; blob(1.6 + (1 - t_) * 2.4 * rnd(i + 9 * s), s * (w + R * 0.75 + rnd(i * 7 + s) * 2.5), zb + t_ * (h - 0.5), R, K(rock[i % 3])); }
  }
}
const jointSeen = (j) => !byId(j.a)?.hide && !byId(j.b)?.hide;
/** The strips that close the wedges between merged roads. */
function joints3() {
  for (const j of JNT.joints().filter(jointSeen)) {
    const base = hx(KIND_COLOR[byId(j.a).kind]), k1 = pack(base), k2 = pack(base.map((v) => Math.round(v * 0.62))), P_ = (p) => [p[0], p[1], p[2] + 0.015];
    for (let i = 1; i < j.rows.length; i++) { const r = j.rows[i - 1].map(P_), n = j.rows[i].map(P_); quad(r[0], r[1], n[1], n[0], k1); TOPS.push([r[0], r[1], n[1]], [r[0], n[1], n[0]]); }
    if (j.q) for (let i = 0; i < j.q.length - 1; i++) if (!j.hid[i]) { const lo = (p) => [p[0], p[1], Math.min(p[2] - 2.5, groundAt(p[0], p[1]) - 0.6)]; quad(P_(j.q[i]), P_(j.q[i + 1]), lo(j.q[i + 1]), lo(j.q[i]), k2); }
  }
}

let BODY = [];
function build3() {
  if (landOld) makeLand();
  if (LAND && LIQ.groundOld(LAND)) landMesh();
  startPieces();
  SE = new Map();
  TOPS = []; BOX = null; linesOld = true;
  // Build arena decks first so TOPS includes them for picking
  for (const i of vItems()) if (i.t === 'arena') { thing(i); piece(); }
  for (const r of vRoads()) { road3(r); piece(); }
  joints3(); piece();
  if (liveRoad()) { road3(liveRoad()); SE.delete(liveRoad()); piece(); }
  for (const i of vItems()) if (i.t !== 'arena') { thing(i); piece(i.t === 'cam_pin' ? i.id : 0); }
  BODY = CH;
  meshOld = false;
  LAST_BODY_BUF = B.slice(0, bn);
  LAST_BODY_COUNT = bn / 4;
  if (gl && GLP) {
    gl.bindBuffer(gl.ARRAY_BUFFER, GLP.body);
    gl.bufferData(gl.ARRAY_BUFFER, B.subarray(0, bn), gl.DYNAMIC_DRAW);
    GLP.bn = bn / 4;
  }
}

function start3() {
  if (gl) return true;
  gl = cg.getContext('webgl2', { antialias: true, preserveDrawingBuffer: true });
  if (!gl) return false;
  const sh = (tp, src) => {
    const o = gl.createShader(tp); gl.shaderSource(o, src); gl.compileShader(o);
    if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(o));
    return o;
  };
  startLines(sh);
  const p = gl.createProgram();
  gl.attachShader(p, sh(gl.VERTEX_SHADER, `#version 300 es
precision highp float;
in vec4 a;
uniform mat4 M;
uniform vec3 E;
out vec3 q;
out vec3 c;
void main(){
  q = a.xyz - E;
  float k = a.w;
  c = vec3(mod(k, 256.), mod(floor(k/256.), 256.), floor(k/65536.)) / 255.;
  gl_Position = M * vec4(q, 1.);
}`));
  gl.attachShader(p, sh(gl.FRAGMENT_SHADER, `#version 300 es
precision highp float;
in vec3 q;
in vec3 c;
uniform vec3 E, uSky, uSunDir;
uniform float land, F, uAmb, uSun, uRim, uFogStart;
out vec4 o;
void main(){
  vec3 n = normalize(cross(dFdx(q), dFdy(q)));
  if (dot(n, q) > 0.) n = -n;
  float sun = max(dot(n, normalize(uSunDir)), 0.);
  float rim = max(dot(n, normalize(vec3(.55, .45, .35))), 0.);
  float l = uAmb + uSun * sun + uRim * rim + .08 * n.z;
  vec3 k = c * l;
  if (land > .5) {
    float h = (q.z + E.z) / 10., w = fwidth(h), d = abs(fract(h - .5) - .5);
    k = mix(k, k * 1.32 + .025, (1. - smoothstep(0., 1.5 * w, d)) * (1. - smoothstep(.15, .5, w)));
  }
  k = mix(k, uSky, smoothstep(uFogStart, 1., length(q) / F));
  o = vec4(k, 1.);
}`));
  gl.bindAttribLocation(p, 0, 'a');
  gl.linkProgram(p);
  const u = (n) => gl.getUniformLocation(p, n);
  GLP = {
    p, M: u('M'), E: u('E'), l: u('land'), F: u('F'),
    uSky: u('uSky'), uSunDir: u('uSunDir'), uAmb: u('uAmb'), uSun: u('uSun'), uRim: u('uRim'), uFogStart: u('uFogStart'),
    land: gl.createBuffer(), body: gl.createBuffer(), ln: 0, bn: 0,
  };
  gl.enable(gl.DEPTH_TEST);
  return true;
}

/* Lines that belong to the scene: the grid, the axes and the edge of the map. They are drawn with the depth
   buffer, so objects cover them, and once more very faintly where something is in front. */
let GLL = null, linesOld = true;
function startLines(sh) {
  const p = gl.createProgram();
  gl.attachShader(p, sh(gl.VERTEX_SHADER, `#version 300 es
precision highp float;
layout(location=0) in vec3 a;
layout(location=1) in vec3 b;
layout(location=2) in vec4 col;
layout(location=3) in float wide;
uniform mat4 M;
uniform vec3 E;
uniform vec2 R;
uniform float N;
out vec4 k;
void main(){
  // Pulled a little towards the eye, so a line that lies on the ground does not flicker with it.
  vec4 P = M * vec4((a - E) * .997, 1.), Q = M * vec4((b - E) * .997, 1.);
  k = col;
  if (P.w < N && Q.w < N) { gl_Position = vec4(2., 2., 2., 1.); return; }
  vec4 P0 = P;
  if (P.w < N) P = mix(P, Q, (N - P.w) / (Q.w - P.w));
  if (Q.w < N) Q = mix(Q, P0, (N - Q.w) / (P0.w - Q.w));
  vec2 d = (Q.xy / Q.w - P.xy / P.w) * R;
  d = length(d) > 1e-4 ? normalize(d) : vec2(1., 0.);
  vec4 o = gl_VertexID < 2 ? P : Q;
  o.xy += vec2(-d.y, d.x) * (gl_VertexID % 2 == 0 ? .5 : -.5) * wide / R * o.w;
  gl_Position = o;
}`));
  gl.attachShader(p, sh(gl.FRAGMENT_SHADER, `#version 300 es
precision highp float;
in vec4 k;
uniform float A;
out vec4 o;
void main(){ o = vec4(k.rgb * k.a * A, k.a * A); }`));
  gl.linkProgram(p);
  const u = (n) => gl.getUniformLocation(p, n), set = () => {
    const vao = gl.createVertexArray(), buf = gl.createBuffer();
    gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    [[3, 0], [3, 12], [4, 24], [1, 40]].forEach(([n, o], i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, 44, o); gl.vertexAttribDivisor(i, 1); });
    gl.bindVertexArray(null);
    return { vao, buf, n: 0 };
  };
  GLL = { p, M: u('M'), E: u('E'), R: u('R'), N: u('N'), A: u('A'), grid: set(), edge: set() };
}
function buildLines() {
  linesOld = false;
  const fill = (to, list) => { gl.bindBuffer(gl.ARRAY_BUFFER, to.buf); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(list), gl.DYNAMIC_DRAW); to.n = list.length / 11; };
  const base = LAND ? LAND.base : 0, on = (x, y) => [x, y, Math.max(groundAt(x, y), base) + 0.15];
  let out = [];
  /** A straight line laid over the terrain; a dashed one leaves out every second piece. */
  const lay = (a, b, col, wide, piece, dash = 0) => {
    const n = Math.max(1, Math.ceil(hyp(b[0] - a[0], b[1] - a[1]) / piece));
    for (let i = 0; i < n; i++) {
      if (dash && i % 2) continue;
      const u = i / n, v = (i + 1) / n;
      out.push(...on(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u), ...on(a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v), ...col, wide);
    }
  };
  const { ex, ey, step } = gridSpan(), cell = LAND ? LAND.c * 1.5 : 20;
  const minor = [1, 1, 1, 0.06], major = [1, 1, 1, 0.13];
  for (let v = Math.ceil(-ex / step) * step; v <= ex; v += step) if (v) lay([v, -ey], [v, ey], Math.round(v / step) % 2 ? minor : major, Math.round(v / step) % 2 ? 0.9 : 1.2, cell);
  for (let v = Math.ceil(-ey / step) * step; v <= ey; v += step) if (v) lay([-ex, v], [ex, v], Math.round(v / step) % 2 ? minor : major, Math.round(v / step) % 2 ? 0.9 : 1.2, cell);
  const red = [1, 0.33, 0.4], axisY = [0.95, 0.96, 0.98], dashM = Math.max(ex, ey) / 45;
  lay([-ex, 0], [0, 0], [...red, 0.42], 1.4, dashM, 1);
  lay([0, -ey], [0, 0], [...axisY, 0.42], 1.4, dashM, 1);
  lay([0, 0], [ex, 0], [...red, 0.95], 2.2, cell);
  lay([0, 0], [0, ey], [...axisY, 0.95], 2.2, cell);
  const o = on(0, 0);
  out.push(...o, 0, 0, o[2] + 46, 0.33, 0.67, 1, 0.85, 2);
  fill(GLL.grid, out);

  out = [];
  const b = mapBox();
  if (b) {
    const C = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]], col = [0.95, 0.95, 0.96, 0.7];
    C.forEach((p, i) => lay(p, C[(i + 1) % 4], col, 1.8, cell));
    const post = clamp(Math.max(doc.size.w, doc.size.h) * 0.02, 3, 18);
    for (const [x, y] of C) { const q = on(x, y); out.push(...q, q[0], q[1], q[2] + post, ...col, 2.4); }
  }
  fill(GLL.edge, out);
}
function drawLines(c, M, clean) {
  if (linesOld) buildLines();
  gl.useProgram(GLL.p);
  gl.uniformMatrix4fv(GLL.M, false, M);
  gl.uniform3fv(GLL.E, c.e);
  gl.uniform2f(GLL.R, VW / 2, VH / 2);
  gl.uniform1f(GLL.N, c.n * 1.01);
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false);
  for (const s of [!clean && O.grid ? GLL.grid : null, GLL.edge]) {
    if (!s?.n) continue;
    gl.bindVertexArray(s.vao);
    for (const [test, a] of [[gl.GREATER, 0.3], [gl.LEQUAL, 1]]) { gl.depthFunc(test); gl.uniform1f(GLL.A, a); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, s.n); }
  }
  gl.bindVertexArray(null);
  gl.depthFunc(gl.LESS); gl.depthMask(true); gl.disable(gl.BLEND);
}

let zoomSettleTimer = 0;
function render3(clean) {
  const c = cam();
  const mu = clamp(Math.pow(1.65, Math.round(Math.log(clamp(1.1 / c.k, 1, 5)) / Math.log(1.65))), 1, 5);
  if (!passive && Math.abs(mu - imul) > 0.01) {
    clearTimeout(zoomSettleTimer);
    zoomSettleTimer = window.setTimeout(() => { imul = mu; meshOld = true; draw(); }, 130);
  }
  const d = devicePixelRatio || 1;
  const nw = Math.round(FW * d), nh = Math.round(FH * d);
  if (cg.width !== nw || cg.height !== nh) { cg.width = nw; cg.height = nh; }
  if (meshOld || landOld) build3();
  const md = WORLD_MOOD[doc.mood || 'day'] || WORLD_MOOD.day;
  const px_ = [Math.round(OX * d), Math.round((FH - OY - VH) * d), Math.round(VW * d), Math.round(VH * d)];
  gl.viewport(...px_);
  gl.enable(gl.SCISSOR_TEST); gl.scissor(...px_);
  gl.clearColor(md.sky[0], md.sky[1], md.sky[2], 1);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.useProgram(GLP.p);
  const X = 1 / T3 / c.a, Y = 1 / T3, A = (c.F + c.n) / (c.F - c.n), D = (-2 * c.F * c.n) / (c.F - c.n);
  const { r, u, f } = c;
  const M = [r[0] * X, u[0] * Y, f[0] * A, f[0], r[1] * X, u[1] * Y, f[1] * A, f[1], r[2] * X, u[2] * Y, f[2] * A, f[2], 0, 0, D, 0];
  gl.uniformMatrix4fv(GLP.M, false, M);
  gl.uniform3fv(GLP.E, c.e);
  gl.uniform1f(GLP.F, c.fog);
  gl.uniform3fv(GLP.uSky, md.sky);
  gl.uniform3fv(GLP.uSunDir, md.sunDir);
  gl.uniform1f(GLP.uAmb, md.amb);
  gl.uniform1f(GLP.uSun, md.sun);
  gl.uniform1f(GLP.uRim, md.rim);
  gl.uniform1f(GLP.uFogStart, md.fogStart);
  DRAWN.all = GLP.ln + GLP.bn; DRAWN.seen = DRAWN.calls = 0;
  for (const [b, list, l] of [[GLP.land, LAND?.pieces || [], 1], [GLP.body, BODY, 0]]) {
    gl.uniform1f(GLP.l, l);
    gl.bindBuffer(gl.ARRAY_BUFFER, b);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0);
    for (const [s, k] of seenRuns(list, c)) { gl.drawArrays(gl.TRIANGLES, s, k); DRAWN.seen += k; DRAWN.calls++; }
  }
  drawLines(c, M, clean);
}

/** Cuts a polygon by a plane given as a signed distance per corner. */
function cutPoly(l, side, mixp) {
  const out = [];
  l.forEach((b, i) => {
    const a = l.at(i - 1), da = side(a), db = side(b);
    if (da >= 0 !== db >= 0) out.push(mixp(a, b, da / (da - db)));
    if (db >= 0) out.push(b);
  });
  return out;
}
const mix3 = (a, b, u) => [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u];
function poly3(c, l, close) {
  const e = CAM.e, f = CAM.f, n = Math.max(CAM.n * 1.01, 0.8);
  const side = (p) => (p[0] - e[0]) * f[0] + (p[1] - e[1]) * f[1] + (p[2] - e[2]) * f[2] - n;
  const go = (p, on) => { const q = proj(p[0], p[1], p[2]); if (q) on ? c.lineTo(q[0], q[1]) : c.moveTo(q[0], q[1]); };
  c.beginPath();
  if (close) {
    const q = l.some((p) => side(p) < 0) ? cutPoly(l, side, mix3) : l;
    q.forEach((p, i) => go(p, i));
    if (q.length) c.closePath();
    return;
  }
  let a = null, da = -1;
  for (const b of l) {
    const db = side(b);
    if (a) {
      if (da < 0 && db >= 0) go(mix3(a, b, da / (da - db)), 0);
      if (da >= 0 && db < 0) go(mix3(a, b, da / (da - db)), 1);
    }
    if (db >= 0) go(b, a);
    a = b; da = db;
  }
}
const stretch = (r, a, l, o) => {
  const n = Math.max(2, Math.ceil(l / 4)), L = geo(r).L, out = [];
  for (let i = 0; i <= n; i++) { const s = r.closed ? a + (l * i) / n : Math.min(a + (l * i) / n, L - 0.001), p = at(r, s), q = eg(r, p, o); out.push([q[0], q[1], surf(r, p.s, (o * p.w) / 2) + 0.4]); }
  return out;
};
const ring3 = (x, y, z, R) => Array.from({ length: 33 }, (_, i) => [x + Math.cos((i / 32) * TAU) * R, y + Math.sin((i / 32) * TAU) * R, z]);

function paintParentLinks3D(c) {
  const list = chosen();
  if (!list.length) return;
  const drawn = new Set();
  const link = (a, b, strong) => {
    const k = `${a.x},${a.y},${a.z}|${b.x},${b.y},${b.z}`;
    if (drawn.has(k)) return;
    drawn.add(k);
    c.save();
    c.strokeStyle = strong ? 'rgba(56,189,248,0.84)' : 'rgba(56,189,248,0.52)';
    c.lineWidth = strong ? 2 : 1.4;
    c.setLineDash([6, 4]);
    poly3(c, [[a.x, a.y, a.z], [b.x, b.y, b.z]]);
    c.stroke();
    c.setLineDash([]);
    for (const [pt, col] of [[a, '#38bdf8'], [b, '#ffffff']]) {
      const q = proj(pt.x, pt.y, pt.z);
      if (q) {
        c.beginPath(); c.arc(q[0], q[1], 3.5, 0, TAU);
        c.fillStyle = col; c.fill();
        c.strokeStyle = '#0d0e10'; c.lineWidth = 1.2; c.stroke();
      }
    }
    c.restore();
  };
  for (const s of list) {
    const o = objOf(s), p = objPivot(s);
    if (!o || !p) continue;
    if (o.par) {
      const parObj = anyObj(o.par), pp_ = objPivot(parObj);
      if (pp_) link(pp_, p, true);
    }
    for (const ch of withKids([s]).slice(1)) {
      const co = objOf(ch), parObj = co.par && anyObj(co.par);
      const a = objPivot(parObj), b = objPivot(ch);
      if (a && b) link(a, b, co.par === o.id);
    }
  }
}

function paintLinks3D(c) {
  if (!O.links) return;
  const byPair = {};
  for (const it of vItems()) if (it.t === 'portal' && it.pair) (byPair[it.pair] ??= []).push(it);
  for (const [pair, arr] of Object.entries(byPair)) {
    const col = PORTAL_COLOR[pair] || '#c084fc';
    for (let i = 0; i < arr.length - 1; i++) {
      const a = pos(arr[i]), b = pos(arr[i + 1]);
      const za = itemZ(arr[i]) + 6, zb = itemZ(arr[i + 1]) + 6;
      const pts = [];
      for (let s = 0; s <= 16; s++) {
        const tt = s / 16;
        pts.push([a.x + (b.x - a.x) * tt, a.y + (b.y - a.y) * tt, za + (zb - za) * tt + Math.sin(tt * Math.PI) * 18]);
      }
      c.save(); c.strokeStyle = col; c.lineWidth = 2; c.setLineDash([6, 4]); poly3(c, pts); c.stroke(); c.restore();
    }
  }
  for (const sw of vItems()) {
    if (sw.t !== 'switch' || !sw.targetTag) continue;
    const a = pos(sw), za = itemZ(sw) + 4;
    for (const tgt of vItems()) {
      if (tgt === sw || tgt.tag !== sw.targetTag) continue;
      const b = pos(tgt), zb = itemZ(tgt) + 4;
      c.save(); c.strokeStyle = '#f4f5f7'; c.lineWidth = 1.8; c.setLineDash([4, 4]);
      poly3(c, [[a.x, a.y, za], [(a.x + b.x) / 2, (a.y + b.y) / 2, Math.max(za, zb) + 12], [b.x, b.y, zb]]);
      c.stroke(); c.restore();
    }
  }
}

function paint3(c, clean) {
  render3(clean);
  c.clearRect(0, 0, VW, VH);
  const boxes = [];
  const say = (s, x, y, z, o = {}) => {
    const q = proj(x, y, z);
    if (q && q[0] > -60 && q[0] < VW + 60 && q[1] > -20 && q[1] < VH + 20) text(c, s, q[0], q[1] - (o.up ?? 16), { boxes, ...o });
  };
  const dot = (p, R, col) => {
    const q = proj(...p); if (!q) return;
    c.beginPath(); c.arc(q[0], q[1], R, 0, TAU); c.fillStyle = col; c.fill(); c.strokeStyle = '#0d0e10cc'; c.lineWidth = 1.2; c.stroke();
  };

  if (!clean && O.grid) paintAxisNames(c);
  if (route) {
    for (const e of route.p) if (e.r || e.ch) {
      poly3(c, e.r ? stretch(e.r, e.a, e.len, 0) : e.ch.map((p) => [p.x, p.y, p.z + 0.5]));
      c.strokeStyle = '#000a'; c.lineWidth = 7; c.stroke(); c.strokeStyle = '#ffffff'; c.lineWidth = 3.5; c.stroke();
    }
  }

  paintLinks3D(c);
  if (!clean) paintParentLinks3D(c);
  if (!clean) paintCameraFrustums3D(c);
  // 3D wireframe bounding boxes & glowing selectable pivots for Parent Groups
  for (const it of vItems()) {
    if (it.t !== 'group') continue;
    const b = groupBounds(it), hi = isSel(it), p = pos(it), zp = itemZ(it) + 1.5;
    c.save();
    c.strokeStyle = hi ? '#ffffff' : 'rgba(56,189,248,0.75)';
    c.lineWidth = hi ? 2.1 : 1.5;
    c.setLineDash([7, 5]);
    const bot = [[b.x0, b.y0, b.z0], [b.x1, b.y0, b.z0], [b.x1, b.y1, b.z0], [b.x0, b.y1, b.z0]];
    const top = [[b.x0, b.y0, b.z1], [b.x1, b.y0, b.z1], [b.x1, b.y1, b.z1], [b.x0, b.y1, b.z1]];
    poly3(c, bot, true); c.stroke();
    poly3(c, top, true); c.stroke();
    for (let ci = 0; ci < 4; ci++) { poly3(c, [bot[ci], top[ci]]); c.stroke(); }
    c.setLineDash([]);
    // Glowing selectable center pivot diamond
    const qp = proj(p.x, p.y, zp);
    if (qp) {
      const pr = hi ? 11.5 : 9.5;
      c.beginPath();
      c.moveTo(qp[0], qp[1] - pr); c.lineTo(qp[0] + pr, qp[1]); c.lineTo(qp[0], qp[1] + pr); c.lineTo(qp[0] - pr, qp[1]); c.closePath();
      c.fillStyle = 'rgba(13,14,17,0.92)'; c.fill();
      c.strokeStyle = hi ? '#ffffff' : '#38bdf8'; c.lineWidth = hi ? 2.4 : 2; c.stroke();
      c.beginPath(); c.arc(qp[0], qp[1], 3, 0, TAU); c.fillStyle = hi ? '#ffffff' : '#38bdf8'; c.fill();
    }
    c.restore();
  }
  // 3D dashed circles/boxes for zones, safezone, deathzone & symmetry axes
  for (const it of vItems()) {
    if (!['zone', 'safezone', 'deathzone'].includes(it.t)) continue;
    const col = it.t === 'safezone' ? '#38bdf8' : it.t === 'deathzone' ? '#ff4d6d' : (it.color || '#c084fc');
    const zz = itemZ(it) + 1.2;
    c.save(); c.strokeStyle = col; c.lineWidth = it.t === 'safezone' ? 2.6 : 2; c.setLineDash([8, 5]);
    if (it.t === 'deathzone' || (it.t === 'zone' && it.shape === 'rect')) {
      const hw = (it.w || it.size) / 2, hd = (it.d || it.size) / 2, a = ((it.rot || 0) * Math.PI) / 180;
      const ca = Math.cos(a), sa = Math.sin(a);
      const rp = (u, v) => [it.x + u * ca - v * sa, it.y + u * sa + v * ca, zz];
      poly3(c, [rp(-hw, -hd), rp(hw, -hd), rp(hw, hd), rp(-hw, hd)], true); c.stroke();
    } else {
      poly3(c, ring3(it.x, it.y, zz, (it.size || 150) / 2), true); c.stroke();
    }
    c.setLineDash([]); c.restore();
  }
  if (!clean && O.sym !== 'off') {
    const zS = contentZ() + 1;
    c.save(); c.strokeStyle = 'rgba(255,255,255,0.5)'; c.lineWidth = 1.5; c.setLineDash([8, 6]);
    if (O.sym === 'x' || O.sym === 'r4') { poly3(c, [[0, -320, zS], [0, 320, zS]]); c.stroke(); }
    if (O.sym === 'y' || O.sym === 'r4') { poly3(c, [[-320, 0, zS], [320, 0, zS]]); c.stroke(); }
    c.setLineDash([]); c.restore();
  }
  if (O.vfx) paintLiveVfx(c, clean);

  if (!clean) {
    const m = mouse;
    for (const r of litRoads()) {
      for (const o of ['L', 'R']) { const Q = SE.get(r); if (!Q) break; poly3(c, Q[o].map((p) => [p[0], p[1], p[2] + 0.4])); c.strokeStyle = '#ffffff'; c.lineWidth = 2.2; c.stroke(); }
    }
    const F = act && act.feat ? { r: act.r, f: act.feat } : sel && sel.f ? sel : null;
    if (F && F.f.t === 'fence') {
      for (const [r, f] of [...(act?.done || []), [F.r, F.f]]) for (const q of JNT.fenceRuns(r, f)) {
        poly3(c, q.p.map((p) => [p.x, p.y, p.z + f.h])); c.strokeStyle = '#ffffff'; c.lineWidth = 3; c.stroke();
        if (act?.feat) { poly3(c, q.p.map((p) => [p.x, p.y, p.z + 0.3])); c.strokeStyle = FEAT.fence.c; c.lineWidth = 2; c.stroke(); }
      }
      if (sel && sel.f) for (const s of [F.f.a, F.f.b]) { const p = at(F.r, s); dot([p.x, p.y, surf(F.r, p.s, 0)], 7, FEAT.fence.c); }
      if (act && act.feat && m) say(m0(flen(F.r, F.f)), m.x, m.y, m.z, { b: 1, up: 28 });
    } else if (F) {
      const l = flen(F.r, F.f), a = stretch(F.r, F.f.a, l, 1), b = stretch(F.r, F.f.a, l, -1).reverse();
      poly3(c, [...a, ...b], true); c.fillStyle = FEAT[F.f.t].c + '66'; c.fill(); c.strokeStyle = '#ffffff'; c.lineWidth = 2.5; c.stroke();
      if (sel && sel.f) for (const s of isFall(F.f) ? [F.f.a] : [F.f.a, F.f.b]) { const p = at(F.r, s); dot([p.x, p.y, surf(F.r, p.s, 0)], 7, FEAT[F.f.t].c); }
      if (act && act.feat && m) say(m0(l), m.x, m.y, m.z, { b: 1, up: 28 });
    }
    for (const it of litItems()) {
      const p = pos(it), q = IT[it.t];
      const rad = it.t === 'arena' ? (it.size || 180) / 2 : Math.max((it.w || it.size) * (['prize', 'trap', 'combat', 'sign'].includes(q.g) ? imul : 1), 6) / 2 + 1.5;
      poly3(c, ring3(p.x, p.y, itemZ(it) + 0.5, rad));
      c.strokeStyle = '#ffffff'; c.lineWidth = 2.2; c.stroke();
    }
    paintEdit(c);
    if (O.pts && tool === 'sel' && !OPS.S.ed) {
      for (const r of vRoads()) {
        const n = ptStep(r);
        r.pts.forEach((p, i) => {
          if (i % n && i !== r.pts.length - 1) return;
          const v = proj(p[0], p[1], p[2]); if (!v || v[2] * STEP * n < 5) return;
          dot([p[0], p[1], p[2] + 0.5], isSel(r) ? 4.5 : 3, hover && hover.r === r && hover.i === i ? '#ffd166' : '#f1f2f4');
        });
      }
    }
    if (tool === 'sel') {
      for (const r of vRoads()) if (cornersOn(r)) for (const e of [0, 1]) if (r.pts.at(e ? -1 : 0)[3] * viewK() >= 16) {
        const q = SE.get(r), i = e ? q?.n - 1 : 0;
        if (q) for (const p of [q.L[i], q.R[i]]) {
          const v = proj(p[0], p[1], p[2] + 0.5);
          if (v) { c.fillStyle = '#ffd34d'; c.strokeStyle = '#1d1a10'; c.lineWidth = 1.5; c.fillRect(v[0] - 4.5, v[1] - 4.5, 9, 9); c.strokeRect(v[0] - 4.5, v[1] - 4.5, 9, 9); }
        }
      }
    }
    paintPlan(c);
    if (liveRoad() && m) { for (const p of liveRoad().pts) dot([p[0], p[1], p[2] + 0.5], 2.5, '#fff'); say(liveTag(liveRoad()), m.x, m.y, m.z, { b: 1, up: 28 }); }
    if (act && act.spot) { poly3(c, ring3(act.spot.x, act.spot.y, groundAt(act.spot.x, act.spot.y) + 1, act.spot.size / 2)); c.strokeStyle = act.spot.t === 'ghump' ? '#e6c14d' : '#4fd0c4'; c.lineWidth = 3; c.stroke(); }
    if (act && act.rule) { const [a, b] = act.rule; poly3(c, [[a.x, a.y, (a.z || 0) + 0.5], [b.x, b.y, (b.z || 0) + 0.5]]); c.strokeStyle = '#ffffff'; c.lineWidth = 2.5; c.stroke(); say(m1(hyp(a.x - b.x, a.y - b.y)), b.x, b.y, b.z || 0, { b: 1, c: '#ffffff' }); }
    if (tool === 'join') {
      const A = (act && act.join) || jA, q = m && joinPt(m), J = (j, k, R) => { const p = jpos(j); dot([p.x, p.y, p.z + 0.5], R, k); };
      if (!A) for (const r of vRoads()) if (!r.closed) for (const e of [0, 1]) J({ r, end: e }, '#ffffff', 6);
      if (A && m) { const p = jpos(A), ok = joinOk(A, q), e = ok ? jpos(q) : m; poly3(c, [[p.x, p.y, p.z + 0.5], ...(ok ? bend(A, q).map((b) => [b[0], b[1], b[2] + 0.5]) : []), [e.x, e.y, (e.z || 0) + 0.5]]); c.strokeStyle = '#ffffff'; c.lineWidth = 5; c.stroke(); }
      if (A) J(A, '#ffffff', 9);
      if (q && (!A || joinOk(A, q))) J(q, '#ff7d5c', 9);
    }
    if (m && !(act && !act.brush)) {
      const g = IT[tool] && tool !== 'note' && !act ? ghosts(m) : [];
      const R = tool === 'erase' ? O.er : tool === 'rtrap_brush' ? O.scatterRadius : tool === 'rock_brush' ? O.rockR : isSplineTool() ? PWd() / 2 : 0;
      c.strokeStyle = tool === 'rtrap_brush' ? '#ff7d5c' : '#ffffff'; c.lineWidth = 1.6;
      if (R) { poly3(c, ring3(m.x, m.y, (m.z || 0) + 0.5, R)); c.stroke(); }
      for (const i of g) { const p = pos(i); poly3(c, ring3(p.x, p.y, itemZ(i) + 0.5, Math.max(IT[i.t].one ? 8 : (i.w || i.size) * (['prize', 'trap', 'combat', 'sign'].includes(IT[i.t].g) ? imul : 1), 5) / 2)); c.stroke(); }
    }
    if (STR.hover != null) { const r = proad(); if (r) { const p = at(r, STR.hover); dot([p.x, p.y, surf(r, p.s, 0) + 0.5], 8, '#ffffff'); } }
  }

  for (const i of vItems()) if (i.t === 'note') { const p = pos(i); say(i.text || '…', p.x, p.y, itemZ(i) + 4, { z: 12, bg: '#ffe9a8', c: '#231b06' }); }
  if (O.names) {
    const L = t();
    let spIdx = 0;
    for (const i of vItems()) {
      if (i.t === 'easter' && i.hidden && !O.secrets) continue;
      if (i.t === 'spawn') {
        spIdx++; const p = pos(i);
        say(`#${spIdx}`, p.x, p.y, itemZ(i) + 4, { b: 1, z: 10.5, c: '#f4f5f7' });
      } else if (i.t === 'easter') {
        const p = pos(i);
        say('★ ' + (i.title || tname('easter')), p.x, p.y, itemZ(i) + 8, { b: 1, c: '#ffd84d' });
      } else if (i.t === 'portal') {
        const p = pos(i);
        say(`${tname('portal')} ${i.pair || 'A'}`, p.x, p.y, itemZ(i) + 12, { b: 1, c: PORTAL_COLOR[i.pair] || '#c084fc' });
      } else if (i.t === 'boss') {
        const p = pos(i);
        say(i.title || tname('boss'), p.x, p.y, itemZ(i) + 12, { b: 1, c: '#ff6b8b' });
      } else if (i.t === 'zone' || i.t === 'prompt_pin' || i.t === 'cam_pin' || i.t === 'group' || (i.t === 'blockout' && i.title)) {
        if (i.t === 'cam_pin' && activeCamId === i.id) continue;
        const p = pos(i);
        const col = i.t === 'group' ? (isSel(i) ? '#ffffff' : '#38bdf8') : i.t === 'cam_pin' ? '#38bdf8' : i.t === 'prompt_pin' ? '#f4f5f7' : (i.color || '#e9d5ff');
        const pref = i.t === 'group' ? '⬡ ' : i.t === 'cam_pin' ? '📷 ' : i.t === 'prompt_pin' ? '✦ ' : '';
        const upZ = i.t === 'group' ? 5.5 : i.t === 'cam_pin' ? (i.h || 18) + 4 : i.t === 'prompt_pin' ? 16 : i.t === 'blockout' ? (i.h || 24) + 3 : 6;
        const kcnt = i.t === 'group' ? withKids([{ it: i }]).length - 1 : 0;
        say(pref + (i.title || tname(i.t)) + (kcnt ? ` (${kcnt})` : ''), p.x, p.y, itemZ(i) + upZ, { b: 1, c: col });
      } else if (['kick', 'start', 'finish', 'rtrap', 'secretwall'].includes(i.t) || IT[i.t].g === 'ground') {
        const p = pos(i);
        const lbl = i.t === 'kick' ? L.labelRamp(m1(i.h)) : IT[i.t].g === 'ground' ? `${i.t === 'ghump' ? '+' : '−'}${m1(i.h)}` : tname(i.t);
        say(lbl, p.x, p.y, itemZ(i) + (IT[i.t].one ? 14 : i.t === 'secretwall' ? (i.h || 12) + 2 : 5), { b: 1, c: i.t === 'kick' || i.t === 'secretwall' || i.t === 'rtrap' ? '#ffd34d' : '#f1f2f4' });
      }
    }
    for (const r of vRoads()) for (const f of r.feats) { const p = at(r, f.a + flen(r, f) / 2); say(flabel(r, f), p.x, p.y, p.z + 3, { c: FEAT[f.t].c }); }
    for (const r of vRoads()) if (isBall(r)) BALL_ENDS.forEach(([n, , rim], e) => { const p = at(r, e ? geo(r).L : 0); say(n, p.x, p.y, p.z + 5 * Math.min(imul, 2.5), { b: 1, c: rim }); });
    if (viewK() > 0.35) for (const r of vRoads()) { if (isPool(r)) { const q = LIQ.ring(r), b = q.box; say(r.name, (b[0] + b[2]) / 2, (b[1] + b[3]) / 2, q.z, { b: 1 }); continue; } const p = at(r, geo(r).L / 2); say(`${r.name}, ${m0(geo(r).L3)}`, p.x, p.y, p.z + 2, { b: 1 }); }
  }

  // 3D Transform Gizmo always on top of labels + Interactive 3D Coordinate Axes Triad (bottom-right)
  if (!clean) { paintGizmo(c); paintBox(c); }
  if (!clean) paintTriad3D(c);
  if (!clean && !passive && NAV.mode === 'orbit' && NAV.mv && !NAV.look && !NAV.P.sky) {
    const q = proj(...NAV.P);
    if (q) {
      c.beginPath(); c.arc(q[0], q[1], 9, 0, TAU); c.strokeStyle = 'rgba(13,14,16,0.55)'; c.lineWidth = 3.4; c.stroke();
      c.strokeStyle = '#ffffff'; c.lineWidth = 1.5; c.stroke();
      c.beginPath(); c.arc(q[0], q[1], 2.2, 0, TAU); c.fillStyle = '#ffffff'; c.fill();
    }
  }
}

/* ==== 3D / 2D Transform Gizmo, World Coordinate Grid & Interactive Axes Triad ==== */
const GIZMO = { mode: 'all', space: 'world', at: 'auto', snap: false, lock: null, hover: null, triadHover: null };
const lastPtr = { X: 600, Y: 360 };
// Where the pointer is in the window, over any panel, so Shift+A can open right there.
const winPtr = { x: 480, y: 260 };
window.addEventListener('pointermove', (e) => { winPtr.x = e.clientX; winPtr.y = e.clientY; }, { capture: true, passive: true });
const axisHeld = { x: false, y: false, z: false };
const lastAxisTap = { axis: null, ts: 0 };
const GZ_COL = {
  x: '#ff4d5e', xHi: '#ff94a0',
  y: '#f1f2f4', yHi: '#ffffff',
  z: '#4da6ff', zHi: '#99d1ff',
  rot: '#f5c451', rotHi: '#ffe694',
  uni: '#f4f5f7', uniHi: '#ffffff',
};

function buildGizmoBar() {
  const bar = $('gizmo-bar'), L = t();
  if (!bar) return;
  const activeLock = (act?.gz?.modal && act.gz.kind === 'move' ? act.gz.axisKey : null) || GIZMO.lock;
  const symBadge = { x: 'X', y: 'Y', r4: '4×' }[O.sym] || '';
  const chev = '<svg class="gz-chev" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>';
  const spaceLbl = GIZMO.space === 'local' ? L.gizmoLocal : L.gizmoWorld;
  bar.innerHTML =
    ['x', 'y', 'z'].map((ax) =>
      `<button type="button" class="gz-ax ax-${ax}${activeLock === ax ? ' on' : ''}" data-gzlock="${ax}" aria-pressed="${activeLock === ax}" aria-label="${ax.toUpperCase()}" data-tip-title="${ax.toUpperCase()}" data-tip-desc="${esc(L.gizmoLockTip(ax.toUpperCase()))}">${ax.toUpperCase()}</button>`
    ).join('') +
    `<span class="gz-sep"></span>` +
    `<button type="button" class="gz-btn" id="gz-space" aria-label="${esc(spaceLbl)}" data-tip-title="${esc(spaceLbl)}" data-tip-desc="${esc(withKeys(L.gizmoSpaceTip))}">${lineIcon(GIZMO.space === 'local' ? '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12L4 7.5"/>' : '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>')}<span>${esc(spaceLbl)}</span></button>` +
    `<button type="button" class="gz-btn${GIZMO.snap ? ' on' : ''}" id="gz-snap" aria-pressed="${GIZMO.snap}" aria-label="${esc(L.gizmoSnap)}" data-tip-title="${esc(L.gizmoSnap)}" data-tip-desc="${esc(L.gizmoSnapTip)}">${lineIcon('<path d="M5 4v8a7 7 0 0 0 14 0V4h-4.5v8a2.5 2.5 0 0 1-5 0V4zM5 8h4.5M14.5 8H19"/>')}<span>${esc(L.gizmoSnap)}</span></button>` +
    `<span class="gz-sep"></span>` +
    `<button type="button" class="gz-btn${O.sym !== 'off' ? ' on' : ''}" id="ps-sym-btn" aria-haspopup="menu" aria-expanded="false" aria-label="${esc(L.symLabel)}" data-tip-title="${esc(L.symLabel)}${symBadge ? ` (${symBadge})` : ''}" data-tip-desc="${esc(L.symTip)}">${lineIcon('<path d="M12 3v18" stroke-dasharray="2.5 3"/><path d="M8.5 7L3.5 17h5zM15.5 7l5 10h-5z"/>')}<span>${esc(L.symLabel)}</span>${symBadge ? `<span class="gz-badge">${esc(symBadge)}</span>` : ''}${chev}</button>` +
    `<button type="button" class="gz-btn" id="ps-env-btn" aria-haspopup="menu" aria-expanded="false" aria-label="${esc(L.overlaysShort)}" data-tip-title="${esc(L.displayHeading)}" data-tip-desc="${esc(L.psEnvTip)}">${lineIcon('<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>')}<span>${esc(L.overlaysShort)}</span>${chev}</button>`;

  for (const b of bar.querySelectorAll('[data-gzlock]')) b.onclick = () => toggleAxisLock(b.dataset.gzlock);
  $('gz-space').onclick = toggleGizmoSpace;
  $('gz-snap').onclick = toggleGizmoSnap;
  $('ps-sym-btn').onclick = toggleSymPop;
  $('ps-env-btn').onclick = toggleEnvPop;
}

function toggleAxisLock(ax) {
  if (act && act.gz && act.gz.modal) {
    setModalGrabAxis(ax, false);
    return;
  }
  GIZMO.lock = GIZMO.lock === ax ? null : ax;
  if (GIZMO.lock && tool !== 'sel') setTool('sel');
  buildGizmoBar();
  draw(1);
}

function setGizmoMode(m) {
  GIZMO.mode = m;
  if (tool !== 'sel') setTool('sel');
  closeBasicFlyout();
  refreshTools();
  draw(1);
}
function toggleGizmoSpace() {
  GIZMO.space = GIZMO.space === 'world' ? 'local' : 'world';
  buildGizmoBar();
  draw(1);
}
function toggleGizmoSnap() {
  GIZMO.snap = !GIZMO.snap;
  buildGizmoBar();
  draw(1);
}

/** What the handles hold: 1+ road control points (centroid Move arrows), a single object, a Parent (moving its children live), or a multi-selection. */
function gizTarget() {
  if (tool !== 'sel' || PL) return null;
  const pts = activePointSels();
  if (pts.length) return { pts };
  if (OPS.S.ed || chosen().some((s) => objOf(s).lock)) return null;
  const l = multi();
  if (l) return { set: l };
  if (sel?.it) {
    if (activeCamId === sel.it.id) return null;
    if (withKids([{ it: sel.it }]).length > 1) return { set: [{ it: sel.it }] };
    return { it: sel.it };
  }
  return sel?.r && !sel.f ? { set: [sel] } : null;
}
function setFrame(set) {
  const gz = act?.gz?.h ? act.gz : null, m = gz?.m;
  // 'auto': a parent by its own point, several objects by their middle. The other two hold everything by one or by the other.
  const singleParent = set.length === 1 && set[0].it && GIZMO.at !== 'center' ? set[0].it : null, byLast = GIZMO.at === 'pivot' && !singleParent && sel;
  let c;
  if (gz) {
    c = [gz.O0[0] + (m?.dx || 0), gz.O0[1] + (m?.dy || 0), gz.O0[2] + (m?.dz || 0)];
  } else if (singleParent) {
    const p = pos(singleParent), z0 = itemZ(singleParent);
    const tall = ['bldg', 'mount', 'grandstand', 'crane', 'lighttower', 'gate', 'garage', 'fueltank', 'blockout', 'waterfall', 'cave', 'mineshaft', 'vfx_tornado'].includes(singleParent.t);
    const lift = D3 ? (singleParent.t === 'cam_pin' ? singleParent.h ?? 18 : tall ? Math.min((singleParent.h || 16) * 0.3, 14) : singleParent.t === 'group' ? 1.5 : 2.2) : 0;
    c = [p.x, p.y, z0 + lift];
  } else {
    c = MOV.center(GIZMO.at === 'center' ? withKids(set) : set);
    if (byLast) { const p = objPivot(sel); c = [p.x, p.y, p.z]; }
    if (D3) c = [c[0], c[1], c[2] + 1.5];
  }
  let q0 = toScr(c);
  if (!gz && !singleParent) {
    // With the middle out of sight the handles stand on the nearest part that can be seen.
    if (!q0 || q0[0] < 40 || q0[1] < 40 || q0[0] > VW - 40 || q0[1] > VH - 40) {
      let d = 1e18;
      for (const s of set) for (const p of s.r ? s.r.pts : [[pos(s.it).x, pos(s.it).y, itemZ(s.it)]]) { const q = toScr(p), e = q ? hyp(q[0] - VW / 2, q[1] - VH / 2) : 1e18; if (e < d) { d = e; c = [p[0], p[1], p[2] + 0.5]; } }
    }
    q0 = toScr(c);
  }
  if (!q0) return null;
  const L = D3 ? clamp((QV.on ? 64 : 82) / Math.max(q0[2], 0.04), 8, 220) : clamp(70 / Math.max(view.k, 0.06), 8, 260);
  const ang = singleParent && GIZMO.space === 'local' ? pos(singleParent).a : 0;
  const ca = Math.cos(ang), sa = Math.sin(ang);
  return {
    set, it: null, parentIt: singleParent, O: c, q0, L,
    ax: [ca, sa, 0], ay: [-sa, ca, 0], az: [0, 0, 1],
    noScale: set.some((s) => s.r),
  };
}
function gizmoFrame(T) {
  if (!T) return null;
  if (D3 && !CAM) cam();
  if (T.pts && T.pts.length) {
    let cx_ = 0, cy_ = 0, cz_ = 0, cnt = 0;
    for (const pt of T.pts) {
      if (!pt.r || !pt.r.pts[pt.i]) continue;
      const p = OPS.pp({ r: pt.r.id, i: pt.i, k: pt.k || 'c' });
      cx_ += p.x; cy_ += p.y; cz_ += p.z; cnt++;
    }
    if (!cnt) return null;
    const O_ = [cx_ / cnt, cy_ / cnt, cz_ / cnt + (D3 ? 0.5 : 0)];
    const q0 = D3 ? proj(O_[0], O_[1], O_[2]) : [sx(O_[0]), sy(O_[1]), view.k];
    if (!q0) return null;
    const L = D3 ? clamp((QV.on ? 64 : 82) / Math.max(q0[2], 0.04), 8, 220) : clamp(64 / Math.max(view.k, 0.06), 8, 260);
    return {
      pts: T.pts, O: O_, q0, L,
      ax: [1, 0, 0], ay: [0, 1, 0], az: [0, 0, 1],
      mode: 'move', noScale: true, noRot: true,
    };
  }
  if (T.set) return setFrame(T.set);
  const it = T.it;
  const p = pos(it);
  const z0 = itemZ(it);
  const tall = ['bldg', 'mount', 'grandstand', 'crane', 'lighttower', 'gate', 'garage', 'fueltank', 'blockout', 'waterfall', 'cave', 'mineshaft', 'vfx_tornado'].includes(it.t);
  const lift = D3 ? (it.t === 'cam_pin' ? it.h ?? 18 : tall ? Math.min((it.h || 16) * 0.3, 14) : it.t === 'group' ? 1.5 : 2.2) : 0;
  const O_ = [p.x, p.y, z0 + lift];
  const q0 = D3 ? proj(O_[0], O_[1], O_[2]) : [sx(O_[0]), sy(O_[1]), view.k];
  if (!q0) return null;
  const L = D3 ? clamp((QV.on ? 64 : 82) / Math.max(q0[2], 0.04), 8, 220) : clamp(70 / Math.max(view.k, 0.06), 8, 260);
  const ang = GIZMO.space === 'local' ? p.a : 0;
  const ca = Math.cos(ang), sa = Math.sin(ang);
  return {
    it, O: O_, q0, L, noScale: it.t === 'cam_pin',
    ax: [ca, sa, 0],
    ay: [-sa, ca, 0],
    az: [0, 0, 1],
  };
}

const add3s = (o, a, s) => [o[0] + a[0] * s, o[1] + a[1] * s, o[2] + a[2] * s];
const toScr = (pt) => (D3 ? proj(pt[0], pt[1], pt[2]) : [sx(pt[0]), sy(pt[1]), view.k]);

function segDist2D(px, py, x1, y1, x2, y2) {
  const dx = x2 - x1, dy = y2 - y1, l2 = dx * dx + dy * dy;
  if (l2 < 1e-6) return hyp(px - x1, py - y1);
  const tt = clamp(((px - x1) * dx + (py - y1) * dy) / l2, 0, 1);
  return hyp(px - (x1 + dx * tt), py - (y1 + dy * tt));
}

function ptInPoly2D(px, py, pts) {
  let inside_ = false;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const xi = pts[i][0], yi = pts[i][1], xj = pts[j][0], yj = pts[j][1];
    if (((yi > py) !== (yj > py)) && px < ((xj - xi) * (py - yi)) / (yj - yi + 1e-9) + xi) inside_ = !inside_;
  }
  return inside_;
}

function rayAxisT(E, D, O_, A) {
  const w0 = [O_[0] - E[0], O_[1] - E[1], O_[2] - E[2]];
  const a = dot3(A, A), b = dot3(A, D), c_ = dot3(D, D), d = dot3(A, w0), e_ = dot3(D, w0);
  const denom = a * c_ - b * b;
  if (Math.abs(denom) < 1e-6) return null;
  return (b * e_ - c_ * d) / denom;
}

function rayPlaneHit(E, D, O_, N) {
  const den = dot3(D, N);
  if (Math.abs(den) < 1e-4) return null;
  const s = dot3([O_[0] - E[0], O_[1] - E[1], O_[2] - E[2]], N) / den;
  if (s <= 0 || s > (CAM ? CAM.F * 2 : 20000)) return null;
  return [E[0] + D[0] * s, E[1] + D[1] * s, E[2] + D[2] * s];
}

/** Where a camera looks: h along the ground, r to its right, f straight through the lens. */
function camAxes(c, rot = c.rot || 0, pitch = c.pitch ?? 24) {
  const a = (rot * Math.PI) / 180, p = (pitch * Math.PI) / 180, h = [Math.cos(a), Math.sin(a), 0];
  return { h, r: [Math.sin(a), -Math.cos(a), 0], f: [h[0] * Math.cos(p), h[1] * Math.cos(p), -Math.sin(p)] };
}
function gizmoHandles(f) {
  const handles = [];
  // Roads have no size of their own to pull, so they are moved in the scale mode too; single points always show pure Move handles.
  const mode = f.mode || (f.noScale && GIZMO.mode === 'scale' ? 'move' : GIZMO.mode);
  const { O: O_, ax, ay, az, L, q0 } = f;
  const showMove = mode === 'move' || mode === 'all';
  const showRot = !f.noRot && (mode === 'rotate' || mode === 'all');
  const showScale = !f.noScale && mode === 'scale';

  // Plane move squares
  if (showMove) {
    const planes = mode === 'move' && D3
      ? [['pxy', ax, ay, az, '#ffd34d'], ['pxz', ax, az, ay, '#ff77aa'], ['pyz', ay, az, ax, '#5ce6ff']]
      : [['pxy', ax, ay, az, '#ffd34d']];
    const p0 = 0.24 * L, p1 = 0.44 * L;
    for (const [id, u, v, n, col] of planes) {
      const c1 = toScr(add3s(add3s(O_, u, p0), v, p0));
      const c2 = toScr(add3s(add3s(O_, u, p1), v, p0));
      const c3 = toScr(add3s(add3s(O_, u, p1), v, p1));
      const c4 = toScr(add3s(add3s(O_, u, p0), v, p1));
      if (c1 && c2 && c3 && c4) handles.push({ id, kind: 'plane', poly: [c1, c2, c3, c4], n, col });
    }
  }

  // Rotation ring (XY horizontal plane around Z)
  if (showRot) {
    const rR = (mode === 'rotate' ? 0.9 : 0.74) * L;
    const pts = [];
    for (let k = 0; k <= 40; k++) {
      const a = (TAU * k) / 40;
      const wp = [O_[0] + Math.cos(a) * rR, O_[1] + Math.sin(a) * rR, O_[2]];
      const sp = toScr(wp);
      if (sp) pts.push(sp);
    }
    if (pts.length > 6) handles.push({ id: 'rz', kind: 'rot', pts, rR, col: GZ_COL.rot, hi: GZ_COL.rotHi });
  }

  // Axis arrows (Move) or cubes (Scale)
  if (showMove || showScale) {
    const axes = D3
      ? [['x', ax, GZ_COL.x, GZ_COL.xHi, 'X'], ['y', ay, GZ_COL.y, GZ_COL.yHi, 'Y'], ['z', az, GZ_COL.z, GZ_COL.zHi, 'Z']]
      : [['x', ax, GZ_COL.x, GZ_COL.xHi, 'X'], ['y', ay, GZ_COL.y, GZ_COL.yHi, 'Y']];
    for (const [ak, vec, col, hi, lbl] of axes) {
      const tipW = add3s(O_, vec, L);
      const tipS = toScr(tipW);
      if (!tipS || (showScale && f.set)) continue;
      const depth = D3 ? dot3([tipW[0] - CAM.e[0], tipW[1] - CAM.e[1], tipW[2] - CAM.e[2]], CAM.f) : 0;
      handles.push({
        id: (showScale ? 's' : 'm') + ak,
        kind: showScale ? 'scale' : 'move',
        axisKey: ak,
        vec,
        p0: q0,
        p1: tipS,
        col,
        hi,
        lbl,
        depth,
      });
    }
  }

  // A camera also tilts, and has a dot in front of it to pull onto what it should look at
  if (D3 && f.it?.t === 'cam_pin') {
    const { h, f: fwd } = camAxes(f.it), pts = [], R = L * 0.9;
    if (showRot) {
      for (let k = -17; k <= 18; k++) { const a = (k * 5 * Math.PI) / 180, q = toScr([O_[0] + h[0] * Math.cos(a) * R, O_[1] + h[1] * Math.cos(a) * R, O_[2] - Math.sin(a) * R]); if (q) pts.push(q); }
      if (pts.length > 6) handles.push({ id: 'rp', kind: 'pitch', pts, rR: R });
    }
    const q = toScr(add3s(O_, fwd, L * 1.3));
    if (q) handles.push({ id: 'aim', kind: 'aim', pt: q, r: 7 });
  }

  // Uniform Scale handle (center diamond in 'scale', diagonal lime cube in 'all')
  if (f.noScale) return handles;
  if (mode === 'scale') {
    handles.push({ id: 'su', kind: 'scale', axisKey: 'u', pt: q0, r: 10, col: GZ_COL.uni, hi: GZ_COL.uniHi });
  } else if (mode === 'all') {
    const diagW = add3s(add3s(O_, ax, 0.56 * L), ay, 0.56 * L);
    const diagS = toScr(diagW);
    if (diagS) handles.push({ id: 'su', kind: 'scale', axisKey: 'u', pt: diagS, r: 9, col: GZ_COL.uni, hi: GZ_COL.uniHi });
  }

  return handles;
}

function hitGizmo(X, Y) {
  const f = gizmoFrame(gizTarget());
  if (!f) return null;
  const handles = gizmoHandles(f);

  // 1. Uniform scale orb/diamond first
  for (const h of handles) {
    if ((h.id === 'su' || h.id === 'aim') && hyp(X - h.pt[0], Y - h.pt[1]) <= h.r + 5) return { ...h, frame: f };
  }
  // 2. Axis tips & shafts (closest tip/shaft first)
  let bestAxis = null;
  for (const h of handles) {
    if (h.kind !== 'move' && h.kind !== 'scale') continue;
    if (!h.p1) continue;
    const tipD = hyp(X - h.p1[0], Y - h.p1[1]);
    const shaftD = segDist2D(X, Y, h.p0[0], h.p0[1], h.p1[0], h.p1[1]);
    const score = Math.min(tipD - 4, shaftD);
    if ((tipD <= 14 || shaftD <= 9) && (!bestAxis || score < bestAxis.score)) bestAxis = { ...h, frame: f, score };
  }
  if (bestAxis) return bestAxis;

  // 3. Plane squares
  for (const h of handles) {
    if (h.kind === 'plane' && ptInPoly2D(X, Y, h.poly)) return { ...h, frame: f };
  }
  // 4. Rotation ring
  for (const h of handles) {
    if (h.kind !== 'rot' && h.kind !== 'pitch') continue;
    let bestD = 1e9;
    for (let k = 0; k < h.pts.length - 1; k++) {
      bestD = Math.min(bestD, segDist2D(X, Y, h.pts[k][0], h.pts[k][1], h.pts[k + 1][0], h.pts[k + 1][1]));
    }
    if (bestD <= (h.kind === 'pitch' ? 8 : 11)) return { ...h, frame: f };
  }
  return null;
}

/** How far under the horizon of a camera the pointer is, in degrees; null when its ring is seen from the edge. */
function tiltAt(c, O_, X, Y) {
  const A = camAxes(c), D = ray(X, Y);
  if (Math.abs(dot3(D, A.r)) < 0.2 * hyp(...D)) return null;
  const p = rayPlaneHit(cam().e, D, O_, A.r);
  return p && (-Math.atan2(p[2] - O_[2], (p[0] - O_[0]) * A.h[0] + (p[1] - O_[1]) * A.h[1]) * 180) / Math.PI;
}
function startGizmoDrag(gh, e) {
  const f = gh.frame;
  const pts = f.pts && f.pts.length ? f.pts : null;
  const it = pts || f.set ? null : f.it;
  if (f.set) KID = null;
  const h = f.set ? MOV.begin(f.set, f.parentIt ? undefined : f.O) : null;
  const ptRefs = pts ? pts.map((pt) => ({ r: pt.r.id, i: pt.i, k: pt.k || 'c' })) : null;
  const ptMs = ptRefs ? OPS.grab(ptRefs, O.ptSoft ? O.zsoft : 0, 0, false) : null;
  const p = it && pos(it);
  const snap = it && {
    x: p.x, y: p.y, zOff: it.zOff, rot: it.rot || 0,
    size: it.size, w: it.w, d: it.d, h: it.h, wallH: it.wallH,
    r: it.r, s: it.s, side: it.side, pitch: it.pitch, dist: it.dist, eye: it.t === 'cam_pin' ? lensZ(it) : 0,
  };
  let t0 = null, p0 = null, ang0 = 0;
  if (D3) {
    const c = cam(), E = c.e, D = ray(e.offsetX, e.offsetY);
    if (gh.kind === 'move' || (gh.kind === 'scale' && gh.axisKey !== 'u')) {
      t0 = rayAxisT(E, D, f.O, gh.vec);
    } else if (gh.kind === 'plane') {
      p0 = rayPlaneHit(E, D, f.O, gh.n);
    } else if (gh.kind === 'rot') {
      const hp = rayPlaneHit(E, D, f.O, [0, 0, 1]);
      ang0 = hp ? Math.atan2(hp[1] - f.O[1], hp[0] - f.O[0]) : Math.atan2(e.offsetY - f.q0[1], e.offsetX - f.q0[0]);
    } else if (gh.kind === 'pitch') ang0 = tiltAt(it, f.O, e.offsetX, e.offsetY);
  } else {
    const mx = wx(e.offsetX), my = wy(e.offsetY);
    if (gh.kind === 'move' || (gh.kind === 'scale' && gh.axisKey !== 'u')) {
      t0 = gh.axisKey === 'z' ? 0 : (mx - f.O[0]) * gh.vec[0] + (my - f.O[1]) * gh.vec[1];
    } else if (gh.kind === 'plane') {
      p0 = [mx, my, 0];
    } else if (gh.kind === 'rot') {
      ang0 = Math.atan2(my - f.O[1], mx - f.O[0]);
    }
  }
  act = {
    gz: {
      it, h, pts, ptRefs, ptMs, id: gh.id, kind: gh.kind, axisKey: gh.axisKey, vec: gh.vec, n: gh.n,
      O0: [...f.O], L0: f.L, q0: f.q0, snap, t0, p0, ang0,
      X0: e.offsetX, Y0: e.offsetY, mv: 0, deltaDeg: 0, readout: '',
      modal: !!gh.modal, typed: '',
    },
  };
  GIZMO.hover = gh.id;
}

function axisVecFor(f, ax, spaceMode) {
  if (ax === 'z') return [0, 0, 1];
  const refIt = f.it || f.parentIt;
  if (spaceMode === 'local' && refIt) {
    const p = pos(refIt);
    const ca = Math.cos(p.a), sa = Math.sin(p.a);
    return ax === 'x' ? [ca, sa, 0] : [-sa, ca, 0];
  }
  return ax === 'x' ? [1, 0, 0] : [0, 1, 0];
}

/** The plane a free move slides on: the ground, or the upright plane that faces a level side view. */
function freePlane() {
  const f = D3 ? camBasis(yaw, pit).f : null;
  if (!f || Math.abs(f[2]) > 0.12) return { id: 'pxy', axisKey: 'xy', n: [0, 0, 1] };
  return Math.abs(f[1]) > Math.abs(f[0]) ? { id: 'pxz', axisKey: 'xz', n: [0, 1, 0] } : { id: 'pyz', axisKey: 'yz', n: [1, 0, 0] };
}

function setHandles(at_) { GIZMO.at = at_; draw(1); }
function startAxisLockedDrag(axis, ptrEv, modal = true) {
  const f = gizmoFrame(gizTarget());
  if (!f) return;
  const ev = ptrEv || { offsetX: lastPtr.X, offsetY: lastPtr.Y, shiftKey: false };
  const isPlane = !axis;
  const vec = axis ? axisVecFor(f, axis, GIZMO.space) : null;
  const gh = isPlane
    ? { id: 'pxy', kind: 'plane', axisKey: 'xy', n: [0, 0, 1], frame: f, modal }
    : { id: 'm' + axis, kind: 'move', axisKey: axis, vec, frame: f, modal };
  if (isPlane) Object.assign(gh, freePlane());
  startGizmoDrag(gh, ev);
  if (modal) {
    act.gz.axisSpace = GIZMO.space;
    const axLbl = axis ? axis.toUpperCase() : null;
    act.gz.readout = axLbl ? `🔒 ${axLbl} · 0 ${currentLang === 'ka' ? 'მ' : 'm'}` : 'G · ' + gh.axisKey.toUpperCase();
    $('stat').textContent = t().gizmoModalHint(axLbl);
    cv.style.cursor = 'move';
    buildGizmoBar();
    draw(1);
  }
}

function startModalGrab(axis = null) {
  if (!activePointSels().length && (!keyOf(sel) || OPS.S.ed)) {
    toast('info', t().gizmoNeedSel, 2200);
    return;
  }
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  if (act && act.gz && act.gz.modal) {
    if (axis) setModalGrabAxis(axis, false);
    else setModalGrabAxis(null, false);
    return;
  }
  startAxisLockedDrag(axis, { offsetX: lastPtr.X, offsetY: lastPtr.Y, shiftKey: false }, true);
}

/** Puts what is held back to where it was. */
function gzRestore(gz) {
  if (gz.pts) { OPS.moveBy(gz.ptMs, 0, 0, 0); syncStripBar(); syncPointInspectorLive(); }
  else if (gz.h) { MOV.cancel(gz.h); gz.m = null; }
  else restoreItemSnap(gz.it, gz.snap);
}
const gzLive = (gz) => {
  if (gz.pts) { syncStripBar(); syncPointInspectorLive(); }
  else if (gz.it) syncInspectorLiveNumbers(gz.it);
  else if (gz.h?.set?.length === 1 && gz.h.set[0].it) syncInspectorLiveNumbers(gz.h.set[0].it);
  else syncSetNumbers();
};
function restoreItemSnap(it, sn) {
  it.x = sn.x; it.y = sn.y; it.rot = sn.rot;
  if (sn.zOff === undefined) delete it.zOff; else it.zOff = sn.zOff;
  if (sn.h === undefined) delete it.h; else it.h = sn.h;
  if (sn.r === undefined) { delete it.r; delete it.s; delete it.side; }
  else { it.r = sn.r; it.s = sn.s; it.side = sn.side; }
  if (it.t === 'mount' || it.t === 'arena') landOld = true;
}

function setModalGrabAxis(ax, shiftPlane = false) {
  if (!act || !act.gz || !act.gz.modal) return;
  const gz = act.gz;
  gzRestore(gz);
  gz.typed = '';
  const f = gizmoFrame(gz.pts ? { pts: gz.pts } : gz.h ? { set: gz.h.set } : { it: gz.it });
  if (!f) return;

  if (!ax) {
    gz.kind = 'plane'; gz.vec = null; Object.assign(gz, freePlane());
    if (D3) { const c = cam(); gz.p0 = rayPlaneHit(c.e, ray(lastPtr.X, lastPtr.Y), gz.O0, gz.n); }
    else gz.p0 = [wx(lastPtr.X), wy(lastPtr.Y), 0];
    $('stat').textContent = t().gizmoModalHint(null);
  } else if (shiftPlane) {
    // Shift+X -> YZ plane, Shift+Y -> XZ plane, Shift+Z -> XY plane
    const planeMap = { x: ['pyz', [1, 0, 0], 'YZ'], y: ['pxz', [0, 1, 0], 'XZ'], z: ['pxy', [0, 0, 1], 'XY'] };
    const [pid, nVec, lbl] = planeMap[ax];
    gz.kind = 'plane'; gz.id = pid; gz.axisKey = lbl.toLowerCase(); gz.vec = null; gz.n = nVec;
    if (D3) { const c = cam(); gz.p0 = rayPlaneHit(c.e, ray(lastPtr.X, lastPtr.Y), gz.O0, gz.n); }
    else gz.p0 = [wx(lastPtr.X), wy(lastPtr.Y), 0];
    $('stat').textContent = t().gizmoModalHint(lbl);
  } else {
    // Pressing the same axis twice toggles World <-> Local (Blender G-X-X!)
    if (gz.kind === 'move' && gz.axisKey === ax && ax !== 'z') {
      gz.axisSpace = gz.axisSpace === 'world' ? 'local' : 'world';
    } else {
      gz.axisSpace = GIZMO.space;
    }
    gz.kind = 'move'; gz.id = 'm' + ax; gz.axisKey = ax;
    gz.vec = axisVecFor(f, ax, gz.axisSpace);
    gz.n = null;
    if (D3) { const c = cam(); gz.t0 = rayAxisT(c.e, ray(lastPtr.X, lastPtr.Y), gz.O0, gz.vec); }
    else gz.t0 = ax === 'z' ? 0 : (wx(lastPtr.X) - gz.O0[0]) * gz.vec[0] + (wy(lastPtr.Y) - gz.O0[1]) * gz.vec[1];
    gz.X0 = lastPtr.X; gz.Y0 = lastPtr.Y;
    const spTag = gz.axisSpace === 'local' && ax !== 'z' ? ` (${t().gizmoLocal})` : '';
    $('stat').textContent = t().gizmoModalHint(ax.toUpperCase() + spTag);
  }
  GIZMO.hover = gz.id;
  gzLive(gz);
  buildGizmoBar();
  draw();
}

function applyModalTypedDelta() {
  if (!act || !act.gz || !act.gz.modal) return;
  const gz = act.gz, it = gz.it, sn = gz.snap;
  const val = parseFloat(gz.typed);
  const unit = currentLang === 'ka' ? 'მ' : 'm';
  const axLbl = gz.axisKey ? gz.axisKey.toUpperCase() : 'X';
  if (!Number.isFinite(val)) {
    gzRestore(gz);
    gz.readout = `🔒 ${axLbl} · ${gz.typed || '0'} ${unit}`;
    gzLive(gz);
    draw();
    return;
  }
  gz.mv = 1;
  const r1 = (v) => Math.round(v * 10) / 10;
  if (gz.pts) {
    const v = gz.vec || [1, 0, 0];
    OPS.moveBy(gz.ptMs, r1(v[0] * val), r1(v[1] * val), r1(v[2] * val));
    landOld = true;
  } else if (gz.h) {
    const v = gz.vec || [1, 0, 0];
    gz.m = { dx: v[0] * val, dy: v[1] * val, dz: v[2] * val };
    MOV.apply(gz.h, gz.m);
  } else if (it.t === 'cam_pin') {
    const v = gz.vec || [1, 0, 0];
    putCamera(it, sn.x + v[0] * val, sn.y + v[1] * val, sn.eye + v[2] * val);
  } else if (gz.kind === 'move' && gz.axisKey === 'z') {
    if (it.t === 'arena') { it.h = r1(clamp((sn.h ?? 0) + val, -30, 140)); landOld = true; }
    else { const nz = r1(clamp((sn.zOff || 0) + val, -40, 220)); if (Math.abs(nz) < 0.05) delete it.zOff; else it.zOff = nz; }
  } else {
    const v = gz.vec || [1, 0, 0];
    if (it.r) free(it);
    it.x = r1(sn.x + v[0] * val);
    it.y = r1(sn.y + v[1] * val);
    if (it.t === 'mount' || it.t === 'arena') landOld = true;
  }
  gz.readout = `🔒 ${axLbl} · ${val >= 0 ? '+' : ''}${gz.typed} ${unit}`;
  gzLive(gz);
  draw();
}

function confirmModalGrab() {
  if (!act || !act.gz || !act.gz.modal) return;
  const gz = act.gz;
  act = null;
  GIZMO.hover = null;
  cv.style.cursor = 'default';
  if (gz.mv && gz.pts) {
    const roadIds = new Set(gz.pts.map((p) => p.r.id));
    for (const id of roadIds) { const pr = byId(id); if (pr && isWet(pr)) pr.hz = true; }
    if (gz.kind !== 'move' || gz.axisKey !== 'z') {
      OPS.S.psel = gz.ptRefs.map((q) => ({ ...q }));
      OPS.settle(gz.ptMs.map((x) => x.r));
      setRoadPoints(OPS.S.psel.map((q) => ({ r: byId(q.r), i: q.i, k: q.k || 'c' })));
      RTL.allBridges();
    }
    landOld = true;
    commit();
  } else if (gz.mv && gz.h) {
    KID = null;
    MOV.end(gz.h);
  } else if (gz.mv) {
    if (gz.it.t === 'mount' || gz.it.t === 'arena') landOld = true;
    commit();
  }
  buildGizmoBar();
  panel();
  draw();
}

function cancelModalGrab() {
  if (!act || !act.gz || !act.gz.modal) return;
  const gz = act.gz;
  gzRestore(gz);
  act = null;
  GIZMO.hover = null;
  cv.style.cursor = 'default';
  gzLive(gz);
  buildGizmoBar();
  panel();
  draw();
}

function applyGizmoScale(it, snap, axis, factor) {
  const rd = (v, mn, mx) => Math.round(clamp(v, mn, mx) * 10) / 10;
  const o = IT[it.t];
  if (axis === 'u') {
    if (snap.size != null) it.size = rd(snap.size * factor, 2, 500);
    if (snap.w != null) it.w = rd(snap.w * factor, 2, 460);
    if (snap.d != null) it.d = rd(snap.d * factor, 2, 460);
    if (snap.h != null && it.t !== 'arena') it.h = rd(snap.h * factor, 1, 240);
    if (it.t === 'arena' && snap.wallH != null && snap.wallH > 0) it.wallH = rd(snap.wallH * factor, 0, 50);
  } else if (axis === 'x') {
    if (it.t === 'arena' && it.shape !== 'rect') it.size = rd(snap.size * factor, 30, 500);
    else if (snap.w != null || o.f?.includes('w')) it.w = rd((snap.w ?? o.w ?? snap.size ?? 20) * factor, 2, 460);
    else if (snap.size != null) it.size = rd(snap.size * factor, 2, 500);
  } else if (axis === 'y') {
    if (it.t === 'arena' && it.shape !== 'rect') it.size = rd(snap.size * factor, 30, 500);
    else if (snap.d != null || o.f?.includes('d')) it.d = rd((snap.d ?? o.d ?? snap.size ?? 20) * factor, 2, 460);
    else if (snap.w != null) it.w = rd(snap.w * factor, 2, 460);
    else if (snap.size != null) it.size = rd(snap.size * factor, 2, 500);
  } else if (axis === 'z') {
    if (it.t === 'arena') it.wallH = rd(Math.max(snap.wallH || 8, 2) * factor, 0, 50);
    else if (snap.h != null || o.f?.includes('h')) it.h = rd(Math.max(snap.h ?? o.h ?? 10, 2) * factor, 1, 240);
    else if (snap.size != null) it.size = rd(snap.size * factor, 2, 500);
  }
}

function syncPointInspectorLive() {
  const pts = activePointSels();
  if (!pts.length) return;
  const setV = (id, v) => {
    const el = $(id);
    if (el && document.activeElement !== el && Number.isFinite(v)) el.value = Math.round(v * 100) / 100;
  };
  if (pts.length === 1) {
    const p = pts[0].r.pts[pts[0].i];
    if (!p) return;
    setV('ptx', p[0]);
    setV('pty', p[1]);
    setV('ptz', p[2]);
    setV('ptw', p[3]);
    setV('pth', p[2]);
  } else {
    const avgZ = pts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / pts.length;
    const avgW = pts.reduce((a, q) => a + q.r.pts[q.i][3], 0) / pts.length;
    setV('pt-avgz', avgZ);
    setV('pt-dz', avgZ - multiPtBase.z0);
    setV('ptw', avgW);
    setV('pth', avgZ);
  }
}

function syncInspectorLiveNumbers(it) {
  const setV = (id, v) => {
    const el = $(id);
    if (el && document.activeElement !== el && Number.isFinite(v)) el.value = Math.round(v * 10) / 10;
    const rng = document.querySelector(`[data-for="${id}"]`);
    if (rng && Number.isFinite(v)) rng.value = v;
  };
  const p = pos(it);
  setV('ix', p.x);
  setV('iy', p.y);
  setV('iz', it.t === 'arena' ? (it.h ?? 0) : (it.zOff || 0));
  setV('irot', it.rot || 0);
  if (it.t === 'cam_pin') setV('ipitch', it.pitch ?? 24);
  if (it.size != null) setV('isz', it.size);
  if (it.w != null) setV('iw', it.w);
  if (it.d != null) setV('id', it.d);
  if (it.h != null) setV('ih', it.h);
  if (it.wallH != null) setV('iwh', it.wallH);
}

/** How far a handle was pulled since it was taken: metres, degrees, or a factor. */
function gzDelta(gz, e, step) {
  const o = { d: 0, dx: 0, dy: 0, dz: 0, deg: 0, f: 1 }, X = e.offsetX, Y = e.offsetY, near_ = (v) => (step ? Math.round(v) : v);
  const flat = (n) => (D3 ? rayPlaneHit(cam().e, ray(X, Y), gz.O0, n) : [wx(X), wy(Y), 0]);
  const along = () => {
    if (D3) { const q = rayAxisT(cam().e, ray(X, Y), gz.O0, gz.vec); return q != null && gz.t0 != null ? q - gz.t0 : 0; }
    if (gz.axisKey === 'z') return (gz.Y0 - Y) / Math.max(view.k, 0.25);
    return gz.t0 != null ? (wx(X) - gz.O0[0]) * gz.vec[0] + (wy(Y) - gz.O0[1]) * gz.vec[1] - gz.t0 : 0;
  };
  if (gz.kind === 'pitch' || gz.kind === 'aim') return o;
  if (gz.kind === 'move') { o.d = near_(along()); o.dx = gz.vec[0] * o.d; o.dy = gz.vec[1] * o.d; o.dz = gz.vec[2] * o.d; }
  else if (gz.kind === 'plane') { const p = flat(gz.n); if (p && gz.p0) { o.dx = near_(p[0] - gz.p0[0]); o.dy = near_(p[1] - gz.p0[1]); o.dz = near_(p[2] - gz.p0[2]); } }
  else if (gz.kind === 'rot') {
    const p = flat([0, 0, 1]), a = p ? Math.atan2(p[1] - gz.O0[1], p[0] - gz.O0[0]) : Math.atan2(Y - gz.q0[1], X - gz.q0[0]);
    o.deg = wrapDeg(((a - gz.ang0) * 180) / Math.PI);
  } else {
    o.f = gz.axisKey === 'u' ? clamp(1 + (X - gz.X0 - (Y - gz.Y0)) / 120, 0.2, 5.5) : clamp(1 + along() / Math.max(gz.L0 * 0.72, 12), 0.15, 5.5);
    if (step) o.f = Math.max(0.2, Math.round(o.f * 10) / 10);
  }
  return o;
}

/** A camera pulled by its handles keeps its height above sea level, whatever the ground under it does. */
function dragCamera(gz, e, q, step) {
  const it = gz.it, sn = gz.snap;
  gz.readout = '';
  if (gz.kind === 'aim') {
    const p = pick3(e.offsetX, e.offsetY), P = p.hit ? [p.x, p.y, p.z] : add3s(cam().e, ray(e.offsetX, e.offsetY), 400);
    aimCamera(it, P, gz.O0);
    gz.readout = `◎ ${Math.round(it.rot)}° / ${Math.round(it.pitch)}° · ${m0(it.dist)}`;
  } else if (gz.kind === 'pitch') {
    const a = tiltAt(it, gz.O0, e.offsetX, e.offsetY), v = (sn.pitch ?? 24) + (a != null && gz.ang0 != null ? wrapDeg(a - gz.ang0) : (e.offsetY - gz.Y0) * 0.4);
    it.pitch = Math.round(clamp(step ? Math.round(v / 15) * 15 : v, -85, 90) * 10) / 10;
    gz.readout = `∠ ${Math.round(it.pitch)}°`;
  } else putCamera(it, sn.x + q.dx, sn.y + q.dy, sn.eye + q.dz);
}
function dragGizmo(e) {
  const gz = act.gz, it = gz.it, sn = gz.snap, step = GIZMO.snap || e.shiftKey, unit = t().unitM;
  const r1 = (v) => Math.round(v * 10) / 10, sg = (v) => (v >= 0 ? '+' : '') + v, lock = gz.modal ? '🔒 ' : '';
  const q = gzDelta(gz, e, step);
  gz.mv = 1;
  const moved = gz.kind === 'move' ? `${lock}Δ${gz.axisKey.toUpperCase()} ${sg(r1(q.d))} ${unit}` : `Δ ${r1(q.dx)}, ${r1(q.dy)}${gz.id === 'pxy' ? '' : ', ' + r1(q.dz)} ${unit}`;
  if (gz.pts) {
    const dx = r1(q.dx), dy = r1(q.dy), dz = r1(q.dz);
    OPS.moveBy(gz.ptMs, dx, dy, dz);
    const seenR = new Set();
    for (const pt of gz.pts) {
      const pr = pt.r;
      if (seenR.has(pr.id)) continue;
      seenR.add(pr.id);
      if (Math.abs(dz) > 0.001) {
        if (isWet(pr)) pr.hz = true;
        landOld = true;
      }
      if (isWet(pr)) {
        for (const f_ of pr.feats) if (isFall(f_)) f_.h = Math.max(0.5, r4(at(pr, f_.a).z - at(pr, f_.b).z));
      }
    }
    gz.readout = gz.pts.length > 1 ? `${t().ptMultiBadge(gz.pts.length)} · ${moved}` : moved;
    syncStripBar();
    syncPointInspectorLive();
    return;
  }
  if (gz.h) {
    gz.m = { dx: r1(q.dx), dy: r1(q.dy), dz: r1(q.dz), deg: step ? Math.round(q.deg / 15) * 15 : Math.round(q.deg), f: q.f };
    MOV.apply(gz.h, gz.m);
    gz.deltaDeg = gz.m.deg;
    gz.readout = gz.kind === 'rot' ? `↻ ${sg(gz.m.deg)}°` : gz.kind === 'scale' ? `×${q.f.toFixed(2)}` : moved;
    if (gz.h.set.length === 1 && gz.h.set[0].it) syncInspectorLiveNumbers(gz.h.set[0].it);
    else syncSetNumbers();
    return;
  }
  if (it.t === 'cam_pin' && gz.kind !== 'rot') { dragCamera(gz, e, q, step); gz.readout ||= moved; syncInspectorLiveNumbers(it); return; }
  const lift = (dz) => {
    if (it.t === 'arena') { it.h = r1(clamp((sn.h ?? 0) + dz, -30, 140)); return; }
    const nz = r1(clamp((sn.zOff || 0) + dz, -40, 220));
    if (Math.abs(nz) < 0.05) delete it.zOff; else it.zOff = nz;
  };
  if (gz.kind === 'move') {
    if (gz.axisKey === 'z') lift(q.d);
    else { if (it.r) free(it); it.x = r1(sn.x + q.dx); it.y = r1(sn.y + q.dy); }
    gz.readout = moved;
  } else if (gz.kind === 'plane') {
    if (it.r && (Math.abs(q.dx) > 0.01 || Math.abs(q.dy) > 0.01)) free(it);
    it.x = r1(sn.x + q.dx); it.y = r1(sn.y + q.dy);
    if (Math.abs(q.dz) > 0.01) lift(q.dz);
    gz.readout = gz.id === 'pxy' ? `X ${it.x} · Y ${it.y} ${unit}` : moved;
  } else if (gz.kind === 'rot') {
    const rot = step ? Math.round((sn.rot + q.deg) / 15) * 15 : sn.rot + q.deg;
    it.rot = r1(mod(rot, 360));
    gz.deltaDeg = rot - sn.rot;
    gz.readout = `↻ ${Math.round(it.rot)}° (${sg(Math.round(gz.deltaDeg))}°)`;
  } else if (gz.kind === 'scale') {
    applyGizmoScale(it, sn, gz.axisKey, q.f);
    gz.readout = `${gz.axisKey === 'u' ? 'XYZ' : gz.axisKey.toUpperCase()} ×${q.f.toFixed(2)}`;
  }
  if (gz.kind !== 'rot' && (it.t === 'mount' || it.t === 'arena')) landOld = true;
  syncInspectorLiveNumbers(it);
}

/** The grid covers the map itself, or 600 × 600 m around the origin for a map without a size. */
function gridSpan() {
  const ex = doc.size ? doc.size.w / 2 : 300, ey = doc.size ? doc.size.h / 2 : 300;
  return { ex, ey, step: [10, 20, 50, 100, 200, 500].find((g) => (2 * Math.max(ex, ey)) / g <= 24) };
}
function paintAxisNames(c) {
  const { ex, ey } = gridSpan(), z = LAND ? LAND.base : 0, gap = Math.max(ex, ey) * 0.02;
  c.save();
  c.font = '700 10.5px "Noto Sans", sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
  for (const [s, col, x, y, up] of [['+X', '#ff5566', ex + gap, 0, 1], ['+Y', '#f1f2f4', 0, ey + gap, 1], ['+Z', '#4da6ff', 0, 0, 50]]) {
    const q = proj(x, y, (up === 50 ? Math.max(groundAt(x, y), z) : z) + up);
    if (q) { c.fillStyle = col; c.fillText(s, q[0], q[1]); }
  }
  c.restore();
}

function paintGizmo(c) {
  const f = gizmoFrame(act?.gz?.pts ? { pts: act.gz.pts } : act?.gz?.h ? { set: act.gz.h.set } : gizTarget());
  if (!f) return;
  const it = f.it || f.parentIt;
  const handles = gizmoHandles(f);
  const activeId = act?.gz ? act.gz.id : GIZMO.hover;
  c.save();

  // Vivid Amber-Gold ring / centroid diamond on selected road control point(s)
  if (f.pts) {
    if (f.pts.length > 1) {
      const r = 7;
      c.save(); c.translate(f.q0[0], f.q0[1]); c.rotate(Math.PI / 4);
      c.fillStyle = '#ffb703'; c.strokeStyle = '#ffffff'; c.lineWidth = 2;
      c.fillRect(-r, -r, r * 2, r * 2); c.strokeRect(-r, -r, r * 2, r * 2);
      c.restore();
    } else {
      c.beginPath(); c.arc(f.q0[0], f.q0[1], 11.5, 0, TAU);
      c.fillStyle = 'rgba(255,183,3,0.22)'; c.fill();
      c.strokeStyle = '#ffb703'; c.lineWidth = 2; c.stroke();
    }
  }

  // Vertical elevation drop-line to terrain/arena surface when elevated (zOff != 0)
  if (D3 && it && it.t !== 'arena' && Math.abs(it.zOff || 0) > 0.2) {
    const p = pos(it), zb = baseItemZ(it), zt = itemZ(it);
    const qb = proj(p.x, p.y, zb), qt = proj(p.x, p.y, zt);
    if (qb && qt) {
      c.strokeStyle = 'rgba(77,166,255,0.72)'; c.lineWidth = 1.6; c.setLineDash([4, 4]);
      c.beginPath(); c.moveTo(qb[0], qb[1]); c.lineTo(qt[0], qt[1]); c.stroke();
      c.setLineDash([]);
      c.beginPath(); c.arc(qb[0], qb[1], 4.5, 0, TAU); c.fillStyle = 'rgba(77,166,255,0.45)'; c.fill();
      c.strokeStyle = '#4da6ff'; c.lineWidth = 1.4; c.stroke();
    }
  }

  // Infinite dashed axis guide rail during active move/scale drag OR persistent Axis Lock
  const guideVec = act?.gz?.vec || (GIZMO.lock ? axisVecFor(f, GIZMO.lock, GIZMO.space) : null);
  const guideAx = act?.gz?.vec ? act.gz.axisKey : GIZMO.lock;
  const guideOrigin = act?.gz?.vec ? act.gz.O0 : f.O;
  if (guideVec) {
    const a = add3s(guideOrigin, guideVec, -500), b = add3s(guideOrigin, guideVec, 500);
    const strong = !!act?.gz?.modal;
    c.strokeStyle = guideAx === 'x'
      ? (strong ? 'rgba(255,77,94,0.88)' : 'rgba(255,77,94,0.45)')
      : guideAx === 'y'
        ? (strong ? 'rgba(255,255,255,0.9)' : 'rgba(255,255,255,0.48)')
        : (strong ? 'rgba(77,166,255,0.88)' : 'rgba(77,166,255,0.45)');
    c.lineWidth = strong ? 2.4 : 1.5;
    c.setLineDash(strong ? [10, 5] : [6, 5]);
    if (D3) { poly3(c, [a, b]); c.stroke(); }
    else { c.beginPath(); c.moveTo(sx(a[0]), sy(a[1])); c.lineTo(sx(b[0]), sy(b[1])); c.stroke(); }
    c.setLineDash([]);
  }

  // 1. Plane move squares
  for (const h of handles) {
    if (h.kind !== 'plane') continue;
    const on = activeId === h.id;
    c.beginPath();
    h.poly.forEach((pt, idx) => (idx ? c.lineTo(pt[0], pt[1]) : c.moveTo(pt[0], pt[1])));
    c.closePath();
    c.fillStyle = on ? h.col + '77' : h.col + '30';
    c.fill();
    c.strokeStyle = on ? '#ffffff' : h.col;
    c.lineWidth = on ? 2 : 1.3;
    c.stroke();
  }

  // 2. Rotate ring + ticks + active sector wedge
  for (const h of handles) {
    if (h.kind !== 'rot') continue;
    const on = activeId === h.id;
    const isFull = GIZMO.mode === 'rotate';
    // Tick marks in full rotate mode
    if (isFull) {
      c.strokeStyle = 'rgba(245,196,81,0.42)'; c.lineWidth = 1.1;
      for (let k = 0; k < 24; k++) {
        const a = (TAU * k) / 24;
        const pIn = toScr([f.O[0] + Math.cos(a) * h.rR * 0.89, f.O[1] + Math.sin(a) * h.rR * 0.89, f.O[2]]);
        const pOut = toScr([f.O[0] + Math.cos(a) * h.rR * 1.0, f.O[1] + Math.sin(a) * h.rR * 1.0, f.O[2]]);
        if (pIn && pOut) { c.beginPath(); c.moveTo(pIn[0], pIn[1]); c.lineTo(pOut[0], pOut[1]); c.stroke(); }
      }
    }
    // Shaded angle sector while actively rotating
    if (act?.gz?.id === 'rz' && Math.abs(act.gz.deltaDeg) > 0.5) {
      const a0 = act.gz.ang0, a1 = a0 + (act.gz.deltaDeg * Math.PI) / 180;
      const steps = Math.max(8, Math.ceil(Math.abs(act.gz.deltaDeg) / 5));
      c.beginPath();
      c.moveTo(f.q0[0], f.q0[1]);
      for (let k = 0; k <= steps; k++) {
        const a = a0 + ((a1 - a0) * k) / steps;
        const sp = toScr([f.O[0] + Math.cos(a) * h.rR, f.O[1] + Math.sin(a) * h.rR, f.O[2]]);
        if (sp) c.lineTo(sp[0], sp[1]);
      }
      c.closePath();
      c.fillStyle = 'rgba(245,196,81,0.28)';
      c.fill();
    }
    c.beginPath();
    h.pts.forEach((pt, idx) => (idx ? c.lineTo(pt[0], pt[1]) : c.moveTo(pt[0], pt[1])));
    c.strokeStyle = on ? h.hi : isFull ? h.col : 'rgba(245,196,81,0.68)';
    c.lineWidth = on ? 4 : isFull ? 2.8 : 2;
    c.stroke();

    // Current orientation spoke needle + grip orb on the ring
    const curRad = ((it ? it.rot || 0 : act?.gz?.deltaDeg || 0) * Math.PI) / 180;
    const spokeS = toScr([f.O[0] + Math.cos(curRad) * h.rR, f.O[1] + Math.sin(curRad) * h.rR, f.O[2]]);
    if (spokeS) {
      c.strokeStyle = on ? '#ffffff' : h.col; c.lineWidth = 1.6; c.setLineDash([3, 3]);
      c.beginPath(); c.moveTo(f.q0[0], f.q0[1]); c.lineTo(spokeS[0], spokeS[1]); c.stroke();
      c.setLineDash([]);
      c.beginPath(); c.arc(spokeS[0], spokeS[1], on ? 6.5 : 5, 0, TAU);
      c.fillStyle = on ? '#ffffff' : h.col; c.fill();
      c.strokeStyle = '#0d0e10'; c.lineWidth = 1.6; c.stroke();
    }
  }

  // A camera's tilt ring and the dot it is aimed with
  for (const h of handles) {
    const on = activeId === h.id;
    if (h.kind === 'pitch') {
      c.beginPath(); h.pts.forEach((pt, i) => (i ? c.lineTo(pt[0], pt[1]) : c.moveTo(pt[0], pt[1])));
      c.strokeStyle = on ? '#bae6fd' : 'rgba(56,189,248,0.75)'; c.lineWidth = on ? 4 : 2; c.stroke();
      const q = toScr(add3s(f.O, camAxes(it).f, h.rR));
      if (q) { c.beginPath(); c.arc(q[0], q[1], on ? 6.5 : 5, 0, TAU); c.fillStyle = on ? '#fff' : '#38bdf8'; c.fill(); c.strokeStyle = '#0d0e10'; c.lineWidth = 1.6; c.stroke(); }
    } else if (h.kind === 'aim') {
      c.strokeStyle = 'rgba(56,189,248,0.55)'; c.lineWidth = 1.4; c.setLineDash([3, 3]);
      c.beginPath(); c.moveTo(f.q0[0], f.q0[1]); c.lineTo(h.pt[0], h.pt[1]); c.stroke(); c.setLineDash([]);
      const P = act?.gz?.kind === 'aim' && toScr(cameraTarget(it)), [X, Y] = P || h.pt, r = h.r + (on ? 2 : 0);
      c.beginPath(); c.arc(X, Y, r, 0, TAU); c.fillStyle = 'rgba(13,14,17,0.75)'; c.fill(); c.strokeStyle = on ? '#fff' : '#38bdf8'; c.lineWidth = 2; c.stroke();
      c.beginPath(); for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { c.moveTo(X + a * (r - 3), Y + b * (r - 3)); c.lineTo(X + a * (r + 4), Y + b * (r + 4)); } c.stroke();
    }
  }

  // 3. Axis shafts + Arrow Cones (Move) or Scale Cubes (Scale), sorted back-to-front
  const axisHandles = handles.filter((h) => h.kind === 'move' || (h.kind === 'scale' && h.axisKey !== 'u')).sort((a, b) => b.depth - a.depth);
  for (const h of axisHandles) {
    const on = activeId === h.id;
    const col = on ? h.hi : h.col;
    const x0 = h.p0[0], y0 = h.p0[1], x1 = h.p1[0], y1 = h.p1[1];
    const dx = x1 - x0, dy = y1 - y0, len = hyp(dx, dy);
    if (len < 4) continue;
    const ux = dx / len, uy = dy / len;

    // Dark outline halo for razor contrast over bright terrain
    c.strokeStyle = 'rgba(10,11,14,0.82)'; c.lineWidth = on ? 6.5 : 5.2; c.lineCap = 'round';
    c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1 - ux * 6, y1 - uy * 6); c.stroke();
    // Colored axis shaft
    c.strokeStyle = col; c.lineWidth = on ? 3.8 : 2.8;
    c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1 - ux * 6, y1 - uy * 6); c.stroke();

    if (h.kind === 'move') {
      // Crisp 3D-style arrowhead cone
      const aLen = on ? 15 : 13, aWid = on ? 6.5 : 5.5;
      const bx = x1 - ux * aLen, by = y1 - uy * aLen;
      c.beginPath();
      c.moveTo(x1 + ux * 2, y1 + uy * 2);
      c.lineTo(bx - uy * aWid, by + ux * aWid);
      c.lineTo(bx + uy * aWid, by - ux * aWid);
      c.closePath();
      c.fillStyle = col; c.fill();
      c.strokeStyle = '#0d0e10'; c.lineWidth = 1.3; c.stroke();
    } else {
      // Crisp Scale Cube tip
      const sz = on ? 7 : 5.5;
      c.save(); c.translate(x1, y1); c.rotate(Math.atan2(dy, dx));
      c.fillStyle = col; c.strokeStyle = '#0d0e10'; c.lineWidth = 1.4;
      c.fillRect(-sz, -sz, sz * 2, sz * 2); c.strokeRect(-sz, -sz, sz * 2, sz * 2);
      c.restore();
    }

    // Floating X / Y / Z axis pill right past tip
    const lx = x1 + ux * 15, ly = y1 + uy * 15;
    c.beginPath(); c.arc(lx, ly, 8.5, 0, TAU);
    c.fillStyle = on ? col : 'rgba(13,14,17,0.88)'; c.fill();
    c.strokeStyle = col; c.lineWidth = 1.4; c.stroke();
    c.fillStyle = on ? '#0d0e10' : col;
    c.font = '800 9.5px "Noto Sans", sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(h.lbl, lx, ly + 0.5);
  }

  // 4. Center origin pivot dot
  c.beginPath(); c.arc(f.q0[0], f.q0[1], 4.5, 0, TAU);
  c.fillStyle = '#ffffff'; c.fill();
  c.strokeStyle = '#0d0e10'; c.lineWidth = 1.6; c.stroke();

  // 5. Uniform Scale handle (Acid-Lime diamond/cube)
  const su = handles.find((h) => h.id === 'su');
  if (su) {
    const on = activeId === 'su';
    const r = on ? su.r + 1.5 : su.r;
    if (GIZMO.mode === 'all') {
      c.strokeStyle = 'rgba(255,255,255,0.5)'; c.lineWidth = 1.4; c.setLineDash([3, 3]);
      c.beginPath(); c.moveTo(f.q0[0], f.q0[1]); c.lineTo(su.pt[0], su.pt[1]); c.stroke();
      c.setLineDash([]);
    }
    c.save(); c.translate(su.pt[0], su.pt[1]); c.rotate(Math.PI / 4);
    c.fillStyle = on ? su.hi : su.col; c.strokeStyle = '#0d0e10'; c.lineWidth = 1.8;
    c.fillRect(-r * 0.78, -r * 0.78, r * 1.56, r * 1.56);
    c.strokeRect(-r * 0.78, -r * 0.78, r * 1.56, r * 1.56);
    c.restore();
  }

  // 6. Live numeric readout pill while dragging
  if (act?.gz?.readout) {
    text(c, act.gz.readout, f.q0[0], f.q0[1] - 32, { b: 1, z: 12, bg: '#0d0e10ee', c: '#ffffff' });
  }
  c.restore();
}

/* ---- Interactive 3D Coordinate Axes Triad (Blender/Unreal style) ---- */
function triadGeometry() {
  const z = QV.on ? 0.7 : 1, cx_ = VW - (QV.on ? 40 : 60), cy_ = QV.on ? 40 : 58, R = 30 * z;
  if (!CAM) cam();
  const dirs = [
    { id: '+x', v: [1, 0, 0], col: GZ_COL.x, lbl: 'X', pos: true },
    { id: '-x', v: [-1, 0, 0], col: GZ_COL.x, lbl: '', pos: false },
    { id: '+y', v: [0, 1, 0], col: GZ_COL.y, lbl: 'Y', pos: true },
    { id: '-y', v: [0, -1, 0], col: GZ_COL.y, lbl: '', pos: false },
    { id: '+z', v: [0, 0, 1], col: GZ_COL.z, lbl: 'Z', pos: true },
    { id: '-z', v: [0, 0, -1], col: GZ_COL.z, lbl: '', pos: false },
  ];
  const pts = dirs.map((d) => ({
    ...d,
    x: cx_ + dot3(d.v, CAM.r) * R,
    y: cy_ - dot3(d.v, CAM.u) * R,
    depth: dot3(d.v, CAM.f),
  }));
  pts.sort((a, b) => b.depth - a.depth);
  return { cx: cx_, cy: cy_, R, z, pts };
}

function paintTriad3D(c) {
  const tg = triadGeometry();
  c.save();
  // Frosted circular backdrop
  c.beginPath(); c.arc(tg.cx, tg.cy, tg.R + 13 * tg.z, 0, TAU);
  c.fillStyle = GIZMO.triadHover ? 'rgba(24,26,31,0.88)' : 'rgba(13,14,17,0.74)';
  c.fill();
  c.strokeStyle = GIZMO.triadHover ? 'rgba(255,255,255,0.45)' : 'rgba(255,255,255,0.11)';
  c.lineWidth = 1.2;
  c.stroke();

  for (const p of tg.pts) {
    const hov = GIZMO.triadHover === p.id;
    if (p.pos) {
      c.strokeStyle = p.col; c.lineWidth = hov ? 3 : 2.2; c.lineCap = 'round';
      c.beginPath(); c.moveTo(tg.cx, tg.cy); c.lineTo(p.x, p.y); c.stroke();
      const r = (hov ? 10 : 8.5) * tg.z;
      c.beginPath(); c.arc(p.x, p.y, r, 0, TAU);
      c.fillStyle = p.col; c.fill();
      if (hov) { c.strokeStyle = '#ffffff'; c.lineWidth = 1.6; c.stroke(); }
      c.fillStyle = '#0d0e10'; c.font = `800 ${9.5 * Math.max(tg.z, 0.8)}px "Noto Sans", sans-serif`;
      c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillText(p.lbl, p.x, p.y + 0.5);
    } else {
      const r = (hov ? 6.5 : 4.8) * tg.z;
      c.beginPath(); c.arc(p.x, p.y, r, 0, TAU);
      c.fillStyle = hov ? p.col : 'rgba(13,14,17,0.9)'; c.fill();
      c.strokeStyle = p.col; c.lineWidth = 1.4; c.stroke();
    }
  }
  c.restore();
}

function hitTriad(X, Y) {
  if (!D3) return null;
  const tg = triadGeometry();
  if (hyp(X - tg.cx, Y - tg.cy) > tg.R + 14 * tg.z) return null;
  for (let i = tg.pts.length - 1; i >= 0; i--) {
    const p = tg.pts[i];
    if (hyp(X - p.x, Y - p.y) <= (p.pos ? 11 : 8) * tg.z) return p.id;
  }
  return 'iso';
}

// name, yaw, pitch, orthographic
const TRIAD_VIEWS = {
  '+z': ['top', -Math.PI / 2, Math.PI / 2, true],
  '-z': ['low', -Math.PI / 2, 0.03, false],
  '-y': ['front', -Math.PI / 2, 0, true],
  '+y': ['back', Math.PI / 2, 0, true],
  '+x': ['right', 0, 0, true],
  '-x': ['left', -Math.PI, 0, true],
  iso: ['iso', -Math.PI / 2, 0.82, false],
  isom: ['isom', (-3 * Math.PI) / 4, Math.asin(Math.tan(Math.PI / 6)), true],
};
function snapTriadView(id, flip = false) {
  if (!D3) set3(true);
  if (!D3) return;
  stopNav(true);
  if (activeCamId != null) exitCameraView(false);
  // A second click on the same axis shows the opposite side.
  const same = ([, y, p]) => Math.abs(mod(yaw - y + Math.PI, TAU) - Math.PI) < 0.01 && Math.abs(pit - p) < 0.01;
  if (flip && /[xy]/.test(id) && same(TRIAD_VIEWS[id])) id = (id[0] === '+' ? '-' : '+') + id[1];
  const L = t(), [name, y, p, flat] = TRIAD_VIEWS[id];
  const P = viewPivot();
  focusOn(P);
  if (!ortho || orthoAuto || QV.on) orthoAuto = flat;
  if (id === 'isom') orthoAuto = false;
  $('stat').textContent = L.triadSnap(L.triadViews[name]);
  animateTo({ ...getPose(), x: P[0], y: P[1], z: P[2], yaw: y, pit: p, ortho: flat || (ortho && !orthoAuto && !QV.on) ? 1 : 0 }, 260);
  syncViewButtons();
}

/* ---- 60 FPS Live VFX & Animated Environment Overlay ---- */
let vfxRaf = 0, vfxOdd = false;
let vfxPhase = 0;

function hasAnimatedVfx() {
  if (!doc || !O.vfx) return false;
  if (doc.weather && doc.weather !== 'clear') return true;
  if (vRoads().some(isWet)) return true;
  return vItems().some((i) => IT[i.t]?.g === 'vfx' || i.t === 'waterfall' || (i.t === 'train' && (i.speed || 0) > 0));
}

function ensureVfxLoop() {
  if (hasAnimatedVfx()) {
    if (!vfxRaf) {
      const step = (ts) => {
        vfxRaf = 0;
        if (!hasAnimatedVfx()) return;
        vfxPhase = ts * 0.001;
        // Four views cost four times as much, so there the water moves in every second frame.
        if (!req && (!QV.on || (vfxOdd = !vfxOdd))) paintAll();
        vfxRaf = requestAnimationFrame(step);
      };
      vfxRaf = requestAnimationFrame(step);
    }
  } else if (vfxRaf) {
    cancelAnimationFrame(vfxRaf);
    vfxRaf = 0;
  }
}

function projectPt(x, y, z) {
  if (D3) {
    const q = proj(x, y, z);
    return q ? [q[0], q[1], q[2]] : null;
  }
  return [sx(x), sy(y), view.k];
}

function drawWeatherField(c, kind, cx_, cy_, rx, ry, tNow, seed) {
  const hash = (n) => { const s = Math.sin(n * 127.1 + seed * 311.7) * 43758.5453; return s - Math.floor(s); };
  c.save();
  if (kind === 'rain' || kind === 'storm') {
    const cnt = kind === 'storm' ? 42 : 28;
    const slant = kind === 'storm' ? -22 : -7;
    const len = kind === 'storm' ? 24 : 15;
    c.strokeStyle = kind === 'storm' ? 'rgba(147, 197, 253, 0.62)' : 'rgba(125, 211, 252, 0.56)';
    c.lineWidth = kind === 'storm' ? 1.5 : 1.15;
    c.beginPath();
    for (let i = 0; i < cnt; i++) {
      const prog = (tNow * (kind === 'storm' ? 2.6 : 1.9) + hash(i * 3.1)) % 1;
      const ox = (hash(i * 7.3) * 2 - 1) * rx;
      const oy = (prog * 2 - 1) * ry;
      if (rx < VW * 0.45 && (ox * ox) / (rx * rx) + (oy * oy) / (ry * ry) > 1.1) continue;
      const x = cx_ + ox + prog * slant * 2, y = cy_ + oy;
      c.moveTo(x, y); c.lineTo(x + slant * 0.55, y + len);
    }
    c.stroke();
    if (kind === 'storm') {
      c.strokeStyle = 'rgba(203, 213, 225, 0.25)'; c.lineWidth = 1.6;
      for (let i = 0; i < 4; i++) {
        const py = cy_ + ((hash(i * 11) * 2 - 1) * ry * 0.75);
        const px_ = cx_ - rx + (((tNow * 190 + i * 170) % (rx * 2.4)));
        c.beginPath(); c.moveTo(px_ - 45, py); c.quadraticCurveTo(px_, py - 10, px_ + 45, py + 4); c.stroke();
      }
    }
  }
  if (kind === 'snow') {
    c.fillStyle = 'rgba(240, 249, 255, 0.85)';
    for (let i = 0; i < 34; i++) {
      const prog = (tNow * 0.36 + hash(i * 5.7)) % 1;
      const ox = (hash(i * 9.1) * 2 - 1) * rx + Math.sin(tNow * 1.8 + i) * 14;
      const oy = (prog * 2 - 1) * ry;
      if (rx < VW * 0.45 && (ox * ox) / (rx * rx) + (oy * oy) / (ry * ry) > 1.08) continue;
      const r = 1.4 + hash(i * 2.3) * 1.9;
      c.beginPath(); c.arc(cx_ + ox, cy_ + oy, r, 0, TAU); c.fill();
    }
  }
  if (kind === 'lightning' || kind === 'storm') {
    const cycle = (tNow * (kind === 'lightning' ? 0.65 : 0.32) + seed * 0.37) % 1;
    if (cycle < 0.14) {
      const alpha = 1 - cycle / 0.14;
      const bx = cx_ + (hash(Math.floor(tNow * 2) + seed) * 2 - 1) * rx * 0.45;
      const topY = cy_ - Math.min(ry, 180);
      const botY = cy_ + ry * 0.18;
      // Sky flash glow
      const gr = c.createRadialGradient(bx, botY, 4, bx, botY, Math.min(rx, 150));
      gr.addColorStop(0, `rgba(253, 244, 150, ${0.38 * alpha})`);
      gr.addColorStop(1, 'rgba(56, 189, 248, 0)');
      c.fillStyle = gr;
      c.beginPath(); c.arc(bx, botY, Math.min(rx, 150), 0, TAU); c.fill();
      // Jagged bolt
      c.strokeStyle = `rgba(254, 249, 195, ${alpha})`; c.lineWidth = 2.6;
      c.shadowColor = '#38bdf8'; c.shadowBlur = 12;
      c.beginPath(); c.moveTo(bx, topY);
      let x = bx, y = topY;
      for (let s = 1; s <= 6; s++) {
        x += (hash(s * 13 + Math.floor(tNow * 4) + seed) - 0.5) * 34;
        y = topY + ((botY - topY) * s) / 6;
        c.lineTo(x, y);
      }
      c.stroke();
      c.shadowBlur = 0;
    }
  }
  c.restore();
}

function paintLiveVfx(c, clean) {
  const tNow = vfxPhase || performance.now() * 0.001;
  // 1. Global scene weather atmosphere
  if (doc.weather && doc.weather !== 'clear') {
    drawWeatherField(c, doc.weather, VW / 2, VH / 2, VW * 0.55, VH * 0.55, tNow, 1);
  }
  // 2. River flow shimmer ripples
  for (const r of vRoads()) {
    if (!isWet(r)) continue;
    if (isPool(r)) { LIQ.ripple(c, r, tNow); continue; }
    const g = geo(r);
    const step = 36, offset = (tNow * 24) % step;
    c.save(); c.strokeStyle = r.liq ? LIQ.liqOf(r).hi + 'a6' : 'rgba(224, 242, 254, 0.65)'; c.lineWidth = 1.8;
    for (let s = offset; s < g.L - 8; s += step) {
      const p1 = at(r, s), p2 = at(r, Math.min(s + 9, g.L - 0.01));
      const q1 = projectPt(p1.x, p1.y, p1.z - lowOf(r) + 0.3), q2 = projectPt(p2.x, p2.y, p2.z - lowOf(r) + 0.3);
      if (q1 && q2) { c.beginPath(); c.moveTo(q1[0], q1[1]); c.lineTo(q2[0], q2[1]); c.stroke(); }
    }
    c.restore();
  }
  // 3. Localized VFX emitters, waterfall mist & animated moving train
  for (const it of vItems()) {
    const p = pos(it);
    const z = itemZ(it);
    if (it.t === 'vfx_rain' || it.t === 'vfx_snow' || it.t === 'vfx_lightning' || it.t === 'vfx_storm') {
      const q = projectPt(p.x, p.y, z + 14);
      if (!q) continue;
      const radPx = clamp(((it.size || 65) / 2) * q[2], 24, 260);
      drawWeatherField(c, it.t.slice(4), q[0], q[1], radPx, radPx * 0.72, tNow, it.id);
    } else if (it.t === 'vfx_tornado') {
      const h = it.h || 46, rad = (it.size || 32) / 2;
      c.save();
      for (let tier = 0; tier < 7; tier++) {
        const u = tier / 6;
        const wobX = Math.sin(tNow * 5 + u * 5 + it.id) * rad * 0.16;
        const wobY = Math.cos(tNow * 5 + u * 5 + it.id) * rad * 0.16;
        const q = projectPt(p.x + wobX, p.y + wobY, z + u * h);
        if (!q) continue;
        const rPx = Math.max(4, rad * (0.18 + u * u * 0.95) * q[2]);
        c.strokeStyle = `rgba(226, 232, 240, ${0.58 - u * 0.2})`;
        c.lineWidth = 1.6;
        c.beginPath();
        c.ellipse(q[0], q[1], rPx, rPx * (D3 ? 0.36 : 1), tNow * 3 + tier, 0, Math.PI * 1.45);
        c.stroke();
      }
      // Flying debris specks
      c.fillStyle = '#f1f2f4';
      for (let d = 0; d < 6; d++) {
        const ang = tNow * 4.5 + d * 1.05 + it.id;
        const u = ((tNow * 0.45 + d * 0.17) % 1);
        const rr = rad * (0.35 + u * 0.85);
        const q = projectPt(p.x + Math.cos(ang) * rr, p.y + Math.sin(ang) * rr, z + u * h);
        if (q) { c.beginPath(); c.arc(q[0], q[1], 2.1, 0, TAU); c.fill(); }
      }
      c.restore();
    } else if (it.t === 'waterfall') {
      const h = it.h || 24;
      c.save();
      for (let k = 0; k < 6; k++) {
        const prog = (tNow * 1.6 + k / 6) % 1;
        const off = ((k % 3) - 1) * ((it.w || 22) * 0.26);
        const wx_ = p.x + Math.cos(p.a) * off + Math.sin(p.a) * 2;
        const wy_ = p.y + Math.sin(p.a) * off - Math.cos(p.a) * 2;
        const q = projectPt(wx_, wy_, z + h * (1 - prog));
        if (q) {
          c.strokeStyle = 'rgba(224, 242, 254, 0.78)'; c.lineWidth = 2;
          c.beginPath(); c.moveTo(q[0], q[1] - 5); c.lineTo(q[0], q[1] + 7); c.stroke();
        }
      }
      // Rising mist puffs at base
      const qBase = projectPt(p.x - Math.sin(p.a) * 4, p.y + Math.cos(p.a) * 4, z + 2);
      if (qBase) {
        const puffR = (6 + Math.sin(tNow * 4 + it.id) * 2.5) * clamp(qBase[2] * 0.7, 0.6, 2.4);
        c.fillStyle = 'rgba(224, 242, 254, 0.34)';
        c.beginPath(); c.arc(qBase[0], qBase[1], puffR, 0, TAU); c.fill();
      }
      c.restore();
    } else if (it.t === 'train' && (it.speed || 0) > 0) {
      // Smokestack puffs + animated moving ghost/locomotive along nearest railway track
      const qSmk = projectPt(p.x + Math.cos(p.a) * 3.8, p.y + Math.sin(p.a) * 3.8, z + 9);
      if (qSmk) {
        c.save();
        for (let k = 0; k < 3; k++) {
          const u = (tNow * 0.9 + k / 3) % 1;
          c.fillStyle = `rgba(226, 232, 240, ${(1 - u) * 0.45})`;
          c.beginPath(); c.arc(qSmk[0] - u * 14, qSmk[1] - u * 22, 3 + u * 6, 0, TAU); c.fill();
        }
        c.restore();
      }
      const rail = doc.roads.find((r) => r.kind === 'rail' && near(r, p.x, p.y, 45));
      if (rail && !clean) {
        const g = geo(rail);
        const sNow = (tNow * (it.speed || 16)) % Math.max(g.L, 1);
        const tp_ = at(rail, sNow);
        const qT = projectPt(tp_.x, tp_.y, tp_.z + 3.5);
        if (qT) {
          c.save();
          c.fillStyle = '#ffd84d'; c.strokeStyle = '#ff6b4a'; c.lineWidth = 2;
          c.beginPath(); c.arc(qT[0], qT[1], 5.5, 0, TAU); c.fill(); c.stroke();
          c.restore();
        }
      }
    }
  }
}

/** The usual height of the map: the roads, or the arena decks where there are none. */
function contentZ() {
  if (doc.roads.length) return doc.roads.reduce((a, r) => a + r.pts.reduce((b, p) => b + p[2], 0) / r.pts.length, 0) / doc.roads.length;
  const arenas = doc.items.filter((i) => i.t === 'arena');
  return arenas.length ? arenas.reduce((a, ar) => a + (ar.h || 0), 0) / arenas.length : 0;
}

/** What depends on whether the view in work is flat or 3D. */
function syncDim() {
  cg.style.display = D3 || QV.on || LENS.id ? 'block' : 'none';
  const z3 = $('z3');
  z3.textContent = D3 ? t().view2d : t().view3d;
  z3.title = D3 ? t().view2dTip : t().view3dTip;
  z3.classList.toggle('is-2d', D3);
  $('mapbox').classList.toggle('is-3d', D3);
  syncViewButtons();
}
function set3(on, skipSave = false) {
  if (on && !start3()) { on = false; $('stat').textContent = t().statNoWebgl; }
  stopNav(true);
  if (D3 && !on && doc && VW > 80) { focusOn(navPoint(VW / 2, VH / 2)); view.k = clamp(view.k, 0.06, 40); }
  if (on && !D3) { ortho = 0; orthoAuto = false; }
  const was = D3;
  D3 = on;
  syncDim();
  if (on) { if (!was) tz = contentZ(); landOld = meshOld = true; }
  else if (activeCamId != null) { activeCamId = null; pilotCam = false; }
  if (!skipSave) persistPrefs();
  options();
  renderCamViewfinder();
  buildCamStrip();
  draw();
}

/* ---- Viewport navigation: one set of camera moves for the mouse, numpad, view buttons and flying ---- */
const EYE_FLOOR = 1.2, NEAREST = 1.5, FARTHEST = 16000;
const NAV = {
  mode: null, P: null, x0: 0, y0: 0, X: 0, Y: 0, btn: 0, mv: 0, tri: null,
  look: 0, fast: false, speed: 0, keys: new Set(), v: [0, 0, 0], raf: 0, t: 0,
  zoom: 0, zP: null, zX: 0, zY: 0, zRaf: 0, zT: 0,
};
const calmMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
const setTarget = (p) => { view.x = p[0]; view.y = p[1]; tz = p[2]; };
const vec = (p) => (Array.isArray(p) ? p : [p.x, p.y, p.z]);
const getPose = () => ({ x: view.x, y: view.y, z: tz, k: view.k, yaw, pit, ortho });
function setPose(p) { view = { x: p.x, y: p.y, k: p.k }; tz = p.z; yaw = p.yaw; pit = p.pit; ortho = p.ortho || 0; }

/** Stops every camera motion that is still running. With `finish` an animated move jumps to its end first. */
function stopNav(finish = false) {
  if (camAnimRaf) {
    cancelAnimationFrame(camAnimRaf); camAnimRaf = 0;
    if (finish && camAnimDst) setPose(camAnimDst);
    camAnimDst = null;
  }
  if (NAV.zRaf) { cancelAnimationFrame(NAV.zRaf); NAV.zRaf = 0; }
  if (NAV.raf) { cancelAnimationFrame(NAV.raf); NAV.raf = 0; }
  NAV.zoom = 0; NAV.zP = null; NAV.v = [0, 0, 0];
  ortho = Math.round(ortho);
}

let camAnimDst = null;
function animateTo(dst, ms = 260, done = null) {
  stopNav();
  const src = getPose(), t0 = performance.now(), spin = mod(dst.yaw - src.yaw + Math.PI, TAU) - Math.PI;
  const end = () => { camAnimRaf = 0; camAnimDst = null; setPose({ ...dst, yaw: mod(dst.yaw + Math.PI, TAU) - Math.PI }); refreshMouse(); if (done) done(); draw(1); };
  if (calmMotion.matches || ms <= 0) { end(); return; }
  camAnimDst = dst;
  const mixv = (a, b, u) => a + (b - a) * u, zoomBy = Math.log(dst.k / src.k);
  const tick = (now) => {
    const u = clamp((now - t0) / ms, 0, 1), e = 1 - Math.pow(1 - u, 3);
    if (u >= 1) { end(); return; }
    setPose({
      x: mixv(src.x, dst.x, e), y: mixv(src.y, dst.y, e), z: mixv(src.z, dst.z, e), k: src.k * Math.exp(zoomBy * e),
      yaw: src.yaw + spin * e, pit: mixv(src.pit, dst.pit, e), ortho: mixv(src.ortho, dst.ortho || 0, e),
    });
    draw(1);
    camAnimRaf = requestAnimationFrame(tick);
  };
  camAnimRaf = requestAnimationFrame(tick);
}

/** How far an object rises above the point it stands on. */
function itemRise(i) {
  if (i.t === 'arena') return i.wallH || 0;
  if (IT[i.t]?.g === 'ground' || ['zone', 'safezone', 'deathzone', 'note'].includes(i.t)) return 2;
  return +i.h || (i.size || 8) * 0.5;
}
function itemPoints(i) {
  if (i.t === 'group') {
    const b = groupBounds(i);
    return [
      [b.x0, b.y0, b.z0], [b.x1, b.y0, b.z0], [b.x1, b.y1, b.z0], [b.x0, b.y1, b.z0],
      [b.x0, b.y0, b.z1], [b.x1, b.y0, b.z1], [b.x1, b.y1, b.z1], [b.x0, b.y1, b.z1],
    ];
  }
  const p = pos(i), z = itemZ(i), top = z + itemRise(i), out = [];
  const R = Math.max(i.t === 'arena' || i.t === 'mount' || i.t === 'zone' ? i.size || 100 : 0, i.w || 0, i.d || 0, i.w ? 0 : i.size || 0, 4) / 2;
  for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
    out.push([p.x + a * R, p.y + b * R, z]);
    if (i.t !== 'mount') out.push([p.x + a * R, p.y + b * R, top]);
  }
  if (i.t === 'mount') out.push([p.x, p.y, top]);
  return out;
}
function roadPoints(r, f = null) {
  const out = [], put = (x, y, z, h) => out.push([x - h, y - h, z], [x + h, y + h, z], [x - h, y + h, z], [x + h, y - h, z]);
  if (f) { const l = flen(r, f); for (let k = 0; k <= 8; k++) { const p = at(r, f.a + (l * k) / 8); put(p.x, p.y, p.z, p.w / 2); } }
  else for (const p of r.pts) put(p[0], p[1], p[2], p[3] / 2);
  return out;
}
function scenePoints() {
  const out = [], base = LAND ? LAND.base : 0, b = doc.size ? mapBox() : !doc.roads.length && !doc.items.length ? bounds() : null;
  if (b) out.push([b[0], b[1], base], [b[2], b[1], base], [b[2], b[3], base], [b[0], b[3], base]);
  for (const r of doc.roads) out.push(...roadPoints(r));
  for (const i of doc.items) out.push(...itemPoints(i));
  return out;
}
/** The box around everything on the map; rebuilt with the 3D mesh. */
function sceneBox() {
  if (BOX) return BOX;
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
  for (const p of scenePoints()) for (let a = 0; a < 3; a++) { lo[a] = Math.min(lo[a], p[a]); hi[a] = Math.max(hi[a], p[a]); }
  return (BOX = { lo, hi, c: lo.map((v, a) => (v + hi[a]) / 2), R: hyp(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2 });
}

/** The closest camera that still sees all the points from the given direction. */
function framePose(pts, { y = yaw, p = pit, o = ortho, fill = 0.9, min = 0 } = {}) {
  if (!D3) {
    let b = [1e9, 1e9, -1e9, -1e9];
    for (const q of pts) b = [Math.min(b[0], q[0]), Math.min(b[1], q[1]), Math.max(b[2], q[0]), Math.max(b[3], q[1])];
    const k = Math.min((VW * fill) / Math.max(b[2] - b[0], 4), (VH * fill) / Math.max(b[3] - b[1], 4));
    return { ...getPose(), x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, k: clamp(k, 0.06, 12) };
  }
  const B_ = camBasis(y, p), as = VW / VH, a = PERSP * as * fill, b = PERSP * fill;
  const lim = { r: [1e9, -1e9], u: [1e9, -1e9], f: [1e9, -1e9] };
  let A = -1e9, Z = -1e9, C = -1e9, D = -1e9;
  for (const q of pts) {
    const r = dot3(q, B_.r), u = dot3(q, B_.u), f = dot3(q, B_.f);
    for (const [k, v] of [['r', r], ['u', u], ['f', f]]) { lim[k][0] = Math.min(lim[k][0], v); lim[k][1] = Math.max(lim[k][1], v); }
    A = Math.max(A, r - a * f); Z = Math.max(Z, -r - a * f); C = Math.max(C, u - b * f); D = Math.max(D, -u - b * f);
  }
  const mid = (v) => (v[0] + v[1]) / 2, fm = mid(lim.f);
  let er, eu, k;
  if (o) {
    er = mid(lim.r); eu = mid(lim.u);
    k = Math.min((VW * fill) / Math.max(lim.r[1] - lim.r[0], 4), (VH * fill) / Math.max(lim.u[1] - lim.u[0], 4));
  } else {
    er = (A - Z) / 2; eu = (C - D) / 2;
    k = VH / 2 / PERSP / clamp(fm - Math.min(-(A + Z) / (2 * a), -(C + D) / (2 * b)), Math.max(min, NEAREST), FARTHEST);
  }
  const T = [0, 1, 2].map((n) => B_.r[n] * er + B_.u[n] * eu + B_.f[n] * fm);
  return { x: T[0], y: T[1], z: T[2], k, yaw: y, pit: p, ortho: o };
}

/** The point of the scene under a pixel. Over the sky, or far past the map, a point as deep as the map itself. */
function navPoint(X, Y) {
  const p = pick3(X, Y), c = CAM, b = sceneBox(), far = hyp(...c.e.map((v, a) => v - b.c[a]));
  if (p.hit && hyp(p.x - c.e[0], p.y - c.e[1], p.z - c.e[2]) - (ortho ? c.d : 0) < (ortho ? 0 : far) + b.R * 1.5 + 60) return [p.x, p.y, p.z];
  const d = ray(X, Y), S = ortho ? c.d : Math.max(dot3(b.c.map((v, a) => v - c.e[a]), c.f), CAM.D * 0.5, 30);
  const q = c.e.map((v, a) => v + d[a] * S);
  q.sky = true;
  return q;
}
/** What the numpad, the axis ball and the view menu turn around: the selection, or whatever is in the middle. */
function viewPivot() {
  if (sel?.it) { const p = pos(sel.it); return [p.x, p.y, itemZ(sel.it) + itemRise(sel.it) / 2]; }
  if (sel?.r) {
    if (sel.f) return vec(at(sel.r, sel.f.a + flen(sel.r, sel.f) / 2));
    const b = geo(sel.r).box;
    return [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2, sel.r.pts.reduce((s, p) => s + p[2], 0) / sel.r.pts.length];
  }
  const p = navPoint(VW / 2, VH / 2);
  return p.sky ? sceneBox().c : p;
}

/** Slides the focus along the line of sight to the depth of a point. The picture itself does not change. */
function focusOn(P) {
  const c = cam(), depth = dot3([P[0] - c.e[0], P[1] - c.e[1], P[2] - c.e[2]], c.f);
  if (ortho) { setTarget(add3s([view.x, view.y, tz], c.f, depth - c.d)); return; }
  const d = clamp(depth, NEAREST, FARTHEST);
  setTarget(add3s(c.e, c.f, d));
  view.k = VH / 2 / PERSP / d;
}
const eyeUnder = () => { const e = cam().e; return e[2] < groundAt(e[0], e[1]) + EYE_FLOOR; };

/** Turns the camera around a point that stays where it is on the screen. */
function orbitAbout(P, a, b) {
  const c = cam(), q = [P[0] - c.e[0], P[1] - c.e[1], P[2] - c.e[2]], d = c.d;
  const r = dot3(q, c.r), u = dot3(q, c.u), f = dot3(q, c.f) - d;
  const put = (p) => {
    pit = p;
    const n = camBasis(yaw, p);
    setTarget([0, 1, 2].map((i) => P[i] - n.r[i] * r - n.u[i] * u - n.f[i] * f));
  };
  const p0 = pit, guard = !ortho && b < 0 && !eyeUnder();
  yaw += a;
  put(clamp(pit + b, -1.5, Math.PI / 2));
  if (guard && eyeUnder()) {
    let lo = pit, hi = p0;
    for (let i = 0; i < 9; i++) { const m = (lo + hi) / 2; put(m); if (eyeUnder()) lo = m; else hi = m; }
    put(hi);
  }
}
function panBy(dx, dy) {
  if (!D3) { view.x -= dx / view.k; view.y += dy / view.k; return; }
  const c = cam();
  setTarget(add3s(add3s([view.x, view.y, tz], c.r, -dx / view.k), c.u, dy / view.k));
}
/** Zooms by a factor towards a point, which keeps its place on the screen. */
function dolly(P, f) {
  if (!D3) {
    const k = clamp(view.k * f, 0.06, 40), x = wx(P.X), y = wy(P.Y);
    view = { x: x - (P.X - VW / 2) / k, y: y + (P.Y - VH / 2) / k, k };
    return;
  }
  const near = ortho ? 400 : VH / 2 / PERSP / NEAREST, k = clamp(view.k * f, Math.min(0.03, view.k), Math.max(near, view.k)), u = 1 - view.k / k;
  setTarget([view.x + (P[0] - view.x) * u, view.y + (P[1] - view.y) * u, tz + (P[2] - tz) * u]);
  view.k = k;
}
/** Turns the head without moving the eye, as in a first-person view. */
function lookBy(a, b) {
  const c = cam(), e = c.e, d = c.d;
  yaw += a; pit = clamp(pit + b, -1.5, 1.5);
  setTarget(add3s(e, camBasis(yaw, pit).f, d));
}

function navMoved() {
  if (D3) onViewportCameraMoved();
  draw(1);
}
/** After the camera moved, the pointer is over another place of the map. */
function refreshMouse() {
  if (mouse && doc) mouse = ms({ offsetX: lastPtr.X, offsetY: lastPtr.Y });
}

/* Which camera move a mouse button starts: Blender's middle button, Cinema 4D's and Maya's Alt keys, Photoshop's Space. */
const mouseAct = (e) => KEYS.find(comboOf(e, 'Mouse' + e.button, space), 'mouse')?.id.slice(6) || null;
const mouseNav = (e) => { const k = mouseAct(e); return k === 'copy' ? null : k; };
function navMode(e) {
  // With nothing but Shift or Ctrl the left button also means things to the tools; down() decides that.
  return e.button === 0 && !space && !e.altKey ? null : mouseNav(e);
}
const softNav = (e) => (e.button === 0 && !space && !e.altKey ? mouseNav(e) : null);
const NAV_CURSOR = { orbit: 'grabbing', pan: 'grabbing', zoom: 'ns-resize' };
/** Of the four views the top and the side ones keep their direction: dragging slides them. */
const heldFlat = (tri) => QV.on && orthoAuto && !tri;
function navStart(mode, X, Y, btn = 0, tri = null) {
  Object.assign(NAV, { mode: mode === 'orbit' && (!D3 || heldFlat(tri)) ? 'pan' : mode, P: null, x0: X, y0: Y, X, Y, btn, tri, mv: 0, look: 0, fast: false });
  NAV.keys.clear();
  act = { nav: 1 };
  cv.style.cursor = NAV_CURSOR[NAV.mode];
}
/** The first real movement decides what the camera turns around or slides along. */
function navEngage() {
  NAV.mv = 1;
  stopNav();
  if (!D3) { NAV.P = { X: NAV.x0, Y: NAV.y0 }; return; }
  let P = NAV.tri ? viewPivot() : navPoint(NAV.x0, NAV.y0);
  if (P.sky && NAV.mode === 'orbit') P = viewPivot();
  focusOn(P);
  // A flat view that came from an axis button opens up again as soon as it is turned.
  if (NAV.mode === 'orbit' && ortho && orthoAuto) { ortho = 0; orthoAuto = false; }
  NAV.P = P;
}
function navDrag(X, Y) {
  if (!NAV.mv) { if (hyp(X - NAV.x0, Y - NAV.y0) < 3) return; navEngage(); }
  const dx = X - NAV.X, dy = Y - NAV.Y;
  NAV.X = X; NAV.Y = Y;
  if (NAV.look) lookBy(-dx * 0.0034, dy * 0.0034);
  else if (NAV.mode === 'orbit') orbitAbout(NAV.P, -dx * 0.0065, dy * 0.006);
  else if (NAV.mode === 'pan') panBy(dx, dy);
  else dolly(NAV.P, Math.exp(clamp(dx - dy, -300, 300) * 0.006));
  navMoved();
}
function navEnd() {
  const tri = NAV.mv ? null : NAV.tri, moved = NAV.mv;
  if (NAV.look) { NAV.keys.clear(); focusOn(viewPivotAhead()); }
  NAV.mode = null; NAV.P = null; NAV.tri = null; NAV.look = 0;
  if (tri) snapTriadView(tri, true);
  else if (!moved && NAV.btn === 1) { setQuad(!QV.on); return; }
  if (moved) { refreshMouse(); if (pilotCam && getActiveCamera()) commit(); draw(1); }
}
const viewPivotAhead = () => navPoint(VW / 2, VH / 2);

/** Eased zoom: every wheel step adds to what is left of the previous one. */
function zoomAt(f, X = VW / 2, Y = VH / 2) {
  if (camAnimRaf || NAV.raf) stopNav(true);
  if (!NAV.zP || NAV.zP.sky || hyp(X - NAV.zX, Y - NAV.zY) > 2) {
    NAV.zP = D3 ? navPoint(X, Y) : { X, Y };
    NAV.zX = X; NAV.zY = Y;
    if (D3) focusOn(NAV.zP);
  }
  NAV.zoom = clamp(NAV.zoom + Math.log(f), -2.4, 2.4);
  if (!NAV.zRaf) { NAV.zT = performance.now(); NAV.zRaf = requestAnimationFrame(zoomStep); }
}
function zoomStep(now) {
  const dt = clamp(now - NAV.zT, 4, 160), last_ = Math.abs(NAV.zoom) < 0.004 || calmMotion.matches;
  const part = last_ ? NAV.zoom : NAV.zoom * (1 - Math.exp(-dt / 55));
  NAV.zT = now;
  dolly(NAV.zP, Math.exp(part));
  NAV.zoom -= part;
  NAV.zRaf = last_ ? 0 : requestAnimationFrame(zoomStep);
  if (last_) { NAV.zP = null; refreshMouse(); }
  navMoved();
}

/* Flying: hold the right button and press W A S D, with E and Q for up and down. */
const FLY_DIR = { 'fly.fwd': [0, 0, 1], 'fly.back': [0, 0, -1], 'fly.right': [1, 0, 0], 'fly.left': [-1, 0, 0], 'fly.up': [0, 1, 0], 'fly.down': [0, -1, 0] };
const FLY_ARROWS = { ArrowUp: 'fly.fwd', ArrowDown: 'fly.back', ArrowRight: 'fly.right', ArrowLeft: 'fly.left' };
const flyDir = (code) => FLY_DIR[KEYS.find(code, 'fly')?.id || FLY_ARROWS[code]];
const flyInfo = () => { $('stat').textContent = t().navFly(Math.round(NAV.speed)); };
function flyKey(e) {
  if (!D3 || !NAV.mode || NAV.btn !== 2) return false;
  if (e.key === 'Shift') { NAV.fast = true; return true; }
  if (!flyDir(e.code) || heldFlat()) return false;
  if (!NAV.look) {
    if (!NAV.mv) navEngage();
    if (ortho) { ortho = 0; orthoAuto = false; }
    NAV.look = 1;
    if (!NAV.speed) NAV.speed = clamp(sceneBox().R / 6, 12, 90);
  }
  NAV.fast = e.shiftKey;
  NAV.keys.add(e.code);
  flyInfo();
  if (!NAV.raf) { NAV.t = performance.now(); NAV.raf = requestAnimationFrame(flyStep); }
  return true;
}
function flyStep(now) {
  const dt = clamp(now - NAV.t, 4, 120) / 1000, want = [0, 0, 0], v = NAV.v;
  NAV.t = now;
  for (const k of NAV.keys) flyDir(k)?.forEach((n, i) => { want[i] += n; });
  const top = NAV.speed * (NAV.fast ? 3 : 1), n = hyp(...want) || 1, ease = 1 - Math.exp(-dt / 0.09);
  for (let i = 0; i < 3; i++) v[i] += ((want[i] / n) * top - v[i]) * ease;
  const c = cam();
  setTarget(add3s(add3s(add3s([view.x, view.y, tz], c.r, v[0] * dt), c.f, v[2] * dt), [0, 0, 1], v[1] * dt));
  NAV.raf = NAV.keys.size || hyp(...v) > 0.6 ? requestAnimationFrame(flyStep) : 0;
  if (!NAV.raf) NAV.v = [0, 0, 0];
  navMoved();
}

function onWheel(e) {
  e.preventDefault();
  const u = e.deltaMode === 1 ? 33 : e.deltaMode === 2 ? VH : 1, dx = e.deltaX * u, dy = e.deltaY * u;
  if (NAV.look) { NAV.speed = clamp(NAV.speed * Math.exp(-clamp(dy, -120, 120) * 0.0018), 2, 600); flyInfo(); return; }
  if (NAV.mode) return;
  // Shift+wheel or a sideways swipe slides the view; a pinch on a touchpad arrives as Ctrl+wheel.
  if (!e.ctrlKey && (e.shiftKey || Math.abs(dx) > Math.abs(dy) * 1.5)) {
    stopNav();
    if (D3) focusOn(navPoint(e.offsetX, e.offsetY));
    panBy(-(dx || dy) * 0.6, 0);
    navMoved();
    return;
  }
  const rate = e.ctrlKey && Math.abs(dy) < 50 ? 0.01 : 0.0017;
  zoomAt(Math.exp(-clamp(dy, -240, 240) * rate), e.offsetX, e.offsetY);
}

/** Numpad 2, 4, 6 and 8 turn the view in steps; with Ctrl they slide it. */
function stepView(a, b, pan = false) {
  if (!D3) { if (!pan) return; stopNav(true); const s = getPose(); panBy(a * 90, b * 90); const d = getPose(); setPose(s); animateTo(d, 140); return; }
  stopNav(true);
  if (activeCamId != null && !pilotCam) exitCameraView(false);
  const P = viewPivot();
  focusOn(P);
  if (!pan && ortho && orthoAuto) { ortho = 0; orthoAuto = false; }
  const s = getPose();
  if (pan) panBy(a * 90, b * 90); else orbitAbout(P, (a * Math.PI) / 12, (b * Math.PI) / 12);
  const d = getPose();
  setPose(s);
  animateTo(d, 150, onViewportCameraMoved);
}
function toggleOrtho() {
  if (!D3) return;
  stopNav(true);
  if (activeCamId != null) exitCameraView(false);
  const p = navPoint(VW / 2, VH / 2);
  focusOn(p);
  orthoAuto = false;
  animateTo({ ...getPose(), ortho: ortho ? 0 : 1 }, 240);
  syncViewButtons();
}
function fitView() {
  if (activeCamId != null) exitCameraView(false);
  stopNav(true);
  animateTo(framePose(scenePoints(), { p: D3 && !ortho && pit < 0.12 ? 0.5 : pit }));
}
function syncViewButtons() {
  const on = D3 && (camAnimDst ? camAnimDst.ortho : ortho) > 0.5;
  $('zortho').hidden = !D3;
  $('zquad').classList.toggle('on', QV.on);
  $('zquad').setAttribute('aria-pressed', String(QV.on));
  $('zortho').classList.toggle('on', on);
  $('zortho').setAttribute('aria-pressed', String(on));
}
/** The name of the view for the label under the axis ball. */
function viewName({ yaw, pit, ortho, D3, cam: id } = grabView()) {
  const L = t(), near_ = (a, b) => Math.abs(mod(a - b + Math.PI, TAU) - Math.PI) < 0.01;
  if (!D3) return L.viewPlan;
  if (id != null) { const l = getCameras(), i = l.findIndex((c) => c.id === id); if (i >= 0) return l[i].title || L.camDefaultTitle(i + 1); }
  const flat = ortho > 0.5;
  const hit = Object.values(TRIAD_VIEWS).find(([n, y, p]) => n !== 'iso' && (n !== 'isom' || flat) && near_(yaw, y) && Math.abs(pit - p) < 0.01);
  if (hit?.[0] === 'isom') return L.triadViews.isom;
  return hit ? L.triadViews[hit[0]] + (flat || hit[0] === 'low' ? '' : ' · ' + L.viewPersp) : flat ? L.viewOrtho : L.viewPersp;
}

/* ==== Four views on the screen at once, as in Cinema 4D ====
   The rest of the editor knows one view: its focus, direction and size are plain variables. Of the four, the one under
   the pointer is put into those variables; the other three wait in QV.v and are only borrowed while they are drawn.
   act: the view in the variables; sel: the one last clicked, which buttons, menus and panels work on. */
const QV = { on: false, x: 0.5, y: 0.5, act: 0, sel: 0, v: null, want: false };
const QUAD = ['iso', '+z', '-x', '+x'], VIEWS_KEY = 'threadeditor_views';
try { const s = JSON.parse(localStorage.getItem(VIEWS_KEY) || '{}'); QV.want = !!s.on; QV.x = clamp(+s.x || 0.5, 0.15, 0.85); QV.y = clamp(+s.y || 0.5, 0.15, 0.85); } catch {}
const saveViews = () => { try { localStorage.setItem(VIEWS_KEY, JSON.stringify({ on: QV.on, x: QV.x, y: QV.y })); } catch {} };

const grabView = () => ({ view: { ...view }, tz, yaw, pit, ortho, orthoAuto, D3, cam: activeCamId, pilot: pilotCam, H: VH });
function putView(s) { ({ tz, yaw, pit, ortho, orthoAuto, D3 } = s); view = { ...s.view }; activeCamId = s.cam; pilotCam = s.pilot; }
function viewRect(i) {
  const X = Math.round(FW * QV.x), Y = Math.round(FH * QV.y), a = i % 2, b = i > 1;
  return [a ? X + 1 : 0, b ? Y + 1 : 0, Math.max(a ? FW - X - 1 : X - 1, 20), Math.max(b ? FH - Y - 1 : Y - 1, 20)];
}
const frameView = (i) => { [OX, OY, VW, VH] = QV.on ? viewRect(i) : [0, 0, FW, FH]; };
const viewAt = (X, Y) => (X > FW * QV.x ? 1 : 0) + (Y > FH * QV.y ? 2 : 0);

/** Makes one of the four views the one that the pointer, the tools and the keys work in. */
function enterView(i) {
  if (!QV.on || i === QV.act) return;
  stopNav(true);
  const was = D3;
  QV.v[QV.act] = grabView();
  QV.act = i;
  frameView(i);
  putView(QV.v[i]);
  if (D3) cam();
  hover = null; GIZMO.hover = GIZMO.triadHover = null;
  if (was !== D3) { syncDim(); options(); } else syncViewButtons();
}
/** Pointer events count from the corner of the view they happen in. */
function toView(e) {
  if (!QV.on || e.inView) return;
  if (!act && !NAV.mode) {
    const i = viewAt(e.offsetX, e.offsetY);
    if (i !== QV.act) { enterView(i); draw(1); }
    if (e.type === 'pointerdown') QV.sel = i;
  }
  const own = (v) => { const X = v.offsetX - OX, Y = v.offsetY - OY; Object.defineProperties(v, { offsetX: { value: X }, offsetY: { value: Y }, inView: { value: true } }); return v; };
  if (e.type === 'pointermove' && e.getCoalescedEvents) { const l = e.getCoalescedEvents().map(own); Object.defineProperty(e, 'getCoalescedEvents', { value: () => l }); }
  own(e);
}

/** A fresh view of the whole map from a direction, for the frame that is set at the moment. */
function freshView(id) {
  const [, y, p, flat] = TRIAD_VIEWS[id], was = D3;
  D3 = true;
  const q = framePose(scenePoints(), { y, p, o: flat ? 1 : 0, fill: 0.84 });
  D3 = was;
  return { view: { x: q.x, y: q.y, k: q.k }, tz: q.z, yaw: y, pit: p, ortho: q.ortho, orthoAuto: flat && id !== 'isom', D3: true, cam: null, pilot: false, H: VH };
}
function resetViews() {
  for (let i = 0; i < 4; i++) { frameView(i); QV.v[i] = freshView(QUAD[i]); }
  frameView(QV.act); putView(QV.v[QV.act]); cam(); syncDim();
}
/** One view over the whole area, or four of them. */
function setQuad(on) {
  if (on === QV.on || !doc) return;
  if (on && !start3()) { toast('err', t().statNoWebgl); return; }
  stopNav(true);
  act = null;
  const s = grabView();
  if (on) {
    const flat = !D3 || (ortho > 0.5 && pit > 1.5);
    QV.on = true;
    if (!QV.v) { QV.act = QV.sel = flat ? 1 : 0; QV.v = []; for (let i = 0; i < 4; i++) { frameView(i); QV.v[i] = freshView(QUAD[i]); } }
    frameView(QV.act);
    s.view.k *= VH / s.H; s.H = VH;
    QV.v[QV.act] = s;
  } else {
    QV.v[QV.act] = s; QV.sel = QV.act; QV.on = false;
    frameView();
    s.view = { ...s.view, k: (s.view.k * VH) / s.H };
  }
  putView(s);
  landOld = landOld || !LAND;
  layoutViews();
  if (D3) cam();
  mouse = null; hover = null;
  syncDim(); options();
  renderCamViewfinder(); buildCamStrip();
  saveViews();
  draw();
}
/** Fits the views to the space there is; what they show keeps its proportions. */
function layoutViews() {
  const s = QV.on && QV.v;
  if (s) {
    for (let i = 0; i < 4; i++) if (i !== QV.act) { const h = viewRect(i)[3]; s[i].view.k *= h / s[i].H; s[i].H = h; }
    const h = VH;
    frameView(QV.act);
    if (h && h !== VH) view = { ...view, k: (view.k * VH) / h };
  } else frameView();
  placeViews();
}
/** Pictures for files and for the AI link show one view over the whole area. Returns what puts the four back. */
function soloFrame() {
  if (!QV.on) return () => {};
  const q = { ...QV }, s = grabView();
  QV.on = false; QV.v = null;
  frameView();
  view = { ...view, k: (view.k * VH) / s.H };
  return () => { Object.assign(QV, q); frameView(QV.act); putView(s); if (D3) cam(); syncDim(); };
}

/** A view that looks through a camera goes where the camera goes. */
function followCamera() {
  if (activeCamId == null || !D3) return;
  const c = getActiveCamera();
  if (!c) { activeCamId = null; pilotCam = false; return; }
  if (!passive && (camAnimRaf || NAV.mode || NAV.zRaf || NAV.raf || pilotCam)) return;
  setPose(cameraViewPose(c));
}
function paintIn(rect, f) {
  const d = devicePixelRatio || 1;
  cx.save();
  cx.setTransform(d, 0, 0, d, OX * d, OY * d);
  cx.beginPath(); cx.rect(0, 0, VW, VH); cx.clip();
  try { f(); } finally { cx.restore(); }
}
/** Draws with other things in the view's variables, and puts back what was there. */
function borrowed(f) {
  const s = grabView(), r = [OX, OY, VW, VH], m = mouse, a = act;
  passive = true; mouse = null;
  if (a && (a.box || a.nav || a.rule || a.join)) act = null;
  try { f(); } finally { passive = false; mouse = m; act = a; [OX, OY, VW, VH] = r; putView(s); if (D3) cam(); }
}
function paintAll() {
  if (QV.on) {
    borrowed(() => {
      for (let i = 0; i < 4; i++) {
        if (i === QV.act) continue;
        frameView(i); putView(QV.v[i]);
        followCamera();
        paintIn(0, () => paint(cx, false));
        QV.v[i] = grabView();
      }
    });
    followCamera();
    paintIn(0, () => paint(cx, false));
  } else { followCamera(); paint(cx, false); }
  paintLens();
  nameViews();
}

/* ---- The small window with what the chosen camera sees, while you work in another view ---- */
const LENS = { off: false, id: 0, pose: null };
const lensRect = () => { const w = Math.round(clamp(FW * 0.27, 190, 330)), h = Math.round((w * 9) / 16); return [12, FH - h - 12, w, h]; };
function lensCam() {
  const c = !LENS.off && !multi() && sel?.it?.t === 'cam_pin' ? sel.it : null;
  if (!c || activeCamId === c.id || FW < 420 || FH < 230) return null;
  if (QV.on && QV.v.some((s, i) => i !== QV.act && s.cam === c.id)) return null;
  return start3() ? c : null;
}
function paintLens() {
  const c = lensCam(), el = $('cam-lens');
  if (c) {
    cg.style.display = 'block';
    borrowed(() => {
      const names = O.names;
      [OX, OY, VW, VH] = lensRect();
      D3 = true; activeCamId = c.id; O.names = false;
      setPose(LENS.pose || cameraViewPose(c));
      try { paintIn(0, () => paint3(cx, true)); } finally { O.names = names; }
    });
  }
  if (LENS.id === (c?.id || 0) && !c) return;
  if (!c) { LENS.id = 0; el.hidden = true; syncDim(); return; }
  const [x, y, w, h] = lensRect(), n = c.title || tname('cam_pin'), css = `left:${x}px;top:${y}px;width:${w}px;height:${h}px`;
  if (LENS.id !== c.id) { LENS.id = c.id; el.hidden = false; }
  if (el.style.cssText !== css) el.style.cssText = css;
  const s = el.querySelector('.lens-name');
  if (s.textContent !== n) s.textContent = n;
}
/** Steers a camera from its window; the view you work in stays where it is. */
function steer(c, f) {
  borrowed(() => {
    [OX, OY, VW, VH] = lensRect();
    D3 = true; activeCamId = c.id; pilotCam = false;
    setPose(LENS.pose || cameraViewPose(c));
    f();
    LENS.pose = getPose();
    applyViewPoseToCamera(c);
  });
  syncInspectorLiveNumbers(c);
  draw(1);
}
function buildLens() {
  const L = t(), el = $('cam-lens');
  el.innerHTML = `<div class="lens-bar"><span class="lens-name"></span><button type="button" data-lens="in" title="${esc(L.btnJumpCam)}">⤢</button><button type="button" data-lens="set" title="${esc(L.camUpdateHere)}">⟳</button><button type="button" data-lens="off" title="${esc(L.camLensOff)}">×</button></div><div class="lens-pad" title="${esc(L.camLensTip)}"></div>`;
  LENS.id = 0;
  const one = () => doc.items.find((i) => i.id === LENS.id), pad = el.querySelector('.lens-pad');
  el.querySelector('[data-lens="in"]').onclick = () => { const c = one(); if (c) flyToCamera(c); };
  el.querySelector('[data-lens="set"]').onclick = () => { const c = one(); if (c) updateCameraToCurrentView(c); };
  el.querySelector('[data-lens="off"]').onclick = () => { LENS.off = true; draw(1); toast('info', L.camLensBack, 4200); };
  let wheelEnd = 0;
  pad.onpointerdown = (e) => {
    const c = one();
    if (!c) return;
    e.preventDefault();
    pad.setPointerCapture(e.pointerId);
    const slide = e.button === 1 || e.shiftKey;
    let x = e.clientX, y = e.clientY, mv = 0;
    pad.onpointermove = (m) => {
      const dx = m.clientX - x, dy = m.clientY - y; x = m.clientX; y = m.clientY;
      if (!dx && !dy) return;
      mv = 1;
      steer(c, () => { if (slide) panBy(dx, dy); else if (c.flat) orbitAbout([view.x, view.y, tz], -dx * 0.0065, dy * 0.006); else lookBy(dx * ((2 * PERSP) / VH), -dy * ((2 * PERSP) / VH)); });
    };
    pad.onpointerup = pad.onpointercancel = () => { pad.onpointermove = pad.onpointerup = pad.onpointercancel = null; LENS.pose = null; if (mv) commit(); };
  };
  pad.oncontextmenu = (e) => e.preventDefault();
  pad.onwheel = (e) => {
    const c = one();
    if (!c) return;
    e.preventDefault();
    steer(c, () => { const u = clamp(-e.deltaY, -240, 240) / 120; if (c.flat) view.k *= 1.14 ** u; else setTarget(add3s([view.x, view.y, tz], camBasis(yaw, pit).f, u * clamp((c.dist || 85) * 0.08, 1, 40))); });
    clearTimeout(wheelEnd);
    wheelEnd = window.setTimeout(() => { LENS.pose = null; commit(); }, 260);
  };
}

/* The names in the corners of the views, their menus, and the edges between them. */
let VP = null;
function buildViews() {
  const L = t(), el = $('views');
  el.innerHTML = QUAD.map((_, i) => `<div class="vp" data-vp="${i}"><button type="button" class="vp-name" aria-haspopup="menu" title="${esc(L.vpMenuTip)}"><span></span><i aria-hidden="true">▾</i></button><button type="button" class="vp-max" title="${esc(L.vpMaxTip)}"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7"/></svg></button></div>`).join('') +
    '<div class="vp-gx"></div><div class="vp-gy"></div><div class="vp-gc"></div>';
  VP = [...el.querySelectorAll('.vp')].map((d, i) => {
    const [name, max] = d.querySelectorAll('button');
    name.onclick = () => viewMenu(i, name);
    max.onclick = () => { pickView(i); setQuad(false); cv.focus(); };
    return { d, label: name.firstElementChild, s: '' };
  });
  for (const [c, x, y] of [['.vp-gx', 1, 0], ['.vp-gy', 0, 1], ['.vp-gc', 1, 1]]) {
    const g = el.querySelector(c), box = $('mapbox');
    g.onpointerdown = (e) => {
      if (e.button) return;
      g.setPointerCapture(e.pointerId);
      g.classList.add('dragging');
      const r = box.getBoundingClientRect();
      g.onpointermove = (m) => {
        // Close to the middle the edge catches on it.
        const at_ = (v) => { const u = clamp(v, 0.12, 0.88); return Math.abs(u - 0.5) < 0.012 ? 0.5 : u; };
        if (x) QV.x = at_((m.clientX - r.left) / r.width);
        if (y) QV.y = at_((m.clientY - r.top) / r.height);
        layoutViews(); draw(1);
      };
      g.onpointerup = g.onpointercancel = () => { g.onpointermove = g.onpointerup = g.onpointercancel = null; g.classList.remove('dragging'); saveViews(); };
    };
    g.ondblclick = () => { if (x) QV.x = 0.5; if (y) QV.y = 0.5; layoutViews(); saveViews(); draw(1); };
  }
  placeViews();
}
function placeViews() {
  if (!VP) return;
  $('mapbox').classList.toggle('quad', QV.on);
  VP.forEach(({ d }, i) => {
    d.hidden = !QV.on && i > 0;
    if (QV.on) { const [x, y, w, h] = viewRect(i); d.style.cssText = `left:${x}px;top:${y}px;width:${w}px;height:${h}px`; } else d.style.cssText = '';
  });
  $('views').style.setProperty('--gx', Math.round(FW * QV.x) + 'px');
  $('views').style.setProperty('--gy', Math.round(FH * QV.y) + 'px');
  nameViews();
}
function nameViews() {
  if (!VP || !doc) return;
  for (let i = 0; i < (QV.on ? 4 : 1); i++) {
    const s = QV.on && i !== QV.act ? QV.v?.[i] : undefined, v = VP[i], n = viewName(s), on = QV.on && i === QV.sel;
    if (v.s !== n) v.label.textContent = v.s = n;
    if (v.on !== on) v.d.classList.toggle('on', (v.on = on));
  }
}
const pickView = (i) => { if (QV.on) { QV.sel = i; enterView(i); draw(1); } };
/** Back to an ordinary perspective from any flat or camera view. */
function perspView() { orthoAuto = true; snapTriadView('iso'); }
function viewItems() {
  const L = t(), V = L.triadViews, is = (id) => D3 && activeCamId == null && viewName() === viewName({ yaw: TRIAD_VIEWS[id][1], pit: TRIAD_VIEWS[id][2], ortho: TRIAD_VIEWS[id][3] ? 1 : 0, D3: true });
  const go = (id, key) => ({ label: V[id === 'isom' ? id : TRIAD_VIEWS[id][0]], key, on: is(id), run: () => snapTriadView(id) });
  return [
    { label: L.viewPersp, on: D3 && activeCamId == null && ortho < 0.5, run: perspView },
    go('isom', keyT('view.isom')), go('+z', keyT('view.top')), go('-x', keyT('view.left')), go('+x', keyT('view.right')), go('-y', keyT('view.front')), go('+y', keyT('view.back')),
    { label: L.viewPlan, key: keyT('view.3d'), on: !D3, run: () => set3(false) },
    '-',
    ...getCameras().map((c, i) => ({ label: c.title || L.camDefaultTitle(i + 1), key: i < 9 ? `Alt+${i + 1}` : '', icon: '📷', on: activeCamId === c.id || undefined, run: () => flyToCamera(c) })),
    { label: L.camAddHere, key: keyT('cam.add'), run: saveCurrentViewAsCamera },
    ...(activeCamId != null ? [{ label: L.camPilot, on: pilotCam, run: togglePilotCamera }, { label: L.camExitView, run: () => exitCameraView(false) }, { label: L.camDelete, run: () => deleteCamera(getActiveCamera()) }] : []),
    '-',
    { label: L.menuFit, key: keyT('view.fit'), run: fitView },
    { label: L.menuQuad, key: keyT('view.quad'), on: QV.on, run: () => setQuad(!QV.on) },
  ];
}
function viewMenu(i, btn) {
  if (openMenu === 'vp' + i) { closeMenus(); return; }
  closeMenus(); closeBasicFlyout(); hideTip();
  pickView(i);
  openMenu = 'vp' + i;
  const r = btn.getBoundingClientRect(), el = $('app-menu');
  fillMenu(el, viewItems());
  placeMenu(el, QV.on ? r.left : r.right - el.offsetWidth, r.bottom + 3);
}

/* ---- Toolbar: transform tools, then slots that hold a family of tools (Photoshop / Cinema 4D style) ---- */
const GIZMO_SLOTS = [['all', 'Q'], ['move', 'W'], ['rotate', 'E'], ['scale', 'S']];
const lineIcon = (d) => `<svg class="g-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const GIZMO_ICONS = {
  all: lineIcon('<path d="M6 3.5l12.5 8-6 1.6 3 6.1-2.7 1.3-3-6.1L6 18.6z" fill="currentColor" stroke-width="1"/>'),
  move: lineIcon('<path d="M12 2.5v19M2.5 12h19M9 5.5l3-3 3 3M9 18.5l3 3 3-3M18.5 9l3 3-3 3M5.5 9l-3 3 3 3"/>'),
  rotate: lineIcon('<path d="M20.5 12a8.5 8.5 0 1 1-2.8-6.3"/><path d="M20.8 2.8v4.4h-4.4"/>'),
  scale: lineIcon('<rect x="3.5" y="12.5" width="8" height="8" rx="1"/><path d="M11 3.5h9.5V13M20.5 3.5l-8 8"/>'),
};

// key: press the letter to pick the slot's tool, press it again to step through the family.
const PS_ZONES = [
  [
    { id: 'road', key: 'P', items: ['pen', 'ang', 'arc', 'ring', 'plr', 'plo', 'join', 'wid', 'wet', 'ice', 'field', 'verge', 'fence', 'turnl', 'turnr', 'block'] },
    { id: 'arena', key: 'A', items: ['arena', 'wall'] },
    { id: 'elev', key: 'H', items: ['up', 'down', 'gap', 'drop', 'dip', 'hump', 'kick', 'tl', 'tr'] },
    { id: 'bridge', key: 'B', items: ['brw', 'brl', 'brs', 'tun'] },
  ],
  [
    { id: 'world', key: 'N', items: ['mount', 'rock', 'rock_brush', 'pool', 'river', 'wfall', 'bldg', 'bunker', 'pine', 'waterfall', 'cave', 'mineshaft', 'rail', 'train'] },
    { id: 'blockout', key: 'O', items: ['blockout', 'grandstand', 'gate', 'lighttower', 'fueltank', 'container', 'crane', 'helipad', 'garage'] },
    { id: 'vfx', key: '', items: ['vfx_rain', 'vfx_snow', 'vfx_lightning', 'vfx_storm', 'vfx_tornado'] },
  ],
  [
    { id: 'combat', key: 'K', items: ['spawn', ...Object.keys(SPAWN_TINT), 'boss', 'weapon', 'heal', 'shield', 'portal', 'jpad'] },
    { id: 'traps', key: 'T', items: ['rtrap', 'rtrap_brush', 'mine', 'flame', 'crusher', 'hazard', 'saw', 'laser', 'thorns', 'cata', 'ball'] },
    { id: 'secrets', key: 'U', items: ['easter', 'secretwall', 'switch'] },
    { id: 'prizes', key: 'I', items: ['start', 'finish', 'blue', 'orange', 'box', 'turbo'] },
  ],
  [
    { id: 'blueprint', key: 'J', items: ['group', 'zone', 'prompt_pin', 'cam_pin', 'scale_ref', 'flow_arrow', 'safezone', 'deathzone'] },
    { id: 'measure', key: 'M', items: ['rule', 'note'] },
    { id: 'erase', key: 'D', items: ['erase'] },
  ],
];
const PS_SLOTS = PS_ZONES.flat();
// The letter of a slot and of a transform mode is whatever the settings say.
for (const s of PS_SLOTS) { s.def = s.key ? ['Key' + s.key] : []; Object.defineProperty(s, 'key', { get: () => keyT('slot.' + s.id) }); }
for (const g of GIZMO_SLOTS) { g.def = ['Key' + g[1]]; Object.defineProperty(g, 1, { get: () => keyT('gizmo.' + g[0]) }); }
const PS_SLOT_BY_ID = Object.fromEntries(PS_SLOTS.map((s) => [s.id, s]));
const slotActiveTool = Object.fromEntries(PS_SLOTS.map((s) => [s.id, s.items[0]]));
// 1 or 2: icons in one or two columns; 3: a wide panel with the names beside the icons.
let psCols = (() => { try { return clamp(+globalThis.localStorage?.getItem('threadtrack_ps_cols') || 1, 1, 3); } catch { return 1; } })();
let openFlyoutSlot = null;
const POPOVERS = ['tool-flyout', 'ps-search-pop', 'ps-sym-pop', 'ps-env-pop', 'te-select-pop', 'te-color-pop'];

const slotForTool = (tp) => PS_SLOTS.find((s) => s.items.includes(tp)) || null;

const underBars = () => $('workspace').getBoundingClientRect().top + 4;
function positionFlyoutNextTo(pop, anchorBtn) {
  const r = anchorBtn.getBoundingClientRect();
  const h = pop.offsetHeight || 240;
  pop.style.left = Math.round($('left-rail').getBoundingClientRect().right + 4) + 'px';
  pop.style.top = Math.round(clamp(r.top - 4, underBars(), Math.max(underBars(), window.innerHeight - h - 30))) + 'px';
}

function closeBasicFlyout() {
  openFlyoutSlot = null;
  if (!openMenu) { clearTimeout(hoverTimer); $('app-submenu').hidden = true; }
  for (const id of POPOVERS) {
    const el = $(id);
    if (el && !el.hidden) el.hidden = true;
  }
  for (const b of document.querySelectorAll('#left-rail .open, #gizmo-bar .open, .te-select.open, .te-color-btn.open')) {
    b.classList.remove('open');
    b.setAttribute('aria-expanded', 'false');
  }
}

/* ---- Bespoke ThreadCreator Theme Widgets (Custom Select, HSL/Swatch Color Picker & Number Steppers) ---- */
const TE_SWATCHES = [
  '#d4ff3a', '#38bdf8', '#c084fc', '#fb923c', '#ff4d6d', '#47d98c',
  '#f5c451', '#60a5fa', '#a855f7', '#f97316', '#ef4444', '#14b8a6',
  '#fde047', '#93c5fd', '#e9d5ff', '#fdba74', '#fda4af', '#86efac',
  '#f1f2f4', '#94a3b8', '#64748b', '#475569', '#2b2f3a', '#16181f',
];

function hexToHsl(hex) {
  let h = (hex || '#8fb6ff').replace('#', '').trim();
  if (h.length === 3) h = h.split('').map((c) => c + c).join('');
  if (h.length !== 6) h = '8fb6ff';
  const r = parseInt(h.slice(0, 2), 16) / 255;
  const g = parseInt(h.slice(2, 4), 16) / 255;
  const b = parseInt(h.slice(4, 6), 16) / 255;
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn;
  let hh = 0, s = 0, l = (mx + mn) / 2;
  if (d > 1e-6) {
    s = l > 0.5 ? d / (2 - mx - mn) : d / (mx + mn);
    if (mx === r) hh = ((g - b) / d + (g < b ? 6 : 0)) / 6;
    else if (mx === g) hh = ((b - r) / d + 2) / 6;
    else hh = ((r - g) / d + 4) / 6;
  }
  return [Math.round(hh * 360), Math.round(s * 100), Math.round(l * 100)];
}

function hslToHex(hh, s, l) {
  s /= 100; l /= 100;
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((hh / 60) % 2) - 1));
  const m = l - c / 2;
  let r = 0, g = 0, b = 0;
  if (hh < 60) [r, g, b] = [c, x, 0];
  else if (hh < 120) [r, g, b] = [x, c, 0];
  else if (hh < 180) [r, g, b] = [0, c, x];
  else if (hh < 240) [r, g, b] = [0, x, c];
  else if (hh < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  const toH = (v) => clamp(Math.round((v + m) * 255), 0, 255).toString(16).padStart(2, '0');
  return '#' + toH(r) + toH(g) + toH(b);
}

function placePopoverNear(pop, btn) {
  const r = btn.getBoundingClientRect();
  pop.style.minWidth = Math.max(150, Math.round(r.width)) + 'px';
  const pw = pop.offsetWidth || Math.max(160, r.width);
  const ph = pop.offsetHeight || 180;
  if (btn.closest('#gizmo-bar.vertical')) {
    const left = clamp(Math.round(r.right + 6), 8, Math.max(8, window.innerWidth - pw - 8));
    const top = clamp(Math.round(r.top), underBars(), Math.max(underBars(), window.innerHeight - ph - 12));
    pop.style.left = left + 'px';
    pop.style.top = top + 'px';
    return;
  }
  const left = clamp(Math.round(r.left), 8, Math.max(8, window.innerWidth - pw - 8));
  const spaceBelow = window.innerHeight - r.bottom - 10;
  const top = spaceBelow >= ph || spaceBelow >= r.top ? Math.round(r.bottom + 4) : Math.max(48, Math.round(r.top - ph - 4));
  pop.style.left = left + 'px';
  pop.style.top = top + 'px';
}

function openCustomSelect(selEl, btn) {
  const pop = $('te-select-pop');
  if (!pop) return;
  const wasOpen = btn.classList.contains('open') && !pop.hidden;
  closeBasicFlyout();
  if (wasOpen) return;
  const chkSvg = '<svg class="te-opt-chk" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>';
  const opts = Array.from(selEl.options || []);
  pop.innerHTML = opts.map((opt) => {
    const on = opt.value === selEl.value;
    return `<button type="button" class="te-opt${on ? ' on' : ''}" data-val="${esc(opt.value)}" role="option" aria-selected="${on}"><span>${esc(opt.textContent)}</span>${on ? chkSvg : ''}</button>`;
  }).join('');
  for (const ob of pop.querySelectorAll('[data-val]')) {
    ob.onclick = () => {
      selEl.value = ob.dataset.val;
      const lbl = btn.querySelector('.te-select-lbl');
      if (lbl) lbl.textContent = selEl.options[selEl.selectedIndex]?.textContent || ob.textContent;
      closeBasicFlyout();
      selEl.dispatchEvent(new Event('change', { bubbles: true }));
    };
  }
  pop.hidden = false;
  btn.classList.add('open');
  btn.setAttribute('aria-expanded', 'true');
  placePopoverNear(pop, btn);
}

function openCustomColor(inpEl, btn) {
  const pop = $('te-color-pop');
  if (!pop) return;
  const wasOpen = btn.classList.contains('open') && !pop.hidden;
  closeBasicFlyout();
  if (wasOpen) return;
  let [hh, ss_, ll] = hexToHsl(inpEl.value || '#8fb6ff');

  const applyHex = (hex, fireChange = false) => {
    inpEl.value = hex;
    const chip = btn.querySelector('.te-color-chip');
    const txt = btn.querySelector('.te-color-hex');
    if (chip) chip.style.background = hex;
    if (txt) txt.textContent = hex.toUpperCase();
    const pv_ = pop.querySelector('.te-hex-preview');
    const hi_ = pop.querySelector('.te-hex-input');
    if (pv_) pv_.style.background = hex;
    if (hi_ && document.activeElement !== hi_) hi_.value = hex.toUpperCase();
    for (const sw of pop.querySelectorAll('.te-sw')) sw.classList.toggle('on', sw.dataset.hex.toLowerCase() === hex.toLowerCase());
    inpEl.dispatchEvent(new Event('input', { bubbles: true }));
    if (fireChange) inpEl.dispatchEvent(new Event('change', { bubbles: true }));
  };

  pop.innerHTML =
    `<div class="te-swatches">${TE_SWATCHES.map((c) => `<button type="button" class="te-sw${c.toLowerCase() === (inpEl.value || '').toLowerCase() ? ' on' : ''}" data-hex="${c}" style="background:${c}" title="${c}"></button>`).join('')}</div>` +
    `<div class="te-hsl-row"><span>H</span><input type="range" class="te-hue" id="te-c-h" min="0" max="360" value="${hh}"></div>` +
    `<div class="te-hsl-row"><span>S</span><input type="range" id="te-c-s" min="0" max="100" value="${ss_}"></div>` +
    `<div class="te-hsl-row"><span>L</span><input type="range" id="te-c-l" min="12" max="90" value="${ll}"></div>` +
    `<div class="te-hex-row"><span class="te-hex-preview" style="background:${esc(inpEl.value)}"></span><input type="text" class="te-hex-input" value="${esc((inpEl.value || '#8fb6ff').toUpperCase())}" maxlength="7" spellcheck="false"></div>`;

  for (const sw of pop.querySelectorAll('.te-sw')) {
    sw.onclick = () => {
      const hex = sw.dataset.hex;
      [hh, ss_, ll] = hexToHsl(hex);
      if ($('te-c-h')) $('te-c-h').value = hh;
      if ($('te-c-s')) $('te-c-s').value = ss_;
      if ($('te-c-l')) $('te-c-l').value = ll;
      applyHex(hex, true);
    };
  }
  const syncSliders = (done) => {
    hh = +$('te-c-h').value; ss_ = +$('te-c-s').value; ll = +$('te-c-l').value;
    applyHex(hslToHex(hh, ss_, ll), done);
  };
  for (const sid of ['te-c-h', 'te-c-s', 'te-c-l']) {
    const sl = $(sid);
    if (sl) { sl.oninput = () => syncSliders(false); sl.onchange = () => syncSliders(true); }
  }
  const hexIn = pop.querySelector('.te-hex-input');
  if (hexIn) {
    hexIn.onchange = () => {
      const v = hexIn.value.trim();
      if (/^#[0-9a-fA-F]{6}$/.test(v)) {
        [hh, ss_, ll] = hexToHsl(v);
        if ($('te-c-h')) $('te-c-h').value = hh;
        if ($('te-c-s')) $('te-c-s').value = ss_;
        if ($('te-c-l')) $('te-c-l').value = ll;
        applyHex(v.toLowerCase(), true);
      }
    };
  }

  pop.hidden = false;
  btn.classList.add('open');
  placePopoverNear(pop, btn);
}

function enhanceThemeControls(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  const chevSvg = '<svg class="te-select-chev" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>';

  // 1. Upgrade native <select> -> custom ThreadCreator obsidian dropdown
  for (const selEl of root.querySelectorAll('select:not([data-te-up])')) {
    selEl.dataset.teUp = '1';
    selEl.classList.add('te-select-hidden');
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'te-select';
    btn.setAttribute('aria-haspopup', 'listbox');
    btn.setAttribute('aria-expanded', 'false');
    const curText = selEl.options?.[selEl.selectedIndex]?.textContent || selEl.value || '';
    btn.innerHTML = `<span class="te-select-lbl">${esc(curText)}</span>${chevSvg}`;
    btn.onclick = (e) => { e.stopPropagation(); openCustomSelect(selEl, btn); };
    selEl.parentNode?.insertBefore(btn, selEl.nextSibling);
  }

  // 2. Upgrade native <input type="color"> -> custom ThreadCreator Studio Palette + HSL picker
  for (const colEl of root.querySelectorAll('input[type="color"]:not([data-te-up])')) {
    colEl.dataset.teUp = '1';
    colEl.classList.add('te-select-hidden');
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'te-color-btn';
    const val = (colEl.value || '#8fb6ff').toUpperCase();
    btn.innerHTML = `<span class="te-color-chip" style="background:${esc(val)}"></span><span class="te-color-hex">${esc(val)}</span>`;
    btn.onclick = (e) => { e.stopPropagation(); openCustomColor(colEl, btn); };
    colEl.parentNode?.insertBefore(btn, colEl.nextSibling);
  }

  // 3. Upgrade .row <input type="number"> -> custom dark ▲ / ▼ micro-steppers
  for (const numEl of root.querySelectorAll('.row input[type="number"]:not([data-te-up])')) {
    numEl.dataset.teUp = '1';
    const wrap = document.createElement('span');
    wrap.className = 'te-num-wrap';
    numEl.parentNode?.insertBefore(wrap, numEl);
    wrap.appendChild(numEl);
    const col = document.createElement('span');
    col.className = 'te-step-col';
    const upB = document.createElement('button');
    upB.type = 'button'; upB.className = 'te-step-btn'; upB.tabIndex = -1; upB.textContent = '▲';
    const dnB = document.createElement('button');
    dnB.type = 'button'; dnB.className = 'te-step-btn'; dnB.tabIndex = -1; dnB.textContent = '▼';
    const stepBy = (dir) => {
      const st_ = parseFloat(numEl.step) || 1;
      const mn = numEl.min !== '' ? parseFloat(numEl.min) : -1e9;
      const mx = numEl.max !== '' ? parseFloat(numEl.max) : 1e9;
      const cur = parseFloat(numEl.value) || 0;
      const next = Math.round(clamp(cur + dir * st_, mn, mx) * 100) / 100;
      numEl.value = next;
      numEl.dispatchEvent(new Event('input', { bubbles: true }));
      numEl.dispatchEvent(new Event('change', { bubbles: true }));
    };
    upB.onclick = () => stepBy(1);
    dnB.onclick = () => stepBy(-1);
    col.appendChild(upB); col.appendChild(dnB);
    wrap.appendChild(col);
  }

  // 4. Dragging a number's label changes the number (Shift: ×10, Alt: ×0.1); a plain click still focuses the field
  for (const tag of root.querySelectorAll('.xyz-tag:not([data-te-up]), .row label[for]:not([data-te-up])')) {
    const inp = tag.htmlFor ? $(tag.htmlFor) : tag.parentElement?.querySelector('input[type="number"]');
    if (inp?.type !== 'number') continue;
    tag.dataset.teUp = '1';
    tag.classList.add('scrub');
    tag.onpointerdown = (ev) => {
      if (ev.button !== 0) return;
      tag.setPointerCapture(ev.pointerId);
      const x0 = ev.clientX, v0 = parseFloat(inp.value) || 0, st_ = parseFloat(inp.step) || 1;
      const lo = inp.min === '' ? -1e9 : +inp.min, hi = inp.max === '' ? 1e9 : +inp.max;
      let moved = false;
      tag.onpointermove = (me) => {
        if (!moved && Math.abs(me.clientX - x0) < 4) return;
        moved = true;
        const v = v0 + Math.round((me.clientX - x0) / 4) * st_ * (me.shiftKey ? 10 : me.altKey ? 0.1 : 1);
        inp.value = Math.round(clamp(v, lo, hi) * 100) / 100;
        inp.dispatchEvent(new Event('input', { bubbles: true }));
      };
      tag.onpointerup = tag.onpointercancel = () => {
        tag.onpointermove = tag.onpointerup = tag.onpointercancel = null;
        if (!moved) return;
        tag.addEventListener('click', (ce) => ce.preventDefault(), { once: true });
        inp.dispatchEvent(new Event('change', { bubbles: true }));
      };
    };
  }
}

const toolRowHtml = (id, sub = '') => {
  const key = TOOL_KEYS[id] ? `<kbd class="flyout-kbd">${esc(TOOL_KEYS[id])}</kbd>` : '';
  return `<button type="button" role="menuitemradio" aria-checked="${id === tool}" class="flyout-item${id === tool ? ' on' : ''}" data-fly="${id}" data-tip-title="${esc(tname(id))}" data-tip-desc="${esc(thint(id))}">` +
    `${toolIconHtml(id)}<span class="flyout-item-name">${esc(tname(id))}</span>${sub ? `<span class="flyout-item-sub">${esc(sub)}</span>` : ''}${key}</button>`;
};

function pickTool(id) {
  setTool(id);
  cv.focus();
}

function openSlotFlyout(slotId, anchorBtn) {
  const slot = PS_SLOT_BY_ID[slotId], pop = $('tool-flyout');
  if (!slot || !anchorBtn) return;
  const wasSame = openFlyoutSlot === slotId;
  closeBasicFlyout();
  if (wasSame) return;
  hideTip();
  openFlyoutSlot = slotId;
  pop.innerHTML =
    `<div class="flyout-head"><span>${esc(t().groups[slotId])}</span>${slot.key ? `<kbd class="flyout-kbd">${slot.key}</kbd>` : ''}</div>` +
    slot.items.map((id) => toolRowHtml(id)).join('');
  for (const b of pop.querySelectorAll('[data-fly]')) b.onclick = () => pickTool(b.dataset.fly);
  pop.hidden = false;
  anchorBtn.classList.add('open');
  anchorBtn.setAttribute('aria-expanded', 'true');
  positionFlyoutNextTo(pop, anchorBtn);
}

/* ---- Add menu: categories with side menus, and a search over every tool.
   Shift+A opens it at the pointer; Ctrl+F and the magnifier open it next to the toolbar. ---- */
let searchPick = 0;
let addCats = [];
let hoverTimer = 0;

// A moving pointer crosses other rows on its way to an open side menu, so switching waits a moment.
function hoverSoon(fn) {
  clearTimeout(hoverTimer);
  if ($('app-submenu').hidden) fn(); else hoverTimer = window.setTimeout(fn, 130);
}

const toolMenuItem = (tp) => ({ label: tname(tp), icon: toolIconHtml(tp), key: TOOL_KEYS[tp], run: () => pickTool(tp) });

function buildAddCats() {
  const L = t(), names = { all: L.tools.sel, move: L.gizmoMove, rotate: L.gizmoRotate, scale: L.gizmoScale };
  addCats = [
    { label: L.addTransform, icon: GIZMO_ICONS.all, key: keyT('gizmo.all'), sub: GIZMO_SLOTS.map(([m, key]) => ({ label: names[m], icon: GIZMO_ICONS[m], key, run: () => { setGizmoMode(m); cv.focus(); } })) },
    ...PS_SLOTS.map((s) => (s.items.length > 1
      ? { label: L.groups[s.id], icon: toolIconHtml(s.items[0]), key: s.key, sub: s.items.map(toolMenuItem) }
      : { ...toolMenuItem(s.items[0]), key: s.key })),
  ];
}

function renderSearchResults() {
  const res = $('ps-search-results'), L = t();
  const q = toolSearchQuery.trim().toLowerCase();
  $('tool-filter-clear').hidden = !toolSearchQuery;
  $('app-submenu').hidden = true;
  searchPick = 0;
  if (!q) {
    buildAddCats();
    res.innerHTML = addCats.map((c, i) => `<button type="button" role="menuitem" class="flyout-item" data-cat="${i}"${c.sub ? ' aria-haspopup="menu"' : ''} data-no-tip>${c.icon}<span class="flyout-item-name">${esc(c.label)}</span>${c.key ? `<kbd class="flyout-kbd">${c.key}</kbd>` : ''}<span class="menu-arr" aria-hidden="true">${c.sub ? '▸' : ''}</span></button>`).join('');
    for (const b of res.querySelectorAll('[data-cat]')) {
      const c = addCats[+b.dataset.cat];
      b.onclick = () => { if (c.sub) openSubmenu(b, c.sub, true); else c.run(); };
      b.onpointerenter = () => hoverSoon(() => {
        markSearchPick(0, b);
        if (c.sub) openSubmenu(b, c.sub); else $('app-submenu').hidden = true;
      });
    }
  } else {
    const rank = (id, slot) => {
      const name = tname(id).toLowerCase();
      if (name.startsWith(q)) return 4;
      if (name.includes(q) || id.includes(q)) return 3;
      if (L.groups[slot.id].toLowerCase().includes(q)) return 2;
      return thint(id).toLowerCase().includes(q) ? 1 : 0;
    };
    const matches = PS_SLOTS.flatMap((slot) => slot.items.map((id) => ({ id, slot, r: rank(id, slot) }))).filter((m) => m.r).sort((a, b) => b.r - a.r);
    res.innerHTML = matches.length
      ? matches.map(({ id, slot }) => toolRowHtml(id, L.groups[slot.id])).join('')
      : `<div class="menu-empty">${esc(L.psNoMatch)}</div>`;
    for (const b of res.querySelectorAll('[data-fly]')) b.onclick = () => pickTool(b.dataset.fly);
  }
  markSearchPick();
}

function markSearchPick(step = 0, row = null) {
  const rows = [...$('ps-search-results').querySelectorAll('.flyout-item')];
  if (!rows.length) return null;
  searchPick = row ? rows.indexOf(row) : mod(searchPick + step, rows.length);
  rows.forEach((b, i) => b.classList.toggle('pick', i === searchPick));
  if (step) rows[searchPick].scrollIntoView({ block: 'nearest' });
  return rows[searchPick];
}

function addMenuKeys(e) {
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { $('app-submenu').hidden = true; markSearchPick(e.key === 'ArrowDown' ? 1 : -1); }
  else if (e.key === 'Enter') markSearchPick()?.click();
  else if (e.key === 'ArrowRight' && !toolSearchQuery) { const b = markSearchPick(); if (b?.getAttribute('aria-haspopup')) b.click(); }
  else if (e.key === 'Escape') { closeBasicFlyout(); cv.focus(); }
  else return;
  e.preventDefault();
  e.stopPropagation();
}

function toggleSearchPop(atPointer = false) {
  const pop = $('ps-search-pop'), btn = $('ps-search-btn');
  const wasOpen = !pop.hidden;
  closeMenus();
  closeBasicFlyout();
  if (wasOpen) return;
  hideTip();
  toolSearchQuery = $('tool-filter').value = '';
  renderSearchResults();
  pop.hidden = false;
  if (atPointer) {
    pop.style.left = Math.round(clamp(winPtr.x - 28, 8, Math.max(8, window.innerWidth - pop.offsetWidth - 8))) + 'px';
    pop.style.top = Math.round(clamp(winPtr.y - 24, underBars(), Math.max(underBars(), window.innerHeight - pop.offsetHeight - 30))) + 'px';
  } else {
    btn.classList.add('open');
    positionFlyoutNextTo(pop, btn);
  }
  $('tool-filter').focus();
}

function toggleBarPop(popId, btnId, html) {
  const pop = $(popId), btn = $(btnId);
  const wasOpen = !pop.hidden;
  closeBasicFlyout();
  closeMenus();
  if (wasOpen) return null;
  hideTip();
  pop.innerHTML = html;
  pop.hidden = false;
  btn.classList.add('open');
  btn.setAttribute('aria-expanded', 'true');
  placePopoverNear(pop, btn);
  return pop;
}

function toggleSymPop() {
  const L = t();
  const pop = toggleBarPop('ps-sym-pop', 'ps-sym-btn',
    `<div class="flyout-head"><span>${esc(L.symLabel)}</span></div><p class="pop-note">${esc(L.symTip)}</p>` +
    [['off', L.symOff], ['x', L.symX], ['y', L.symY], ['r4', L.symR4]]
      .map(([k, lbl]) => `<button type="button" class="te-opt${O.sym === k ? ' on' : ''}" data-sym="${k}">${esc(lbl)}</button>`).join(''));
  for (const b of pop?.querySelectorAll('[data-sym]') || []) {
    b.onclick = () => { O.sym = b.dataset.sym; closeBasicFlyout(); buildGizmoBar(); draw(1); };
  }
}

const OVERLAYS = [['pts', 'optPts'], ['names', 'optNames'], ['slope', 'optSlope'], ['vfx', 'optVfx'], ['grid', 'optGrid'], ['links', 'optLinks'], ['secrets', 'optSecrets']];
function setOverlay(k, on) {
  O[k] = on;
  persistPrefs();
  ensureVfxLoop();
  draw(k === 'vfx' || k === 'grid' ? 1 : 0);
}

function toggleEnvPop() {
  const L = t();
  const pop = toggleBarPop('ps-env-pop', 'ps-env-btn',
    `<div class="flyout-head"><span>${esc(L.displayHeading)}</span></div>` +
    OVERLAYS.map(([k, s]) => `<label class="check-row"><input type="checkbox" data-ov="${k}" ${O[k] ? 'checked' : ''}><span>${esc(L[s])}</span></label>`).join('') +
    `<p class="slope-legend"><span class="slope-dots"><i style="background:#ff9a4d"></i><i style="background:#58b7ff"></i></span><span>${esc(L.slopeLegend)}</span></p>`);
  for (const c of pop?.querySelectorAll('[data-ov]') || []) c.onchange = () => setOverlay(c.dataset.ov, c.checked);
}

/* ---- Toolbar ---- */
function applyRailColumns() {
  const rail = $('left-rail');
  const room = rail.clientHeight - 62;
  const need = (GIZMO_SLOTS.length + PS_SLOTS.length) * 35 + PS_ZONES.length * 9;
  // One column when it fits, two when the window is too short for it (or when the user asked for two).
  rail.classList.toggle('cols-2', psCols === 2 || (psCols === 1 && room > 0 && need > room));
  rail.classList.toggle('wide', psCols === 3);
}

function buildLeftSidebar() {
  const L = t(), cur = slotForTool(tool);
  applyRailColumns();
  $('ps-cols-btn').textContent = psCols > 1 ? '«' : '»';
  $('ps-cols-btn').title = L.psColsTip;
  $('ps-cols-btn').setAttribute('aria-pressed', String(psCols > 1));
  $('ps-search-btn').title = L.psSearchTip;
  $('left-rail').setAttribute('aria-label', L.btnToggleLeft);
  if (cur) slotActiveTool[cur.id] = tool;

  const btn = (attr, on, key, name, desc, icon, more) =>
    `<button type="button" class="ps-slot${on ? ' on' : ''}" ${attr} aria-label="${esc(name)}" aria-pressed="${on}" data-tip-title="${esc(name)}" data-tip-desc="${esc(desc)}"${key ? ` data-tip-key="${key}"` : ''}${more ? ' aria-haspopup="menu" aria-expanded="false"' : ''}>${icon}<span class="ps-label">${esc(name)}</span>${more ? '<span class="ps-corner" aria-hidden="true"></span>' : ''}</button>`;

  const gizmoNames = { all: L.tools.sel, move: L.gizmoMove, rotate: L.gizmoRotate, scale: L.gizmoScale };
  const gizmoTips = { all: L.gizmoAllTip, move: L.gizmoMoveTip, rotate: L.gizmoRotateTip, scale: L.gizmoScaleTip };
  const groups = [
    GIZMO_SLOTS.map(([m, key]) => btn(`data-gzmode="${m}"`, tool === 'sel' && GIZMO.mode === m, key, gizmoNames[m], gizmoTips[m], GIZMO_ICONS[m], false)),
    ...PS_ZONES.map((zone) => zone.map((s) => {
      const rep = slotActiveTool[s.id], more = s.items.length > 1;
      return btn(`data-ps-slot="${s.id}"`, cur === s, s.key, tname(rep), thint(rep) + (more ? ` ${L.slotMore}` : ''), toolIconHtml(rep), more);
    })),
  ];
  $('left').innerHTML = groups.map((g) => `<div class="ps-group">${g.join('')}</div>`).join('');

  for (const b of $('left').querySelectorAll('[data-gzmode]')) b.onclick = () => { setGizmoMode(b.dataset.gzmode); cv.focus(); };
  for (const b of $('left').querySelectorAll('[data-ps-slot]')) wireSlot(b, PS_SLOT_BY_ID[b.dataset.psSlot]);
}

// Click picks the slot's current tool. Holding, right-clicking, or clicking the active slot again opens
// the family, and a press can be dragged onto a tool and released there. Alt+click steps to the next tool.
function wireSlot(b, slot) {
  const more = slot.items.length > 1;
  let timer = 0, held = false;
  b.onpointerdown = (e) => {
    held = false;
    if (e.button !== 0 || !more) return;
    timer = window.setTimeout(() => {
      held = true;
      if (openFlyoutSlot !== slot.id) openSlotFlyout(slot.id, b);
      document.addEventListener('pointerup', (u) => document.elementFromPoint(u.clientX, u.clientY)?.closest('#tool-flyout [data-fly]')?.click(), { once: true });
    }, 260);
  };
  b.onpointerup = b.onpointerleave = () => clearTimeout(timer);
  b.onclick = (e) => {
    if (held) { held = false; return; }
    if (e.altKey) stepSlot(slot);
    else if (more && slotForTool(tool) === slot) openSlotFlyout(slot.id, b);
    else pickTool(slotActiveTool[slot.id]);
  };
  b.oncontextmenu = (e) => { e.preventDefault(); if (more) openSlotFlyout(slot.id, b); };
}

function stepSlot(slot) {
  pickTool(slot.items[(slot.items.indexOf(slotActiveTool[slot.id]) + 1) % slot.items.length]);
}

function pressSlot(slot) {
  if (slotForTool(tool) === slot) stepSlot(slot);
  else pickTool(slotActiveTool[slot.id]);
}

function refreshTools() {
  buildLeftSidebar();
  buildGizmoBar();
  options();
}

const num = (id, n, v, a, b, st_ = 1, range = 1) =>
  `<div class="row"><label for="${id}">${esc(n)}</label><input type="number" id="${id}" value="${Math.round(v * 100) / 100}" min="${a}" max="${b}" step="${st_}">${
    range ? `<input type="range" aria-label="${esc(n)}" data-for="${id}" value="${v}" min="${a}" max="${b}" step="${st_}">` : ''
  }</div>`;

function wire(id, fn, done) {
  const n = $(id), r = document.querySelector(`[data-for="${id}"]`);
  if (!n) return;
  const f = (v) => { v = +v; if (!Number.isFinite(v)) return; fn(clamp(v, +n.min, +n.max)); draw(); };
  n.oninput = () => { if (n.value === '') return; f(n.value); if (r) r.value = n.value; };
  n.onchange = () => done && done();
  if (r) { r.oninput = () => { n.value = r.value; f(r.value); }; r.onchange = () => done && done(); }
}

function setTool(tp) {
  tool = tp;
  jA = null; act = null; hover = null; PL = null; BST = null;
  if (tp !== 'sel') { clearPointSel(); sel = null; OPS.S.ed = 0; OPS.S.psel = []; }
  closeBasicFlyout();
  refreshTools();
  panel();
  draw();
  ensureVfxLoop();
}

/** The display and snapping buttons drop their labels when the tool's settings need the room. */
function fitOptBar() {
  const el = $('opts'), bar = el?.parentElement;
  if (!el || !bar) return;
  bar.classList.remove('tight', 'more');
  if (el.scrollWidth > el.clientWidth + 1) bar.classList.add('tight');
  if (el.scrollWidth > el.clientWidth + 1) bar.classList.add('more');
}

const liqOptions = (on) => LIQUIDS.map((k) => `<option value="${k}" ${k === on ? 'selected' : ''}>${esc(t().liqs[k])}</option>`).join('');
const rockRows = (id, form = 'boulder', tone = 'grey', any = false) => {
  const L = t(), opt = (l, on, names) => l.map((k) => `<option value="${k}" ${k === on ? 'selected' : ''}>${esc(names[k])}</option>`).join('');
  return `<div class="row"><label>${esc(L.optRockForm)}</label><select id="${id}form">${opt([...(any ? ['mix'] : []), ...ROCK_FORMS], form, L.rockForms)}</select></div><div class="row"><label>${esc(L.optRockTone)}</label><select id="${id}tone">${opt(ROCK_TONES, tone, L.rockTones)}</select></div>`;
};

function options() {
  cv.style.cursor = tool === 'sel' ? 'default' : 'crosshair';
  const L = t(), tp = tool, p = P[tp], o = IT[tp];

  let body = '';

  if (tp === 'sel' && OPS.S.ed) {
    body += num('osoft', L.optSoftMid, O.soft, 10, 400, 10) + num('oesoft', L.optSoftEdge, O.esoft, 0, 200, 5) +
      `<label class="check-row"><input type="checkbox" id="owhole" ${O.whole ? 'checked' : ''}><span>${esc(L.optWholeRoad)}</span></label>`;
  } else if (tp === 'sel') {
    body +=
      num('osoft', L.optSoft, O.soft, 10, 400, 10) +
      `<label class="check-row"><input type="checkbox" id="owhole" ${O.whole ? 'checked' : ''}><span>${esc(L.optWholeRoad)}</span></label>`;
  }
  if (tp === 'field') body += num('ofw', L.optWidth, O.fwid, 10, 200) + num('ofs', L.optSlow, O.fslow, 0, 90, 5);
  if (tp === 'verge') {
    body += `<div class="row w"><select id="osd" aria-label="${esc(L.optSideAria)}">${['both', 'left', 'right'].map((k) => `<option value="${k}" ${p.sd === k ? 'selected' : ''}>${esc(sideName(k))}</option>`).join('')}</select></div>` +
      num('ow', L.optWidth, p.w, 2, 80) + num('oh', L.optSlow, p.h, 0, 90, 5);
  }
  if (tp === 'fence') body += `<div class="row w"><select id="osd" aria-label="${esc(L.optSideAria)}">${['near', 'both', 'left', 'right'].map((k) => `<option value="${k}" ${p.sd === k ? 'selected' : ''}>${esc(k === 'near' ? L.optFenceNear : sideName(k))}</option>`).join('')}</select></div>` + num('oh', L.optFenceH, p.h, 0.5, 20, 0.5);
  if (tp === 'wfall') body += num('oh', L.optFallH, p.h, 0.5, 200, 0.5);
  if (tp === 'ang' || tp === 'arc') body += num('oast', L.optAngStep, O.ast, 1, 90);
  if (tp === 'ang') body += num('oarad', L.optTurnRad, O.arad, 0, 150);
  if (tp === 'arc') body += num('orr', L.optCornerRad, O.rr, 3, 200);
  if (tp === 'plr' || tp === 'plo') body += `<div class="row w"><div class="kind-row">${['stone', 'asphalt', 'earth', 'wood', 'metal', 'sand', 'field'].map((k) => `<button type="button" class="kind ${O.pk === k ? 'on' : ''}" data-pk="${k}">${esc(kindShort(k))}</button>`).join('')}</div></div>`;
  if (['pen', 'ring', 'ang', 'arc'].includes(tp)) {
    body += `<div class="row w"><div class="kind-row">${['asphalt', 'earth', 'stone', 'wood', 'metal', 'sand']
      .map((k) => `<button type="button" class="kind ${O.kind === k ? 'on' : ''}" data-k="${k}">${esc(kindShort(k))}</button>`).join('')}</div></div>` +
      `<div class="row w"><label>${esc(L.optRoadCond)}</label><div class="kind-row">${['dry', 'wet', 'ice']
        .map((cd) => `<button type="button" class="kind ${O.cond === cd ? 'on' : ''}" data-cond="${cd}">${esc(L.roadConds[cd])}</button>`).join('')}</div></div>` +
      num('owidth', L.optWidth, O.width, 4, 80);
  }
  if (tp === 'pool') body += `<div class="row w"><div class="kind-row">${['free', 'r', 'o'].map((k) => `<button type="button" class="kind ${O.psh === k ? 'on' : ''}" data-psh="${k}">${esc(L.poolShapes[k])}</button>`).join('')}</div></div>`;
  if (tp === 'river' || tp === 'pool') body += `<div class="row"><label>${esc(L.optLiquid)}</label><select id="oliq">${liqOptions(O.liq)}</select></div>` + (O.liq === 'custom' ? `<div class="row"><label>${esc(L.optColor)}</label><input type="color" id="olqc" value="${esc(O.lqc)}"></div>` : '');
  if (tp === 'river') body += num('orwid', L.optWidth, O.rwid, 6, 200) + num('ordeep', L.optDepth, O.rdeep, 1, 40, 0.5);
  if (tp === 'pool') body += num('olow', L.optLevel, O.low, 0, 20, 0.1) + num('ordeep', L.optDepth, O.rdeep, 1, 40, 0.5) + `<label class="check-row"><input type="checkbox" id="orim" ${O.rim ? 'checked' : ''}><span>${esc(L.optRim)}</span></label>` + (O.psh === 'free' ? num('osm', L.optSmooth, O.smooth, 0, 60) : '');
  if (tp === 'rock_brush') body += rockRows('o', O.rockForm, P.rock.tone, true) + num('orkr', L.optBrushRadius, O.rockR, 6, 120) + num('orkg', L.optSpacing, O.rockGap, 2, 60) + num('orks', L.optSize, P.rock.size, 2, 80);
  if (tp === 'rock') body += rockRows('o', p.form, p.tone);
  if (tp === 'ball') body += num('obevery', L.optBallEvery, O.bevery, 0.5, 60, 0.5) + num('obspeed', L.optBallSpeed, O.bspeed, 5, 200, 5);
  if (tp === 'rail') body += num('orailw', L.optWidth, O.railWid, 6, 36);
  if (tp === 'pen' || tp === 'field' || tp === 'river' || tp === 'rail') body += num('osm', L.optSmooth, O.smooth, 0, 60);
  if (tp === 'wid') body += num('owid', L.optNewWidth, O.wid, 4, 200);
  if (tp === 'erase') body += num('oer', L.optEraserSize, O.er, 2, 100) + `<label class="check-row"><input type="checkbox" id="oroad" ${O.erRoad ? 'checked' : ''}><span>${esc(L.optCutRoad)}</span></label>`;

  if (tp === 'rtrap_brush') {
    body +=
      num('osc_r', L.optBrushRadius, O.scatterRadius, 15, 160, 5) +
      num('osc_n', L.optScatterCount, O.scatterCount, 1, 45, 1) +
      `<button type="button" class="btn primary small" id="btn-scatter-now">${esc(L.btnScatterNow)}</button>`;
  }

  if (FEAT[tp] && tp !== 'wfall' && (FEAT[tp].step || FEAT[tp].bell)) {
    body += num('oh', tp === 'gap' ? L.optGapDrop : tp === 'dip' || tp === 'drop' ? L.optDepth : L.optHeight, p.h, tp === 'gap' ? -10 : 0, 60, 0.5);
  }
  if (FEAT[tp]?.tilt) body += num('oh', L.optTiltDeg, p.h, 1, 60);

  if (o && !o.one && tp !== 'note') {
    if (tp === 'arena') {
      body +=
        `<div class="row"><label>${esc(L.optShape)}</label><select id="oshape">${['oct', 'circle', 'rect'].map((s) => `<option value="${s}" ${p.shape === s ? 'selected' : ''}>${esc(L.arenaShapes[s])}</option>`).join('')}</select></div>` +
        `<div class="row"><label>${esc(L.optMaterial)}</label><select id="omat">${['concrete', 'asphalt', 'metal', 'sand', 'earth'].map((m) => `<option value="${m}" ${p.mat === m ? 'selected' : ''}>${esc(L.arenaMats[m])}</option>`).join('')}</select></div>` +
        num('osz', L.optSize, p.size, 40, 420, 10) +
        num('owh', L.optWallH, p.wallH, 0, 35, 1) +
        num('oh', L.optElev, p.h, 0, 80, 1);
    } else {
      if (tp === 'weapon') {
        body += `<div class="row"><label>${esc(L.optWeaponType)}</label><select id="owep">${Object.keys(WEAPON_COLOR).map((w) => `<option value="${w}" ${p.weapon === w ? 'selected' : ''}>${esc(L.weapons[w])}</option>`).join('')}</select></div>`;
      }
      if (tp === 'hazard') {
        body += `<div class="row"><label>${esc(L.optHazardType)}</label><select id="omat">${['lava', 'acid', 'electric'].map((m) => `<option value="${m}" ${p.mat === m ? 'selected' : ''}>${esc(L.hazardMats[m])}</option>`).join('')}</select></div>`;
      }
      if (tp === 'portal') {
        body += `<div class="row"><label>${esc(L.optPortalPair)}</label><div class="kind-row">${['A', 'B', 'C', 'D'].map((pr) => `<button type="button" class="kind ${p.pair === pr ? 'on' : ''}" data-pair="${pr}">${pr}</button>`).join('')}</div></div>`;
      }
      if (tp === 'scale_ref') {
        body += `<div class="row"><label>${esc(L.optScaleRef)}</label><select id="oref">${['car', 'truck', 'human'].map((rk) => `<option value="${rk}" ${p.refKind === rk ? 'selected' : ''}>${esc(L.scaleRefKinds[rk])}</option>`).join('')}</select></div>`;
      }
      if (tp === 'flow_arrow') {
        body += `<div class="row"><label>${esc(L.optFlowKind)}</label><select id="oflow">${['route', 'flank', 'sightline', 'ambush'].map((fk) => `<option value="${fk}" ${p.flowKind === fk ? 'selected' : ''}>${esc(L.flowKinds[fk])}</option>`).join('')}</select></div>`;
      }
      if (tp === 'prompt_pin') {
        body += `<div class="row"><label>${esc(L.optPriority)}</label><select id="oprio">${['hero', 'gameplay', 'detail'].map((pk) => `<option value="${pk}" ${p.priority === pk ? 'selected' : ''}>${esc(L.priorities[pk])}</option>`).join('')}</select></div>`;
      }
      if (tp === 'blockout') {
        body += `<div class="row"><label>${esc(L.optShape)}</label><select id="oshape">${BLOCK_SHAPES.map((sk) => `<option value="${sk}" ${p.shape === sk ? 'selected' : ''}>${esc(L.blockoutShapes[sk])}</option>`).join('')}</select></div>`;
      }
      if (['zone', 'blockout', 'container'].includes(tp)) {
        body += `<div class="row"><label>${esc(L.optColor)}</label><input type="color" id="ocol" value="${esc(p.color || '#8fb6ff')}"></div>`;
      }
      if (!['bldg', 'bunker', 'wall', 'secretwall', 'waterfall', 'cave', 'mineshaft', 'train', 'grandstand', 'gate', 'lighttower', 'fueltank', 'container', 'crane', 'garage', 'blockout', 'deathzone', 'flow_arrow', 'scale_ref', 'prompt_pin', 'cam_pin'].includes(tp)) {
        body += num('osz', tp === 'kick' ? L.optLength : L.optSize, p.size, 2, ['mount', 'zone', 'safezone'].includes(tp) || o.g === 'vfx' ? 360 : Math.max(40, o.size * 2.5), ['mount', 'zone', 'safezone'].includes(tp) || o.g === 'vfx' ? 5 : 0.5);
      }
      if (tp === 'train') {
        body += num('ocars', L.optCars, p.cars || 3, 1, 6, 1) + num('ospd', L.optSpeed, p.speed ?? 16, 0, 60, 2);
      }
      if (o.f?.includes('w')) body += num('ow', L.optWidth, p.w, 4, 120, 1);
      if (o.f?.includes('d')) body += num('od', L.optDepthDim, p.d, 4, 120, 1);
      if (o.f?.includes('h')) {
        const hMax = tp === 'mount' || tp === 'bldg' ? 180 : tp === 'vfx_tornado' ? 120 : tp === 'waterfall' || tp === 'cave' ? 90 : tp === 'crusher' || tp === 'jpad' ? 40 : 25;
        body += num('oh', o.g === 'prize' ? L.optAirHeight : L.optHeight, p.h, 0, hMax, 0.5);
      }
      if ('destructible' in o) body += `<label class="check-row"><input type="checkbox" id="odest" ${p.destructible ? 'checked' : ''}><span>${esc(L.optDestructible)}</span></label>`;
      if (tp === 'easter') body += `<label class="check-row"><input type="checkbox" id="ohid" ${p.hidden ? 'checked' : ''}><span>${esc(L.optHiddenSecret)}</span></label>`;
      if (o.R) body += num('oR', L.optBrushRadius, p.R, 6, 120);
      if (o.gap || o.R) body += num('ogap', L.optSpacing, p.gap, 1, Math.max(60, o.gap * 3));
      if (o.g === 'prize') body += num('orow', L.optPerRow, p.row, 1, 8) + num('osp', L.optRowSpacing, p.sp, 2, 12, 0.5);
    }
  }

  const el = $('opts'), gizmoName = { all: L.tools.sel, move: L.gizmoMove, rotate: L.gizmoRotate, scale: L.gizmoScale };
  const ed = tp === 'sel' && OPS.S.ed, hint = ed ? withKeys(L.editHint) : tp === 'sel' && D3 ? withKeys(L.opt3dHint) : thint(tp);
  $('hint').textContent = hint;
  $('hint').title = hint;
  el.innerHTML =
    `<div class="opt-tool">${tp === 'sel' ? GIZMO_ICONS[GIZMO.mode] : toolIconHtml(tp)}<b>${esc(ed ? L.editPts : tp === 'sel' ? gizmoName[GIZMO.mode] : tname(tp))}</b></div>` + body;
  el.scrollLeft = 0;

  if ($('oliq')) $('oliq').onchange = (e) => { O.liq = e.target.value; options(); };
  if ($('olqc')) $('olqc').oninput = (e) => (O.lqc = e.target.value);
  for (const b of el.querySelectorAll('[data-psh]')) b.onclick = () => { O.psh = b.dataset.psh; options(); };
  wire('olow', (v) => (O.low = v));
  if ($('orim')) $('orim').onchange = (e) => (O.rim = e.target.checked);
  wire('orkr', (v) => (O.rockR = v));
  wire('orkg', (v) => (O.rockGap = v));
  wire('orks', (v) => { P.rock.h = (P.rock.h / P.rock.size) * v; P.rock.size = v; });
  if ($('oform')) $('oform').onchange = (e) => { if (tp === 'rock_brush') O.rockForm = e.target.value; else P.rock.form = e.target.value; };
  if ($('otone')) $('otone').onchange = (e) => (P.rock.tone = e.target.value);
  wire('osoft', (v) => (O.soft = v));
  wire('oesoft', (v) => (O.esoft = v));
  wire('oast', (v) => (O.ast = v));
  wire('oarad', (v) => (O.arad = v));
  wire('orr', (v) => (O.rr = v));
  wire('ordeep', (v) => (O.rdeep = v));
  for (const b of el.querySelectorAll('[data-pk]')) b.onclick = () => { O.pk = b.dataset.pk; options(); };
  wire('owidth', (v) => (O.width = v));
  wire('orwid', (v) => (O.rwid = v));
  wire('orailw', (v) => (O.railWid = v));
  wire('obevery', (v) => (O.bevery = v));
  wire('obspeed', (v) => (O.bspeed = v));
  wire('ofw', (v) => (O.fwid = v));
  wire('ofs', (v) => (O.fslow = v));
  if ($('osd')) $('osd').onchange = (e) => (p.sd = e.target.value);
  wire('osm', (v) => (O.smooth = v));
  wire('owid', (v) => (O.wid = v));
  wire('oer', (v) => (O.er = v));
  wire('osc_r', (v) => (O.scatterRadius = v));
  wire('osc_n', (v) => (O.scatterCount = Math.round(v)));
  if ($('btn-scatter-now')) {
    $('btn-scatter-now').onclick = () => {
      const n = scatterRandomTraps({ count: O.scatterCount });
      commit();
      toast('ok', t().statScattered(n));
    };
  }
  if (p) {
    wire('oh', (v) => (p.h = v));
    wire('owh', (v) => (p.wallH = v));
    wire('osz', (v) => { p.size = v; if (tp === 'arena') { p.w = v; p.d = Math.round(v * 0.78); } });
    wire('ow', (v) => (p.w = v));
    wire('od', (v) => (p.d = v));
    wire('oR', (v) => (p.R = v));
    wire('ogap', (v) => (p.gap = v));
    wire('orow', (v) => (p.row = Math.round(v)));
    wire('osp', (v) => (p.sp = v));
    wire('ocars', (v) => (p.cars = Math.round(v)));
    wire('ospd', (v) => (p.speed = v));
    if ($('oshape')) $('oshape').onchange = (e) => (p.shape = e.target.value);
    if ($('omat')) $('omat').onchange = (e) => (p.mat = e.target.value);
    if ($('owep')) $('owep').onchange = (e) => (p.weapon = e.target.value);
    if ($('oref')) $('oref').onchange = (e) => (p.refKind = e.target.value);
    if ($('oflow')) $('oflow').onchange = (e) => (p.flowKind = e.target.value);
    if ($('oprio')) $('oprio').onchange = (e) => (p.priority = e.target.value);
    if ($('ocol')) $('ocol').oninput = (e) => (p.color = e.target.value);
    if ($('odest')) $('odest').onchange = (e) => (p.destructible = e.target.checked);
    if ($('ohid')) $('ohid').onchange = (e) => (p.hidden = e.target.checked);
    for (const b of el.querySelectorAll('[data-pair]')) b.onclick = () => { p.pair = b.dataset.pair; options(); };
  }
  if ($('owhole')) $('owhole').onchange = (e) => (O.whole = e.target.checked);
  if ($('oroad')) $('oroad').onchange = (e) => (O.erRoad = e.target.checked);
  for (const b of el.querySelectorAll('[data-k]')) b.onclick = () => { O.kind = b.dataset.k; options(); };
  for (const b of el.querySelectorAll('[data-cond]')) b.onclick = () => { O.cond = b.dataset.cond; options(); };
  enhanceThemeControls(el);
  fitOptBar();
}

/* ---- Arena Readiness Analyzer ---- */
function analyzeArena() {
  const counts = { spawns: 0, weapons: 0, heals: 0, shields: 0, traps: 0, easter: 0, secretWalls: 0, destructibles: 0, world: 0, arenas: 0 };
  const portals = {};
  const tags = new Set();
  const switches = [];

  for (const i of doc.items) {
    if (i.tag) tags.add(i.tag);
    if (i.destructible) counts.destructibles++;
    if (i.t === 'spawn' || SPAWN_TINT[i.t]) counts.spawns++;
    else if (i.t === 'weapon') counts.weapons++;
    else if (i.t === 'heal') counts.heals++;
    else if (i.t === 'shield') counts.shields++;
    else if (i.t === 'easter') counts.easter++;
    else if (i.t === 'secretwall') counts.secretWalls++;
    else if (i.t === 'arena') counts.arenas++;
    else if (i.t === 'portal') portals[i.pair || 'A'] = (portals[i.pair || 'A'] || 0) + 1;
    else if (i.t === 'switch') switches.push(i);
    if (['saw', 'laser', 'thorns', 'cata', 'rtrap', 'mine', 'flame', 'crusher', 'hazard'].includes(i.t)) counts.traps++;
    if (['mount', 'rock', 'bldg', 'bunker', 'wall'].includes(i.t)) counts.world++;
  }

  const L = t();
  const warnings = [];
  if (doc.mode !== 'racing') {
    if (counts.spawns < 4) warnings.push(L.warnNeedSpawns);
    if (counts.heals + counts.shields === 0) warnings.push(L.warnNeedHeal);
    if (counts.weapons === 0) warnings.push(L.warnNeedWeapon);
  }
  for (const [pair, cnt] of Object.entries(portals)) {
    if (cnt < 2) warnings.push(L.warnPortalUnpaired(pair));
  }
  for (const sw of switches) {
    if (sw.targetTag && !tags.has(sw.targetTag)) warnings.push(L.warnSwitchMissingTarget(sw.targetTag));
  }
  return { counts, warnings };
}

function climb(p) {
  let u = 0, d = 0;
  for (const e of p) if (e.r) {
    const n = Math.ceil(e.len / STEP); let z = at(e.r, e.a).z;
    for (let i = 1; i <= n; i++) { const y = at(e.r, Math.min(e.a + (e.len * i) / n, e.r.closed ? 1e9 : geo(e.r).L)).z; if (y > z) u += y - z; else d += z - y; z = y; }
  }
  return [u, d];
}

/* ==== Pro Camera System: Exact Lens Placement, Smooth Fly-To, Pilot Mode, 3D Frustums & Switcher Strip ==== */
let activeCamId = null;
let pilotCam = false;
let lastCamId = null;
let camAnimRaf = 0;

function getCameras() {
  return (doc?.items || []).filter((i) => i.t === 'cam_pin');
}
function getActiveCamera() {
  return activeCamId != null ? (doc?.items || []).find((i) => i.id === activeCamId && i.t === 'cam_pin') || null : null;
}

function cameraViewPose(camIt) {
  const p = pos(camIt);
  const eyeX = p.x;
  const eyeY = p.y;
  const eyeZ = itemZ(camIt) + (camIt.h ?? 18);
  const rad = ((camIt.rot || 0) * Math.PI) / 180;
  const targetYaw = rad + Math.PI;
  const targetPit = clamp(((camIt.pitch ?? 24) * Math.PI) / 180, -1.5, 1.57);
  const dist = clamp(camIt.dist || 85, 5, 6000);
  const targetK = (VH || 720) / 2 / PERSP / dist;
  const cp = Math.cos(targetPit);
  const ox = cp * Math.cos(targetYaw), oy = cp * Math.sin(targetYaw), oz = Math.sin(targetPit);
  return {
    x: eyeX - ox * dist,
    y: eyeY - oy * dist,
    z: eyeZ - oz * dist,
    yaw: targetYaw,
    pit: targetPit,
    k: targetK,
    ortho: camIt.flat ? 1 : 0,
  };
}

function applyViewPoseToCamera(camIt) {
  if (!camIt) return;
  ortho = camIt.flat ? 1 : 0; orthoAuto = false;
  // A flat view is drawn from very far away; the camera itself stands as far as a lens would.
  const f = camBasis(yaw, pit).f, d = VH / 2 / PERSP / view.k;
  putCamera(camIt, view.x - f[0] * d, view.y - f[1] * d, tz - f[2] * d);
  camIt.rot = Math.round(mod((yaw * 180) / Math.PI + 180, 360) * 10) / 10;
  camIt.pitch = Math.round(clamp((pit * 180) / Math.PI, -85, 90) * 10) / 10;
  camIt.dist = Math.round(clamp(d, 5, 6000) * 10) / 10;
}
const lensZ = (c) => itemZ(c) + (c.h ?? 18);
/** Stands the lens of a camera at a point; the pole under it becomes as long as it has to. */
function putCamera(c, x, y, z) {
  const r1 = (v) => Math.round(v * 10) / 10;
  delete c.r; delete c.s; delete c.side; delete c.zOff;
  c.x = r1(x); c.y = r1(y);
  const h = z - baseItemZ(c);
  c.h = r1(clamp(h, 2, 2500));
  if (h < 2) c.zOff = r1(clamp(h - 2, -40, 0));
}
/** Points a camera at a place. */
function aimCamera(c, P, eye = [pos(c).x, pos(c).y, lensZ(c)]) {
  const d = [P[0] - eye[0], P[1] - eye[1], P[2] - eye[2]], n = hyp(...d);
  if (n < 1) return;
  if (hyp(d[0], d[1]) > 0.5) c.rot = Math.round(mod((Math.atan2(d[1], d[0]) * 180) / Math.PI, 360) * 10) / 10;
  c.pitch = Math.round(clamp((-Math.asin(d[2] / n) * 180) / Math.PI, -85, 90) * 10) / 10;
  c.dist = Math.round(clamp(n, 5, 6000) * 10) / 10;
}
/** What a camera looks at. */
function cameraTarget(c) { const p = cameraViewPose(c); return [p.x, p.y, p.z]; }
/** Turns a camera to one of the standard views. It keeps looking at the same place, or frames the whole map. */
function cameraToView(c, id, whole = false) {
  const V = TRIAD_VIEWS[id];
  borrowed(() => {
    D3 = true;
    [OX, OY, VW, VH] = [0, 0, 960, 540];
    const p = cameraViewPose(c), y = V ? V[1] : p.yaw, a = V ? V[2] : p.pit;
    if (V) { if (V[3]) c.flat = true; else delete c.flat; }
    setPose(whole ? framePose(scenePoints().filter((q) => Number.isFinite(q[0])), { y, p: a, o: c.flat ? 1 : 0, fill: 0.88 }) : { ...p, yaw: y, pit: a, ortho: c.flat ? 1 : 0 });
    cam();
    applyViewPoseToCamera(c);
  });
  commit();
}
function deleteCamera(c) {
  if (!c) return;
  doc.items = doc.items.filter((i) => i !== c);
  if (sel?.it === c) sel = null;
  if (activeCamId === c.id) exitCameraView(false);
  commit();
  toast('info', t().camDeleted(c.title || tname('cam_pin')), 4200);
}

function onViewportCameraMoved() {
  if (activeCamId == null) return;
  const ac = getActiveCamera();
  if (!ac) { activeCamId = null; pilotCam = false; renderCamViewfinder(); buildCamStrip(); return; }
  if (pilotCam) {
    applyViewPoseToCamera(ac);
    syncInspectorLiveNumbers(ac);
    renderCamViewfinder();
  } else {
    exitCameraView(false);
  }
}

function exitCameraView(clearSel = false) {
  const wasActive = activeCamId != null;
  if (wasActive) lastCamId = activeCamId;
  activeCamId = null;
  pilotCam = false;
  if (clearSel && sel?.it?.t === 'cam_pin') sel = null;
  if (wasActive) meshOld = true;
  renderCamViewfinder();
  buildCamStrip();
  if (wasActive) { panel(); draw(); }
}

function togglePilotCamera() {
  const ac = getActiveCamera();
  if (!ac) return;
  pilotCam = !pilotCam;
  renderCamViewfinder();
  buildCamStrip();
  draw(1);
}

function jumpToCamera(camIt, instant = true) {
  if (!camIt) return;
  if (!instant) { flyToCamera(camIt); return; }
  if (!D3) set3(true, true);
  stopNav();
  setPose(cameraViewPose(camIt));
  activeCamId = camIt.id;
  meshOld = true;
  sel = { it: camIt };
  renderCamViewfinder();
  buildCamStrip();
  panel();
  draw();
}

function flyToCamera(camIt) {
  if (!camIt) return;
  stopNav();
  const was2d = !D3;
  if (!D3) set3(true, true);
  const dst = cameraViewPose(camIt);
  activeCamId = camIt.id;
  meshOld = true;
  sel = { it: camIt };
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  renderCamViewfinder();
  buildCamStrip();
  panel();

  orthoAuto = false;
  animateTo(dst, was2d ? 0 : 420, () => { renderCamViewfinder(); syncViewButtons(); meshOld = true; });
}

/** Numpad 0: into the last used camera, and out of it again. */
function toggleCameraView() {
  if (activeCamId != null) { exitCameraView(false); return; }
  const cams = getCameras();
  if (!cams.length) { toast('info', t().navNoCamera, 2600); return; }
  flyToCamera(sel?.it?.t === 'cam_pin' ? sel.it : cams.find((c) => c.id === lastCamId) || cams[0]);
}

function saveCurrentViewAsCamera() {
  if (!doc) return;
  if (!D3) set3(true, true);
  const idx = getCameras().length + 1;
  const nc = mk('cam_pin', view.x, view.y, null);
  nc.title = t().camDefaultTitle(idx);
  if (ortho > 0.5) nc.flat = true;
  applyViewPoseToCamera(nc);
  const added = add(nc, false);
  activeCamId = added.id;
  pilotCam = false;
  sel = { it: added };
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  meshOld = true;
  commit();
  toast('ok', t().camSavedToast(added.title));
}

function updateCameraToCurrentView(camIt) {
  if (!camIt) return;
  if (!D3) set3(true, true);
  if (ortho > 0.5) camIt.flat = true; else delete camIt.flat;
  applyViewPoseToCamera(camIt);
  commit();
  toast('ok', t().camUpdatedToast(camIt.title || tname('cam_pin')));
}

function cycleCamera(dir = 1) {
  const cams = getCameras();
  if (!cams.length) return;
  const curIdx = cams.findIndex((c) => c.id === activeCamId);
  const nextIdx = curIdx < 0 ? (dir > 0 ? 0 : cams.length - 1) : mod(curIdx + dir, cams.length);
  flyToCamera(cams[nextIdx]);
}

function paintCameraFrustums3D(c) {
  const cams = getCameras();
  if (!cams.length) return;
  c.save();
  for (const it of cams) {
    if (it.id === activeCamId) continue;
    const isSel = sel && sel.it === it;
    const p = pos(it);
    const L0 = [p.x, p.y, itemZ(it) + (it.h ?? 18)];
    const rad = ((it.rot || 0) * Math.PI) / 180;
    const pitR = ((it.pitch ?? 24) * Math.PI) / 180;
    const cp = Math.cos(pitR);
    const fwd = [cp * Math.cos(rad), cp * Math.sin(rad), -Math.sin(pitR)];
    const rt = [Math.sin(rad), -Math.cos(rad), 0];
    const up = [rt[1] * fwd[2] - rt[2] * fwd[1], rt[2] * fwd[0] - rt[0] * fwd[2], rt[0] * fwd[1] - rt[1] * fwd[0]];
    const fD = isSel ? 42 : 24, hh = fD * 0.34, hw = hh * 1.55;
    const fc = [L0[0] + fwd[0] * fD, L0[1] + fwd[1] * fD, L0[2] + fwd[2] * fD];
    const mkC = (sx_, sy_) => [fc[0] + rt[0] * sx_ + up[0] * sy_, fc[1] + rt[1] * sx_ + up[1] * sy_, fc[2] + rt[2] * sx_ + up[2] * sy_];
    const c1 = mkC(-hw, hh), c2 = mkC(hw, hh), c3 = mkC(hw, -hh), c4 = mkC(-hw, -hh);
    const topTip = [fc[0] + up[0] * (hh * 1.38), fc[1] + up[1] * (hh * 1.38), fc[2] + up[2] * (hh * 1.38)];
    const topL = mkC(-hw * 0.35, hh), topR = mkC(hw * 0.35, hh);

    c.strokeStyle = isSel ? 'rgba(255,255,255,0.9)' : 'rgba(56,189,248,0.52)';
    c.lineWidth = isSel ? 1.8 : 1.15;
    if (it.flat) { const q = [[-hw, hh], [hw, hh], [hw, -hh], [-hw, -hh]].map(([a, b]) => [0, 1, 2].map((n) => L0[n] + rt[n] * a + up[n] * b)); [c1, c2, c3, c4].forEach((cr, n) => { poly3(c, [q[n], cr]); c.stroke(); }); poly3(c, q, true); c.stroke(); }
    else for (const cr of [c1, c2, c3, c4]) { poly3(c, [L0, cr]); c.stroke(); }
    poly3(c, [c1, c2, c3, c4], true);
    c.fillStyle = isSel ? 'rgba(255,255,255,0.1)' : 'rgba(56,189,248,0.06)';
    c.fill(); c.stroke();
    // Top orientation triangle notch
    poly3(c, [topL, topTip, topR], true);
    c.fillStyle = isSel ? '#ffffff' : '#38bdf8';
    c.fill();
  }
  c.restore();
}

function buildCamStrip() {
  const el = $('cam-strip');
  if (!el) return;
  const L = t();
  const cams = getCameras();
  if (activeCamId != null && !cams.some((c) => c.id === activeCamId)) {
    activeCamId = null; pilotCam = false;
  }
  const camIco = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M23 7l-7 5 7 5V7z"/><rect x="1" y="5" width="15" height="14" rx="2.5"/></svg>';
  let h = `<button type="button" class="cam-pill add" id="cam-add-here" title="${esc(withKeys(L.camAddHereTip))}">${camIco}<span>${esc(L.camAddHere)}</span></button>`;
  if (cams.length) {
    h += `<span class="cam-sep"></span>` +
      `<button type="button" class="cam-pill ico-only" id="cam-prev" title="${esc(L.camPrevTip)}">◀</button>` +
      `<div class="cam-list">` +
      `<button type="button" class="cam-pill${activeCamId == null ? ' on' : ''}" id="cam-free" title="${esc(L.camFreeTip)}">${esc(L.camFree)}</button>` +
      cams.map((c, idx) => {
        const lbl = c.title || L.camDefaultTitle(idx + 1);
        const short = lbl.length > 11 ? lbl.slice(0, 10) + '…' : lbl;
        return `<button type="button" class="cam-pill${activeCamId === c.id ? ' on' : ''}" data-camjump="${c.id}" title="${esc(lbl)} (Alt+${idx + 1})"><span class="cam-idx">${idx + 1}</span><span>${esc(short)}</span><span class="cam-x" data-camdel="${c.id}" title="${esc(L.camDelete)}">×</span></button>`;
      }).join('') +
      `</div>` +
      `<button type="button" class="cam-pill ico-only" id="cam-next" title="${esc(L.camNextTip)}">▶</button>`;
    if (activeCamId != null) {
      h += `<span class="cam-sep"></span>` +
        `<button type="button" class="cam-pill${pilotCam ? ' pilot-on' : ''}" id="cam-pilot" title="${esc(L.camPilotTip)}">${esc(L.camPilot)}</button>`;
    }
  }
  el.innerHTML = h;
  $('cam-add-here').onclick = saveCurrentViewAsCamera;
  if ($('cam-prev')) $('cam-prev').onclick = () => cycleCamera(-1);
  if ($('cam-next')) $('cam-next').onclick = () => cycleCamera(1);
  if ($('cam-free')) $('cam-free').onclick = () => exitCameraView(false);
  if ($('cam-pilot')) $('cam-pilot').onclick = togglePilotCamera;
  for (const b of el.querySelectorAll('[data-camjump]')) {
    b.onclick = (e) => {
      const x = e.target.closest('[data-camdel]');
      if (x) { deleteCamera(cams.find((q) => q.id === +x.dataset.camdel)); return; }
      const c = cams.find((x) => x.id === +b.dataset.camjump);
      if (c) flyToCamera(c);
    };
  }
}

function renderCamViewfinder() {
  const vf = $('cam-vf');
  if (!vf) return;
  const ac = D3 ? getActiveCamera() : null;
  if (!ac) { vf.hidden = true; vf.innerHTML = ''; return; }
  const L = t();
  const cams = getCameras();
  const idx = cams.findIndex((c) => c.id === ac.id) + 1;
  const title = ac.title || L.camDefaultTitle(idx);
  const p = pos(ac);
  const eyeZ = Math.round((itemZ(ac) + (ac.h ?? 18)) * 10) / 10;
  vf.hidden = false;
  vf.classList.toggle('pilot', pilotCam);
  vf.innerHTML =
    `<div class="cam-vf-badge-wrap"><div class="cam-vf-badge">` +
      `<span class="cam-vf-dot"></span>` +
      `<span>#${idx} · ${esc(title)}</span>` +
      `<span class="cam-vf-meta">Z:${eyeZ} · ${Math.round(ac.rot || 0)}°</span>` +
      `<button type="button" class="cam-vf-btn" id="vf-pilot">${esc(L.camPilot)}</button>` +
      `<button type="button" class="cam-vf-btn" id="vf-exit">${esc(L.camExitView)}</button>` +
    `</div></div>`;
  $('vf-pilot').onclick = togglePilotCamera;
  $('vf-exit').onclick = () => exitCameraView(false);
}


/* ---- Right dock: Scene outliner on top, Properties / Map tabs below ---- */
let rightTab = 'map';
let lastPanelSel = null;
let outlinerQuery = '';
const outlinerClosed = new Set();
const outlinerOpen = new Set();
const outlinerShut = new Set();
const OUT_LISTS = new Map();
const EYE_ON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/></svg>';
const EYE_OFF = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 4l16 16M9.6 5.9A9 9 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a17 17 0 0 1-3 3.7M6.3 7.6A16.500 16.500 0 0 0 2.500 12S6 18.500 12 18.500a9.200 9.200 0 0 0 4.200-1"/></svg>';
const GROUP_ICON = '<span class="t-ico"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"><rect x="3.5" y="3.5" width="9" height="9" rx="1.5"/><rect x="11.5" y="11.5" width="9" height="9" rx="1.5"/><path d="M15 4h5v5M4 15v5h5" stroke-linecap="round"/></svg></span>';
const selKey = () => {
  const pts = activePointSels();
  if (pts.length === 1) return `pt:${pts[0].r.id}:${pts[0].i}:${pts[0].k}`;
  if (pts.length > 1) return `pts:${pts.map((p) => `${p.r.id}.${p.i}.${p.k}`).join(',')}`;
  return multi() || sel?.it || sel?.f || sel?.r || null;
};

function showRightTab(tab) {
  rightTab = tab;
  for (const b of document.querySelectorAll('[data-rtab]')) {
    const on = b.dataset.rtab === tab;
    b.classList.toggle('on', on);
    b.setAttribute('aria-selected', String(on));
  }
  $('insp').hidden = tab !== 'props';
  $('info').hidden = tab !== 'map';
}

const itemLabel = (it) => it.title || (it.t === 'note' && it.text) || (it.t === 'portal' ? `${tname('portal')} ${it.pair || 'A'}` : tname(it.t));

const lockMark = (o) => (o.lock ? '🔒 ' : '');
function buildOutliner() {
  const L = t(), host = $('outliner');
  const q = outlinerQuery.trim().toLowerCase();
  const hit = (...s) => !q || s.some((v) => String(v).toLowerCase().includes(q));
  const cur = selKey(), eye = (key, off, some = false) => `<span class="ol-eye${off ? ' off' : ''}${some ? ' some' : ''}" role="button" data-eye="${key}" aria-pressed="${!off}" aria-label="${esc(off ? L.eyeShow : L.eyeHide)}" data-tip-title="${esc(off ? L.eyeShow : L.eyeHide)}">${off ? EYE_OFF : EYE_ON}</span>`;
  const row = (attr, on, icon, name, meta, depth, { open = null, key = '', off = false, isParent = false, childCount = 0 } = {}) =>
    `<div role="treeitem" tabindex="-1" aria-level="${depth}" aria-selected="${on}"${open === null ? '' : ` aria-expanded="${open}"`} class="ol-row${on ? ' sel' : ''}${off ? ' hid' : ''}${isParent ? ' is-parent' : ''}${depth > 1 ? ' is-child' : ''}" style="--d:${depth}" ${attr}>${open === null ? '<span class="ol-chev none"></span>' : `<span class="ol-chev" data-olx="${key}" aria-hidden="true"></span>`}${icon}<span class="ol-name">${esc(name)}</span>${isParent ? `<span class="ol-parent-badge">${childCount}</span>` : ''}<span class="ol-meta">${esc(meta)}</span>${key ? eye(key, off) : ''}</div>`;
  const groups = [], ids = new Map([...doc.roads, ...doc.items].map((o) => [o.id, o])), kids = new Map();
  // Without a search the list is a tree: children stand under their parent, parts inside their group.
  if (!q) for (const s of allObjs()) { const o = objOf(s), p = ids.get(o.par); if (p && (!o.grp || p.grp === o.grp)) { if (!kids.has(p.id)) kids.set(p.id, []); kids.get(p.id).push(s); } }
  const under = new Set([...kids.values()].flat().map(objOf));
  const line_ = (s, depth) => {
    const o = objOf(s), l = kids.get(o.id), open = l ? !outlinerShut.has(o.id) : null;
    const isParent = !!l?.length || (!s.r && o.t === 'group');
    const x = { open, key: keyOf(s), off: !!o.hide, isParent, childCount: l ? l.length : 0 };
    return (s.r
      ? row(`data-road="${o.id}"`, isSel(o) && !sel?.f, `<span class="road-dot" style="background:${roadColor(o)}"></span>`, o.name, lockMark(o) + (isPool(o) ? `#${o.id}` : m0(geo(o).L3)), depth, x) +
        (sel?.r === o && !multi() ? o.feats.map((f) => row(`data-feat="${f.id}"`, cur === f, toolIconHtml(f.t), tname(f.t), m0(f.a), depth + 1)).join('') : '')
      : row(`data-item="${o.id}"`, isSel(o), toolIconHtml(o.t), itemLabel(o), lockMark(o) + `#${o.id}`, depth, x)) + (open ? l.map((k) => line_(k, depth + 1)).join('') : '');
  };
  const deepSel = (l) => l.some((s) => isSel(objOf(s)) || (kids.has(objOf(s).id) && deepSel(kids.get(objOf(s).id))));

  const inGroup = new Set(), whole = wholeGroup();
  const grps = (doc.groups || []).filter((g) => hit(g.name)).map((g) => ({ g, list: members(g.id) }));
  if (!q) for (const { list } of grps) for (const s of list) inGroup.add(objOf(s));

  // Selectable Parent Group items prominently at the top of the Scene hierarchy
  const parentGroups = doc.items.filter((it) => it.t === 'group' && !inGroup.has(it) && !under.has(it) && hit(itemLabel(it), tname(it.t), it.tag || '', it.id)).map((it) => ({ it }));
  if (parentGroups.length) groups.push({ id: 'parents', icon: toolIconHtml('group'), name: L.outlParentsHeading, count: parentGroups.length, list: parentGroups });

  if (grps.length) groups.push({ id: 'groups', icon: GROUP_ICON, name: L.grpHeading, count: grps.length, list: grps.flatMap((x) => x.list), has: !!objOf(sel)?.grp, rows: () => grps.map(({ g, list }) => {
    const open = openGroup() === g.id || outlinerOpen.has(g.id);
    return row(`data-grp="${g.id}"`, whole === g, GROUP_ICON, g.name, String(list.length), 1, { open, key: 'g' + g.id, off: list.every((s) => objOf(s).hide), isParent: true, childCount: list.length }) + (open ? list.filter((s) => !under.has(objOf(s))).map((s) => line_(s, 2)).join('') : '');
  }).join('') });

  const listed = doc.roads.filter((r) => !inGroup.has(r) && !under.has(r) && hit(r.name, isPool(r) ? tname('pool') : kindName(r.kind), isWet(r) ? L.liqs[r.liq || 'water'] : '')).map((r) => ({ r }));
  const roads = listed.filter((s) => !isPool(s.r) && !isBall(s.r)), pools = listed.filter((s) => isPool(s.r)), balls = listed.filter((s) => isBall(s.r));
  if (roads.length) groups.push({ id: 'roads', icon: toolIconHtml('pen'), name: L.statsRoadsHeading, count: roads.length, list: roads });
  const bySlot = new Map([['world', pools], ['traps', balls]].filter(([, l]) => l.length));
  for (const it of doc.items) {
    if (it.t === 'group' || inGroup.has(it) || under.has(it) || !hit(itemLabel(it), tname(it.t), it.tag || '', it.id)) continue;
    const id = (slotForTool(it.t) || PS_SLOT_BY_ID.elev).id;
    if (!bySlot.has(id)) bySlot.set(id, []);
    bySlot.get(id).push({ it });
  }
  for (const s of PS_SLOTS) if (bySlot.has(s.id)) groups.push({ id: s.id, icon: toolIconHtml(s.items[0]), name: L.groups[s.id], count: bySlot.get(s.id).length, list: bySlot.get(s.id) });
  for (const g of groups) { g.has ??= deepSel(g.list); g.rows ??= () => g.list.map((s) => line_(s, 1)).join(''); OUT_LISTS.set(g.id, g.list); }

  const addParBtn = $('outl-add-parent');
  if (addParBtn) {
    addParBtn.hidden = false;
    addParBtn.innerHTML = `${lineIcon('<path d="M12 5v14M5 12h14"/>')}<span>${esc(L.attrNewParent.replace(/^\+\s*/, ''))}</span>`;
    addParBtn.dataset.tipTitle = L.attrNewParent;
    addParBtn.dataset.tipDesc = L.attrNewParentTip;
    addParBtn.setAttribute('aria-label', L.attrNewParent);
  }
  $('outl-count').textContent = doc.roads.length + doc.items.length || '';
  const scroll = host.scrollTop;
  host.innerHTML = groups.length
    ? groups.map((g) => {
        // A search or the current selection opens its group even when the user had it folded.
        const open = !!q || g.has || !outlinerClosed.has(g.id);
        const off = g.list.filter((s) => objOf(s).hide).length;
        return `<div class="ol-group${g.list.length && g.list.every((s) => isSel(objOf(s))) ? ' sel' : ''}" data-olg="${g.id}" aria-expanded="${open}" data-no-tip><span class="ol-chev" aria-hidden="true"></span>${g.icon}<span class="ol-name">${esc(g.name)}</span><span class="ol-meta">${g.count}</span>${eye('*' + g.id, off === g.list.length, off > 0)}</div>` + (open ? g.rows() : '');
      }).join('')
    : `<div class="dock-empty">${esc(q ? L.outlNoMatch : withKeys(L.outlEmpty))}</div>`;
  host.scrollTop = scroll;
}

/** What an eye button stands for: one object, a group (g…), or a whole section (*…). */
const eyeList = (k) => (k[0] === '*' ? OUT_LISTS.get(k.slice(1)) || [] : k[0] === 'g' ? members(+k.slice(1)) : [anyObj(+k.slice(1))].filter(Boolean));
function pickFromOutliner(e) {
  if (olDrag.just) { olDrag.just = false; return; }
  const ey = e.target.closest('[data-eye]');
  if (ey) { const l = eyeList(ey.dataset.eye); toggleShown(e.altKey ? withKids(l) : l); return; }
  const g = e.target.closest('[data-olg]');
  if (g && !e.target.closest('.ol-chev') && !parPick) {
    const l = (OUT_LISTS.get(g.dataset.olg) || []).filter((s) => anyObj(objOf(s).id));
    if (!l.length) return;
    if (OPS.S.ed) editMode(false);
    const keys = l.map(keyOf);
    setSelection(e.ctrlKey || e.metaKey || e.shiftKey ? [...new Set([...chosen().map(keyOf), ...keys])] : keys, l.at(-1)); SEL.open = 0;
    if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
    panel(); draw(); cv.focus();
    return;
  }
  if (g) {
    const id = g.dataset.olg;
    if (g.getAttribute('aria-expanded') === 'true') outlinerClosed.add(id); else outlinerClosed.delete(id);
    buildOutliner();
    return;
  }
  const chev = e.target.closest('[data-olx]');
  if (chev) {
    const k = chev.dataset.olx, id = +k.slice(1);
    if (k[0] !== 'g') { if (outlinerShut.has(id)) outlinerShut.delete(id); else outlinerShut.add(id); buildOutliner(); return; }
    if (chev.parentElement.getAttribute('aria-expanded') === 'true') { outlinerOpen.delete(id); if (openGroup() === id) SEL.open = 0; } else outlinerOpen.add(id);
    buildOutliner();
    return;
  }
  const b = e.target.closest('.ol-row');
  if (!b) return;
  const add = e.ctrlKey || e.metaKey || e.shiftKey;
  if (parPick) { const id = +(b.dataset.item || b.dataset.road); parentPicked(id ? anyObj(id) : null); return; }
  if (OPS.S.ed) editMode(false);
  if (b.dataset.grp) { const l = members(+b.dataset.grp); if (l.length) choose(l[0], { add, whole: true }); }
  else if (b.dataset.item) choose({ it: doc.items.find((x) => x.id === +b.dataset.item) }, { add });
  else if (b.dataset.road) choose({ r: byId(+b.dataset.road) }, { add });
  else if (b.dataset.feat && sel?.r) sel = { r: sel.r, f: sel.r.feats.find((f) => f.id === +b.dataset.feat) };
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  panel();
  draw();
  if (e.detail >= 2) focusSelection();
  cv.focus();
}

/* A row pulled onto another one hangs on it; pulled onto a group it joins the group; pulled onto a heading or free space it is free again. */
const olDrag = { key: null, y: 0, x: 0, on: false, over: null, just: false };
function wireOutlinerDrag() {
  const host = $('outliner');
  // side: 0 onto the row, -1 between it and the one above, 1 between it and the one below.
  const mark = (el, side = 0) => {
    if (olDrag.over === el && olDrag.side === side) return;
    if (olDrag.over) { olDrag.over.classList.remove('drop'); olDrag.over.style.boxShadow = ''; }
    olDrag.over = el; olDrag.side = side;
    if (!el) return;
    if (side) el.style.boxShadow = `inset 0 ${side < 0 ? 2 : -2}px 0 #f1f2f4`; else el.classList.add('drop');
  };
  host.addEventListener('pointerdown', (e) => {
    olDrag.just = false;
    const b = e.target.closest('.ol-row');
    if (e.button || !b || e.target.closest('[data-eye],[data-olx]') || !(b.dataset.item || b.dataset.road)) return;
    Object.assign(olDrag, { key: +(b.dataset.item || b.dataset.road), x: e.clientX, y: e.clientY, on: false });
  });
  host.addEventListener('pointermove', (e) => {
    if (olDrag.key == null) return;
    if (!olDrag.on) { if (hyp(e.clientX - olDrag.x, e.clientY - olDrag.y) < 6) return; olDrag.on = true; host.setPointerCapture(e.pointerId); host.classList.add('dragging'); }
    const el = document.elementFromPoint(e.clientX, e.clientY)?.closest('.ol-row, .ol-group, #outliner');
    const box = el?.getBoundingClientRect(), v = box && (e.clientY - box.top) / box.height;
    mark(el && host.contains(el) && !el.dataset.feat ? el : null, el?.dataset.item || el?.dataset.road ? (v < 0.27 ? -1 : v > 0.73 ? 1 : 0) : 0);
    const r = host.getBoundingClientRect();
    if (e.clientY < r.top + 18) host.scrollTop -= 8; else if (e.clientY > r.bottom - 18) host.scrollTop += 8;
  });
  const stop = (e) => {
    const { key, on, over, side } = olDrag;
    mark(null); host.classList.remove('dragging'); olDrag.key = null; olDrag.on = false;
    if (!on) return;
    olDrag.just = true; setTimeout(() => { olDrag.just = false; }, 60);
    if (e.type !== 'pointerup' || !over) return;
    const me = anyObj(key), list = isSel(objOf(me)) ? chosen() : [me];
    if (over.dataset.grp) { for (const s of list) { objOf(s).grp = +over.dataset.grp; delete objOf(s).par; } commit(); }
    else if (side && (over.dataset.item || over.dataset.road)) placeBeside(list, anyObj(+(over.dataset.item || over.dataset.road)), side > 0);
    else if (over.dataset.item || over.dataset.road) setParent(list, anyObj(+(over.dataset.item || over.dataset.road)));
    else if (list.some((s) => objOf(s).par || objOf(s).grp)) { for (const s of list) { delete objOf(s).grp; delete objOf(s).par; } commit(); }
  };
  host.addEventListener('pointerup', stop);
  host.addEventListener('pointercancel', stop);
}

function focusSelection() {
  if (!sel) { fitView(); return; }
  const l = multi();
  if (!l && sel.it?.t === 'cam_pin') { flyToCamera(sel.it); return; }
  if (activeCamId != null) exitCameraView(false);
  stopNav(true);
  if (l) { animateTo(framePose(l.flatMap((s) => (s.it ? itemPoints(s.it) : roadPoints(s.r))), { fill: 0.7, min: 16 })); return; }
  animateTo(framePose(sel.it ? itemPoints(sel.it) : roadPoints(sel.r, sel.f), { fill: sel.it ? 0.55 : 0.8, min: 16 }));
}

function panel() {
  if (!doc) return;
  holdKids();
  guardEdit();
  $('undo').disabled = !hist.length;
  $('redo').disabled = !fut.length;
  buildCamStrip();
  renderCamViewfinder();
  const L = t();
  const key = selKey(), changed = key !== lastPanelSel;
  lastPanelSel = key;
  inspector();
  groupNote();
  // The tab follows the selection when it changes; between changes the user's own choice stands.
  showRightTab(changed ? (key ? 'props' : 'map') : rightTab);
  buildOutliner();
  if (changed && key) $('outliner').querySelector('.sel')?.scrollIntoView({ block: 'nearest' });

  const envRow = (k, label, names, cur) => `<div class="row"><label>${esc(label)}</label><select data-env="${k}" aria-label="${esc(label)}">${Object.keys(names).map((v) => `<option value="${v}"${v === cur ? ' selected' : ''}>${esc(names[v])}</option>`).join('')}</select></div>`;
  let h = envRow('mode', L.mapType, { racing: L.modeRacing, arena: L.modeArena, hybrid: L.modeHybrid }, doc.mode) +
    `<h2>${esc(L.envHeading)}</h2>` +
    envRow('mood', L.optMood, L.moods, doc.mood || 'day') +
    envRow('biome', L.optBiome, L.biomes, doc.biome || 'temperate') +
    envRow('weather', L.optWeather, L.weathers, doc.weather || 'clear');

  h += `<h2>${esc(L.sizeHeading)}</h2>`;
  if (doc.size) {
    const out = outsideMap().length;
    h += num('mapw', L.sizeW, doc.size.w, MAP_MIN, MAP_MAX, 10, 0) + num('maph', L.sizeH, doc.size.h, MAP_MIN, MAP_MAX, 10, 0) + (out ? `<div class="warn">${esc(L.sizeOutside(out))}</div>` : '');
  } else {
    h += `<p class="insp-note">${esc(L.sizeNone)}</p><div class="insp-actions"><button type="button" class="btn small" id="map-addsize">${esc(L.sizeAdd)}</button></div>`;
  }

  const ar = analyzeArena();
  if (doc.mode !== 'racing' || ar.counts.arenas > 0 || ar.counts.spawns > 0 || ar.counts.easter > 0) {
    const c = ar.counts;
    const chip = (n, label, cls = '') => `<div class="metric-chip${cls}"><strong>${n}</strong><span>${esc(label)}</span></div>`;
    h += `<h2>${esc(L.arenaHeading)}</h2><div class="arena-grid">` +
      chip(c.spawns, L.arenaSpawns, c.spawns >= 4 ? ' ok' : ' warn') +
      chip(c.weapons, L.arenaWeapons, c.weapons > 0 ? ' ok' : '') +
      chip(c.heals + c.shields, L.arenaHeals, c.heals + c.shields > 0 ? ' ok' : '') +
      chip(c.traps, L.arenaTraps) +
      chip(c.easter + c.secretWalls, L.arenaSecrets) +
      chip(c.world, L.arenaWorld) + `</div>`;
    if (c.destructibles > 0) h += `<div class="kv"><span>${esc(L.arenaDestructibles)}</span><b>${c.destructibles}</b></div>`;
    h += ar.warnings.map((w) => `<div class="warn">${esc(w)}</div>`).join('');
  }

  const r = routes();
  const W = [];
  if (doc.roads.length || doc.mode === 'racing') {
    h += `<h2>${esc(L.statsHeading)}</h2>`;
    if (!doc.roads.length) {
      h += `<p class="insp-note">${esc(L.statsNoRoads)}</p>`;
    } else {
      if (r.mn) {
        const card = (title, q, k) => {
          const on = route === q;
          return `<div class="stat-card"><small>${esc(title)}</small><div class="big">${esc(m0(q.d))}</div>${r.lap ? `<small>${esc(L.statsLapsTotal(doc.laps, m0(q.d * doc.laps)))}</small>` : ''}<button type="button" class="btn${on ? ' route-on' : ''}" data-rt="${k}">${esc(on ? L.statsHideOnMap : L.statsShowOnMap)}</button></div>`;
        };
        h += `<div class="pair">${card(L.statsShortest, r.mn, 'mn')}${card(L.statsLongest, r.mx, 'mx')}</div>`;
        const [u, d] = climb(r.mn.p);
        h += `<div class="kv" style="margin-top:8px"><span>${esc(L.statsType)}</span><b>${esc(r.lap ? L.statsTypeLap : L.statsTypeP2P)}</b></div>`;
        h += `<div class="kv"><span>${esc(L.statsVariants)}</span><b>${r.cnt}${r.cut ? '+' : ''}</b></div>`;
        h += `<div class="kv"><span>${esc(L.statsClimbDescent)}</span><b>${esc(m0(u))} / ${esc(m0(d))}</b></div>`;
        if (r.lap && doc.mode !== 'arena') h += num('laps', L.statsLapsCount, doc.laps, 1, 20, 1, 0);
      } else if (doc.mode === 'racing') {
        W.push(L.warnNoPath);
      }

      let z0 = 1e9, z1 = -1e9, w0 = 1e9, w1 = 0;
      for (const q of doc.roads) for (const p of q.pts) { z0 = Math.min(z0, p[2]); z1 = Math.max(z1, p[2]); w0 = Math.min(w0, p[3]); w1 = Math.max(w1, p[3]); }
      h += `<div class="kv"><span>${esc(L.statsAllRoads)}</span><b>${esc(m0(doc.roads.reduce((a, q) => a + (isPool(q) || isBall(q) ? 0 : geo(q).L3), 0)))}</b></div>`;
      h += `<div class="kv"><span>${esc(L.statsMinMaxElev)}</span><b>${esc(m0(z0))} / ${esc(m0(z1))}</b></div>`;
      h += `<div class="kv"><span>${esc(L.statsMinMaxWidth)}</span><b>${esc(m0(w0))} / ${esc(m0(w1))}</b></div>`;
      for (const n of r.shuts || []) W.push(L.warnShut(n));
      if (doc.mode === 'racing') {
        if (r.noStart) W.push(L.warnNoStart);
        if (r.noFinish && r.mn && !r.lap) W.push(L.warnNoFinish);
        if (r.loose) for (const [q, e] of r.loose) if (!q.closed && doc.roads.length > 1 && !(r.mn && r.mn.p.concat(r.mx.p).some((k) => k.r === q))) W.push(L.warnLooseEnd(q.name, !!e));
      }
    }
    h += W.map((w) => `<div class="warn">${esc(w)}</div>`).join('');
  }

  $('info').innerHTML = h;
  wire('laps', (v) => (doc.laps = Math.round(v)), commit);
  wire('mapw', (v) => setMapSize(v, doc.size.h), commit);
  wire('maph', (v) => setMapSize(doc.size.w, v), commit);
  if ($('map-addsize')) $('map-addsize').onclick = sizeFromContent;
  for (const s of $('info').querySelectorAll('[data-env]')) {
    s.onchange = () => {
      const k = s.dataset.env;
      doc[k] = s.value;
      if (k === 'biome') landOld = true;
      if (k === 'weather' && s.value !== 'clear') O.vfx = true;
      commit();
    };
  }
  for (const b of $('info').querySelectorAll('[data-rt]')) b.onclick = () => { const q = r[b.dataset.rt]; route = route === q ? null : q; panel(); draw(); };
  enhanceThemeControls($('info'));
}

function wireRightDock() {
  $('outliner').addEventListener('click', pickFromOutliner);
  wireOutlinerDrag();
  if ($('outl-add-parent')) $('outl-add-parent').onclick = () => wrapInParent(chosen());
  $('outl-filter').oninput = (e) => { outlinerQuery = e.target.value; buildOutliner(); };
  for (const b of document.querySelectorAll('[data-rtab]')) b.onclick = () => showRightTab(b.dataset.rtab);

  // Splitter between the outliner and the properties
  const split = $('dock-split'), top = $('dock-scene'), KEY = 'threadeditor_scene_h';
  const setH = (px) => top.style.setProperty('--scene-h', Math.round(clamp(px, 90, Math.max(90, $('right-rail').clientHeight - 200))) + 'px');
  try { const v = +localStorage.getItem(KEY); if (v) setH(v); } catch {}
  split.onpointerdown = (e) => {
    if (e.button !== 0) return;
    const y0 = e.clientY, h0 = top.offsetHeight;
    split.setPointerCapture(e.pointerId);
    split.onpointermove = (m) => setH(h0 + m.clientY - y0);
    split.onpointerup = split.onpointercancel = () => {
      split.onpointermove = split.onpointerup = split.onpointercancel = null;
      try { localStorage.setItem(KEY, String(top.offsetHeight)); } catch {}
    };
  };
  split.ondblclick = () => { top.style.removeProperty('--scene-h'); try { localStorage.removeItem(KEY); } catch {} };
}

function remove() {
  if (!sel || (!sel.f && stuck())) return;
  if (sel.f) { raise(sel.r, sel.f, -1); sel.r.feats = sel.r.feats.filter((f) => f !== sel.f); sel = { r: sel.r }; commit(); return; }
  const gone = new Set(chosen().map(objOf)), ids = new Set([...gone].filter((o) => doc.roads.includes(o)).map((r) => r.id));
  doc.items = doc.items.filter((i) => !gone.has(i) && !(i.r && ids.has(i.r)));
  doc.roads = doc.roads.filter((r) => !gone.has(r));
  sel = null;
  if (activeCamId != null && !getActiveCamera()) exitCameraView(false);
  commit();
}

/** Copies of objects, with new ids; what belonged together among them still does. */
function cloneObjs(list, names = null) {
  const copies = list.map((s) => (s.r ? { r: JSON.parse(JSON.stringify(s.r)) } : { it: JSON.parse(JSON.stringify(s.it)) })), id = new Map(), g = new Map();
  // A mountain is shaped by its number and place: the copy remembers those of the first one.
  for (const s of copies) if (s.it?.t === 'mount') s.it.seed ??= mountSeed(s.it);
  const fam = new Map(), again = (v) => { if (!fam.has(v)) fam.set(v, nid()); return fam.get(v); };
  for (const s of copies) { delete objOf(s).lock; for (const k of ['fam', 'lane']) if (s.r?.[k]) s.r[k] = again(s.r[k]); }
  for (const s of copies) { const o = objOf(s), old = o.id; o.id = nid(); if (s.r) { id.set(old, o.id); for (const f of o.feats) f.id = nid(); } else id.set('i' + old, o.id); }
  for (const s of copies) {
    const o = objOf(s);
    if (o.par) o.par = id.get(o.par) ?? id.get('i' + o.par) ?? o.par;
    if (o.grp) {
      const n = copies.filter((q) => objOf(q).grp === o.grp).length;
      if (!g.has(o.grp)) g.set(o.grp, n > 1 ? { was: o.grp } : null);
    }
    if (s.it && o.r && id.has(o.r)) o.r = id.get(o.r);
    if (s.r) {
      for (const f of o.feats) { if (f.mt) { if (id.has('i' + f.mt)) f.mt = id.get('i' + f.mt); else delete f.mt; } if (f.by) { if (id.has(f.by)) f.by = id.get(f.by); else delete f.by; } }
      for (const e of ['e0', 'e1', 'j0', 'j1']) if (e.startsWith('j')) delete o[e];
    }
  }
  for (const [was, q] of g) if (q) { const n = names?.get(was) ?? doc.groups?.find((x) => x.id === was)?.name; q.id = newGroup(n ? t().grpCopy(n.replace(/ \(\D+\)$/, '')) : ''); }
  for (const s of copies) { const o = objOf(s), q = o.grp && g.get(o.grp); if (q) o.grp = q.id; else delete o.grp; }
  return copies;
}
/** n: how many of them, from the start, were chosen themselves; the others are their children. */
function addObjs(copies, n) {
  for (const s of copies) if (s.r) doc.roads.push(s.r); else doc.items.push(s.it);
  setSelection(copies.slice(0, n).map(keyOf), copies[n - 1]);
}
const shiftObjs = (l, dx, dy) => { const h = MOV.begin(l); MOV.apply(h, { dx, dy }); };

/** Pressed with the copy key held: a copy is pulled away and what was there stays. */
function copyDrag(e) {
  if (tool !== 'sel' || OPS.S.ed || PL || parPick || mouseAct(e) !== 'copy') return false;
  const m = (mouse = ms(e));
  let gh = hitGizmo(e.offsetX, e.offsetY);
  if (gh?.frame.pts) gh = null;
  const h = gh ? null : hitObj(m);
  if (!gh && !h) return true;
  if (h && !isSel(objOf(h))) choose(h); else clearPointSel();
  const l = chosen();
  if (!l.length) return true;
  const back = [l.map(keyOf), sel], copies = cloneObjs(withKids(l)), at_ = h ? l.findIndex((s) => objOf(s) === objOf(h)) : 0;
  addObjs(copies, l.length);
  if (gh) { gh = hitGizmo(e.offsetX, e.offsetY); if (gh) startGizmoDrag(gh, e); } else pressObj(copies[Math.max(at_, 0)], e, m);
  if (!act) { dropCopies(copies, back); return true; }
  act.copy = [copies, back];
  draw(1);
  return true;
}
/** The copy was not pulled anywhere: as if nothing had happened. */
function dropCopies(copies, [keys, last_]) {
  const gone = new Set(copies.map(objOf));
  doc.roads = doc.roads.filter((o) => !gone.has(o)); doc.items = doc.items.filter((o) => !gone.has(o));
  tidyGroups();
  setSelection(keys, last_); panel(); draw();
}
function duplicateSelected() {
  const l = chosen();
  if (!l.length) return;
  const all = withKids(l), one_ = all.length === 1 && l[0].it, copies = cloneObjs(all);
  addObjs(copies, l.length);
  if (one_ && one_.r) sel.it.s += 12;
  else if (one_) { sel.it.x += 16; sel.it.y -= 16; }
  else shiftObjs(copies.slice(0, l.length), 16, -16);
  commit();
}

function rotateSelected(deg = 45) {
  const l = chosen();
  if (!l.length || stuck()) return;
  if (l.length === 1 && l[0].it && withKids(l).length === 1) { l[0].it.rot = mod((l[0].it.rot || 0) + deg, 360); commit(); return; }
  KID = null;
  const h = MOV.begin(l);
  MOV.apply(h, { deg });
  MOV.end(h);
}

function reverse(r) {
  const g = geo(r), L = g.L;
  for (const f of r.feats) {
    const a = f.a; f.a = L - f.b; f.b = L - a;
    if (r.closed) { f.a = mod(f.a, L); f.b = mod(f.b, L); }
    if (f.t === 'verge' || f.t === 'fence') f.sd = { left: 'right', right: 'left' }[f.sd] || 'both';
    else if (f.t === 'tl') f.t = 'tr'; else if (f.t === 'tr') f.t = 'tl';
    else if (f.t === 'up') f.t = 'down'; else if (f.t === 'down') f.t = 'up';
    else if (f.t === 'gap') f.h = -f.h; else if (f.t === 'drop') f.t = 'up';
  }
  for (const i of attached(r)) { i.s = L - i.s; i.side = -i.side; if (IT[i.t].g === 'sign') i.rot = wrapDeg((i.rot || 0) + 180); }
  const m = (q) => q && { ...q, l: q.r.map((v) => -v), r: q.l.map((v) => -v) };
  const a = m(r.e0), b = m(r.e1); delete r.e0; delete r.e1; if (b) r.e0 = b; if (a) r.e1 = a;
  for (const p of r.pts) if (p.length > 4) { const q = [...p]; for (let n = 0; n < 3; n++) { const sg = n < 2 ? -1 : 1; p[4 + n] = sg * (q[7 + n] || 0); p[7 + n] = sg * (q[4 + n] || 0); } }
  r.pts.reverse(); if (r.closed) r.pts.unshift(r.pts.pop()); dirty(r);
}

/** The part of the road's properties that is about its chosen points. */
function editPanel(r) {
  const L = t(), S = OPS.S, ps = S.psel;
  if (!S.ed) return `<div class="insp-actions" style="margin:0 0 10px"><button type="button" class="btn primary small" id="ped" data-tip-key="${esc(keyT('edit.points'))}">${esc(L.editPts)}</button><button type="button" class="btn small${O.ptSweep ? ' on' : ''}" id="am-pt-sweep-road" data-tip-title="${esc(L.ptSweepMode)}" data-tip-desc="${esc(L.ptSweepModeTip)}">${esc(L.ptSweepMode)}</button></div>`;
  const mid = ps.some((q) => q.k === 'c'), q0 = ps[0], qr = ps.length === 1 && byId(q0.r), open = ps.some((q) => S.weld.has(OPS.key(q))) || (qr && q0.k === 'c' && qr.closed && !qr.fill);
  const b = (k, on, key = '') => `<button type="button" class="btn small" data-ed="${k}" ${on ? '' : 'disabled'} ${key ? `data-tip-key="${key}"` : ''}>${esc(L.editBtns[k])}</button>`;
  let h = `<h2>${esc(L.editChosen(ps.length))}</h2><div class="insp-actions">` + b('merge', ps.length > 1, 'M') + b('mergeLast', ps.length > 1, 'Shift+M') + b('unmerge', open, 'U') + b('cut', mid, 'C') + b('sharp', mid) + b('round', mid) + b('edges', true) + b('del', ps.length, 'Del') + b('done', true, 'Tab') + '</div>';
  if (mid) h += num('prr', L.optCornerRad, O.rr, 3, 200);
  if (ps.length) { const z = ps.map((q) => OPS.pp(q).z), same = Math.max(...z) - Math.min(...z) < 0.005; h += num('pth', same ? L.editZ : L.editZMixed, z[0], -200, 500, 0.5, 0); }
  if (qr && q0.k === 'c' && !qr.closed && q0.i > 0 && q0.i + 1 < qr.pts.length) h += num('ptn', L.editTurn, turnAt(qr, q0.i), -150, 150);
  return h + '<hr class="insp-sep">';
}
function wireEdit(r) {
  if ($('ped')) $('ped').onclick = () => { editMode(true); cv.focus(); };
  if ($('am-pt-sweep-road')) $('am-pt-sweep-road').onclick = () => setPointSweepMode(!O.ptSweep);
  for (const b of document.querySelectorAll('#insp [data-ed]')) b.onclick = () => editDo(b.dataset.ed === 'mergeLast' ? 'merge' : b.dataset.ed, b.dataset.ed === 'mergeLast');
  wire('prr', (v) => (O.rr = v), () => { RTL.roundSel(true); panel(); draw(); });
  let hold = null;
  wire('pth', (v) => { hold ??= { g: OPS.grab(OPS.S.psel, O.zsoft, O.esoft, O.whole), p: OPS.S.psel.map(OPS.pp) }; OPS.liftTo(hold.g, hold.p.map((p) => [p, v])); }, () => { hold = null; commit(); });
  wire('ptn', (v) => RTL.setTurn(OPS.S.psel[0], v), commit);
}

/* ---- Cinema 4D / Unreal-Style Collapsible Attribute Manager ---- */
const amClosed = new Set();
const amTouched = new Set();

function amCard(id, title, bodyHtml, { badge = '', defaultClosed = false } = {}) {
  const closed = amTouched.has(id) ? amClosed.has(id) : defaultClosed;
  return `<section class="am-card" data-am="${id}" data-collapsed="${closed ? '1' : '0'}">` +
    `<button type="button" class="am-card-head" data-am-toggle="${id}" aria-expanded="${!closed}">` +
    `<span class="am-chev" aria-hidden="true"></span>` +
    `<span class="am-card-title">${esc(title)}</span>` +
    (badge ? `<span class="am-card-badge">${esc(badge)}</span>` : '') +
    `</button>` +
    `<div class="am-body">${bodyHtml}</div>` +
    `</section>`;
}

function wireAmCards(root) {
  for (const btn of root.querySelectorAll('[data-am-toggle]')) {
    btn.onclick = () => {
      const id = btn.dataset.amToggle, card = btn.closest('.am-card');
      const nextClosed = card.getAttribute('data-collapsed') !== '1';
      card.setAttribute('data-collapsed', nextClosed ? '1' : '0');
      btn.setAttribute('aria-expanded', String(!nextClosed));
      amTouched.add(id);
      if (nextClosed) amClosed.add(id); else amClosed.delete(id);
    };
  }
}

function buildHierarchyCard(o, s) {
  const L = t();
  const p = o.par && anyObj(o.par);
  const g = groupOf(o);
  const directKids = allObjs().filter((x) => objOf(x).par === o.id);
  const desc = new Set(withKids([s]).map(objOf));
  const candidates = allObjs()
    .filter((x) => !desc.has(objOf(x)))
    .sort((a, b) => ((b.it?.t === 'group') - (a.it?.t === 'group')) || nameOf(objOf(a)).localeCompare(nameOf(objOf(b))));
  const optLbl = (x) => (x.it?.t === 'group' ? `⬡ ${nameOf(x.it)}` : `${nameOf(objOf(x))} (#${objOf(x).id})`);

  let body = `<div class="am-hier-bar">` +
    `<select id="ipar" aria-label="${esc(L.attrParent)}">` +
    `<option value=""${!p ? ' selected' : ''}>— ${esc(L.attrNoParent)} —</option>` +
    candidates.map((c) => {
      const co = objOf(c);
      return `<option value="${co.id}"${o.par === co.id ? ' selected' : ''}>${esc(optLbl(c))}</option>`;
    }).join('') +
    `</select>` +
    `<button type="button" class="btn small" id="ppick" data-tip-title="${esc(L.attrPickParent)}" data-tip-desc="${esc(L.parPick)}" data-tip-key="${esc(keyT('edit.parent'))}">${lineIcon('<circle cx="12" cy="12" r="7"/><path d="M12 2v4M12 18v4M2 12h4M18 12h4"/>')}</button>` +
    `</div>`;

  body += `<div class="insp-actions" style="margin-top:6px">` +
    (p ? `<button type="button" class="btn small" id="pgo">${esc(L.attrSelectParent)}</button><button type="button" class="btn small" id="pfree">${esc(L.attrUnparent)}</button>` : '') +
    `<button type="button" class="btn small" id="am-wrap-parent">${esc(L.attrWrapParent)}</button>` +
    (g ? `<button type="button" class="btn small" id="gall">${esc(L.grpAll)}</button>` : '') +
    `</div>`;

  if (directKids.length) {
    body += `<div class="kv" style="margin-top:8px"><span>${esc(L.attrChildren(directKids.length))}</span><b>${directKids.length}</b></div>` +
      `<div class="am-chips">` +
      directKids.map((k) => {
        const ko = objOf(k);
        return `<span class="am-chip" data-chip-sel="${ko.id}" title="${esc(nameOf(ko))}">` +
          `${k.r ? `<span class="road-dot" style="background:${roadColor(ko)}"></span>` : toolIconHtml(ko.t)}` +
          `<span class="am-chip-lbl">${esc(nameOf(ko))}</span>` +
          `<button type="button" class="am-chip-x" data-chip-unpar="${ko.id}" aria-label="${esc(L.attrUnparent)}" title="${esc(L.attrUnparent)}">×</button>` +
          `</span>`;
      }).join('') +
      `</div>`;
  } else if (o.t === 'group') {
    body += `<p class="insp-note" style="margin-top:6px">${esc(L.attrGroupEmpty)}</p>`;
  }

  const badge = directKids.length ? String(directKids.length) : p ? nameOf(objOf(p)) : '';
  return amCard('hierarchy', L.attrHierarchy, body, { badge });
}

function wireHierarchyCard(root, s) {
  if ($('ipar')) {
    $('ipar').onchange = (ev) => {
      const val = ev.target.value;
      if (!val) clearParent([s]);
      else {
        const target = anyObj(+val);
        if (target) setParent([s], target);
      }
    };
  }
  if ($('ppick')) $('ppick').onclick = () => pickParent([s]);
  if ($('pgo')) $('pgo').onclick = () => { const p = objOf(s).par && anyObj(objOf(s).par); if (p) { choose(p); panel(); draw(); } };
  if ($('pfree')) $('pfree').onclick = () => clearParent([s]);
  if ($('am-wrap-parent')) $('am-wrap-parent').onclick = () => wrapInParent([s]);
  if ($('gall')) $('gall').onclick = () => { choose(s, { whole: true }); panel(); draw(); cv.focus(); };
  for (const x of root.querySelectorAll('[data-chip-unpar]')) {
    x.onclick = (ev) => {
      ev.stopPropagation();
      const ch = anyObj(+x.dataset.chipUnpar);
      if (ch) clearParent([ch]);
    };
  }
  for (const c of root.querySelectorAll('[data-chip-sel]')) {
    c.onclick = () => {
      const ch = anyObj(+c.dataset.chipSel);
      if (ch) { choose(ch); panel(); draw(); cv.focus(); }
    };
  }
}

/** Properties of several chosen objects, or of a group. */
function setPanel(e) {
  const L = t(), l = multi(), g = wholeGroup(), c = MOV.center(l), any = l.some((s) => objOf(s).grp);
  const b = (id, label, key = '', cls = '') => `<button type="button" class="btn small${cls}" id="${id}"${key ? ` data-tip-key="${key}"` : ''}>${esc(label)}</button>`;
  const hdr = `<div class="am-header">` +
    `<div class="am-header-top">${GROUP_ICON}` +
    (g ? `<input type="text" class="am-title-input" id="sname" value="${esc(g.name)}" aria-label="${esc(L.grpName)}">` : `<span class="am-title-input" style="cursor:default">${esc(L.setTitle(l.length))}</span>`) +
    `<span class="am-type-pill">${l.length}</span></div>` +
    `<div class="am-quick-bar">` +
    `<button type="button" class="am-qbtn" id="sfocus" title="${esc(L.attrFocusObj)}" data-tip-key="${esc(keyT('view.focus'))}">${esc(L.attrFocusObj)}</button>` +
    `<button type="button" class="am-qbtn" id="srot" title="R">${esc(L.inspRotate45)}</button>` +
    `<button type="button" class="am-qbtn" id="sdup" title="${esc(L.inspDuplicate)}" data-tip-key="${esc(keyT('edit.dup'))}">${esc(L.inspDuplicate)}</button>` +
    `<button type="button" class="am-qbtn danger" id="sdel" title="${esc(L.inspDelete)}" data-tip-key="${esc(keyT('edit.del'))}">${esc(L.inspDelete)}</button>` +
    `</div></div>`;

  const tfBody = num('gmx', L.setX, c[0], -4000, 4000, 1, 0) + num('gmy', L.setY, c[1], -4000, 4000, 1, 0) + num('gmz', L.setZ, 0, -100, 200, 0.5, 0);
  const hierBody = `<div class="insp-actions">` +
    `<button type="button" class="btn primary small" id="swrap">${esc(L.attrWrapParent)}</button>` +
    (g ? '' : b('sgrp', L.grpMake, 'Ctrl+G')) +
    (any ? b('sungrp', L.grpBreak, 'Ctrl+Shift+G') : '') +
    (g ? '' : b('spar', L.parLast(nameOf(objOf(sel))), 'Ctrl+P')) +
    `</div><p class="insp-note" style="margin-top:6px">${esc(g ? L.grpHint : L.setHint)}</p>`;

  e.innerHTML = hdr + amCard('transform', L.attrTransform, tfBody) + amCard('hierarchy', L.attrHierarchy, hierBody, { badge: String(l.length) });
  wireAmCards(e);
  if ($('sname')) $('sname').onchange = (ev) => { g.name = ev.target.value.trim() || g.name; commit(); };
  if ($('sfocus')) $('sfocus').onclick = focusSelection;
  if ($('swrap')) $('swrap').onclick = () => wrapInParent(l);
  if ($('sgrp')) $('sgrp').onclick = groupChosen;
  if ($('sungrp')) $('sungrp').onclick = ungroupChosen;
  if ($('spar')) $('spar').onclick = parentChosen;
  $('srot').onclick = () => rotateSelected(45); $('sdup').onclick = duplicateSelected; $('sdel').onclick = remove;
  let h = null;
  const go = (m) => { KID = null; h ??= MOV.begin(l, c); MOV.apply(h, m); }, done = () => { if (h) { KID = null; MOV.end(h); } h = null; };
  wire('gmx', (v) => go({ dx: v - c[0] }), done); wire('gmy', (v) => go({ dy: v - c[1] }), done); wire('gmz', (v) => go({ dz: v }), done);
  enhanceThemeControls(e);
}
/** Harmonized: Hierarchy, group membership, and visibility are integrated directly into inspector() cards. */
function groupNote() {}
const L_part = (name) => t().grpPart(name);
function syncSetNumbers() {
  const l = multi(), gz = act?.gz?.m;
  if (!l || !$('gmx')) return;
  const c = MOV.center(l);
  for (const [id, v] of [['gmx', c[0]], ['gmy', c[1]], ['gmz', gz?.dz || 0]]) if (document.activeElement !== $(id)) $(id).value = Math.round(v * 10) / 10;
}

const ballTime = (r) => (geo(r).L / (ballSpeed(r) / 3.6)).toFixed(1);
function buildRoadCards(r, { compact = false } = {}) {
  const L = t(), wet = isWet(r), ball = isBall(r);
  let tfBody = editPanel(r) +
    `<div class="kv"><span>${esc(L.inspLength)}</span><b>${esc(m0(geo(r).L3))}</b></div>` +
    `<div class="kv"><span>${esc(L.inspPoints)}</span><b>${r.pts.length}</b></div>`;
  if (r.plz) tfBody += num('zpw', L.optLength, r.plz.w, 6, 1000) + num('zph', L.optWidth, r.plz.h, 6, 1000) + num('zpa', L.inspRotation, r.plz.a, -180, 180);
  if (r.ring) tfBody += num('rr', L.inspRadius, geo(r).L / TAU, 10, 600);
  if (!r.plz && !isPool(r) && !ball) tfBody += num('rw', L.inspUniformWidth, r.pts.reduce((a, p) => a + p[3], 0) / r.pts.length, 4, 200);

  if (ball) {
    const body = num('rbe', L.optBallEvery, ballEvery(r), 0.5, 60, 0.5) + num('rbs', L.optBallSpeed, ballSpeed(r), 5, 200, 5) +
      `<div class="kv"><span>${esc(L.inspBallTime)}</span><b id="rbt">${esc(L.inspSeconds(ballTime(r)))}</b></div><div class="insp-actions" style="margin-top:8px"><button type="button" class="btn small" id="rrev">${esc(L.inspBallSwap)}</button></div>`;
    return amCard('transform', L.attrTransform, tfBody, { badge: m0(geo(r).L3), defaultClosed: compact }) + buildHierarchyCard(r, { r }) + amCard('props', L.attrProperties, body, { badge: kindShort(r.kind), defaultClosed: compact });
  }

  let propBody = `<div class="row"><label for="rk">${esc(L.inspMaterial)}</label><select id="rk">${Object.keys(KIND_COLOR).filter((k) => k !== 'ball').map((k) => `<option value="${k}" ${r.kind === k ? 'selected' : ''}>${esc(kindShort(k))}</option>`).join('')}</select></div>` +
    (isDriveRoad(r) ? `<div class="row w"><label>${esc(L.optRoadCond)}</label><div class="kind-row">${['dry', 'wet', 'ice'].map((cd) => `<button type="button" class="kind ${(r.cond || 'dry') === cd ? 'on' : ''}" data-rcond="${cd}">${esc(L.roadConds[cd])}</button>`).join('')}</div></div>` : '');
  if (wet) {
    propBody += `<div class="row"><label for="rliq">${esc(L.optLiquid)}</label><select id="rliq">${liqOptions(r.liq || 'water')}</select></div>` + (r.liq === 'custom' ? `<div class="row"><label>${esc(L.optColor)}</label><input type="color" id="rlc" value="${esc(r.lc || O.lqc)}"></div>` : '') +
      num('rlow', L.optLevel, lowOf(r), 0, 40, 0.1) + num('rdp', L.optDepth, r.deep ?? 2, 1, 40, 0.5) + num('rdmg', L.optDmg, LIQ.dmgOf(r), 0, 200, 1);
    if (isPool(r)) { const q = LIQ.ring(r); propBody += num('rpz', L.optEdgeZ, q.z, -60, 200, 0.5) + `<label class="check-row"><input type="checkbox" id="rrim" ${r.rim ? 'checked' : ''}><span>${esc(L.optRim)}</span></label><div class="kv"><span>${esc(L.inspArea)}</span><b>${Math.round(q.area).toLocaleString('en').replace(/,/g, ' ')} ${esc(t().unitM)}²</b></div>`; }
  }
  if (r.kind === 'field') propBody += num('rs', L.optSlow, r.slow ?? 40, 0, 90, 5);
  if (r.closed && !isPool(r)) propBody += `<label class="check-row" style="margin:6px 0"><input type="checkbox" id="rfill" ${r.fill ? 'checked' : ''}><span>${esc(L.inspFillArena)}</span></label>`;
  propBody += `<div class="insp-actions" style="margin-top:8px">${isSoft(r) ? '' : `<button type="button" class="btn small" id="rvg">${esc(L.inspAddFullVerge)}</button>`}${wet || r.kind === 'rail' ? '' : `<button type="button" class="btn small" id="rfn">${esc(L.inspFullFence)}</button>`}<button type="button" class="btn small" id="rrev">${esc(L.inspReverseDir)}</button>${r.closed ? `<button type="button" class="btn small" id="rop">${esc(L.inspOpenLoop)}</button>` : `<button type="button" class="btn small" id="rcl">${esc(L.inspCloseLoop)}</button>`}</div>`;

  return amCard('transform', L.attrTransform, tfBody, { badge: m0(geo(r).L3), defaultClosed: compact }) +
    buildHierarchyCard(r, { r }) +
    amCard('props', L.attrProperties, propBody, { badge: kindShort(r.kind), defaultClosed: compact });
}

function wireRoadCards(e, r) {
  if ($('rn')) $('rn').onchange = (ev) => { r.name = ev.target.value.trim() || r.name; commit(); };
  wire('rs', (v) => (r.slow = v), commit);
  wire('rbe', (v) => (r.every = v), commit);
  wire('rbs', (v) => { r.speed = v; $('rbt').textContent = t().inspSeconds(ballTime(r)); }, commit);
  if ($('rvg')) $('rvg').onclick = () => { r.feats = r.feats.filter((x) => x.t !== 'verge'); const nf = { id: nid(), t: 'verge', a: 0, b: geo(r).L, h: P.verge.h, w: P.verge.w, sd: P.verge.sd }; r.feats.push(nf); sel = { r, f: nf }; commit(); };
  if ($('rfill')) $('rfill').onchange = (ev) => { if (ev.target.checked) r.fill = true; else delete r.fill; commit(); };
  if ($('rk')) $('rk').onchange = (ev) => { r.kind = ev.target.value; delete r.auto; if (!isWet(r)) for (const k of ['liq', 'lc', 'low', 'dmg', 'rim']) delete r[k]; landOld = true; commit(); };
  for (const b of e.querySelectorAll('[data-rcond]')) b.onclick = () => { if (b.dataset.rcond === 'dry') delete r.cond; else r.cond = b.dataset.rcond; commit(); };
  wireEdit(r);
  wireHierarchyCard(e, { r });
  wire('rw', (v) => { const all = () => r.pts.forEach((p) => (p[3] = v)); if (r.own) OPS.holdEdges(r, all); else { all(); dirty(r); } }, commit);
  for (const [id, k] of [['zpw', 'w'], ['zph', 'h'], ['zpa', 'a']]) wire(id, (v) => { r.plz[k] = v; RTL.rebuildPlaza(r); }, commit);
  wire('rdp', (v) => { r.deep = v; landOld = true; }, commit);
  wire('rlow', (v) => { if (Math.abs(v - WATER) < 0.01) delete r.low; else r.low = v; landOld = true; }, commit);
  wire('rdmg', (v) => { r.dmg = v; if (v === LIQ.dmgOf({ ...r, dmg: undefined })) delete r.dmg; }, commit);
  wire('rpz', (v) => { const d = v - LIQ.ring(r).z; for (const p of r.pts) p[2] = r4(p[2] + d); r.hz = true; dirty(r); landOld = true; }, commit);
  if ($('rliq')) $('rliq').onchange = (ev) => { const was = t().liqs[r.liq || 'water']; LIQ.setLiq(r, ev.target.value, r.lc || O.lqc); if (r.name.startsWith(was + ' ')) r.name = t().liqs[ev.target.value] + r.name.slice(was.length); commit(); };
  if ($('rlc')) { $('rlc').oninput = (ev) => { r.lc = ev.target.value; draw(); }; $('rlc').onchange = (ev) => { r.lc = ev.target.value; commit(); }; }
  if ($('rrim')) $('rrim').onchange = (ev) => { if (ev.target.checked) r.rim = true; else delete r.rim; commit(); };
  if ($('rfn')) $('rfn').onclick = () => { r.feats = r.feats.filter((x) => x.t !== 'fence'); const nf = { id: nid(), t: 'fence', a: 0, b: geo(r).L, h: P.fence.h, sd: 'both', on: r.feats.some((x) => x.t === 'verge') ? 'verge' : 'road' }; r.feats.push(nf); if (!OPS.S.ed) sel = { r, f: nf }; commit(); };
  const c = r.pts.reduce((a, p) => [a[0] + p[0] / r.pts.length, a[1] + p[1] / r.pts.length], [0, 0]);
  wire('rr', (v) => { const k = grip(r), q = v / (geo(r).L / TAU); r.pts.forEach((p) => { p[0] = c[0] + (p[0] - c[0]) * q; p[1] = c[1] + (p[1] - c[1]) * q; }); dirty(r); regrip(r, k); }, () => { resample(r); commit(); });
  if ($('rrev')) $('rrev').onclick = () => { reverse(r); turnSigns(r); commit(); };
  if ($('rop')) $('rop').onclick = () => { if (r.own) { OPS.ringOpen(r); return; } r.feats = r.feats.filter((x) => x.b > x.a); r.pts.push([...r.pts[0]]); const a = r.pts.at(-1), b = r.pts.at(-2); a[0] = (a[0] + b[0] * 2) / 3; a[1] = (a[1] + b[1] * 2) / 3; r.closed = false; delete r.ring; delete r.fill; dirty(r); for (const it of attached(r)) it.s = Math.min(it.s, geo(r).L); resample(r); commit(); };
  if ($('rcl')) $('rcl').onclick = () => { const p = r.pts, n = p.length, dz = p[n - 1][2] - p[0][2]; p.forEach((q, idx_) => (q[2] -= (dz * idx_) / (n - 1))); delete r.e0; delete r.e1; r.closed = true; if (isSoft(r)) r.fill = true; dirty(r); resample(r); commit(); };
}

function inspector() {
  const e = $('insp'), L = t();
  const selPts = activePointSels();
  if (!sel && !selPts.length) {
    e.innerHTML = `<div class="dock-empty"><strong style="display:block;color:var(--text);margin-bottom:4px;font-size:12.4px">${esc(L.attrEmptyTitle)}</strong><span>${esc(L.attrEmptyDesc)}</span></div>`;
    return;
  }
  if (multi()) { setPanel(e); return; }

  // ── SINGLE OR MULTI CONTROL POINT ATTRIBUTE MANAGER ──
  if (selPts.length && (!sel?.it && !sel?.f)) {
    const r = selPts[0].r, minPts = r.closed ? 3 : 2;
    if (selPts.length === 1) {
      const ap = selPts[0], idx_ = ap.i, pt = r.pts[idx_], g = geo(r), sPos = g.S[idx_ * SUB] ?? 0;
      const canDel = r.pts.length > minPts;
      const banner = `<div class="am-pt-banner">` +
        `<span><strong>${esc(L.ptSelectedTitle(idx_, r.pts.length))}</strong> · ${esc(m0(sPos))}</span>` +
        `<button type="button" class="btn small" id="am-pt-road">${esc(L.ptSelectRoad)}</button>` +
        `</div>`;
      const ptBody = `<div class="xyz-box">` +
        `<div class="xyz-head"><span>${esc(r.name)}</span><span style="font-size:10.5px;color:var(--text-3)">#${idx_ + 1} / ${r.pts.length}</span></div>` +
        `<div class="xyz-grid">` +
        `<label class="xyz-field"><span class="xyz-tag ax-x">X</span><input type="number" id="ptx" step="0.5" value="${Math.round(pt[0] * 100) / 100}"></label>` +
        `<label class="xyz-field"><span class="xyz-tag ax-y">Y</span><input type="number" id="pty" step="0.5" value="${Math.round(pt[1] * 100) / 100}"></label>` +
        `<label class="xyz-field"><span class="xyz-tag ax-z">Z</span><input type="number" id="ptz" step="0.1" value="${Math.round(pt[2] * 100) / 100}"></label>` +
        `</div></div>` +
        num('ptw', L.attrPointWidth, pt[3], 4, 200, 0.5, 0) +
        `<label class="check-row" style="margin:6px 0"><input type="checkbox" id="ptsoft"${O.ptSoft ? ' checked' : ''}><span>${esc(L.ptSoftInfluence)}</span></label>` +
        `<div class="am-pt-actions">` +
        `<button type="button" class="btn small${O.ptSweep ? ' on' : ''}" id="am-pt-sweep" data-tip-title="${esc(L.ptSweepMode)}" data-tip-desc="${esc(L.ptSweepModeTip)}">${esc(L.ptSweepMode)}</button>` +
        `<button type="button" class="btn small primary" id="pt-ins-after">${esc(L.ptInsertAfter)}</button>` +
        `<button type="button" class="btn small danger" id="pt-del"${canDel ? '' : ' disabled'}>${esc(L.ptDeletePoint)}</button>` +
        `</div>` +
        `<p class="insp-note" style="margin-top:6px">${esc(L.ptMultiHint)}</p>`;

      e.innerHTML = banner + amCard('pt-transform', L.attrPointTransform, ptBody, { badge: m0(sPos) }) + buildRoadCards(r, { compact: true });
      wireAmCards(e);
      $('am-pt-road').onclick = () => { O.ptSweep = false; clearPointSel(true); if (OPS.S.ed) editMode(false); else { sel = { r }; panel(); draw(); } };
      $('am-pt-sweep').onclick = () => setPointSweepMode(!O.ptSweep);
      let ptHold = null;
      const ptRef = { r: r.id, i: idx_, k: ap.k || 'c' };
      const grabNow = () => { ptHold ??= { ms: OPS.grab([ptRef], O.ptSoft ? O.zsoft : 0, 0, false), p0: [...r.pts[idx_]] }; return ptHold; };
      const wirePtCoord = (id, axis) => {
        const el = $(id);
        if (!el) return;
        el.oninput = () => {
          const v = +el.value;
          if (!Number.isFinite(v)) return;
          const h_ = grabNow();
          const d = [0, 0, 0];
          d[axis] = v - h_.p0[axis];
          OPS.moveBy(h_.ms, d[0], d[1], d[2]);
          if (axis === 2 && isWet(r)) { r.hz = true; for (const f_ of r.feats) if (isFall(f_)) f_.h = Math.max(0.5, r4(at(r, f_.a).z - at(r, f_.b).z)); }
          landOld = true;
          syncStripBar();
          draw();
        };
        el.onchange = () => { ptHold = null; commit(); };
      };
      wirePtCoord('ptx', 0); wirePtCoord('pty', 1); wirePtCoord('ptz', 2);
      wire('ptw', (v) => { r.pts[idx_][3] = v; dirty(r); }, commit);
      $('ptsoft').onchange = (ev) => { O.ptSoft = ev.target.checked; };
      $('pt-ins-after').onclick = () => {
        const n = r.pts.length, a = r.pts[idx_];
        let np, insertAt;
        if (idx_ < n - 1) {
          const b = r.pts[idx_ + 1];
          np = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2, (a[3] + b[3]) / 2];
          insertAt = idx_ + 1;
        } else if (r.closed) {
          const b = r.pts[0];
          np = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2, (a[3] + b[3]) / 2];
          insertAt = n;
        } else {
          const prev = r.pts[Math.max(0, idx_ - 1)];
          np = [a[0] + (a[0] - prev[0]) * 0.5, a[1] + (a[1] - prev[1]) * 0.5, a[2], a[3]];
          insertAt = n;
        }
        r.pts.splice(insertAt, 0, np.map((v) => r4(v)));
        dirty(r);
        selectRoadPoint(r, insertAt, 'c');
        commit();
        toast('ok', L.attrPointInserted, 1800);
      };
      $('pt-del').onclick = () => {
        if (r.pts.length <= minPts) return;
        r.pts.splice(idx_, 1);
        dirty(r);
        const nextI = Math.min(idx_, r.pts.length - 1);
        selectRoadPoint(r, nextI, 'c');
        commit();
      };
      wireRoadCards(e, r);
      enhanceThemeControls(e);
      return;
    }

    // ── MULTI-POINT BATCH ATTRIBUTE MANAGER (2+ CONTROL POINTS) ──
    syncMultiPtBase(selPts);
    const avgZ = selPts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / selPts.length;
    const avgW = selPts.reduce((a, q) => a + q.r.pts[q.i][3], 0) / selPts.length;
    const byRoadMap = new Map();
    for (const q of selPts) { if (!byRoadMap.has(q.r)) byRoadMap.set(q.r, []); byRoadMap.get(q.r).push(q.i); }
    const canDelAll = [...byRoadMap.entries()].some(([rr, idxs]) => rr.pts.length - new Set(idxs).size >= (rr.closed ? 3 : 2));

    const banner = `<div class="am-pt-banner">` +
      `<span><strong>${esc(L.ptMultiTitle(selPts.length))}</strong></span>` +
      `<button type="button" class="btn small" id="am-pt-road">${esc(L.ptSelectRoad)}</button>` +
      `</div>`;
    const ptBody = num('pt-dz', L.ptBatchDz, avgZ - multiPtBase.z0, -300, 500, 0.5, 0) +
      num('pt-avgz', L.ptBatchZ, avgZ, -200, 500, 0.5, 0) +
      num('ptw', L.attrPointWidth, avgW, 4, 200, 0.5, 0) +
      `<label class="check-row" style="margin:6px 0"><input type="checkbox" id="ptsoft"${O.ptSoft ? ' checked' : ''}><span>${esc(L.ptSoftInfluence)}</span></label>` +
      `<div class="am-pt-actions">` +
      `<button type="button" class="btn small${O.ptSweep ? ' on' : ''}" id="am-pt-sweep" data-tip-title="${esc(L.ptSweepMode)}" data-tip-desc="${esc(L.ptSweepModeTip)}">${esc(L.ptSweepMode)}</button>` +
      `<button type="button" class="btn small primary" id="pt-flatten" title="${esc(L.ptFlattenZTip)}">${esc(L.ptFlattenZ)}</button>` +
      `<button type="button" class="btn small danger" id="pt-del"${canDelAll ? '' : ' disabled'}>${esc(L.ptDeleteSelected)}</button>` +
      `</div>` +
      `<p class="insp-note" style="margin-top:6px">${esc(L.ptMultiHint)}</p>`;

    e.innerHTML = banner + amCard('pt-transform', L.attrPointTransform, ptBody, { badge: L.ptMultiBadge(selPts.length) }) + buildRoadCards(r, { compact: true });
    wireAmCards(e);
    $('am-pt-road').onclick = () => { O.ptSweep = false; clearPointSel(true); if (OPS.S.ed) editMode(false); else { sel = { r }; panel(); draw(); } };
    $('am-pt-sweep').onclick = () => setPointSweepMode(!O.ptSweep);
    $('ptsoft').onchange = (ev) => { O.ptSoft = ev.target.checked; };

    let batchHold = null;
    const refs = selPts.map((q) => ({ r: q.r.id, i: q.i, k: q.k || 'c' }));
    const grabBatch = () => {
      if (!batchHold) {
        const curAvg = selPts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / selPts.length;
        batchHold = { ms: OPS.grab(refs, O.ptSoft ? O.zsoft : 0, 0, false), avg0: curAvg };
      }
      return batchHold;
    };
    const applyBatchDeltaZ = (dz) => {
      const h_ = grabBatch();
      OPS.moveBy(h_.ms, 0, 0, dz);
      for (const rr of byRoadMap.keys()) if (isWet(rr)) { rr.hz = true; for (const f_ of rr.feats) if (isFall(f_)) f_.h = Math.max(0.5, r4(at(rr, f_.a).z - at(rr, f_.b).z)); }
      landOld = true;
      syncStripBar();
      syncPointInspectorLive();
    };
    wire('pt-dz', (v) => applyBatchDeltaZ((multiPtBase.z0 + v) - grabBatch().avg0), () => { batchHold = null; commit(); });
    wire('pt-avgz', (v) => applyBatchDeltaZ(v - grabBatch().avg0), () => { batchHold = null; commit(); });
    wire('ptw', (v) => {
      for (const q of selPts) q.r.pts[q.i][3] = v;
      for (const rr of byRoadMap.keys()) dirty(rr);
    }, commit);
    $('pt-flatten').onclick = () => {
      const targetZ = r4(selPts.reduce((a, q) => a + q.r.pts[q.i][2], 0) / selPts.length);
      const ms = OPS.grab(refs, O.ptSoft ? O.zsoft : 0, 0, false);
      OPS.liftTo(ms, refs.map((q) => [OPS.pp(q), targetZ]));
      for (const rr of byRoadMap.keys()) if (isWet(rr)) { rr.hz = true; for (const f_ of rr.feats) if (isFall(f_)) f_.h = Math.max(0.5, r4(at(rr, f_.a).z - at(rr, f_.b).z)); }
      multiPtBase.z0 = targetZ;
      landOld = true;
      commit();
    };
    $('pt-del').onclick = () => {
      let removed = 0;
      for (const [rr, idxs] of byRoadMap.entries()) {
        const minR = rr.closed ? 3 : 2;
        const uniq = [...new Set(idxs)].sort((a, b) => b - a);
        for (const iDel of uniq) {
          if (rr.pts.length <= minR) break;
          rr.pts.splice(iDel, 1);
          removed++;
        }
        dirty(rr);
      }
      if (removed) {
        clearPointSel(true);
        sel = { r };
        commit();
      }
    };
    wireRoadCards(e, r);
    enhanceThemeControls(e);
    return;
  }

  // ── ITEM / GROUP INSPECTOR ──
  if (sel.it) {
    const i = sel.it, o = IT[i.t], p0 = pos(i);
    const zCur = i.t === 'arena' ? (i.h ?? 0) : (i.zOff || 0);
    const curRot = Math.round(mod(i.rot || 0, 360));
    const titleVal = i.t === 'note' ? (i.text || '') : (i.title || '');
    const hid = !!i.hide;

    const headerHtml = `<div class="am-header">` +
      `<div class="am-header-top">${toolIconHtml(i.t)}` +
      `<input type="text" class="am-title-input" id="am-name" value="${esc(titleVal)}" placeholder="${esc(tname(i.t))}" aria-label="${esc(L.inspTitle)}">` +
      `<span class="am-type-pill">${esc(tname(i.t))}</span>` +
      `</div>` +
      `<div class="am-quick-bar">` +
      `<button type="button" class="am-qbtn" id="am-focus" title="${esc(L.attrFocusObj)}" data-tip-key="${esc(keyT('view.focus'))}">${esc(L.attrFocusObj)}</button>` +
      `<button type="button" class="am-qbtn" id="irot45" title="R">${esc(L.inspRotate45)}</button>` +
      `<button type="button" class="am-qbtn" id="idup" title="${esc(L.inspDuplicate)}" data-tip-key="${esc(keyT('edit.dup'))}">${esc(L.inspDuplicate)}</button>` +
      `<button type="button" class="am-qbtn${hid ? ' on' : ''}" id="am-hide" title="${esc(hid ? L.eyeShow : L.eyeHide)}">${esc(hid ? L.eyeShow : L.eyeHide)}</button>` +
      `<button type="button" class="am-qbtn danger" id="del" title="${esc(L.inspDelete)}" data-tip-key="${esc(keyT('edit.del'))}">${esc(L.inspDelete)}</button>` +
      `</div></div>`;

    // Card 1: Transform
    let tfBody = `<div class="xyz-box">` +
      `<div class="xyz-head"><span>${esc(L.inspTransform)}</span>` +
      `<div style="display:flex;gap:4px">` +
      `<button type="button" class="xyz-snap-btn" id="izsnap" title="${esc(L.inspGroundSnapTip)}">${esc(L.inspGroundSnap)}</button>` +
      `<button type="button" class="xyz-snap-btn" id="am-reset" title="${esc(L.attrResetTransformTip)}">${esc(L.attrResetTransform)}</button>` +
      `</div></div>` +
      `<div class="xyz-grid">` +
      `<label class="xyz-field"><span class="xyz-tag ax-x">X</span><input type="number" id="ix" step="1" value="${Math.round(p0.x * 10) / 10}"></label>` +
      `<label class="xyz-field"><span class="xyz-tag ax-y">Y</span><input type="number" id="iy" step="1" value="${Math.round(p0.y * 10) / 10}"></label>` +
      `<label class="xyz-field"><span class="xyz-tag ax-z">Z</span><input type="number" id="iz" step="0.5" value="${Math.round(zCur * 10) / 10}"></label>` +
      `</div></div>`;

    if (i.r && byId(i.r)) {
      const r = byId(i.r);
      tfBody += num('is', L.inspRoadMeter, i.s, 0, Math.floor(geo(r).L), 1) + (o.one ? '' : num('iside', L.inspSideOffset, i.side, -60, 60, 0.5));
    }
    if (!o.one && i.t !== 'note') {
      tfBody += num('irot', L.inspRotation, i.rot || 0, -180, 360) +
        `<div class="am-angle-pills">${[0, 90, 180, 270].map((ang) => `<button type="button" class="am-pill${curRot === ang ? ' on' : ''}" data-ang="${ang}">${ang}°</button>`).join('')}</div>`;
    }
    if (i.t === 'arena') {
      tfBody += num('isz', L.optSize, i.size, 40, 460, 10) +
        (i.shape === 'rect' ? num('iw', L.optWidth, i.w || i.size, 30, 460, 5) + num('id', L.optDepthDim, i.d || i.size, 30, 460, 5) : '') +
        num('iwh', L.optWallH, i.wallH ?? 0, 0, 40, 1) +
        num('ih', L.optElev, i.h ?? 0, 0, 80, 1);
    } else if (!o.one && i.t !== 'note') {
      if (!['bldg', 'bunker', 'wall', 'secretwall', 'waterfall', 'cave', 'mineshaft', 'train', 'grandstand', 'gate', 'lighttower', 'fueltank', 'container', 'crane', 'garage', 'blockout', 'deathzone', 'flow_arrow', 'scale_ref', 'prompt_pin', 'cam_pin'].includes(i.t)) {
        tfBody += num('isz', i.t === 'kick' ? L.optLength : o.g === 'ground' || i.t === 'mount' || i.t === 'hazard' || o.g === 'vfx' || ['zone', 'safezone', 'helipad'].includes(i.t) ? L.inspDiameter : L.optSize, i.size, 2, ['mount', 'zone', 'safezone'].includes(i.t) || o.g === 'vfx' ? 420 : Math.max(40, o.size * 3), 0.5);
      }
      if (i.t === 'zone' && i.shape === 'rect') {
        tfBody += num('iw', L.optWidth, i.w || i.size, 20, 460, 5) + num('id', L.optDepthDim, i.d || i.size, 20, 460, 5);
      }
      if ('w' in i || o.f?.includes('w')) tfBody += num('iw', L.optWidth, i.w ?? o.w ?? 20, 2, 160, 1);
      if ('d' in i || o.f?.includes('d')) tfBody += num('id', L.optDepthDim, i.d ?? o.d ?? 16, 2, 160, 1);
      if ('h' in i || o.f?.includes('h')) {
        const hMax = i.t === 'mount' || i.t === 'bldg' ? 200 : i.t === 'vfx_tornado' ? 140 : i.t === 'waterfall' || i.t === 'cave' ? 100 : o.g === 'ground' ? 80 : 40;
        tfBody += num('ih', i.t === 'gdip' ? L.optDepth : o.g === 'prize' ? L.optAirHeight : L.optHeight, i.h ?? o.h ?? 0, 0, hMax, 0.5);
      }
    }

    // Card 2: Hierarchy
    const hierCard = buildHierarchyCard(i, { it: i });

    // Card 3: Properties & Style
    let propBody = '';
    if (i.t === 'cam_pin') {
      propBody += `<div style="display:flex;flex-direction:column;gap:5px;margin:2px 0 8px">` +
        `<button type="button" class="btn primary small" id="ijumpcam" style="width:100%">${esc(L.btnJumpCam)}</button>` +
        `<button type="button" class="btn small" id="iupdatecam" style="width:100%" title="${esc(L.camUpdateHereTip)}">${esc(L.camUpdateHere)}</button>` +
        `</div>` +
        `<div class="opt-hint">${esc(L.camViews)}</div><div class="cam-views">` +
        [['iso', L.viewPersp], ['isom'], ['+z'], ['-x'], ['+x'], ['-y'], ['+y']].map(([v, n]) => `<button type="button" class="btn small" data-camview="${v}">${esc(n || L.triadViews[TRIAD_VIEWS[v][0]])}</button>`).join('') +
        `<button type="button" class="btn small" data-camview="all" title="${esc(L.camWholeTip)}">${esc(L.camWhole)}</button></div>` +
        num('ipitch', L.optCamPitch, i.pitch ?? 24, -85, 90, 1) +
        `<label class="check"><input type="checkbox" id="iflat"${i.flat ? ' checked' : ''}>${esc(L.optCamFlat)}</label>`;
    }
    if (i.t === 'prompt_pin') propBody += `<div class="row"><label>${esc(L.optPriority)}</label><select id="iprio">${['hero', 'gameplay', 'detail'].map((pk) => `<option value="${pk}" ${(i.priority || 'hero') === pk ? 'selected' : ''}>${esc(L.priorities[pk])}</option>`).join('')}</select></div>`;
    if (i.t === 'scale_ref') propBody += `<div class="row"><label>${esc(L.optScaleRef)}</label><select id="iref">${['car', 'truck', 'human'].map((rk) => `<option value="${rk}" ${(i.refKind || 'car') === rk ? 'selected' : ''}>${esc(L.scaleRefKinds[rk])}</option>`).join('')}</select></div>`;
    if (i.t === 'flow_arrow') propBody += `<div class="row"><label>${esc(L.optFlowKind)}</label><select id="iflow">${['route', 'flank', 'sightline', 'ambush'].map((fk) => `<option value="${fk}" ${(i.flowKind || 'route') === fk ? 'selected' : ''}>${esc(L.flowKinds[fk])}</option>`).join('')}</select></div>`;
    if (i.t === 'zone') propBody += `<div class="row"><label>${esc(L.optShape)}</label><select id="ishape">${['circle', 'rect'].map((sk) => `<option value="${sk}" ${(i.shape || 'circle') === sk ? 'selected' : ''}>${esc(L.arenaShapes[sk])}</option>`).join('')}</select></div>`;
    if (i.t === 'blockout') propBody += `<div class="row"><label>${esc(L.optShape)}</label><select id="ishape">${BLOCK_SHAPES.map((sk) => `<option value="${sk}" ${(i.shape || 'box') === sk ? 'selected' : ''}>${esc(L.blockoutShapes[sk])}</option>`).join('')}</select></div>`;
    if (['zone', 'blockout', 'container'].includes(i.t)) propBody += `<div class="row"><label>${esc(L.optColor)}</label><input type="color" id="icol" value="${esc(i.color || '#8fb6ff')}" style="height:26px;padding:1px;background:var(--bg-2);border:1px solid var(--line-2);border-radius:5px"></div>`;
    if (i.t === 'easter') {
      propBody += `<div class="row w"><label>${esc(L.inspHint)}</label><input type="text" id="ihint" value="${esc(i.hint || '')}"></div>` +
        `<div class="row w"><label>${esc(L.inspReward)}</label><input type="text" id="ireward" value="${esc(i.reward || '')}"></div>` +
        `<label class="check-row"><input type="checkbox" id="ihid" ${i.hidden ? 'checked' : ''}><span>${esc(L.optHiddenSecret)}</span></label>`;
    }
    if (i.t === 'arena') {
      propBody += `<div class="row"><label>${esc(L.optShape)}</label><select id="ishape">${['oct', 'circle', 'rect'].map((s) => `<option value="${s}" ${(i.shape || 'oct') === s ? 'selected' : ''}>${esc(L.arenaShapes[s])}</option>`).join('')}</select></div>` +
        `<div class="row"><label>${esc(L.optMaterial)}</label><select id="imat">${['concrete', 'asphalt', 'metal', 'sand', 'earth'].map((m) => `<option value="${m}" ${(i.mat || 'concrete') === m ? 'selected' : ''}>${esc(L.arenaMats[m])}</option>`).join('')}</select></div>`;
    }
    if (i.t === 'weapon') propBody += `<div class="row"><label>${esc(L.optWeaponType)}</label><select id="iwep">${Object.keys(WEAPON_COLOR).map((w) => `<option value="${w}" ${(i.weapon || 'missile') === w ? 'selected' : ''}>${esc(L.weapons[w])}</option>`).join('')}</select></div>`;
    if (i.t === 'hazard') propBody += `<div class="row"><label>${esc(L.optHazardType)}</label><select id="imat">${['lava', 'acid', 'electric'].map((m) => `<option value="${m}" ${(i.mat || 'lava') === m ? 'selected' : ''}>${esc(L.hazardMats[m])}</option>`).join('')}</select></div>`;
    if (i.t === 'rock') propBody += rockRows('i', i.form, i.tone);
    if (i.t === 'portal') propBody += `<div class="row"><label>${esc(L.optPortalPair)}</label><div class="kind-row">${['A', 'B', 'C', 'D'].map((pr) => `<button type="button" class="kind ${(i.pair || 'A') === pr ? 'on' : ''}" data-ipair="${pr}">${pr}</button>`).join('')}</div></div>`;
    if (i.t === 'train') propBody += num('icars', L.optCars, i.cars || 3, 1, 6, 1) + num('ispd', L.optSpeed, i.speed ?? 16, 0, 60, 2);
    if ('destructible' in o) propBody += `<label class="check-row"><input type="checkbox" id="idest" ${i.destructible ? 'checked' : ''}><span>${esc(L.optDestructible)}</span></label>`;
    if (i.t === 'mount') propBody += `<div class="insp-actions"><button type="button" class="btn small" id="itun">${esc(L.inspTunnels)}</button></div>`;
    if (i.t === 'kick') propBody += `<div class="kv"><span>${esc(L.inspSlopeAngle)}</span><b>${Math.round((Math.atan2(i.h, i.size) * 180) / Math.PI)}°</b></div>`;

    // Card 4: AI Reference & Tags
    let aiBody = '';
    if (i.t === 'switch') {
      aiBody += `<div class="row w"><label>${esc(L.inspTargetTag)}</label><input type="text" id="ittag" value="${esc(i.targetTag || '')}" placeholder="${esc(L.inspTagPlaceholder)}"></div>`;
    } else if (['trap', 'hazard', 'secret', 'world', 'combat', 'blueprint'].includes(o.g)) {
      aiBody += `<div class="row w"><label>${esc(L.inspTag)}</label><input type="text" id="itag" value="${esc(i.tag || '')}" placeholder="${esc(L.inspTagPlaceholder)}"></div>`;
    }
    if (i.t !== 'note') {
      aiBody += `<div class="row w"><label>${esc(L.optAiPrompt)}</label><textarea class="insp-textarea" id="iaiprompt" placeholder="${esc(L.optAiPromptPh)}">${esc(i.aiPrompt || '')}</textarea></div>` +
        `<div class="ref-img-box">` +
        `<div style="display:flex;align-items:center;justify-content:space-between;gap:6px"><span style="font-size:11.2px;color:var(--text-2)">${esc(L.optRefImage)}</span>` +
        `<div style="display:flex;gap:4px"><button type="button" class="btn small" id="iattachimg">${esc(L.btnAttachImg)}</button>` +
        (i.refImage ? `<button type="button" class="btn small danger" id="iclearimg">${esc(L.btnClearImg)}</button>` : '') +
        `</div></div>` +
        (i.refImageData ? `<img class="ref-img-thumb" src="${i.refImageData}" alt="ref">` : '') +
        (i.refImage ? `<div class="ref-img-path" title="${esc(i.refImage)}">${esc(i.refImage)}</div>` : '') +
        `</div>`;
    }
    const hasAi = !!(i.tag || i.targetTag || i.aiPrompt || i.refImage);

    e.innerHTML = headerHtml +
      amCard('transform', L.attrTransform, tfBody) +
      hierCard +
      (propBody ? amCard('props', L.attrProperties, propBody) : '') +
      (aiBody ? amCard('ai', L.attrAiRef, aiBody, { badge: hasAi ? '✦' : '', defaultClosed: !hasAi }) : '');

    wireAmCards(e);
    wireHierarchyCard(e, { it: i });

    $('del').onclick = remove;
    $('am-focus').onclick = focusSelection;
    $('am-hide').onclick = () => showObjs([{ it: i }], !!i.hide);
    $('irot45').onclick = () => rotateSelected(45);
    $('idup').onclick = duplicateSelected;
    $('am-name').onchange = (ev) => {
      const val = ev.target.value.trim();
      if (i.t === 'note') i.text = val;
      else if (val) i.title = val;
      else delete i.title;
      commit();
    };
    if ($('ix')) {
      $('ix').oninput = (ev) => { const v = +ev.target.value; if (!Number.isFinite(v)) return; if (i.r) free(i); i.x = v; if (i.t === 'mount' || i.t === 'arena' || i.gnd) landOld = true; followKids(); draw(); };
      $('ix').onchange = commit;
    }
    if ($('iy')) {
      $('iy').oninput = (ev) => { const v = +ev.target.value; if (!Number.isFinite(v)) return; if (i.r) free(i); i.y = v; if (i.t === 'mount' || i.t === 'arena' || i.gnd) landOld = true; followKids(); draw(); };
      $('iy').onchange = commit;
    }
    if ($('iz')) {
      $('iz').oninput = (ev) => {
        const v = +ev.target.value; if (!Number.isFinite(v)) return;
        if (i.t === 'arena') { i.h = clamp(v, -30, 140); landOld = true; }
        else { const nz = clamp(v, -40, 220); if (Math.abs(nz) < 0.05) delete i.zOff; else i.zOff = nz; if (i.gnd) landOld = true; }
        followKids();
        draw();
      };
      $('iz').onchange = commit;
    }
    if ($('izsnap')) $('izsnap').onclick = () => {
      if (i.t === 'arena') { i.h = 0; landOld = true; } else delete i.zOff;
      followKids();
      commit();
    };
    if ($('am-reset')) $('am-reset').onclick = () => {
      i.rot = 0;
      if (i.t === 'arena') { i.h = 0; landOld = true; } else delete i.zOff;
      followKids();
      commit();
    };
    for (const b of e.querySelectorAll('[data-ang]')) {
      b.onclick = () => {
        i.rot = +b.dataset.ang;
        followKids();
        commit();
      };
    }
    if ($('itun')) $('itun').onclick = () => { RTL.tunAll(i); draw(); };
    if ($('ihint')) $('ihint').onchange = (ev) => { i.hint = ev.target.value; commit(); };
    if ($('ireward')) $('ireward').onchange = (ev) => { i.reward = ev.target.value; commit(); };
    if ($('itag')) $('itag').onchange = (ev) => { i.tag = ev.target.value.trim(); commit(); };
    if ($('ittag')) $('ittag').onchange = (ev) => { i.targetTag = ev.target.value.trim(); commit(); };
    if ($('ishape')) $('ishape').onchange = (ev) => { i.shape = ev.target.value; landOld = true; commit(); };
    if ($('imat')) $('imat').onchange = (ev) => { i.mat = ev.target.value; commit(); };
    if ($('iform')) $('iform').onchange = (ev) => { i.form = ev.target.value; commit(); };
    if ($('itone')) $('itone').onchange = (ev) => { i.tone = ev.target.value; commit(); };
    if ($('iwep')) $('iwep').onchange = (ev) => { i.weapon = ev.target.value; commit(); };
    if ($('idest')) $('idest').onchange = (ev) => { i.destructible = ev.target.checked; commit(); };
    if ($('ihid')) $('ihid').onchange = (ev) => { i.hidden = ev.target.checked; commit(); };
    if ($('ijumpcam')) $('ijumpcam').onclick = () => flyToCamera(i);
    if ($('iflat')) $('iflat').onchange = (ev) => { if (ev.target.checked) i.flat = true; else delete i.flat; commit(); };
    for (const b of e.querySelectorAll('[data-camview]')) b.onclick = () => cameraToView(i, b.dataset.camview, b.dataset.camview === 'all');
    if ($('iupdatecam')) $('iupdatecam').onclick = () => updateCameraToCurrentView(i);
    if ($('iprio')) $('iprio').onchange = (ev) => { i.priority = ev.target.value; commit(); };
    if ($('iref')) $('iref').onchange = (ev) => { i.refKind = ev.target.value; commit(); };
    if ($('iflow')) $('iflow').onchange = (ev) => { i.flowKind = ev.target.value; commit(); };
    if ($('icol')) $('icol').oninput = (ev) => { i.color = ev.target.value; draw(); };
    if ($('icol')) $('icol').onchange = (ev) => { i.color = ev.target.value; commit(); };
    if ($('iaiprompt')) $('iaiprompt').onchange = (ev) => { i.aiPrompt = ev.target.value.trim(); commit(); };
    if ($('iattachimg')) $('iattachimg').onclick = async () => {
      try {
        const picked = await invoke('pick_image_dialog', { lang: currentLang });
        if (picked) {
          i.refImage = picked.path;
          if (picked.data_url) i.refImageData = picked.data_url;
          commit();
        }
      } catch (err) { toast('err', String(err), 4500); }
    };
    if ($('iclearimg')) $('iclearimg').onclick = () => { delete i.refImage; delete i.refImageData; commit(); };
    wire('ipitch', (v) => (i.pitch = v), commit);
    for (const b of e.querySelectorAll('[data-ipair]')) b.onclick = () => { i.pair = b.dataset.ipair; commit(); };
    wire('is', (v) => (i.s = v), commit);
    wire('iside', (v) => (i.side = v), commit);
    wire('isz', (v) => { i.size = v; if (i.t === 'mount' || i.t === 'arena' || i.gnd) landOld = true; }, commit);
    wire('irot', (v) => { i.rot = v; followKids(); }, commit);
    wire('iw', (v) => { i.w = v; if (i.gnd) landOld = true; }, commit);
    wire('id', (v) => { i.d = v; if (i.gnd) landOld = true; }, commit);
    wire('iwh', (v) => (i.wallH = v), commit);
    wire('ih', (v) => { i.h = v; if (i.t === 'mount' || i.t === 'arena') landOld = true; }, commit);
    wire('icars', (v) => (i.cars = Math.round(v)), commit);
    wire('ispd', (v) => { i.speed = v; ensureVfxLoop(); }, commit);
    enhanceThemeControls(e);
    return;
  }

  // ── ROAD FEATURE INSPECTOR ──
  if (sel.f) {
    const f = sel.f, r = sel.r, k = FEAT[f.t], lenL = geo(r).L;
    let body = num('fa', L.inspStartsAt, f.a, 0, Math.floor(lenL), 1, 0) + (isFall(f) ? '' : num('fl', L.optLength, flen(r, f), 4, Math.floor(lenL * 0.9), 1));
    if (isFall(f)) {
      const wet = RTL.flooded(r);
      body += num('fh', L.optFallH, f.h, 0.5, 200, 0.5) + num('fzt', L.inspWaterTop, at(r, f.a).z, -200, 500, 0.5, 0) + num('fzb', L.inspWaterLow, at(r, f.b).z, -200, 500, 0.5, 0) +
        (wet.length ? `<div class="warn">${esc(L.warnFlooded(wet.join(', ')))}</div>` : '');
    } else if (k.fence) {
      const opt = (v, cur, n) => `<option value="${v}" ${v === cur ? 'selected' : ''}>${esc(n)}</option>`;
      if (!isFull(r)) body += `<div class="row w"><select id="fsd" aria-label="${esc(L.optSideAria)}">${['both', 'left', 'right'].map((x) => opt(x, f.sd, sideName(x))).join('')}</select></div>`;
      if (r.feats.some((x) => x.t === 'verge')) body += `<div class="row w"><select id="fon" aria-label="${esc(tname('fence'))}">${opt('road', f.on || 'road', L.inspFenceRoad)}${opt('verge', f.on || 'road', L.inspFenceVerge)}</select></div>`;
      body += num('fh', L.optFenceH, f.h, 0.5, 20, 0.5) + `<label class="check-row"><input type="checkbox" id="fthru" ${f.thru ? 'checked' : ''}><span>${esc(L.inspFenceThru)}</span></label><p class="insp-note">${esc(L.inspFenceNote)}</p>`;
    } else if (k.step || k.bell) body += num('fh', f.t === 'gap' ? L.optGapDrop : f.t === 'dip' || f.t === 'drop' ? L.optDepth : L.optHeight, f.h, f.t === 'gap' ? -10 : 0, 80, 0.5);
    if (k.side) body += `<div class="row w"><select id="fsd">${['both', 'left', 'right'].map((x) => `<option value="${x}" ${f.sd === x ? 'selected' : ''}>${esc(sideName(x))}</option>`).join('')}</select></div>` + num('fw', L.optWidth, f.w, 2, 80) + num('fh', L.optSlow, f.h, 0, 90, 5);
    if (k.tilt) { const diff = m1(at(r, f.a + flen(r, f) / 2).w * Math.sin((f.h * Math.PI) / 180)); body += num('fh', L.optTiltDeg, f.h, 1, 60) + `<div class="kv"><span>${esc(L.inspSideHigher(k.tilt > 0))}</span><b>${esc(L.inspBySuffix(diff))}</b></div>`; }
    if (k.step && f.t !== 'gap' && !isFall(f)) body += `<div class="kv"><span>${esc(L.inspAvgSlope)}</span><b>${Math.round((f.h / flen(r, f)) * 100)}%</b></div>`;
    if (k.step && r.closed) body += `<p class="insp-note">${esc(L.inspLoopReturnNote)}</p>`;

    const hdr = `<div class="am-header">` +
      `<div class="am-header-top">${toolIconHtml(f.t)}<span class="am-title-input" style="cursor:default">${esc(tname(f.t))}</span><span class="am-type-pill">${esc(r.name)}</span></div>` +
      `<div class="am-quick-bar">` +
      `<button type="button" class="am-qbtn" id="am-focus">${esc(L.attrFocusObj)}</button>` +
      `<button type="button" class="am-qbtn" id="am-froad">${esc(L.ptSelectRoad)}</button>` +
      `<button type="button" class="am-qbtn danger" id="del" data-tip-key="${esc(keyT('edit.del'))}">${esc(L.inspDelete)}</button>` +
      `</div></div>`;
    e.innerHTML = hdr + amCard('props', L.attrProperties, body);
    wireAmCards(e);
    $('del').onclick = remove;
    $('am-focus').onclick = focusSelection;
    $('am-froad').onclick = () => { sel = { r }; panel(); draw(); };
    const ch = (g) => (v) => { raise(r, f, -1); g(v); raise(r, f, 1); };
    const put = (a, l) => { if (r.closed) { f.a = mod(a, lenL); f.b = mod(a + l, lenL); } else { f.a = clamp(a, 0, Math.max(0, lenL - l)); f.b = Math.min(f.a + l, lenL); } snapF(r, f); };
    wire('fa', ch((v) => (isFall(f) ? RTL.putFall(r, f, v) : put(v, flen(r, f)))), commit);
    wire('fzt', (v) => RTL.fallTop(r, f, v), commit);
    wire('fzb', (v) => { const z = at(r, f.a).z; raise(r, f, -1); f.h = Math.max(0.5, r4(z - v)); raise(r, f, 1); }, commit);
    if ($('fon')) $('fon').onchange = (ev) => { f.on = ev.target.value; commit(); };
    if ($('fthru')) $('fthru').onchange = (ev) => { if (ev.target.checked) f.thru = true; else delete f.thru; commit(); };
    wire('fl', ch((v) => put(f.a, v)), commit);
    wire('fh', ch((v) => (f.h = v)), commit);
    wire('fw', (v) => (f.w = v), commit);
    if ($('fsd')) $('fsd').onchange = (ev) => { f.sd = ev.target.value; commit(); };
    enhanceThemeControls(e);
    return;
  }

  // ── ROAD / RIVER / FIELD / PLAZA INSPECTOR ──
  const r = sel.r, wet = isWet(r), hid = !!r.hide;
  const roadTypeLbl = isBall(r) ? kindShort('ball') : r.kind === 'field' ? L.inspRoadField : wet ? (r.closed ? tname('pool') : tname('river')) : r.plz || (r.closed && r.fill) ? L.inspPlaza : r.closed ? L.inspRoadLoop : L.inspRoadOpen;
  const hdr = `<div class="am-header">` +
    `<div class="am-header-top">${toolIconHtml(isBall(r) ? 'ball' : r.kind === 'field' ? 'field' : isPool(r) ? 'pool' : wet ? 'river' : r.plz ? (r.plz.t === 'o' ? 'plo' : 'plr') : 'pen')}` +
    `<input type="text" class="am-title-input" id="rn" aria-label="${esc(L.inspRoadNameAria)}" value="${esc(r.name)}">` +
    `<span class="am-type-pill">${esc(roadTypeLbl)}</span></div>` +
    `<div class="am-quick-bar">` +
    `<button type="button" class="am-qbtn" id="am-focus" data-tip-key="${esc(keyT('view.focus'))}">${esc(L.attrFocusObj)}</button>` +
    `<button type="button" class="am-qbtn" id="irot45" title="R">${esc(L.inspRotate45)}</button>` +
    `<button type="button" class="am-qbtn" id="idup" data-tip-key="${esc(keyT('edit.dup'))}">${esc(L.inspDuplicate)}</button>` +
    `<button type="button" class="am-qbtn${hid ? ' on' : ''}" id="am-hide">${esc(hid ? L.eyeShow : L.eyeHide)}</button>` +
    `<button type="button" class="am-qbtn danger" id="del" data-tip-key="${esc(keyT('edit.del'))}">${esc(L.inspDelete)}</button>` +
    `</div></div>`;

  e.innerHTML = hdr + buildRoadCards(r);
  wireAmCards(e);
  $('del').onclick = remove;
  $('am-focus').onclick = focusSelection;
  $('irot45').onclick = () => rotateSelected(45);
  $('idup').onclick = duplicateSelected;
  $('am-hide').onclick = () => showObjs([{ r }], !!r.hide);
  wireRoadCards(e, r);
  enhanceThemeControls(e);
}

/* ---- Presets Gallery Modal ---- */
function openPresetsModal() {
  closeMenus();
  const L = t();
  $('presets-title').textContent = L.presetsTitle;
  $('presets-lead').textContent = L.presetsLead;
  $('presets-x').title = L.winClose;
  $('preset-grid').innerHTML = L.presetCards
    .map((c) => {
      const cls = c.kind === 'racing' ? ' racing' : c.kind === 'hybrid' ? ' hybrid' : c.kind === 'empty' ? ' empty' : '';
      return `<button type="button" class="preset-card" data-preset="${c.id}"><div class="preset-top"><strong>${esc(c.title)}</strong><span class="preset-badge${cls}">${esc(c.badge)}</span></div><p>${esc(c.desc)}</p></button>`;
    })
    .join('');
  for (const b of $('preset-grid').querySelectorAll('[data-preset]')) {
    b.onclick = () => {
      const pid = b.dataset.preset;
      $('presets-modal').hidden = true;
      if (pid === 'blank_arena') { openNewModal('arena'); return; }
      if (pid === 'cyberlands' && defaultTrackJson) PROJ.open(defaultTrackJson, { clean: true });
      else PROJ.open(buildPreset(pid, currentLang));
      setTool('sel');
      persistPrefs();
      toast('ok', t().statPresetLoaded(doc.name));
    };
  }
  $('presets-modal').hidden = false;
}

/* ---- MCP Connections Modal & Live Bridge Handler ---- */
function updateMcpTopBadge() {
  const s = mcpState;
  const dot = $('mcp-dot');
  const cnt = $('mcp-count');
  if (!s) return;
  const connected = (s.clients || []).filter((c) => c.connected).length;
  const total = (s.clients || []).length || 3;
  const hasLiveSession = (s.sessions || []).length > 0;
  cnt.textContent = `${connected}/${total}`;
  dot.classList.toggle('on', connected > 0 && !hasLiveSession);
  dot.classList.toggle('active', hasLiveSession);
}

function renderMcpModal() {
  const L = t();
  $('mcp-copy').textContent = L.mcpCopyConfig;
  $('mcp-refresh').textContent = L.mcpRefresh;
  $('mcp-all').textContent = L.mcpConnectAll;

  const s = mcpState;
  if (!s) {
    $('mcp-body').innerHTML = `<p class="modal-lead">${esc(L.mcpLead)}</p>`;
    return;
  }

  const hero = `<div class="mcp-hero">
    <div class="mcp-hero-status"><span class="mcp-dot${s.running ? ' on' : ''}"></span><span>${esc(s.running ? L.mcpBridgeOnline(s.port) : L.mcpBridgeOffline)}</span></div>
    <p>${esc(L.mcpLead)}</p>
  </div>`;

  const clientsHtml = `<div class="mcp-clients">${(s.clients || [])
    .map((c) => {
      const ico = CLIENT_ICONS[c.key] || '';
      const statusText = !c.found ? L.mcpNotFound : c.connected ? (c.skill ? L.mcpSkillReady : L.mcpConnected) : L.mcpNotConnected;
      return `<div class="mcp-client">
        <div class="mcp-client-ico">${ico}</div>
        <div class="mcp-client-info">
          <div class="mcp-client-name">${esc(c.name)}${c.connected ? `<span class="mcp-tag">${esc(L.mcpConnected)}</span>` : ''}</div>
          <div class="mcp-client-sub" title="${esc(c.configPath)}">${esc(statusText)} · ${esc(c.configPath)}</div>
        </div>
        <button type="button" class="btn small${c.connected ? '' : ' primary'}" data-mcp-toggle="${c.key}" data-enable="${c.connected ? '0' : '1'}" ${!c.found && !c.connected ? 'disabled' : ''}>${esc(c.connected ? L.mcpDisconnect : L.mcpConnect)}</button>
      </div>`;
    })
    .join('')}</div>`;

  const sessions = s.sessions || [];
  const sessHtml = `<div class="mcp-sessions"><h4>${esc(L.mcpSessionsTitle)}</h4>` +
    (sessions.length
      ? sessions.map((ss_) => `<div class="mcp-session-row"><span class="mcp-dot active"></span><b>${esc(ss_.client)}</b><span>· ${esc(L.mcpCalls(ss_.calls))}</span><span style="margin-left:auto;color:var(--text-3);font-size:11px">${esc(ss_.cwd)}</span></div>`).join('')
      : `<p class="insp-note">${esc(L.mcpNoSessions)}</p>`) +
    `</div>`;

  $('mcp-body').innerHTML = hero + clientsHtml + sessHtml;
  for (const btn of $('mcp-body').querySelectorAll('[data-mcp-toggle]')) {
    btn.onclick = async () => {
      const key = btn.dataset.mcpToggle;
      const enable = btn.dataset.enable === '1';
      btn.disabled = true;
      try {
        mcpState = await invoke('mcp_connect', { key, enable });
        updateMcpTopBadge();
        renderMcpModal();
        const cl = (mcpState.clients || []).find((x) => x.key === key);
        toast('ok', enable ? L.mcpConnectedToast(cl?.name || key) : L.mcpDisconnectedToast(cl?.name || key));
      } catch (err) {
        toast('err', String(err), 6000);
        btn.disabled = false;
      }
    };
  }
}

const openMcpModal = () => SETT.open('mcp');
async function loadMcp() {
  try {
    mcpState = await invoke('mcp_status');
    updateMcpTopBadge();
  } catch {}
  renderMcpModal();
}

/* ---- AI Reference Pack Modal, BLUEPRINT.md & 3D Greybox OBJ Exporter ---- */
function buildCurrentBlueprintMd() {
  const roadLengths = new Map(doc.roads.map((r) => [r, geo(r).L3]));
  return generateBlueprintMd(doc, { bounds: bounds(), roadLengths, itemZFn: itemZ });
}

function buildCurrentGreyboxObj() {
  if (!LAST_LAND_BUF || landOld) makeLand();
  if (!LAST_BODY_BUF || meshOld) build3();
  return buffersToObj(LAST_LAND_BUF, LAST_LAND_COUNT, LAST_BODY_BUF, LAST_BODY_COUNT, doc.name || 'ThreadCreator');
}

function captureCanvas(clean = true) {
  const back = soloFrame();
  try { return captureOne(clean); } finally { back(); }
}
function captureOne(clean) {
  const out = document.createElement('canvas');
  const scale = Math.min(1, 1440 / Math.max(VW || 1280, VH || 720));
  if (D3) {
    paint3(cx, clean);
    out.width = Math.round(cg.width * scale);
    out.height = Math.round(cg.height * scale);
    const octx = out.getContext('2d');
    octx.drawImage(cg, 0, 0, out.width, out.height);
    octx.drawImage(cv, 0, 0, out.width, out.height);
  } else {
    paint(cx, clean);
    out.width = Math.round(cv.width * scale);
    out.height = Math.round(cv.height * scale);
    out.getContext('2d').drawImage(cv, 0, 0, out.width, out.height);
  }
  return out;
}
const captureCurrentCanvasPng = (clean = true) => captureCanvas(clean).toDataURL('image/png');

function openAiPackModal() {
  closeMenus();
  const L = t();
  $('aipack-title').textContent = L.aiPackTitle;
  $('aipack-x').title = L.winClose;
  $('aipack-copy').textContent = L.aiPackBtnCopyBrief;
  $('aipack-export').textContent = L.aiPackBtnExport;
  const md = buildCurrentBlueprintMd();
  const camCount = doc.items.filter((i) => i.t === 'cam_pin').length;
  $('aipack-body').innerHTML =
    `<p class="modal-lead">${esc(L.aiPackLead)}</p>` +
    `<div class="aipack-checks">` +
      `<label class="check-row"><input type="checkbox" id="pack-obj" checked><span>${esc(L.aiPackIncludeObj)}</span></label>` +
      `<label class="check-row"><input type="checkbox" id="pack-cams" checked><span>${esc(L.aiPackIncludeCams)} (${camCount})</span></label>` +
    `</div>` +
    `<pre class="aipack-preview">${esc(md)}</pre>`;
  $('aipack-modal').hidden = false;
}

async function runAiPackExport() {
  const btn = $('aipack-export');
  btn.disabled = true;
  const back = soloFrame(), saved = { D3, pose: getPose(), activeCamId, pilotCam };
  try {
    const incObj = $('pack-obj')?.checked ?? true;
    const incCams = $('pack-cams')?.checked ?? true;
    const md = buildCurrentBlueprintMd();
    const obj = incObj ? buildCurrentGreyboxObj() : '';

    const images = [];
    activeCamId = null; pilotCam = false; meshOld = true;
    set3(false, true); fit();
    images.push({ name: 'blueprint_2d.png', png_base64: captureCurrentCanvasPng(true) });
    if (start3()) {
      set3(true, true); fit();
      images.push({ name: 'view_3d_overview.png', png_base64: captureCurrentCanvasPng(true) });
      if (incCams) {
        const cams = doc.items.filter((i) => i.t === 'cam_pin');
        cams.forEach((c, idx) => {
          jumpToCamera(c, true);
          images.push({ name: `cam_${idx + 1}.png`, png_base64: captureCurrentCanvasPng(true) });
        });
      }
    }

    activeCamId = saved.activeCamId; pilotCam = saved.pilotCam; meshOld = true;
    set3(saved.D3, true); setPose(saved.pose); syncViewButtons();
    back();
    renderCamViewfinder(); buildCamStrip();
    draw(1);

    const cleanDoc = JSON.parse(JSON.stringify(doc));
    for (const it of cleanDoc.items || []) delete it.refImageData;

    const res = await invoke('export_ai_pack_dialog', {
      suggestedDir: fname(),
      blueprintMd: md,
      levelJson: JSON.stringify(cleanDoc, null, 2),
      greyboxObj: obj,
      images,
      lang: currentLang,
    });
    if (res) {
      $('aipack-modal').hidden = true;
      toast('ok', t().aiPackExported(res.files.length), 5000);
    }
  } catch (err) {
    set3(saved.D3, true); setPose(saved.pose); syncViewButtons(); draw(1);
    toast('err', String(err), 6000);
  } finally {
    btn.disabled = false;
  }
}

/* ---- Live MCP Request Executor (runs inside live editor!) ---- */
const itemById = (id) => doc.items.find((x) => x.id === toNum(id));
const idSet = (list) => new Set((Array.isArray(list) ? list : []).map(toNum).filter((n) => n !== null));
const oneOf = (v, list, label) => {
  if (!list.includes(v)) throw new Error(`${label} must be one of: ${list.join(', ')}`);
  return v;
};

/** Moves an item in world space; an item riding on a road is released first. A turn sign catches the edge of a road there. */
function placeItem(it, spec) {
  const x = spec.x === undefined ? null : toNum(spec.x), y = spec.y === undefined ? null : toNum(spec.y);
  if ((spec.x !== undefined && x === null) || (spec.y !== undefined && y === null)) return ['x and y must be numbers'];
  if (x === null && y === null) return [];
  if (IT[it.t].g === 'sign') {
    const p = pos(it);
    moveItemTo(it, x ?? p.x, y ?? p.y);
    if (!it.r) return [NO_EDGE];
    const q = pos(it);
    it.x = r4(q.x); it.y = r4(q.y);
    return [];
  }
  if (it.r) free(it);
  if (x !== null) it.x = x;
  if (y !== null) it.y = y;
  return [];
}

const NO_EDGE = 'no edge of a road within 10 m, the sign stands free and does not turn to the driver';

const MCP_OPS = {
  track_get_state() {
    const ar = analyzeArena();
    const rt = routes();
    const itemsByType = {};
    for (const i of doc.items) itemsByType[i.t] = (itemsByType[i.t] || 0) + 1;
    return {
      name: doc.name,
      mode: doc.mode || 'racing',
      mood: doc.mood,
      biome: doc.biome,
      weather: doc.weather,
      laps: doc.laps,
      viewMode: D3 ? '3d' : '2d',
      filePath: currentFilePath,
      unsavedChanges: last !== savedSnapshot,
      undoSteps: hist.length,
      openProjects: PROJ.names(),
      redoSteps: fut.length,
      selectedId: sel?.it?.id ?? sel?.r?.id ?? null,
      roads: doc.roads.map((r) => ({ id: r.id, name: r.name, kind: r.kind, closed: r.closed, length3d: Math.round(geo(r).L3), points: r.pts.length, features: r.feats.length })),
      itemCount: doc.items.length,
      itemsByType,
      arenaCounts: ar.counts,
      arenaWarnings: ar.warnings,
      shortestRoute: rt.mn ? Math.round(rt.mn.d) : null,
      longestRoute: rt.mx ? Math.round(rt.mx.d) : null,
      mapSize: doc.size || null,
      outsideMap: outsideMap().map((o) => o.id),
      bounds: bounds().map((v) => Math.round(v)),
    };
  },

  track_get_doc() {
    // Embedded thumbnails can be megabytes of base64; the image path is what an agent needs.
    return { ...doc, items: doc.items.map(({ refImageData, ...it }) => it) };
  },

  track_set_doc(args, client) {
    if (!args.doc || !Array.isArray(args.doc.roads) || !Array.isArray(args.doc.items)) throw new Error('doc must include roads and items arrays');
    const { doc: clean, issues } = normalizeDoc(args.doc, { kinds: KIND_COLOR, feats: FEAT, items: IT, strict: true });
    for (const it of clean.items) {
      const old = it.refImage && itemById(it.id);
      if (old?.refImageData && old.refImage === it.refImage) it.refImageData = old.refImageData;
    }
    const keep = getPose();
    swap(clean, false);
    if (args.fit_view === false) { setPose(keep); syncViewButtons(); draw(); }
    toast('info', t().statMcpAction(client, t().mcpOps.setDoc));
    return { ok: true, name: doc.name, roads: doc.roads.length, items: doc.items.length, ...(issues.length ? { warnings: issues } : {}) };
  },

  track_generate_preset(args, client) {
    const preset = oneOf(args.preset || 'coliseum', ['coliseum', 'rooftop', 'wasteland', 'derby', 'cyberlands', 'blank', 'blank_arena'], 'preset');
    const size = args.map_size === undefined ? null : cleanSize(args.map_size);
    if (args.map_size !== undefined && !size) throw new Error('map_size must be { w, h } in meters');
    // A preset is a new map: detach it from the open file so the next Ctrl+S cannot overwrite that file.
    currentFilePath = null;
    if (preset === 'cyberlands' && defaultTrackJson) {
      const parsed = JSON.parse(defaultTrackJson);
      if (args.name) parsed.name = args.name;
      if (size) parsed.size = size;
      swap(parsed, false);
    } else {
      swap({ ...buildPreset(preset, currentLang, args.name || ''), ...(size ? { size } : {}) }, false);
    }
    persistPrefs();
    toast('info', t().statMcpAction(client, doc.name));
    return { ok: true, preset, name: doc.name, mode: doc.mode, mapSize: doc.size || null, roads: doc.roads.length, items: doc.items.length };
  },

  track_add_road(args, client) {
    const warnings = [];
    const r = {
      id: 0,
      name: String(args.name || t().newRoadPrefix + (doc.roads.length + 1)),
      kind: oneOf(args.kind || 'asphalt', Object.keys(KIND_COLOR), 'kind'),
      ...(args.cond && args.cond !== 'dry' ? { cond: oneOf(args.cond, ['dry', 'wet', 'ice'], 'cond') } : {}),
      closed: !!args.closed,
      ...(args.fill ? { fill: true } : {}),
      pts: cleanPoints(args.pts, 'new road'),
      feats: cleanFeats(args.feats, FEAT, warnings, 'new road'),
    };
    if (isWet(r)) warnings.push(...applyLiquid(r, args));
    if (isBall(r)) {
      if (r.closed || r.feats.length) throw new Error('A ball way runs from its Spawner (first point) to its Ender (last point): it is never closed and has no features');
      Object.assign(r, { step: 5, every: clamp(toNum(args.every) ?? 3, 0.5, 60), speed: clamp(toNum(args.speed) ?? 50, 5, 200) });
      delete r.fill; delete r.cond;
      for (const p of r.pts) p[3] = 3;
      if (geo(r).L < 8) throw new Error('A ball way needs at least 8 m between the Spawner and the Ender');
      resample(r);
    }
    r.id = nid();
    for (const f of r.feats) f.id = nid();
    doc.roads.push(r);
    commit();
    toast('info', t().statMcpAction(client, t().mcpOps.addRoad));
    return { ok: true, id: r.id, name: r.name, length3d: Math.round(geo(r).L3), ...(warnings.length ? { warnings } : {}) };
  },

  track_add_objects(args, client) {
    const list = Array.isArray(args.items) ? args.items : [];
    if (!list.length) throw new Error('items must be a non-empty array');
    const ids = [], skipped = [], warnings = [];
    list.forEach((spec, index) => {
      if (!spec || !Object.hasOwn(IT, spec.t)) { skipped.push({ index, t: spec?.t ?? null, reason: 'unknown type' }); return; }
      const x = toNum(spec.x), y = toNum(spec.y);
      if (x === null || y === null) { skipped.push({ index, t: spec.t, reason: 'x and y must be numbers' }); return; }
      const base = mk(spec.t, x, y, null);
      warnings.push(...[...(IT[spec.t].g === 'sign' ? placeItem(base, { x, y }) : []), ...applyItemSpec(base, spec)].map((w) => `#${index} ${w}`));
      ids.push(add(base).id);
    });
    if (!ids.length) throw new Error(`Nothing was added: ${skipped.map((s) => `#${s.index} "${s.t}" ${s.reason}`).join('; ')}. Valid types: ${Object.keys(IT).join(', ')}`);
    commit();
    toast('info', t().statMcpAction(client, t().mcpOps.addedObjs(ids.length)));
    return { ok: true, added: ids.length, ids, ...(skipped.length ? { skipped } : {}), ...(warnings.length ? { warnings } : {}) };
  },

  track_update_objects(args, client) {
    const list = Array.isArray(args.items) ? args.items : [];
    if (!list.length) throw new Error('items must be a non-empty array of { id, ...fields }');
    const updated = [], notFound = [], warnings = [];
    for (const spec of list) {
      const it = itemById(spec?.id);
      if (!it) { notFound.push(spec?.id ?? null); continue; }
      warnings.push(...[...placeItem(it, spec), ...applyItemSpec(it, spec)].map((w) => `id ${it.id}: ${w}`));
      updated.push(it.id);
    }
    if (!updated.length) throw new Error(`No object has these ids: ${notFound.join(', ')}. Read ids with track_get_doc.`);
    commit();
    toast('info', t().statMcpAction(client, t().mcpOps.updated(updated.length)));
    return { ok: true, updated: updated.length, ids: updated, ...(notFound.length ? { notFound } : {}), ...(warnings.length ? { warnings } : {}) };
  },

  track_scatter_traps(args, client) {
    const pool = Array.isArray(args.pool) && args.pool.length ? args.pool : RANDOM_TRAP_POOL;
    if (!pool.some((k) => IT[k]?.g === 'trap' || k === 'hazard')) throw new Error(`pool must contain trap types: ${RANDOM_TRAP_POOL.join(', ')}`);
    const before = new Set(doc.items);
    const placed = scatterRandomTraps({
      count: clamp(Math.round(toNum(args.count) ?? 12), 1, 60),
      pool: pool.filter((k) => IT[k]?.g === 'trap' || k === 'hazard'),
      cx_: toNum(args.center_x),
      cy_: toNum(args.center_y),
      radius: toNum(args.radius),
      minSpacing: toNum(args.min_spacing) ?? 18,
    });
    commit();
    toast('info', t().statMcpAction(client, t().mcpOps.scattered(placed)));
    return { ok: true, placed, ids: doc.items.filter((i) => !before.has(i)).map((i) => i.id) };
  },

  track_remove_objects(args, client) {
    const rIds = idSet(args.road_ids), iIds = idSet(args.item_ids), types = new Set(args.item_types || []);
    if (!rIds.size && !iIds.size && !types.size) throw new Error('Pass item_ids, road_ids or item_types');
    const beforeR = doc.roads.length, beforeI = doc.items.length;
    doc.roads = doc.roads.filter((r) => !rIds.has(r.id));
    // Objects riding on a removed road go with it, the same as deleting the road by hand.
    doc.items = doc.items.filter((i) => !iIds.has(i.id) && !types.has(i.t) && !(i.r && rIds.has(i.r)));
    sel = null;
    commit();
    const result = { ok: true, removedRoads: beforeR - doc.roads.length, removedItems: beforeI - doc.items.length };
    if (result.removedRoads || result.removedItems) toast('info', t().statMcpAction(client, t().mcpOps.removed));
    return result;
  },

  track_edit_road(args, client) {
    const what = oneOf(args.action, ['merge', 'merge_last', 'unmerge', 'cut', 'cut_lengthwise', 'straighten', 'to_edge', 'sharp', 'round', 'delete_points', 'move'], 'action');
    const psel = (Array.isArray(args.points) ? args.points : []).map((p, n) => {
      const r = byId(toNum(p?.road)), i = toNum(p?.i), k = { left: 'l', right: 'r', middle: 'c' }[p?.side ?? 'middle'];
      if (!r || !r.pts[i] || !k) throw new Error(`points[${n}]: no such place. Give { road: id, i: point index from 0, side: middle/left/right }`);
      return { r: r.id, i, k };
    });
    if (!psel.length) throw new Error('points must name at least one point');
    if (act) throw new Error('The user is dragging something right now, try again in a moment');
    const S = OPS.S, was = last, ids = new Set(doc.roads.map((r) => r.id));
    if (tool !== 'sel') setTool('sel');
    sel = { r: byId(psel[0].r) }; S.ed = psel[0].r; S.psel = psel; S.one = null; OPS.refreshWelds();
    $('stat').textContent = '';
    try {
      if (what === 'move') {
        const d = ['dx', 'dy', 'dz'].map((k) => toNum(args[k]) ?? 0), ms_ = OPS.grab(psel, O.soft, O.esoft, false);
        OPS.moveBy(ms_, ...d);
        OPS.settle(ms_.map((m) => m.r)); RTL.allBridges(); commit();
      } else if (what === 'merge' || what === 'merge_last') OPS.merge(what === 'merge_last');
      else if (what === 'unmerge') OPS.unmerge();
      else if (what === 'cut') OPS.cutRoad();
      else if (what === 'cut_lengthwise') XTR.lineCut();
      else if (what === 'straighten') XTR.straightSel();
      else if (what === 'to_edge') { if (!XTR.mergeEdge()) tell('opNoEdge'); }
      else if (what === 'sharp') RTL.sharp();
      else if (what === 'round') { if (toNum(args.radius) !== null) O.rr = clamp(toNum(args.radius), 3, 200); RTL.roundSel(true); }
      else OPS.delPts();
    } finally { S.ed = 0; S.psel = []; S.one = null; options(); panel(); draw(); }
    const changed = last !== was, message = $('stat').textContent;
    if (changed) toast('info', t().statMcpAction(client, t().mcpOps.editRoad));
    return { ok: changed, changed, message, newRoads: doc.roads.filter((r) => !ids.has(r.id)).map((r) => ({ id: r.id, name: r.name, points: r.pts.length })), roads: psel.map((p) => p.r).filter((id, i, a) => a.indexOf(id) === i && byId(id)).map((id) => ({ id, points: byId(id).pts.length })) };
  },

  track_arrange_objects(args, client) {
    const what = oneOf(args.action, ['duplicate', 'move', 'group', 'ungroup', 'parent', 'unparent', 'lock', 'unlock', 'hide', 'show', 'ground_on', 'ground_off'], 'action');
    const l = [...idSet(args.ids)].map(anyObj).filter(Boolean);
    if (!l.length) throw new Error('ids must name existing roads or objects. Read ids with track_get_doc.');
    if (act) throw new Error('The user is dragging something right now, try again in a moment');
    const dx = toNum(args.dx) ?? 0, dy = toNum(args.dy) ?? 0, dz = toNum(args.dz) ?? 0;
    if (OPS.S.ed) editMode(false);
    clearPointSel(); KID = null;
    let ids = l.map((s) => objOf(s).id);
    if (what === 'duplicate' || what === 'move') {
      let set = l;
      if (what === 'duplicate') { const copies = cloneObjs(withKids(l)); addObjs(copies, l.length); set = copies.slice(0, l.length); ids = set.map((s) => objOf(s).id); }
      else setSelection(l.map(keyOf), l.at(-1));
      KID = null;
      const h = MOV.begin(set); MOV.apply(h, { dx, dy, dz, deg: toNum(args.rotate) ?? 0 }); MOV.end(h);
    } else if (what === 'parent') {
      const p = anyObj(toNum(args.parent_id)); if (!p) throw new Error('parent_id must be the ID of an existing object');
      setParent(l, p);
    } else if (what === 'unparent') clearParent(l);
    else if (what === 'group') { if (l.length < 2) throw new Error('A group needs at least two objects'); const g = newGroup(args.name ? String(args.name) : ''); for (const s of l) objOf(s).grp = g; commit(); }
    else if (what === 'ungroup') { for (const s of l) delete objOf(s).grp; commit(); }
    else if (what === 'lock' || what === 'unlock') lockObjs(l, what === 'lock');
    else if (what === 'hide' || what === 'show') showObjs(l, what === 'show');
    else { for (const s of l.filter(canGround)) { const o = objOf(s), on = what === 'ground_on'; if (s.r) { if (on) delete o.air; else o.air = true; } else if (on) o.gnd = true; else delete o.gnd; } commit(); }
    panel(); draw();
    toast('info', t().statMcpAction(client, t().mcpOps.updated(l.length)));
    return { ok: true, action: what, ids };
  },

  track_history(args, client) {
    const action = oneOf(args.action || 'undo', ['undo', 'redo'], 'action');
    const steps = clamp(Math.round(toNum(args.steps) ?? 1), 1, 60);
    let done = 0;
    while (done < steps && (action === 'undo' ? hist.length : fut.length)) { action === 'undo' ? undo() : redo(); done++; }
    if (done) toast('info', t().statMcpAction(client, action === 'undo' ? t().menuUndo : t().menuRedo));
    return { ok: true, action, steps: done, undoSteps: hist.length, redoSteps: fut.length, name: doc.name, roads: doc.roads.length, items: doc.items.length };
  },

  track_set_view(args) {
    // Check everything first, so a bad argument never leaves a half-applied view.
    if (args.mode !== undefined) oneOf(args.mode, ['2d', '3d'], 'mode');
    if (args.weather !== undefined) oneOf(args.weather, ['clear', 'rain', 'snow', 'lightning', 'storm'], 'weather');
    if (args.mood !== undefined) oneOf(args.mood, Object.keys(WORLD_MOOD), 'mood');
    if (args.biome !== undefined) oneOf(args.biome, Object.keys(BIOME_PALETTE), 'biome');
    if (args.gizmo !== undefined) oneOf(args.gizmo, ['all', 'move', 'rotate', 'scale'], 'gizmo');
    const size = args.map_size === undefined ? null : cleanSize(args.map_size);
    if (args.map_size !== undefined && !size) throw new Error('map_size must be { w, h } in meters');
    const itSel = args.select_id != null ? itemById(args.select_id) : null;
    if (args.select_id != null && !itSel) throw new Error(`No object with id ${args.select_id}`);
    const camIt = args.camera_id != null ? itemById(args.camera_id) : null;
    if (args.camera_id != null && camIt?.t !== 'cam_pin') throw new Error(`No cam_pin with id ${args.camera_id}`);

    if (args.mode) set3(args.mode === '3d', true);
    if (args.fit) fit();
    const n = { x: toNum(args.x), y: toNum(args.y), zoom: toNum(args.zoom), yaw: toNum(args.yaw_deg), pitch: toNum(args.pitch_deg) };
    if (Object.values(n).some((v) => v !== null)) { stopNav(true); if (activeCamId != null) exitCameraView(false); ortho = 0; orthoAuto = false; syncViewButtons(); }
    if (D3 && (n.x !== null || n.y !== null)) tz = contentZ();
    if (n.x !== null) view.x = n.x;
    if (n.y !== null) view.y = n.y;
    if (n.zoom !== null) view.k = clamp(n.zoom, 0.08, 12);
    if (n.yaw !== null) yaw = (n.yaw * Math.PI) / 180;
    if (n.pitch !== null) pit = clamp((n.pitch * Math.PI) / 180, 0.08, 1.54);
    if (args.weather) doc.weather = args.weather;
    if (args.mood) doc.mood = args.mood;
    if (args.biome) { doc.biome = args.biome; landOld = true; }
    if (size) setMapSize(size.w, size.h);
    if (args.weather || args.mood || args.biome || size) { commit(); ensureVfxLoop(); }
    if (args.gizmo) GIZMO.mode = args.gizmo;
    if (itSel) { sel = { it: itSel }; setTool('sel'); } else if (args.gizmo) refreshTools();
    if (args.exit_camera) exitCameraView(false);
    if (camIt) jumpToCamera(camIt, true);
    draw();
    return { ok: true, mode: D3 ? '3d' : '2d', mood: doc.mood || 'day', biome: doc.biome || 'temperate', weather: doc.weather || 'clear', gizmo: GIZMO.mode, selectedId: sel?.it?.id ?? null, activeCameraId: activeCamId, view };
  },

  track_get_ai_brief(args) {
    const md = buildCurrentBlueprintMd();
    const cams = doc.items.filter((i) => i.t === 'cam_pin').map((c, idx_) => ({ id: c.id, index: idx_ + 1, title: c.title || `Camera ${idx_ + 1}`, x: c.x, y: c.y, h: c.h || 18, rot: c.rot || 0, pitch: c.pitch ?? 28, aiPrompt: c.aiPrompt || '' }));
    const zones = doc.items.filter((i) => i.t === 'zone').map((z) => ({ id: z.id, title: z.title || `Zone ${z.id}`, x: z.x, y: z.y, size: z.size, shape: z.shape || 'circle', aiPrompt: z.aiPrompt || '', refImage: z.refImage || '' }));
    const refs = doc.items.filter((i) => i.refImage).map((i) => ({ id: i.id, t: i.t, title: i.title || tname(i.t), refImage: i.refImage, aiPrompt: i.aiPrompt || '' }));
    const out = {
      name: doc.name, mode: doc.mode, mood: doc.mood || 'day', biome: doc.biome || 'temperate', weather: doc.weather || 'clear',
      blueprintMd: md, cameras: cams, zones, referenceImages: refs,
    };
    if (args.include_obj) out.greyboxObj = buildCurrentGreyboxObj();
    return out;
  },

  track_screenshot(args) {
    const clean = !!args.clean;
    const camIt = args.camera_id != null ? itemById(args.camera_id) : null;
    if (args.camera_id != null && camIt?.t !== 'cam_pin') throw new Error(`No cam_pin with id ${args.camera_id}`);
    const back = soloFrame(), saved = camIt ? { D3, pose: getPose(), activeCamId, pilotCam } : null;
    let shot, mode;
    try {
      if (camIt) jumpToCamera(camIt, true);
      shot = captureCanvas(clean);
      mode = D3 ? '3d' : '2d';
    } finally {
      if (saved) {
        activeCamId = saved.activeCamId; pilotCam = saved.pilotCam; meshOld = true;
        set3(saved.D3, true); setPose(saved.pose); syncViewButtons();
        renderCamViewfinder(); buildCamStrip();
      }
      back();
      draw(1);
    }
    return { pngBase64: shot.toDataURL('image/png'), width: shot.width, height: shot.height, viewMode: mode, name: doc.name, mode: doc.mode, cameraId: camIt?.id ?? null };
  },
};

async function handleMcpRequest(payload) {
  const { id, op, args, client = 'AI' } = payload || {};
  try {
    if (!Object.hasOwn(MCP_OPS, op)) throw new Error(`Unsupported MCP op: ${op}`);
    if (!doc) throw new Error('ThreadCreator is still starting, retry in a second.');
    const result = MCP_OPS[op](args || {}, client);
    await invoke('mcp_reply', { id, ok: true, result, error: null });
  } catch (err) {
    await invoke('mcp_reply', { id, ok: false, result: null, error: String(err?.message || err) }).catch(() => {});
  }
}

/* ---- Menu bar ---- */
const MENUS = ['file', 'edit', 'add', 'view', 'window', 'settings', 'help'];
let openMenu = null;

function togglePanel(side, show) {
  const hidden = $('workspace').classList.toggle(side + '-hidden', show === undefined ? undefined : !show);
  $('btoggle-' + side).setAttribute('aria-expanded', String(!hidden));
  persistPrefs();
  window.setTimeout(size, 230);
}
const panelShown = (side) => !$('workspace').classList.contains(side + '-hidden');

let panelsBeforeTab = null;
function toggleAllPanels() {
  const shown = ['left', 'right', 'prof'].filter(panelShown);
  if (shown.length) { panelsBeforeTab = shown; for (const s of shown) togglePanel(s, false); }
  else for (const s of panelsBeforeTab || ['left', 'right', 'prof']) togglePanel(s, true);
}

/** Both side panels get wider and narrower by their edge. The tool panel goes from one column of icons to two, then to icons with names. */
const SIDE_W = { left: [118, 176, 300], right: [250, 303, 640] };
const setSideW = (side, px) => $('workspace').style.setProperty(`--${side}-w`, Math.round(clamp(px, SIDE_W[side][0], Math.min(SIDE_W[side][2], window.innerWidth * 0.45))) + 'px');
function wireSideResizers() {
  for (const side of ['left', 'right']) {
    const edge = $(side + '-edge'), rail = $(side + '-rail'), KEY = `threadeditor_${side}_w`, ws = $('workspace');
    const keep = (v) => { try { v == null ? localStorage.removeItem(KEY) : localStorage.setItem(KEY, String(v)); } catch {} };
    try { const v = +localStorage.getItem(KEY); if (v) setSideW(side, v); } catch {}
    edge.onpointerdown = (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      closeBasicFlyout();
      edge.setPointerCapture(e.pointerId);
      const x0 = e.clientX, w0 = rail.offsetWidth;
      ws.classList.add('side-resizing'); edge.classList.add('dragging');
      edge.onpointermove = (m) => {
        const w = w0 + (side === 'left' ? m.clientX - x0 : x0 - m.clientX);
        if (side === 'left') { const c = w < 62 ? 1 : w < 104 ? 2 : 3; if (c !== psCols) setRailColumns(c); }
        setSideW(side, w);
        scheduleSize();
      };
      edge.onpointerup = edge.onpointercancel = () => {
        edge.onpointermove = edge.onpointerup = edge.onpointercancel = null;
        ws.classList.remove('side-resizing'); edge.classList.remove('dragging');
        if (side === 'right' || psCols === 3) keep(rail.offsetWidth);
        scheduleSize();
      };
    };
    edge.ondblclick = () => { ws.style.removeProperty(`--${side}-w`); keep(null); if (side === 'left') setRailColumns(1); window.setTimeout(size, 200); };
  }
}
function setRailColumns(n) {
  psCols = n;
  try { globalThis.localStorage?.setItem('threadtrack_ps_cols', String(psCols)); } catch {}
  buildLeftSidebar();
}
function toggleRailColumns() {
  psCols = psCols > 1 ? 1 : 2;
  try { globalThis.localStorage?.setItem('threadtrack_ps_cols', String(psCols)); } catch {}
  closeBasicFlyout();
  buildLeftSidebar();
  window.setTimeout(size, 200);
}

let clip = null;
/** Copies what is chosen, with the names of its groups. */
function copySelected() {
  const n = chosen().length, l = withKids(chosen());
  if (!n) return false;
  clip = { n, objs: JSON.parse(JSON.stringify(l.map((s) => (s.r ? s : { it: { ...s.it, ...(s.it.r && !l.some((q) => q.r?.id === s.it.r) ? { x: pos(s.it).x, y: pos(s.it).y, r: undefined, s: undefined, side: undefined } : {}) } })))), names: new Map((doc.groups || []).map((g) => [g.id, g.name])) };
  return true;
}
function pasteClip() {
  if (!clip) return;
  const copies = cloneObjs(clip.objs, clip.names), one_ = copies.length === 1 && copies[0].it;
  addObjs(copies, clip.n);
  if (one_) { if (mouse) moveItemTo(one_, mouse.x, mouse.y); else moveItemTo(one_, one_.x + 16, one_.y - 16); }
  else { const top = copies.slice(0, clip.n), c = MOV.center(top); shiftObjs(top, mouse ? mouse.x - c[0] : 16, mouse ? mouse.y - c[1] : -16); }
  if (tool !== 'sel') { tool = 'sel'; refreshTools(); }
  commit();
}
/** Pasted right under the chosen object. */
function pasteAsChild() {
  const s = !multi() && keyOf(sel) ? sel : null;
  if (!clip) return;
  if (!s) { tell('opOneParent'); return; }
  const p = objOf(s), had = new Set(allObjs().map(objOf));
  pasteClip();
  for (const q of chosen()) if (!had.has(objOf(q))) { objOf(q).par = p.id; delete objOf(q).grp; }
  outlinerShut.delete(p.id);
  commit(); panel(); draw();
}
function deselect() {
  clearPointSel();
  sel = null;
  panel();
  draw();
}

function menuItems(id) {
  const L = t(), it = !!keyOf(sel);
  if (id === 'file') return [
    { label: L.menuNew, key: keyT('file.new'), run: () => openNewModal() },
    { label: L.menuPresets, run: openPresetsModal },
    { label: L.menuOpen, key: keyT('file.open'), run: openTrack },
    { label: L.menuRecent, off: !recentFiles.length, sub: [
      ...recentFiles.map((p) => ({ label: p.split(/[\\/]/).pop() || p, note: p, run: () => openTrackByPath(p) })),
      '-',
      { label: L.recentClear, run: async () => { try { recentFiles = await invoke('clear_recent_files'); } catch { recentFiles = []; } persistPrefs(); } },
    ] },
    '-',
    { label: L.btnSave, key: keyT('file.save'), run: () => saveTrack(false) },
    { label: L.menuSaveAs, key: keyT('file.saveAs'), run: () => saveTrack(true) },
    { label: L.tabClose, key: keyT('file.close'), run: () => PROJ.close() },
    '-',
    { label: L.menuExportPng, run: exportPng },
    { label: L.menuExportAi, run: openAiPackModal },
    ...(currentWin() ? ['-', { label: L.menuExit, key: 'Alt+F4', run: () => currentWin().close().catch(() => {}) }] : []),
  ];
  if (id === 'edit') return [
    { label: L.menuUndo, key: keyT('edit.undo'), off: !hist.length, run: undo },
    { label: L.menuRedo, key: keyT('edit.redo'), off: !fut.length, run: redo },
    '-',
    { label: L.menuCut, key: keyT('edit.cut'), off: !it, run: () => { if (copySelected()) remove(); } },
    { label: L.menuCopy, key: keyT('edit.copy'), off: !it, run: copySelected },
    { label: L.menuPaste, key: keyT('edit.paste'), off: !clip, run: pasteClip },
    { label: L.inspDuplicate, key: keyT('edit.dup'), off: !it, run: duplicateSelected },
    { label: L.inspDelete, key: keyT('edit.del'), off: !sel, run: remove },
    '-',
    { label: L.grpMake, key: keyT('edit.group'), off: !multi() || !!wholeGroup(), run: groupChosen },
    { label: L.grpBreak, key: keyT('edit.ungroup'), off: !chosen().some((s) => objOf(s).grp), run: ungroupChosen },
    '-',
    { label: L.parMenu, key: keyT('edit.parent'), off: !it, run: parentChosen },
    { label: L.parFree, key: keyT('edit.unparent'), off: !chosen().some((s) => objOf(s).par), run: () => clearParent(chosen()) },
    { label: L.treeMenu, sub: [
      { label: L.menuRename, key: keyT('edit.rename'), off: !it, run: renameChosen },
      { label: L.treeChild, key: keyT('edit.child'), off: !it || !!multi(), run: emptyChild },
      { label: L.treePaste, key: keyT('edit.pasteChild'), off: !clip || !it || !!multi(), run: pasteAsChild },
      { label: L.treeDefault, note: doc.dpar ? nameOf(objOf(anyObj(doc.dpar)) || {}) : '', key: keyT('edit.dpar'), on: !!doc.dpar && (!it || objOf(sel).id === doc.dpar), off: !doc.dpar && (!it || !!multi()), run: defaultParent },
      '-',
      { label: L.treeFirst, key: keyT('edit.first'), off: !it, run: () => placeAtEnd(true) },
      { label: L.treeLast, key: keyT('edit.last'), off: !it, run: () => placeAtEnd(false) },
      { label: L.treeSort, key: keyT('edit.sort'), off: !doc.roads.length && !doc.items.length, run: sortIntoGroups },
    ] },
    { label: L.ptsMenu, off: !activePointSels().length, sub: [
      { label: L.keyNames.pts_straight, key: keyT('points.straight'), off: !XTR.pair(), run: () => roadWork('straight') },
      { label: L.keyNames.pts_line, key: keyT('points.line'), off: OPS.S.psel.filter((q) => q.k === 'c').length < 2, run: () => roadWork('line') },
      { label: L.keyNames.pts_edge, off: !OPS.S.psel.some(OPS.isEnd), run: () => roadWork('edge') },
    ] },
    '-',
    { label: L.hideSel, key: keyT('edit.hide'), off: !it, run: () => toggleShown(chosen()) },
    { label: L.showAll, key: keyT('edit.showAll'), off: !allObjs().some((s) => objOf(s).hide), run: () => showObjs(allObjs(), true) },
    { label: L.lockSel, key: keyT('edit.lock'), on: it && chosen().every((s) => objOf(s).lock), off: !it, run: toggleLock },
    { label: L.unlockAll, key: keyT('edit.unlockAll'), off: !allObjs().some((s) => objOf(s).lock), run: () => lockObjs(allObjs(), false) },
    '-',
    { label: L.gndMenu, key: keyT('edit.ground'), on: chosen().some(canGround) && chosen().filter(canGround).every((s) => !groundStays(objOf(s))), off: !chosen().some(canGround), run: toggleGround },
    { label: L.handlesMenu, sub: Object.keys(L.handlesAt).map((k) => ({ label: L.handlesAt[k], on: GIZMO.at === k, run: () => setHandles(k) })) },
    '-',
    { label: L.menuSelectAll, key: keyT('edit.all'), off: !doc.roads.length && !doc.items.length, run: selectAll },
    { label: L.menuDeselect, key: 'Esc', off: !sel, run: deselect },
  ];
  if (id === 'add') return [
    { label: L.menuFindTool, key: keyT('add.menu'), run: () => toggleSearchPop() },
    '-',
    ...PS_SLOTS.filter((s) => s.items.length > 1).map((s) => ({ label: L.groups[s.id], icon: toolIconHtml(s.items[0]), sub: s.items.map(toolMenuItem) })),
  ];
  if (id === 'view') return [
    { label: L.menu3d, key: keyT('view.3d'), on: D3, run: () => set3(!D3) },
    { label: L.menuFit, key: keyT('view.fit'), run: fitView },
    { label: L.menuFocus, key: keyT('view.focus'), off: !sel, run: focusSelection },
    { label: L.zoomInTip, key: keyT('view.in'), run: () => zoomAt(1.35) },
    { label: L.zoomOutTip, key: keyT('view.out'), run: () => zoomAt(1 / 1.35) },
    '-',
    { label: L.menuQuad, key: keyT('view.quad'), on: QV.on, run: () => setQuad(!QV.on) },
    { label: L.menuTop, key: keyT('view.top'), off: !D3, run: () => snapTriadView('+z') },
    { label: L.menuFront, key: keyT('view.front'), off: !D3, run: () => snapTriadView('-y') },
    { label: L.menuSide, key: keyT('view.right'), off: !D3, run: () => snapTriadView('+x') },
    { label: L.menuBack, key: keyT('view.back'), off: !D3, run: () => snapTriadView('+y') },
    { label: L.menuLeft, key: keyT('view.left'), off: !D3, run: () => snapTriadView('-x') },
    { label: L.menuIsom, off: !D3, run: () => snapTriadView('isom') },
    { label: L.menuPersp, off: !D3, run: () => perspView() },
    { label: L.menuOrtho, key: keyT('view.ortho'), on: D3 && ortho > 0.5, off: !D3, run: toggleOrtho },
    '-',
    { label: L.menuCamView, key: keyT('cam.view'), on: activeCamId != null, off: !getCameras().length, run: toggleCameraView },
    { label: L.menuAddCam, key: keyT('cam.add'), off: !D3, run: saveCurrentViewAsCamera },
    { label: L.menuLens, on: !LENS.off, run: () => { LENS.off = !LENS.off; draw(1); } },
    { label: L.displayHeading, sub: OVERLAYS.map(([k, s]) => ({ label: L[s], on: !!O[k], run: () => setOverlay(k, !O[k]) })) },
  ];
  if (id === 'window') return [
    { label: L.menuToolsPanel, on: panelShown('left'), run: () => togglePanel('left') },
    { label: L.menuDockPanel, on: panelShown('right'), run: () => togglePanel('right') },
    { label: L.menuProfPanel, on: panelShown('prof'), run: () => togglePanel('prof') },
    { label: L.menuAllPanels, key: keyT('edit.points'), run: toggleAllPanels },
    '-',
    { label: L.menuTwoCols, on: psCols === 2, run: toggleRailColumns },
    ...(PROJ.count() > 1 ? ['-', ...PROJ.names().map((q) => ({ label: q.name || L.defaultTrackName, on: q.active, run: () => PROJ.go(q.id) }))] : []),
  ];
  if (id === 'settings') return [
    { label: L.setLanguage, sub: [
      { label: 'ქართული', on: currentLang === 'ka', run: () => applyLanguage('ka', true) },
      { label: 'English', on: currentLang === 'en', run: () => applyLanguage('en', true) },
    ] },
    { label: L.setTabs.keys + '…', run: () => SETT.open('keys') },
    { label: L.setTabs.mcp + '…', run: openMcpModal },
    '-',
    { label: L.menuSettings, key: keyT('win.settings'), run: () => SETT.open() },
  ];
  return [
    { label: L.menuHowItWorks, key: keyT('win.help'), run: openHelp },
  ];
}

function buildMenubar() {
  const L = t();
  $('menubar').innerHTML = MENUS.map((id) => `<button type="button" role="menuitem" class="mb-item" data-menu="${id}" aria-haspopup="menu" aria-expanded="false" data-no-tip>${esc(L.menus[id])}</button>`).join('');
  for (const b of $('menubar').querySelectorAll('[data-menu]')) {
    b.onclick = () => (openMenu === b.dataset.menu ? closeMenus() : showMenu(b.dataset.menu));
    b.onpointerenter = () => { if (MENUS.includes(openMenu) && openMenu !== b.dataset.menu) showMenu(b.dataset.menu); };
  }
}

function closeMenus() {
  clearTimeout(hoverTimer);
  openMenu = null;
  $('app-menu').hidden = $('app-submenu').hidden = true;
  for (const b of $('menubar').children) b.setAttribute('aria-expanded', 'false');
}

function fillMenu(el, items) {
  el.innerHTML = items.map((m, i) => m === '-' ? '<hr>' :
    `<button type="button" class="menu-item" role="${m.on === undefined ? 'menuitem' : 'menuitemcheckbox'}"${m.on === undefined ? '' : ` aria-checked="${m.on}"`} data-mi="${i}" data-no-tip${m.off ? ' disabled' : ''}${m.sub ? ' aria-haspopup="menu"' : ''}>` +
    `<span class="menu-ico">${m.on ? '✓' : m.icon || ''}</span><span class="menu-main">${esc(m.label)}${m.note ? `<span class="menu-sub">${esc(m.note)}</span>` : ''}</span>` +
    `${m.key ? `<kbd>${esc(m.key)}</kbd>` : ''}${m.sub ? '<span class="menu-arr" aria-hidden="true">▸</span>' : ''}</button>`).join('');
  for (const b of el.querySelectorAll('[data-mi]')) {
    const m = items[+b.dataset.mi];
    b.onclick = () => { if (m.sub) openSubmenu(b, m.sub, true); else { closeMenus(); closeBasicFlyout(); cv.focus(); m.run(); } };
    if (el.id === 'app-menu') b.onpointerenter = () => hoverSoon(() => { if (m.sub) openSubmenu(b, m.sub); else $('app-submenu').hidden = true; });
  }
  el.hidden = false;
}

function placeMenu(el, left, top) {
  el.style.left = Math.round(Math.max(6, Math.min(left, window.innerWidth - el.offsetWidth - 6))) + 'px';
  el.style.top = Math.round(Math.max(6, Math.min(top, window.innerHeight - el.offsetHeight - 6))) + 'px';
}

function showMenu(id, focusFirst = false) {
  closeMenus();
  closeBasicFlyout();
  hideTip();
  openMenu = id;
  const btn = $('menubar').querySelector(`[data-menu="${id}"]`), r = btn.getBoundingClientRect();
  btn.setAttribute('aria-expanded', 'true');
  fillMenu($('app-menu'), menuItems(id));
  placeMenu($('app-menu'), r.left, r.bottom + 2);
  if (focusFirst) $('app-menu').querySelector('.menu-item:not(:disabled)')?.focus();
}

let submenuFrom = null;
function openSubmenu(btn, items, focusFirst = false) {
  const el = $('app-submenu'), r = btn.getBoundingClientRect();
  submenuFrom = btn;
  fillMenu(el, items);
  placeMenu(el, r.right + el.offsetWidth + 8 > window.innerWidth ? r.left - el.offsetWidth - 2 : r.right + 2, r.top - 5);
  if (focusFirst) el.querySelector('.menu-item:not(:disabled)')?.focus();
}

function menuKeys(e) {
  const el = e.currentTarget, isSub = el.id === 'app-submenu';
  const rows = [...el.querySelectorAll('.menu-item:not(:disabled)')], i = rows.indexOf(document.activeElement);
  const step = (d) => { if (MENUS.includes(openMenu)) showMenu(MENUS[mod(MENUS.indexOf(openMenu) + d, MENUS.length)], true); };
  if (!openMenu && e.key === 'ArrowLeft') { el.hidden = true; $('tool-filter').focus(); e.preventDefault(); e.stopPropagation(); return; }
  if (e.key === 'ArrowDown') rows[mod(i + 1, rows.length)]?.focus();
  else if (e.key === 'ArrowUp') rows[mod(i < 0 ? -1 : i - 1, rows.length)]?.focus();
  else if (e.key === 'ArrowRight') { if (rows[i]?.getAttribute('aria-haspopup')) rows[i].click(); else step(1); }
  else if (e.key === 'ArrowLeft') { if (isSub) { el.hidden = true; submenuFrom?.focus(); } else step(-1); }
  else if (e.key === 'Escape') { closeMenus(); closeBasicFlyout(); cv.focus(); }
  else if (e.key !== 'Enter' && e.key !== ' ' && e.key !== 'Tab') return;
  if (e.key !== 'Enter' && e.key !== ' ') e.preventDefault();
  e.stopPropagation();
}
$('app-menu').addEventListener('keydown', menuKeys);
$('app-submenu').addEventListener('keydown', menuKeys);
$('app-submenu').addEventListener('pointerenter', () => clearTimeout(hoverTimer));
$('tool-filter').addEventListener('keydown', addMenuKeys);
$('menubar').addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown' && e.target.dataset.menu) { e.preventDefault(); e.stopPropagation(); showMenu(e.target.dataset.menu, true); }
});

document.addEventListener('pointerdown', (e) => {
  if (!e.target.closest?.('#menubar, .menu, #ps-search-pop')) closeMenus();
  const inPop = POPOVERS.some((id) => !$(id).hidden && $(id).contains(e.target));
  if (!inPop && !e.target.closest?.('.menu, #left-rail, .te-select, .te-color-btn, #ps-sym-btn, #ps-env-btn')) closeBasicFlyout();
});
$('right').addEventListener('scroll', closeBasicFlyout, { passive: true });
$('opts').addEventListener('scroll', closeBasicFlyout, { passive: true });
$('opts').addEventListener('wheel', (e) => { $('opts').scrollLeft += e.deltaY || e.deltaX; }, { passive: true });

/* ---- Map size & the New map dialog ---- */
const MAP_SIZES = [['s', 200], ['m', 400], ['l', 800], ['xl', 1600]];
const newForm = { mode: 'arena', w: 400, h: 400, biome: 'temperate', mood: 'day', weather: 'clear', sized: false };

/** The playable area, centred on the origin, or null for maps that never got a size. */
const mapBox = () => (doc?.size ? [-doc.size.w / 2, -doc.size.h / 2, doc.size.w / 2, doc.size.h / 2] : null);
const sizeText = (s) => `${s.w} × ${s.h} ${t().unitM}`;

function outsideMap() {
  const b = mapBox();
  if (!b) return [];
  const out = (x0, y0, x1, y1) => x0 < b[0] - 0.5 || y0 < b[1] - 0.5 || x1 > b[2] + 0.5 || y1 > b[3] + 0.5;
  return [
    ...doc.roads.filter((r) => out(...geo(r).box)),
    ...doc.items.filter((i) => { const p = pos(i); return out(p.x, p.y, p.x, p.y); }),
  ];
}

function setMapSize(w, h) {
  doc.size = cleanSize({ w, h });
  landOld = true;
}

/** Gives an older map the smallest tidy size that still holds everything on it. */
function sizeFromContent() {
  const b = bounds(), span = (a, z) => Math.ceil((2 * Math.max(Math.abs(a), Math.abs(z)) + 20) / 20) * 20;
  setMapSize(span(b[0], b[2]), span(b[1], b[3]));
  commit();
  fit();
}

function openNewModal(mode = doc?.mode || 'arena') {
  closeMenus();
  closeBasicFlyout();
  hideTip();
  newForm.mode = mode;
  if (!newForm.sized) newForm.w = newForm.h = mode === 'racing' ? 800 : 400;
  renderNewModal();
  $('new-modal').hidden = false;
  $('new-name').focus();
}
const closeNewModal = () => { $('new-modal').hidden = true; cv.focus(); };

function renderNewModal() {
  const L = t(), F = newForm, name = $('new-name')?.value || '';
  const pick = (k, label, names) => `<label class="new-field"><span>${esc(label)}</span><select data-newenv="${k}">${Object.keys(names).map((v) => `<option value="${v}"${F[k] === v ? ' selected' : ''}>${esc(names[v])}</option>`).join('')}</select></label>`;
  $('new-title').textContent = L.newTitle;
  $('new-x').title = L.winClose;
  $('new-presets').textContent = L.newFromPreset;
  $('new-cancel').textContent = L.btnCancel;
  $('new-create').textContent = L.newCreate;
  $('new-body').innerHTML =
    `<label class="field-label" for="new-name">${esc(L.newName)}</label>` +
    `<input class="field-input" type="text" id="new-name" spellcheck="false" maxlength="80" placeholder="${esc(L.defaultTrackName)}" value="${esc(name)}">` +
    `<h3>${esc(L.newType)}</h3><div class="new-types" role="radiogroup" aria-label="${esc(L.newType)}">` +
    [['arena', L.modeArena, L.newArenaDesc], ['racing', L.modeRacing, L.newRacingDesc], ['hybrid', L.modeHybrid, L.newHybridDesc]]
      .map(([m, n, d]) => `<button type="button" role="radio" class="new-card" data-newmode="${m}" data-no-tip><b>${esc(n)}</b><small>${esc(d)}</small></button>`).join('') + `</div>` +
    `<h3>${esc(L.newSize)}</h3><div class="new-sizes" role="radiogroup" aria-label="${esc(L.newSize)}">` +
    MAP_SIZES.map(([k, s], i) => `<button type="button" role="radio" class="new-card size" data-newsize="${s}" data-no-tip><span class="size-ico"><i style="width:${[10, 16, 23, 32][i]}px"></i></span><b>${esc(L.newSizes[k])}</b><small>${esc(sizeText({ w: s, h: s }))}</small></button>`).join('') + `</div>` +
    `<div class="new-dims"><label class="new-field"><span>${esc(L.sizeW)}</span><input type="number" id="new-w" min="${MAP_MIN}" max="${MAP_MAX}" step="10"></label><span class="new-by">×</span>` +
    `<label class="new-field"><span>${esc(L.sizeH)}</span><input type="number" id="new-h" min="${MAP_MIN}" max="${MAP_MAX}" step="10"></label></div>` +
    `<h3>${esc(L.envHeading)}</h3><div class="new-env">` + pick('biome', L.optBiome, L.biomes) + pick('mood', L.optMood, L.moods) + pick('weather', L.optWeather, L.weathers) + `</div>`;

  for (const b of $('new-body').querySelectorAll('[data-newmode]')) b.onclick = () => { F.mode = b.dataset.newmode; if (!F.sized) F.w = F.h = F.mode === 'racing' ? 800 : 400; syncNewModal(true); };
  for (const b of $('new-body').querySelectorAll('[data-newsize]')) b.onclick = () => { F.w = F.h = +b.dataset.newsize; F.sized = true; syncNewModal(true); };
  for (const s of $('new-body').querySelectorAll('[data-newenv]')) s.onchange = () => { F[s.dataset.newenv] = s.value; };
  for (const [id, k] of [['new-w', 'w'], ['new-h', 'h']]) {
    $(id).oninput = (e) => { const v = toNum(e.target.value); if (v === null) return; F[k] = Math.round(clamp(v, MAP_MIN, MAP_MAX)); F.sized = true; syncNewModal(false); };
    $(id).onchange = () => syncNewModal(true);
  }
  enhanceThemeControls($('new-body'));
  syncNewModal(true);
}

function syncNewModal(fields) {
  const F = newForm;
  const mark = (sel_, on) => { for (const b of $('new-body').querySelectorAll(sel_)) { const v = on(b); b.classList.toggle('on', v); b.setAttribute('aria-checked', String(v)); } };
  mark('[data-newmode]', (b) => b.dataset.newmode === F.mode);
  mark('[data-newsize]', (b) => F.w === +b.dataset.newsize && F.h === F.w);
  if (fields) { $('new-w').value = F.w; $('new-h').value = F.h; }
}

function createNewMap() {
  const F = newForm, name = $('new-name').value.trim() || t().defaultTrackName;
  $('new-name').value = '';
  $('new-modal').hidden = true;
  if (F.weather !== 'clear') O.vfx = true;
  PROJ.open({ ...blank(F.mode), name, size: cleanSize(F), biome: F.biome, mood: F.mood, weather: F.weather }, { always: true });
  setTool(F.mode === 'arena' ? 'arena' : 'pen');
  persistPrefs();
  toast('ok', t().newCreated(doc.name, sizeText(doc.size)));
  cv.focus();
}

/** 2D: dims everything outside the map and outlines it. */
function paintMapEdge(c) {
  const b = mapBox();
  if (!b) return;
  const x = sx(b[0]), y = sy(b[3]), w = sx(b[2]) - x, h = sy(b[1]) - y;
  c.save();
  c.beginPath(); c.rect(0, 0, VW, VH); c.rect(x, y, w, h);
  c.fillStyle = 'rgba(5, 6, 8, 0.55)'; c.fill('evenodd');
  c.strokeStyle = 'rgba(241, 242, 244, 0.5)'; c.lineWidth = 1.5; c.strokeRect(x, y, w, h);
  c.restore();
  if (y > 22) text(c, sizeText(doc.size), x + w / 2, y - 13, { c: '#b9bbc2', z: 11 });
}

/** 3D: the same outline laid on the terrain, with a post on every corner. */
/* ---- Native file operations ---- */
const fname = () => (doc.name.replace(/[\\/:*?"<>|]/g, ' ').trim() || 'track');
const swap = (d, markClean = false) => { hist.push(last); fut = []; load(d, 1, markClean); fit(); };

/** A file that is already open in a tab is only brought forward, with whatever was changed in it. */
function openedFile(res) {
  if (!PROJ.open(res.doc_json, { file: res.path, clean: true })) invoke('autosave_track', { docJson: last }).catch(() => {});
}

/* Several projects at once: ui/tabs.js keeps the list, here is what one of them consists of. */
const grabLook = () => ({ quad: QV.on, act: QV.act, sel: QV.sel, v: QV.on ? QV.v.map((s, i) => (i === QV.act ? grabView() : s)) : null, one: grabView() });
function putLook(l) {
  if (!l || (QV.on && !l.quad)) { fit(); return; }
  stopNav();
  if (QV.on) { QV.v = l.v.map((s) => ({ ...s })); QV.act = l.act; QV.sel = l.sel; frameView(QV.act); putView(QV.v[QV.act]); layoutViews(); }
  else { QV.v = null; frameView(); putView({ ...l.one, view: { ...l.one.view, k: (l.one.view.k * VH) / (l.one.H || VH) } }); }
  if (D3) cam();
  syncDim(); options(); renderCamViewfinder(); buildCamStrip();
}
const PROJ = createTabs({
  $, esc, t,
  busy: () => !!act,
  // A new project is of the same type and size as the map made last in the New Map window.
  blank: (name) => { const m = doc?.mode || 'arena', w = newForm.sized ? [newForm.w, newForm.h] : m === 'racing' ? [800, 800] : [400, 400]; return JSON.stringify({ ...blank(m), name, size: { w: w[0], h: w[1] } }); },
  name: (v) => { $('name').value = v; if (doc.name !== v) { doc.name = v; commit(); } },
  focusMap: () => cv.focus(),
  key: (id) => keyT(id),
  menu(x, y, items) { closeMenus(); closeBasicFlyout(); hideTip(); openMenu = 'tab'; const el = $('app-menu'); fillMenu(el, items); placeMenu(el, x, y); },
  saveAs: () => saveTrack(true),
  empty: (json) => { try { const d = JSON.parse(json); return !d.roads.length && !d.items.length; } catch { return false; } },
  valid: (json) => { try { return Array.isArray(JSON.parse(json).roads); } catch { return false; } },
  grab: () => ({ last, hist, fut, saved: savedSnapshot, file: currentFilePath, name: doc.name, look: grabLook(), sel: [chosen().map(keyOf), keyOf(sel)] }),
  put(s) {
    OPS.S.ed = 0; activeCamId = null; pilotCam = false;
    const same = s.saved === null || s.saved === s.last;
    load(s.last, 1);
    if (same) s.saved = last;
    hist = s.hist; fut = s.fut; savedSnapshot = s.saved; currentFilePath = s.file; s.name = doc.name;
    putLook(s.look);
    const by = (k) => (k ? allObjs().find((o) => keyOf(o) === k) : null), last_ = by(s.sel?.[1]);
    if (last_) setSelection(s.sel[0].filter(by), last_);
    updateDirtyIndicator(); panel(); draw(); persistPrefs();
    if (TAURI) invoke('autosave_track', { docJson: last }).catch(() => {});
  },
  save: () => saveTrack(false),
  store: (json) => { if (TAURI) invoke('save_tabs', { tabsJson: json }).catch(() => {}); else try { localStorage.setItem('threadeditor_tabs', json); } catch {} },
  ask: (name) => new Promise((done) => {
    const L = t(), end = (v) => { $('ask-modal').hidden = true; cv.focus(); done(v); };
    $('ask-title').textContent = L.askTitle(name); $('ask-text').textContent = L.askText;
    $('ask-save').textContent = L.btnSave; $('ask-drop').textContent = L.askDrop; $('ask-stop').textContent = L.btnCancel;
    $('ask-save').onclick = () => end('save'); $('ask-drop').onclick = () => end('drop'); $('ask-stop').onclick = () => end(null);
    $('ask-modal').hidden = false; $('ask-save').focus();
  }),
});

async function openTrack() {
  closeMenus();
  if (TAURI) {
    try {
      const res = await invoke('open_track_dialog', { lang: currentLang });
      if (!res) return;
      recentFiles = res.recent_files || recentFiles;
      openedFile(res); persistPrefs();
      toast('ok', t().statOpened(res.file_name));
    } catch (err) { toast('err', t().errOpenFailed + String(err), 5000); }
    return;
  }
  $('file').click();
}

async function openTrackByPath(path) {
  if (!TAURI) return;
  try {
    const res = await invoke('open_track_path', { path });
    recentFiles = res.recent_files || recentFiles;
    openedFile(res); persistPrefs();
    toast('ok', t().statOpened(res.file_name));
  } catch (err) { toast('err', t().errOpenFailed + String(err), 5000); }
}

async function saveTrack(saveAs = false) {
  const jsonStr = JSON.stringify(doc);
  if (TAURI) {
    try {
      const res = await invoke('save_track_dialog', { docJson: jsonStr, suggestedName: fname(), currentPath: currentFilePath, saveAs, lang: currentLang });
      if (!res) return;
      currentFilePath = res.path; recentFiles = res.recent_files || recentFiles;
      savedSnapshot = jsonStr; updateDirtyIndicator(); persistPrefs(); PROJ.keep();
      $('stat').textContent = t().statSaved(res.file_name);
      toast('ok', t().statSaved(res.file_name));
    } catch (err) { toast('err', t().errSaveFailed + String(err), 5000); }
    return;
  }
  await browserSave(new Blob([jsonStr], { type: 'application/json' }), fname() + '.json', 'Track', '.json');
  savedSnapshot = jsonStr; updateDirtyIndicator();
}

async function exportPng() {
  let outCanvas, suggested;
  if (D3) {
    const back = soloFrame();
    outCanvas = document.createElement('canvas'); outCanvas.width = cg.width; outCanvas.height = cg.height;
    const x = outCanvas.getContext('2d'); paint3(cx, true); x.drawImage(cg, 0, 0); x.drawImage(cv, 0, 0, outCanvas.width, outCanvas.height);
    back();
    suggested = fname() + ' 3D.png'; draw(1);
  } else {
    outCanvas = document.createElement('canvas');
    const b = bounds(), k = Math.min(3600 / (b[2] - b[0] + 90), 3600 / (b[3] - b[1] + 90), 6), prev = [VW, VH, view];
    VW = outCanvas.width = Math.round((b[2] - b[0] + 90) * k); VH = outCanvas.height = Math.round((b[3] - b[1] + 90) * k);
    view = { x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, k };
    try { paint(outCanvas.getContext('2d'), true); } finally { [VW, VH, view] = prev; }
    suggested = fname() + '.png'; draw();
  }
  if (TAURI) {
    try {
      const savedName = await invoke('export_png_dialog', { pngBase64: outCanvas.toDataURL('image/png'), suggestedName: suggested, lang: currentLang });
      if (savedName) { $('stat').textContent = t().statExportedPng(savedName); toast('ok', t().statExportedPng(savedName)); }
    } catch (err) { toast('err', t().errSaveFailed + String(err), 5000); }
  } else {
    outCanvas.toBlob((blob) => { if (blob) browserSave(blob, suggested, 'PNG', '.png'); }, 'image/png');
  }
}

/** A key script chosen by the person: { name, text }, text is null for a file that is too large; null when nothing was chosen. */
async function pickKeys() {
  if (TAURI) return invoke('import_keys_dialog', { lang: currentLang });
  return new Promise((done, fail) => {
    const i = $('keys-file');
    i.oncancel = () => done(null);
    i.onchange = () => {
      const f = i.files[0];
      if (!f) { done(null); return; }
      (f.size > 256 * 1024 ? Promise.resolve(null) : f.text()).then((text) => { i.value = ''; done({ name: f.name, text }); }, fail);
    };
    i.click();
  });
}
async function saveKeys(text) {
  if (!TAURI) { await browserSave(new Blob([text], { type: 'text/plain' }), 'threadcreator-keys.txt', 'Keys', '.txt'); return; }
  const name = await invoke('export_keys_dialog', { text, lang: currentLang });
  if (name) toast('ok', t().statSaved(name));
}

async function browserSave(blob, name, desc, ext) {
  if (window.showSaveFilePicker) {
    try { const h = await window.showSaveFilePicker({ suggestedName: name, types: [{ description: desc, accept: { [blob.type]: [ext] } }] }); const w = await h.createWritable(); await w.write(blob); await w.close(); toast('ok', t().statSaved(h.name)); return; }
    catch (e) { if (e.name === 'AbortError') return; }
  }
  const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 9000);
}

/* ---- Full Bilingual UI Refresh ---- */
function applyLanguage(lang, save = true) {
  setLang(lang);
  const L = t();
  document.title = L.winTitle;
  const win = currentWin();
  if (win?.setTitle) win.setTitle(L.winTitle).catch(() => {});

  for (const b of $('lang-seg').querySelectorAll('button')) { b.classList.toggle('on', b.dataset.lang === currentLang); }
  for (const el of document.querySelectorAll('[data-i18n]')) { const key = el.dataset.i18n; if (L[key]) el.textContent = L[key]; }

  // Mode segmented buttons
  const modeBtns = $('mode-seg').querySelectorAll('button');
  modeBtns[0].textContent = L.modeRacing;
  modeBtns[1].textContent = L.modeArena;
  modeBtns[2].textContent = L.modeHybrid;
  for (const b of modeBtns) b.title = L.modeTip;

  $('name').placeholder = L.trackNamePlaceholder;
  $('name').setAttribute('aria-label', L.trackNameAria);
  $('tool-filter').placeholder = L.toolSearchPlaceholder;

  $('btoggle-left').title = L.btnToggleLeft;
  $('btoggle-right').title = L.btnToggleRight;
  $('btoggle-prof').title = L.btnToggleProf;
  if ($('prof-resizer')) $('prof-resizer').title = L.profResizerTip;
  stripState = ''; buildStripBar();
  $('bnew').title = L.tabNew;
  $('bsave').title = L.btnSaveTip;
  $('undo').title = L.btnUndoTip;
  $('redo').title = L.btnRedoTip;
  $('outl-filter').placeholder = L.outlFilter;
  $('outl-filter').setAttribute('aria-label', L.outlFilter);
  $('outliner').setAttribute('aria-label', L.dockScene);

  $('w-min').title = L.winMin;
  $('w-close').title = L.winClose;
  syncMaximizeIcon();

  $('z3').textContent = D3 ? L.view2d : L.view3d;
  $('z3').title = D3 ? L.view2dTip : L.view3dTip;
  $('zin').title = L.zoomInTip;
  $('zout').title = L.zoomOutTip;
  $('zfit').title = L.fitAllTip;
  $('zpan').title = L.navPanTip;
  $('zortho').title = L.navOrthoTip;
  $('zquad').title = L.quadTip;
  buildViews();
  buildLens();

  $('help-title').textContent = L.helpTitle;
  $('help-ok').textContent = L.btnGotIt;
  $('help-x').title = L.winClose;
  keysChanged();

  $('note-title').textContent = L.noteTitle;
  $('note-label').textContent = L.noteLabel;
  $('note-input').placeholder = L.notePlaceholder;
  $('note-cancel').textContent = L.btnCancel;
  $('note-confirm').textContent = L.btnConfirm;
  $('note-x').title = L.winClose;

  closeMenus();
  closeBasicFlyout();
  $('stat').textContent = '';
  buildMenubar();
  refreshTools();
  if (doc) PROJ.render();
  buildCamStrip();
  renderCamViewfinder();
  if (!$('new-modal').hidden) renderNewModal();
  if (SETT.isOpen()) SETT.render();
  if (!$('presets-modal').hidden) openPresetsModal();
  if (!$('aipack-modal').hidden) openAiPackModal();
  if (doc) {
    if (localizeBuiltInDoc(doc, currentLang)) {
      $('name').value = doc.name || '';
      last = JSON.stringify(doc);
      if (save && TAURI) invoke('autosave_track', { docJson: last }).catch(() => {});
    }
    syncModeSeg();
    panel();
    profile();
    draw();
  }
  if (save) persistPrefs();
}

/* ---- Frameless window controls ---- */
const MAX_SVG = '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.1"><rect x=".6" y=".6" width="8.8" height="8.8"/></svg>';
const RESTORE_SVG = '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.1"><path d="M2.5 2.5V.7h6.8v6.8H7.5M.7 2.5h6.8v6.8H.7z"/></svg>';

async function syncMaximizeIcon() {
  const win = currentWin(), btn = $('w-max');
  if (!win) { btn.title = t().winMax; return; }
  try { const maxed = await win.isMaximized(); btn.innerHTML = maxed ? RESTORE_SVG : MAX_SVG; btn.title = maxed ? t().winRestore : t().winMax; }
  catch { btn.title = t().winMax; }
}

function wireWindowControls() {
  const win = currentWin();
  if (!win) { $('winctl').style.display = 'none'; return; }
  $('w-min').onclick = () => win.minimize().catch(() => {});
  $('w-max').onclick = () => win.toggleMaximize().then(syncMaximizeIcon).catch(() => {});
  $('w-close').onclick = () => win.close().catch(() => {});
  win.onResized?.(() => syncMaximizeIcon());
  syncMaximizeIcon();
}

/* ---- Event wiring ---- */
$('name').onchange = (e) => { doc.name = e.target.value; commit(); };
for (const b of $('mode-seg').querySelectorAll('button')) {
  b.onclick = () => { if (doc && doc.mode !== b.dataset.mode) { doc.mode = b.dataset.mode; commit(); } };
}
$('undo').onclick = undo;
$('redo').onclick = redo;
$('zin').onclick = () => zoomAt(1.35);
$('zout').onclick = () => zoomAt(1 / 1.35);
$('zfit').onclick = fitView;
$('zortho').onclick = toggleOrtho;
$('zquad').onclick = () => setQuad(!QV.on);
// Drag the hand button to slide the view: for a touchpad or a mouse without a middle button.
$('zpan').onpointerdown = (e) => {
  if (e.button) return;
  const b = $('zpan');
  b.setPointerCapture(e.pointerId);
  navStart('pan', VW / 2, VH / 2);
  const x0 = e.clientX, y0 = e.clientY;
  b.onpointermove = (v) => navDrag(VW / 2 + v.clientX - x0, VH / 2 + v.clientY - y0);
  b.onpointerup = b.onpointercancel = () => { b.onpointermove = b.onpointerup = b.onpointercancel = null; act = null; navEnd(); cv.style.cursor = tool === 'sel' ? 'default' : 'crosshair'; };
};
$('z3').onclick = () => set3(!D3);
$('bnew').onclick = () => PROJ.add();
$('bsave').onclick = () => saveTrack(false);

$('ps-cols-btn').onclick = toggleRailColumns;
$('ps-search-btn').onclick = () => toggleSearchPop();
$('tool-filter').oninput = (e) => { toolSearchQuery = e.target.value; renderSearchResults(); };
$('tool-filter-clear').onclick = () => { toolSearchQuery = $('tool-filter').value = ''; renderSearchResults(); $('tool-filter').focus(); };
for (const side of ['left', 'right', 'prof']) $('btoggle-' + side).onclick = () => togglePanel(side);

for (const b of $('lang-seg').querySelectorAll('button')) {
  b.onclick = () => { if (b.dataset.lang !== currentLang) applyLanguage(b.dataset.lang, true); };
}

// Modals
const closePresets = () => { $('presets-modal').hidden = true; };
$('presets-x').onclick = closePresets;
$('presets-modal').addEventListener('pointerdown', (e) => { if (e.target === $('presets-modal')) closePresets(); });

$('mcp-refresh').onclick = async () => { try { mcpState = await invoke('mcp_status'); updateMcpTopBadge(); renderMcpModal(); } catch {} };
$('mcp-copy').onclick = async () => {
  if (!mcpState) return;
  const snippet = JSON.stringify({ mcpServers: { threadtrack: { command: mcpState.nodePath || 'node', args: [mcpState.serverScript] } } }, null, 2);
  try { await navigator.clipboard.writeText(snippet); toast('ok', t().mcpCopied); } catch {}
};
$('mcp-all').onclick = async () => {
  const btn = $('mcp-all'); btn.disabled = true;
  try {
    for (const c of (mcpState?.clients || [])) {
      if (c.found && !c.connected) mcpState = await invoke('mcp_connect', { key: c.key, enable: true });
    }
    updateMcpTopBadge(); renderMcpModal();
    toast('ok', t().mcpAllConnectedToast);
  } catch (err) { toast('err', String(err), 6000); }
  finally { btn.disabled = false; }
};

const closeAiPack = () => { $('aipack-modal').hidden = true; };
$('aipack-x').onclick = closeAiPack;
$('aipack-modal').addEventListener('pointerdown', (e) => { if (e.target === $('aipack-modal')) closeAiPack(); });
$('aipack-copy').onclick = async () => {
  try { await navigator.clipboard.writeText(buildCurrentBlueprintMd()); toast('ok', t().aiPackCopied); } catch {}
};
$('aipack-export').onclick = runAiPackExport;

const closeHelp = () => { $('help-modal').hidden = true; };
const openHelp = () => { closeMenus(); $('help-modal').hidden = false; $('help-ok').focus(); };
$('help-x').onclick = closeHelp;
$('help-ok').onclick = closeHelp;
$('help-modal').addEventListener('pointerdown', (e) => { if (e.target === $('help-modal')) closeHelp(); });

$('new-x').onclick = closeNewModal;
$('new-cancel').onclick = closeNewModal;
$('new-create').onclick = createNewMap;
$('new-presets').onclick = () => { closeNewModal(); openPresetsModal(); };
$('new-modal').addEventListener('pointerdown', (e) => { if (e.target === $('new-modal')) closeNewModal(); });
$('new-modal').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && e.target.tagName === 'INPUT') { e.preventDefault(); createNewMap(); }
});

$('note-x').onclick = () => closeNoteModal(false);
$('note-cancel').onclick = () => closeNoteModal(false);
$('note-confirm').onclick = () => closeNoteModal(true);
$('note-modal').addEventListener('pointerdown', (e) => { if (e.target === $('note-modal')) closeNoteModal(false); });
$('note-input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') { e.preventDefault(); closeNoteModal(true); }
  else if (e.key === 'Escape') { e.preventDefault(); closeNoteModal(false); }
});

$('file').onchange = async (e) => {
  const f = e.target.files[0]; e.target.value = ''; if (!f) return;
  openTrackFile(f);
};
async function openTrackFile(f) {
  try {
    const d = JSON.parse(await f.text());
    if (!Array.isArray(d.roads) || !Array.isArray(d.items)) throw 0;
    PROJ.open(normalizeDoc(d, { kinds: KIND_COLOR, feats: FEAT, items: IT, strict: true }).doc, { clean: true }); toast('ok', t().statOpened(f.name));
  } catch { toast('err', t().errInvalidTrack, 4500); }
}
// A map can also be dropped into the window. The desktop shell hands over paths, a browser the files themselves.
listen('tauri://drag-drop', async (ev) => { for (const p of ev.payload?.paths || []) if (/\.json$/i.test(p)) await openTrackByPath(p); });
window.addEventListener('dragover', (e) => { if (e.dataTransfer?.types.includes('Files')) e.preventDefault(); });
window.addEventListener('drop', async (e) => {
  const l = [...(e.dataTransfer?.files || [])];
  if (!l.length) return;
  e.preventDefault();
  for (const f of l) if (/\.json$/i.test(f.name)) await openTrackFile(f);
});

/* ---- Everything that can be called with a key. The settings window lists it and lets the person change it. ---- */
const ACTIONS = [];
{
  const add = (group, ctx, rows) => { for (const [id, def, label, run, o = {}] of rows) ACTIONS.push({ id, group, ctx, def, label: typeof label === 'function' ? label : (L) => L[label], run, ...o }); };
  const once = { once: true }, any = { any: true, once: true }, own = (k) => (L) => L.keyNames[k];
  add('mouse', 'mouse', [
    ['mouse.orbit', ['Shift+Mouse0', 'Mouse1', 'Mouse2', 'Alt+Mouse0'], own('orbit')],
    ['mouse.pan', ['Space+Mouse0', 'Shift+Mouse1', 'Alt+Mouse1', 'Shift+Mouse2'], own('pan')],
    ['mouse.zoom', ['Ctrl+Mouse1', 'Ctrl+Mouse2', 'Alt+Mouse2', 'Ctrl+Space+Mouse0'], own('zoom')],
    ['mouse.copy', ['Ctrl+Alt+Mouse0'], own('copyDrag')],
  ]);
  add('view', 'main', [
    ['view.fit', ['Digit0', 'Home'], 'menuFit', () => fitView()],
    ['view.focus', ['KeyF', 'NumpadDecimal'], 'menuFocus', () => focusSelection()],
    ['view.3d', ['KeyV'], 'menu3d', () => set3(!D3), once],
    ['view.quad', ['F5'], 'menuQuad', () => setQuad(!QV.on), any],
    ['view.persp', [], 'menuPersp', () => perspView()],
    ['view.isom', [], 'menuIsom', () => snapTriadView('isom')],
    ['view.top', ['Numpad7'], 'menuTop', () => snapTriadView('+z')],
    ['view.front', ['Numpad1'], 'menuFront', () => snapTriadView('-y')],
    ['view.right', ['Numpad3'], 'menuSide', () => snapTriadView('+x')],
    ['view.back', ['Ctrl+Numpad1'], 'menuBack', () => snapTriadView('+y')],
    ['view.left', ['Ctrl+Numpad3'], 'menuLeft', () => snapTriadView('-x')],
    ['view.ortho', ['Numpad5'], 'menuOrtho', () => toggleOrtho(), once],
    ['view.flip', ['Numpad9'], own('flip'), () => stepView(12, 0)],
    ['view.turnL', ['Numpad4'], own('turnL'), () => stepView(-1, 0)],
    ['view.turnR', ['Numpad6'], own('turnR'), () => stepView(1, 0)],
    ['view.turnU', ['Numpad8'], own('turnU'), () => stepView(0, 1)],
    ['view.turnD', ['Numpad2'], own('turnD'), () => stepView(0, -1)],
    ['view.goL', ['Ctrl+Numpad4'], own('goL'), () => stepView(1, 0, true)],
    ['view.goR', ['Ctrl+Numpad6'], own('goR'), () => stepView(-1, 0, true)],
    ['view.goU', ['Ctrl+Numpad8'], own('goU'), () => stepView(0, 1, true)],
    ['view.goD', ['Ctrl+Numpad2'], own('goD'), () => stepView(0, -1, true)],
    ['view.in', ['Equal', 'Shift+Equal', 'NumpadAdd'], 'zoomInTip', () => zoomAt(1.35)],
    ['view.out', ['Minus', 'NumpadSubtract'], 'zoomOutTip', () => zoomAt(1 / 1.35)],
    ['cam.view', ['Numpad0'], 'menuCamView', () => toggleCameraView(), once],
    ['cam.add', ['Shift+KeyC'], 'menuAddCam', () => saveCurrentViewAsCamera(), once],
    ['cam.prev', ['BracketLeft'], own('camPrev'), () => cycleCamera(-1)],
    ['cam.next', ['BracketRight'], own('camNext'), () => cycleCamera(1)],
  ]);
  add('edit', 'main', [
    ['edit.undo', ['Ctrl+KeyZ'], 'menuUndo', () => undo()],
    ['edit.redo', ['Ctrl+KeyY', 'Ctrl+Shift+KeyZ'], 'menuRedo', () => redo()],
    ['edit.cut', ['Ctrl+KeyX'], 'menuCut', () => copySelected() && remove()],
    ['edit.copy', ['Ctrl+KeyC'], 'menuCopy', () => copySelected()],
    ['edit.paste', ['Ctrl+KeyV'], 'menuPaste', () => clip && pasteClip()],
    ['edit.dup', ['Ctrl+KeyD'], 'inspDuplicate', () => duplicateSelected()],
    ['edit.del', ['Delete', 'Backspace'], 'inspDelete', () => remove()],
    ['edit.all', ['Ctrl+KeyA'], 'menuSelectAll', () => selectAll()],
    ['edit.group', ['Ctrl+KeyG'], 'grpMake', () => groupChosen()],
    ['edit.ungroup', ['Ctrl+Shift+KeyG'], 'grpBreak', () => ungroupChosen()],
    ['edit.parent', ['Ctrl+KeyP'], 'parMenu', () => parentChosen()],
    ['edit.unparent', ['Ctrl+Shift+KeyP'], 'parFree', () => clearParent(chosen())],
    ['edit.hide', ['Ctrl+KeyH'], 'hideSel', () => toggleShown(chosen())],
    ['edit.showAll', ['Ctrl+Shift+KeyH'], 'showAll', () => showObjs(allObjs(), true)],
    ['edit.rename', ['F2'], 'menuRename', () => renameChosen(), once],
    ['edit.lock', ['Ctrl+KeyL'], 'lockSel', () => toggleLock(), once],
    ['edit.unlockAll', ['Ctrl+Shift+KeyL'], 'unlockAll', () => lockObjs(allObjs(), false), once],
    ['edit.child', ['Alt+Shift+KeyN'], 'treeChild', () => emptyChild(), once],
    ['edit.pasteChild', ['Ctrl+Shift+KeyV'], 'treePaste', () => pasteAsChild(), once],
    ['edit.dpar', [], 'treeDefault', () => defaultParent(), once],
    ['edit.first', [], 'treeFirst', () => placeAtEnd(true), once],
    ['edit.last', [], 'treeLast', () => placeAtEnd(false), once],
    ['edit.sort', [], 'treeSort', () => sortIntoGroups(), once],
    ['edit.ground', [], 'gndMenu', () => toggleGround(), once],
    ['edit.points', ['Tab'], own('points'), () => { if (tool === 'sel' && sel?.r) editMode(true); else toggleAllPanels(); }, { map: true, once: true }],
    ['edit.grab', ['KeyG'], own('grab'), () => grabKey()],
    ['edit.turn45', ['KeyR'], own('turn45'), () => keyOf(sel) && rotateSelected(45)],
    ['edit.space', ['KeyL'], own('space'), () => toggleGizmoSpace()],
  ]);
  add('files', 'main', [
    ['file.new', ['Ctrl+KeyN'], 'menuNew', () => openNewModal(), once],
    ['file.add', ['Ctrl+KeyT'], 'tabNew', () => PROJ.add(), any],
    ['file.open', ['Ctrl+KeyO'], 'menuOpen', () => openTrack(), once],
    ['file.save', ['Ctrl+KeyS'], 'btnSave', () => saveTrack(false), any],
    ['file.saveAs', ['Ctrl+Shift+KeyS'], 'menuSaveAs', () => saveTrack(true), any],
    ['file.next', ['Ctrl+Tab'], own('tabNext'), () => PROJ.step(1), any],
    ['file.prev', ['Ctrl+Shift+Tab'], own('tabPrev'), () => PROJ.step(-1), any],
    ['file.close', ['Ctrl+KeyW'], 'tabClose', () => PROJ.close(), any],
    ['win.panels', [], 'menuAllPanels', () => toggleAllPanels(), once],
    ['win.settings', ['Ctrl+Comma'], 'settingsTitle', () => SETT.open(), any],
    ['win.menu', ['F10'], own('menu'), () => showMenu('file', true), any],
    ['win.help', ['F1'], 'menuHowItWorks', () => openHelp(), any],
  ]);
  add('add', 'main', [
    ['add.menu', ['Shift+KeyA'], 'menuFindTool', () => toggleSearchPop(true), once],
    ['add.find', ['Ctrl+KeyF'], own('find'), () => toggleSearchPop(), once],
    ...GIZMO_SLOTS.map((g) => ['gizmo.' + g[0], g.def, (L) => ({ all: L.tools.sel, move: L.gizmoMove, rotate: L.gizmoRotate, scale: L.gizmoScale })[g[0]], () => setGizmoMode(g[0])]),
    ...PS_SLOTS.map((s) => ['slot.' + s.id, s.def, (L) => L.keyFamily(L.groups[s.id]), () => pressSlot(s)]),
  ]);
  const DIGIT = { sel: 'Digit1', pen: 'Digit2', arena: 'Digit3', mount: 'Digit4', bldg: 'Digit5', rtrap: 'Digit6', easter: 'Digit7', cam_pin: 'KeyC' };
  add('tools', 'main', ['sel', ...PS_SLOTS.flatMap((s) => s.items)].map((id) => ['tool.' + id, DIGIT[id] ? [DIGIT[id]] : [], () => tname(id), () => setTool(id)]));
  add('points', 'points', [['done', ['Tab']], ['merge', ['KeyM']], ['unmerge', ['KeyU']], ['cut', ['KeyC']], ['line', ['Shift+KeyC']], ['straight', []], ['del', ['Delete', 'Backspace']]].map(([k, d]) => ['points.' + k, d, own('pts_' + k), null]));
  add('fly', 'fly', [['fwd', 'KeyW'], ['back', 'KeyS'], ['left', 'KeyA'], ['right', 'KeyD'], ['up', 'KeyE'], ['down', 'KeyQ']].map(([k, d]) => ['fly.' + k, [d], own('fly_' + k), null]));
}
const KEYS_KEY = 'threadeditor_keys';
const KEYS = createKeys(ACTIONS, { read: () => JSON.parse(localStorage.getItem(KEYS_KEY) || '{}'), write: (o) => localStorage.setItem(KEYS_KEY, JSON.stringify(o)) });
const keyT = (id) => KEYS.text(id, t().mouseNames);
/** Puts the present keys into texts like "Press {{add.menu}}". */
const withKeys = (s) => s.replace(/\{\{([\w.]+)\}\}/g, (m, id) => (KEYS.by.has(id) ? keyT(id) || '—' : m));
function keysChanged() {
  for (const el of document.querySelectorAll('[data-key]')) el.dataset.tipKey = keyT(el.dataset.key);
  $('help-list').innerHTML = t().helpItems.map(([head, body]) => `<li><b>${esc(withKeys(head))}:</b> ${esc(withKeys(body))}</li>`).join('');
  $('cam-add-here')?.setAttribute('title', withKeys(t().camAddHereTip));
  if (doc) { refreshTools(); panel(); }
}
const SETT = createSettings({
  $, esc, t, KEYS, closeMenus: () => { closeMenus(); closeBasicFlyout(); hideTip(); }, focusMap: () => cv.focus(),
  overlays: () => OVERLAYS.map(([k, s]) => ({ key: k, label: t()[s], on: !!O[k] })), setOverlay,
  keysChanged, renderMcp: renderMcpModal, loadMcp, pickKeys, saveKeys, fail: (err) => toast('err', String(err?.message || err), 5000),
});
SETT.wire();
/** G, or an axis letter and G: the object follows the pointer. */
function grabKey() {
  const chordAx = axisHeld.x ? 'x' : axisHeld.y ? 'y' : axisHeld.z ? 'z' : null;
  const seqAx = !chordAx && lastAxisTap.axis && performance.now() - lastAxisTap.ts < 800 ? lastAxisTap.axis : null;
  lastAxisTap.axis = null;
  startModalGrab(chordAx || seqAx || GIZMO.lock || null);
}

// Arrow keys push the selected object along the world axis that is closest to that direction on screen.
let nudged = false;
function nudge(code, d) {
  const l = chosen();
  if (!l.length || act || stuck()) return false;
  const dir = { ArrowRight: 0, ArrowUp: 1, ArrowLeft: 2, ArrowDown: 3 }[code];
  const quarter = D3 ? Math.round((yaw + Math.PI / 2) / (Math.PI / 2)) : 0;
  const a = ((dir + quarter) * Math.PI) / 2, dx = Math.round(Math.cos(a)) * d, dy = Math.round(Math.sin(a)) * d;
  nudged = true;
  if (l.length === 1 && sel.it && withKids(l).length === 1) { const p = pos(sel.it); moveItemTo(sel.it, p.x + dx, p.y + dy); syncInspectorLiveNumbers(sel.it); }
  else { KID = null; shiftObjs(l, dx, dy); if (l.length === 1 && sel.it) syncInspectorLiveNumbers(sel.it); else syncSetNumbers(); }
  draw();
  return true;
}

// Escape backs out one level at a time.
function escapeStep() {
  if (PL) { planKey('Escape'); return; }
  if (BST) { BST = null; draw(); return; }
  if (parPick) { parentPicked(null); return; }
  if (openMenu || POPOVERS.some((id) => !$(id).hidden)) { closeMenus(); closeBasicFlyout(); }
  else if (GIZMO.lock) { GIZMO.lock = null; buildGizmoBar(); draw(1); }
  else if (activeCamId != null) exitCameraView(false);
  else if (O.ptSweep) { O.ptSweep = false; syncStripBar(); panel(); draw(1); }
  else if (OPS.S.ed) { if (OPS.S.psel.length) { OPS.S.psel = []; OPS.S.one = null; panel(); draw(); } else editMode(false); }
  else if (activePointSels().length) { clearPointSel(); panel(); draw(); }
  else if (tool !== 'sel') setTool('sel');
  else if (sel) deselect();
}

/** Keys that mean something else while the points of a road are open. */
function editKey(e) {
  if (!OPS.S.ed || act) return false;
  const arrow = { ArrowUp: 1, ArrowDown: -1 }[e.code];
  if (arrow) return nudgePts(arrow * (e.shiftKey ? 1 : 0.1));
  const what = KEYS.find(comboOf(e), 'points') || KEYS.find(e.code, 'points');
  if (!what) return false;
  editDo(what.id.slice(7), e.shiftKey);
  return true;
}

// The web view has keys of its own: reloading would throw away the undo steps of every open project.
window.addEventListener('keydown', (e) => {
  if (/^F[357]$/.test(e.code) || ((e.ctrlKey || e.metaKey) && /^Key[FGHJNOPRSTUW]$/.test(e.code))) e.preventDefault();
}, true);
window.addEventListener('keydown', (e) => {
  if (!$('note-modal').hidden) return;
  if (!$('ask-modal').hidden) { if (e.code === 'Escape') $('ask-stop').click(); return; }
  if (['help-modal', 'presets-modal', 'set-modal', 'aipack-modal', 'new-modal'].some((id) => !$(id).hidden)) {
    if (e.code === 'Escape') {
      if (!$('te-select-pop').hidden) { closeBasicFlyout(); return; }
      closeHelp(); closePresets(); SETT.close(); closeAiPack(); closeNewModal();
    }
    return;
  }
  if (flyKey(e)) { e.preventDefault(); return; }
  if (NAV.look) return;
  // Alt drives the camera here, so it must not open the window menu.
  if (e.key === 'Alt' && !/INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) { e.preventDefault(); return; }
  const A = KEYS.find(comboOf(e)), typing = /INPUT|TEXTAREA|SELECT/.test(e.target.tagName) && e.target.type !== 'range' && e.target.type !== 'checkbox';
  const call = () => { e.preventDefault(); if (!(A.once && e.repeat)) A.run(); };
  if (A?.any) { if (typing) e.target.blur(); call(); return; }
  if (typing) return;
  if (OPS.S.ed && e.key === 'Control' && !ctrlDown) { ctrlDown = true; draw(1); }
  if (e.ctrlKey || e.metaKey) { if (A) call(); return; }
  if (e.altKey && e.key >= '1' && e.key <= '9') {
    const c = getCameras()[+e.key - 1];
    if (c) { e.preventDefault(); flyToCamera(c); }
    return;
  }

  if (PL && planKey(e.code)) { e.preventDefault(); return; }
  if (editKey(e)) { e.preventDefault(); return; }

  // Active Modal Grab (G / XG / YG / ZG) intercepts X/Y/Z, digits, Enter, Esc
  if (act && act.gz && act.gz.modal) {
    if (e.code === 'Escape') { e.preventDefault(); cancelModalGrab(); return; }
    if (e.code === 'Enter' || e.code === 'NumpadEnter') { e.preventDefault(); confirmModalGrab(); return; }
    if (e.code === 'KeyX') { e.preventDefault(); setModalGrabAxis('x', e.shiftKey); return; }
    if (e.code === 'KeyY') { e.preventDefault(); setModalGrabAxis('y', e.shiftKey); return; }
    if (e.code === 'KeyZ') { e.preventDefault(); setModalGrabAxis('z', e.shiftKey); return; }
    if (e.code === 'KeyG') { e.preventDefault(); setModalGrabAxis(null, false); return; }
    if (/^[0-9.\-]$/.test(e.key)) {
      e.preventDefault();
      if (e.key === '-') act.gz.typed = act.gz.typed.startsWith('-') ? act.gz.typed.slice(1) : '-' + act.gz.typed;
      else if (e.key === '.' && act.gz.typed.includes('.')) return;
      else act.gz.typed += e.key;
      applyModalTypedDelta();
      return;
    }
    if (e.code === 'Backspace') {
      e.preventDefault();
      act.gz.typed = act.gz.typed.slice(0, -1);
      applyModalTypedDelta();
      return;
    }
    return;
  }

  // Track X/Y/Z axis keys for XG / YG / ZG chord OR sequential tap + G
  if (!A && (e.code === 'KeyX' || e.code === 'KeyY' || e.code === 'KeyZ')) {
    const ax = e.code.slice(3).toLowerCase();
    axisHeld[ax] = true;
    lastAxisTap.axis = ax;
    lastAxisTap.ts = performance.now();
    return;
  }
  const onMap = e.target === cv || e.target === document.body;
  if (A && (onMap || !A.map)) { call(); return; }
  if (/^Arrow/.test(e.code) && onMap) { if (nudge(e.code, e.shiftKey ? 10 : 1)) e.preventDefault(); return; }
  if (e.code === 'Escape') escapeStep();
  else if (e.code === 'Space' && e.target.tagName !== 'BUTTON') { space = true; e.preventDefault(); }
});
window.addEventListener('keyup', (e) => {
  if (nudged && /^Arrow/.test(e.code)) { nudged = false; commit(); }
  if (nudgedPts && /^Arrow/.test(e.code)) { nudgedPts = false; commit(); }
  if (e.key === 'Control' && ctrlDown) { ctrlDown = false; draw(1); }
  if (e.code === 'Space') space = false;
  if (e.key === 'Shift') NAV.fast = false;
  NAV.keys.delete(e.code);
  if (e.code === 'KeyX') axisHeld.x = false;
  if (e.code === 'KeyY') axisHeld.y = false;
  if (e.code === 'KeyZ') axisHeld.z = false;
});
window.addEventListener('blur', () => { NAV.keys.clear(); space = false; ctrlDown = false; axisHeld.x = axisHeld.y = axisHeld.z = false; });

/* ---- Viewport sizing, profile vertical resize & bootstrap ---- */
let firstSize = true;
let initialWant3d = true;
let sizeRaf = 0;

function applyProfileHeight(h) {
  O.profH = clamp(Math.round(h), 72, Math.min(460, Math.round(window.innerHeight * 0.58)));
  $('prof').style.setProperty('--prof-h', O.profH + 'px');
}

function wireProfileResizer() {
  const res = $('prof-resizer');
  if (!res) return;
  let dragging = false, startY = 0, startH = 156;
  res.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    dragging = true;
    startY = e.clientY;
    startH = O.profH;
    res.setPointerCapture(e.pointerId);
    res.classList.add('dragging');
    $('workspace').classList.add('prof-resizing');
    e.preventDefault();
  });
  res.addEventListener('pointermove', (e) => {
    if (!dragging) return;
    applyProfileHeight(startH + (startY - e.clientY));
    scheduleSize();
  });
  const finish = () => {
    if (!dragging) return;
    dragging = false;
    res.classList.remove('dragging');
    $('workspace').classList.remove('prof-resizing');
    scheduleSize();
    persistPrefs();
  };
  res.addEventListener('pointerup', finish);
  res.addEventListener('pointercancel', finish);
  res.addEventListener('dblclick', () => {
    applyProfileHeight(156);
    scheduleSize();
    persistPrefs();
  });
}

function scheduleSize() {
  if (!sizeRaf) {
    sizeRaf = requestAnimationFrame(() => { sizeRaf = 0; size(); });
  }
}

function size() {
  const d = devicePixelRatio || 1;
  const a = $('mapbox').getBoundingClientRect();
  const b = $('prof').getBoundingClientRect();
  FW = a.width; FH = a.height; PW = b.width; PH = b.height;
  $('mapbox').classList.toggle('low', FH < 390); $('mapbox').classList.toggle('tiny', FH < 322);
  layoutViews();
  for (const [c, x, w, h] of [[cv, cx, FW, FH], [pv, px, PW, PH]]) {
    const nw = Math.max(1, Math.round(w * d)), nh = Math.max(1, Math.round(h * d));
    if (c.width !== nw || c.height !== nh) { c.width = nw; c.height = nh; }
    c.style.width = w + 'px'; c.style.height = h + 'px';
    x.setTransform(d, 0, 0, d, 0, 0);
  }
  applyRailColumns();
  fitOptBar();
  if (FW < 80 || FH < 80 || !doc) return;
  if (firstSize) { firstSize = false; if (initialWant3d) set3(true, true); fit(); if (QV.want) setQuad(true); }
  req = 0; paintAll(); profile(); statusInfo();
}

async function init() {
  installTooltips();
  wireWindowControls();
  wireProfileResizer();
  wireRightDock();
  wireSideResizers();

  // Suppress native browser right-click menu ("Save image as / Copy image") on canvases & UI chrome
  document.addEventListener('contextmenu', (e) => {
    if (!e.target.closest('input, textarea')) e.preventDefault();
  });

  let startTrack = null, startClean = true, tabs = null;
  try {
    const boot = await invoke('load_bootstrap');
    prefsState = { ...prefsState, ...(boot.prefs || {}) };
    defaultTrackJson = boot.default_track;
    tabs = boot.tabs;
    startTrack = boot.autosave || boot.default_track;
    startClean = !boot.autosave || !!boot.autosave_matches_file;
    currentFilePath = prefsState.last_file || null;
    recentFiles = Array.isArray(prefsState.recent_files) ? prefsState.recent_files : [];
    mcpState = boot.mcp || null;
    updateMcpTopBadge();
  } catch {
    try { const sp = JSON.parse(localStorage.getItem('threadtrack-prefs') || 'null'); if (sp) prefsState = { ...prefsState, ...sp }; } catch {}
    try { const sd = localStorage.getItem(STORE_KEY); if (sd && JSON.parse(sd).roads) startTrack = sd; tabs = localStorage.getItem('threadeditor_tabs'); } catch {}
  }

  O.pts = prefsState.show_pts ?? true;
  O.names = prefsState.show_names ?? true;
  O.slope = prefsState.show_slope ?? true;
  O.vfx = prefsState.show_vfx ?? true;
  O.overlaysCollapsed = !!prefsState.overlays_collapsed;
  applyProfileHeight(prefsState.profile_height ?? 156);
  initialWant3d = prefsState.view_3d ?? true;

  if (prefsState.sidebar_hidden) { $('workspace').classList.add('left-hidden'); $('btoggle-left').setAttribute('aria-expanded', 'false'); }
  if (prefsState.inspector_hidden) { $('workspace').classList.add('right-hidden'); $('btoggle-right').setAttribute('aria-expanded', 'false'); }
  if (prefsState.profile_hidden) { $('workspace').classList.add('prof-hidden'); $('btoggle-prof').setAttribute('aria-expanded', 'false'); }

  applyLanguage(prefsState.lang || 'ka', false);
  load(startTrack || blank(), false, startClean);
  PROJ.restore(tabs);

  new ResizeObserver(scheduleSize).observe($('mapbox'));
  new ResizeObserver(scheduleSize).observe($('prof'));
  size();

  // Listen to live MCP bridge events from Rust
  listen('mcp:request', (ev) => handleMcpRequest(ev.payload)).then(() => invoke('mcp_ready')).catch(() => {});
  listen('mcp:sessions', (ev) => {
    if (mcpState) {
      mcpState.sessions = ev.payload || [];
      updateMcpTopBadge();
      if (SETT.isOpen()) SETT.render();
    }
  });

  window.T_ = {
    get doc() { return doc; },
    routes, geo, at, view: () => view, sx, sy, proj, set3, pose: getPose, look: setPose, paint: () => paintAll(), QV, setQuad, enterView, viewName, viewItems, LENS, KEYS, SETT, PROJ, steer, cameraToView, deleteCamera, cameraViewPose, lensZ, flyToCamera, cam, pick3, moving: () => !!(camAnimRaf || NAV.zRaf || NAV.raf),
    get d3() { return D3; }, build3, get sel() { return sel; },
    setParent, clearParent, wrapInParent, activePointSel, activePointSels, selectRoadPoint, setRoadPoints, clearPointSel, setPointSweepMode, withKids, showObjs, anyObj, drawn: DRAWN, LIQ, isPool, roadColor, OPS, RTL, JNT, XTR, MCP_OPS, STR, MOV, SEL, multi, choose, chosen, isSel, wholeGroup, groupChosen, ungroupChosen, gizmoFrame, gizTarget, gizmoHandles, GIZMO, O, P, editMode, setTool, get tool() { return tool; }, setSel: (v) => { sel = v; panel(); draw(); }, load, commit, undo, redo, groundAt, rockAbove, surf, mesh: () => { landOld = true; build3(); return [LAST_LAND_BUF, LAST_BODY_BUF]; }, get plan() { return PL; },
    setLang: (l) => applyLanguage(l, true),
    loadPreset: (p) => swap(buildPreset(p, currentLang), false),
  };
}

init();
