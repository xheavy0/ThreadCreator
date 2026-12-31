/**
 * Keys and mouse buttons: which action answers to which combination, and what the person changed.
 * A combination is written with the physical key, so it works the same on a Georgian and an English layout:
 * "Ctrl+Shift+KeyG", "Numpad7", "Shift+Mouse0", "Space+Mouse0".
 */
const NAMES = {
  Escape: 'Esc', Delete: 'Del', Insert: 'Ins', Backspace: 'Backspace', Enter: 'Enter', Tab: 'Tab', Space: 'Space', Home: 'Home', End: 'End',
  PageUp: 'PgUp', PageDown: 'PgDn', ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→',
  Minus: '−', Equal: '+', BracketLeft: '[', BracketRight: ']', Semicolon: ';', Quote: "'", Backquote: '`', Backslash: '\\', IntlBackslash: '\\',
  Comma: ',', Period: '.', Slash: '/',
  NumpadAdd: 'Num +', NumpadSubtract: 'Num −', NumpadMultiply: 'Num *', NumpadDivide: 'Num /', NumpadDecimal: 'Num .', NumpadEnter: 'Num Enter',
};
const MOD_KEYS = new Set(['ControlLeft', 'ControlRight', 'AltLeft', 'AltRight', 'ShiftLeft', 'ShiftRight', 'MetaLeft', 'MetaRight', 'CapsLock', 'NumLock', 'ContextMenu', '']);
/** These always mean the same, so they cannot be given away. */
const FIXED = [/^(Shift\+)?(Escape|Enter|NumpadEnter|Space)$/, /^(Shift\+)?Arrow/, /^Alt\+Digit[1-9]$/, /^Alt\+F4$/, /^(Ctrl\+)?Mouse0$/, /^Key[XYZ]$/];

export const isModKey = (code) => MOD_KEYS.has(code);
export const comboOf = (e, key = e.code, space = false) =>
  (e.ctrlKey || e.metaKey ? 'Ctrl+' : '') + (e.altKey ? 'Alt+' : '') + (e.shiftKey ? 'Shift+' : '') + (space ? 'Space+' : '') + key;
export const isFixed = (combo) => FIXED.some((r) => r.test(combo));

export function comboText(combo, mouse) {
  return combo.split('+').map((p) => {
    if (NAMES[p]) return NAMES[p];
    const m = /^(?:Key|Digit)(.)$/.exec(p);
    if (m) return m[1];
    if (p.startsWith('Numpad')) return 'Num ' + p.slice(6);
    if (p.startsWith('Mouse')) return mouse?.[+p.slice(5)] || p;
    return p;
  }).join('+');
}

/** Why an action cannot have a combination ('mouse', 'noMouse', 'single', 'fixed'), or null when it can. */
export function refusal(a, combo) {
  if (a.def.includes(combo)) return null;
  const m = /Mouse\d$/.test(combo);
  if (m !== (a.ctx === 'mouse')) return m ? 'noMouse' : 'mouse';
  if ((a.ctx === 'fly' || a.ctx === 'points') && combo.includes('+')) return 'single';
  return isFixed(combo) || (!m && combo.includes('Space+')) ? 'fixed' : null;
}

/* ---- Key scripts: a text file with a line for each action, "edit.dup = Ctrl+D, Shift+D". They only name keys, nothing in them runs. ---- */
const MAX_KEYS = 6;
const MOD_WORDS = { ctrl: 'Ctrl', control: 'Ctrl', cmd: 'Ctrl', alt: 'Alt', option: 'Alt', shift: 'Shift', space: 'Space' };
const MOUSE_WORDS = ['LMB', 'MMB', 'RMB'];
const WORDS = new Map([['num-', 'NumpadSubtract'], ['-', 'Minus'], ['=', 'Equal'], ['plus', 'Equal'], ['up', 'ArrowUp'], ['down', 'ArrowDown'], ['left', 'ArrowLeft'], ['right', 'ArrowRight']]);
for (const [code, name] of Object.entries(NAMES)) for (const w of [code, name]) { const k = w.toLowerCase().replace(/\s/g, ''); if (!WORDS.has(k)) WORDS.set(k, code); }
MOUSE_WORDS.forEach((w, i) => WORDS.set(w.toLowerCase(), 'Mouse' + i));

function codeOf(word) {
  const w = word.toLowerCase().replace(/\s/g, '');
  if (WORDS.has(w)) return WORDS.get(w);
  let m;
  if ((m = /^(?:key)?([a-z])$/.exec(w))) return 'Key' + m[1].toUpperCase();
  if ((m = /^(?:digit)?(\d)$/.exec(w))) return 'Digit' + m[1];
  if ((m = /^num(?:pad)?(\d)$/.exec(w))) return 'Numpad' + m[1];
  if ((m = /^mouse([0-4])$/.exec(w))) return 'Mouse' + m[1];
  if ((m = /^f([1-9]|1\d|2[0-4])$/.exec(w))) return 'F' + m[1];
  return null;
}
/** "ctrl + d" → "Ctrl+KeyD"; null when there is no such key. */
export function readCombo(text) {
  // A plus joins the parts and is a key as well: "Num +", "Ctrl++".
  const parts = text.trim().replace(/\bnum\s*\+$/i, 'NumpadAdd').replace(/(^|\+\s*)\+$/, '$1Equal').split('+'), key = codeOf(parts.pop());
  const mods = parts.map((p) => MOD_WORDS[p.trim().toLowerCase()]);
  if (!key || mods.includes(undefined)) return null;
  return ['Ctrl', 'Alt', 'Shift', 'Space'].filter((m) => mods.includes(m)).map((m) => m + '+').join('') + key;
}
/** The way a combination is written in a script; readCombo understands it. */
export const writeCombo = (combo) => combo.split('+').map((p) => (p.startsWith('Mouse') && MOUSE_WORDS[+p.slice(5)]) || p.replace(/^(Key|Digit)(?=.$)/, '').replace(/^Numpad(?=\d$)/, 'Num')).join('+');

/** Lines of a script, or the entries of a JSON file: [{ line, id, keys: [text] }]; what could not be read is in `bad`. */
function readScript(text) {
  const rows = [], bad = [], s = text.replace(/^\uFEFF/, '');
  // A comma parts the keys and is a key as well: "Ctrl+,".
  const split = (v) => (/^\s*(none\s*)?$/i.test(v) ? [] : v.replace(/(^|\+)\s*,(?=\s*(,|$))/g, '$1Comma').split(',').map((k) => k.trim()).filter(Boolean));
  if (/^\s*\{/.test(s)) {
    try {
      const o = JSON.parse(s);
      for (const [id, v] of Object.entries(o.keys && typeof o.keys === 'object' ? o.keys : o)) rows.push({ line: 0, id, keys: Array.isArray(v) ? v.map(String) : split(String(v ?? '')) });
    } catch { bad.push({ line: 0, why: 'json', what: '' }); }
    return { rows, bad };
  }
  s.split(/\r\n|\r|\n/).forEach((raw, i) => {
    const l = raw.replace(/(^|\s)(#|\/\/).*$/, '').trim(), m = /^([\w.]+)\s*[=:]\s*(.*)$/.exec(l);
    if (m) rows.push({ line: i + 1, id: m[1], keys: split(m[2]) });
    else if (l) bad.push({ line: i + 1, why: 'line', what: l.slice(0, 60) });
  });
  return { rows, bad };
}

/** actions: [{ id, ctx, def: [combinations], run, … }]; store: { read(), write(object) }. */
export function createKeys(actions, store) {
  const by = new Map(actions.map((a) => [a.id, a]));
  let own = {};
  const clean = (o) => {
    const out = {};
    for (const [id, l] of Object.entries(o && typeof o === 'object' ? o : {})) if (by.has(id) && Array.isArray(l)) out[id] = l.filter((c) => typeof c === 'string' && c && !isFixed(c)).slice(0, MAX_KEYS);
    return out;
  };
  try { own = clean(store.read()); } catch {}
  const list = (id) => own[id] ?? by.get(id)?.def ?? [];
  let index = null;
  const build = () => {
    index = new Map();
    for (const a of actions) for (const c of list(a.id)) if (!index.has(a.ctx + ' ' + c)) index.set(a.ctx + ' ' + c, a);
    return index;
  };
  const save = () => { index = null; try { store.write(own); } catch {} };
  const same = (a, b) => a.length === b.length && a.every((v, i) => v === b[i]);
  const put = (id, l) => { if (same(l, by.get(id).def)) delete own[id]; else own[id] = l; };
  return {
    actions, by, list,
    find: (combo, ctx = 'main') => (index || build()).get(ctx + ' ' + combo) || null,
    changed: (id) => !!own[id],
    anyChanged: () => Object.keys(own).length > 0,
    /** Gives a combination to an action, and takes it from whoever had it in the same place. */
    give(id, combo, instead = null) {
      const a = by.get(id);
      for (const b of actions) if (b !== a && b.ctx === a.ctx && list(b.id).includes(combo)) put(b.id, list(b.id).filter((c) => c !== combo));
      const l = list(id).filter((c) => c !== combo), i = instead ? l.indexOf(instead) : -1;
      if (i >= 0) l[i] = combo; else l.push(combo);
      put(id, l);
      save();
    },
    drop(id, combo) { put(id, list(id).filter((c) => c !== combo)); save(); },
    reset(id) {
      delete own[id];
      // What comes back may be in use by now: the action that is reset wins.
      for (const c of by.get(id).def) for (const b of actions) if (b.id !== id && b.ctx === by.get(id).ctx && own[b.id]?.includes(c)) put(b.id, own[b.id].filter((x) => x !== c));
      save();
    },
    resetAll() { own = {}; save(); },
    /**
     * Takes the keys a script names. Actions it does not name keep theirs, except a key that the script gives to another action.
     * Returns { changed: [ids], bad: [{ line, why, what }], taken: [{ combo, from, to }], undo }.
     */
    importScript(text) {
      const { rows, bad } = readScript(text), before = own, was = new Map(actions.map((a) => [a, list(a.id)]));
      const ids = new Map(actions.map((a) => [a.id.toLowerCase(), a])), next = new Map(), held = new Map(), taken = [];
      for (const { line, id, keys } of rows) {
        const a = ids.get(id.toLowerCase());
        if (!a) { bad.push({ line, why: 'action', what: id }); continue; }
        const l = next.get(a) ?? [];
        for (const k of keys) {
          const c = readCombo(k), spot = a.ctx + ' ' + c, other = held.get(spot);
          const why = !c ? 'key' : refusal(a, c) || (other && other !== a ? 'twice' : l.length >= MAX_KEYS && !l.includes(c) ? 'many' : null);
          if (why) { bad.push({ line, why, what: k, id: a.id, other: other?.id }); continue; }
          held.set(spot, a);
          if (!l.includes(c)) l.push(c);
        }
        // A line with nothing but mistakes changes nothing; an empty one takes the keys away.
        if (l.length || !keys.length) next.set(a, l);
      }
      own = {};
      for (const a of actions) put(a.id, next.get(a) ?? was.get(a).filter((c) => {
        const to = held.get(a.ctx + ' ' + c);
        if (to && to !== a) taken.push({ combo: c, from: a.id, to: to.id });
        return !to || to === a;
      }));
      const changed = actions.filter((a) => !same(was.get(a), list(a.id))).map((a) => a.id);
      if (changed.length) save(); else own = before;
      return { changed, taken, bad: bad.sort((a, b) => a.line - b.line), undo() { own = before; save(); } };
    },
    /** Every action with its present keys, ready to be edited and read back. head: lines of text on top; group and label name things. */
    exportScript(head, group, label) {
      const out = head.map((l) => ('# ' + l).trim()), wide = Math.max(...actions.map((a) => a.id.length));
      let g = null;
      for (const a of actions) {
        if (a.group !== g) { g = a.group; out.push('', '# ---- ' + group(g) + ' ----'); }
        out.push((a.id.padEnd(wide) + ' = ' + (list(a.id).map(writeCombo).join(', ') || 'none')).padEnd(wide + 32) + ' # ' + label(a));
      }
      return out.join('\r\n') + '\r\n';
    },
    text: (id, mouse) => (list(id)[0] ? comboText(list(id)[0], mouse) : ''),
  };
}
