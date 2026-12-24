/* One wall calendar for every date field: click-only, Monday first, dates as DD.MM.YYYY. */

const calendar = (() => {
  const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  let field = null;
  let view = 'days';
  // The month shown, and the first year of the year page.
  let shown = { year: 0, month: 0 };
  let firstYear = 0;
  const box = h('div', { class: 'calendar', role: 'dialog', 'aria-label': 'Choose a date' });

  /** DD.MM.YYYY as { year, month (0-11), day }, or null. */
  function parse(text) {
    const match = /^(\d{2})\.(\d{2})\.(\d{4})$/.exec(text ?? '');
    return match ? { day: Number(match[1]), month: Number(match[2]) - 1, year: Number(match[3]) } : null;
  }
  const two = (n) => String(n).padStart(2, '0');
  const german = (year, month, day) => `${two(day)}.${two(month + 1)}.${year}`;

  function fill(value) {
    field.value = value;
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.dispatchEvent(new Event('change', { bubbles: true }));
    close();
  }

  function cell(label, { picked, now, muted, aria, onclick }) {
    const classes = ['cal-cell', picked && 'picked', now && 'now', muted && 'muted'].filter(Boolean).join(' ');
    return h('button', { type: 'button', class: classes, 'aria-label': aria ?? label, 'aria-pressed': String(Boolean(picked)), 'aria-current': now ? 'date' : null, onclick }, label);
  }

  function draw() {
    const today = parse(germanToday());
    const picked = parse(field.value);
    const head = (label, open, expanded) => h('button', { type: 'button', class: 'cal-head', 'aria-expanded': String(expanded), onclick: open },
      label, icon('m6 9 6 6 6-6'));
    const step = (by) => {
      if (view === 'days') {
        const moved = new Date(shown.year, shown.month + by, 1);
        shown = { year: moved.getFullYear(), month: moved.getMonth() };
      } else if (view === 'months') {
        shown.year += by;
      } else {
        firstYear += 12 * by;
      }
      draw();
    };
    const [before, after] = { days: ['Month before', 'Month after'], months: ['Year before', 'Year after'], years: ['Earlier years', 'Later years'] }[view];

    let grid;
    if (view === 'days') {
      const first = new Date(shown.year, shown.month, 1);
      const start = new Date(first);
      start.setDate(1 - ((first.getDay() + 6) % 7));
      const days = Array.from({ length: 42 }, (_, i) => new Date(start.getFullYear(), start.getMonth(), start.getDate() + i));
      grid = [
        h('div', { class: 'cal-weekdays', 'aria-hidden': 'true' }, ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'].map((d) => h('span', {}, d))),
        h('div', { class: 'cal-days' }, days.map((d) => {
          const is = (date) => date && date.year === d.getFullYear() && date.month === d.getMonth() && date.day === d.getDate();
          return cell(String(d.getDate()), {
            picked: is(picked), now: is(today), muted: d.getMonth() !== shown.month,
            aria: d.toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }),
            onclick: () => fill(german(d.getFullYear(), d.getMonth(), d.getDate())),
          });
        })),
      ];
    } else if (view === 'months') {
      grid = [h('div', { class: 'cal-grid' }, MONTHS.map((name, month) => cell(name.slice(0, 3), {
        picked: month === shown.month, now: today.year === shown.year && today.month === month, aria: `${name} ${shown.year}`,
        onclick: () => { shown.month = month; view = 'days'; draw(); },
      })))];
    } else {
      grid = [h('div', { class: 'cal-grid' }, Array.from({ length: 12 }, (_, i) => firstYear + i).map((year) => cell(String(year), {
        picked: year === shown.year, now: year === today.year,
        onclick: () => { shown.year = year; view = 'months'; draw(); },
      })))];
    }

    box.replaceChildren(
      h('div', { class: 'cal-top' },
        h('span', { class: 'cal-heads' },
          head(MONTHS[shown.month], () => { view = view === 'months' ? 'days' : 'months'; draw(); }, view === 'months'),
          head(view === 'years' ? `${firstYear}–${firstYear + 11}` : String(shown.year), () => {
            firstYear = shown.year - 7;
            view = view === 'years' ? 'days' : 'years';
            draw();
          }, view === 'years')),
        h('span', { class: 'cal-arrows' },
          h('button', { type: 'button', class: 'cal-arrow', 'aria-label': before, onclick: () => step(-1) }, icon('m15 6-6 6 6 6')),
          h('button', { type: 'button', class: 'cal-arrow', 'aria-label': after, onclick: () => step(1) }, icon('m9 6 6 6-6 6')))),
      ...grid,
      h('div', { class: 'cal-foot' },
        h('button', { type: 'button', class: 'quiet', onclick: () => fill('') }, 'Clear'),
        h('span', {}, { days: `Today is ${germanToday()}`, months: 'Pick a month', years: 'Pick a year' }[view])));
    (box.querySelector('.cal-cell.picked') ?? box.querySelector('.cal-cell.now') ?? box.querySelector('.cal-cell'))?.focus();
  }

  function open(input) {
    field = input;
    const start = parse(input.value) ?? parse(germanToday());
    shown = { year: start.year, month: start.month };
    view = 'days';
    // Inside an open dialog the calendar must sit in it, or the dialog would make it inert.
    (input.closest('dialog') ?? document.body).append(box);
    field.setAttribute('aria-expanded', 'true');
    draw();
    // Below the field if it fits, else above it, else as low as the window allows.
    const place = input.getBoundingClientRect();
    const height = box.offsetHeight;
    box.style.left = `${Math.max(8, Math.min(place.left, window.innerWidth - box.offsetWidth - 8))}px`;
    const top = place.bottom + 4 + height <= window.innerHeight - 8 ? place.bottom + 4
      : place.top - 4 - height >= 8 ? place.top - 4 - height
        : Math.max(8, window.innerHeight - height - 8);
    box.style.top = `${top}px`;
  }

  function close() {
    if (!field) return;
    field.setAttribute('aria-expanded', 'false');
    const back = field;
    field = null;
    box.remove();
    back.focus();
  }

  // Escape and a click elsewhere close the calendar, and only the calendar.
  document.addEventListener('keydown', (event) => {
    if (field && event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  }, true);
  document.addEventListener('pointerdown', (event) => {
    if (field && !box.contains(event.target) && event.target !== field) close();
  }, true);

  /** Makes `input` a date field: not typeable, opening the calendar when clicked. */
  function attach(input) {
    input.readOnly = true;
    input.classList.add('date-field');
    input.setAttribute('aria-haspopup', 'dialog');
    input.addEventListener('click', () => (field === input ? close() : open(input)));
    input.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' || event.key === ' ' || event.key === 'ArrowDown') {
        event.preventDefault();
        open(input);
      }
    });
    return input;
  }

  return { attach };
})();
