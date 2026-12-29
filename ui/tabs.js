/** Several projects open at once, each in its own tab with its own changes, undo steps, file and view. */
export function createTabs(C) {
  const { $, esc, t } = C;
  let list = [{ id: 1, name: '' }], on = 1, next = 2;
  const cur = () => list.find((q) => q.id === on);
  const dirty = (q) => q.last !== q.saved;

  const stash = () => Object.assign(cur(), C.grab());
  function show(q) { on = q.id; C.put(q); render(); keep(true); }

  function go(id) {
    const q = list.find((x) => x.id === id);
    if (!q || id === on || C.busy()) return;
    endRename();
    stash();
    show(q);
  }
  /** Opens a map in a new tab. A map nobody has touched yet gives its tab away. */
  function open(doc, { file = null, clean = false, always = false } = {}) {
    endRename();
    const have = file && list.find((q) => (q.id === on ? C.grab().file : q.file) === file);
    if (have) { go(have.id); return false; }
    stash();
    const old = cur(), q = { id: next++, last: typeof doc === 'string' ? doc : JSON.stringify(doc), hist: [], fut: [], saved: clean ? null : '', file, look: null, sel: null };
    if (!always && C.empty(old.last) && !old.hist.length && !old.file) list[list.indexOf(old)] = q;
    else list.splice(list.indexOf(old) + 1, 0, q);
    show(q);
    return true;
  }
  async function close(id = on) {
    if (C.busy()) return;
    endRename();
    if (id === on) stash();
    const q = list.find((x) => x.id === id);
    if (!q) return;
    if (dirty(q) && !C.empty(q.last)) {
      if (id !== on) go(id);
      const a = await C.ask(q.name);
      if (!a) return;
      if (a === 'save') { await C.save(); stash(); if (dirty(q)) return; }
    }
    const i = list.indexOf(q);
    if (i < 0) return;
    if (list.length === 1) list.push({ id: next++, last: C.blank(t().defaultTrackName), hist: [], fut: [], saved: null, file: null, look: null, sel: null });
    list.splice(i, 1);
    if (id === on) show(list[Math.min(i, list.length - 1)]); else { render(); keep(true); }
  }
  const step = (d) => { const i = list.findIndex((q) => q.id === on); go(list[(i + d + list.length) % list.length].id); };

  /** The strip in the title bar. The name of the open project is a field, the others are buttons. */
  function render() {
    const L = t(), el = $('tabs'), box = $('name-box'), used = new Set();
    let prev = null;
    for (const q of list) {
      let n = el.querySelector(`[data-tab="${q.id}"]`);
      if (!n) {
        n = document.createElement('div');
        n.className = 'tab'; n.dataset.tab = q.id;
        n.innerHTML = '<button type="button" class="tab-go" role="tab"><span class="tab-name"></span><span class="dirty-dot"></span></button><button type="button" class="tab-x">×</button>';
        n.querySelector('.tab-go').onclick = () => go(q.id);
        n.querySelector('.tab-x').onclick = () => close(q.id);
        n.onauxclick = (e) => { if (e.button === 1) { e.preventDefault(); close(q.id); } };
        n.onmousedown = (e) => { if (e.button === 1) e.preventDefault(); };
        n.ondblclick = (e) => { if (!e.target.closest('.tab-x')) rename(q.id); };
        n.oncontextmenu = (e) => { e.preventDefault(); menu(q.id, e.clientX, e.clientY); };
      }
      used.add(n);
      const act = q.id === on;
      n.classList.toggle('on', act);
      n.querySelector('.tab-go').hidden = act;
      n.querySelector('.tab-go').setAttribute('aria-selected', String(act));
      n.querySelector('.tab-x').title = L.tabClose;
      if (act) { if (box.parentNode !== n) n.prepend(box); }
      else {
        n.querySelector('.tab-name').textContent = q.name || L.defaultTrackName;
        n.querySelector('.tab-go .dirty-dot').classList.toggle('on', dirty(q));
        n.title = q.file || q.name || '';
      }
      if (prev ? prev.nextSibling !== n : el.firstChild !== n) el.insertBefore(n, prev ? prev.nextSibling : el.firstChild);
      prev = n;
    }
    for (const n of [...el.children]) if (!used.has(n)) n.remove();
    rolls();
    if (!drag) reveal();
  }
  const reveal = () => $('tabs').querySelector('.tab.on')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  /** The two arrows appear when the tabs do not fit. */
  function rolls() {
    const el = $('tabs'), more = el.scrollWidth > el.clientWidth + 1;
    $('tabs-l').hidden = $('tabs-r').hidden = !more;
  }

  /** The name is typed right on the tab. */
  let endRename = () => {};
  function rename(id = on) {
    if (id !== on) go(id);
    if (id !== on) return;
    const i = $('name'), box = $('name-box'), was = i.value;
    i.readOnly = false; box.classList.add('edit'); i.focus(); i.select();
    endRename = () => {
      endRename = () => {};
      i.onblur = i.onkeydown = null; i.readOnly = true; box.classList.remove('edit');
      C.name(i.value.trim() || was);
      if (document.activeElement === i) i.blur();
      render();
    };
    i.onblur = () => endRename();
    i.onkeydown = (e) => {
      e.stopPropagation();
      if (e.code === 'Escape') i.value = was;
      if (e.code === 'Escape' || e.code === 'Enter' || e.code === 'NumpadEnter') { e.preventDefault(); endRename(); C.focusMap(); }
    };
  }
  function add() { open(C.blank(freeName()), { always: true, clean: true }); }
  /** "New Map", "New Map 2", … */
  function freeName() {
    const base = t().defaultTrackName, used = new Set(list.map((q) => (q.id === on ? C.grab().name : q.name)));
    let n = 1;
    while (used.has(n > 1 ? `${base} ${n}` : base)) n++;
    return n > 1 ? `${base} ${n}` : base;
  }
  function duplicate(id) {
    if (id !== on) go(id);
    stash();
    const d = JSON.parse(cur().last);
    d.name = t().tabCopyName(d.name);
    open(d, { always: true });
  }
  async function closeAll(but = 0) {
    for (const id of list.map((q) => q.id)) if (id !== but) { await close(id); if (list.some((q) => q.id === id)) return; }
  }
  function menu(id, x, y) {
    const L = t(), at = (f) => () => { if (id !== on) go(id); f(); };
    C.menu(x, y, [
      { label: L.tabNew, key: C.key('file.add'), run: add },
      { label: L.tabDup, run: () => duplicate(id) },
      { label: L.tabRename, run: () => rename(id) },
      '-',
      { label: L.btnSave, key: C.key('file.save'), run: at(C.save) },
      { label: L.menuSaveAs, key: C.key('file.saveAs'), run: at(C.saveAs) },
      '-',
      { label: L.tabClose, key: C.key('file.close'), run: () => close(id) },
      { label: L.tabCloseOthers, off: list.length < 2, run: () => closeAll(id) },
      { label: L.tabCloseAll, run: () => closeAll() },
    ]);
  }

  /** Pressing a tab opens it, dragging it changes the order. */
  let drag = null;
  function wire() {
    const el = $('tabs');
    el.addEventListener('pointerdown', (e) => {
      const n = e.target.closest('.tab');
      if (!n || e.button || e.target.closest('.tab-x') || (n.classList.contains('on') && $('name-box').classList.contains('edit'))) return;
      const id = +n.dataset.tab;
      go(id);
      if (id !== on) return;
      drag = { id, x: e.clientX, on: false, p: e.pointerId };
    });
    window.addEventListener('pointermove', (e) => {
      if (!drag || e.pointerId !== drag.p) return;
      if (!e.buttons) { stop(); return; }
      const n = el.querySelector(`[data-tab="${drag.id}"]`);
      if (!drag.on) { if (Math.abs(e.clientX - drag.x) < 6 || list.length < 2) return; drag.on = true; n.classList.add('drag'); }
      const i = list.findIndex((q) => q.id === drag.id), mid = (k) => { const r = el.children[k].getBoundingClientRect(); return r.left + r.width / 2; };
      let to = i;
      while (to > 0 && e.clientX < mid(to - 1)) to--;
      while (to < list.length - 1 && e.clientX > mid(to + 1)) to++;
      if (to !== i) { list.splice(to, 0, list.splice(i, 1)[0]); render(); }
      const r = el.getBoundingClientRect();
      if (e.clientX < r.left + 24) el.scrollLeft -= 12; else if (e.clientX > r.right - 24) el.scrollLeft += 12;
    });
    const stop = () => { if (!drag) return; el.querySelector('.tab.drag')?.classList.remove('drag'); const moved = drag.on; drag = null; if (moved) keep(true); };
    window.addEventListener('pointerup', stop);
    window.addEventListener('pointercancel', stop);
    el.addEventListener('wheel', (e) => { el.scrollLeft += e.deltaY || e.deltaX; e.preventDefault(); }, { passive: false });
    $('tabs-l').onclick = () => el.scrollBy({ left: -200, behavior: 'smooth' });
    $('tabs-r').onclick = () => el.scrollBy({ left: 200, behavior: 'smooth' });
    // The open tab stays in sight when the window or its own name changes size.
    const ro = new ResizeObserver(() => { rolls(); if (!drag) reveal(); });
    ro.observe(el.closest('.topbar')); ro.observe($('name-box'));
  }

  /** What is needed to open the same tabs next time. The open map itself is kept by the ordinary autosave. */
  let timer = 0;
  function keep(now = false) {
    clearTimeout(timer);
    const write = () => C.store(JSON.stringify({ v: 1, on: list.findIndex((q) => q.id === on), list: list.map((q) => (q.id === on ? { on: 1 } : { name: q.name, file: q.file || null, clean: !dirty(q), doc: q.last })) }));
    if (now) write(); else timer = setTimeout(write, 400);
  }
  /** Puts the tabs of the last time around the map that is already open. */
  function restore(raw) {
    let s = null;
    try { s = JSON.parse(raw); } catch {}
    if (s && Array.isArray(s.list) && s.list.length > 1 && s.list[s.on]?.on) {
      const me = cur();
      list = s.list.map((q, i) => (i === s.on ? me : C.valid(q.doc) ? { id: next++, name: q.name || '', last: q.doc, hist: [], fut: [], saved: q.clean ? q.doc : '', file: q.file, look: null, sel: null } : null)).filter(Boolean);
    }
    render();
  }
  wire();
  return { add, rename, duplicate, closeAll, go, open, close, step, render, restore, keep, names: () => list.map((q) => ({ id: q.id, name: q.id === on ? C.grab().name : q.name, active: q.id === on })), count: () => list.length, ids: () => list.map((q) => q.id), get on() { return on; } };
}
