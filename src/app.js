'use strict';

/* The list on the left and the chosen application on the right. */

const state = { apps: [], selected: null, pending: null, open: new Set(), problems: { id: null, texts: [] }, notice: [] };

function applicationRow(app) {
  return h('button', {
    type: 'button', class: app.status === 'rejected' ? 'row dim' : 'row', 'data-id': app.id, 'aria-current': String(app.id === state.selected),
    onclick: () => showJob(app.id),
  },
  h('span', { class: 'row-title' }, app.job_title),
  h('span', { class: 'row-bottom' },
    h('span', { class: 'row-company' }, app.company),
    h('span', { style: `color: ${statusColor(app.status)}` }, statusName(app.status))));
}

/** Opens one application in the main pane. */
function showJob(id) {
  state.selected = id;
  state.pending = null;
  state.problems = { id: null, texts: [] };
  state.notice = [];
  render();
  $('#detail').scrollTop = 0;
}

/** Goes back to the overview, the home screen. */
function showOverview() {
  if (state.selected === null) return;
  state.selected = null;
  state.pending = null;
  state.notice = [];
  render();
  $('#detail').scrollTop = 0;
}

/** Replaces one application with what the store returned. */
function replace(app) {
  state.apps = state.apps.map((other) => (other.id === app.id ? app : other));
  render();
}

/** What a date box was opened from: once this changes, the box is out of date. */
const timelineOf = (app) => JSON.stringify([app.status, app.status_date, app.events]);

/** What the date and note box starts with after `key` is pressed, or null for no box. */
function pendingChoice(app, key, pending) {
  if (key === app.status) {
    if (key === 'no_answer') return null;
    // The status the job already has: its date and note, to correct.
    const entry = app.events.find((e) => e.id === app.status_event);
    return { id: app.id, status: key, date: entry ? showDate(entry.date) : germanToday(), note: entry?.note ?? '', from: timelineOf(app) };
  }
  // What was typed for another new status is kept; the current status's own date is not.
  const typed = pending && pending.status !== app.status ? pending : null;
  return { id: app.id, status: key, date: typed?.date ?? germanToday(), note: typed?.note ?? '', from: timelineOf(app) };
}

function statusSection(app) {
  // A choice not yet saved belongs to one application only.
  const pending = state.pending?.id === app.id && state.pending.from === timelineOf(app) ? state.pending : null;
  const shown = pending?.status ?? app.status;
  const section = h('section', { 'aria-label': 'Status' },
    h('div', { class: 'statuses' }, rules.statuses.map(([key, name]) => h('button', {
      type: 'button', 'aria-pressed': String(key === shown), style: key === shown ? `color: ${statusColor(key)}` : null,
      onclick: () => {
        state.pending = pendingChoice(app, key, pending);
        render();
        $('.pending input')?.focus();
      },
    }, name))));
  if (!pending) return section;

  const date = h('input', { 'aria-label': 'Date of this status', value: pending.date, class: 'date', oninput: () => { pending.date = date.value; } });
  const note = h('input', { 'aria-label': 'Note', value: pending.note, placeholder: 'Add a note (optional)', class: 'note-input', oninput: () => { pending.note = note.value; } });
  const save = h('button', { type: 'submit', class: 'strong' }, pending.status === app.status ? 'Save date' : 'Save status');
  const problem = h('p', { class: 'problem', role: 'alert', hidden: true });
  section.append(h('form', {
    class: 'pending',
    onsubmit: async (event) => {
      event.preventDefault();
      if (save.disabled) return;
      save.disabled = true;
      try {
        const changed = await invoke('set_status', { id: app.id, status: pending.status, date: date.value, note: note.value });
        state.pending = null;
        replace(changed);
      } catch (message) {
        problem.textContent = message;
        problem.hidden = false;
        save.disabled = false;
      }
    },
  },
  date, note,
  save,
  h('button', { type: 'button', class: 'quiet', onclick: () => { state.pending = null; render(); } }, 'Cancel')), problem);
  return section;
}

/** The posting's content, kept apart from the user's own documents. */
function postingSection(app) {
  const lines = (text) => text.split('\n').map((line) => line.replace(/^\s*(?:[•·]|[*–-](?=\s))\s*/, '').trim()).filter(Boolean);
  const sections = [
    ['profile', 'Company profile', app.profile.split(/\n\s*\n/).filter(Boolean)],
    ['tasks', 'Tasks', lines(app.tasks)],
    ['quals', 'Qualifications', lines(app.quals)],
  ];

  const posting = app.documents.find((d) => d.kind === 'posting');
  // Completes a saved job from its link: empty fields only, and nothing is saved until Save.
  const fillFromLink = app.link && h('button', { type: 'button', class: 'quiet', onclick: () => form.open(app, 'job_title', app.link) }, 'Fill from link');
  const savedPdf = posting && h('button', { type: 'button', class: 'quiet', onclick: () => openDocument(posting.id) }, 'Saved PDF');

  const openLink = app.link && h('button', {
    type: 'button', class: 'quiet',
    onclick: async () => {
      try {
        await invoke('open_link', { id: app.id });
      } catch (message) {
        $('#posting-problem').textContent = message;
        $('#posting-problem').hidden = false;
      }
    },
  }, 'Open link', icon('M14 4h6v6M20 4l-9 9M18 14v6H4V6h6'));

  return h('section', { 'aria-label': 'Job posting' },
    h('div', { class: 'section-head' }, h('h3', {}, 'The posting'), h('span', { class: 'head-actions' }, fillFromLink, savedPdf, openLink)),
    h('p', { class: 'problem', id: 'posting-problem', role: 'alert', hidden: true }),
    h('div', { class: 'folds' }, sections.map(([key, label, items]) => {
      const open = state.open.has(key);
      const hint = !items.length ? 'Empty' : key === 'profile' ? '' : `${items.length} point${items.length === 1 ? '' : 's'}`;
      let body = null;
      if (open && !items.length) body = h('button', { type: 'button', class: 'link', onclick: () => form.open(app, key) }, 'Add the text from the posting');
      else if (open && key === 'profile') body = items.map((paragraph) => h('p', { class: 'text' }, paragraph));
      else if (open) body = h('ul', {}, items.map((item) => h('li', {}, item)));
      return h('div', { class: 'fold' },
        h('button', {
          type: 'button', class: 'fold-head', 'aria-expanded': String(open), 'data-fold': key,
          onclick: () => {
            if (!state.open.delete(key)) state.open.add(key);
            render();
            $(`[data-fold="${key}"]`).focus();
          },
        }, icon('m9 6 6 6-6 6'), h('span', { class: 'fold-label' }, label), h('span', { class: 'fold-hint' }, hint)),
        body && h('div', { class: 'fold-body' }, body));
    })));
}

function timelineSection(app) {
  const entries = app.events.map((e) => ({
    id: e.id, date: e.date, color: statusColor(e.status), text: [statusName(e.status), e.note].filter(Boolean).join(' · '),
  }));
  if (app.applied_date) entries.unshift({ date: app.applied_date, color: 'var(--sub)', text: 'Applied' });
  entries.sort((a, b) => a.date.localeCompare(b.date));

  return h('section', { 'aria-label': 'Timeline' },
    h('h3', {}, 'Timeline'),
    entries.length ? entries.map((entry) => h('div', { class: 'entry' },
      h('span', { class: 'dot', style: `background: ${entry.color}`, 'aria-hidden': 'true' }),
      h('span', { class: 'when' }, showDate(entry.date)),
      h('span', { class: 'what' }, entry.text),
      entry.id && h('button', {
        type: 'button', class: 'quiet del more', 'aria-label': `Remove ${entry.text} on ${showDate(entry.date)}`,
        onclick: async () => {
          try {
            replace(await invoke('remove_event', { id: app.id, event: entry.id }));
          } catch (message) {
            showUnreadable(message);
          }
        },
      }, 'Remove'))) : h('p', { class: 'sub' }, 'No dates recorded yet.'));
}

/** What stayed behind after a delete; shown whatever the pane holds. */
const notice = () => state.notice.length > 0 && h('div', { class: 'problems', role: 'alert' }, state.notice.map((text) => h('span', {}, text)));

async function renderDetail() {
  $('#to-overview').setAttribute('aria-current', String(state.selected === null));
  if (state.selected === null) await overview.draw();
  else renderApplication();
  if (state.notice.length) $('#detail').prepend(notice());
}

function renderApplication() {
  const app = state.apps.find((a) => a.id === state.selected);
  const meta = [
    app.applied_date && `Applied ${showDate(app.applied_date)}`,
    app.waiting_days !== null && `waiting ${app.waiting_days} day${app.waiting_days === 1 ? '' : 's'}`,
    showMoney(app.salary, app.currency),
    app.offer_date && `Offer issued ${showDate(app.offer_date)}`,
  ].filter(Boolean).join(' · ');

  $('#detail').replaceChildren(h('div', { class: 'sheet' },
    h('header', { class: 'head' },
      h('div', { class: 'head-top' },
        h('span', { class: 'sub' }, [app.company, app.city].filter(Boolean).join(' · ')),
        h('span', { class: 'head-actions' },
          h('button', { type: 'button', class: 'quiet', onclick: () => form.open(app) }, 'Edit'),
          h('button', { type: 'button', class: 'quiet del', onclick: () => askDelete(app) }, 'Delete'))),
      h('h2', {}, app.job_title),
      h('span', { class: 'sub' }, meta)),
    statusSection(app),
    postingSection(app),
    !app.folder && noFolderCard(app),
    app.folder ? folderSection(app) : documentsSection(app),
    app.folder && attachedSection(app),
    h('div', { class: 'columns' },
      timelineSection(app),
      h('section', { 'aria-label': 'Notes' },
        h('h3', {}, 'Notes'),
        h('p', { class: app.notes ? 'text' : 'sub' }, app.notes || 'No notes yet.')))));
}

function render() {
  // An application that has gone leaves the overview in its place.
  if (!state.apps.some((a) => a.id === state.selected)) state.selected = null;
  renderList().catch(showUnreadable);
  renderDetail().catch(showUnreadable);
}

function showUnreadable(message) {
  $('#detail').replaceChildren(h('div', { class: 'empty' }, h('h2', {}, 'Your applications could not be read'), h('p', {}, String(message))));
}

async function reload() {
  try {
    state.apps = await invoke('list');
    render();
  } catch (message) {
    showUnreadable(message);
  }
}

/* Delete */

const deleting = { id: null };

function askDelete(app) {
  deleting.id = app.id;
  const at = app.company ? ` at ${app.company}` : '';
  const files = app.documents.length ? ' Its documents go to the Recycle Bin.' : '';
  $('#delete-text').textContent = `${app.job_title}${at}. This cannot be undone.${files}`;
  $('#delete-problem').hidden = true;
  $('#delete-dialog').showModal();
}

$('#delete-confirm').addEventListener('click', async () => {
  try {
    const kept = await invoke('remove', { id: deleting.id });
    $('#delete-dialog').close();
    await reload();
    // The application is gone, so say what stayed on the screen that follows.
    state.notice = kept;
    render();
  } catch (message) {
    $('#delete-problem').textContent = message;
    $('#delete-problem').hidden = false;
  }
});

/* Start */

document.querySelectorAll('[data-new]').forEach((button) => button.addEventListener('click', () => form.open()));
$('#to-overview').addEventListener('click', showOverview);

// Esc goes home, unless it is closing a popup or leaving a field being typed in.
document.addEventListener('keydown', (event) => {
  if (event.key !== 'Escape' || event.defaultPrevented || document.querySelector('dialog[open], :popover-open')) return;
  if (event.target.closest?.('input, textarea, select')) return;
  showOverview();
  $('#to-overview').focus();
});

document.addEventListener('keydown', (event) => {
  if (event.ctrlKey && event.key.toLowerCase() === 'n') {
    event.preventDefault();
    if (!document.querySelector('dialog[open]')) form.open();
  }
});

// A link pasted anywhere but into a field starts a new application from it.
document.addEventListener('paste', (event) => {
  if (event.target.closest?.('input, textarea, select, [contenteditable]')) return;
  if (document.querySelector('dialog[open], :popover-open')) return;
  const text = event.clipboardData?.getData('text').trim() ?? '';
  if (!/^https?:\/\/\S+$/i.test(text)) return;
  event.preventDefault();
  form.open(null, 'job_title', text);
});

form.setUp(async (app) => {
  // A new application must not be hidden by what was being searched for.
  if (!state.apps.some((a) => a.id === app.id)) showEverything();
  state.selected = app.id;
  await reload();
  // A new job whose folder name is already there, as nobody's, is offered that folder.
  if (!app.folder && app.company) {
    const same = await invoke('same_named_folder', { id: app.id }).catch(() => null);
    if (same) offerFolder(app, same);
  }
})
  .then(() => start(reload))
  .catch(showUnreadable);
