'use strict';

/* The tutorial: one part of the screen stays clear and usable, the rest is blurred, and a card
   beside it explains the step. It points and opens screens; it saves and changes nothing, and it
   never closes a form that holds something typed. */

/**
 * Where the card goes, in a `view`: under the lit part, else above, right or left of it. Where it
 * fits on no side, the corner that covers the least of the lit part's `controls`.
 */
function tourPlace(hole, card, view, controls = []) {
  const gap = 14;
  const edge = 12;
  const inside = (at, length, room) => Math.max(edge, Math.min(at, room - length - edge));
  if (!hole) return { x: (view.width - card.width) / 2, y: (view.height - card.height) / 2, side: null };
  const x = inside(hole.x, card.width, view.width);
  const y = inside(hole.y, card.height, view.height);
  const under = hole.y + hole.height + gap;
  if (under + card.height <= view.height - edge) return { x, y: under, side: 'below' };
  const over = hole.y - gap - card.height;
  if (over >= edge) return { x, y: over, side: 'above' };
  const right = hole.x + hole.width + gap;
  if (right + card.width <= view.width - edge) return { x: right, y, side: 'right' };
  const left = hole.x - gap - card.width;
  if (left >= edge) return { x: left, y, side: 'left' };
  const far = { x: view.width - card.width - edge, y: view.height - card.height - edge };
  const corners = [{ x: edge, y: far.y }, { x: far.x, y: edge }, { x: edge, y: edge }, { x: far.x, y: far.y }];
  const shared = (from, length, other, span) => Math.max(0, Math.min(from + length, other + span) - Math.max(from, other));
  const covered = (at) => controls.reduce((sum, c) => sum + shared(at.x, card.width, c.x, c.width) * shared(at.y, card.height, c.y, c.height), 0);
  return { ...corners.reduce((best, at) => (covered(at) < covered(best) ? at : best)), side: null };
}

const tutorial = (() => {
  // Popups that ask something: the tutorial steps aside until they are answered.
  const QUESTIONS = '#replace-dialog, #same-folder-dialog, #no-working-dialog, #delete-dialog, #picker-dialog, #missing-dialog, #damaged-dialog';

  const first = (...selectors) => {
    for (const selector of selectors) {
      const found = [...document.querySelectorAll(selector)].find((node) => node.getClientRects().length);
      if (found) return [found];
    }
    return [];
  };
  const firstOfEach = (...selectors) => selectors.flatMap((selector) => first(selector));
  // What the form says when it will not save. It sits beside its field, so the whole form is lit.
  const refused = () => first('#form-problem', '#company-problem', '#form-refused', '#form .field .problem').length;
  const setupOpen = () => $('#setup-dialog').open;
  const savedJob = () => state.apps.find((app) => app.id === saved);

  /**
   * `screen` is what the step is shown on; `target` is what stays clear. A card with no room
   * beside that covers as little as it can of its controls, or of `keep` where a step names one.
   */
  const STEPS = [
    {
      title: 'Track your job applications',
      text: 'This app keeps each job you apply for, with its status and the files you sent. Everything stays on your PC.',
      screen: 'none', target: () => [],
    },
    {
      title: 'Choose your folder',
      text: () => (setupOpen()
        ? 'Your records and job folders are kept here. The suggested folder is fine, and you can change it later.'
        : 'Your records and job folders are kept here. You can change the folder in Settings.'),
      screen: 'none', target: () => (setupOpen() ? [$('#setup-dialog')] : first('#settings', '#show-side')),
    },
    {
      title: 'Add templates (optional)',
      text: 'In Settings, add your resume, cover letter and certificates. You can copy them into each new job.',
      screen: 'settings', target: () => first('#settings-dialog .templates', '#settings', '#show-side'),
    },
    {
      title: 'Start a job',
      text: 'Press New to add a job you applied for.',
      screen: 'list', target: () => first('nav [data-new]', '[data-new]', '#show-side'),
    },
    {
      title: 'Add the posting',
      text: 'Paste the job link and press Fill in. Or type the fields yourself.',
      // The whole form, so the link can be read or every field typed. The card stays off the link.
      screen: 'form', target: () => first('#form-dialog'), keep: () => first('#link-box'),
    },
    {
      title: 'Job title and company',
      text: 'Both are required. The job folder is named after them.',
      screen: 'form',
      target: () => (refused() ? [$('#form-dialog')] : firstOfEach('#form label:has([name="job_title"])', '#company-field', '#reading-bar')),
    },
    {
      title: 'Add your files',
      text: 'Tick the templates you are sending, or add other files for this job.',
      screen: 'form', target: () => first('#form-files', '#reading-bar'),
    },
    {
      title: 'Save',
      text: 'Press Save to keep the job and create its folder.',
      // The same for the warning that this job was applied to before.
      screen: 'form',
      target: () => (refused() || first('#form-earlier').length ? [$('#form-dialog')] : first('#save', '#reading-bar')),
    },
    {
      title: 'Follow up',
      text: () => (saved !== null
        ? 'Set the status when you hear back. Open the job folder to see what you sent.'
        : 'After you save a job, its page lets you set the status and open its folder.'),
      screen: 'job', target: () => (savedJob() ? firstOfEach('#detail section[aria-label="Status"]', '#detail .job-folder') : []),
    },
    {
      title: 'Your overview',
      text: 'It shows your week and where applications end up. Find this tutorial again under Settings, “Show tutorial”.',
      screen: 'overview', target: () => first('#to-overview', '#show-side'),
    },
  ];
  const NUMBERED = STEPS.length - 1; // the last card is not a step
  const FOLDER = 1;
  const NEW = 3;
  const LINK = 4;
  const FOLLOW = 8;

  const USABLE = 'button, input, select, textarea, summary, a[href], [tabindex="0"]';
  const usableIn = (nodes) => nodes
    .flatMap((node) => [...(node.matches(USABLE) ? [node] : []), ...node.querySelectorAll(USABLE)])
    .filter((node) => !node.disabled && node.getClientRects().length);

  let layer = null;
  let parts = {};
  let at = 0;
  let saved = null; // the job saved while the tutorial was open
  let formWas = false;
  let setupWas = false;
  let lit = '';
  let drawn = '';
  let shown = []; // what is lit now
  const popups = [];

  const active = () => layer !== null;

  function build() {
    const button = (label, props) => h('button', { type: 'button', ...props }, label);
    parts = {
      veil: h('div', { class: 'tour-veil' }),
      ring: h('div', { class: 'tour-ring', 'aria-hidden': 'true' }),
      number: h('span', { class: 'tour-number' }),
      title: h('b', { id: 'tour-title', class: 'tour-title' }),
      text: h('p', { id: 'tour-text' }),
      hint: h('p', { class: 'tour-hint' }),
      skip: button('Skip tutorial', { class: 'quiet tour-skip', onclick: finish }),
      back: button('Back', { onclick: () => move(-1) }),
      next: button('Next', { class: 'primary', onclick: () => move(1) }),
    };
    parts.card = h('div', { class: 'tour-card', role: 'dialog', 'aria-labelledby': 'tour-title', 'aria-describedby': 'tour-text' },
      h('div', { class: 'tour-words', 'aria-live': 'polite' }, parts.number, parts.title, parts.text, parts.hint),
      h('div', { class: 'tour-buttons' }, parts.skip, h('span'), parts.back, parts.next));
    return h('div', { id: 'tour', popover: 'manual' }, parts.veil, parts.ring, parts.card);
  }

  /** Puts the screen the step is about in front, without losing anything typed. */
  function prepare() {
    const { screen } = STEPS[at];
    if (screen !== 'settings') closeSettings();
    if (setupOpen()) return;
    if (screen === 'form') {
      // Never over another popup, such as a folder change under way.
      if (!document.querySelector('dialog[open]')) form.open();
      return;
    }
    if (screen !== 'none' && $('#form-dialog').open && !form.holdsText()) $('#form-dialog').close();
    if (document.querySelector('dialog[open]')) return;
    // A status being set holds a typed date and note, so the page under it stays.
    if (state.pending) return;
    if (screen === 'job' && savedJob()) showJob(saved);
    if (screen === 'overview') showOverview();
  }

  function closeSettings() {
    const settings = $('#settings-dialog');
    // Only from its first view: a folder change under way is left alone.
    if (settings.open && !settings.querySelector('[data-view="home"]').hidden) settings.close();
  }

  /** `asked` is true when the card's own buttons brought us here, so the focus stays with them. */
  function go(step, asked) {
    at = step;
    prepare();
    formWas = $('#form-dialog').open;
    setupWas = setupOpen();
    lit = '';
    const { title, text } = STEPS[at];
    parts.number.textContent = at < NUMBERED ? `Step ${at + 1} of ${NUMBERED}` : '';
    parts.title.textContent = title;
    parts.text.textContent = typeof text === 'function' ? text() : text;
    parts.next.textContent = at < NUMBERED ? 'Next' : 'Done';
    parts.back.setAttribute('aria-disabled', at === 0);
    drawn = '';
    draw();
    if (asked) parts.next.focus();
  }

  const waiting = () => at === FOLDER && setupOpen();

  function move(by) {
    if (by > 0 && waiting()) return;
    if (at + by < 0) return;
    // Deleted since, or the folder was changed: the last steps explain it without a job.
    if (!savedJob()) saved = null;
    if (at + by >= STEPS.length) finish();
    else go(at + by, true);
  }

  function finish() {
    const held = layer;
    const focused = held.contains(document.activeElement);
    layer = null;
    held.remove();
    // The keyboard stays where the tutorial was pointing.
    if (focused) (usableIn(shown)[0] ?? $('#to-overview')).focus();
    // If it cannot be written, the tutorial is only offered again at the next start.
    invoke('tutorial_done').catch(() => {});
  }

  /** The dialog opened last: the card has to be inside it to be usable. */
  function front() {
    for (let n = popups.length - 1; n >= 0; n -= 1) if (!popups[n].open) popups.splice(n, 1);
    for (const dialog of document.querySelectorAll('dialog[open]')) if (!popups.includes(dialog)) popups.push(dialog);
    return popups.at(-1);
  }

  /** Puts the layer into `front`, above it, keeping the focus if the card had it. */
  function host(where) {
    if (layer.parentElement === where && layer.matches(':popover-open')) return;
    const focused = layer.contains(document.activeElement) ? document.activeElement : null;
    where.append(layer);
    layer.showPopover();
    drawn = '';
    focused?.focus();
  }

  /** What of a part is in sight: the rest may be scrolled out of its form or page. */
  function inSight(node) {
    const box = node.getBoundingClientRect();
    const view = node.parentElement.closest('.dialog-body, #detail')?.getBoundingClientRect();
    if (!view) return box;
    return {
      left: Math.max(box.left, view.left), top: Math.max(box.top, view.top),
      right: Math.min(box.right, view.right), bottom: Math.min(box.bottom, view.bottom),
    };
  }

  const around = (nodes) => {
    const boxes = nodes.map(inSight).filter((box) => box.right > box.left && box.bottom > box.top);
    if (!boxes.length) return null;
    const pad = 8;
    const x = Math.max(2, Math.min(...boxes.map((box) => box.left)) - pad);
    const y = Math.max(2, Math.min(...boxes.map((box) => box.top)) - pad);
    const right = Math.min(innerWidth - 2, Math.max(...boxes.map((box) => box.right)) + pad);
    const bottom = Math.min(innerHeight - 2, Math.max(...boxes.map((box) => box.bottom)) + pad);
    return { x, y, width: right - x, height: bottom - y };
  };

  /** Everything but the hole, as one path, so the move from step to step can be animated. */
  function outside(hole) {
    const { x, y, width, height } = hole ?? { x: innerWidth / 2, y: innerHeight / 2, width: 0, height: 0 };
    const r = Math.min(12, width / 2, height / 2);
    return `path(evenodd, 'M0 0H${innerWidth}V${innerHeight}H0Z M${x + r} ${y}H${x + width - r}A${r} ${r} 0 0 1 ${x + width} ${y + r}`
      + `V${y + height - r}A${r} ${r} 0 0 1 ${x + width - r} ${y + height}H${x + r}A${r} ${r} 0 0 1 ${x} ${y + height - r}`
      + `V${y + r}A${r} ${r} 0 0 1 ${x + r} ${y}Z')`;
  }

  function draw() {
    const top = front();
    if (top?.matches(QUESTIONS)) {
      if (layer.matches(':popover-open')) layer.hidePopover();
      return;
    }
    host(top ?? document.body);
    let nodes = STEPS[at].target();
    // A popup in front of what the step points at is lit whole, so it can be used and left.
    if (top && at > 0 && !nodes.some((node) => top.contains(node))) nodes = [top];
    shown = nodes;
    // A part further down a long form is brought into sight once, when it is first lit.
    const key = nodes.map((node) => node.id || node.className || node.tagName).join(' ');
    if (key !== lit) {
      lit = key;
      nodes[0]?.scrollIntoView({ block: 'nearest' });
    }
    const hole = around(nodes);
    parts.hint.hidden = !waiting();
    if (waiting()) parts.hint.textContent = `Press “${$('#use-folder').textContent}” to go on.`;
    parts.next.setAttribute('aria-disabled', waiting());
    const card = { width: parts.card.offsetWidth, height: parts.card.offsetHeight };
    const keep = STEPS[at].keep?.() ?? [];
    const controls = usableIn(keep.length ? keep : nodes).filter((node) => !layer.contains(node))
      .map((node) => node.getBoundingClientRect());
    const now = JSON.stringify([hole, card, controls, innerWidth, innerHeight]);
    if (now === drawn) return;
    drawn = now;
    parts.veil.style.clipPath = outside(hole);
    parts.ring.hidden = !hole;
    if (hole) Object.assign(parts.ring.style, { left: `${hole.x}px`, top: `${hole.y}px`, width: `${hole.width}px`, height: `${hole.height}px` });
    const place = tourPlace(hole, card, { width: innerWidth, height: innerHeight }, controls);
    Object.assign(parts.card.style, { left: `${place.x}px`, top: `${place.y}px` });
    parts.card.dataset.side = place.side ?? '';
  }

  /** What the user did on the real screen moves the tutorial along with them. */
  function follow() {
    const formOpen = $('#form-dialog').open;
    // The button that had the focus has gone with its popup, so the card takes it.
    if (at === FOLDER && setupWas && !setupOpen()) go(FOLDER + 1, true);
    else if (at === NEW && formOpen && !formWas) go(LINK);
    // The form was closed without saving: back to where it is opened.
    else if (STEPS[at].screen === 'form' && formWas && !formOpen && !form.hidden()) go(NEW);
    formWas = $('#form-dialog').open;
  }

  function frame() {
    if (!active()) return;
    follow();
    draw();
    requestAnimationFrame(frame);
  }

  /** Tab goes round the lit part and the card only; Esc on the card skips, and closes nothing. */
  document.addEventListener('keydown', (event) => {
    if (!active() || !layer.matches(':popover-open')) return;
    if (event.key === 'Escape' && parts.card.contains(event.target)) {
      event.preventDefault();
      finish();
      return;
    }
    if (event.key !== 'Tab' || document.querySelector('.calendar')) return;
    // A popup lit whole holds the card too, so each stop is counted once.
    const stops = [...new Set(usableIn([...shown, parts.card]))];
    if (!stops.length) return;
    const now = stops.indexOf(document.activeElement);
    const next = now < 0 ? 0 : (now + (event.shiftKey ? -1 : 1) + stops.length) % stops.length;
    event.preventDefault();
    stops[next].focus();
  }, true);

  function start() {
    if (active()) return;
    closeSettings();
    saved = null;
    layer = build();
    document.body.append(layer);
    go(0, true);
    requestAnimationFrame(frame);
  }

  $('#show-tutorial')?.addEventListener('click', start);
  // In a smaller window the lit part may be out of sight: it is brought back.
  globalThis.addEventListener?.('resize', () => { lit = ''; });

  return {
    /** At start-up: only a PC using the app for the first time has it due. */
    async startIfDue() {
      if (await invoke('tutorial_due').catch(() => false)) start();
    },
    /** Called the moment a job is saved, before its page is drawn. */
    jobSaved(id) {
      // Also from the last steps: the form may still be open there.
      if (!active() || at < LINK) return;
      saved = id;
      go(FOLLOW, true);
    },
  };
})();
