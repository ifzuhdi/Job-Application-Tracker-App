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

/** `YYYY-MM-DD` as DD.MM.YYYY. */
const showDate = (iso) => (iso ? iso.split('-').reverse().join('.') : '');

function showMoney(amount, currency) {
  if (amount === null || amount === undefined) return '';
  try {
    return new Intl.NumberFormat('de-DE', { style: 'currency', currency, maximumFractionDigits: 2, minimumFractionDigits: 0 }).format(amount);
  } catch {
    return `${amount.toLocaleString('de-DE')} ${currency}`;
  }
}

document.querySelectorAll('[data-close]').forEach((button) => button.addEventListener('click', () => button.closest('dialog').close()));
