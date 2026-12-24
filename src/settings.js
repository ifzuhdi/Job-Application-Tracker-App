'use strict';

/* Settings: the theme, the working folder and changing it, and importing again. */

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
  const files = (n) => `${n} file${n === 1 ? '' : 's'}`;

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

  async function home() {
    show('home');
    note('#import-problem', '');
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
        note('#change-takes', `Everything in the folder goes along, including files you put there yourself: ${files(preview.files)}, ${size(preview.bytes)}.`);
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
        $('#change-copied').textContent = `${files(report.copied)} copied and checked.`;
        $('#change-old').textContent = mode === 'move'
          ? `${files(report.recycled)} sent to the Recycle Bin.` : 'The old folder is as it was.';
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

  async function importAgain() {
    const folder = await invoke('pick_folder');
    if (!folder) return;
    note('#import-problem', '');
    setBusy(true);
    $('#import-busy').hidden = false;
    let report;
    try {
      report = await invoke('import_old', { folder });
    } catch (message) {
      note('#import-problem', message);
      return;
    } finally {
      setBusy(false);
      $('#import-busy').hidden = true;
    }
    dialog.close();
    await reread();
    showReport(report);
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
    $('#change-count').textContent = `${done} of ${files(total)}`;
  });

  $('#settings').addEventListener('click', async () => {
    await home();
    dialog.showModal();
  });
  invoke('theme').then(showTheme);
  dialog.querySelectorAll('input[name="theme"]').forEach((radio) => radio.addEventListener('change', () => chooseTheme(radio.value)));
  $('#import-again').addEventListener('click', importAgain);
  $('#to-choose').addEventListener('click', choose);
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
