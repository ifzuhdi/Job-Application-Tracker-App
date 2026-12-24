'use strict';

/* What an import brought over. */

function showReport(report) {
  const dialog = $('#report-dialog');
  const refreshed = report.refreshed ? ` ${plural(report.refreshed, 'application')} refreshed.` : '';
  $('#report-summary').textContent =
    `${plural(report.applications, 'application')} and ${plural(report.pdfs, 'PDF')} copied.${refreshed} Your old data was not changed.`;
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
