'use strict';

/* The popup for adding and editing an application. */

const form = (() => {
  const dialog = $('#form-dialog');
  const element = $('#form');
  const problem = $('#form-problem');
  const save = $('#save');
  let editing = null;
  let opened = {};
  let saved = async () => {};
  let busy = false;

  const inputs = () => [...element.elements].filter((input) => input.name);

  /** Shows which values are too long. Nothing is ever cut: Save stays off until they fit. */
  function checkLengths() {
    let over = false;
    for (const input of inputs()) {
      const limit = rules.limits[input.name];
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
    $('#tracking-hint').textContent = [statusName(element.elements.status.value), applied && `applied ${applied}`].filter(Boolean).join(' · ');
  }

  /** Warns when the job looks like one applied to before. Saving still works. */
  let asked = 0;
  let earlierId = null;
  async function checkEarlier() {
    const mine = ++asked;
    const fields = Object.fromEntries(new FormData(element));
    const found = await invoke('earlier', { fields, except: editing }).catch(() => []);
    if (mine !== asked) return;
    const app = state.apps.find((a) => a.id === found[0]);
    earlierId = app?.id ?? null;
    $('#form-earlier').hidden = !app;
    if (!app) return;
    const result = app.status === 'no_answer' ? 'No answer yet'
      : `${statusName(app.status)}${app.status_date ? ` on ${showDate(app.status_date)}` : ''}`;
    $('#form-earlier-when').textContent = [app.applied_date && showDate(app.applied_date), result].filter(Boolean).join(' · ');
  }
  let waiting;
  const checkSoon = () => { clearTimeout(waiting); waiting = setTimeout(checkEarlier, 250); };
  $('#form-earlier-open').addEventListener('click', () => {
    if (!earlierId) return;
    dialog.close();
    showJob(earlierId);
  });

  function values(app) {
    return {
      job_title: app.job_title, company: app.company, city: app.city, link: app.link, notes: app.notes,
      salary: app.salary === null ? '' : String(app.salary).replace('.', ','),
      currency: app.currency,
      status: app.status,
      status_date: showDate(app.status_date),
      profile: app.profile, tasks: app.tasks, quals: app.quals,
      applied_date: showDate(app.applied_date),
      offer_date: showDate(app.offer_date),
    };
  }

  /** `field` names the input to start in; the job title otherwise. */
  function open(app, field = 'job_title') {
    editing = app?.id ?? null;
    element.reset();
    problem.hidden = true;
    $('#tracking').open = false;
    $('#form-heading').textContent = app ? 'Edit application' : 'New application';
    const shown = app ? values(app) : { applied_date: germanToday(), status: 'no_answer' };
    opened = { status: shown.status, date: shown.status_date ?? '' };
    // An imported record may use a currency that is not in the list.
    const currency = element.elements.currency;
    if (shown.currency && ![...currency.options].some((o) => o.value === shown.currency)) currency.add(new Option(shown.currency));
    for (const [name, value] of Object.entries(shown)) element.elements[name].value = value ?? '';
    checkLengths();
    trackingHint();
    $('#form-earlier').hidden = true;
    checkEarlier();
    dialog.showModal();
    element.elements[field].focus();
  }

  element.addEventListener('input', (event) => {
    if (['job_title', 'company', 'city', 'link'].includes(event.target.name)) checkSoon();
    problem.hidden = true;
    checkLengths();
    trackingHint();
  });

  // A new status happened today until the user says otherwise, never on the old status's date.
  // Going back to the status the job had brings its date back, so nothing is redated by looking.
  element.elements.status.addEventListener('change', () => {
    const status = element.elements.status.value;
    const today = status === 'no_answer' ? '' : germanToday();
    element.elements.status_date.value = status === opened.status ? opened.date : today;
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
      Object.assign(rules, await invoke('rules'));
      setUpFind();
      element.elements.status.replaceChildren(...rules.statuses.map(([key, name]) => new Option(name, key)));
    },
  };
})();
