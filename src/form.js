'use strict';

/* The popup for adding and editing an application. */

const form = (() => {
  const dialog = $('#form-dialog');
  const element = $('#form');
  const problem = $('#form-problem');
  const save = $('#save');
  let limits = {};
  let editing = null;
  let saved = async () => {};
  let busy = false;

  const inputs = () => [...element.elements].filter((input) => input.name);

  /** Shows which values are too long. Nothing is ever cut: Save stays off until they fit. */
  function checkLengths() {
    let over = false;
    for (const input of inputs()) {
      const limit = limits[input.name];
      if (!limit) continue;
      const length = [...input.value.trim()].length;
      let note = input.parentElement.querySelector('.problem');
      if (length > limit) {
        over = true;
        if (!note) {
          note = h('span', { class: 'problem', role: 'alert' });
          input.parentElement.append(note);
        }
        note.textContent = `Shorten the ${input.dataset.name} to save: ${length} of ${limit} characters. Nothing is cut for you.`;
        if (input.name === 'notes') $('#tracking').open = true;
      } else {
        note?.remove();
      }
    }
    save.disabled = over || busy;
  }

  function trackingHint() {
    const applied = element.elements.applied_date.value;
    $('#tracking-hint').textContent = applied ? `applied ${applied}` : '';
  }

  function values(app) {
    return {
      job_title: app.job_title, company: app.company, city: app.city, link: app.link, notes: app.notes,
      salary: app.salary === null ? '' : String(app.salary).replace('.', ','),
      currency: app.currency,
      applied_date: showDate(app.applied_date),
      offer_date: showDate(app.offer_date),
    };
  }

  function open(app) {
    editing = app?.id ?? null;
    element.reset();
    problem.hidden = true;
    $('#tracking').open = false;
    $('#form-heading').textContent = app ? 'Edit application' : 'New application';
    const shown = app ? values(app) : { applied_date: germanToday() };
    // An imported record may use a currency that is not in the list.
    const currency = element.elements.currency;
    if (shown.currency && ![...currency.options].some((o) => o.value === shown.currency)) currency.add(new Option(shown.currency));
    for (const [name, value] of Object.entries(shown)) element.elements[name].value = value ?? '';
    checkLengths();
    trackingHint();
    dialog.showModal();
    element.elements.job_title.focus();
  }

  const germanToday = () => new Intl.DateTimeFormat('de-DE', { timeZone: 'Europe/Berlin', day: '2-digit', month: '2-digit', year: 'numeric' }).format(new Date());

  element.addEventListener('input', () => {
    problem.hidden = true;
    checkLengths();
    trackingHint();
  });

  element.addEventListener('submit', async (event) => {
    event.preventDefault();
    if (save.disabled) return;
    busy = true;
    save.disabled = true;
    const fields = Object.fromEntries(new FormData(element));
    try {
      const app = editing ? await invoke('update', { id: editing, fields }) : await invoke('create', { fields });
      dialog.close();
      await saved(app);
    } catch (message) {
      problem.textContent = message;
      problem.hidden = false;
      problem.scrollIntoView({ block: 'nearest' });
    } finally {
      busy = false;
      checkLengths();
    }
  });

  return {
    open,
    async setUp(whenSaved) {
      saved = whenSaved;
      limits = (await invoke('rules')).limits;
    },
  };
})();
