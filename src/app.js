'use strict';

const { invoke } = window.__TAURI__.core;
const $ = (selector) => document.querySelector(selector);

/** Builds an element. Text always goes in as text, never as markup. */
function h(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name.startsWith('on')) node.addEventListener(name.slice(2), value);
    else if (value !== false && value !== null && value !== undefined) node.setAttribute(name, value === true ? '' : value);
  }
  node.append(...children.flat().filter((child) => child !== null && child !== undefined && child !== false));
  return node;
}

const state = { apps: [], selected: null };

/** `YYYY-MM-DD` as DD.MM.YYYY. */
const showDate = (iso) => (iso ? iso.split('-').reverse().join('.') : '');

function renderList() {
  $('#list').replaceChildren(...state.apps.map((app) => h('button', {
    type: 'button', class: 'row', 'aria-current': String(app.id === state.selected),
    onclick: () => { state.selected = app.id; render(); },
  },
  h('span', { class: 'row-top' },
    h('span', { class: 'row-title' }, app.job_title),
    h('span', { class: 'row-date' }, showDate(app.applied_date).slice(0, 6))))));
}

function renderDetail() {
  const app = state.apps.find((a) => a.id === state.selected);
  if (!app) {
    $('#detail').replaceChildren(h('div', { class: 'empty' },
      h('h2', {}, 'No applications yet'),
      h('p', {}, 'Add your first one by hand.'),
      h('button', { type: 'button', class: 'primary', onclick: openNew }, 'New application')));
    return;
  }
  $('#detail').replaceChildren(h('div', { class: 'sheet' },
    h('header', { class: 'head' },
      h('h2', {}, app.job_title),
      h('span', { class: 'sub' }, `Applied ${showDate(app.applied_date)}`))));
}

function render() {
  if (!state.apps.some((a) => a.id === state.selected)) state.selected = state.apps[0]?.id ?? null;
  renderList();
  renderDetail();
}

async function reload() {
  state.apps = await invoke('list');
  render();
}

/* New application */

const dialog = $('#new-dialog');
const form = $('#new-form');
const problem = form.querySelector('.problem');

function openNew() {
  form.reset();
  problem.hidden = true;
  dialog.showModal();
}

form.addEventListener('submit', async (event) => {
  event.preventDefault();
  const save = form.querySelector('[type="submit"]');
  save.disabled = true;
  try {
    const created = await invoke('create', { fields: Object.fromEntries(new FormData(form)) });
    state.selected = created.id;
    dialog.close();
    await reload().catch(showUnreadable);
  } catch (message) {
    problem.textContent = message;
    problem.hidden = false;
  } finally {
    save.disabled = false;
  }
});

form.addEventListener('input', () => { problem.hidden = true; });
document.querySelectorAll('[data-new]').forEach((button) => button.addEventListener('click', openNew));
document.querySelectorAll('[data-close]').forEach((button) => button.addEventListener('click', () => button.closest('dialog').close()));

document.addEventListener('keydown', (event) => {
  if (event.ctrlKey && event.key.toLowerCase() === 'n') {
    event.preventDefault();
    if (!document.querySelector('dialog[open]')) openNew();
  }
});

function showUnreadable(message) {
  $('#detail').replaceChildren(h('div', { class: 'empty' }, h('h2', {}, 'Your applications could not be read'), h('p', {}, String(message))));
}

start(reload).catch(showUnreadable);
