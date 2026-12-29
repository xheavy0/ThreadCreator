// Threadbot-inspired floating button tooltip portal.
// Renders outside clipping/scroll containers, suppresses native OS title popups,
// supports fast neighbor switching (60ms) and rich preview cards for sidebar tool buttons.

let active = null;
let originalTitle = '';
let timer = 0;
let switchUntil = 0;
let tip = null;
let detached = null;

export function hideTip() {
  clearTimeout(timer);
  detached?.disconnect();
  if (tip?.isConnected) {
    switchUntil = performance.now() + 350;
  }
  tip?.remove();
  tip?.replaceChildren();
  if (active && originalTitle && !active.hasAttribute('title')) {
    active.title = originalTitle;
  }
  active = null;
  originalTitle = '';
}

function buildTipContent(box, button) {
  const tipTitle = button.dataset.tipTitle;
  const tipDesc = button.dataset.tipDesc;
  const tipKey = button.dataset.tipKey;

  if (tipTitle && tipDesc) {
    box.className = 'rail-tip tool-tip';
    const head = document.createElement('div');
    head.className = 'tool-tip-head';
    const strong = document.createElement('strong');
    strong.textContent = tipTitle;
    head.append(strong);
    if (tipKey) {
      const kbd = document.createElement('kbd');
      kbd.textContent = tipKey;
      head.append(kbd);
    }
    const desc = document.createElement('div');
    desc.className = 'tool-tip-desc';
    desc.textContent = tipDesc;
    box.append(head, desc);
    return { rich: true, ok: true };
  }

  const label = originalTitle || button.getAttribute('aria-label') || '';
  if (!label) return { rich: false, ok: false };

  box.className = 'rail-tip';
  if (tipKey) {
    const span = document.createElement('span');
    span.textContent = label;
    const kbd = document.createElement('kbd');
    kbd.textContent = tipKey;
    box.append(span, kbd);
  } else {
    box.textContent = label;
  }
  return { rich: false, ok: true };
}

function showTip(button) {
  if (active === button) return;
  hideTip();
  if (button.matches('[aria-expanded="true"], [data-no-tip]')) return;

  const hasRich = Boolean(button.dataset.tipTitle && button.dataset.tipDesc);
  const name = button.title || button.getAttribute('aria-label');
  if (!hasRich && !name) return;

  active = button;
  originalTitle = button.title;
  if (originalTitle) button.removeAttribute('title');

  const isSidebarTool = button.matches('#left [data-t]');
  const delay = performance.now() < switchUntil ? 60 : 240;

  timer = window.setTimeout(() => {
    if (!button.isConnected || !button.getClientRects().length || button.matches('[aria-expanded="true"]')) {
      return hideTip();
    }
    if (button.title) {
      originalTitle = button.title;
      button.removeAttribute('title');
    }

    tip ??= document.createElement('div');
    tip.replaceChildren();
    tip.setAttribute('role', 'tooltip');

    const { rich, ok } = buildTipContent(tip, button);
    if (!ok) return hideTip();

    document.body.append(tip);
    const r = button.getBoundingClientRect();
    const w = tip.offsetWidth;
    const h = tip.offsetHeight;

    let left;
    let top;
    if ((isSidebarTool || rich) && r.right + w + 18 <= window.innerWidth) {
      left = r.right + 10;
      top = r.top + (r.height - h) / 2;
    } else if (button.closest('#zoom') && r.left - w - 14 >= 8) {
      left = r.left - w - 10;
      top = r.top + (r.height - h) / 2;
    } else {
      left = r.left + (r.width - w) / 2;
      top = r.top >= h + 16 ? r.top - h - 8 : r.bottom + 8;
    }

    tip.style.left = Math.max(8, Math.min(left, window.innerWidth - w - 8)) + 'px';
    tip.style.top = Math.max(8, Math.min(top, window.innerHeight - h - 8)) + 'px';

    detached ??= new MutationObserver(() => {
      if (!active?.isConnected) hideTip();
    });
    detached.observe(document.body, { subtree: true, childList: true });
  }, delay);
}

export function installTooltips() {
  document.addEventListener('pointerover', (e) => {
    const button = e.target instanceof Element ? e.target.closest('button') : null;
    if (button && e.pointerType !== 'touch' && !e.buttons) {
      showTip(button);
    }
  });

  document.addEventListener('focusin', (e) => {
    if (e.target instanceof HTMLButtonElement && e.target.matches(':focus-visible')) {
      showTip(e.target);
    }
  });

  const leave = (e) => {
    if (active?.contains(e.target) && !(e.relatedTarget instanceof Node && active.contains(e.relatedTarget))) {
      hideTip();
    }
  };
  document.addEventListener('pointerout', leave);
  document.addEventListener('focusout', leave);

  for (const type of ['pointerdown', 'pointercancel', 'dragstart', 'scroll', 'keydown']) {
    document.addEventListener(type, hideTip, true);
  }
  window.addEventListener('blur', hideTip);
  window.addEventListener('resize', hideTip);
}
