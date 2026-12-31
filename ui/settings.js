/** The settings window: language and what is shown, keys, and the link to AI programs. */
import { comboOf, comboText, isModKey, refusal } from './keys.js';

export function createSettings(C) {
  const { $, esc, t, KEYS } = C;
  let tab = 'general', query = '', rec = null, space = false, report = null;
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
  function close() { stopRec(); report = null; $('set-modal').hidden = true; C.focusMap(); }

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
    $('keys-import').textContent = L.keysImport; $('keys-import').title = L.keysImportTip;
    $('keys-export').textContent = L.keysExport; $('keys-export').title = L.keysExportTip;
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
    renderReport();
    let h = '', group = '';
    for (const a of KEYS.actions) {
      const name = a.label(L), g = L.keyGroups[a.group], list = KEYS.list(a.id);
      if (q && !`${name} ${g} ${a.id} ${list.map((c) => comboText(c, mouse())).join(' ')}`.toLowerCase().includes(q)) continue;
      if (a.group !== group) { h += `<h4>${esc(g)}</h4>`; group = a.group; }
      const on = rec?.id === a.id;
      h += `<div class="key-row${on ? ' rec' : ''}" data-kid="${a.id}"><span class="key-name" title="${esc(a.id)}">${esc(name)}</span><span class="key-set">`;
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

  /* ---- key scripts ---- */
  const nameOf = (id) => KEYS.by.get(id)?.label(t()) ?? id;
  /** What an import did: how many actions changed, which keys moved, which lines were not understood. */
  function renderReport() {
    const L = t(), host = $('keys-report');
    host.hidden = !report;
    if (!report) { host.innerHTML = ''; return; }
    const rows = [
      ...report.bad.map((b) => `<li class="bad">${esc((b.line ? L.keysLine(b.line) : b.id ? b.id + ': ' : '') + L.keysWhy[b.why](b.what, b.other && nameOf(b.other)))}</li>`),
      ...report.taken.map((k) => `<li>${esc(L.keysTaken(comboText(k.combo, mouse()), nameOf(k.from), nameOf(k.to)))}</li>`),
    ];
    host.innerHTML = `<div class="key-report-h"><b>${esc(L.keysImported(report.name, report.changed.length))}</b>` +
      (report.changed.length ? `<button type="button" class="btn small" data-krep="undo">${esc(L.keysUndo)}</button>` : '') +
      `<button type="button" class="key-back" data-krep="hide" title="${esc(L.winClose)}">×</button></div>` + (rows.length ? `<ul>${rows.join('')}</ul>` : '');
  }
  async function importFile() {
    // text is null when the file is too large to be a key script.
    const f = await C.pickKeys();
    if (!f) return;
    stopRec();
    report = { name: f.name, ...(f.text === null ? { changed: [], taken: [], bad: [{ line: 0, why: 'big', what: '' }] } : KEYS.importScript(f.text)) };
    changed();
  }
  async function exportFile() {
    const L = t();
    await C.saveKeys(KEYS.exportScript(L.keysFileHead, (g) => L.keyGroups[g], (a) => a.label(L)));
  }

  function changed() { C.keysChanged(); renderKeys(); }
  /** After a change by hand the import cannot be taken back any more without losing that change. */
  function edited() { report = null; changed(); }
  function stopRec() { rec = null; space = false; }
  function take(combo) {
    const a = KEYS.by.get(rec.id), L = t(), why = refusal(a, combo);
    if (why) { rec.note = why === 'single' ? L.keySingle : L.keyFixed(comboText(combo, mouse())); renderKeys(); return; }
    const other = KEYS.find(combo, a.ctx);
    if (other && other !== a) { rec.combo = combo; rec.clash = other.id; renderKeys(); return; }
    KEYS.give(a.id, combo, rec.instead);
    stopRec(); edited();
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
    if (b.dataset.kact === 'drop') { KEYS.drop(id, c); edited(); }
    else if (b.dataset.kact === 'reset') { KEYS.reset(id); edited(); }
    else if (b.dataset.kact === 'take') { KEYS.give(id, rec.combo, rec.instead); stopRec(); edited(); }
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
    $('keys-reset').onclick = () => { KEYS.resetAll(); stopRec(); edited(); };
    $('keys-import').onclick = () => importFile().catch((err) => C.fail(err));
    $('keys-export').onclick = () => exportFile().catch((err) => C.fail(err));
    $('keys-report').addEventListener('click', (e) => {
      const what = e.target.closest('[data-krep]')?.dataset.krep;
      if (!what) return;
      if (what === 'undo') report.undo();
      report = null; stopRec(); changed();
    });
  }
  return { open, close, isOpen, render, wire };
}
