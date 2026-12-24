'use strict';

/* "What you sent": the resume, cover letter and certificates of one application. */

const SLOTS = ['resume', 'cover_letter', 'certificate'];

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

const openDocument = (document) => documentAction(() => invoke('open_document', { document }));

/** Attaches files one after another, so each refusal is named and the others still go in. */
async function attach(id, kind, sources) {
  const problems = [];
  let filled = false;
  for (const source of sources) {
    if (filled && kind !== 'certificate') {
      problems.push(`${source.split(/[\\/]/).pop()} was not attached. This place holds one file.`);
      continue;
    }
    try {
      const changed = await invoke('add_document', { id, kind, source });
      problems.push(...changed.kept);
      state.apps = state.apps.map((app) => (app.id === id ? changed.application : app));
      filled = true;
    } catch (message) {
      problems.push(String(message));
    }
  }
  state.problems = { id, texts: problems };
  render();
}

async function choose(id, kind) {
  const sources = await invoke('pick_pdfs', { several: kind === 'certificate' });
  if (sources.length) await attach(id, kind, sources);
}

function documentRow(app, kind, label, document) {
  const action = (text, extra, onclick) => h('button', { type: 'button', class: `quiet ${extra}`, onclick }, text);
  return h('div', { class: 'doc', 'data-drop': kind },
    h('span', { class: 'doc-kind' }, label),
    h('span', { class: 'doc-file' },
      h('span', { class: document ? 'doc-name' : 'doc-name sub' }, document?.name ?? 'Not attached'),
      h('span', { class: 'doc-info' }, document ? `${showSize(document.size)} · added ${showDate(document.added)}` : 'Drop a PDF here or choose one')),
    document
      ? h('span', { class: 'doc-actions' },
        action('Save copy', 'more', () => documentAction(() => invoke('save_copy', { document: document.id, name: document.name }))),
        kind !== 'certificate' && action('Replace', 'more', () => choose(app.id, kind)),
        action('Remove', 'del more', () => documentAction(async () => {
          const changed = await invoke('remove_document', { document: document.id });
          state.apps = state.apps.map((other) => (other.id === app.id ? changed.application : other));
          return changed.kept;
        })),
        action('Open', 'open', () => openDocument(document.id)))
      : h('button', { type: 'button', class: 'outline', onclick: () => choose(app.id, kind) }, 'Attach PDF'));
}

function documentsSection(app) {
  const rows = SLOTS.flatMap((kind) => {
    const name = rules.kinds.find(([key]) => key === kind)?.[1] ?? kind;
    const held = app.documents.filter((d) => d.kind === kind);
    if (kind !== 'certificate') return [documentRow(app, kind, name, held[0])];
    if (!held.length) return [documentRow(app, kind, 'Certificates')];
    return held.map((document, index) => documentRow(app, kind, index ? '' : 'Certificates', document));
  });
  const addMore = app.documents.some((d) => d.kind === 'certificate') && h('button', {
    type: 'button', class: 'quiet add', 'data-drop': 'certificate', onclick: () => choose(app.id, 'certificate'),
  }, icon('M12 5v14M5 12h14'), 'Add certificate');

  const problems = state.problems.id === app.id ? state.problems.texts : [];
  return h('section', { 'aria-label': 'My documents' },
    h('h3', {}, 'What you sent'),
    problems.length > 0 && h('div', { class: 'problems', role: 'alert' }, problems.map((text) => h('span', {}, text))),
    h('div', { class: 'docs' }, rows, addMore));
}

/* A job with a folder shows the folder in place of the slots. The app only lists and opens. */

function folderRow(name, info, label, onclick, open) {
  return h('div', { class: 'file-row' },
    h('span', { class: 'file-name', title: name }, name),
    h('span', { class: 'file-info' }, info),
    h('button', { type: 'button', class: open ? 'quiet open' : 'quiet', onclick }, label));
}

/** Swaps in the job as the store returns it after a folder change. */
function folderChanged(changed) {
  state.apps = state.apps.map((other) => (other.id === changed.id ? changed : other));
  render();
}

/** "Choose folder": connects or repairs, through the Windows folder picker. */
const chooseFolder = (app) => documentAction(async () => {
  const folder = await invoke('pick_folder');
  if (folder) folderChanged(await invoke('use_folder', { id: app.id, folder }));
});

/** "Make folder", or the same-named folder offered first when one is there. */
async function makeFolder(app) {
  const same = await invoke('same_named_folder', { id: app.id }).catch(() => null);
  if (same) return offerFolder(app, same);
  return documentAction(async () => folderChanged(await invoke('make_new_folder', { id: app.id })));
}

let offered = null;
function offerFolder(app, folder) {
  offered = { id: app.id, folder };
  $('#same-folder-text').textContent = `${folder.replaceAll('/', '\\')} belongs to no application.`;
  $('#same-folder-problem').hidden = true;
  $('#same-folder-dialog').showModal();
}

for (const [button, act] of [
  ['#same-folder-new', () => invoke('make_new_folder', { id: offered.id })],
  ['#same-folder-use', () => invoke('use_folder', { id: offered.id, folder: offered.folder })],
]) {
  $(button).addEventListener('click', async () => {
    try {
      const changed = await act();
      $('#same-folder-dialog').close();
      folderChanged(changed);
    } catch (message) {
      $('#same-folder-problem').textContent = String(message);
      $('#same-folder-problem').hidden = false;
    }
  });
}

/** A job without a folder: make one or connect one, above the attached documents. */
function noFolderCard(app) {
  return h('div', { class: 'folder-card' },
    h('span', { class: 'folder-card-text' },
      h('b', {}, 'This job has no folder'),
      h('span', { class: 'sub' }, app.company ? 'Make one, or connect one you already have.' : 'Add the company to make one, or connect one you already have.')),
    h('span', { class: 'folder-card-actions' },
      h('button', { type: 'button', class: 'outline', onclick: () => chooseFolder(app) }, 'Choose folder'),
      app.company && h('button', { type: 'button', class: 'outline', onclick: () => makeFolder(app) }, 'Make folder')));
}

function folderSection(app) {
  const problems = state.problems.id === app.id ? state.problems.texts : [];
  const body = h('div', { class: 'folder-body' });
  const section = h('section', { class: 'job-folder', 'aria-label': 'Job folder' },
    h('div', { class: 'folder-head' },
      h('h3', {}, 'Job folder'),
      h('span', { class: 'folder-card-actions' },
        h('button', { type: 'button', class: 'quiet', onclick: () => chooseFolder(app) }, 'Choose folder'),
        h('button', { type: 'button', class: 'outline', onclick: () => documentAction(() => invoke('open_job_folder', { id: app.id })) }, 'Open folder'))),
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
    const rows = folder.files.map((file) => {
      const opens = file.opens || file.kind === 'Folder';
      const info = file.kind === 'Folder' ? 'Folder' : opens ? `${file.kind} · ${showSize(file.size)}` : `${file.kind} · shown, not opened`;
      return folderRow(file.name, info, opens ? 'Open' : 'Show in Explorer', () => open(file.name), opens);
    });
    body.replaceChildren(
      h('span', { class: 'folder-path' }, folder.path),
      rows.length ? h('div', { class: 'file-rows' }, rows) : h('p', { class: 'sub' }, 'Nothing here yet. Put what you send for this job in the folder.'));
  }).catch((message) => body.replaceChildren(h('div', { class: 'problems', role: 'alert' }, h('span', {}, String(message)))));
  return section;
}

/** Files attached in the app before the job had a folder: kept and still openable. */
function attachedSection(app) {
  if (!app.documents.length) return null;
  const kindName = (kind) => rules.kinds.find(([key]) => key === kind)?.[1] ?? kind;
  return h('section', { class: 'attached', 'aria-label': 'Attached in the app' },
    h('h3', {}, 'Attached in the app before'),
    h('div', { class: 'file-rows' }, app.documents.map((document) => folderRow(
      document.name, `${kindName(document.kind)} · ${showSize(document.size)}`, 'Open', () => openDocument(document.id), true))));
}

/* Dropping files from Explorer. The window reports paths and where they landed. */

window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(({ payload }) => {
  const under = () => {
    const ratio = window.devicePixelRatio;
    return window.document.elementFromPoint(payload.position.x / ratio, payload.position.y / ratio)?.closest('[data-drop]');
  };
  window.document.querySelector('.drop-target')?.classList.remove('drop-target');
  if (payload.type === 'leave' || window.document.querySelector('dialog[open]')) return;
  const target = under();
  if (payload.type === 'drop') {
    if (target && state.selected) attach(state.selected, target.dataset.drop, payload.paths);
  } else {
    target?.classList.add('drop-target');
  }
});
