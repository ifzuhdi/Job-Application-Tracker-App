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
  // Fields typed in since the form opened: reading never overwrites them.
  const typed = new Set();
  // Counts readings, so one that was stopped or outlived the form is ignored when it ends.
  let reading = 0;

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
    save.textContent = app && !editing ? 'Save anyway' : 'Save';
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
      posted_date: showDate(app.posted_date),
      deadline: showDate(app.deadline),
    };
  }

  /** Which of the link box, reading card, failure and banner shows. */
  function showStep(step, detail = {}) {
    $('#link-box').hidden = step !== 'link';
    $('#link-field').hidden = step === 'link';
    $('#reading-card').hidden = step !== 'reading';
    $('#hide-reading').hidden = step !== 'reading';
    $('#read-failed').hidden = step !== 'failed';
    $('#filled-from').hidden = step !== 'filled';
    $('#link-problem').hidden = true;
    $('#link-read').disabled = false;
    $('#reading-text').textContent = detail.host ? `Reading the posting on ${detail.host}.` : '';
    $('#read-failed-text').textContent = detail.message ?? '';
    $('#paste-problem').hidden = true;
    notInPosting(detail.missing ?? []);
  }

  /** Marks the city as not in the posting, so it reads as a gap to fill, not an oversight. */
  function notInPosting(missing) {
    const city = missing.includes('city');
    $('#city-label').textContent = city ? 'City · Not in the posting' : 'City';
    $('#city-field').classList.toggle('missing', city);
  }

  const hostOf = (link) => (link.match(/^https?:\/\/(?:www\.)?([^/\s?#]+\.[^/\s?#]+)/i) || [])[1] || '';

  /** Reads a posting link into the form. Typed fields are kept; nothing is saved. */
  async function readLink(link) {
    link = link.trim();
    const host = hostOf(link);
    if (!host) {
      $('#link-problem').hidden = false;
      $('#link-input').focus();
      return;
    }
    const mine = ++reading;
    dropPosting();
    element.elements.link.value = link;
    conflicts.clear();
    filledNow.clear();
    showStep('reading', { host });
    bar.reading(host);
    try {
      const draft = await invoke('read_link', { link, progress: progress(mine, link) });
      if (mine === reading) {
        fill(draft);
        if (!posting) printPosting(link);
        model.offer(draft);
        askReplace();
      }
    } catch (failed) {
      if (mine !== reading) return;
      if (failed?.kind === 'NotALink') {
        showStep('link');
        $('#link-problem').hidden = false;
      } else {
        showStep('failed', { message: failed?.message ?? String(failed) });
      }
    }
    if (mine === reading) bar.done();
  }

  /** Fields appear as they are found; the bar moves on with each stage. */
  function progress(mine, link) {
    const channel = new window.__TAURI__.core.Channel();
    channel.onmessage = (news) => {
      if (mine !== reading) return;
      if (news.stage) bar.stage(news.stage);
      if (news.stage === 'sorting') {
        $('#reading-text').textContent += ' Sorting tasks and qualifications.';
        // The page was read. Sorting takes minutes, so the PDF must not wait for it: Save may come first.
        if (link) printPosting(link);
      }
      if (news.field) {
        setField(news.field, news.value);
        checkLengths();
      }
    };
    return channel;
  }

  const FILLED = ['job_title', 'company', 'city', 'salary', 'currency', 'posted_date', 'deadline', 'profile', 'tasks', 'quals'];
  const SHOWN = { city: 'city', salary: 'salary', deadline: 'closing date' };

  /** One found value into its field, unless the field was typed in. */
  function setField(name, value) {
    if (!value || typed.has(name) || !FILLED.includes(name)) return;
    const currency = element.elements.currency;
    if (name === 'posted_date' || name === 'deadline') value = showDate(value);
    if (name === 'salary') value = value.replace('.', ',');
    if (onlyEmpty) {
      // A saved job keeps what it has; different text from the link is offered for replacing.
      if (name === 'currency' && !filledNow.has('salary')) return;
      const now = element.elements[name].value;
      if (name !== 'currency' && now.trim()) {
        if (tidy(now) !== tidy(value)) conflicts.set(name, value);
        return;
      }
    }
    if (name === 'currency' && ![...currency.options].some((o) => o.value === value)) currency.add(new Option(value));
    element.elements[name].value = value;
    filledNow.add(name);
  }

  const tidy = (text) => text.split(/\s+/).join(' ').trim();
  /** Filling a saved job from its link touches empty fields only. */
  let onlyEmpty = false;
  const conflicts = new Map();
  const filledNow = new Set();
  const LABELS = { job_title: 'Job title', company: 'Company', city: 'City', salary: 'Salary', posted_date: 'Posted date', deadline: 'Apply by', profile: 'Company profile', tasks: 'Tasks', quals: 'Qualifications' };

  /** Asks before the link's text replaces text the job already has. Nothing is saved here. */
  function askReplace() {
    if (!conflicts.size) return;
    const names = [...conflicts.keys()].map((name) => LABELS[name]);
    const has = names.length === 1 ? 'it' : names.length === 2 ? 'both' : 'all of them';
    $('#replace-text').textContent = `The link has ${list(names)}, and this job already has ${has}. Empty fields were filled.`;
    $('#replace-dialog').showModal();
  }
  $('#replace-keep').addEventListener('click', () => {
    conflicts.clear();
    $('#replace-dialog').close();
  });
  $('#replace-yes').addEventListener('click', () => {
    for (const [name, value] of conflicts) element.elements[name].value = value;
    conflicts.clear();
    checkLengths();
    $('#replace-dialog').close();
  });

  function fill(draft) {
    for (const name of FILLED) setField(name, draft[name]);
    element.elements.link.value = draft.link;
    const missing = Object.keys(SHOWN).filter((name) => !draft[name] && !element.elements[name].value.trim());
    const anything = FILLED.some((name) => draft[name]);
    showStep('filled', { missing: anything ? missing : [] });
    const from = draft.source === 'text' ? 'your text' : draft.source;
    $('#filled-from-text').textContent = anything ? `Filled in from ${from}` : `Nothing to fill in from ${from}`;
    $('#filled-from-hint').textContent = !anything
      ? `The ${draft.source === 'text' ? 'text' : 'page'} doesn\u2019t say which job it is. Fill in the fields yourself.`
      : missing.length
        ? `The ${list(missing.map((name) => SHOWN[name]))} ${missing.length > 1 ? 'weren\u2019t' : 'wasn\u2019t'} in the posting. Add what you know.`
        : 'Check the fields, then save.';
    checkLengths();
    trackingHint();
    checkEarlier();
  }

  const list = (words) => (words.length > 1 ? `${words.slice(0, -1).join(', ')} and ${words.at(-1)}` : words[0]);

  $('#link-read').addEventListener('click', () => readLink($('#link-input').value));
  $('#link-input').addEventListener('keydown', (event) => {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    readLink($('#link-input').value);
  });
  $('#link-input').addEventListener('input', () => { $('#link-problem').hidden = true; });
  $('#reading-stop').addEventListener('click', () => {
    reading++;
    dropPosting();
    bar.hide();
    showStep('link');
    $('#link-input').focus();
  });
  $('#read-again').addEventListener('click', () => readLink(element.elements.link.value));

  /** The posting's text, pasted when the site could not be read, goes through the same reading. */
  $('#read-text').addEventListener('click', async () => {
    const text = $('#pasted-text').value;
    if (!text.trim()) {
      $('#paste-problem').hidden = false;
      $('#pasted-text').focus();
      return;
    }
    const mine = ++reading;
    showStep('reading', { host: '' });
    $('#reading-text').textContent = 'Reading your text.';
    bar.reading('');
    try {
      const draft = await invoke('read_text', { text, progress: progress(mine) });
      if (mine === reading) {
        fill({ ...draft, link: element.elements.link.value });
        model.offer(draft);
      }
    } catch (failed) {
      if (mine === reading) showStep('failed', { message: failed?.message ?? String(failed) });
    }
    if (mine === reading) bar.done();
  });
  $('#pasted-text').addEventListener('input', () => { $('#paste-problem').hidden = true; });
  // Closing stops the reading, unless the form was only hidden to browse meanwhile.
  let hiding = false;
  dialog.addEventListener('close', () => {
    if (hiding) {
      hiding = false;
      return;
    }
    reading++;
    bar.hide();
    dropPosting();
  });

  /** The small bar that stands in for the hidden form. One link is read at a time. */
  const bar = (() => {
    const box = $('#reading-bar');
    let state = 'off';
    let host = '';
    const show = (title, sub, width) => {
      $('#reading-bar-title').textContent = title;
      $('#reading-bar-sub').textContent = sub;
      $('#reading-bar-fill').style.width = width;
    };
    const STAGES = { downloading: ['Downloading the page', '20%'], rendering: ['Opening the page as a browser would', '45%'], sorting: ['Sorting tasks and qualifications', '70%'] };
    return {
      get busy() { return state !== 'off'; },
      reading(site) { state = 'reading'; host = site; show(`Reading ${host || 'your text'}`, STAGES.downloading[0], STAGES.downloading[1]); },
      stage(name) {
        if (state !== 'reading' || !STAGES[name]) return;
        show(`Reading ${host || 'your text'}`, ...STAGES[name]);
      },
      done() {
        if (state === 'off') return;
        state = 'ready';
        const title = element.elements.job_title.value.trim();
        const company = element.elements.company.value.trim();
        const failed = !$('#read-failed').hidden;
        show(failed ? 'This link couldn\u2019t be read' : 'Ready to check', failed ? 'Show it to paste the text' : [title, company].filter(Boolean).join(' · ') || 'Nothing found to fill in', '100%');
      },
      hide() { state = 'off'; box.hidden = true; },
      put(shown) { box.hidden = !shown || state === 'off'; },
    };
  })();

  /**
   * The model that sorts a posting's text. It is downloaded only when asked, the first time a
   * posting needs it; "Not now" holds until the app is closed. The download carries on while
   * the form is closed, and its card shows again when the form opens.
   */
  const model = (() => {
    const number = (bytes) => (bytes / 1e9).toFixed(1).replace('.', ',');
    const gb = (bytes) => `${number(bytes)} GB`;
    let now = { state: 'missing', done: 0, total: 0 };
    let downloading = false;
    let notNow = false;
    let wanted = false;
    let problem = null;
    const show = () => {
      const card = wanted && now.state !== 'ready' ? (downloading ? 'progress' : problem || now.state === 'partial' ? 'failed' : notNow ? null : 'ask') : null;
      $('#model-ask').hidden = card !== 'ask';
      $('#model-progress').hidden = card !== 'progress';
      $('#model-failed').hidden = card !== 'failed';
      $('#model-ask [data-model-size]').textContent = gb(now.total);
      $('#model-download').textContent = `Download ${gb(now.total)}`;
      const share = now.total ? Math.round((now.done / now.total) * 100) : 0;
      $('#model-progress-text').textContent = `${number(now.done)} of ${gb(now.total)}`;
      $('#model-progress-fill').style.width = `${share}%`;
      $('#model-progress').querySelector('[role=progressbar]').setAttribute('aria-valuenow', share);
      if (problem?.kind === 'Damaged') {
        $('#model-failed-title').textContent = 'The download was damaged';
        $('#model-failed-text').textContent = 'It was thrown away and not used. Download it again.';
        $('#model-resume').textContent = 'Download again';
      } else if (problem?.kind === 'Disk') {
        $('#model-failed-title').textContent = 'The model couldn’t be saved';
        $('#model-failed-text').textContent = `${problem.message} What came so far is kept.`;
        $('#model-resume').textContent = 'Resume download';
      } else if (!now.done) {
        $('#model-failed-title').textContent = 'The download couldn’t start';
        $('#model-failed-text').textContent = 'Check your connection, then try again.';
        $('#model-resume').textContent = 'Try again';
      } else {
        $('#model-failed-title').textContent = `The download stopped at ${gb(now.done)}`;
        $('#model-failed-text').textContent = 'Check your connection. It carries on from where it stopped.';
        $('#model-resume').textContent = 'Resume download';
      }
    };
    const download = async () => {
      if (downloading) return;
      downloading = true;
      problem = null;
      show();
      const progress = new window.__TAURI__.core.Channel();
      progress.onmessage = (done) => { now = { ...now, done }; show(); };
      try {
        await invoke('download_model', { progress });
        now = { ...now, state: 'ready', done: now.total };
      } catch (failed) {
        problem = failed;
        now = await invoke('model_state').catch(() => now);
      }
      downloading = false;
      show();
    };
    $('#model-download').addEventListener('click', download);
    $('#model-resume').addEventListener('click', download);
    $('#model-not-now').addEventListener('click', () => { notNow = true; show(); });
    return {
      /** After reading: asks for the model when the posting's own data left its text unsorted. */
      async offer(draft) {
        if (draft.tasks || draft.quals) return;
        if (!downloading) now = await invoke('model_state').catch(() => now);
        wanted = true;
        show();
      },
      /** A new form starts without the card, unless a download is running. */
      reset() { wanted = downloading; show(); },
    };
  })();

  $('#hide-reading').addEventListener('click', () => {
    hiding = true;
    dialog.close();
    bar.put(true);
  });
  const showAgain = () => {
    bar.put(false);
    dialog.showModal();
  };
  $('#reading-bar-show').addEventListener('click', showAgain);

  /** `field` names the input to start in; the job title otherwise. A `link` starts reading it. */
  function open(app, field = 'job_title', link = '') {
    // A hidden form still reading or waiting to be checked comes back first, so it is never lost.
    if (bar.busy && !dialog.open) {
      showAgain();
      return;
    }
    editing = app?.id ?? null;
    onlyEmpty = Boolean(app && link);
    dropPosting();
    element.reset();
    typed.clear();
    reading++;
    showStep(app ? 'edit' : 'link');
    model.reset();
    $('#link-input').value = '';
    $('#pasted-text').value = '';
    problem.hidden = true;
    $('#form-refused').hidden = true;
    needCompany(false);
    showFormFiles(!app);
    $('#tracking').open = false;
    $('#form-heading').textContent = app ? 'Edit application' : 'New application';
    const shown = app ? values(app) : { applied_date: germanToday(), status: 'no_answer' };
    opened = { status: shown.status, date: shown.status_date ?? '' };
    // An older record may use a currency that is not in the list.
    const currency = element.elements.currency;
    if (shown.currency && ![...currency.options].some((o) => o.value === shown.currency)) currency.add(new Option(shown.currency));
    for (const [name, value] of Object.entries(shown)) element.elements[name].value = value ?? '';
    checkLengths();
    trackingHint();
    $('#form-earlier').hidden = true;
    checkEarlier();
    dialog.showModal();
    if (app) element.elements[field].focus();
    else $('#link-input').focus();
    if (link) {
      $('#link-input').value = link;
      readLink(link);
    }
  }

  /** Marks the company as missing, or not, with the reason beside it. */
  function needCompany(missing) {
    $('#company-field').classList.toggle('missing', missing);
    $('#company-problem').hidden = !missing;
  }

  /* Files for a new job: ticked templates and added files, copied in once it is saved. */
  let formFiles = [];
  let ticksShown = false;

  async function showFormFiles(shown) {
    formFiles = [];
    ticksShown = false;
    showAdded();
    $('#form-files').hidden = !shown;
    $('#form-ticks').replaceChildren();
    if (!shown) return;
    try {
      const { templates, ticked } = await invoke('template_picker');
      $('#form-ticks').replaceChildren(...templateTicks(templates, ticked, false));
      ticksShown = true;
    } catch {
      // Without a working folder there are no templates; the form still saves as usual.
      $('#form-files').hidden = true;
    }
  }

  function showAdded() {
    $('#form-added').replaceChildren(...formFiles.map((path, at) => {
      const name = path.split(/[\\/]/).pop();
      return folderRow(name, 'Copied in when you save', 'Remove', () => { formFiles.splice(at, 1); showAdded(); });
    }));
  }

  function addToForm(paths) {
    formFiles.push(...paths.filter((path) => !formFiles.includes(path)));
    showAdded();
  }
  $('#form-add-files').addEventListener('click', async () => addToForm(await invoke('pick_files')));
  dropPlaces['form-files'] = (target, paths) => addToForm(paths);

  /** Copies the new job's files in. The job is saved already, so a failure is only reported. */
  async function copyFormFiles(app) {
    const result = { copied: [], skipped: [] };
    try {
      if (ticksShown) {
        const fromTemplates = await invoke('add_from_templates', { id: app.id, picks: pickedTicks($('#form-ticks')) });
        result.copied.push(...fromTemplates.copied);
        result.skipped.push(...fromTemplates.skipped);
      }
      if (formFiles.length) {
        const fromFiles = await invoke('add_files', { id: app.id, paths: formFiles });
        result.copied.push(...fromFiles.copied);
        result.skipped.push(...fromFiles.skipped);
      }
    } catch (message) {
      state.problems = { id: app.id, texts: [`The job is saved, but its files could not all be copied in: ${message}`] };
    }
    if (result.copied.length || result.skipped.length) added = { id: app.id, text: addedText(result) };
  }

  /**
   * The posting printed to a PDF for this form, while the form is open. Each read gets its own
   * number, so a slow print of an earlier link can never take the place of a later one.
   */
  let posting = null;
  let prints = 0;

  function printPosting(link) {
    const mine = { form: ++prints, state: 'printing' };
    mine.done = invoke('print_posting', { form: mine.form, link }).then(() => true, () => false);
    posting = mine;
    showPosting();
    mine.done.then((printed) => {
      if (posting !== mine) return;
      mine.state = printed ? 'ready' : 'failed';
      showPosting();
    });
  }

  /** Forgets this form's posting and removes its PDF, once any print of it has finished. */
  function dropPosting() {
    const old = posting;
    posting = null;
    showPosting();
    if (old) old.done.then(() => invoke('discard_posting', { form: old.form }).catch(() => {}));
  }

  const POSTING_TEXT = {
    printing: 'Saving the posting as a PDF. You can check the fields meanwhile.',
    ready: 'Posting saved as a PDF. It goes into the job folder when you save.',
    failed: 'The posting could not be saved as a PDF. The page may be taken down. The job still saves, without the PDF.',
  };
  const POSTING_ICON = { printing: 'M21 12a9 9 0 1 1-9-9', ready: 'm5 12 5 5 9-10', failed: 'M12 8v5M12 16.5v.01M10.3 4.2 2.6 18a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0z' };

  function showPosting() {
    const line = $('#posting-pdf');
    line.hidden = !posting;
    if (!posting) return;
    const mark = icon(POSTING_ICON[posting.state]);
    mark.classList.toggle('spin', posting.state === 'printing');
    line.className = `posting-pdf ${posting.state}`;
    line.setAttribute('role', posting.state === 'failed' ? 'alert' : 'status');
    line.replaceChildren(mark, h('span', {}, POSTING_TEXT[posting.state]));
  }

  /** Puts the posting into the saved job's folder once it is printed. The job is saved already. */
  async function placePosting(app, mine) {
    const problem = (text) => {
      const texts = state.problems?.id === app.id ? state.problems.texts : [];
      state.problems = { id: app.id, texts: [...texts, text] };
    };
    if (!(await mine.done)) {
      problem('The job is saved, but the posting could not be saved as a PDF. The page may be taken down.');
    } else {
      try {
        await invoke('place_posting', { id: app.id, form: mine.form });
      } catch (message) {
        problem(`The job is saved, but the posting PDF could not be put in its folder: ${message}`);
        invoke('discard_posting', { form: mine.form }).catch(() => {});
      }
    }
    if (state.selected === app.id) render();
  }

  /** Saves the job; the form closes only once it is saved. */
  async function send(fields) {
    const app = editing ? await invoke('update', { id: editing, fields }) : await invoke('create', { fields });
    if (!editing) await copyFormFiles(app);
    // Taken before closing, which would drop it; placed while the job page shows.
    const mine = posting;
    posting = null;
    dialog.close();
    await saved(app);
    if (mine) placePosting(app, mine);
  }

  /** Shows why the job was not saved; the form keeps everything that was typed. */
  function refused(failure, fields) {
    const { kind, message, detail, same } = typeof failure === 'string' ? { kind: 'refused', message: failure } : failure;
    if (kind === 'same_named') {
      // Saved once the user says whether to use that folder or make a dated one beside it.
      offerFolder(same, (choice) => send({ ...fields, same_named: choice }));
    } else if (kind === 'no_working_folder') {
      $('#no-working-dialog').showModal();
    } else if (kind === 'folder_not_made') {
      $('#form-refused-reason').textContent = `Windows said: ${detail.replace(/\.?$/, '.')} Check that the working folder can be written to, then save again.`;
      $('#form-refused').hidden = false;
      $('#form-refused').scrollIntoView({ block: 'nearest' });
    } else {
      problem.textContent = message;
      problem.hidden = false;
      problem.scrollIntoView({ block: 'nearest' });
    }
  }

  // Dates are picked on the calendar, never typed.
  for (const name of ['posted_date', 'deadline', 'status_date', 'applied_date', 'offer_date']) calendar.attach(element.elements[name]);

  element.addEventListener('input', (event) => {
    if (event.target.name) typed.add(event.target.name);
    if (event.target.name === 'company') needCompany(false);
    $('#form-refused').hidden = true;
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
    $('#form-refused').hidden = true;
    try {
      // The job folder is named after the company, so it is needed before anything is saved.
      if (!fields.company.trim() && fields.job_title.trim()) {
        needCompany(true);
        element.elements.company.focus();
        return;
      }
      await send(fields);
    } catch (failure) {
      refused(failure, fields);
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
