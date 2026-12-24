'use strict';

/* The list on the left and the chosen application on the right. */

const state = { apps: [], selected: null };

function renderList() {
  $('#list').replaceChildren(...state.apps.map((app) => h('button', {
    type: 'button', class: 'row', 'aria-current': String(app.id === state.selected),
    onclick: () => { state.selected = app.id; render(); },
  },
  h('span', { class: 'row-top' },
    h('span', { class: 'row-title' }, app.job_title),
    h('span', { class: 'row-date' }, showDate(app.applied_date).slice(0, 6))),
  h('span', { class: 'row-sub' }, [app.company, app.city].filter(Boolean).join(' · ')))));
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
    h('section', { 'aria-label': 'Notes' },
      h('h3', {}, 'Notes'),
      h('p', { class: app.notes ? 'text' : 'sub' }, app.notes || 'No notes yet.'))));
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
