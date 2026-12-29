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

/** actions: [{ id, ctx, def: [combinations], run, … }]; store: { read(), write(object) }. */
export function createKeys(actions, store) {
  const by = new Map(actions.map((a) => [a.id, a]));
  let own = {};
  const clean = (o) => {
    const out = {};
    for (const [id, l] of Object.entries(o && typeof o === 'object' ? o : {})) if (by.has(id) && Array.isArray(l)) out[id] = l.filter((c) => typeof c === 'string' && c && !isFixed(c)).slice(0, 6);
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
    text: (id, mouse) => (list(id)[0] ? comboText(list(id)[0], mouse) : ''),
  };
}
