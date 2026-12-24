'use strict';

/* The list on the left and the chosen application on the right. */

const state = { apps: [], selected: null, pending: null };

function renderList() {
  $('#list').replaceChildren(...state.apps.map((app) => h('button', {
    type: 'button', class: 'row', 'aria-current': String(app.id === state.selected),
    onclick: () => { state.selected = app.id; state.pending = null; render(); },
  },
  h('span', { class: 'row-top' },
    h('span', { class: 'row-title' }, app.job_title),
    h('span', { class: 'row-date' }, showDate(app.applied_date).slice(0, 6))),
  h('span', { class: 'row-sub' }, [app.company, app.city].filter(Boolean).join(' · ')),
  h('span', { class: 'row-status', style: `color: ${statusColor(app.status)}` }, statusName(app.status)))));
}

/** Replaces one application with what the store returned. */
function replace(app) {
  state.apps = state.apps.map((other) => (other.id === app.id ? app : other));
  render();
}

function statusSection(app) {
  // A choice not yet saved belongs to one application only.
  const pending = state.pending?.id === app.id ? state.pending : null;
  const shown = pending?.status ?? app.status;
  const section = h('section', { 'aria-label': 'Status' },
    h('div', { class: 'statuses' }, rules.statuses.map(([key, name]) => h('button', {
      type: 'button', 'aria-pressed': String(key === shown), style: key === shown ? `color: ${statusColor(key)}` : null,
      onclick: () => {
        state.pending = key === app.status
          ? null
          : { id: app.id, status: key, date: pending?.date ?? germanToday(), note: pending?.note ?? '' };
        render();
        $('.pending input')?.focus();
      },
    }, name))));
  if (!pending) return section;

  const date = h('input', { 'aria-label': 'Date of this status', value: pending.date, class: 'date', oninput: () => { pending.date = date.value; } });
  const note = h('input', { 'aria-label': 'Note', value: pending.note, placeholder: 'Add a note (optional)', class: 'note-input', oninput: () => { pending.note = note.value; } });
  const save = h('button', { type: 'submit', class: 'strong' }, 'Save status');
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

function renderDetail() {
  const app = state.apps.find((a) => a.id === state.selected);
  if (!app) {
    $('#detail').replaceChildren(h('div', { class: 'empty' },
      h('h2', {}, 'No applications yet'),
      h('p', {}, 'Add your first one by hand.'),
      h('button', { type: 'button', class: 'primary', onclick: () => form.open() }, 'New application')));
    return;
  }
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
    h('div', { class: 'columns' },
      timelineSection(app),
      h('section', { 'aria-label': 'Notes' },
        h('h3', {}, 'Notes'),
        h('p', { class: app.notes ? 'text' : 'sub' }, app.notes || 'No notes yet.')))));
}

function render() {
  if (!state.apps.some((a) => a.id === state.selected)) state.selected = state.apps[0]?.id ?? null;
  renderList();
  renderDetail();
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
  $('#delete-text').textContent = `${app.job_title}${at}. This cannot be undone.`;
  $('#delete-problem').hidden = true;
  $('#delete-dialog').showModal();
}

$('#delete-confirm').addEventListener('click', async () => {
  try {
    await invoke('remove', { id: deleting.id });
    $('#delete-dialog').close();
    await reload();
  } catch (message) {
    $('#delete-problem').textContent = message;
    $('#delete-problem').hidden = false;
  }
});

/* Start */

document.querySelectorAll('[data-new]').forEach((button) => button.addEventListener('click', () => form.open()));

document.addEventListener('keydown', (event) => {
  if (event.ctrlKey && event.key.toLowerCase() === 'n') {
    event.preventDefault();
    if (!document.querySelector('dialog[open]')) form.open();
  }
});

form.setUp(async (app) => {
  state.selected = app.id;
  await reload();
})
  .then(() => start(reload))
  .catch(showUnreadable);
