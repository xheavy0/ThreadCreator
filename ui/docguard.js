// Document guard: every map that enters the editor (file, autosave, undo, MCP) passes through here,
// so one malformed road, feature or object can never leave the viewport unable to draw.
// Pure module without DOM access, so it can be tested directly in Node.

import { fromRaceEdit } from './raceedit.js';

const ITEM_NUMBERS = ['size', 'w', 'd', 'h', 'zOff', 'rot', 'wallH', 'cars', 'speed', 'pitch', 'dist', 'side', 's'];
const ITEM_TEXT = ['aiPrompt', 'refImage', 'tag', 'targetTag', 'title', 'hint', 'reward', 'text'];
const ITEM_FLAGS = ['destructible', 'hidden'];

export const ITEM_ENUMS = {
  weapon: ['missile', 'homing', 'napalm', 'mg', 'freeze', 'ricochet', 'lightning'],
  pair: ['A', 'B', 'C', 'D'],
  priority: ['hero', 'gameplay', 'detail'],
  refKind: ['car', 'truck', 'human'],
  flowKind: ['route', 'flank', 'sightline', 'ambush'],
};
/** What a river or a pool can be filled with; 'custom' has its own colour in lc. */
export const LIQUIDS = ['water', 'lava', 'acid', 'poison', 'oil', 'mud', 'swamp', 'custom'];
export const ROCK_FORMS = ['boulder', 'slab', 'spire', 'pile', 'pillars', 'arch', 'pebbles'];
export const ROCK_TONES = ['grey', 'sand', 'dark', 'red', 'moss'];
/** Copies the fields that describe a liquid, but only good ones. Returns messages for the others. */
export function applyLiquid(road, spec) {
  const bad = [];
  if (spec.liq !== undefined) { if (!LIQUIDS.includes(spec.liq)) bad.push(`liq must be one of ${LIQUIDS.join(', ')}`); else if (spec.liq === 'water') delete road.liq; else road.liq = spec.liq; }
  if (spec.lc !== undefined) { if (/^#[0-9a-f]{6}$/i.test(spec.lc)) road.lc = spec.lc; else bad.push('lc must be a #rrggbb hex color'); }
  for (const [k, a, b] of [['low', 0, 60], ['deep', 0.5, 60], ['dmg', 0, 1000]]) if (spec[k] !== undefined) { const n = toNum(spec[k]); if (n === null) bad.push(`${k} must be a number`); else road[k] = Math.min(b, Math.max(a, n)); }
  if (spec.rim !== undefined) { if (spec.rim === true) road.rim = true; else delete road.rim; }
  return bad;
}
const SHAPES = { arena: ['oct', 'circle', 'rect'], zone: ['circle', 'rect'], blockout: ['box', 'cyl', 'ramp', 'cone', 'dome', 'cap'] };
const MATS = { arena: ['concrete', 'asphalt', 'metal', 'sand', 'earth'], hazard: ['lava', 'acid', 'electric'] };

/** Finite number from a number or numeric string, otherwise null. */
export function toNum(v) {
  if (typeof v === 'number') return Number.isFinite(v) ? v : null;
  if (typeof v === 'string' && v.trim() !== '' && Number.isFinite(+v)) return +v;
  return null;
}

const enumFor = (type, key) => (key === 'form' || key === 'tone' ? (type === 'rock' ? (key === 'form' ? ROCK_FORMS : ROCK_TONES) : null) : key === 'shape' ? SHAPES[type] : key === 'mat' ? MATS[type] : ITEM_ENUMS[key]);

/** Copies the valid fields of an external spec onto an item. Returns messages for the fields it refused. */
export function applyItemSpec(item, spec) {
  const refused = [];
  const refuse = (k, why) => refused.push(`${item.t}.${k}: ${why}`);
  for (const k of ITEM_NUMBERS) {
    if (spec[k] === undefined || k === 's' || k === 'side') continue;
    const n = toNum(spec[k]);
    if (n === null) refuse(k, 'must be a number');
    else if (['size', 'w', 'd'].includes(k) && n <= 0) refuse(k, 'must be greater than 0');
    else item[k] = n;
  }
  for (const k of ITEM_TEXT) if (spec[k] !== undefined) item[k] = String(spec[k] ?? '');
  for (const k of ITEM_FLAGS) if (spec[k] !== undefined) item[k] = spec[k] === true || spec[k] === 'true';
  for (const k of ['shape', 'mat', 'form', 'tone', ...Object.keys(ITEM_ENUMS)]) {
    if (spec[k] === undefined) continue;
    const allowed = enumFor(item.t, k);
    if (!allowed) refuse(k, 'not used by this type');
    else if (!allowed.includes(spec[k])) refuse(k, `must be one of ${allowed.join(', ')}`);
    else item[k] = spec[k];
  }
  if (spec.color !== undefined) {
    if (/^#[0-9a-f]{6}$/i.test(spec.color)) item.color = spec.color;
    else refuse('color', 'must be a #rrggbb hex color');
  }
  return refused;
}

/** Validates control points. Throws with a readable message on the first bad one. */
export function cleanPoints(pts, label = 'road') {
  if (!Array.isArray(pts) || pts.length < 2) throw new Error(`${label}: pts must have at least 2 [x, y, z, width] points`);
  return pts.map((p, i) => {
    const x = toNum(p?.[0]), y = toNum(p?.[1]);
    if (x === null || y === null) throw new Error(`${label}: point #${i} needs numeric x and y`);
    const w = toNum(p[3]);
    const out = [x, y, toNum(p[2]) ?? 0, w !== null && w > 0 ? w : 24];
    // Edge offsets and the sharp-corner flag are kept only when one of them says something.
    if (p.length > 4) { const more = Array.from({ length: Math.min(p.length, 11) - 4 }, (_, k) => toNum(p[4 + k]) ?? 0); if (more.some((v) => v)) out.push(...more); }
    return out;
  });
}

/** Keeps the features the editor can draw; notes the others in `issues`. */
export function cleanFeats(feats, featTable, issues, label = 'road') {
  const out = [];
  for (const f of Array.isArray(feats) ? feats : []) {
    const def = f && Object.hasOwn(featTable, f.t) ? featTable[f.t] : null;
    const a = toNum(f?.a), b = toNum(f?.b);
    if (!def) { issues.push(`${label}: unknown feature "${f?.t}" skipped`); continue; }
    if (a === null || b === null) { issues.push(`${label}: feature "${f.t}" skipped, it needs numeric a and b (meters along the road)`); continue; }
    const c = { ...f, a, b, h: toNum(f.h) ?? def.h ?? 0 };
    if (def.side) { c.w = toNum(f.w) ?? def.w; c.sd = ['both', 'left', 'right'].includes(f.sd) ? f.sd : 'both'; }
    if (def.fence) { c.sd = ['both', 'left', 'right'].includes(f.sd) ? f.sd : 'both'; c.on = f.on === 'verge' ? 'verge' : 'road'; }
    out.push(c);
  }
  return out;
}

export const MAP_MIN = 40;
export const MAP_MAX = 4000;

/** Map size in meters, or null when there is none (maps made before sizes existed have none). */
export function cleanSize(size) {
  const w = toNum(size?.w), h = toNum(size?.h);
  if (w === null || h === null || w <= 0 || h <= 0) return null;
  const fit = (v) => Math.round(Math.min(MAP_MAX, Math.max(MAP_MIN, v)));
  return { w: fit(w), h: fit(h) };
}

/**
 * Returns { doc, issues } with a document the renderer can always draw.
 * strict: throw on a broken road (MCP input). Otherwise drop only the broken part (files, autosave).
 */
export function normalizeDoc(raw, { kinds, feats, items, strict = false }) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) throw new Error('Map must be a JSON object');
  raw = fromRaceEdit(raw);
  const issues = [];
  const doc = { ...raw };
  const used = new Set();
  const pending = [];
  const claim = (o) => {
    const id = toNum(o.id);
    if (id !== null && id >= 0 && !used.has(id)) { used.add(id); o.id = id; } else pending.push(o);
  };

  doc.roads = [];
  (Array.isArray(raw.roads) ? raw.roads : []).forEach((r, i) => {
    const label = `road #${i}${r?.name ? ` "${r.name}"` : ''}`;
    try {
      if (!r || !Object.hasOwn(kinds, r.kind)) throw new Error(`${label}: unknown kind "${r?.kind}". Use one of ${Object.keys(kinds).join(', ')}`);
      const road = { ...r, name: String(r.name ?? ''), closed: !!r.closed, pts: cleanPoints(r.pts, label), feats: cleanFeats(r.feats, feats, issues, label) };
      for (const k of ['liq', 'lc', 'low', 'dmg', 'rim', 'deep']) if (road[k] !== undefined) { const v = road[k]; delete road[k]; for (const w of applyLiquid(road, { [k]: v })) issues.push(`${label}: ${w}`); }
      // Ends drawn to a point or round in older maps are straight now.
      for (const k of ['e0', 'e1']) if (road[k]?.one) delete road[k];
      claim(road);
      doc.roads.push(road);
    } catch (err) {
      if (strict) throw err;
      issues.push(err.message);
    }
  });
  const roadIds = new Set(doc.roads.filter((r) => !pending.includes(r)).map((r) => r.id));

  doc.items = [];
  (Array.isArray(raw.items) ? raw.items : []).forEach((src, i) => {
    if (!src || !Object.hasOwn(items, src.t)) { issues.push(`item #${i}: unknown type "${src?.t}" skipped`); return; }
    const def = items[src.t];
    const it = { ...src, x: toNum(src.x) ?? 0, y: toNum(src.y) ?? 0 };
    for (const k of ITEM_NUMBERS) {
      if (it[k] === undefined) continue;
      const n = toNum(it[k]);
      if (n !== null) it[k] = n;
      else {
        issues.push(`item #${i} (${src.t}): ${k} is not a number`);
        if (def[k] !== undefined) it[k] = def[k]; else delete it[k];
      }
    }
    if (it.form !== undefined && !(it.t === 'rock' && ROCK_FORMS.includes(it.form))) delete it.form;
    if (it.tone !== undefined && !(it.t === 'rock' && ROCK_TONES.includes(it.tone))) delete it.tone;
    if (it.size === undefined) it.size = def.size;
    if (it.rot === undefined) it.rot = 0;
    if (it.r !== undefined) {
      it.r = toNum(it.r);
      if (it.r === null || !roadIds.has(it.r)) { delete it.r; delete it.s; delete it.side; issues.push(`item #${i} (${src.t}): its road does not exist, item detached`); }
      else { it.s ??= 0; it.side ??= 0; }
    }
    claim(it);
    doc.items.push(it);
  });
  for (const r of doc.roads) for (const f of r.feats) claim(f);

  // Groups: an object belongs to at most one, and only to one that is on the list.
  const groups = new Map();
  for (const g of Array.isArray(raw.groups) ? raw.groups : []) { const id = toNum(g?.id); if (id !== null && id > 0 && !groups.has(id)) groups.set(id, { id, name: String(g.name ?? '') }); }
  for (const o of [...doc.roads, ...doc.items]) if (o.grp !== undefined && !groups.has(o.grp)) delete o.grp;
  // A parent must exist, and nobody can hang on something that hangs on them.
  const byId = new Map([...doc.roads, ...doc.items].map((o) => [o.id, o]));
  for (const o of byId.values()) {
    if (o.par === undefined) continue;
    let p = byId.get(o.par), n = 0;
    while (p && p !== o && n++ < byId.size) p = byId.get(p.par);
    if (p || !byId.has(o.par)) delete o.par;
  }
  for (const o of byId.values()) for (const k of ['hide', 'lock', 'gnd', 'air']) if (o[k] !== undefined && o[k] !== true) delete o[k];
  if (doc.dpar !== undefined && !byId.has(doc.dpar)) delete doc.dpar;
  for (const i of doc.items) if (i.flat !== undefined && (i.t !== 'cam_pin' || i.flat !== true)) delete i.flat;
  if (groups.size) doc.groups = [...groups.values()]; else delete doc.groups;

  let next = Math.max(toNum(raw.next) ?? 1, ...[...used].map((n) => Math.floor(n) + 1), 1);
  for (const o of pending) o.id = next++;
  doc.next = next;
  const size = cleanSize(raw.size);
  if (size) doc.size = size;
  else {
    delete doc.size;
    if (raw.size != null) issues.push('size must be { w, h } in meters, ignored');
  }
  doc.name = String(raw.name ?? '');
  doc.laps = Math.max(1, Math.round(toNum(raw.laps) ?? 1));
  return { doc, issues };
}
