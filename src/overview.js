'use strict';

/* The home screen: the week, the counters, the calendar, where applications end up and the
   longest waits. The store works the figures out; this only draws them. */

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
  const PERIODS = [['all', 'All time'], ['90', '90 days'], ['30', '30 days']];
  const STAGES = [['applied', 'Applied'], ['interview_1', 'Interview 1'], ['interview_2', 'Interview 2'], ['interview_3', 'Interview 3']];
  /** The right-hand column, top to bottom: name, colour of node and label, band colour and strength. */
  const ENDS = [
    ['accepted', 'Accepted', 'var(--yes)', 'var(--yes)', 0.75],
    ['open', 'Still open', 'var(--text)', 'var(--text)', 0.17],
    ['no_reply', 'No reply', 'var(--text)', 'var(--text)', 0.1],
    ['rejected', 'Rejected', 'var(--text)', 'var(--text)', 0.06],
  ];
  /** The diagram is drawn on 1000 × 284 and stretched to the width. */
  const X = { applied: 0, interview_1: 262, interview_2: 512, interview_3: 750, end: 993 };
  const NODE = 7;
  const TOP = 24;
  const TALL = 188;
  const GAP = 20;
  const HIGH = 284;
  /** What a click on the overview listed: a heading and the applications. */
  let picked = null;
  let period = 'all';
  let newest = 0;
  /** The day Tab goes to in the calendar; today until another one was used. */
  let atDay = null;
  /** The calendar runs down a week, then on to the next one. */
  const STEPS = { ArrowUp: -1, ArrowDown: 1, ArrowLeft: -7, ArrowRight: 7 };

  const number = (n) => (Number.isInteger(n) ? String(n) : n.toFixed(1));
  const periodName = () => PERIODS.find(([key]) => key === period)[1];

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

  /** The calendar is one Tab stop: the arrows move through it, a day or a week at a time. */
  function moveDay(event) {
    if (!(event.key in STEPS)) return;
    event.preventDefault();
    const days = [...event.currentTarget.querySelectorAll('button.day')];
    const next = days[days.indexOf(event.target) + STEPS[event.key]];
    // A narrow window hides the oldest weeks.
    if (!next?.offsetParent) return;
    event.target.tabIndex = -1;
    next.tabIndex = 0;
    atDay = next.dataset.date;
    next.focus();
  }

  /** A narrower window can hide the week that holds the Tab stop: it moves to today then. */
  function keepStopInSight(weeks) {
    new ResizeObserver(() => {
      const stop = weeks.querySelector('button.day[tabindex="0"]');
      if (!stop || stop.offsetParent) return;
      stop.tabIndex = -1;
      [...weeks.querySelectorAll('button.day')].at(-1).tabIndex = 0;
    }).observe(weeks);
  }

  /** Weeks as columns, Monday at the top, darker where more were sent. */
  function calendar(figures) {
    const weeks = [];
    for (let i = 0; i < figures.days.length; i += 7) weeks.push(figures.days.slice(i, i + 7));
    const monthOf = (week) => Number(week[0].date.slice(5, 7)) - 1;
    const stop = figures.days.some((day) => day.date === atDay) ? atDay : figures.days.at(-1)?.date;
    const columns = weeks.map((week, w) => h('div', { class: w < weeks.length - 30 ? 'week old' : 'week' },
      h('span', { class: 'month', 'aria-hidden': 'true' }, w && monthOf(week) !== monthOf(weeks[w - 1]) ? MONTHS[monthOf(week)] : ''),
      Array.from({ length: 7 }, (_, d) => {
        const day = week[d];
        if (!day) return h('span', { class: 'day later', 'aria-hidden': 'true' });
        const n = day.ids.length;
        const label = `${showDate(day.date)}: ${plural(n, 'application')}`;
        return h('button', {
          type: 'button', class: 'day', tabindex: day.date === stop ? '0' : '-1', 'data-date': day.date, 'aria-label': label, title: label, style: `opacity: ${LEVELS[Math.min(n, 3)]}`,
          onclick: () => { atDay = day.date; pick(n ? `${plural(n, 'application')} on ${showDate(day.date)}` : `No applications on ${showDate(day.date)}`, day.ids); },
        });
      })));
    const grid = h('div', { class: 'weeks', onkeydown: moveDay }, columns);
    keepStopInSight(grid);
    return h('section', { class: 'ov-days', 'aria-label': 'Days you applied' },
      h('h3', {}, 'Days you applied'),
      h('div', { class: 'cal' },
        grid,
        h('div', { class: 'day-names', 'aria-hidden': 'true' }, DAY_NAMES.map((name) => h('span', {}, name)))));
  }

  const svgNode = (tag, attrs) => {
    const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
    return node;
  };
  const nameOf = (key) => STAGES.find(([k]) => k === key)?.[1] ?? ENDS.find(([k]) => k === key)?.[1];

  /** From Applied through the interviews to one column of ends on the right. */
  function sankey(figures) {
    const flows = figures.flows;
    const sum = (list) => list.reduce((n, flow) => n + flow.ids.length, 0);
    const into = (key) => flows.filter((flow) => flow.to === key);
    const total = sum(flows.filter((flow) => flow.from === 'applied'));
    if (!total) return h('p', { class: 'sub ov-none' }, 'No applications were sent in this period.');
    const unit = TALL / total;
    const height = (n) => n * unit;

    // Each node's top and size. Interviews start at the top; the ends stack with gaps.
    const nodes = { applied: { x: X.applied, y: TOP, n: total } };
    for (const [key] of STAGES.slice(1)) nodes[key] = { x: X[key], y: TOP, n: sum(into(key)) };
    let y = TOP;
    for (const [key] of ENDS) {
      const n = sum(into(key));
      nodes[key] = { x: X.end, y, n };
      y += Math.max(height(n), 3) + GAP;
    }

    const svg = svgNode('svg', { viewBox: `0 0 1000 ${HIGH}`, preserveAspectRatio: 'none', role: 'img', 'aria-label': `Where ${total} applications ended up` });
    // Bands leave a node in order (next interview, then the ends) and arrive at an end with
    // the furthest stage on top, so they cross as little as possible.
    const target = (flow) => [...STAGES.map(([k]) => k), ...ENDS.map(([k]) => k)].indexOf(flow.to);
    const stage = (flow) => STAGES.findIndex(([k]) => k === flow.from);
    const stack = (list, key, compare) => {
      const offsets = new Map();
      const used = {};
      for (const flow of [...list].sort(compare)) {
        offsets.set(flow, used[flow[key]] ?? 0);
        used[flow[key]] = (used[flow[key]] ?? 0) + height(flow.ids.length);
      }
      return offsets;
    };
    const leaving = stack(flows, 'from', (a, b) => target(a) - target(b));
    const arriving = stack(flows, 'to', (a, b) => stage(b) - stage(a));
    for (const flow of flows) {
      const from = nodes[flow.from];
      const to = nodes[flow.to];
      const thick = height(flow.ids.length);
      const y0 = from.y + leaving.get(flow);
      const y1 = to.y + arriving.get(flow);
      const x0 = from.x + NODE;
      const x1 = to.x;
      const mid = (x0 + x1) / 2;
      const end = ENDS.find(([k]) => k === flow.to);
      const band = svgNode('path', {
        d: `M${x0} ${y0}C${mid} ${y0} ${mid} ${y1} ${x1} ${y1}V${y1 + thick}C${mid} ${y1 + thick} ${mid} ${y0 + thick} ${x0} ${y0 + thick}Z`,
        class: 'band', style: end ? `fill: ${end[3]}; fill-opacity: ${end[4]}` : 'fill: var(--talk); fill-opacity: 0.28',
      });
      band.append(svgNode('title', {}));
      band.firstChild.textContent = `${nameOf(flow.from)} to ${nameOf(flow.to)}: ${flow.ids.length}`;
      band.addEventListener('click', () => pick(`${nameOf(flow.from)} to ${nameOf(flow.to)}`, flow.ids));
      svg.append(band);
    }
    const colour = (key) => (key === 'applied' ? 'var(--sub)' : key.startsWith('interview') ? 'var(--talk)' : key === 'accepted' ? 'var(--yes)' : 'var(--sub)');
    for (const [key, node] of Object.entries(nodes)) {
      if (node.n) svg.append(svgNode('rect', { x: node.x, y: node.y, width: NODE, height: Math.max(height(node.n), 3), style: `fill: ${colour(key)}` }));
    }

    const idsOf = (key) => (key === 'applied' ? flows.filter((f) => f.from === key) : into(key)).flatMap((f) => f.ids);
    const label = (key, style, color) => h('button', {
      type: 'button', class: 'node-label', style: `${style}; color: ${color}`, onclick: () => pick(nameOf(key), idsOf(key)),
    }, key.startsWith('interview')
      ? [h('span', { class: 'long' }, nameOf(key)), h('span', { class: 'short', 'aria-hidden': 'true' }, `Int. ${key.slice(-1)}`)]
      : nameOf(key), ' · ', h('b', {}, String(nodes[key].n)));
    const labels = [
      ...STAGES.filter(([key]) => key === 'applied' || nodes[key].n).map(([key]) => label(key, `left: ${X[key] / 10}%; top: 0`, key === 'applied' ? 'var(--text)' : 'var(--talk)')),
      ...ENDS.map(([key, , color]) => label(key, `left: calc(100% + 10px); top: ${((nodes[key].y + Math.max(height(nodes[key].n), 3) / 2) / HIGH) * 100}%; transform: translateY(-50%)`, color)),
    ];
    return h('div', { class: 'sankey' }, svg, labels);
  }

  function flowsSection(figures) {
    return h('section', { class: 'ov-flows', 'aria-label': 'Where applications end up' },
      h('div', { class: 'section-head' },
        h('h3', {}, 'Where they end up'),
        h('div', { class: 'periods', role: 'group', 'aria-label': 'Period' }, PERIODS.map(([key, name]) => h('button', {
          type: 'button', 'aria-pressed': String(period === key),
          onclick: () => { period = key; draw().then(() => $(`.periods [aria-pressed="true"]`)?.focus()); },
        }, name)))),
      sankey(figures),
      h('span', { class: 'note-line' }, 'No reply: no answer after 60 days. The status stays as it is'));
  }

  /** How long answers take, as medians in calendar days over the chosen period. */
  const ANSWERS = {
    'applied>interview': 'Applied to an interview',
    'applied>rejected': 'Applied to a rejection, no interview',
    'interview>rejected': 'Last interview to a rejection',
  };

  function answersSection(figures) {
    const longest = Math.max(1, ...figures.answers.map((a) => a.median ?? 0));
    const rows = figures.answers.map((answer) => {
      const name = ANSWERS[`${answer.from}>${answer.to}`];
      const counted = plural(answer.ids.length, 'application');
      if (answer.median === null) {
        return h('div', { class: 'wait-row' },
          h('span', { class: 'wait-name' }, name), h('span', {}), h('span', { class: 'wait-days sub' }, 'None yet'));
      }
      return h('button', {
        type: 'button', class: 'wait-row', 'aria-label': `${name}: median ${plural(answer.median, 'day')}, from ${counted}`,
        onclick: () => pick(name, answer.ids),
      },
      h('span', { class: 'wait-name' }, name, h('span', { class: 'sub' }, ` · ${counted}`)),
      h('span', { class: 'wait-bar', 'aria-hidden': 'true' }, h('span', { style: `width: ${((answer.median / longest) * 100).toFixed(1)}%; background: var(--sub)` })),
      h('span', { class: 'wait-days' }, h('b', {}, number(answer.median)), answer.median === 1 ? ' day' : ' days'));
    });
    return h('section', { class: 'ov-waits ov-answers', 'aria-label': 'How long answers take' },
      h('div', { class: 'section-head' },
        h('h3', {}, 'How long answers take'),
        h('span', { class: 'note-line' }, `Median calendar days · ${periodName()}, as chosen above`)),
      rows);
  }

  function waitsSection(figures) {
    const byId = new Map(state.apps.map((app) => [app.id, app]));
    const rows = figures.waits.map((wait, i) => {
      const app = byId.get(wait.id);
      if (!app) return null;
      return h('button', {
        type: 'button', class: 'wait-row', 'aria-label': `${app.job_title}${app.company ? ` at ${app.company}` : ''}, waiting ${plural(wait.days, 'day')}`,
        onclick: () => showJob(app.id),
      },
      h('span', { class: 'wait-name' }, app.job_title, app.company && h('span', { class: 'sub' }, ` · ${app.company}`)),
      h('span', { class: 'wait-bar', 'aria-hidden': 'true' }, h('span', { style: `width: ${Math.min(100, (wait.days / 60) * 100).toFixed(1)}%; background: ${i ? 'var(--sub)' : 'var(--text)'}` })),
      h('span', { class: 'wait-days' }, h('b', {}, String(wait.days)), wait.days === 1 ? ' day' : ' days'));
    });
    const past = figures.no_reply.length;
    return h('section', { class: 'ov-waits', 'aria-label': 'Longest waits' },
      h('div', { class: 'section-head' },
        h('h3', {}, 'Waiting longest'),
        h('span', { class: 'note-line' }, 'A full bar is 60 days, then it counts as No reply')),
      rows.some(Boolean) ? rows : h('p', { class: 'sub' }, 'Nothing is waiting for an answer.'),
      past > 0 && h('button', { type: 'button', class: 'quiet more-waits', onclick: () => pick('No reply', figures.no_reply) },
        `${past} ${figures.waits.length ? 'more ' : ''}passed 60 days · show them`));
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
    const figures = await invoke('overview', { period });
    if (asked !== newest || state.selected) return;
    if (!figures.counts.total) {
      $('#detail').replaceChildren(h('div', { class: 'empty' },
        h('h2', {}, 'No applications yet'),
        h('p', {}, 'Add one by hand. Your week, active days and outcomes appear here after the first one.'),
        h('button', { type: 'button', class: 'primary', onclick: () => form.open() }, 'New application')));
      return;
    }
    const onDay = document.activeElement?.matches('button.day');
    $('#detail').replaceChildren(h('div', { class: 'overview' },
      header(figures), calendar(figures), flowsSection(figures), pickedList(), answersSection(figures), waitsSection(figures)));
    // Drawing again must not throw a keyboard user out of the calendar.
    if (onDay) $('button.day[tabindex="0"]')?.focus({ preventScroll: true });
  }

  return { draw };
})();
