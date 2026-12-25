const test = require('node:test');
const assert = require('node:assert/strict');
const load = require('./load');

const { showDate, showMoney, plural } = load(['dom.js'], 'showDate, showMoney, plural');

test('a stored date is shown as day.month.year', () => {
  assert.equal(showDate('2026-03-09'), '09.03.2026');
  assert.equal(showDate(''), '');
  assert.equal(showDate(null), '');
});

test('money is shown the German way', () => {
  assert.equal(showMoney(62000, 'EUR'), '62.000\u00a0€');
  assert.equal(showMoney(1234.5, 'EUR'), '1.234,5\u00a0€');
  assert.equal(showMoney(null, 'EUR'), '');
});

test('counted words take an s', () => {
  assert.equal(plural(1, 'day'), '1 day');
  assert.equal(plural(0, 'day'), '0 days');
});

test('today is the date this PC shows, whatever its time zone', () => {
  process.env.TZ = 'UTC';
  const late = Date.UTC(2026, 2, 5, 23, 30);
  const Clock = class extends Date {
    constructor(...given) {
      super(...(given.length ? given : [late]));
    }
  };
  const { todayShown } = load(['dom.js'], 'todayShown', { Date: Clock });
  assert.equal(todayShown(), '05.03.2026');
});
