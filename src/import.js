'use strict';

/* What an import brought over. */

function showReport(report) {
  const count = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;
  const dialog = $('#report-dialog');
  const refreshed = report.refreshed ? ` ${count(report.refreshed, 'application')} refreshed.` : '';
  $('#report-summary').textContent =
    `${count(report.applications, 'application')} and ${count(report.pdfs, 'PDF')} copied.${refreshed} Your old data was not changed.`;
  $('#report-count').hidden = !report.to_check.length;
  $('#report-count').textContent = `${report.to_check.length} to check`;
  $('#report-list').hidden = !report.to_check.length;
  $('#report-list').replaceChildren(...report.to_check.map((item) => h('li', {},
    h('span', { class: 'report-text' },
      h('span', {}, item.title.trim() || 'Untitled'),
      h('span', { class: 'report-reason' }, item.reason)),
    item.id && h('button', {
      type: 'button', class: 'quiet',
      onclick: () => {
        dialog.close();
        showEverything();
        state.selected = item.id;
        render();
      },
    }, 'Show'))));
  dialog.showModal();
}
