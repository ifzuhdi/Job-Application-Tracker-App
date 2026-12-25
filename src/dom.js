'use strict';

/* Small helpers shared by the other scripts. */

const { invoke } = window.__TAURI__.core;
const $ = (selector) => document.querySelector(selector);

/** Builds an element. Text always goes in as text, never as markup. */
function h(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name.startsWith('on')) node.addEventListener(name.slice(2), value);
    else if (value !== false && value !== null && value !== undefined) node.setAttribute(name, value === true ? '' : value);
  }
  node.append(...children.flat().filter((child) => child !== null && child !== undefined && child !== false));
  return node;
}

/** What a drop on each kind of drop place does, by its data-drop. Each screen adds its own. */
const dropPlaces = {};

/** A line icon from a path. */
function icon(path) {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  const line = document.createElementNS(ns, 'path');
  line.setAttribute('d', path);
  svg.append(line);
  return svg;
}

/** Limits and statuses as the store defines them; filled once at start. */
const rules = { limits: {}, statuses: [], sorts: [] };
const statusName = (key) => rules.statuses.find(([k]) => k === key)?.[1] ?? key;
const statusColor = (key) => ({ rejected: 'var(--sub)', accepted: 'var(--yes)', no_answer: 'var(--sub)' }[key] ?? 'var(--talk)');

/** A link as typed, with `https://` added where a web address was typed without it. */
const withScheme = (typed) => {
  const link = typed.trim();
  return /^[^\s/\\:@?#]+\.[^\s/\\:@?#]+(:\d+)?([/?#]|$)/.test(link) ? `https://${link}` : link;
};

/** Today on this PC's clock, as DD.MM.YYYY. */
const todayShown = () => new Intl.DateTimeFormat('de-DE', { day: '2-digit', month: '2-digit', year: 'numeric' }).format(new Date());

/** `YYYY-MM-DD` as DD.MM.YYYY. */
const showDate = (iso) => (iso ? iso.split('-').reverse().join('.') : '');

/** "1 day", "2 days". */
const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;

/** Messages in an alert box; nothing when there are none. */
const problemList = (texts) => texts.length > 0 && h('div', { class: 'problems', role: 'alert' }, texts.map((text) => h('span', {}, text)));

/** A line under a dialog field, hidden while empty. */
function showNote(selector, text) {
  $(selector).textContent = text || '';
  $(selector).hidden = !text;
}

/* What picking a working folder says, on the first screen and in the settings. */
const subfolderNote = (preview) => (preview.subfolder ? `This folder holds other things, so the app will use ${preview.working_folder}` : '');
const syncNote = (preview) => (preview.synced_by ? `${preview.synced_by} syncs this folder. Syncing while the app writes can damage the database.` : '');

function showMoney(amount, currency) {
  if (amount === null || amount === undefined) return '';
  try {
    return new Intl.NumberFormat('de-DE', { style: 'currency', currency, maximumFractionDigits: 2, minimumFractionDigits: 0 }).format(amount);
  } catch {
    return `${amount.toLocaleString('de-DE')} ${currency}`;
  }
}

document.querySelectorAll('[data-close]').forEach((button) => button.addEventListener('click', () => button.closest('dialog').close()));
