'use strict';

/* The sidebar's width and whether it is shown. The store keeps both and holds the limits. */

(() => {
  const USUAL = 320;
  const NARROWEST = 240;
  const WIDEST = 420;
  const nav = $('nav');
  const edge = $('#side-edge');
  let side = { width: USUAL, hidden: false };

  function show() {
    document.documentElement.style.setProperty('--side-width', `${side.width}px`);
    nav.hidden = side.hidden;
    $('#show-side-place').hidden = !side.hidden;
    edge.setAttribute('aria-valuenow', String(side.width));
  }

  /** Shows the change at once and keeps it. Not keeping it changes nothing on the screen. */
  function change(next) {
    side = { width: Math.min(WIDEST, Math.max(NARROWEST, Math.round(next.width))), hidden: next.hidden };
    show();
    invoke('set_sidebar', { sidebar: side }).catch(() => {});
  }

  /** The keyboard moves to the other button when the one it was in disappears. */
  function toggle() {
    const lost = side.hidden ? document.activeElement === $('#show-side') : nav.contains(document.activeElement);
    change({ ...side, hidden: !side.hidden });
    if (lost) (side.hidden ? $('#show-side') : $('#hide-side')).focus();
  }

  edge.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return;
    event.preventDefault();
    edge.setPointerCapture(event.pointerId);
    document.body.classList.add('resizing');
    const startX = event.clientX;
    const startWidth = side.width;
    const move = (moved) => {
      side = { ...side, width: Math.min(WIDEST, Math.max(NARROWEST, Math.round(startWidth + moved.clientX - startX))) };
      show();
    };
    const end = () => {
      edge.removeEventListener('pointermove', move);
      document.body.classList.remove('resizing');
      change(side);
    };
    edge.addEventListener('pointermove', move);
    edge.addEventListener('pointerup', end, { once: true });
    edge.addEventListener('pointercancel', end, { once: true });
  });
  edge.addEventListener('dblclick', () => change({ ...side, width: USUAL }));
  edge.addEventListener('keydown', (event) => {
    const step = { ArrowLeft: -16, ArrowRight: 16 }[event.key];
    if (step) {
      event.preventDefault();
      change({ ...side, width: side.width + step });
    } else if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      change({ ...side, width: event.key === 'Home' ? NARROWEST : WIDEST });
    }
  });

  $('#hide-side').addEventListener('click', toggle);
  $('#show-side').addEventListener('click', toggle);
  document.addEventListener('keydown', (event) => {
    if (!event.ctrlKey || event.altKey || event.shiftKey || event.key.toLowerCase() !== 'b') return;
    if (document.querySelector('dialog[open]')) return;
    event.preventDefault();
    toggle();
  });

  invoke('sidebar').then((kept) => { side = kept; show(); }).catch(show);
})();
