'use strict';

/* The sidebar: search, filter, sort and the list they produce. */

const query = { search: '', status: '', sort: '' };
let newestFind = 0;

/** Asks the store which applications to show and draws the sidebar. */
async function renderList() {
  const asked = ++newestFind;
  const found = await invoke('find', { query });
  // A later keystroke has already asked again.
  if (asked !== newestFind) return;

  const byId = new Map(state.apps.map((app) => [app.id, app]));
  const rows = found.ids.map((id) => byId.get(id)).filter(Boolean).map(applicationRow);
  const none = !rows.length && found.counts.total > 0 && h('p', { class: 'none' }, 'No application matches.');
  // The picker is out of sight, so its button says that a status is filtering the list.
  $('#filter-toggle').classList.toggle('on', query.status !== '');
  // Redrawing must not take the keyboard away from the row that has it.
  const focused = document.activeElement?.closest?.('#list .row')?.dataset.id;
  // How much of the list a search or a filter leaves.
  const some = rows.length > 0 && rows.length < found.counts.total
    && h('p', { class: 'shown' }, `${rows.length} of ${found.counts.total} shown`);
  $('#list').replaceChildren(...[none, ...rows, some].filter(Boolean));
  if (focused) $(`#list [data-id="${focused}"]`)?.focus();
}

function showStatus(status) {
  query.status = status;
  $('#status-filter').value = status;
  renderList().catch(showUnreadable);
}

/** Drops the search and the filter, so that everything is listed. */
function showEverything() {
  query.search = '';
  query.status = '';
  $('#search').value = '';
  $('#status-filter').value = '';
}

/** Fills the two pickers once the rules are known. */
function setUpFind() {
  $('#status-filter').replaceChildren(
    h('option', { value: '' }, 'All statuses'),
    ...rules.statuses.map(([key, name]) => h('option', { value: key }, name)),
  );
  $('#sort').replaceChildren(...rules.sorts.map(([key, name]) => h('option', { value: key }, name)));
  query.sort = $('#sort').value;
}

$('#search').addEventListener('input', (event) => {
  query.search = event.target.value;
  renderList().catch(showUnreadable);
});
$('#status-filter').addEventListener('change', (event) => showStatus(event.target.value));
$('#sort').addEventListener('change', (event) => {
  query.sort = event.target.value;
  renderList().catch(showUnreadable);
});

$('#export').addEventListener('click', async () => {
  try {
    // Nothing changes when the save dialog is cancelled.
    if (!(await invoke('export_csv'))) return;
    state.notice = [];
  } catch (message) {
    state.notice = [`The list was not exported. ${message}`];
  }
  render();
  $('#detail').scrollTop = 0;
});

document.addEventListener('keydown', (event) => {
  if (event.key !== '/' || event.ctrlKey || event.altKey || document.querySelector('dialog[open]')) return;
  if (event.target.closest?.('input, textarea, select')) return;
  event.preventDefault();
  $('#search').focus();
});
