'use strict';

/* Settings: the theme, the working folder and changing it, and the backups. */

(() => {
  const dialog = $('#settings-dialog');
  const headings = {
    home: 'Settings', choose: 'Change folder', copying: 'Copying your folder', done: 'Folder copied',
    moving: 'Moving your folder', moved: 'Folder moved',
    fresh: 'Started fresh', found: 'Existing data opened', failed: 'Nothing was changed',
  };
  let view = 'home';
  let from = '';
  let picked = '';
  let checking = 0;
  let busy = false; // a change is running
  let lost = false; // no records could be opened after it

  const note = (id, text) => {
    $(id).textContent = text || '';
    $(id).hidden = !text;
  };
  const how = () => dialog.querySelector('input[name="how"]:checked').value;
  const size = (bytes) => (bytes >= 1048576
    ? `${Math.round(bytes / 1048576)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`);

  /** Puts the look on the page; `system` leaves it to Windows. */
  function showTheme(theme) {
    document.documentElement.dataset.theme = theme;
    dialog.querySelector(`input[name="theme"][value="${theme}"]`).checked = true;
  }

  async function chooseTheme(theme) {
    const before = document.documentElement.dataset.theme;
    note('#theme-problem', '');
    try {
      await invoke('set_theme', { theme });
      showTheme(theme);
    } catch (message) {
      showTheme(before);
      note('#theme-problem', `The theme was not saved. ${message}`);
    }
  }

  /** `heading` is for a view that moving and copying share. */
  function show(name, heading = name) {
    view = name;
    $('#settings-heading').textContent = headings[heading];
    dialog.querySelectorAll('[data-view]').forEach((part) => { part.hidden = part.dataset.view !== name; });
  }

  /** The templates by category, each with Add files and a drop place, each file with Remove. */
  async function showTemplates() {
    const groups = $('#template-groups');
    note('#templates-problem', '');
    let templates;
    try {
      templates = await invoke('templates');
    } catch (message) {
      note('#templates-problem', String(message));
      return groups.replaceChildren();
    }
    groups.replaceChildren(...templates.groups.map((group) => h('div', { class: 'template-group', 'data-drop': 'template', 'data-category': group.key, 'data-label': group.label },
      h('div', { class: 'template-group-head' },
        h('span', {}, group.label),
        h('button', { type: 'button', class: 'quiet', onclick: async () => addTemplates(group.key, await invoke('pick_files')) }, 'Add files')),
      group.files.map((file) => h('div', { class: 'template-row' },
        h('span', { class: 'file-name', title: file.name }, file.name),
        h('span', { class: 'file-info' }, showSize(file.size)),
        h('button', { type: 'button', class: 'quiet', onclick: () => removeTemplate(group.key, file.name) }, 'Remove'))),
      // A filled category shows this line only while files are dragged over it.
      h('div', { class: group.files.length ? 'template-empty filled' : 'template-empty' },
        h('span', { class: 'idle' }, 'No files yet. Add them, or drop them here.'),
        h('span', { class: 'ready' }, `Drop to add to ${group.label}`)))));
  }

  async function addTemplates(category, paths) {
    if (!paths.length) return;
    try {
      const result = await invoke('add_templates', { category, paths });
      await showTemplates();
      const numbered = result.copied.filter((c) => c.numbered).map((c) => `${c.from} was already there, so the new one is ${c.name}.`);
      if (numbered.length || result.skipped.length) {
        const skipped = result.skipped.length ? [`Only files are copied, so this was left out: ${result.skipped.join(', ')}.`] : [];
        note('#templates-problem', [...numbered, ...skipped].join(' '));
      }
    } catch (message) {
      note('#templates-problem', String(message));
    }
  }
  dropPlaces.template = (target, paths) => addTemplates(target.dataset.category, paths);

  async function removeTemplate(category, name) {
    try {
      await invoke('remove_template', { category, name });
      await showTemplates();
    } catch (message) {
      await showTemplates();
      note('#templates-problem', String(message));
    }
  }

  async function home() {
    show('home');
    showTemplates();
    note('#theme-problem', '');
    from = await invoke('working_folder');
    $('#current-folder').textContent = from;
    const { last } = await invoke('backup_state');
    const day = last && showDate(last.slice(0, 10));
    $('#last-backup').textContent = `${last
      ? `Last backup ${day === germanToday() ? 'today' : day}, ${last.slice(11)}.` : 'No backup yet.'} One is made at each start and the last 14 are kept.`;
  }

  /** Says what the change to the picked folder would do, or why it cannot be done. */
  async function check() {
    const asked = ++checking;
    const start = $('#change-start');
    start.textContent = { move: 'Move files', copy: 'Copy files', fresh: 'Start fresh' }[how()];
    start.disabled = true;
    ['#change-problem', '#change-subfolder', '#change-synced', '#change-takes'].forEach((id) => note(id, ''));
    if (!picked) return;
    try {
      const preview = await invoke('check_change', { picked, how: how() });
      if (asked !== checking) return;
      note('#change-subfolder', preview.subfolder ? `This folder holds other things, so the app will use ${preview.working_folder}` : '');
      note('#change-synced', preview.synced_by ? `${preview.synced_by} syncs this folder. Syncing while the app writes can damage the database.` : '');
      if (how() !== 'fresh') {
        note('#change-takes', `Everything in the folder goes along, including files you put there yourself: ${plural(preview.files, 'file')}, ${size(preview.bytes)}.`);
      }
      start.disabled = false;
    } catch (message) {
      if (asked === checking) note('#change-problem', message);
    }
  }

  function choose() {
    picked = '';
    $('#change-from').textContent = from;
    $('#change-to').textContent = 'No folder chosen';
    dialog.querySelector('input[value="move"]').checked = true;
    check();
    show('choose');
  }

  /** The list behind the popup now comes from another folder. */
  async function reread() {
    state.selected = null;
    state.notice = [];
    state.problems = { id: null, texts: [] };
    state.open.clear();
    showEverything();
    try {
      await start.refresh();
    } catch {
      // The folder has gone; the store is asked again once this popup is closed.
      lost = true;
    }
  }

  function setBusy(value) {
    busy = value;
    dialog.querySelectorAll('[data-view="choose"] button, [data-view="choose"] input, [data-view="home"] button').forEach((control) => { control.disabled = value; });
  }

  async function change() {
    const mode = how();
    $('#change-progress').value = 0;
    $('#change-count').textContent = '';
    $('#change-stop').disabled = false;
    $('#change-doing').textContent = 'Copying and checking';
    $('#change-advice').textContent = 'Keep the app open. Your current folder stays in use until every file is checked.';
    if (mode === 'fresh') show('choose');
    else show('copying', mode === 'move' ? 'moving' : 'copying');
    setBusy(true);
    try {
      const report = await invoke('change_folder', { picked, how: mode });
      await reread();
      dialog.querySelectorAll('[data-to]').forEach((node) => { node.textContent = report.working_folder; });
      if (mode === 'fresh') {
        show(report.found_existing ? 'found' : 'fresh');
      } else {
        $('#change-copied').textContent = `${plural(report.copied, 'file')} copied and checked.`;
        $('#change-old').textContent = mode === 'move'
          ? `${plural(report.recycled, 'file')} sent to the Recycle Bin.` : 'The old folder is as it was.';
        note('#change-behind', report.left.length ? 'Left where they were:' : '');
        $('#change-left').hidden = !report.left.length;
        $('#change-left').replaceChildren(...report.left.map((text) => h('li', {}, text)));
        show('done', mode === 'move' ? 'moved' : 'done');
      }
      from = report.working_folder;
    } catch (message) {
      await reread();
      $('#change-failure').textContent = message;
      $('#change-kept').textContent = from;
      show('failed');
    } finally {
      setBusy(false);
    }
  }

  window.__TAURI__.event.listen('change-progress', ({ payload: { done, total, recycling } }) => {
    if (recycling) {
      // The new folder is in use by now, so there is nothing left to stop.
      $('#change-stop').disabled = true;
      $('#change-doing').textContent = 'Sending the old files to the Recycle Bin';
      $('#change-advice').textContent = 'Keep the app open. Your new folder is already in use.';
    }
    $('#change-progress').max = Math.max(total, 1);
    $('#change-progress').value = done;
    $('#change-count').textContent = `${done} of ${plural(total, 'file')}`;
  });

  $('#settings').addEventListener('click', async () => {
    await home();
    dialog.showModal();
  });
  invoke('theme').then(showTheme);
  dialog.querySelectorAll('input[name="theme"]').forEach((radio) => radio.addEventListener('change', () => chooseTheme(radio.value)));
  $('#to-choose').addEventListener('click', choose);
  $('#open-templates').addEventListener('click', () => invoke('open_templates').catch((message) => note('#templates-problem', String(message))));
  // Saving a job asked for a working folder: straight to changing it, over the form.
  $('#no-working-choose').addEventListener('click', async () => {
    $('#no-working-dialog').close();
    await home();
    choose();
    dialog.showModal();
  });
  dialog.querySelectorAll('[data-choose]').forEach((button) => button.addEventListener('click', choose));
  dialog.querySelector('[data-home]').addEventListener('click', home);
  $('#change-pick').addEventListener('click', async () => {
    const folder = await invoke('pick_folder');
    if (!folder) return;
    picked = folder;
    $('#change-to').textContent = folder;
    check();
  });
  dialog.querySelectorAll('input[name="how"]').forEach((radio) => radio.addEventListener('change', check));
  $('#change-start').addEventListener('click', change);
  $('#change-stop').addEventListener('click', () => {
    $('#change-stop').disabled = true;
    invoke('stop_change');
  });
  // While a change runs the popup stays, so the list is not used half way.
  dialog.addEventListener('cancel', (event) => { if (busy) event.preventDefault(); });
  dialog.addEventListener('close', () => {
    queueMicrotask(() => {
      if (dialog.open) return;
      if (busy) dialog.showModal();
      else if (lost) {
        lost = false;
        start(reload).catch(showUnreadable);
      }
    });
  });
})();
