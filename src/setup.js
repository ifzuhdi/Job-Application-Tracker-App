'use strict';

/* First open, a lost setting, and a working folder that is not there.
   `start(ready)` asks the store what it found and calls `ready` once records are open. */

const start = (() => {
  const get = (id) => document.getElementById(id);
  const setup = get('setup-dialog');
  const missing = get('missing-dialog');
  const damaged = get('damaged-dialog');
  const bring = get('bring-dialog');
  const problem = get('setup-problem');
  const use = get('use-folder');
  let ready = () => {};
  let suggested = '';
  let picked = '';
  let settled = false;
  let bringing = false; // the step that offers the old records is up

  const leaveBring = () => {
    bringing = false;
    bring.close();
    get('bring-problem').hidden = true;
  };

  const note = (id, text) => {
    get(id).textContent = text || '';
    get(id).hidden = !text;
  };

  function existingText(existing) {
    if (!existing) return '';
    const count = existing.applications;
    if (count === null) return 'Tracker data found. It will be used as it is.';
    const changed = existing.last_changed ? `, last changed ${existing.last_changed.split('-').reverse().join('.')}` : '';
    return `Tracker data found: ${count} application${count === 1 ? '' : 's'}${changed}. It will be used as it is.`;
  }

  async function show(folder) {
    picked = folder;
    get('picked').textContent = folder;
    get('folder-label').textContent = folder === suggested ? 'Suggested folder' : 'Chosen folder';
    problem.hidden = true;
    use.disabled = true;
    ['note-subfolder', 'note-existing', 'note-synced'].forEach((id) => note(id, ''));
    use.textContent = 'Use this folder';
    try {
      const preview = await invoke('preview_folder', { picked: folder });
      if (picked !== folder) return;
      const full = preview.working_folder;
      get('tree-root').textContent = full.split('\\').filter(Boolean).pop();
      note('note-subfolder', preview.subfolder ? `This folder holds other things, so the app will use ${full}` : '');
      note('note-existing', existingText(preview.existing));
      note('note-synced', preview.synced_by ? `${preview.synced_by} syncs this folder. Syncing while the app writes can damage the database.` : '');
      use.textContent = preview.synced_by ? 'Use it anyway' : 'Use this folder';
      use.disabled = false;
    } catch (message) {
      if (picked !== folder) return;
      problem.textContent = message;
      problem.hidden = false;
    }
  }

  /** `2026-03-05T09:30` as `05.03.2026, 09:30`. */
  const showTime = (stamp) => `${showDate(stamp.slice(0, 10))}, ${stamp.slice(11)}`;

  /** A small bar at the bottom saying how many existing folders were connected. */
  function showConnected({ connected, listed }) {
    const bar = h('div', { class: 'connected-bar', role: 'status' },
      h('span', {}, connected === listed
        ? `Connected the folders of ${connected} application${connected === 1 ? '' : 's'}`
        : `Connected the folders of ${connected} of ${listed} applications`),
      h('button', { type: 'button', class: 'quiet', onclick: () => bar.remove() }, 'Close'));
    document.body.append(bar);
  }

  /** Records are open: hand over, then say if this start's backup is missing. */
  async function opened() {
    // Once, before the list is drawn, so connected folders show at once.
    const connected = await invoke('connect_folders').catch(() => null);
    await ready();
    if (connected) showConnected(connected);
    const backup = await invoke('backup_state');
    get('backup-warning').hidden = !backup.failed;
    get('backup-warning-text').textContent = `Your changes are saved. ${backup.last
      ? `The last backup is from ${showTime(backup.last)}.` : 'There is no earlier backup.'}`;
  }

  async function ask() {
    settled = false;
    const found = await invoke('startup');
    if (found.screen === 'ready') {
      settled = true;
      setup.close();
      missing.close();
      await opened();
      return;
    }
    if (found.screen === 'damaged') {
      settled = true;
      setup.close();
      missing.close();
      settled = false;
      get('damaged-path').textContent = found.folder;
      get('damaged-text').textContent = `The app stopped and changed nothing. ${found.last_backup
        ? `The newest backup is from ${showTime(found.last_backup)}.` : 'There is no backup.'}`;
      if (!damaged.open) damaged.showModal();
      return;
    }
    suggested = found.suggested;
    if (found.screen === 'missing') {
      get('missing-path').textContent = found.folder;
      if (!missing.open) missing.showModal();
    } else {
      chooseFolder();
    }
  }

  function chooseFolder(folder = suggested) {
    if (!setup.open) setup.showModal();
    show(folder);
  }

  get('pick').addEventListener('click', async () => {
    const folder = await invoke('pick_folder');
    if (folder) show(folder);
  });

  use.addEventListener('click', async () => {
    use.disabled = true;
    try {
      await invoke('choose_folder', { picked });
      settled = true;
      setup.close();
      // An empty folder is offered the old app's records.
      if ((await invoke('list')).length) await opened();
      else {
        bringing = true;
        bring.showModal();
      }
    } catch (message) {
      problem.textContent = message;
      problem.hidden = false;
      use.disabled = false;
    }
  });

  get('missing-choose').addEventListener('click', () => {
    settled = true; // leaving this popup for the folder popup
    missing.close();
    settled = false;
    chooseFolder();
  });
  get('missing-retry').addEventListener('click', () => ask().catch((message) => {
    get('missing-path').textContent = message;
  }));

  get('bring-back').addEventListener('click', () => {
    leaveBring();
    settled = false;
    chooseFolder(picked);
  });
  get('bring-skip').addEventListener('click', () => {
    leaveBring();
    opened().catch(showUnreadable);
  });
  get('bring-choose').addEventListener('click', async () => {
    const folder = await invoke('pick_folder');
    if (!folder) return;
    const buttons = bring.querySelectorAll('button');
    buttons.forEach((button) => { button.disabled = true; });
    get('bring-problem').hidden = true;
    get('bring-busy').hidden = false;
    try {
      const report = await invoke('import_old', { folder });
      leaveBring();
      await opened();
      showReport(report);
    } catch (message) {
      get('bring-problem').textContent = message;
      get('bring-problem').hidden = false;
    } finally {
      buttons.forEach((button) => { button.disabled = false; });
      get('bring-busy').hidden = true;
    }
  });
  // Leaving is by one of the three buttons, even if Escape gets through.
  bring.addEventListener('cancel', (event) => event.preventDefault());
  bring.addEventListener('close', () => {
    queueMicrotask(() => { if (bringing && !bring.open) bring.showModal(); });
  });

  get('damaged-close').addEventListener('click', () => invoke('quit'));
  get('damaged-show').addEventListener('click', () => invoke('show_backups').catch((message) => {
    get('damaged-text').textContent = message;
  }));

  // These popups stay until a folder is in place; Escape must not leave an empty app.
  for (const dialog of [setup, missing, damaged]) {
    dialog.addEventListener('cancel', (event) => event.preventDefault());
    dialog.addEventListener('close', () => {
      queueMicrotask(() => { if (!settled && !setup.open && !missing.open && !damaged.open) dialog.showModal(); });
    });
  }

  const begin = (whenReady) => {
    ready = whenReady;
    return ask();
  };
  /** Reads the records on screen again, for when the folder behind them has changed. */
  begin.refresh = opened;
  return begin;
})();
