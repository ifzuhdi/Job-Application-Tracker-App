'use strict';

/* The job folder of one application. The app lists and opens what is in it. */

const showSize = (bytes) => (bytes < 1024 * 1024
  ? `${Math.max(1, Math.round(bytes / 1024))} KB`
  : `${(bytes / 1024 / 1024).toLocaleString('de-DE', { maximumFractionDigits: 1 })} MB`);

/** Runs a document action and shows what went wrong or what was kept. */
async function documentAction(action) {
  const id = state.selected;
  state.problems = { id, texts: [] };
  try {
    state.problems = { id, texts: (await action()) ?? [] };
  } catch (message) {
    state.problems = { id, texts: [String(message)] };
  }
  render();
}

function folderRow(name, info, label, onclick, open) {
  return h('div', { class: 'file-row' },
    h('span', { class: 'file-name', title: name }, name),
    h('span', { class: 'file-info' }, info),
    h('button', { type: 'button', class: open ? 'quiet open' : 'quiet', onclick }, label));
}

/** "Choose folder": connects or repairs, through the Windows folder picker. */
const chooseFolder = (app) => documentAction(async () => {
  const folder = await invoke('pick_folder');
  if (folder) replace(await invoke('use_folder', { id: app.id, folder }));
});

/** "Make folder", or the same-named folder offered first when one is there. */
async function makeFolder(app) {
  const same = await invoke('same_named_folder', { id: app.id }).catch(() => null);
  if (!same) return documentAction(async () => replace(await invoke('make_new_folder', { id: app.id })));
  offerFolder(same, async (choice) => replace(await invoke(
    choice === 'use' ? 'use_folder' : 'make_new_folder',
    choice === 'use' ? { id: app.id, folder: same.folder } : { id: app.id })));
}

/** What to do with the answer to the same-named warning: `choose('use' | 'dated')`. */
let offered = null;

/** Warns that a folder with the job's name is there and belongs to no job, and shows what is in it. */
function offerFolder(same, choose) {
  offered = { same, choose };
  $('#same-folder-company').textContent = same.company;
  $('#same-folder-name').textContent = same.name;
  const files = `${same.files} ${same.files === 1 ? 'file' : 'files'}`;
  $('#same-folder-meta').textContent = same.changed ? `${files} · last changed ${showDate(same.changed)}` : files;
  $('#same-folder-dated').textContent = `A new folder would be named ${same.dated}.`;
  $('#same-folder-problem').hidden = true;
  $('#same-folder-dialog').showModal();
}

function sameFolderProblem(failure) {
  $('#same-folder-problem').textContent = failure?.message ?? String(failure);
  $('#same-folder-problem').hidden = false;
}

$('#same-folder-look').addEventListener('click', () => {
  invoke('look_inside', { folder: offered.same.folder }).catch(sameFolderProblem);
});
for (const [button, choice] of [['#same-folder-new', 'dated'], ['#same-folder-use', 'use']]) {
  $(button).addEventListener('click', async () => {
    try {
      await offered.choose(choice);
      $('#same-folder-dialog').close();
    } catch (failure) {
      sameFolderProblem(failure);
    }
  });
}

/** A job without a folder: make one or connect one. */
function noFolderCard(app) {
  return h('div', { class: 'folder-card' },
    h('span', { class: 'folder-card-text' },
      h('b', {}, 'This job has no folder'),
      h('span', { class: 'sub' }, app.company ? 'Make one, or connect one you already have.' : 'Add the company to make one, or connect one you already have.')),
    h('span', { class: 'folder-card-actions' },
      h('button', { type: 'button', class: 'outline', onclick: () => chooseFolder(app) }, 'Choose folder'),
      app.company && h('button', { type: 'button', class: 'outline', onclick: () => makeFolder(app) }, 'Make folder')));
}

/** Template tick boxes by category, `ticked` ticked; empty categories are left out. */
function templateTicks(templates, ticked, sizes) {
  const on = (key, name) => ticked.some((t) => t.category === key && t.name === name);
  const groups = templates.groups.filter((group) => group.files.length);
  if (!groups.length) return [h('p', { class: 'sub' }, 'No templates yet. Add them in Settings.')];
  return groups.map((group) => h('fieldset', { class: 'tick-group' },
    h('legend', {}, group.label),
    group.files.map((file) => h('label', { class: 'tick-row' },
      h('input', { type: 'checkbox', 'data-category': group.key, 'data-name': file.name, checked: on(group.key, file.name) }),
      h('span', { class: 'file-name', title: file.name }, file.name),
      sizes && h('span', { class: 'file-info' }, showSize(file.size))))));
}

/** The ticked templates in `root`. */
const pickedTicks = (root) => [...root.querySelectorAll('input[type=checkbox]:checked')]
  .map((box) => ({ category: box.dataset.category, name: box.dataset.name }));

/** "Add from templates": the ticks in a popup, copied into the job's folder. */
let picking = null;
async function pickTemplates(app) {
  const ticks = $('#picker-ticks');
  $('#picker-problem').hidden = true;
  try {
    const { templates, ticked } = await invoke('template_picker');
    ticks.replaceChildren(...templateTicks(templates, ticked, true));
  } catch (message) {
    return documentAction(() => [String(message)]);
  }
  picking = app.id;
  countPicked();
  $('#picker-dialog').showModal();
}

function countPicked() {
  const count = pickedTicks($('#picker-ticks')).length;
  $('#picker-copy').disabled = count === 0;
  $('#picker-copy').textContent = count ? `Copy ${count} ${count === 1 ? 'file' : 'files'}` : 'Copy';
}
$('#picker-ticks').addEventListener('change', countPicked);
$('#picker-copy').addEventListener('click', async () => {
  try {
    const result = await invoke('add_from_templates', { id: picking, picks: pickedTicks($('#picker-ticks')) });
    $('#picker-dialog').close();
    added = { id: picking, text: addedText(result) };
    render();
  } catch (message) {
    $('#picker-problem').textContent = String(message);
    $('#picker-problem').hidden = false;
  }
});

/** What the last adding of files did, shown on that job's page until another job is shown. */
let added = null;

/** One line on what was copied in, which file got a number, and what was left out. */
function addedText(result) {
  const count = result.copied.length;
  const parts = [count ? `${count} ${count === 1 ? 'file' : 'files'} copied in.` : 'Nothing was copied in.'];
  for (const file of result.copied.filter((c) => c.numbered)) {
    parts.push(`A file named ${file.from} was already there, so the new one is ${file.name}.`);
  }
  if (result.skipped.length) parts.push(`Only files are copied, so this was left out: ${result.skipped.join(', ')}.`);
  return parts.join(' ');
}

/** Copies picked or dropped files into the job's folder, then shows the line. */
async function addFiles(id, paths) {
  if (!paths.length) return;
  await documentAction(async () => {
    added = { id, text: addedText(await invoke('add_files', { id, paths })) };
  });
}

function folderSection(app) {
  const problems = state.problems.id === app.id ? state.problems.texts : [];
  if (added?.id !== app.id) added = null;
  const body = h('div', { class: 'folder-body' });
  const section = h('section', { class: 'job-folder', 'aria-label': 'Job folder', 'data-drop': 'job' },
    h('div', { class: 'folder-head' },
      h('h3', {}, 'Job folder'),
      h('span', { class: 'folder-card-actions' },
        h('button', { type: 'button', class: 'quiet', onclick: () => chooseFolder(app) }, 'Choose folder'),
        h('button', { type: 'button', class: 'outline', onclick: () => documentAction(() => invoke('open_job_folder', { id: app.id })) }, 'Open folder'),
        h('button', { type: 'button', class: 'outline', onclick: () => pickTemplates(app) }, 'Add from templates'),
        h('button', { type: 'button', class: 'outline', onclick: async () => addFiles(app.id, await invoke('pick_files')) }, 'Add files'))),
    problems.length > 0 && h('div', { class: 'problems', role: 'alert' }, problems.map((text) => h('span', {}, text))),
    body);
  invoke('job_folder', { id: app.id }).then((folder) => {
    if (!folder.there) {
      section.querySelector('.folder-head .folder-card-actions').remove();
      body.replaceChildren(h('div', { class: 'folder-card', role: 'alert' },
        h('span', { class: 'folder-card-text' },
          h('b', {}, 'This folder is not there any more'),
          h('span', { class: 'folder-path' }, folder.path)),
        h('button', { type: 'button', class: 'outline', onclick: () => chooseFolder(app) }, 'Choose folder')));
      return;
    }
    const open = (name) => documentAction(() => invoke('open_folder_file', { id: app.id, name }));
    const row = (file) => {
      const opens = file.opens || file.kind === 'Folder';
      const info = file.kind === 'Folder' ? 'Folder' : opens ? `${file.kind} · ${showSize(file.size)}` : `${file.kind} · shown, not opened`;
      return folderRow(file.name, info, opens ? 'Open' : 'Show in Explorer', () => open(file.name), opens);
    };
    // Two groups, each with its count; an empty one is left out.
    const group = (title, files) => files.length > 0 && h('div', { class: 'file-group', role: 'group', 'aria-label': title },
      h('div', { class: 'file-group-head' }, h('span', {}, title), h('span', {}, String(files.length))),
      h('div', { class: 'file-rows' }, files.map(row)));
    const empty = folder.pdfs.length + folder.others.length === 0;
    body.replaceChildren(...[
      h('span', { class: 'folder-path' }, folder.path),
      added && h('p', { class: 'added', role: 'status' }, added.text),
      empty ? h('p', { class: 'sub' }, 'Nothing here yet. Add what you send for this job, or drop it here.')
        : h('div', { class: 'file-groups' }, group('PDFs', folder.pdfs), group('Other files', folder.others)),
      h('div', { class: 'drop-strip' }, icon('M12 4v11M7 10l5 5 5-5M5 20h14'),
        h('span', { class: 'idle' }, 'Drop files from Explorer here to copy them in'), h('span', { class: 'ready' })),
    ].filter(Boolean));
  }).catch((message) => body.replaceChildren(h('div', { class: 'problems', role: 'alert' }, h('span', {}, String(message)))));
  return section;
}

/** The job folder section of a job that has no folder yet. */
function noFolderSection(app) {
  const problems = state.problems.id === app.id ? state.problems.texts : [];
  return h('section', { class: 'job-folder', 'aria-label': 'Job folder' },
    h('div', { class: 'folder-head' }, h('h3', {}, 'Job folder')),
    problems.length > 0 && h('div', { class: 'problems', role: 'alert' }, problems.map((text) => h('span', {}, text))),
    noFolderCard(app));
}

/* Dropping files from Explorer. The window reports the paths and where they are over. */

dropPlaces.job = (target, paths) => state.selected && addFiles(state.selected, paths);

let dragged = 0;
window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(({ payload }) => {
  document.querySelector('[data-drop].dropping')?.classList.remove('dropping');
  if (payload.type === 'leave') return;
  if (payload.type === 'enter') dragged = payload.paths.length;
  const ratio = window.devicePixelRatio;
  const target = document.elementFromPoint(payload.position.x / ratio, payload.position.y / ratio)?.closest('[data-drop]');
  // While a dialog is open, only its own drop places take files.
  const dialog = document.querySelector('dialog[open]');
  if (!target || (dialog && !dialog.contains(target)) || !dropPlaces[target.dataset.drop]) return;
  if (payload.type === 'drop') {
    dropPlaces[target.dataset.drop](target, payload.paths);
    return;
  }
  target.classList.add('dropping');
  const files = `${dragged} ${dragged === 1 ? 'file' : 'files'}`;
  const ready = target.querySelector('.ready');
  if (ready && target.dataset.drop === 'job') ready.textContent = `Drop to copy ${files} into this folder`;
  if (ready && target.dataset.drop === 'template') ready.textContent = `Drop to add ${files} to ${target.dataset.label}`;
});
