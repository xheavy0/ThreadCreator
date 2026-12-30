// Maps drawn in RaceEdit, the CyberLands track editor. It writes the same roads, but calls a few things differently,
// and those are translated here, so that such a map opens without losing anything.
// Pure module without DOM access, so it can be tested directly in Node.

/** Simple buildings of RaceEdit and the greybox shape each of them is here. */
export const RACE_BLOCKS = { bcube: 'box', bcone: 'cone', bdome: 'dome', bcyl: 'cyl', bcap: 'cap' };
const BLOCK_COLOR = '#c9b99b';
const num = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : null);

function common(o) {
  if (o.pa !== undefined) { if (o.par === undefined && num(o.pa) > 0) o.par = o.pa; delete o.pa; }
  for (const k of ['hide', 'lock', 'gnd']) if (o[k] !== undefined) { if (o[k]) o[k] = true; else delete o[k]; }
  return o;
}
function road(src) {
  const r = common({ ...src });
  // A lifted square hangs in the air there unless the ground was told to come along; here it is the other way round.
  if (r.lift !== undefined) { if (num(r.lift) > 0 && !r.gnd) r.air = true; delete r.lift; }
  delete r.gnd;
  return r;
}
function item(src) {
  const i = common({ ...src });
  if (i.name !== undefined) { if (i.title === undefined && i.name) i.title = String(i.name); delete i.name; }
  if (i.z !== undefined) { if (i.zOff === undefined && num(i.z)) i.zOff = i.z; delete i.z; }
  if (i.t === 'group' && !num(i.size)) i.size = 28;
  if (Object.hasOwn(RACE_BLOCKS, i.t)) {
    const w = num(i.size) || 20;
    i.d = i.t === 'bcube' ? num(i.w) || w : w; i.w = w; i.h = num(i.h) ?? 20;
    i.shape = RACE_BLOCKS[i.t]; i.color ??= BLOCK_COLOR; i.destructible ??= false; i.t = 'blockout';
  }
  return i;
}
/** Returns the map in the words of this editor. A map that was made here comes back as it is. */
export function fromRaceEdit(raw) {
  if (!raw || !Array.isArray(raw.roads) || !Array.isArray(raw.items)) return raw;
  const obj = (o) => o && typeof o === 'object' && !Array.isArray(o);
  const out = { ...raw, roads: raw.roads.map((r) => (obj(r) ? road(r) : r)), items: raw.items.map((i) => (obj(i) ? item(i) : i)) };
  // One list from top to bottom there, the order of the roads and of the objects themselves here.
  if (Array.isArray(raw.order)) {
    const at = new Map(raw.order.map((id, n) => [id, n])), by = (a, b) => (at.get(a?.id) ?? 1e9) - (at.get(b?.id) ?? 1e9);
    out.roads.sort(by); out.items.sort(by);
    delete out.order;
  }
  return out;
}
