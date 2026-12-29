/** The settings window: language and what is shown, keys, and the link to AI programs. */
import { comboOf, comboText, isFixed, isModKey } from './keys.js';

export function createSettings(C) {
  const { $, esc, t, KEYS } = C;
  let tab = 'general', query = '', rec = null, space = false;
  const TABS = ['general', 'keys', 'mcp'];
  const isOpen = () => !$('set-modal').hidden;

  function open(which = tab) {
    C.closeMenus();
    tab = TABS.includes(which) ? which : 'general';
    $('set-modal').hidden = false;
    render();
    if (tab === 'mcp') C.loadMcp();
    if (tab === 'keys') $('key-filter')?.focus();
  }
  function close() { stopRec(); $('set-modal').hidden = true; C.focusMap(); }

  function render() {
    const L = t();
    $('set-title').textContent = L.settingsTitle;
    $('set-x').title = L.winClose;
    for (const b of document.querySelectorAll('[data-settab]')) {
      const on = b.dataset.settab === tab;
      b.classList.toggle('on', on);
      b.setAttribute('aria-selected', String(on));
      b.firstElementChild.textContent = L.setTabs[b.dataset.settab];
    }
    for (const k of TABS) $('set-' + k).hidden = k !== tab;
    for (const b of document.querySelectorAll('[data-setfoot]')) b.hidden = b.dataset.setfoot !== tab;
    $('keys-reset').textContent = L.keysResetAll;
    $('keys-reset').disabled = !KEYS.anyChanged();
    $('set-foot').hidden = tab === 'general';
    if (tab === 'general') renderGeneral();
    if (tab === 'keys') renderKeys();
    if (tab === 'mcp') C.renderMcp();
  }

  function renderGeneral() {
    const L = t();
    $('set-show').innerHTML = C.overlays().map((o) => `<label class="set-row"><span>${esc(o.label)}</span><input type="checkbox" data-show="${o.key}"${o.on ? ' checked' : ''}></label>`).join('');
    for (const i of $('set-show').querySelectorAll('[data-show]')) i.onchange = () => C.setOverlay(i.dataset.show, i.checked);
    $('set-lang-h').textContent = L.setLanguage;
    $('set-show-h').textContent = L.displayHeading;
  }

  const mouse = () => t().mouseNames;
  function renderKeys() {
    const L = t(), host = $('key-list'), q = query.trim().toLowerCase();
    $('key-filter').placeholder = L.keysFilter;
    $('keys-hint').textContent = L.keysHint;
    let h = '', group = '';
    for (const a of KEYS.actions) {
      const name = a.label(L), g = L.keyGroups[a.group], list = KEYS.list(a.id);
      if (q && !`${name} ${g} ${list.map((c) => comboText(c, mouse())).join(' ')}`.toLowerCase().includes(q)) continue;
      if (a.group !== group) { h += `<h4>${esc(g)}</h4>`; group = a.group; }
      const on = rec?.id === a.id;
      h += `<div class="key-row${on ? ' rec' : ''}" data-kid="${a.id}"><span class="key-name">${esc(name)}</span><span class="key-set">`;
      if (on && rec.clash) {
        h += `<span class="key-ask">${esc(L.keyClash(comboText(rec.combo, mouse()), KEYS.by.get(rec.clash).label(L)))}</span><button type="button" class="btn small primary" data-kact="take">${esc(L.keyTake)}</button><button type="button" class="btn small" data-kact="stop">${esc(L.btnCancel)}</button>`;
      } else if (on) h += `<span class="key-wait" data-kpad>${esc(rec.note || (a.ctx === 'mouse' ? L.keyWaitMouse : L.keyWait))}</span>`;
      else {
        h += list.map((c) => `<span class="key-chip"><button type="button" data-kact="edit" data-c="${esc(c)}" title="${esc(L.keyChange)}">${esc(comboText(c, mouse()))}</button><button type="button" class="x" data-kact="drop" data-c="${esc(c)}" title="${esc(L.keyDrop)}">×</button></span>`).join('') +
          `<button type="button" class="key-add" data-kact="add" title="${esc(L.keyAdd)}">+</button>` +
          `<button type="button" class="key-back" data-kact="reset" title="${esc(L.keyReset)}"${KEYS.changed(a.id) ? '' : ' hidden'}>↺</button>`;
      }
      h += '</span></div>';
    }
    const top = host.scrollTop;
    host.innerHTML = h || `<p class="insp-note">${esc(L.outlNoMatch)}</p>`;
    host.scrollTop = top;
    $('keys-reset').disabled = !KEYS.anyChanged();
  }

  function changed() { C.keysChanged(); renderKeys(); }
  function stopRec() { rec = null; space = false; }
  function take(combo) {
    const a = KEYS.by.get(rec.id), L = t(), single = a.ctx === 'fly' || a.ctx === 'points';
    if (single && combo.includes('+')) { rec.note = L.keySingle; renderKeys(); return; }
    if (isFixed(combo) || (a.ctx !== 'mouse') !== !/Mouse\d$/.test(combo)) { rec.note = L.keyFixed(comboText(combo, mouse())); renderKeys(); return; }
    const other = KEYS.find(combo, a.ctx);
    if (other && other !== a) { rec.combo = combo; rec.clash = other.id; renderKeys(); return; }
    KEYS.give(a.id, combo, rec.instead);
    stopRec(); changed();
  }
  function onKey(e) {
    if (!isOpen()) return;
    if (!rec) { if (e.code === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); close(); } return; }
    e.preventDefault(); e.stopImmediatePropagation();
    if (e.code === 'Escape') { stopRec(); renderKeys(); return; }
    if (rec.clash || isModKey(e.code)) return;
    if (KEYS.by.get(rec.id).ctx === 'mouse') { if (e.code === 'Space') space = true; return; }
    take(comboOf(e));
  }
  function onClick(e) {
    const b = e.target.closest('[data-kact]'), row = e.target.closest('[data-kid]');
    if (!b || !row) return;
    const id = row.dataset.kid, c = b.dataset.c;
    if (b.dataset.kact === 'drop') { KEYS.drop(id, c); changed(); }
    else if (b.dataset.kact === 'reset') { KEYS.reset(id); changed(); }
    else if (b.dataset.kact === 'take') { KEYS.give(id, rec.combo, rec.instead); stopRec(); changed(); }
    else if (b.dataset.kact === 'stop') { stopRec(); renderKeys(); }
    else { stopRec(); rec = { id, instead: b.dataset.kact === 'edit' ? c : null }; document.activeElement?.blur(); renderKeys(); }
  }

  function wire() {
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('keyup', (e) => { if (rec && e.code === 'Space') { space = false; e.preventDefault(); } }, true);
    $('set-x').onclick = close;
    $('set-modal').addEventListener('pointerdown', (e) => { if (e.target === $('set-modal')) close(); });
    for (const b of document.querySelectorAll('[data-settab]')) b.onclick = () => { stopRec(); open(b.dataset.settab); };
    $('key-filter').oninput = (e) => { query = e.target.value; stopRec(); renderKeys(); };
    $('key-list').addEventListener('click', onClick);
    $('key-list').addEventListener('pointerdown', (e) => {
      if (!rec || !e.target.closest('[data-kpad]') || KEYS.by.get(rec.id).ctx !== 'mouse') return;
      e.preventDefault();
      take(comboOf(e, 'Mouse' + e.button, space));
    });
    for (const n of ['contextmenu', 'auxclick', 'mousedown']) $('key-list').addEventListener(n, (e) => { if (e.button || n === 'contextmenu') e.preventDefault(); });
    $('keys-reset').onclick = () => { KEYS.resetAll(); stopRec(); changed(); };
  }
  return { open, close, isOpen, render, wire };
}
