'use strict';

/* "What you sent": the resume, cover letter and certificates of one application. */

const SLOTS = ['resume', 'cover_letter', 'certificate'];

const showSize = (bytes) => (bytes < 1024 * 1024
  ? `${Math.max(1, Math.round(bytes / 1024))} KB`
  : `${(bytes / 1024 / 1024).toLocaleString('de-DE', { maximumFractionDigits: 1 })} MB`);

/** Runs a document action and shows what went wrong or what was kept. */
async function documentAction(action) {
  state.problems = [];
  try {
    await action();
  } catch (message) {
    state.problems = [String(message)];
  }
  render();
}

const openDocument = (document) => documentAction(() => invoke('open_document', { document }));

/** Attaches files one after another, so each refusal is named and the others still go in. */
async function attach(id, kind, sources) {
  const problems = [];
  for (const source of kind === 'certificate' ? sources : sources.slice(0, 1)) {
    try {
      const changed = await invoke('add_document', { id, kind, source });
      problems.push(...changed.kept);
      state.apps = state.apps.map((app) => (app.id === id ? changed.application : app));
    } catch (message) {
      problems.push(String(message));
    }
  }
  state.problems = problems;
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
          state.problems = changed.kept;
          state.apps = state.apps.map((other) => (other.id === app.id ? changed.application : other));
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

  return h('section', { 'aria-label': 'My documents' },
    h('h3', {}, 'What you sent'),
    state.problems.length > 0 && h('div', { class: 'problems', role: 'alert' }, state.problems.map((text) => h('span', {}, text))),
    h('div', { class: 'docs' }, rows, addMore));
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
