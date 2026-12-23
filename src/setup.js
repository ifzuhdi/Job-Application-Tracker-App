'use strict';

/* First open, a lost setting, and a working folder that is not there.
   `start(ready)` asks the store what it found and calls `ready` once records are open. */

const start = (() => {
  const { invoke } = window.__TAURI__.core;
  const get = (id) => document.getElementById(id);
  const setup = get('setup-dialog');
  const missing = get('missing-dialog');
  const problem = get('setup-problem');
  const use = get('use-folder');
  let ready = () => {};
  let suggested = '';
  let picked = '';
  let settled = false;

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

  async function ask() {
    settled = false;
    const found = await invoke('startup');
    if (found.screen === 'ready') {
      settled = true;
      setup.close();
      missing.close();
      await ready();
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

  function chooseFolder() {
    if (!setup.open) setup.showModal();
    show(suggested);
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
      await ready();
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

  // These popups stay until a folder is in place; Escape must not leave an empty app.
  for (const dialog of [setup, missing]) {
    dialog.addEventListener('cancel', (event) => event.preventDefault());
    dialog.addEventListener('close', () => {
      queueMicrotask(() => { if (!settled && !setup.open && !missing.open) dialog.showModal(); });
    });
  }

  return (whenReady) => {
    ready = whenReady;
    return ask();
  };
})();
