'use strict';

/* The home screen: the week, the counters and the calendar. The store works the figures out. */

const overview = (() => {
  const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  const DAY_NAMES = ['Mon', '', 'Wed', '', 'Fri', '', 'Sun'];
  const LEVELS = [0.07, 0.25, 0.45, 0.7];
  const TOTALS = [
    ['total', 'Total', 'var(--text)'],
    ['waiting', 'Waiting', 'var(--text)'],
    ['interviews', 'Interviews', 'var(--talk)'],
    ['accepted', 'Accepted', 'var(--yes)'],
    ['rejected', 'Rejected', 'var(--sub)'],
  ];
  /** What a click on the overview listed: a heading and the applications. */
  let picked = null;
  let newest = 0;

  const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;

  function weekLine(figures) {
    const change = figures.this_week - figures.last_week;
    if (!change) return 'As many as last week';
    return `${Math.abs(change)} ${change < 0 ? 'fewer' : 'more'} than last week`;
  }

  function header(figures) {
    return h('header', { class: 'ov-head' },
      h('div', { class: 'ov-week' },
        h('h2', {}, `${plural(figures.this_week, 'application')} this week`),
        h('span', { class: 'sub' }, weekLine(figures))),
      h('dl', { class: 'totals' }, TOTALS.map(([key, label, color]) => h('div', {},
        h('dd', { style: `color: ${color}` }, String(figures.counts[key])),
        h('dt', {}, label)))));
  }

  /** Weeks as columns, Monday at the top, darker where more were sent. */
  function calendar(figures) {
    const weeks = [];
    for (let i = 0; i < figures.days.length; i += 7) weeks.push(figures.days.slice(i, i + 7));
    const monthOf = (week) => Number(week[0].date.slice(5, 7)) - 1;
    const columns = weeks.map((week, w) => h('div', { class: w < weeks.length - 30 ? 'week old' : 'week' },
      h('span', { class: 'month', 'aria-hidden': 'true' }, w && monthOf(week) !== monthOf(weeks[w - 1]) ? MONTHS[monthOf(week)] : ''),
      Array.from({ length: 7 }, (_, d) => {
        const day = week[d];
        if (!day) return h('span', { class: 'day later', 'aria-hidden': 'true' });
        const n = day.ids.length;
        const label = `${showDate(day.date)}: ${plural(n, 'application')}`;
        return h('button', {
          type: 'button', class: 'day', 'aria-label': label, title: label, style: `opacity: ${LEVELS[Math.min(n, 3)]}`,
          onclick: () => pick(n ? `${plural(n, 'application')} on ${showDate(day.date)}` : `No applications on ${showDate(day.date)}`, day.ids),
        });
      })));
    return h('section', { class: 'ov-days', 'aria-label': 'Days you applied' },
      h('h3', {}, 'Days you applied'),
      h('div', { class: 'cal' },
        h('div', { class: 'weeks' }, columns),
        h('div', { class: 'day-names', 'aria-hidden': 'true' }, DAY_NAMES.map((name) => h('span', {}, name)))));
  }

  function pickedList() {
    if (!picked) return null;
    const byId = new Map(state.apps.map((app) => [app.id, app]));
    const apps = picked.ids.map((id) => byId.get(id)).filter(Boolean);
    return h('section', { class: 'ov-picked', 'aria-label': 'Applications in this selection' },
      h('div', { class: 'section-head' },
        h('h3', {}, picked.title),
        h('button', { type: 'button', class: 'quiet', onclick: () => { picked = null; draw(); } }, 'Close')),
      apps.length > 0 && h('div', { class: 'picked-rows' }, apps.map((app) => h('button', {
        type: 'button', class: 'picked-row', onclick: () => showJob(app.id),
      },
      h('span', { class: 'picked-name' }, app.job_title, app.company && h('span', { class: 'sub' }, ` · ${app.company}`)),
      h('span', { class: 'picked-date' }, showDate(app.applied_date))))));
  }

  function pick(title, ids) {
    picked = { title, ids };
    draw().then(() => $('.ov-picked')?.scrollIntoView({ block: 'nearest' }));
  }

  /** Asks the store for the figures and draws them, unless something newer was asked for. */
  async function draw() {
    const asked = ++newest;
    const figures = await invoke('overview');
    if (asked !== newest || state.selected) return;
    if (!figures.counts.total) {
      $('#detail').replaceChildren(h('div', { class: 'empty' },
        h('h2', {}, 'No applications yet'),
        h('p', {}, 'Add one by hand. Your week, active days and outcomes appear here after the first one.'),
        h('button', { type: 'button', class: 'primary', onclick: () => form.open() }, 'New application')));
      return;
    }
    $('#detail').replaceChildren(h('div', { class: 'overview' }, header(figures), calendar(figures), pickedList()));
  }

  return {
    draw,
    /** Leaves what was listed, so the overview starts clean next time. */
    forget() { picked = null; },
  };
})();
